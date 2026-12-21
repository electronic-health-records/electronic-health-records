//! Routes and middleware.

use crate::config::Config;
use crate::refusal::Refusal;
use axa::config::{Config as Plumbing, Defaults};
use axa::extract::Json;
use axa::routes::AppRoutes;
use axa::{AppContext, Environment};
use axum::Router;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, header};
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::{get, post};
use intensive_care_unit_scores::bundle::{self, Day, Summary};
use intensive_care_unit_scores::cam_icu::{self, CamIcu, CamIcuInput};
use intensive_care_unit_scores::flowsheet::{self, Reading};
use intensive_care_unit_scores::sofa::{self, Sofa, SofaInput};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Largest request body.
const BODY_LIMIT: usize = 2_097_152;
/// Longest a request may take, in seconds.
const TIMEOUT: u64 = 30;
/// Most readings one request may carry.
pub const MAX_READINGS: usize = 10_000;

/// axa's settings. They are fixed here, not read from the environment, so that no variable can open the service to
/// pages of other origins while callers are not authenticated.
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
}

/// The whole application.
///
/// # Errors
///
/// When axa refuses its settings.
pub fn router(config: Config) -> axa::Result<Router> {
    let shared = Arc::new(Shared { config });
    let plumbing = plumbing()?;
    let http = plumbing.http.clone();
    let health = AppRoutes::empty()
        .add_route(axa::health::routes())
        .into_router(AppContext::new(Environment::Production, (), plumbing));
    let router = Router::new()
        .route("/api/site", get(site))
        .route("/api/tables", get(tables))
        .route("/api/sofa", post(score_sofa))
        .route("/api/cam-icu", post(screen_cam_icu))
        .route("/api/bundle", post(summarise_bundle))
        .route("/api/flowsheet/charted", post(chart))
        .with_state(shared)
        .merge(health)
        .fallback(|| async { Refusal::not_found("there is nothing at this path") })
        // The API is versioned by the Accepts-version header, never by the path. Only /api is.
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

/// Which tables the answers follow, and what is not built, so that a screen can say so.
#[derive(Serialize)]
struct Tables {
    sofa: &'static str,
    cam_icu: &'static str,
    not_built: &'static [&'static str],
}

async fn tables() -> Json<Tables> {
    Json(Tables {
        sofa: sofa::TABLE,
        cam_icu: "CAM-ICU (Ely 2001) with RASS (Sessler 2002), adult patients",
        not_built: &[
            "SOFA-2 (2025)",
            "APACHE",
            "paediatric scores",
            "storage",
            "device integration",
            "alerts",
        ],
    })
}

async fn score_sofa(Json(input): Json<SofaInput>) -> Json<Sofa> {
    Json(sofa::score(&input))
}

async fn screen_cam_icu(Json(input): Json<CamIcuInput>) -> Json<CamIcu> {
    Json(cam_icu::screen(&input))
}

async fn summarise_bundle(Json(day): Json<Day>) -> Json<Summary> {
    Json(bundle::summarise(&day))
}

/// The readings to chart.
#[derive(Deserialize)]
struct Readings {
    readings: Vec<Reading>,
}

/// One charted hour.
#[derive(Serialize)]
struct Hour {
    /// Whole hours since 1970-01-01T00:00:00Z.
    hour: i64,
    reading: Reading,
}

/// The charted hours, oldest first. An hour with nothing validated is absent, not filled in.
#[derive(Serialize)]
struct Charted {
    hours: Vec<Hour>,
}

async fn chart(Json(body): Json<Readings>) -> Result<Json<Charted>, Refusal> {
    if body.readings.len() > MAX_READINGS {
        return Err(Refusal::too_large(format!(
            "at most {MAX_READINGS} readings in one request"
        )));
    }
    let hours = flowsheet::charted_by_hour(&body.readings)
        .into_iter()
        .map(|(hour, reading)| Hour { hour, reading })
        .collect();
    Ok(Json(Charted { hours }))
}
