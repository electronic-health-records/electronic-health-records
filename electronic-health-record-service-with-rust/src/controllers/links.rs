//! Merge and unmerge routes (task ID-5): `POST /api/patients/{id}/merge`,
//! `POST /api/patients/{id}/unmerge` and `GET /api/patients/{id}/links`; and `GET /api/patient-links/clashes`,
//! merged groups with conflicting verified identifiers or birth orders (CQ-46, MB-1).
//!
//! `{id}` is always the record that **survives**; the body names the record merged away. Merging is
//! an administrator's act (`PatientLink` in the policy table); a clinician may read the links. Each
//! change and its audit row are one transaction. See `links.rs` for the rules and what a merge does
//! and does not carry over.

use super::common::{
    Access, audit_list, audit_resource, authorize, begin, commit, purpose_of, store_failure,
};
use crate::api_error::ApiError;
use crate::audit::Action;
use crate::auth::Agent;
use crate::links as store;
use crate::patients_store::StoreError;
use crate::policy::{self, Resource, Subject};
use crate::pool::Pool;
use axa::extract::{Json, Path, Query};
use axa::prelude::*;
use axum::{
    Extension,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

/// Merge or unmerge another record with this one.
#[derive(Debug, Deserialize)]
pub struct LinkRequest {
    /// The record merged away (or to be separated again).
    pub source: String,
    /// Why. Required: it is the provenance of the change.
    pub reason: String,
    /// The ids of the refusals of treatment that a person looked at (RF-5). A merge needs every refusal of the record
    /// merged away, and an unmerge every refusal recorded on the survivor since the merge; one not named stops it.
    #[serde(default)]
    pub refusals_seen: Vec<String>,
}

/// The answer to a merge or an unmerge: the link, and after a merge what did not move with it.
#[derive(Debug, Serialize)]
struct Changed {
    #[serde(flatten)]
    link: store::StoredLink,
    /// [`crate::relationships::left_behind`]; only after a merge.
    #[serde(skip_serializing_if = "Option::is_none")]
    access_not_moved: Option<Vec<crate::relationships::Kind>>,
}

/// A store error as a response: a refused merge is a 422 that also carries the machine-readable `refusal` code (and
/// `refusal_into`, the surviving record, where the refusal names one); anything else through the shared store failure.
fn failure(e: StoreError) -> Response {
    match e {
        StoreError::BadQuery(m) => {
            let mut e = ApiError::invalid(vec![m.to_string()]);
            if let Some((code, into)) = store::refusal(&m) {
                e = e.with("refusal", code);
                if let Some(into) = into {
                    e = e.with("refusal_into", into);
                }
            }
            e.into_response()
        }
        other => store_failure(&other),
    }
}

/// The shared body of merge and unmerge: authorise a create (merge) or update (unmerge) of a `PatientLink`, apply the
/// change and write its audit row in one transaction. `{id}` is `target`, the record that survives; the body's
/// `source` is the record merged away or to be separated again.
async fn change(
    ctx: &AppContext,
    agent: &Agent,
    subject: &Subject,
    headers: &HeaderMap,
    target: &str,
    request: &LinkRequest,
    merging: bool,
) -> Response {
    let purpose = match purpose_of(headers) {
        Ok(p) => p,
        Err(r) => return r.into_response(),
    };
    let (needed, action) = if merging {
        (policy::Action::Create, Action::Create)
    } else {
        (policy::Action::Update, Action::Update)
    };
    if let Err(r) = authorize(
        &ctx.pool(),
        agent,
        subject,
        Resource::PatientLink,
        needed,
        purpose,
        Some(target),
    )
    .await
    {
        return r.into_response();
    }
    let mut tx = match begin(&ctx.pool()).await {
        Ok(t) => t,
        Err(r) => return r.into_response(),
    };
    // Serialise merge/unmerge before reading the merge graph and unseen treatment refusals,
    // so a concurrent merge cannot attach another record's refusals between the check and the write.
    if let Err(e) = store::lock(&mut *tx).await {
        let _ = tx.rollback().await;
        return failure(e);
    }
    // A refusal of treatment is never carried across, or left behind, unseen: a person is asked about each one.
    let unseen = if merging {
        crate::treatment_refusals_store::unseen_on_merge(
            &mut tx,
            &request.source,
            &request.refusals_seen,
        )
        .await
    } else {
        crate::treatment_refusals_store::unseen_on_unmerge(
            &mut tx,
            target,
            &request.source,
            &request.refusals_seen,
        )
        .await
    };
    match unseen {
        Ok(ids) if ids.is_empty() => {}
        Ok(ids) => {
            let _ = tx.rollback().await;
            if let Err(r) = audit_resource(
                &ctx.pool(),
                agent,
                Access {
                    action,
                    outcome: 4,
                    purpose,
                    resource: "PatientLink",
                    patient_id: None,
                },
                serde_json::json!({ "refused": "refusals_not_seen", "refusals": ids.len() }),
            )
            .await
            {
                return r.into_response();
            }
            return ApiError::invalid(vec![
                "a refusal of treatment has not been looked at: name each in refusals_seen once a person has".to_string(),
            ])
            .with("refusal", "refusals_not_seen")
            .with("refusals_unseen", ids)
            .into_response();
        }
        Err(e) => {
            let _ = tx.rollback().await;
            return failure(e);
        }
    }
    let done = if merging {
        store::merge(&mut *tx, target, &request.source, &agent.0, &request.reason).await
    } else {
        store::unmerge(&mut *tx, target, &request.source, &agent.0, &request.reason).await
    };
    match done {
        Ok(link) => {
            // A link of the patient's own sign-in, or a proxy's, does not follow a merge: whoever merges is told (AD-52).
            let access_not_moved = if merging {
                let now = jiff::Timestamp::now().as_second();
                match crate::relationships::left_behind(&mut tx, &link.source, &link.target, now)
                    .await
                {
                    Ok(kinds) => Some(kinds),
                    Err(e) => {
                        let _ = tx.rollback().await;
                        return failure(e);
                    }
                }
            } else {
                None
            };
            if let Err(r) = audit_resource(
                &mut *tx,
                agent,
                Access {
                    action,
                    outcome: 0,
                    purpose,
                    resource: "PatientLink",
                    patient_id: Some(&link.target),
                },
                // Identifiers and the matcher's verdict, never demographics or the free-text reason.
                serde_json::json!({
                    "link": link.id,
                    "version": link.version,
                    "status": link.status,
                    "source": link.source,
                    "target": link.target,
                    "match_decision": link.match_decision,
                    "match_score": link.match_score.map(crate::audit::score_text),
                }),
            )
            .await
            {
                return r.into_response();
            }
            if let Err(r) = commit(tx).await {
                return r.into_response();
            }
            (
                if merging {
                    StatusCode::CREATED
                } else {
                    StatusCode::OK
                },
                Json(Changed {
                    link,
                    access_not_moved,
                }),
            )
                .into_response()
        }
        Err(e) => {
            let _ = tx.rollback().await;
            // A refused merge is an access worth recording: who tried to join which records.
            if matches!(
                e,
                StoreError::NotFound | StoreError::BadQuery(_) | StoreError::NotSamePerson { .. }
            ) && let Err(r) = audit_resource(
                &ctx.pool(),
                agent,
                Access {
                    action,
                    outcome: 4,
                    purpose,
                    resource: "PatientLink",
                    patient_id: None,
                },
                serde_json::json!({ "refused": e.refusal_kind() }),
            )
            .await
            {
                return r.into_response();
            }
            failure(e)
        }
    }
}

/// `POST /api/patients/{id}/merge`: merge the record named in the body into `{id}`. An administrator's act.
pub(super) async fn merge(
    State(ctx): State<AppContext>,
    Extension(agent): Extension<Agent>,
    Extension(subject): Extension<Subject>,
    headers: HeaderMap,
    Path(target): Path<String>,
    Json(request): Json<LinkRequest>,
) -> Response {
    change(&ctx, &agent, &subject, &headers, &target, &request, true).await
}

/// `POST /api/patients/{id}/unmerge`: separate a record that was merged into `{id}`. An administrator's act.
pub(super) async fn unmerge(
    State(ctx): State<AppContext>,
    Extension(agent): Extension<Agent>,
    Extension(subject): Extension<Subject>,
    headers: HeaderMap,
    Path(target): Path<String>,
    Json(request): Json<LinkRequest>,
) -> Response {
    change(&ctx, &agent, &subject, &headers, &target, &request, false).await
}

/// `GET /api/patients/{id}/links`: the merges involving this record. A clinician may read them. Audited.
pub(super) async fn list(
    State(ctx): State<AppContext>,
    Extension(agent): Extension<Agent>,
    Extension(subject): Extension<Subject>,
    headers: HeaderMap,
    Path(patient): Path<String>,
) -> Response {
    let purpose = match purpose_of(&headers) {
        Ok(p) => p,
        Err(r) => return r.into_response(),
    };
    if let Err(r) = authorize(
        &ctx.pool(),
        &agent,
        &subject,
        Resource::PatientLink,
        policy::Action::Read,
        purpose,
        Some(&patient),
    )
    .await
    {
        return r.into_response();
    }
    match store::list(&ctx.pool(), &patient).await {
        Ok(links) => {
            if let Err(r) = audit_resource(
                &ctx.pool(),
                &agent,
                Access {
                    action: Action::Read,
                    outcome: 0,
                    purpose,
                    resource: "PatientLink",
                    patient_id: Some(&patient),
                },
                serde_json::json!({ "links": links.len() }),
            )
            .await
            {
                return r.into_response();
            }
            Json(serde_json::json!({ "links": links })).into_response()
        }
        Err(e) => failure(e),
    }
}

/// Where to go on from, in `GET /api/patient-links/clashes`.
#[derive(Debug, Deserialize)]
struct ClashPage {
    /// The `next` of the answer before: groups after this survivor are looked at.
    #[serde(default)]
    after: Option<String>,
}

/// `GET /api/patient-links/clashes`: conflicting verified identifiers or birth orders in merged groups, as
/// record ids and the matcher's codes (CQ-46). For a clinical administrator; it changes nothing. Audited with the
/// counts, and in the log of each record it names (EHDS-1).
async fn clashes(
    State(ctx): State<AppContext>,
    Extension(agent): Extension<Agent>,
    Extension(subject): Extension<Subject>,
    headers: HeaderMap,
    Query(page): Query<ClashPage>,
) -> Response {
    let purpose = match purpose_of(&headers) {
        Ok(p) => p,
        Err(r) => return r.into_response(),
    };
    if let Err(r) = authorize(
        &ctx.pool(),
        &agent,
        &subject,
        Resource::PatientLink,
        policy::Action::Search,
        purpose,
        None,
    )
    .await
    {
        return r.into_response();
    }
    let report = match store::clashes(&ctx.pool(), page.after.as_deref()).await {
        Ok(r) => r,
        Err(e) => return failure(e),
    };
    let shown: Vec<&str> = report
        .clashes
        .iter()
        .flat_map(|c| [&c.survivor, &c.records[0], &c.records[1]])
        .map(String::as_str)
        .collect();
    if let Err(r) = audit_list(
        &ctx.pool(),
        &agent,
        purpose,
        "PatientLink",
        serde_json::json!({ "groups": report.groups, "clashes": report.clashes.len(), "more": report.next.is_some() }),
        "link-clashes",
        shown,
    )
    .await
    {
        return r.into_response();
    }
    Json(report).into_response()
}

/// Routes: the report across every merged group. The per-patient routes are registered with the patient's.
pub fn routes() -> Routes {
    Routes::new().add("/api/patient-links/clashes", get(clashes))
}
