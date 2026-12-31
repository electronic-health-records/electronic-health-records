//! "My record": the patients the signed-in caller is, or is a proxy for.
//!
//! `GET /api/me/patients` lists the records linked to the caller's token `sub` by a `self` or
//! `proxy` relationship (see `relationships.rs`). The purpose of use is fixed at `patient-access`:
//! this endpoint exists for that. Each record still goes through the full record-level decision
//! (role, relationship, consent), so a proxy whose access the patient has refused sees nothing.
//!
//! `GET /api/me/patients/{id}/access-log` is the patient-visible access log (task SE-6): who
//! touched this record and when. See the private `access_log` handler.

use super::common::{
    Access, audit_failed, audit_list, audit_resource, authorize, authorize_scoped, store_failure,
    time_now,
};
use crate::api_error::ApiError;
use crate::audit::{self, Action, PatientLogRow};
use crate::auth::Agent;
use crate::links;
use crate::patients_store as patients;
use crate::policy::{self, Purpose, Relationship, Resource, Subject};
use crate::pool::Pool;
use crate::proxy::Scope;
use crate::relationships;
use axa::extract::{Path, Query};
use axa::prelude::*;
use axum::{
    Extension,
    http::StatusCode,
    response::{IntoResponse, Response},
};

/// `GET /api/me/patients`: the records the caller is, or is a proxy for, each through the full record-level decision at
/// the fixed purpose `patient-access`. A record the decision refuses is left out and the refusal audited; if whether to
/// show one cannot be found out, the request fails. A record merged into another says so (`replaced`): the link to the
/// person does not follow a merge, so an administrator links them to the surviving one (AD-23).
async fn patients_of_caller(
    State(ctx): State<AppContext>,
    Extension(agent): Extension<Agent>,
    Extension(subject): Extension<Subject>,
) -> Response {
    let purpose = Purpose::PatientAccess;
    let linked = match relationships::own_patients(&ctx.pool(), &agent.0, time_now()).await {
        Ok(l) => l,
        Err(e) => return store_failure(&e),
    };
    let mut records = Vec::new();
    let mut shown = Vec::new();
    for (id, kind) in &linked {
        // A refusal here is audited by `authorize`; the patient is simply left out. Any other error is not a refusal, and
        // the list would say nothing of the record it lacks (AD-23).
        if let Err(e) = authorize(
            &ctx.pool(),
            &agent,
            &subject,
            Resource::PatientIdentity,
            policy::Action::Read,
            purpose,
            Some(id),
        )
        .await
        {
            if e.status() == StatusCode::FORBIDDEN {
                continue;
            }
            return e.into_response();
        }
        match patients::current(&ctx.pool(), id).await {
            Ok(stored) => {
                let photo_version = match crate::photos_store::newest(&ctx.pool(), &stored.id).await
                {
                    Ok(p) => p.and_then(crate::photos_store::Newest::photo_version),
                    Err(e) => return store_failure(&e),
                };
                // Only that it was replaced, not by which record: nobody has said that one is theirs to see.
                let replaced = match links::merged_into(&ctx.pool(), &stored.id).await {
                    Ok(into) => into.is_some(),
                    Err(e) => return store_failure(&e),
                };
                shown.push(stored.id.clone());
                records.push(serde_json::json!({
                    "relationship": kind.as_str(),
                    "patient": stored,
                    "photo_version": photo_version,
                    "replaced": replaced,
                }));
            }
            Err(e) => return store_failure(&e),
        }
    }
    if let Err(r) = audit_list(
        &ctx.pool(),
        &agent,
        purpose,
        "Patient",
        serde_json::json!({ "own_record": true, "linked": linked.len(), "shown": records.len() }),
        "own-records",
        shown.iter().map(String::as_str),
    )
    .await
    {
        return r.into_response();
    }
    axum::Json(serde_json::json!({ "records": records })).into_response()
}

/// A 400 for a filter the log does not understand (nothing is read, so nothing is audited).
fn log_bad_request(message: &str) -> Response {
    ApiError::bad_request(message).into_response()
}

/// Entries per page of the access log.
const LOG_PAGE: i64 = 50;

/// Page control for the access log.
#[derive(Debug, serde::Deserialize)]
struct LogQuery {
    /// Return entries older than this `id` (the `next` of the previous page).
    before: Option<i64>,
    /// Not before this day or instant, inclusive (`YYYY-MM-DD` or `YYYY-MM-DDTHH:MM:SSZ`, UTC).
    from: Option<String>,
    /// Before this day or instant, exclusive, same formats.
    to: Option<String>,
    /// `you` for the caller's own activity, `staff` for everyone else.
    by: Option<String>,
    /// `true` for refused attempts only, `false` for the ones that succeeded.
    refused: Option<bool>,
    /// A purpose-of-use code (`treatment`, `operations`, ...).
    purpose: Option<String>,
    /// `csv` for the log as a file (an accounting of who accessed the record), up to
    /// [`LOG_EXPORT`] rows under the same filters; absent for the JSON page.
    format: Option<String>,
}

/// The most rows one CSV of the access log holds.
const LOG_EXPORT: i64 = 1000;

const LOG_CSV_HEADER: &str =
    "id,at_utc,by,roles,organisations,did,what,refused,purpose,emergency_access\n";

/// The log as CSV, one line per entry, in the same words and with the same omissions as the JSON
/// (a staff identifier is never in it). Cells are guarded against spreadsheet formulas.
fn log_csv(entries: &[serde_json::Value]) -> String {
    let join = |v: &serde_json::Value| {
        v.as_array().map_or_else(String::new, |a| {
            a.iter()
                .filter_map(|x| x.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
    };
    let text = |v: &serde_json::Value| v.as_str().unwrap_or("").to_string();
    let mut out = String::from(LOG_CSV_HEADER);
    for e in entries {
        let cells = [
            e["id"].to_string(),
            text(&e["at"]),
            text(&e["by"]),
            join(&e["roles"]),
            join(&e["organisations"]),
            text(&e["did"]),
            text(&e["what"]),
            e["refused"].to_string(),
            text(&e["purpose"]),
            e["break_glass"].to_string(),
        ];
        out.push_str(
            &cells
                .iter()
                .map(|c| super::audit::csv_cell(c))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push('\n');
    }
    out
}

/// Every patient-facing `what` value the access log can emit, including `"record"` as the fallback
/// for older or unrecognised audit rows (EHDS-4). Shared with the OpenAPI schema so the two cannot
/// drift apart.
pub const ALL_WHAT: &[&str] = &[
    "identity record",
    "photograph",
    "record links",
    "access log",
    "consent choices",
    "declined privacy requests",
    "care relationships",
    "allergies",
    "vital signs and observations",
    "problems and conditions",
    "family history",
    "blood and tissue typing",
    "treatment refusals",
    "decision-making assessments",
    "care discussions",
    "outside disclosures",
    "implanted devices",
    "vaccinations",
    "nutrition assessments",
    "fluid balance",
    "representatives",
    "test results",
    "assessments",
    "medications",
    "visits and encounters",
    "clinical notes",
    "correction requests",
    "access and communication needs",
    "death record",
    "emergency access record",
    "referrals",
    "watch list",
    "care tasks",
    "incoming messages",
    "safety register",
    "system tokens",
    "summary counts",
    "shared updates",
    "repeated request",
    "record",
];

/// Patient-readable kind of data for an audit row's `resource_ref` (EHDS-4).
///
/// Matches exact resource names and their sub-resource or action suffixes (`Patient/photo`,
/// `Patient/print`, `AllergyIntolerance/Read`, `AllergyIntolerance/statement`, `Task/<id>`).
/// Returns `None` for blank or unknown values so a census test fails when a new resource has no
/// patient-facing name; `entry` falls back to `"record"` only for those.
#[must_use]
pub fn what_for_resource(resource: &str) -> Option<&'static str> {
    if resource == "Patient/photo" || resource.starts_with("Patient/photo/") {
        return Some("photograph");
    }
    let head = resource.split('/').next().unwrap_or("");
    match head {
        "Patient" | "PatientIdentity" => Some("identity record"),
        "PatientLink" => Some("record links"),
        "AccessLog" | "AuditLog" => Some("access log"),
        "Consent" => Some("consent choices"),
        "DeclinedRefusal" => Some("declined privacy requests"),
        "CareRelationship" => Some("care relationships"),
        "AllergyIntolerance" => Some("allergies"),
        "Observation" => Some("vital signs and observations"),
        "Condition" => Some("problems and conditions"),
        "RelativeHistory" => Some("family history"),
        "CompatibilityTyping" => Some("blood and tissue typing"),
        "TreatmentRefusal" => Some("treatment refusals"),
        "DecisionAbility" => Some("decision-making assessments"),
        "AskingNow" => Some("care discussions"),
        "Disclosure" | "DisclosureReviews" => Some("outside disclosures"),
        "Implant" => Some("implanted devices"),
        "Vaccination" => Some("vaccinations"),
        "Nutrition" => Some("nutrition assessments"),
        "Fluid" => Some("fluid balance"),
        "Speakers" => Some("representatives"),
        "DiagnosticReport" => Some("test results"),
        "QuestionnaireResponse" => Some("assessments"),
        "MedicationRequest" => Some("medications"),
        "Encounter" => Some("visits and encounters"),
        "Document" => Some("clinical notes"),
        "Amendment" => Some("correction requests"),
        "Adjustment" | "OverdueReviews" => Some("access and communication needs"),
        "DeathAssertion" | "DeathReports" => Some("death record"),
        "BreakGlass" => Some("emergency access record"),
        "Referral" | "ReferralWorklist" | "ReferralQueue" | "ReferralMessage" => Some("referrals"),
        "WatchList" | "OwnWatchList" => Some("watch list"),
        "Task" | "Tasks" => Some("care tasks"),
        "FeedQueue" => Some("incoming messages"),
        "Hazard" => Some("safety register"),
        "ApiToken" => Some("system tokens"),
        "Aggregates" => Some("summary counts"),
        "outbox" => Some("shared updates"),
        "IdempotentReplay" => Some("repeated request"),
        _ => None,
    }
}

/// One access, in words a patient can read. Who did it is never a staff identifier: `you` is the
/// caller's own activity, everything else is `staff` with the roles and organisations the token
/// carried when the row was written (none for older rows).
pub(crate) fn entry(row: &PatientLogRow, caller: &str) -> serde_json::Value {
    let refused = row.outcome != 0;
    let what = row
        .resource
        .as_deref()
        .and_then(what_for_resource)
        .unwrap_or("record");
    let printed = row.resource.as_deref() == Some(super::prints::RESOURCE);
    let did = match (refused, row.action.as_str()) {
        (true, _) => "was refused access to",
        // OM-5: a print is a read, but the patient is told it left on paper.
        (_, "R") if printed => "printed",
        (_, "C") => "created",
        (_, "R") => "viewed",
        (_, "U") => "changed",
        (_, "D") => "removed",
        _ => "used",
    };
    serde_json::json!({
        "id": row.id,
        "at": row.at,
        "by": if row.agent == caller { "you" } else { "staff" },
        // What the token said at the time. Empty for older rows: the page then says "staff".
        "roles": if row.agent == caller { Vec::new() } else { row.roles.clone() },
        "organisations": if row.agent == caller { Vec::new() } else { row.organisations.clone() },
        "did": did,
        "what": what,
        "refused": refused,
        "purpose": row.purpose,
        "break_glass": row.break_glass,
    })
}

/// Who accessed this record, newest first, 50 at a time (`?before=<next>` for older).
///
/// Only the patient and a proxy may read it: the caller needs a `self` or `proxy` relationship in
/// force to the patient (a clinician's treating relationship is not enough), and goes through the
/// same record-level decision as reading the record, with purpose `patient-access`. Refusals show
/// as entries too, since an attempt is something a patient may want to know. Reading the log is
/// itself audited, so it appears in the next reading as `you`.
async fn access_log(
    State(ctx): State<AppContext>,
    Extension(agent): Extension<Agent>,
    Extension(subject): Extension<Subject>,
    Path(id): Path<String>,
    Query(query): Query<LogQuery>,
) -> Response {
    let purpose = Purpose::PatientAccess;
    if let Err(r) = authorize_scoped(
        &ctx.pool(),
        &agent,
        &subject,
        Resource::PatientIdentity,
        policy::Action::Read,
        purpose,
        Some(&id),
        Some(Scope::AccessLog),
    )
    .await
    {
        return r.into_response();
    }
    // `authorize` allows a treating relationship to read the identity record; the log is for the
    // patient and proxy only.
    match relationships::lookup(
        &ctx.pool(),
        &id,
        &agent.0,
        time_now(),
        Some(Scope::AccessLog),
        // The log is the patient's and a proxy's, so staff who are a proxy too ask here as the proxy they are.
        Purpose::PatientAccess,
    )
    .await
    {
        Ok(Relationship::SelfPatient | Relationship::Proxy) => {}
        Ok(_) => {
            let _ = audit_resource(
                &ctx.pool(),
                &agent,
                Access {
                    action: Action::Execute,
                    outcome: 4,
                    purpose,
                    resource: "AccessLog",
                    patient_id: Some(&id),
                },
                serde_json::json!({ "denied": "not-patient-or-proxy" }),
            )
            .await;
            return ApiError::forbidden().into_response();
        }
        Err(e) => return store_failure(&e),
    }
    let blank = |v: &Option<String>| v.clone().filter(|s| !s.trim().is_empty());
    let by_caller = match blank(&query.by).as_deref() {
        None => None,
        Some("you") => Some(true),
        Some("staff") => Some(false),
        Some(_) => return log_bad_request("by must be you or staff"),
    };
    let purpose_filter = match blank(&query.purpose) {
        None => None,
        Some(p) if Purpose::parse(&p).is_some() => Some(p),
        Some(_) => return log_bad_request("purpose is not a purpose-of-use code"),
    };
    let filter = audit::PatientLogFilter {
        purpose: purpose_filter,
        before: query.before,
        from: blank(&query.from),
        to: blank(&query.to),
        by_caller,
        refused: query.refused,
    };
    let csv = match blank(&query.format).as_deref() {
        None => false,
        Some("csv") => true,
        Some(_) => return log_bad_request("format must be csv"),
    };
    let page = if csv { LOG_EXPORT } else { LOG_PAGE };
    // One more than a page, to know whether there is another.
    let Some(fetch) = page.checked_add(1) else {
        return log_bad_request("the page size is out of range");
    };
    let mut rows = match audit::patient_log(&ctx.pool(), &id, &agent.0, &filter, fetch).await {
        Ok(r) => r,
        Err(audit::SearchError::BadQuery(m)) => return log_bad_request(&m),
        Err(audit::SearchError::Audit(e)) => return audit_failed(&e).into_response(),
    };
    let more = rows.len() > usize::try_from(page).unwrap_or(usize::MAX);
    rows.truncate(usize::try_from(page).unwrap_or(usize::MAX));
    let entries: Vec<_> = rows.iter().map(|r| entry(r, &agent.0)).collect();
    let next = if more {
        rows.last().map(|r| r.id)
    } else {
        None
    };
    if let Err(r) = audit_resource(
        &ctx.pool(),
        &agent,
        Access {
            action: Action::Read,
            outcome: 0,
            purpose,
            resource: "AccessLog",
            patient_id: Some(&id),
        },
        serde_json::json!({ "entries": entries.len(), "format": if csv { "csv" } else { "json" }, "filtered": filter.from.is_some() || filter.to.is_some() || filter.by_caller.is_some() || filter.refused.is_some() || filter.purpose.is_some() }),
    )
    .await
    {
        return r.into_response();
    }
    if csv {
        // Rendered and audited above before anything is sent: a log that cannot be audited is not exported.
        let mut response = (axum::http::StatusCode::OK, log_csv(&entries)).into_response();
        let h = response.headers_mut();
        h.insert(
            axum::http::header::CONTENT_TYPE,
            axum::http::HeaderValue::from_static("text/csv; charset=utf-8"),
        );
        h.insert(
            axum::http::header::CONTENT_DISPOSITION,
            axum::http::HeaderValue::from_static("attachment; filename=\"access-log.csv\""),
        );
        h.insert(
            axum::http::header::HeaderName::from_static("x-content-type-options"),
            axum::http::HeaderValue::from_static("nosniff"),
        );
        if let Some(id) = next
            && let Ok(v) = axum::http::HeaderValue::from_str(&id.to_string())
        {
            h.insert(
                axum::http::header::HeaderName::from_static("x-next-before"),
                v,
            );
        }
        return response;
    }
    axum::Json(serde_json::json!({ "entries": entries, "next": next })).into_response()
}

/// Routes under `/api/me`.
#[must_use]
pub fn routes() -> Routes {
    Routes::new()
        .prefix("api/me")
        .add("/patients", get(patients_of_caller))
        .add("/patients/{id}/access-log", get(access_log))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(agent: &str, action: &str, outcome: i16, resource: &str) -> PatientLogRow {
        PatientLogRow {
            id: 7,
            at: "2026-10-21T09:00:00.000000Z".into(),
            action: action.into(),
            outcome,
            agent: agent.into(),
            resource: Some(resource.into()),
            purpose: Some("treatment".into()),
            break_glass: false,
            roles: vec!["clinician".into()],
            organisations: vec!["riverside".into()],
        }
    }

    #[test]
    fn a_clinicians_view_reads_as_staff_viewed_and_never_names_them() {
        let e = entry(&row("clinician-sub-123", "R", 0, "Patient"), "patient-sub");
        assert_eq!(e["by"], "staff");
        assert_eq!(e["roles"], serde_json::json!(["clinician"]));
        assert_eq!(e["organisations"], serde_json::json!(["riverside"]));
        assert_eq!(e["did"], "viewed");
        assert_eq!(e["what"], "identity record");
        assert_eq!(e["refused"], false);
        assert_eq!(e["purpose"], "treatment");
        assert!(!e.to_string().contains("clinician-sub-123"));
    }

    #[test]
    fn the_callers_own_activity_is_you_and_refusals_are_marked() {
        let own = entry(&row("patient-sub", "R", 0, "AccessLog"), "patient-sub");
        assert_eq!(own["by"], "you");
        assert_eq!(own["roles"], serde_json::json!([]));
        let refused = entry(&row("x", "E", 4, "PatientIdentity/Read"), "patient-sub");
        assert_eq!(refused["refused"], true);
        assert_eq!(refused["did"], "was refused access to");
        let consent = entry(&row("x", "U", 0, "Consent"), "patient-sub");
        assert_eq!(
            (consent["did"].clone(), consent["what"].clone()),
            ("changed".into(), "consent choices".into())
        );
    }

    /// OM-5: a print reads as printed, not viewed; a refused one is still refused.
    #[test]
    fn a_print_reads_as_printed_the_identity_record() {
        let e = entry(&row("x", "R", 0, "Patient/print"), "patient-sub");
        assert_eq!(
            (e["did"].clone(), e["what"].clone()),
            ("printed".into(), "identity record".into())
        );
        let refused = entry(&row("x", "R", 4, "Patient/print"), "patient-sub");
        assert_eq!(refused["did"], "was refused access to");
    }

    /// EHDS-4: every `policy::Resource` variant has a specific patient-facing name (never `"record"`),
    /// both bare and with an action suffix from refusal audit rows, and every name appears in `ALL_WHAT`.
    #[test]
    fn every_policy_resource_has_a_specific_access_log_name() {
        let mut unique = std::collections::BTreeSet::new();
        for w in ALL_WHAT {
            assert!(unique.insert(*w), "duplicate ALL_WHAT entry: {w}");
        }
        for r in Resource::ALL {
            let name = r.name();
            let what = what_for_resource(name)
                .unwrap_or_else(|| panic!("Resource::{r:?} ({name}) has no access-log name"));
            assert_ne!(
                what, "record",
                "Resource::{r:?} fell back to generic record"
            );
            assert!(
                ALL_WHAT.contains(&what),
                "{what} for Resource::{r:?} is missing from ALL_WHAT"
            );
            assert_eq!(
                what_for_resource(&format!("{name}/Read")),
                Some(what),
                "refusal suffix {name}/Read must map to the same name"
            );
            let e = entry(&row("clinician", "R", 0, name), "patient-sub");
            assert_eq!(e["what"], what);
        }
        // Sub-resources and distinct prefixes that must not collide with Patient.
        assert_eq!(what_for_resource("Patient/photo"), Some("photograph"));
        assert_eq!(what_for_resource("PatientLink"), Some("record links"));
        assert_eq!(what_for_resource("Patient/hl7"), Some("identity record"));
        assert_eq!(
            what_for_resource("AllergyIntolerance/statement"),
            Some("allergies")
        );
        assert_eq!(what_for_resource("AccessLog"), Some("access log"));
        assert_eq!(what_for_resource("Task/123"), Some("care tasks"));
        assert_eq!(what_for_resource("outbox/42"), Some("shared updates"));
        // Unknown or missing resource returns None and entry() falls back safely to "record".
        assert_eq!(what_for_resource(""), None);
        assert_eq!(what_for_resource("UnknownNewResource"), None);
        let fallback = entry(
            &row("clinician", "R", 0, "UnknownNewResource"),
            "patient-sub",
        );
        assert_eq!(fallback["what"], "record");
    }

    /// EHDS-4 source census: every literal audit `resource` string in `src/controllers/` and
    /// patient-touching stores has a patient-facing name in [`what_for_resource`].
    #[test]
    fn every_audited_resource_literal_in_src_has_an_access_log_name() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = vec![
            src.join("adt_feed.rs"),
            src.join("tasks_store.rs"),
            src.join("outbox.rs"),
            src.join("idempotency.rs"),
        ];
        for entry_res in std::fs::read_dir(src.join("controllers")).expect("read src/controllers") {
            let path = entry_res.expect("dir entry").path();
            if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                files.push(path);
            }
        }
        let mut found = std::collections::BTreeSet::new();
        for path in files {
            let text = std::fs::read_to_string(&path).expect("read source file");
            for line in text.lines() {
                let trimmed = line.trim();
                for prefix in ["resource: \"", "const RESOURCE: &str = \""] {
                    if let Some(rest) = trimmed.split(prefix).nth(1)
                        && let Some(lit) = rest.split('"').next()
                    {
                        found.insert((lit.to_string(), path.display().to_string()));
                    }
                }
                if let Some(rest) = trimmed.split("resource_ref = Some(\"").nth(1)
                    && let Some(lit) = rest.split('"').next()
                {
                    found.insert((lit.to_string(), path.display().to_string()));
                }
            }
        }
        assert!(
            found.len() >= 25,
            "census expected at least 25 audited resource literals, found {}",
            found.len()
        );
        for (lit, where_found) in found {
            assert!(
                what_for_resource(&lit).is_some(),
                "audited resource literal {lit:?} in {where_found} has no patient-facing name in controllers::me::what_for_resource"
            );
        }
    }
}

#[cfg(test)]
mod csv_tests {
    use super::*;

    #[test]
    fn the_csv_has_one_line_per_entry_and_guards_spreadsheet_formulas() {
        let entry = serde_json::json!({
            "id": 7, "at": "2026-10-21T09:00:12.000000Z", "by": "staff",
            "roles": ["clinician"], "organisations": ["=cmd|' /C calc'!A0", "river, side"],
            "did": "viewed", "what": "identity record", "refused": false,
            "purpose": "treatment", "break_glass": true,
        });
        let csv = log_csv(&[entry.clone(), entry]);
        let lines: Vec<&str> = csv.lines().collect();
        assert_eq!(lines.len(), 3, "{csv}");
        assert_eq!(lines[0], LOG_CSV_HEADER.trim_end());
        assert!(
            lines[1].starts_with("7,2026-10-21T09:00:12.000000Z,staff,clinician,"),
            "{csv}"
        );
        assert!(
            lines[1].contains("\"'=cmd|' /C calc'!A0 river, side\""),
            "formula guarded and quoted: {csv}"
        );
        assert!(
            lines[1].ends_with(",viewed,identity record,false,treatment,true"),
            "{csv}"
        );
    }
}
