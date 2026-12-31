//! Secure-by-default bearer authentication.
//!
//! Login enforcement is ON unless a deployment says otherwise
//! (the defaults in `app.rs`, or `EHR_REQUIRE_AUTH=false`).
//! Two kinds of bearer token are accepted. A token starting `v4.` is a PASETO v4.public, verified
//! offline against the authentication service's published Ed25519 keys. Any other token is offered
//! to Keycloak, when `EHR_KEYCLOAK_URL` is set: its signature is checked against the realm's keys,
//! its issuer must be `{url}/realms/{realm}`, it must carry one of `EHR_KEYCLOAK_AUDIENCES`, and
//! an `email` claim must be verified. Both yield the same caller identity (`sub`).
//! The service refuses to start when enforcement is off in production, or on with no keys, no key
//! URL and no Keycloak.
//!
//! Authentication yields who the caller is (`Agent`) and what the token says about them
//! (`Subject`: the roles in its `role` attribute; Keycloak roles reach it through
//! `EHR_KEYCLOAK_ROLE_MAP_FILE`). What they may do is decided in [`crate::authz`] and
//! [`crate::policy`]. With login off there is no subject and no authorization either; that is
//! for development only and the service refuses to start that way in production.
//!
//! Consent (`consent.rs`), break-the-glass (`break_glass.rs`) and record-level decisions (`policy.rs`) are
//! built; what is still open is listed under tasks SE-2 to SE-4.

use crate::paseto_keys::{self, Keys, Pace, Source};
use crate::policy::Subject;
use authentication_verifier::Verifier;
use authentication_verifier::keycloak::KeycloakVerifier;
use axum::http::{HeaderMap, StatusCode, header::AUTHORIZATION};
use std::sync::Arc;

const DEFAULT_ISSUER: &str = "authentication-service";
const DEFAULT_AUDIENCE: &str = "electronic-health-record";

/// Who is calling: the token's `sub`, or `anonymous` when login is off or the path is public.
/// The middleware puts one in every request's extensions; handlers use it for the audit trail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent(pub String);

/// The agent recorded when no token was required.
pub const ANONYMOUS: &str = "anonymous";

use crate::runtime::Runtime;
use crate::second_factor;

/// What every refused integration token is told: nothing about why (revoked, expired, unknown), which is logged.
const TOKEN_REFUSED: &str = "the integration token was refused";

/// Let integration tokens (TL-1) sign in, checked against `db`. Until this runs, every token is refused.
pub fn init_tokens(db: sqlx::PgPool) {
    let _ = Runtime::current().auth_token_db.set(db);
}

/// The agent an integration token acts as: `token:<name>`, so the audit trail names the token, never a person.
#[must_use]
pub fn token_agent(name: &str) -> String {
    format!("token:{name}")
}

/// An integration token (`ehr_<id>_<secret>`, TL-1): parsed, its record found, its secret's hash compared in constant
/// time, then revocation and expiry; its last use is written at most once a minute. It acts as `token:<name>` with the
/// integrator role and only its scopes.
async fn integration(token: &str) -> Result<(Agent, Subject), (StatusCode, String)> {
    let refused = || (StatusCode::UNAUTHORIZED, TOKEN_REFUSED.to_string());
    let runtime = Runtime::current();
    let db = runtime.auth_token_db.get().ok_or_else(refused)?;
    let prefix = crate::api_tokens_store::prefix().ok_or_else(refused)?;
    let presented = axa::api_tokens::parse(token, &prefix).ok_or_else(refused)?;
    let (record, name) = match crate::api_tokens_store::record(db, presented.id()).await {
        Ok(Some(found)) => found,
        Ok(None) => {
            tracing::info!(token_id = %presented.id(), "integration token refused: no such token");
            return Err(refused());
        }
        Err(e) => {
            tracing::error!(error = %e, "integration tokens cannot be checked");
            return Err((
                StatusCode::SERVICE_UNAVAILABLE,
                "the integration token cannot be checked now".into(),
            ));
        }
    };
    let now = std::time::SystemTime::now();
    let verified = record.verify(&presented, now).map_err(|why| {
        tracing::info!(token_id = %presented.id(), token = %name, reason = %why, "integration token refused");
        refused()
    })?;
    if verified.record_use()
        && let Err(e) =
            crate::api_tokens_store::record_use(db, verified.id(), jiff::Timestamp::now()).await
    {
        tracing::warn!(error = %e, token = %name, "an integration token's last use was not recorded");
    }
    let subject = Subject {
        roles: std::collections::BTreeSet::from([crate::policy::Role::Integrator]),
        scopes: Some(
            record
                .scopes
                .iter()
                .map(|s| s.as_str().to_string())
                .collect(),
        ),
        ..Subject::default()
    };
    Ok((Agent(token_agent(&name)), subject))
}

/// Paths that never need a token: health probes, `/_dependencies` (labels only, see
/// [`crate::dependencies`]), and `/metrics`, which answers 404 unless the
/// deployer turned it on (`EHR_METRICS`, see [`crate::metrics`]).
#[must_use]
pub fn is_public_path(path: &str) -> bool {
    matches!(
        path,
        "/_health/live" | "/_health/ready" | "/_health/startup" | "/_dependencies" | "/metrics"
    )
}

/// The value of an environment variable, or `default` when it is unset or blank.
fn env_or(name: &str, default: &str) -> String {
    crate::runtime::setting(name)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| default.to_string())
}

/// Resolve whether enforcement is on: the environment's word wins, then the config value; unset or blank with no
/// config value is on.
///
/// # Errors
///
/// A word that is neither a yes nor a no. It is refused rather than ignored: where the default is off, ignoring a
/// mistyped "true" would start the service with login off.
pub fn resolve_require_auth(config: Option<bool>, env: Option<&str>) -> Result<bool, String> {
    match env.map(|v| v.trim().to_ascii_lowercase()).as_deref() {
        Some("false" | "0" | "no" | "off") => Ok(false),
        Some("true" | "1" | "yes" | "on") => Ok(true),
        None | Some("") => Ok(config.unwrap_or(true)),
        Some(_) => Err(
            "EHR_REQUIRE_AUTH is not one of true, false, 1, 0, yes, no, on or off; \
             refusing to start"
                .into(),
        ),
    }
}

/// The startup gate, pure. `Err` means the service must refuse to start.
///
/// # Errors
///
/// Enforcement off in production; or on with no PASETO keys, no key URL and no Keycloak.
pub fn check_startup(
    production: bool,
    require_auth: bool,
    keys: usize,
    keys_url_set: bool,
    keycloak: bool,
) -> Result<(), String> {
    if production && !require_auth {
        return Err("login enforcement is off in production; refusing to start".into());
    }
    if require_auth && keys == 0 && !keys_url_set && !keycloak {
        return Err("login enforcement is on but no token keys are configured \
             (set EHR_PASETO_KEYS, EHR_PASETO_KEYS_URL or EHR_KEYCLOAK_URL); refusing to start"
            .into());
    }
    Ok(())
}

/// A key address that no fetch could ever use (not `http` or `https` with a host) is refused at start; one that is
/// only unreachable is tried again ([`paseto_keys`]).
fn check_keys_url(url: &str) -> Result<(), String> {
    let usable = url::Url::parse(url.trim())
        .is_ok_and(|u| matches!(u.scheme(), "http" | "https") && u.host().is_some());
    if usable {
        Ok(())
    } else {
        Err("EHR_PASETO_KEYS_URL is not an http or https address; refusing to start".into())
    }
}

/// Build a verifier from a key-set JSON value.
fn build(keys: &serde_json::Value) -> Result<Verifier, String> {
    let issuer = env_or("EHR_TOKEN_ISSUER", DEFAULT_ISSUER);
    let audience = env_or("EHR_TOKEN_AUDIENCE", DEFAULT_AUDIENCE);
    Verifier::from_paseto_keys_value(keys, &issuer, &audience).map_err(|e| e.to_string())
}

/// The inline key set from `EHR_PASETO_KEYS`: none when unset or blank (compose passes `${VAR:-}` as an
/// empty string), and an error when set but not JSON, so a typo stops startup instead of leaving a
/// service that rejects every token.
fn inline_keys(raw: Option<&str>) -> Result<serde_json::Value, String> {
    match raw {
        None => Ok(serde_json::json!({ "keys": [] })),
        Some(raw) if raw.trim().is_empty() => Ok(serde_json::json!({ "keys": [] })),
        Some(raw) => {
            serde_json::from_str(raw).map_err(|e| format!("EHR_PASETO_KEYS is not valid JSON: {e}"))
        }
    }
}

/// Initialise the process-wide guard from config and environment, fetching the
/// key set from `EHR_PASETO_KEYS_URL` when set and keeping it fresh from then on ([`paseto_keys`]). Call once before serving.
///
/// # Errors
///
/// When the startup gate refuses, or the key set cannot be built.
pub async fn init(production: bool, config_require_auth: Option<bool>) -> Result<(), String> {
    let require = resolve_require_auth(
        config_require_auth,
        crate::runtime::setting("EHR_REQUIRE_AUTH").as_deref(),
    )?;
    let url = crate::runtime::setting("EHR_PASETO_KEYS_URL").filter(|s| !s.trim().is_empty());
    if let Some(url) = &url {
        check_keys_url(url)?;
    }
    let inline = inline_keys(crate::runtime::setting("EHR_PASETO_KEYS").as_deref())?;
    let keys = Arc::new(Keys::new(build(&inline)?));
    let source = url.map(|url| Source {
        url,
        issuer: env_or("EHR_TOKEN_ISSUER", DEFAULT_ISSUER),
        audience: env_or("EHR_TOKEN_AUDIENCE", DEFAULT_AUDIENCE),
    });
    let fetched = match &source {
        Some(source) => keys.refresh(source).await,
        None => false,
    };
    let held = keys.current().key_count();
    let keycloak = init_keycloak()?;
    check_startup(production, require, held, source.is_some(), keycloak)?;
    if !require {
        tracing::warn!("auth: login is OFF; every request is served without a token");
    }
    let second_factor =
        second_factor::Rule::parse(crate::runtime::setting(second_factor::SETTING).as_deref())?;
    second_factor::check_startup(second_factor.as_ref(), require, keycloak)?;
    tracing::info!(
        asked = second_factor.is_some(),
        "auth: whether a sign-in must say that it had a second factor (EHR_SECOND_FACTOR)"
    );
    if source.is_some() || held > 0 {
        keys.show_count();
    }
    if let Some(source) = source {
        tokio::spawn(paseto_keys::keep_fresh(
            Arc::downgrade(&keys),
            source,
            Pace::DEFAULT,
            fetched,
        ));
    }
    let runtime = Runtime::current();
    let _ = runtime.auth_keys.set(keys);
    let _ = runtime.auth_require.set(require);
    let _ = runtime.second_factor.set(second_factor);
    Ok(())
}

/// Build the process-wide Keycloak verifier from `EHR_KEYCLOAK_*`, and say whether one exists.
///
/// Fails closed and loudly: `EHR_KEYCLOAK_URL` unset leaves Keycloak off; a half-configured or
/// invalid realm (no realm, no audiences, a non-HTTPS URL that is not loopback, a bad role map) is
/// an error the service refuses to start on, because the operator asked for Keycloak and would
/// otherwise get a service that quietly rejects everyone.
fn init_keycloak() -> Result<bool, String> {
    // Through this app's own settings, not the process environment (QA-16).
    let Some(settings) = authentication_verifier::keycloak::settings_from_lookup("EHR", &|name| {
        crate::runtime::setting(name)
    })
    .map_err(|e| e.to_string())?
    else {
        return Ok(false);
    };
    let issuer = settings.expected_issuer();
    let verifier = KeycloakVerifier::new(settings).map_err(|e| e.to_string())?;
    tracing::info!(%issuer, "auth: Keycloak access tokens accepted");
    let _ = Runtime::current().auth_keycloak.set(verifier);
    Ok(true)
}

/// The bearer token from the `Authorization` header.
fn bearer_token(headers: &HeaderMap) -> Result<&str, (StatusCode, String)> {
    let header = headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or((
            StatusCode::UNAUTHORIZED,
            "missing authorization header".to_string(),
        ))?;
    header
        .strip_prefix("Bearer ")
        .or_else(|| header.strip_prefix("bearer "))
        .map(str::trim)
        .ok_or((
            StatusCode::UNAUTHORIZED,
            "expected bearer token".to_string(),
        ))
}

/// Whether login is enforced. Fails closed: before `init` has run, it is.
#[must_use]
pub fn authentication_enforced() -> bool {
    Runtime::current()
        .auth_require
        .get()
        .copied()
        .unwrap_or(true)
}

/// The decision: `Ok(agent)` lets the request through; `Err((401, why))` rejects.
///
/// A token starting `ehr_` is an integration token (TL-1), checked against its stored hash. A token starting `v4.`
/// is a PASETO and goes to `paseto`. Any other token goes to `keycloak` when one is configured; when none is, it is
/// refused. A PASETO-shaped token is never offered to
/// Keycloak and a Keycloak token is never offered to PASETO.
///
/// # Errors
///
/// `401` when enforcement is on, the path is not public, and the bearer token is missing, is of a
/// kind no configured verifier accepts, or fails verification.
pub async fn enforce(
    require_auth: bool,
    path: &str,
    headers: &HeaderMap,
    paseto: &Verifier,
    keycloak: Option<&KeycloakVerifier>,
) -> Result<Agent, (StatusCode, String)> {
    authenticate(require_auth, path, headers, paseto, keycloak)
        .await
        .map(|(agent, _)| agent)
}

/// [`enforce`], also returning the subject (roles) the token carries. Anonymous callers (login
/// off, or a public path) get an empty subject.
///
/// # Errors
///
/// As [`enforce`].
pub async fn authenticate(
    require_auth: bool,
    path: &str,
    headers: &HeaderMap,
    paseto: &Verifier,
    keycloak: Option<&KeycloakVerifier>,
) -> Result<(Agent, Subject), (StatusCode, String)> {
    if !require_auth || is_public_path(path) {
        return Ok((Agent(ANONYMOUS.to_string()), Subject::default()));
    }
    let token = bearer_token(headers)?;
    let unauthorized = |e: String| (StatusCode::UNAUTHORIZED, e);
    // An integration token is never offered to PASETO or Keycloak, nor they to it.
    if token.starts_with(&format!("{}_", crate::api_tokens_store::PREFIX)) {
        return integration(token).await;
    }
    let claims = if token.starts_with("v4.") {
        paseto
            .verify(token)
            .map_err(|e| unauthorized(e.to_string()))?
    } else if let Some(keycloak) = keycloak {
        keycloak
            .verify(token)
            .await
            .map_err(|e| unauthorized(e.to_string()))?
    } else {
        return Err(unauthorized(
            "no verifier accepts this kind of token".into(),
        ));
    };
    let subject = Subject::from_attrs(&claims.attrs);
    Ok((Agent(claims.sub), subject))
}

/// Whether a verified caller's token leaves out what `EHR_SECOND_FACTOR` asks for (UR-6). Ask it only after
/// [`authenticate`] has accepted the request: it reads the token and verifies nothing. An integration token has no person
/// behind it and is not asked.
fn lacks_second_factor(path: &str, headers: &HeaderMap) -> bool {
    let runtime = Runtime::current();
    let Some(rule) = runtime.second_factor.get().and_then(Option::as_ref) else {
        return false;
    };
    if is_public_path(path) {
        return false;
    }
    !bearer_token(headers).is_ok_and(|token| {
        token.starts_with(&format!("{}_", crate::api_tokens_store::PREFIX))
            || rule.met_by_token(token)
    })
}

/// Axum middleware over the process-wide guard. Fails closed: before `init`
/// has run, every non-public request is rejected.
pub async fn require_auth_mw(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let path = req.uri().path().to_string();
    let runtime = Runtime::current();
    let decision = match (runtime.auth_require.get(), runtime.auth_keys.get()) {
        (Some(&require), Some(keys)) => {
            authenticate(
                require,
                req.uri().path(),
                req.headers(),
                &keys.current(),
                runtime.auth_keycloak.get(),
            )
            .await
        }
        _ if is_public_path(req.uri().path()) => {
            Ok((Agent(ANONYMOUS.to_string()), Subject::default()))
        }
        _ => Err((
            StatusCode::SERVICE_UNAVAILABLE,
            "authentication not initialised".to_string(),
        )),
    };
    match decision {
        Ok((agent, subject)) => {
            let mut req = req;
            // Marked here and refused at the gate, which can audit it: the caller is known by now.
            if lacks_second_factor(&path, req.headers()) {
                req.extensions_mut().insert(second_factor::Missing);
            }
            req.extensions_mut().insert(agent);
            req.extensions_mut().insert(subject);
            next.run(req).await
        }
        Err((status, msg)) => {
            // Nothing is audited before a caller is known: count it so it is not invisible.
            crate::metrics::UNAUDITED_REFUSALS.inc();
            refusal(status, msg, &path)
        }
    }
}

/// A refusal before any caller is known: JSON on /api, an OperationOutcome on /fhir (CQ-11). A 401
/// names the scheme it wants (`WWW-Authenticate: Bearer`, RFC 6750 section 3), as `axa`'s own
/// authentication crates do since 0.11; it says nothing about why, which is in the body.
#[must_use]
pub fn refusal(status: StatusCode, message: String, path: &str) -> axum::response::Response {
    let mut response = crate::api_error::ApiError::new(status, message).for_path(path);
    if status == StatusCode::UNAUTHORIZED {
        response.headers_mut().insert(
            axum::http::header::WWW_AUTHENTICATE,
            axum::http::HeaderValue::from_static("Bearer"),
        );
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn a_401_names_the_bearer_scheme_and_nothing_else_does() {
        for path in ["/api/patients", "/fhir/R4/Patient"] {
            let r = refusal(
                StatusCode::UNAUTHORIZED,
                "expected bearer token".into(),
                path,
            );
            assert_eq!(r.status(), StatusCode::UNAUTHORIZED);
            assert_eq!(
                r.headers()
                    .get(axum::http::header::WWW_AUTHENTICATE)
                    .unwrap(),
                "Bearer",
                "{path}"
            );
        }
        let r = refusal(
            StatusCode::SERVICE_UNAVAILABLE,
            "authentication not initialised".into(),
            "/api/x",
        );
        assert!(
            r.headers()
                .get(axum::http::header::WWW_AUTHENTICATE)
                .is_none()
        );
    }

    fn empty_verifier() -> Verifier {
        Verifier::from_paseto_keys_value(&serde_json::json!({ "keys": [] }), "i", "a").unwrap()
    }

    /// GHSA-h395-gr6q-cpjc (CVE-2026-25537): `jsonwebtoken` before 10.3 skips a time claim of the wrong JSON type, and
    /// `axum-keycloak-auth` 0.8 still needs version 9. The verifier's strict policy has to refuse such a token itself, even
    /// when the realm signed it. If this fails, the advisory has become reachable.
    #[tokio::test]
    async fn a_signed_keycloak_token_with_a_malformed_time_claim_is_refused() {
        use authentication_verifier::keycloak::KeycloakSettings;
        use authentication_verifier::test_idp::{AUDIENCE, REALM, TestIdp};
        use serde_json::{Value, json};

        let idp = TestIdp::start().await;
        let keycloak = KeycloakVerifier::new(KeycloakSettings {
            url: idp.base_url.clone(),
            realm: REALM.into(),
            audiences: vec![AUDIENCE.into()],
            role_map: std::collections::BTreeMap::new(),
            require_verified_email: true,
        })
        .unwrap();
        let paseto = empty_verifier();
        let answer = async |token: String| {
            let mut headers = HeaderMap::new();
            let value = HeaderValue::from_str(&format!("Bearer {token}")).unwrap();
            headers.insert(AUTHORIZATION, value);
            enforce(true, "/api/patients", &headers, &paseto, Some(&keycloak)).await
        };

        // Discovery runs in the background, so wait until a good token passes: a refusal below is then about the claim.
        let mut ready = false;
        for _ in 0..200 {
            ready = answer(idp.token(|_| {})).await.is_ok();
            if ready {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        assert!(ready, "the test identity provider was never ready");
        assert!(
            answer(idp.token(|c| c["nbf"] = json!(1))).await.is_ok(),
            "a well-formed nbf in the past is accepted"
        );

        let malformed: [(&str, Value); 6] = [
            ("nbf", json!("99999999999")),
            ("nbf", json!("tomorrow")),
            ("nbf", json!(null)),
            ("nbf", json!(1.5)),
            ("exp", json!("99999999999")),
            ("exp", json!(null)),
        ];
        for (claim, value) in malformed {
            let refused = answer(idp.token(|c| c[claim] = value.clone())).await;
            assert_eq!(
                refused.map(|_| ()).map_err(|(status, _)| status),
                Err(StatusCode::UNAUTHORIZED),
                "{claim} = {value}"
            );
        }
    }

    #[test]
    fn auth_is_on_by_default() {
        assert_eq!(resolve_require_auth(None, None), Ok(true));
        assert_eq!(resolve_require_auth(None, Some(" ")), Ok(true));
        assert_eq!(resolve_require_auth(Some(false), None), Ok(false));
        assert_eq!(resolve_require_auth(Some(false), Some("")), Ok(false));
        assert_eq!(resolve_require_auth(Some(true), Some("false")), Ok(false));
        assert_eq!(resolve_require_auth(Some(false), Some("TRUE")), Ok(true));
        assert!(resolve_require_auth(None, Some("garbage")).is_err());
    }

    #[tokio::test]
    async fn a_mistyped_require_auth_stops_startup() {
        let typo = std::sync::Arc::new(Runtime::with_settings(
            crate::runtime::Settings::from_pairs(&[("EHR_REQUIRE_AUTH", "ture")]),
        ));
        Runtime::scope(typo, async {
            // Where the default is off (development), a typo of "true" would otherwise leave login off unsaid.
            let refused = init(false, Some(false)).await.unwrap_err();
            assert!(refused.contains("EHR_REQUIRE_AUTH"), "{refused}");
        })
        .await;
    }

    #[test]
    fn invalid_inline_keys_fail_startup() {
        assert_eq!(
            inline_keys(None).unwrap(),
            serde_json::json!({ "keys": [] })
        );
        assert!(inline_keys(Some(r#"{"keys":[]}"#)).is_ok());
        // A blank value is unset, so the startup gate gives its own message (CI: container job).
        assert_eq!(
            inline_keys(Some("")).unwrap(),
            serde_json::json!({ "keys": [] })
        );
        assert_eq!(
            inline_keys(Some("  ")).unwrap(),
            serde_json::json!({ "keys": [] })
        );
        let e = inline_keys(Some("{keys: oops")).unwrap_err();
        assert!(e.starts_with("EHR_PASETO_KEYS is not valid JSON"), "{e}");
    }

    #[test]
    fn startup_gate() {
        assert!(check_startup(true, false, 1, true, false).is_err());
        assert!(check_startup(false, true, 0, false, false).is_err());
        assert!(check_startup(false, true, 0, true, false).is_ok());
        assert!(check_startup(false, true, 1, false, false).is_ok());
        // Keycloak alone is enough to start with login on.
        assert!(check_startup(false, true, 0, false, true).is_ok());
        // ...but not in production with login off.
        assert!(check_startup(true, false, 0, false, true).is_err());
        assert!(check_startup(false, false, 0, false, false).is_ok());
    }

    #[tokio::test]
    async fn health_is_public_everything_else_needs_a_token() {
        let v = empty_verifier();
        let h = HeaderMap::new();
        assert_eq!(
            enforce(true, "/_health/live", &h, &v, None).await.unwrap(),
            Agent(ANONYMOUS.into())
        );
        assert_eq!(
            enforce(true, "/api/patients/compare", &h, &v, None)
                .await
                .unwrap_err()
                .0,
            StatusCode::UNAUTHORIZED
        );
        assert!(
            enforce(false, "/api/patients/compare", &h, &v, None)
                .await
                .is_ok()
        );
    }

    #[tokio::test]
    async fn bad_bearer_is_rejected() {
        let v = empty_verifier();
        let mut h = HeaderMap::new();
        h.insert(AUTHORIZATION, HeaderValue::from_static("Basic abc"));
        assert_eq!(
            enforce(true, "/api/x", &h, &v, None).await.unwrap_err().0,
            StatusCode::UNAUTHORIZED
        );
        h.insert(
            AUTHORIZATION,
            HeaderValue::from_static("Bearer v4.public.not-a-token"),
        );
        assert_eq!(
            enforce(true, "/api/x", &h, &v, None).await.unwrap_err().0,
            StatusCode::UNAUTHORIZED
        );
        // Unknown token scheme with no Keycloak verifier is refused with 401.
        h.insert(
            AUTHORIZATION,
            HeaderValue::from_static("bearer not-v4-and-not-ehr"),
        );
        assert_eq!(
            enforce(true, "/api/x", &h, &v, None).await.unwrap_err().0,
            StatusCode::UNAUTHORIZED
        );
    }

    #[tokio::test]
    async fn require_auth_mw_fails_closed_before_init_and_handles_integration_token_faults() {
        use axum::{Router, body::Body, middleware, routing::get};
        use tower::ServiceExt;

        let router = Router::new()
            .route("/_health/live", get(|| async { "ok" }))
            .route("/api/patients", get(|| async { "ok" }))
            .layer(middleware::from_fn(require_auth_mw));

        // Uninitialised runtime: public path passes, non-public fails closed with 503.
        let uninit = std::sync::Arc::new(Runtime::with_settings(
            crate::runtime::Settings::from_pairs(&[]),
        ));
        Runtime::scope(uninit, async {
            assert!(authentication_enforced());
            let live = router
                .clone()
                .oneshot(
                    axum::http::Request::builder()
                        .uri("/_health/live")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(live.status(), StatusCode::OK);

            let api = router
                .clone()
                .oneshot(
                    axum::http::Request::builder()
                        .uri("/api/patients")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(api.status(), StatusCode::SERVICE_UNAVAILABLE);
        })
        .await;

        // Initialised with auth off: passes through as anonymous.
        let auth_off = std::sync::Arc::new(Runtime::with_settings(
            crate::runtime::Settings::from_pairs(&[("EHR_REQUIRE_AUTH", "false")]),
        ));
        Runtime::scope(auth_off, async {
            init(false, None).await.unwrap();
            assert!(!authentication_enforced());
            let api = router
                .clone()
                .oneshot(
                    axum::http::Request::builder()
                        .uri("/api/patients")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(api.status(), StatusCode::OK);
        })
        .await;

        // Half-configured Keycloak fails startup loudly.
        let bad_kc = std::sync::Arc::new(Runtime::with_settings(
            crate::runtime::Settings::from_pairs(&[("EHR_KEYCLOAK_URL", "http://127.0.0.1:1")]),
        ));
        Runtime::scope(bad_kc, async {
            assert!(init(false, Some(true)).await.is_err());
        })
        .await;

        // Valid loopback Keycloak + dead token DB: tests keycloak refusal, malformed integration token,
        // and DB-unavailable (503) integration token lookup fault injection.
        let full = std::sync::Arc::new(Runtime::with_settings(
            crate::runtime::Settings::from_pairs(&[
                ("EHR_KEYCLOAK_URL", "http://127.0.0.1:1"),
                ("EHR_KEYCLOAK_REALM", "ehr"),
                ("EHR_KEYCLOAK_AUDIENCES", "ehr-api"),
            ]),
        ));
        Runtime::scope(full, async {
            init(false, Some(true)).await.unwrap();
            assert_eq!(token_agent("feed"), "token:feed");

            // Before init_tokens: integration token is refused with 401.
            let mut h = HeaderMap::new();
            let issued = axa::api_tokens::issue(&crate::api_tokens_store::prefix().unwrap());
            let valid_shaped = format!("Bearer {}", issued.token());
            h.insert(AUTHORIZATION, HeaderValue::from_str(&valid_shaped).unwrap());
            let res = router
                .clone()
                .oneshot(
                    axum::http::Request::builder()
                        .uri("/api/patients")
                        .header(AUTHORIZATION, valid_shaped.clone())
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

            // Attach a lazy failing DB pool: malformed ehr_ token still gets 401, well-formed hits DB error -> 503.
            let dead = sqlx::postgres::PgPoolOptions::new()
                .acquire_timeout(std::time::Duration::from_millis(20))
                .connect_lazy("postgres://127.0.0.1:1/never")
                .unwrap();
            init_tokens(dead);

            let malformed = router
                .clone()
                .oneshot(
                    axum::http::Request::builder()
                        .uri("/api/patients")
                        .header(AUTHORIZATION, "Bearer ehr_bad")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(malformed.status(), StatusCode::UNAUTHORIZED);

            let db_down = router
                .clone()
                .oneshot(
                    axum::http::Request::builder()
                        .uri("/api/patients")
                        .header(AUTHORIZATION, valid_shaped)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(db_down.status(), StatusCode::SERVICE_UNAVAILABLE);

            // Bogus JWT goes to KeycloakVerifier and returns 401.
            let bad_jwt = router
                .clone()
                .oneshot(
                    axum::http::Request::builder()
                        .uri("/api/patients")
                        .header(AUTHORIZATION, "Bearer not.a.jwt")
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(bad_jwt.status(), StatusCode::UNAUTHORIZED);
        })
        .await;
    }
}
