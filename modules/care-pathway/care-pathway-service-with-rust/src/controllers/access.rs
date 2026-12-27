//! Record-level access to the **instance layer** (spec §13 T-15h), and to
//! the reads that show pathways other than by their own route: the audit
//! trail, the event stream, the merge history and bulk jobs (AD-7).
//!
//! An enrolment names a person and carries their scores, so it is as
//! sensitive as the pathway it sits on. The decision is taken against the
//! instance's own pathway template, exactly as the journey-link endpoints
//! take it, and every instance, cohort and time-analysis handler goes
//! through here so the rule is written once.
//!
//! A denial is `404`, never `403`: "an enrolment exists here and you may
//! not see it" is itself a disclosure on a mental-health pathway. A `401`
//! is left alone, because "you sent no credential" discloses nothing.
//!
//! Every function is a no-op when `CARE_PATHWAY_REQUIRE_AUTH` is off, and
//! does not touch the database then, so default behaviour is unchanged.

use std::collections::{BTreeMap, HashMap, HashSet};

use authentication_verifier::Action;
use axa::error::ErrorDetail;
use axa::prelude::*;
use axum::http::StatusCode;
use uuid::Uuid;

use crate::auth::{MaybeAuthUser, authorize_record, read_visibility, require_auth};
use crate::bulk::MaskingProfile;
use crate::instruments;
use crate::models::care_pathways::Model as PathwayModel;
use crate::models::{audit_logs, bulk_jobs, instance_measures, merge_records, pathway_instances};
use crate::privacy::mask_pathway;
use crate::streaming::EventView;

/// What a caller may see of one pathway's enrolments.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Access {
    /// A `mask` obligation applies: withhold `subject_ref` and every
    /// measure that is, or cannot be shown not to be, mental-health.
    pub masked: bool,
}

/// Turn a record-level rejection into the HTTP error: `403` becomes `404`.
fn rejection((status, reason): (StatusCode, String)) -> Error {
    if status == StatusCode::FORBIDDEN {
        return Error::NotFound;
    }
    Error::CustomError(status, ErrorDetail::new("unauthorized", &reason))
}

/// The access `caller` has to the enrolments on `template`, or `404`.
fn decide(caller: &MaybeAuthUser, action: Action, template: &PathwayModel) -> Result<Access> {
    let pathway = template.to_pathway()?;
    let attrs = crate::auth::care_pathway_resource_attrs(&pathway);
    let obligations = crate::auth::authorize_record(caller, action, &attrs).map_err(rejection)?;
    Ok(Access {
        masked: obligations.iter().any(|o| o == "mask"),
    })
}

/// Access to the enrolments on the pathway `pathway_pid`. A pathway that
/// is gone is `404`, which is also the safe answer under enforcement.
///
/// # Errors
///
/// `404` on a denial or an unknown pathway; `401` without a credential.
pub async fn pathway_access(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    action: Action,
    pathway_pid: Uuid,
) -> Result<Access> {
    if !crate::auth::require_auth() {
        return Ok(Access::default());
    }
    let template = PathwayModel::find_by_pid(&ctx.db, &pathway_pid.to_string())
        .await
        .map_err(|_| Error::NotFound)?;
    decide(caller, action, &template)
}

/// Access to one instance, through its pathway template.
///
/// # Errors
///
/// As [`pathway_access`].
pub async fn instance_access(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    action: Action,
    instance: &pathway_instances::Model,
) -> Result<Access> {
    pathway_access(ctx, caller, action, instance.pathway_pid).await
}

/// Per-request memo of the decision for each pathway, for a handler that
/// reads instances across many pathways and must leave a denied one out
/// rather than fail.
pub struct Visibility<'a> {
    ctx: &'a AppContext,
    caller: &'a MaybeAuthUser,
    seen: HashMap<Uuid, Option<Access>>,
}

impl<'a> Visibility<'a> {
    /// A fresh memo for one request.
    #[must_use]
    pub fn new(ctx: &'a AppContext, caller: &'a MaybeAuthUser) -> Self {
        Self {
            ctx,
            caller,
            seen: HashMap::new(),
        }
    }

    /// The read access to `pathway_pid`, or `None` when it is denied or
    /// unknown. A `401` is returned as an error, not hidden.
    ///
    /// # Errors
    ///
    /// Only the `401` of a missing credential.
    pub async fn read(&mut self, pathway_pid: Uuid) -> Result<Option<Access>> {
        if let Some(found) = self.seen.get(&pathway_pid) {
            return Ok(*found);
        }
        let found = match pathway_access(self.ctx, self.caller, Action::Read, pathway_pid).await {
            Ok(access) => Some(access),
            Err(Error::NotFound) => None,
            Err(other) => return Err(other),
        };
        self.seen.insert(pathway_pid, found);
        Ok(found)
    }
}

/// What a public id in the audit trail or the event stream is about, and
/// what the caller may see of it.
#[derive(Clone, Copy)]
enum About {
    /// A pathway, retired ones included.
    Pathway(Access),
    /// An enrolment, seen through its pathway.
    Instance(Access),
    /// A pathway or an enrolment the caller may not read.
    Hidden,
    /// Neither: a bulk job, a review item, or an id nobody holds.
    Other,
}

/// A bulk job id names no individual pathway.
const ABOUT_NO_RECORD: [&str; 2] = ["bulk_imported", "bulk_exported"];

/// Review items and their audit entries require two live, readable
/// pathways. Fetch the distinct pathways once for the whole batch.
pub(super) async fn readable_reviews(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    pairs: HashMap<Uuid, [Uuid; 2]>,
) -> Result<HashSet<Uuid>> {
    let pids: HashSet<_> = pairs.values().flatten().copied().collect();
    let pids: Vec<_> = pids.into_iter().collect();
    let mut readable = HashSet::new();
    for row in PathwayModel::find_by_pids(&ctx.db, &pids).await? {
        if read_visibility(caller, &row.to_pathway()?).is_some() {
            readable.insert(row.pid);
        }
    }
    Ok(pairs
        .into_iter()
        .filter_map(|(id, [a, b])| (readable.contains(&a) && readable.contains(&b)).then_some(id))
        .collect())
}

/// Per-request memo of what each public id is about.
struct Records<'a> {
    ctx: &'a AppContext,
    caller: &'a MaybeAuthUser,
    seen: HashMap<Uuid, About>,
}

impl<'a> Records<'a> {
    fn new(ctx: &'a AppContext, caller: &'a MaybeAuthUser) -> Self {
        Self {
            ctx,
            caller,
            seen: HashMap::new(),
        }
    }

    /// The read access to `template`, or `None` when it is denied.
    fn read(&self, template: &PathwayModel) -> Result<Option<Access>> {
        match decide(self.caller, Action::Read, template) {
            Ok(access) => Ok(Some(access)),
            Err(Error::NotFound) => Ok(None),
            Err(other) => Err(other),
        }
    }

    async fn about(&mut self, pid: Uuid) -> Result<About> {
        if let Some(found) = self.seen.get(&pid) {
            return Ok(*found);
        }
        let db = &self.ctx.db;
        let about = if let Some(pathway) = PathwayModel::find_any(db, pid).await? {
            self.read(&pathway)?.map_or(About::Hidden, About::Pathway)
        } else if let Some(instance) = pathway_instances::Model::find_any(db, pid).await? {
            match PathwayModel::find_any(db, instance.pathway_pid).await? {
                Some(pathway) => self.read(&pathway)?.map_or(About::Hidden, About::Instance),
                None => About::Hidden,
            }
        } else {
            About::Other
        };
        self.seen.insert(pid, about);
        Ok(about)
    }
}

/// A stored pathway payload as the caller may see it: `None` when the
/// policy denies the payload's own content, which may be more sensitive
/// than the record is today; masked when either decision says so. A
/// payload that is not a pathway is withheld under a mask.
fn readable_payload(
    caller: &MaybeAuthUser,
    payload: serde_json::Value,
    masked: bool,
) -> Option<serde_json::Value> {
    let Ok(pathway) = serde_json::from_value::<care_pathway_matcher::CarePathway>(payload.clone())
    else {
        return (!masked).then_some(payload);
    };
    let obligations = read_visibility(caller, &pathway)?;
    if masked || obligations.iter().any(|o| o == "mask") {
        serde_json::to_value(mask_pathway(&pathway)).ok()
    } else {
        Some(payload)
    }
}

/// The caller may read the audit trail of `pid`, a pathway or an
/// enrolment, retired ones included.
///
/// # Errors
///
/// `404` when it is denied, or is neither: the two answers are the same, so
/// that a denial does not say that the record exists.
pub async fn trail_access(ctx: &AppContext, caller: &MaybeAuthUser, pid: Uuid) -> Result<()> {
    if !require_auth() {
        return Ok(());
    }
    match Records::new(ctx, caller).about(pid).await? {
        About::Pathway(_) | About::Instance(_) => Ok(()),
        About::Hidden | About::Other => Err(Error::NotFound),
    }
}

/// The audit rows the caller may see. A row about a denied or an unknown
/// record is left out. A snapshot is masked, or withheld (`null`), as the
/// record and the snapshot's own content require.
///
/// # Errors
///
/// When a record cannot be looked up; `401` without a credential.
pub async fn audit_rows(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    rows: Vec<audit_logs::Model>,
) -> Result<Vec<audit_logs::Model>> {
    if !require_auth() {
        return Ok(rows);
    }
    let reviews: Vec<_> = rows
        .iter()
        .filter(|row| row.action == "review_decision")
        .map(|row| row.entity_pid)
        .collect();
    let pairs = crate::models::review_queue::members(&ctx.db, &reviews).await?;
    let readable = readable_reviews(ctx, caller, pairs).await?;
    let mut records = Records::new(ctx, caller);
    let mut shown = Vec::with_capacity(rows.len());
    for mut row in rows {
        if row.action == "review_decision" {
            // Its id is the review item's and its snapshot only the verdict.
            if readable.contains(&row.entity_pid) {
                shown.push(row);
            }
            continue;
        }
        match records.about(row.entity_pid).await? {
            About::Pathway(access) => {
                row.snapshot = row
                    .snapshot
                    .take()
                    .and_then(|snapshot| readable_payload(caller, snapshot, access.masked));
            }
            About::Instance(access) => {
                if access.masked {
                    row.snapshot = None;
                }
            }
            // A collection read is recorded against the nil id.
            About::Other
                if row.entity_pid.is_nil() || ABOUT_NO_RECORD.contains(&row.action.as_str()) => {}
            About::Hidden | About::Other => continue,
        }
        shown.push(row);
    }
    Ok(shown)
}

/// The merges the caller may see: those of which they may read both
/// pathways, with the transferred payload masked or withheld as for
/// [`audit_rows`].
///
/// # Errors
///
/// As [`audit_rows`].
pub async fn merge_rows(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    rows: Vec<merge_records::Model>,
) -> Result<Vec<merge_records::Model>> {
    if !require_auth() {
        return Ok(rows);
    }
    let mut records = Records::new(ctx, caller);
    let mut shown = Vec::with_capacity(rows.len());
    for mut row in rows {
        let (About::Pathway(main), About::Pathway(duplicate)) = (
            records.about(row.main_pid).await?,
            records.about(row.duplicate_pid).await?,
        ) else {
            continue;
        };
        row.transferred = row
            .transferred
            .take()
            .and_then(|payload| readable_payload(caller, payload, main.masked || duplicate.masked));
        shown.push(row);
    }
    Ok(shown)
}

/// The events the caller may see: an event carries the pathway's name, so
/// one about a denied or an unknown record is left out.
///
/// # Errors
///
/// As [`audit_rows`].
pub async fn events(
    ctx: &AppContext,
    caller: &MaybeAuthUser,
    events: Vec<EventView>,
) -> Result<Vec<EventView>> {
    if !require_auth() {
        return Ok(events);
    }
    let mut records = Records::new(ctx, caller);
    let mut shown = Vec::with_capacity(events.len());
    for event in events {
        let Ok(pid) = Uuid::parse_str(&event.pid) else {
            continue;
        };
        if matches!(
            records.about(pid).await?,
            About::Pathway(_) | About::Instance(_)
        ) {
            shown.push(event);
        }
    }
    Ok(shown)
}

/// Whether `caller` may export pathways unmasked: the policy must allow a
/// destructive action (`access=admin` under the default policy). One rule
/// for the native `full` export and the FHIR `$export`.
///
/// # Errors
///
/// `401` without a credential, `403` with the policy's reason.
pub fn authorize_unmasked_export(caller: &MaybeAuthUser) -> Result<(), (StatusCode, String)> {
    authorize_record(caller, Action::Destructive, &BTreeMap::new()).map(drop)
}

/// Whether `caller` may see, download or cancel `job`: only the person who
/// asked for it, and for an unmasked export only while they may still make
/// one. Everybody, with `CARE_PATHWAY_REQUIRE_AUTH` off.
#[must_use]
pub fn may_use_job(caller: &MaybeAuthUser, job: &bulk_jobs::Model) -> bool {
    if !require_auth() {
        return true;
    }
    let own = caller.actor().is_some() && caller.actor() == job.actor.as_deref();
    own && (!is_unmasked_export(job) || authorize_unmasked_export(caller).is_ok())
}

/// Whether `job` writes pathways unmasked: a FHIR `$export`, or a native
/// export with the `full` profile.
fn is_unmasked_export(job: &bulk_jobs::Model) -> bool {
    job.kind == bulk_jobs::kind::EXPORT
        && (job.format == bulk_jobs::FHIR_FORMAT
            || job.params["masking_profile"] == MaskingProfile::Full.as_str())
}

/// Whether a measure's content must be withheld under a `mask`
/// obligation: a mental-health instrument, or a free-named measure, whose
/// content cannot be shown not to be one.
#[must_use]
pub fn withheld_when_masked(measure: &instance_measures::Model) -> bool {
    measure
        .instrument
        .as_deref()
        .and_then(instruments::find)
        .is_none_or(|i| i.category == instruments::Category::MentalHealth)
}
