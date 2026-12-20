//! Routes and middleware.

use crate::cards::Response as Cards;
use crate::config::Config;
use crate::feedback::{self, Feedback};
use crate::hooks::{Request as HookRequest, ServiceInfo};
use crate::knowledge::{self, Knowledge};
use crate::refusal::Refusal;
use crate::services;
use axa::config::{Config as Plumbing, Defaults};
use axa::extract::{Json, Path};
use axa::routes::AppRoutes;
use axa::{AppContext, Environment};
use axum::Router;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::{get, post};
use clinical_decision_support_engine::news2::{self, News2, Observations};
use clinical_decision_support_engine::rule::{Evaluation, Facts, Rule};
use jiff::Timestamp;
use serde::Serialize;
use std::sync::Arc;

/// Largest request body.
const BODY_LIMIT: usize = 2_097_152;
/// Longest a request may take, in seconds.
const TIMEOUT: u64 = 30;

/// axa's settings. They are fixed here, not read from the environment, so that no variable can open the service to pages
/// of other origins while callers are not authenticated (SE-1).
///
/// # Errors
///
/// When axa refuses them, which a test would show.
pub fn plumbing() -> axa::Result<Plumbing> {
    let defaults = Defaults {
        database: "",
        body_limit: BODY_LIMIT,
        request_timeout_seconds: Some(TIMEOUT),
        cors_origins: Some(&[]),
        hsts: Some(false),
        compression: Some(false),
        ..Defaults::default()
    };
    Plumbing::from_lookup(&Environment::Production, &defaults, |_| None)
}

struct Shared {
    config: Config,
    rules: Vec<Rule>,
}

#[derive(Serialize)]
struct Discovery {
    services: Vec<ServiceInfo>,
}

/// The whole application.
///
/// # Errors
///
/// When a rule file is not valid.
pub fn router(config: Config) -> axa::Result<Router> {
    let shared = Arc::new(Shared {
        config,
        rules: knowledge::rules().map_err(axa::Error::wrap)?,
    });
    let plumbing = plumbing()?;
    let http = plumbing.http.clone();
    let health = AppRoutes::empty()
        .add_route(axa::health::routes())
        .into_router(AppContext::new(Environment::Production, (), plumbing));
    let router = Router::new()
        .route("/cds-services", get(discover))
        .route("/cds-services/{id}", post(call))
        .route("/cds-services/{id}/feedback", post(store_feedback))
        .route("/api/site", get(site))
        .route("/api/knowledge", get(list_knowledge))
        .route("/api/news2", post(score_news2))
        .route("/api/rules/{id}/evaluate", post(evaluate_rule))
        .with_state(shared)
        .merge(health)
        .fallback(|| async { Refusal::not_found("there is nothing at this path") })
        // The native API is versioned by the Accepts-version header, never by the path. Only /api is.
        .layer(middleware::from_fn(axa::versioning::require_version_mw));
    // Outermost, so that axa's own refusals are not stored either.
    Ok(axa::middleware::apply(router, &http)?.layer(middleware::from_fn(no_store)))
}

async fn no_store(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// What this deployment says about itself.
#[derive(Serialize)]
struct Site {
    /// Null until the site names one.
    clinical_safety_officer: Option<String>,
}

async fn site(State(shared): State<Arc<Shared>>) -> Json<Site> {
    Json(Site {
        clinical_safety_officer: shared.config.clinical_safety_officer.clone(),
    })
}

async fn discover() -> Json<Discovery> {
    Json(Discovery {
        services: services::all(),
    })
}

async fn call(
    Path(id): Path<String>,
    Json(request): Json<HookRequest>,
) -> Result<Json<Cards>, Refusal> {
    let result = services::call(&id, &request, Timestamp::now());
    // The hook instance ties this line to the client's own log. Nothing about the patient is logged.
    let instance = request.hook_instance;
    match &result {
        Ok(r) => {
            let cards: Vec<_> = r.cards.iter().map(|c| c.uuid.to_string()).collect();
            tracing::info!(service = id, %instance, ?cards, "answered");
        }
        Err(e) => tracing::warn!(service = id, %instance, status = e.status.as_u16(), "refused"),
    }
    result.map(Json)
}

async fn store_feedback(
    State(shared): State<Arc<Shared>>,
    Path(id): Path<String>,
    Json(body): Json<Feedback>,
) -> Result<StatusCode, Refusal> {
    if !services::all().iter().any(|s| s.id == id) {
        return Err(Refusal::not_found(
            "there is no decision support service with this id",
        ));
    }
    let Some(path) = shared.config.feedback_file.clone() else {
        return Err(Refusal {
            status: StatusCode::NOT_IMPLEMENTED,
            detail: "this deployment does not store feedback (CDS_FEEDBACK_FILE is not set)".into(),
        });
    };
    let stored =
        tokio::task::spawn_blocking(move || feedback::record(&path, &id, &body, Timestamp::now()))
            .await;
    stored.unwrap_or_else(|_| {
        Err(Refusal {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            detail: "the feedback was not stored".into(),
        })
    })?;
    Ok(StatusCode::OK)
}

async fn list_knowledge(State(shared): State<Arc<Shared>>) -> Json<Vec<Knowledge>> {
    Json(knowledge::all(&shared.rules))
}

async fn score_news2(Json(body): Json<Observations>) -> Result<Json<News2>, Refusal> {
    Ok(Json(news2::score(&body)))
}

async fn evaluate_rule(
    State(shared): State<Arc<Shared>>,
    Path(id): Path<String>,
    Json(facts): Json<Facts>,
) -> Result<Json<Evaluation>, Refusal> {
    let rule = shared
        .rules
        .iter()
        .find(|r| r.id == id)
        .ok_or_else(|| Refusal::not_found("there is no such rule"))?;
    Ok(Json(rule.evaluate(&facts)))
}
