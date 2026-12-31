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
use std::fmt::Write as _;

use authentication_verifier::Action;
use axa::error::ErrorDetail;
use axa::prelude::*;
use axum::http::StatusCode;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::auth::{MaybeAuthUser, authorize_record, policy, read_visibility, require_auth};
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

/// A digest of the ABAC policy in force, kept with an export job: the file is
/// built under one policy and must not be served under another.
#[must_use]
pub fn policy_digest() -> Option<String> {
    let json = serde_json::to_vec(policy().current().as_ref()).ok()?;
    let mut hex = String::new();
    for byte in Sha256::digest(&json) {
        // Writing to a `String` cannot fail.
        let _ = write!(hex, "{byte:02x}");
    }
    Some(hex)
}

/// Whether `caller` may see, download or cancel `job`: only the person who
/// asked for it, and for an export only while their policy-relevant claims
/// (`sub`, `email`, and `attrs`) and the policy itself still match what the
/// job was submitted with (and for an unmasked export, while they may still
/// make one) (AD-53, AD-7). Everybody, with `CARE_PATHWAY_REQUIRE_AUTH` off.
#[must_use]
pub fn may_use_job(caller: &MaybeAuthUser, job: &bulk_jobs::Model) -> bool {
    if !require_auth() {
        return true;
    }
    let own = caller.actor().is_some() && caller.actor() == job.actor.as_deref();
    if !own {
        return false;
    }
    if job.kind == bulk_jobs::kind::EXPORT {
        if !same_export_permissions(caller, job) || !same_policy(job) {
            return false;
        }
        if is_unmasked_export(job) && authorize_unmasked_export(caller).is_err() {
            return false;
        }
    }
    true
}

/// Whether `caller` still holds the exact policy-relevant claims (`sub`,
/// `email`, and normalized `attrs`) snapshotted in `job.params["caller"]`
/// when the export was submitted (AD-53, AD-7). A routine token refresh
/// (`iat`/`exp`/`sid`) with unchanged attributes still matches; any removed
/// grant or added restriction fails closed so a pre-built export is never
/// served under stale permissions.
fn same_export_permissions(caller: &MaybeAuthUser, job: &bulk_jobs::Model) -> bool {
    let Ok(submitted) = MaybeAuthUser::from_job(&job.params) else {
        return false;
    };
    let (Some(now), Some(then)) = (&caller.0, &submitted.0) else {
        return false;
    };
    now.sub == then.sub
        && now.email == then.email
        && normalized_attrs(&now.attrs) == normalized_attrs(&then.attrs)
}

/// Whether the policy in force is the one `job` was submitted under. The
/// policy is reloaded while the service runs, and a new rule may refuse a
/// record that is already in the file. A job with no digest is refused.
fn same_policy(job: &bulk_jobs::Model) -> bool {
    job.params["policy"]
        .as_str()
        .is_some_and(|then| policy_digest().as_deref() == Some(then))
}

fn normalized_attrs(
    attrs: &BTreeMap<String, Vec<String>>,
) -> BTreeMap<&str, std::collections::BTreeSet<&str>> {
    attrs
        .iter()
        .map(|(k, vs)| (k.as_str(), vs.iter().map(String::as_str).collect()))
        .collect()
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

#[cfg(test)]
mod tests {
    use super::same_export_permissions;
    use crate::auth::MaybeAuthUser;
    use crate::models::bulk_jobs;
    use authentication_verifier::Claims;
    use std::collections::BTreeMap;
    use uuid::Uuid;

    fn claims(sub: &str, email: &str, attrs: &[(&str, &[&str])], iat: i64, sid: &str) -> Claims {
        let mut map = BTreeMap::new();
        for (k, vs) in attrs {
            map.insert(
                (*k).to_string(),
                vs.iter().map(|v| (*v).to_string()).collect(),
            );
        }
        Claims {
            sub: sub.to_string(),
            email: email.to_string(),
            name: "Clinician".to_string(),
            iss: "https://auth.example".to_string(),
            aud: "care-pathway".to_string(),
            exp: iat + 300,
            iat,
            nbf: None,
            sid: sid.to_string(),
            scope: vec![],
            roles: vec![],
            attrs: map,
        }
    }

    fn export_job(params: serde_json::Value) -> bulk_jobs::Model {
        let now = crate::time::Stamp::now();
        bulk_jobs::Model {
            id: Uuid::new_v4(),
            kind: bulk_jobs::kind::EXPORT.to_string(),
            entity: crate::streaming::ENTITY.to_string(),
            format: "jsonl".to_string(),
            status: bulk_jobs::status::COMPLETED.to_string(),
            params,
            actor: Some("u-1".to_string()),
            idempotency_key: None,
            input_url: None,
            result_url: Some("jobs/x/export.jsonl".to_string()),
            error_report_url: None,
            rows_total: Some(1),
            rows_processed: 1,
            rows_created: 0,
            rows_upserted: 0,
            rows_to_review: 0,
            rows_errored: 0,
            error: None,
            created_at: now,
            updated_at: now,
            expires_at: Some(now),
        }
    }

    #[test]
    fn export_permissions_survive_token_refresh_and_attribute_order() {
        let submitted = MaybeAuthUser(Some(claims(
            "u-1",
            "a@example.org",
            &[
                ("dept", &["cardiology", "mental-health"]),
                ("access", &["read"]),
            ],
            1000,
            "sid-1",
        )));
        let job = export_job(serde_json::json!({
            "masking_profile": "masked",
            "caller": submitted.for_job(),
            "policy": super::policy_digest(),
        }));
        let refreshed = MaybeAuthUser(Some(claims(
            "u-1",
            "a@example.org",
            &[
                ("access", &["read"]),
                ("dept", &["mental-health", "cardiology"]),
            ],
            2000,
            "sid-2",
        )));
        assert!(same_export_permissions(&refreshed, &job));
    }

    #[test]
    fn export_permissions_reject_removed_grant_added_restriction_changed_email_or_missing_caller() {
        let submitted = MaybeAuthUser(Some(claims(
            "u-1",
            "a@example.org",
            &[
                ("dept", &["cardiology", "mental-health"]),
                ("access", &["read"]),
            ],
            1000,
            "sid-1",
        )));
        let job = export_job(serde_json::json!({
            "masking_profile": "masked",
            "caller": submitted.for_job(),
            "policy": super::policy_digest(),
        }));

        let lost_dept = MaybeAuthUser(Some(claims(
            "u-1",
            "a@example.org",
            &[("dept", &["cardiology"]), ("access", &["read"])],
            2000,
            "sid-2",
        )));
        assert!(!same_export_permissions(&lost_dept, &job));

        let restricted = MaybeAuthUser(Some(claims(
            "u-1",
            "a@example.org",
            &[
                ("dept", &["cardiology", "mental-health"]),
                ("access", &["read"]),
                ("restricted", &["true"]),
            ],
            2000,
            "sid-2",
        )));
        assert!(!same_export_permissions(&restricted, &job));

        let changed_email = MaybeAuthUser(Some(claims(
            "u-1",
            "b@example.org",
            &[
                ("dept", &["cardiology", "mental-health"]),
                ("access", &["read"]),
            ],
            2000,
            "sid-2",
        )));
        assert!(!same_export_permissions(&changed_email, &job));

        let missing_caller_job = export_job(serde_json::json!({ "masking_profile": "masked" }));
        assert!(!same_export_permissions(&submitted, &missing_caller_job));
    }
}
