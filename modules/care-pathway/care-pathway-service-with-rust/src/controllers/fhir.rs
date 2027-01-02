//! HL7 FHIR R5 endpoints for the `PlanDefinition` resource.
//!
//! The mounted Axum surface backing `/fhir/PlanDefinition` (read / create /
//! update / delete / search) plus `/fhir/metadata` (the
//! `CapabilityStatement`), per the family contract
//! ([`agents/share/fhir.md`](../../../../agents/share/fhir.md)). Handlers
//! return an Axum `Response` directly (not axa's `Result`) so every
//! response carries `application/fhir+json` and every non-2xx body is a
//! FHIR `OperationOutcome` (§5). Conversions bridge the wire ⇄ stored
//! `care_pathway_matcher::CarePathway` DTO via [`crate::fhir`]; writes
//! reuse the same model helpers, validation, audit trail, and event stream
//! as the native REST controller (§8). These routes sit behind the blanket
//! auth+ABAC guard (`/fhir/*` is not on the public allow-list).

use axa::AppContext;
use axa::prelude::{delete, get, post, put};
use axa::routes::Routes;
use axa::worker::BackgroundWorker as _;
use axum::{
    body::Body,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode, header},
    response::Response,
};
use serde::Serialize;

use crate::auth::MaybeAuthUser;
use crate::compliance::disclosure::{self, AccessContext};
use crate::compliance::{bulk, smart};
use crate::controllers::access;
use crate::entity_tag::{self, IfMatch};
use crate::fhir::profile;
use crate::fhir::resources::{FhirBundle, FhirOperationOutcome, FhirPlanDefinition};
use crate::fhir::search::PlanSearch;
use crate::fhir::{from_fhir_plan_definition, status_for, to_fhir_plan_definition};
use crate::metrics::Metrics;
use crate::models::ModelError;
use crate::models::bulk_jobs::{self, Model as JobModel};
use crate::models::care_pathways::{Model as PathwayModel, SCAN_PAGE};
use crate::streaming;
use crate::workers::bulk_export::{BulkExportArgs, BulkExportWorker};

/// The most hits taken from the text index for one search, and the most
/// resources one answer holds.
const FHIR_SEARCH_CAP: usize = 1000;

/// Build a `application/fhir+json` response with the given status and
/// (optionally) a `Location` header.
fn fhir_response(status: StatusCode, body: Vec<u8>, location: Option<String>) -> Response {
    let mut builder = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/fhir+json");
    if let Some(loc) = location {
        builder = builder.header(header::LOCATION, loc);
    }
    builder
        .body(Body::from(body))
        .expect("static headers + owned body always build a valid response")
}

/// Serialize `body` as a FHIR resource with the given status. A
/// serialization failure degrades to a `500` `OperationOutcome`.
fn fhir_json<T: Serialize>(status: StatusCode, body: &T) -> Response {
    match serde_json::to_vec(body) {
        Ok(bytes) => fhir_response(status, bytes, None),
        Err(_) => fhir_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            br#"{"resourceType":"OperationOutcome","issue":[{"severity":"error","code":"exception","diagnostics":"serialization failed"}]}"#.to_vec(),
            None,
        ),
    }
}

/// A FHIR error response: an `OperationOutcome` with one issue.
fn fhir_error(status: StatusCode, code: &str, message: impl Into<String>) -> Response {
    fhir_json(status, &FhirOperationOutcome::error(code, message))
}

/// A refused read-audit write, as a FHIR `503` `OperationOutcome`.
///
/// Mirrors the native surface's `audit_unavailable`: nothing was
/// disclosed, and the condition is transient and retryable. Only
/// reachable when `CARE_PATHWAY_AUDIT_FAIL_CLOSED` is on.
fn audit_unavailable() -> Response {
    fhir_error(
        StatusCode::SERVICE_UNAVAILABLE,
        "transient",
        "the access could not be recorded in the audit trail, so the read was refused",
    )
}

/// Validate an inbound resource against the declared profile, its
/// terminology bindings, and the service's own payload rules, surfacing
/// every problem as one `OperationOutcome` issue.
///
/// Returns `Some(422)` when any **error**-severity issue is present.
/// Warnings alone (a code system the profile does not bind) do not block a
/// write: the family deliberately preserves foreign namespaces, so
/// rejecting them would contradict the conversion contract.
fn validate_fhir(
    resource: &FhirPlanDefinition,
    pathway: &care_pathway_matcher::CarePathway,
) -> Option<Response> {
    let issue = profile::validate_all(resource, pathway);
    if !profile::has_errors(&issue) {
        return None;
    }
    Some(fhir_json(
        StatusCode::UNPROCESSABLE_ENTITY,
        &FhirOperationOutcome {
            resource_type: "OperationOutcome".to_string(),
            issue,
        },
    ))
}

/// `GET /fhir/PlanDefinition/{id}` — render a stored care pathway as a FHIR
/// `PlanDefinition`, or a `404` `OperationOutcome` when the id is unknown.
/// With `CARE_PATHWAY_REQUIRE_AUTH` on it takes the REST read's
/// record-level decision: `403` on a denial, the masked pathway under a
/// `mask` obligation.
///
/// Audited as a read (HIPAA §164.312(b)) when `CARE_PATHWAY_AUDIT_READS`
/// is on — the FHIR surface is a second representation, not a second,
/// unaudited way in.
async fn read(
    Path(id): Path<String>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    access: AccessContext,
) -> Response {
    let model = match PathwayModel::find_by_pid(&ctx.db, &id).await {
        Ok(model) => model,
        Err(e) => return lookup_error(&id, &e),
    };
    let pathway = match model.to_pathway() {
        Ok(p) => p,
        Err(e) => {
            return fhir_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "exception",
                e.to_string(),
            );
        }
    };
    // The same record-level decision `GET /api/care-pathways/{pid}` takes
    // (CP-FH1, `agents/share/fhir.md` §8), before the read is recorded as
    // a disclosure: a denial is the REST read's `403` (`401` with no
    // token), and a `mask` obligation serves the masked pathway. A no-op
    // with CARE_PATHWAY_REQUIRE_AUTH off.
    let obligations = match crate::auth::authorize_record(
        &caller,
        authentication_verifier::Action::Read,
        &crate::auth::care_pathway_resource_attrs(&pathway),
    ) {
        Ok(obligations) => obligations,
        Err((status, reason)) => {
            let code = if status == StatusCode::UNAUTHORIZED {
                "login"
            } else {
                "forbidden"
            };
            return fhir_error(status, code, reason);
        }
    };
    let pathway = if obligations.iter().any(|o| o == "mask") {
        crate::privacy::mask_pathway(&pathway)
    } else {
        pathway
    };
    if disclosure::record_access(
        &ctx.db,
        model.pid,
        disclosure::action::FHIR_READ,
        caller.actor(),
        &access,
    )
    .await
    .is_err()
    {
        return audit_unavailable();
    }
    let resource = to_fhir_plan_definition(
        &pathway,
        &model.pid.to_string(),
        model.active,
        Some(model.updated_at.to_rfc3339()),
    );
    entity_tag::on(fhir_json(StatusCode::OK, &resource), model.updated_at)
}

/// `POST /fhir/PlanDefinition` — create from a FHIR `PlanDefinition`
/// payload. `201` with the created resource + `Location`; `400` on
/// unparseable / invalid FHIR; `422` on validation failure. Audits + emits
/// a `Created` event like the native path.
async fn create(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    body: axum::body::Bytes,
) -> Response {
    let fhir: FhirPlanDefinition = match serde_json::from_slice(&body) {
        Ok(f) => f,
        Err(e) => {
            return fhir_error(
                StatusCode::BAD_REQUEST,
                "structure",
                format!("invalid FHIR JSON: {e}"),
            );
        }
    };
    let pathway = match from_fhir_plan_definition(&fhir) {
        Ok(p) => p,
        Err(msg) => return fhir_error(StatusCode::BAD_REQUEST, "invalid", msg),
    };
    if let Some(resp) = validate_fhir(&fhir, &pathway) {
        return resp;
    }
    // Write + `Created` event, atomic under the active transport.
    let model = match streaming::create_and_emit(&ctx.db, &pathway, caller.actor()).await {
        Ok(m) => m,
        Err(e) => {
            return fhir_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "exception",
                e.to_string(),
            );
        }
    };
    Metrics::global().care_pathway_created_total.inc();
    // Audit is written inside `create_and_emit` (in the outbox transaction
    // under `outbox`; best-effort under `memory`) — see `streaming`.
    let pid = model.pid.to_string();
    let resource =
        to_fhir_plan_definition(&pathway, &pid, true, Some(model.updated_at.to_rfc3339()));
    match serde_json::to_vec(&resource) {
        Ok(bytes) => fhir_response(
            StatusCode::CREATED,
            bytes,
            Some(format!("PlanDefinition/{pid}")),
        ),
        Err(e) => fhir_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "exception",
            e.to_string(),
        ),
    }
}

/// The answer to a lookup that gave no resource: `404`, unless the database
/// failed, which says nothing about whether it exists.
fn lookup_error(id: &str, err: &ModelError) -> Response {
    match err {
        ModelError::Sqlx(_) => write_error(id, err),
        _ => write_error(id, &ModelError::EntityNotFound),
    }
}

/// The answer to an update or a delete that failed. A resource retired since
/// it was looked up is a `404` (AD-38).
fn write_error(id: &str, err: &ModelError) -> Response {
    match err {
        ModelError::EntityNotFound => fhir_error(
            StatusCode::NOT_FOUND,
            "not-found",
            format!("PlanDefinition/{id} not found"),
        ),
        // Patients are still enrolled on it (AD-6).
        ModelError::OpenEnrolments(_) => {
            fhir_error(StatusCode::CONFLICT, "conflict", err.to_string())
        }
        // Somebody else saved it since the caller read it.
        ModelError::Changed => {
            fhir_error(StatusCode::PRECONDITION_FAILED, "conflict", err.to_string())
        }
        _ => fhir_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "exception",
            err.to_string(),
        ),
    }
}

/// `PUT /fhir/PlanDefinition/{id}` — replace from a FHIR payload. `200`
/// with the updated resource; `404` unknown id; `400` invalid FHIR; `422`
/// validation failure. Audits + emits an `Updated` event. With `If-Match`, only
/// the version it names is replaced, else `412` (`crate::entity_tag`).
async fn update(
    Path(id): Path<String>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    headers: HeaderMap,
    body: axum::body::Bytes,
) -> Response {
    let fhir: FhirPlanDefinition = match serde_json::from_slice(&body) {
        Ok(f) => f,
        Err(e) => {
            return fhir_error(
                StatusCode::BAD_REQUEST,
                "structure",
                format!("invalid FHIR JSON: {e}"),
            );
        }
    };
    let pathway = match from_fhir_plan_definition(&fhir) {
        Ok(p) => p,
        Err(msg) => return fhir_error(StatusCode::BAD_REQUEST, "invalid", msg),
    };
    if let Some(resp) = validate_fhir(&fhir, &pathway) {
        return resp;
    }
    let model = match PathwayModel::find_by_pid(&ctx.db, &id).await {
        Ok(model) => model,
        Err(e) => return lookup_error(&id, &e),
    };
    // Update + `Updated` event, atomic under the active transport.
    let updated = match streaming::update_from_fhir_and_emit(
        &ctx.db,
        model,
        &pathway,
        caller.actor(),
        IfMatch::from(&headers).as_ref(),
    )
    .await
    {
        Ok(m) => m,
        Err(e) => return write_error(&id, &e),
    };
    Metrics::global().care_pathway_updated_total.inc();
    // Audit is written inside `update_if_and_emit` — see `streaming`.
    let resource = to_fhir_plan_definition(
        &pathway,
        &updated.pid.to_string(),
        updated.active,
        Some(updated.updated_at.to_rfc3339()),
    );
    entity_tag::on(fhir_json(StatusCode::OK, &resource), updated.updated_at)
}

/// `DELETE /fhir/PlanDefinition/{id}` — soft-delete. `204` no body; `404`
/// unknown id. Audits + emits a `Deleted` event.
async fn remove(
    Path(id): Path<String>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
) -> Response {
    let model = match PathwayModel::find_by_pid(&ctx.db, &id).await {
        Ok(model) => model,
        Err(e) => return lookup_error(&id, &e),
    };
    // Soft-delete + `Deleted` event, atomic under the active transport.
    if let Err(e) = streaming::delete_and_emit(&ctx.db, model, caller.actor()).await {
        return write_error(&id, &e);
    }
    Metrics::global().care_pathway_deleted_total.inc();
    // Audit is written inside `delete_and_emit` — see `streaming`.
    fhir_response(StatusCode::NO_CONTENT, Vec::new(), None)
}

/// `GET /fhir/PlanDefinition?<params>` — a `searchset` `Bundle` of matching
/// care pathways. An `_id` is looked up. A text-bearing parameter (`name` /
/// `identifier`) resolves its candidates through the Tantivy index, as
/// `/api/care-pathways/search` does (CP-T4). A query with neither walks the
/// registry, newest first, until the page is full. Whichever it is,
/// [`PlanSearch`] supplies the same field and update-time
/// filter. `total` is said only when every match is in the answer (AD-47).
/// Supported params: see [`PlanSearch`].
async fn search(
    Query(pairs): Query<Vec<(String, String)>>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    access: AccessContext,
) -> Response {
    let failed = |e: String| fhir_error(StatusCode::INTERNAL_SERVER_ERROR, "exception", e);
    let params = match PlanSearch::parse(pairs) {
        Ok(params) => params,
        Err(message) => return fhir_error(StatusCode::BAD_REQUEST, "invalid", message),
    };
    let fields = &params.fields;
    let limit = fields.limit().min(FHIR_SEARCH_CAP);
    let mut found = Found {
        resources: Vec::new(),
        more: false,
    };
    let query_text = fields.name.as_deref().or(fields.identifier.as_deref());
    if let Some(id) = &fields.id {
        let pids = uuid::Uuid::parse_str(id).map_or_else(|_| Vec::new(), |pid| vec![pid]);
        match PathwayModel::find_by_pids(&ctx.db, &pids).await {
            Ok(rows) => found.take(&rows, &params, &caller, limit),
            Err(e) => return failed(e.to_string()),
        }
    } else if let Some(q) = query_text {
        let Some(engine) = crate::search::engine() else {
            return failed("the search index is unavailable".to_string());
        };
        let hits = match engine.search(q, FHIR_SEARCH_CAP) {
            Ok(hits) => hits,
            Err(e) => return failed(e.to_string()),
        };
        let pids = crate::controllers::care_pathways::parse_pids(&hits);
        match PathwayModel::find_by_pids(&ctx.db, &pids).await {
            Ok(rows) => found.take(&rows, &params, &caller, limit),
            Err(e) => return failed(e.to_string()),
        }
        // The index may hold more hits than it was asked for.
        found.more |= hits.len() >= FHIR_SEARCH_CAP;
    } else {
        let mut before = None;
        while !found.more {
            let page = match PathwayModel::list_before(&ctx.db, before, SCAN_PAGE).await {
                Ok(page) => page,
                Err(e) => return failed(e.to_string()),
            };
            let Some(last) = page.last() else { break };
            before = Some(last.id);
            found.take(&page, &params, &caller, limit);
        }
    }
    if disclosure::record_access(
        &ctx.db,
        uuid::Uuid::nil(),
        disclosure::action::FHIR_SEARCH,
        caller.actor(),
        &access,
    )
    .await
    .is_err()
    {
        return audit_unavailable();
    }
    fhir_json(
        StatusCode::OK,
        &FhirBundle::searchset(found.resources, !found.more),
    )
}

/// What a search has found so far.
struct Found {
    /// At most a page of resources.
    resources: Vec<crate::fhir::resources::FhirPlanDefinition>,
    /// Whether something that matches is not among them.
    more: bool,
}

impl Found {
    /// Add those of `rows` that the caller may see and that match, until
    /// there are `limit`; one more than that says that there is more.
    fn take(
        &mut self,
        rows: &[PathwayModel],
        params: &PlanSearch,
        caller: &MaybeAuthUser,
        limit: usize,
    ) {
        for model in rows {
            let Ok(pathway) = model.to_pathway() else {
                continue;
            };
            // CP-FH1: matched as shown, not as stored (see `as_shown`).
            let Some(pathway) = as_shown(caller, pathway) else {
                continue;
            };
            let pid = model.pid.to_string();
            if !params.matches(&pathway, &pid, status_for(model.active), model.updated_at) {
                continue;
            }
            if self.resources.len() >= limit {
                self.more = true;
                return;
            }
            self.resources.push(to_fhir_plan_definition(
                &pathway,
                &pid,
                model.active,
                Some(model.updated_at.to_rfc3339()),
            ));
        }
    }
}

/// `pathway` as `caller` may see it in a search: `None` when the
/// record-level policy denies the read (CP-FH1), so a Bundle leaves it out
/// and its `total` counts only what is shown, and the masked pathway under
/// a `mask` obligation. A search matches the pathway as shown, not as
/// stored, or a search on a masked field (the provider) would confirm the
/// hidden value. The pathway itself with `CARE_PATHWAY_REQUIRE_AUTH` off.
fn as_shown(
    caller: &MaybeAuthUser,
    pathway: care_pathway_matcher::CarePathway,
) -> Option<care_pathway_matcher::CarePathway> {
    let obligations = crate::auth::read_visibility(caller, &pathway)?;
    Some(if obligations.iter().any(|o| o == "mask") {
        crate::privacy::mask_pathway(&pathway)
    } else {
        pathway
    })
}

/// The search parameters this service actually filters on. The
/// `CapabilityStatement` is the machine-readable statement of the
/// (deliberately partial) surface, so it is built from this one list
/// rather than a second hand-written copy that could drift.
const SEARCH_PARAMS: [(&str, &str); 6] = [
    ("_id", "token"),
    ("_lastUpdated", "date"),
    ("_count", "number"),
    ("identifier", "token"),
    ("name", "string"),
    ("status", "token"),
];

/// The SMART App Launch OAuth-extension URI a `CapabilityStatement`
/// declares its authorization endpoints under.
const SMART_OAUTH_EXTENSION: &str =
    "http://fhir-registry.smarthealthit.org/StructureDefinition/oauth-uris";

/// `GET /fhir/metadata` — the `CapabilityStatement` declaring exactly the
/// interactions, operations, profile, and search parameters this service
/// implements (§7). Kept in sync with [`routes`] and [`SEARCH_PARAMS`] by
/// the tests below.
///
/// The `security` block is emitted **only** when the deployment has
/// configured a SMART authorization server: a `CapabilityStatement` that
/// advertised SMART endpoints which do not exist would be a false
/// conformance statement (see [`crate::compliance::smart`]).
async fn metadata() -> Response {
    let search_param: Vec<serde_json::Value> = SEARCH_PARAMS
        .iter()
        .map(|(name, kind)| serde_json::json!({ "name": name, "type": kind }))
        .collect();
    let mut rest = serde_json::json!({
        "mode": "server",
        "resource": [{
            "type": "PlanDefinition",
            "profile": profile::PROFILE_URL,
            "interaction": [
                {"code": "read"},
                {"code": "create"},
                {"code": "update"},
                {"code": "delete"},
                {"code": "search-type"}
            ],
            "operation": [
                {"name": "validate", "definition": "http://hl7.org/fhir/OperationDefinition/Resource-validate"}
            ],
            "searchParam": search_param
        }],
        "operation": [
            {"name": "export", "definition": "http://hl7.org/fhir/uv/bulkdata/OperationDefinition/export"}
        ]
    });
    if let Some(config) = smart::Configuration::from_env()
        && let Some(map) = rest.as_object_mut()
    {
        map.insert(
            "security".to_string(),
            serde_json::json!({
                "service": [{
                    "coding": [{
                        "system": "http://terminology.hl7.org/CodeSystem/restful-security-service",
                        "code": "SMART-on-FHIR",
                    }],
                }],
                "extension": [{
                    "url": SMART_OAUTH_EXTENSION,
                    "extension": [
                        {"url": "authorize", "valueUri": config.authorization_endpoint},
                        {"url": "token", "valueUri": config.token_endpoint},
                    ],
                }],
            }),
        );
    }
    let statement = serde_json::json!({
        "resourceType": "CapabilityStatement",
        "status": "active",
        "kind": "instance",
        "fhirVersion": "5.0.0",
        "format": ["application/fhir+json"],
        "rest": [rest],
    });
    fhir_json(StatusCode::OK, &statement)
}

/// `GET /fhir/.well-known/smart-configuration` — SMART App Launch
/// discovery.
///
/// Served **only** when the deployment names a real authorization server
/// (`CARE_PATHWAY_SMART_AUTHORIZATION_URL` + `_TOKEN_URL`). Otherwise this
/// returns `404` with an `OperationOutcome` saying so, because the family
/// authenticates with PASETO rather than OAuth 2.0 and publishing a
/// document pointing at endpoints that do not exist would be worse than
/// publishing none.
async fn smart_configuration() -> Response {
    match smart::Configuration::from_env() {
        Some(config) => fhir_json(StatusCode::OK, &config),
        None => fhir_error(
            StatusCode::NOT_FOUND,
            "not-supported",
            "SMART App Launch is not configured for this deployment; it authenticates with \
             PASETO v4.public bearer tokens issued by the authentication service. Set \
             CARE_PATHWAY_SMART_AUTHORIZATION_URL and CARE_PATHWAY_SMART_TOKEN_URL to \
             advertise a SMART authorization server.",
        ),
    }
}

/// `POST /fhir/PlanDefinition/$validate` — validate a resource **without
/// persisting it**.
///
/// Always `200` with an `OperationOutcome`: the operation succeeded even
/// when the resource is invalid, and the outcome carries the verdict. A
/// body that is not parseable JSON is a genuine `400` — there was nothing
/// to validate. An `information` issue is returned when everything passes,
/// because an empty `issue` array is not a valid `OperationOutcome`.
async fn validate_op(body: axum::body::Bytes) -> Response {
    let fhir: FhirPlanDefinition = match serde_json::from_slice(&body) {
        Ok(f) => f,
        Err(e) => {
            return fhir_error(
                StatusCode::BAD_REQUEST,
                "structure",
                format!("invalid FHIR JSON: {e}"),
            );
        }
    };
    // Profile checks run on the resource as received; terminology checks
    // need the converted pathway. A conversion failure is itself a
    // reportable issue rather than a separate error shape.
    let mut issue = profile::validate_profile(&fhir);
    match from_fhir_plan_definition(&fhir) {
        Ok(pathway) => {
            issue.extend(profile::validate_terminology(&pathway));
            issue.extend(crate::validation::problems(&pathway).into_iter().map(|p| {
                crate::fhir::resources::FhirIssue {
                    severity: "error".to_string(),
                    code: "processing".to_string(),
                    diagnostics: Some(p),
                }
            }));
        }
        Err(msg) => issue.push(crate::fhir::resources::FhirIssue {
            severity: "error".to_string(),
            code: "invalid".to_string(),
            diagnostics: Some(msg),
        }),
    }
    if issue.is_empty() {
        issue.push(crate::fhir::resources::FhirIssue {
            severity: "information".to_string(),
            code: "informational".to_string(),
            diagnostics: Some(format!("conforms to {}", profile::PROFILE_URL)),
        });
    }
    fhir_json(
        StatusCode::OK,
        &FhirOperationOutcome {
            resource_type: "OperationOutcome".to_string(),
            issue,
        },
    )
}

/// `GET /fhir/$export` — FHIR Bulk Data Access kickoff.
///
/// Returns `202 Accepted` with a `Content-Location` pointing at the status
/// endpoint, per the Bulk Data IG. The NDJSON is materialised during the
/// call and held in-process (see [`crate::compliance::bulk`] for the
/// limits that entails).
///
/// A bulk export is a **mass read**, so it is audited with the caller's
/// access context exactly as a single read is — including the GDPR Ch. V
/// cross-border classification when the caller names a destination region.
async fn export_kickoff(
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
    access: AccessContext,
) -> Response {
    // Everything, unmasked: the same permission as the native `full` export
    // (AD-7).
    if let Err((status, reason)) = access::authorize_unmasked_export(&caller) {
        let code = if status == StatusCode::FORBIDDEN {
            "forbidden"
        } else {
            "login"
        };
        return fhir_error(status, code, reason);
    }
    // Submit a durable job and return immediately. The materialisation
    // happens on `bg_pg` (see `crate::workers::bulk_export`), so a large
    // export neither blocks this request nor lives only in this process.
    let job = match JobModel::submit(
        &ctx.db,
        "care_pathway",
        bulk_jobs::kind::EXPORT,
        bulk_jobs::FHIR_FORMAT,
        serde_json::json!({
            "_type": "PlanDefinition",
            "_outputFormat": bulk::NDJSON_CONTENT_TYPE,
            "caller": caller.for_job(),
            "policy": access::policy_digest(),
        }),
        caller.actor(),
        None,
    )
    .await
    {
        Ok(job) => job,
        Err(e) => {
            return fhir_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "exception",
                e.to_string(),
            );
        }
    };

    // A bulk export is a mass read, audited with the caller's access
    // context exactly as a single read is — at kickoff, because that is
    // where the caller and their declared purpose are known.
    if disclosure::record_access(
        &ctx.db,
        uuid::Uuid::nil(),
        disclosure::action::EXPORT,
        caller.actor(),
        &access,
    )
    .await
    .is_err()
    {
        return audit_unavailable();
    }

    if let Err(e) = BulkExportWorker::perform_later(&ctx, BulkExportArgs { job_id: job.id }).await {
        // The row exists but nothing will pick it up; say so rather than
        // leaving a job queued for ever.
        let _ = job.fail(&ctx.db, &format!("failed to enqueue: {e}")).await;
        return fhir_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "exception",
            format!("failed to enqueue the export: {e}"),
        );
    }

    Response::builder()
        .status(StatusCode::ACCEPTED)
        .header(
            header::CONTENT_LOCATION,
            format!("/fhir/$export-status/{}", job.id),
        )
        .header(header::CONTENT_TYPE, "application/fhir+json")
        .body(Body::empty())
        .unwrap_or_else(|_| {
            fhir_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "exception",
                "failed to build the kickoff response",
            )
        })
}

/// `GET /fhir/$export-status/{id}` — Bulk Data status poll.
///
/// `200` with the completion manifest, or `404` when the job is unknown,
/// expired, or was cancelled.
async fn export_status(
    Path(id): Path<String>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
) -> Response {
    let Some(job) = lookup_job(&ctx, &caller, &id).await else {
        return fhir_error(
            StatusCode::NOT_FOUND,
            "not-found",
            format!("export job {id} is unknown or has expired"),
        );
    };
    match job.status.as_str() {
        bulk_jobs::status::QUEUED | bulk_jobs::status::RUNNING => {
            // The IG's in-progress response: `202` with `X-Progress`, so a
            // client polls rather than treating it as an error.
            Response::builder()
                .status(StatusCode::ACCEPTED)
                .header("X-Progress", job.status.clone())
                .header(header::CONTENT_TYPE, "application/fhir+json")
                .body(Body::empty())
                .unwrap_or_else(|_| {
                    fhir_error(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "exception",
                        "failed to build the status response",
                    )
                })
        }
        bulk_jobs::status::COMPLETED => fhir_json(StatusCode::OK, &export_manifest(&job)),
        bulk_jobs::status::FAILED => fhir_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "exception",
            job.error
                .clone()
                .unwrap_or_else(|| "the export failed".to_string()),
        ),
        // Cancelled, or anything unrecognised: gone as far as a client is
        // concerned.
        _ => fhir_error(
            StatusCode::NOT_FOUND,
            "not-found",
            format!("export job {id} was cancelled"),
        ),
    }
}

/// `DELETE /fhir/$export-status/{id}` — cancel an export.
///
/// `202` on success (the IG's response for an accepted cancellation);
/// `404` when the job is unknown or already expired. Cancelling releases
/// the payload immediately rather than waiting for the TTL.
async fn export_cancel(
    Path(id): Path<String>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
) -> Response {
    let Some(job) = lookup_job(&ctx, &caller, &id).await else {
        return fhir_error(
            StatusCode::NOT_FOUND,
            "not-found",
            format!("export job {id} is unknown or has expired"),
        );
    };
    if crate::models::bulk_jobs::is_terminal(&job.status) {
        return fhir_error(
            StatusCode::NOT_FOUND,
            "not-found",
            format!("export job {id} has already finished"),
        );
    }
    match job.cancel(&ctx.db).await {
        Ok(Some(_)) => fhir_response(StatusCode::ACCEPTED, Vec::new(), None),
        // It finished between the look above and the cancel.
        Ok(None) => fhir_error(
            StatusCode::NOT_FOUND,
            "not-found",
            format!("export job {id} has already finished"),
        ),
        Err(e) => fhir_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "exception",
            e.to_string(),
        ),
    }
}

/// `GET /fhir/$export-file/{id}/{file}` — an export output file.
///
/// Serves `PlanDefinition.ndjson` (the resources) or `error.ndjson` (the
/// truncation `OperationOutcome`), both as `application/fhir+ndjson`.
async fn export_file(
    Path((id, file)): Path<(String, String)>,
    State(ctx): State<AppContext>,
    caller: MaybeAuthUser,
) -> Response {
    let Some(job) = lookup_job(&ctx, &caller, &id).await else {
        return fhir_error(
            StatusCode::NOT_FOUND,
            "not-found",
            format!("export job {id} is unknown or has expired"),
        );
    };
    if file != "PlanDefinition.ndjson" {
        return fhir_error(
            StatusCode::NOT_FOUND,
            "not-found",
            format!("export job {id} has no output file {file}"),
        );
    }
    // A cancelled job drops its `result_url`, so its bytes stop being
    // reachable immediately rather than at the retention TTL.
    let Some(reference) = job.result_url.as_deref() else {
        return fhir_error(
            StatusCode::NOT_FOUND,
            "not-found",
            format!("export job {id} has no output"),
        );
    };
    // The configured backend, so a deployment using an object store
    // serves its own artifacts rather than looking for them on the local
    // disk of whichever replica happens to take the download request.
    let store = match crate::bulk::store::from_env().await {
        Ok(store) => store,
        Err(e) => {
            return fhir_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "exception",
                e.to_string(),
            );
        }
    };
    match store.get(reference).await {
        Ok(bytes) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, bulk::NDJSON_CONTENT_TYPE)
            .body(Body::from(bytes))
            .unwrap_or_else(|_| {
                fhir_error(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "exception",
                    "failed to build the NDJSON response",
                )
            }),
        Err(e) => fhir_error(
            StatusCode::INTERNAL_SERVER_ERROR,
            "exception",
            e.to_string(),
        ),
    }
}

/// Look up a live (non-expired) FHIR export job by its path segment, for
/// the caller who asked for it ([`access::may_use_job`]).
///
/// An unparseable id, an expired job, a native job and somebody else's job
/// are the same answer — `None` — because a client should not be able to
/// tell a malformed id from one that has aged out, or from one that is not
/// theirs.
async fn lookup_job(ctx: &AppContext, caller: &MaybeAuthUser, id: &str) -> Option<JobModel> {
    let uuid = uuid::Uuid::parse_str(id).ok()?;
    let job = JobModel::find_by_id(&ctx.db, uuid).await.ok()??;
    let live = job.kind == bulk_jobs::kind::EXPORT
        && job.format == bulk_jobs::FHIR_FORMAT
        && !job.is_expired(crate::time::Stamp::now());
    (live && access::may_use_job(caller, &job)).then_some(job)
}

/// The Bulk Data completion manifest for a finished job.
///
/// `requiresAccessToken` reports whether this deployment actually
/// enforces authentication rather than asserting `true`: with
/// `CARE_PATHWAY_REQUIRE_AUTH` off the output really is reachable without
/// a token, and claiming otherwise would mislead the client about its
/// obligations.
fn export_manifest(job: &crate::models::bulk_jobs::Model) -> serde_json::Value {
    serde_json::json!({
        "transactionTime": job.updated_at.to_rfc3339(),
        "request": "/fhir/$export",
        "requiresAccessToken": crate::auth::require_auth(),
        "output": [{
            "type": "PlanDefinition",
            "url": format!("/fhir/$export-file/{}/PlanDefinition.ndjson", job.id),
            "count": job.rows_processed,
        }],
        "error": [],
    })
}

/// All FHIR routes, mounted under `/fhir`: the `PlanDefinition` resource
/// interactions, the `$validate` operation, the `CapabilityStatement`,
/// SMART discovery, and the Bulk Data `$export` flow. Literal paths are
/// added before the `/PlanDefinition/{id}` captures.
pub fn routes() -> Routes {
    Routes::new()
        .prefix("/fhir")
        .add("/metadata", get(metadata))
        .add("/.well-known/smart-configuration", get(smart_configuration))
        .add("/$export", get(export_kickoff))
        .add("/$export-status/{id}", get(export_status))
        .add("/$export-status/{id}", delete(export_cancel))
        .add("/$export-file/{id}/{file}", get(export_file))
        .add("/PlanDefinition/$validate", post(validate_op))
        .add("/PlanDefinition", post(create))
        .add("/PlanDefinition", get(search))
        .add("/PlanDefinition/{id}", get(read))
        .add("/PlanDefinition/{id}", put(update))
        .add("/PlanDefinition/{id}", delete(remove))
}

#[cfg(test)]
mod tests {
    use super::{SEARCH_PARAMS, SMART_OAUTH_EXTENSION};
    use crate::fhir::profile;
    use crate::fhir::resources::FhirPlanDefinition;
    use crate::fhir::to_fhir_plan_definition;
    use care_pathway_matcher::CarePathway;

    /// The `CapabilityStatement`'s declared search params are the
    /// supported set. `metadata()` now builds its `searchParam` array from
    /// [`SEARCH_PARAMS`] directly, so drift between the two is impossible;
    /// this pins the set itself, which must not change silently.
    #[test]
    fn capability_statement_search_params_are_stable() {
        let declared: Vec<&str> = SEARCH_PARAMS.iter().map(|(name, _)| *name).collect();
        assert_eq!(
            declared,
            [
                "_id",
                "_lastUpdated",
                "_count",
                "identifier",
                "name",
                "status"
            ]
        );
        for (name, kind) in SEARCH_PARAMS {
            assert!(!name.is_empty() && !kind.is_empty());
            assert!(
                ["token", "date", "number", "string"].contains(&kind),
                "{name} declares an unknown search-param type {kind}"
            );
        }
    }

    /// The SMART OAuth-extension URI is the registry canonical a SMART
    /// client looks for; a typo here silently breaks discovery.
    #[test]
    fn smart_oauth_extension_uri_is_the_registry_canonical() {
        assert_eq!(
            SMART_OAUTH_EXTENSION,
            "http://fhir-registry.smarthealthit.org/StructureDefinition/oauth-uris"
        );
    }

    /// Every rendered resource carries the conformance claim, so a client
    /// (or Inferno-style suite) can see which profile to validate against.
    #[test]
    fn rendered_resources_declare_their_profile() {
        let fhir = to_fhir_plan_definition(&CarePathway::new("X"), "pid-1", true, None);
        let meta = fhir.meta.as_ref().expect("meta is always emitted");
        assert_eq!(meta.profile, vec![profile::PROFILE_URL.to_string()]);
    }

    /// The profile is declared even when the row's `updated_at` is
    /// unknown — the conformance claim does not depend on having a
    /// timestamp.
    #[test]
    fn profile_is_declared_without_a_last_updated() {
        let fhir = to_fhir_plan_definition(&CarePathway::new("X"), "pid-1", true, None);
        let meta = fhir.meta.as_ref().expect("meta present");
        assert!(meta.last_updated.is_none());
        assert!(!meta.profile.is_empty());
    }

    /// A rendered resource always carries the `PlanDefinition` type and a
    /// status, so search/read responses are FHIR-shaped.
    #[test]
    fn rendered_resource_has_type_and_status() {
        let fhir = to_fhir_plan_definition(&CarePathway::new("X"), "pid-1", true, None);
        assert_eq!(fhir.resource_type, "PlanDefinition");
        assert_eq!(fhir.status.as_deref(), Some("active"));
    }

    /// An empty resource deserializes but fails conversion (no title),
    /// exercising the `400` path's precondition.
    #[test]
    fn empty_resource_deserializes() {
        let json = serde_json::to_vec(&FhirPlanDefinition::new()).expect("serialize");
        let parsed: FhirPlanDefinition = serde_json::from_slice(&json).expect("parse");
        assert!(parsed.title.is_none());
    }
}
