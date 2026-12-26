//! DB-gated, through the real router with login **on** (UR-6): where `EHR_SECOND_FACTOR` asks for a second factor, a token
//! that does not say that one was used is refused in words, on REST and FHIR, whatever its roles, and the refusal is an audit
//! row. A token that says it, an integration token and the probes are answered as before.
//!
//! ```text
//! TEST_DB_PORT=5543 podman compose -f compose.test.yaml up -d --wait
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main http_second_factor:: -- --ignored --test-threads=1
//! ```

use authentication_verifier::test_idp::{AUDIENCE, REALM, TestIdp};
use axa_test::prelude::request_with;
use axum::http::{HeaderName, HeaderValue, StatusCode};
use electronic_health_record::app::App;
use electronic_health_record::pool::Pool;
use serde_json::{Value, json};
use sqlx::Row;

fn bearer(token: &str) -> (HeaderName, HeaderValue) {
    (
        HeaderName::from_static("authorization"),
        HeaderValue::from_str(&format!("Bearer {token}")).unwrap(),
    )
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_sign_in_without_a_second_factor_is_refused_in_words_and_audited() {
    let db_url = std::env::var("DB_URL").expect("DB_URL must be set for --ignored tests");
    let idp = TestIdp::start().await;
    let role_map = json!({ "clinical-admin": { "role": ["clinical-admin"] }, "auditor": { "role": ["auditor"] } }).to_string();
    let mut settings: Vec<(&str, &str)> = vec![
        ("DB_URL", &db_url),
        ("EHR_REQUIRE_AUTH", "true"),
        ("EHR_KEYCLOAK_URL", &idp.base_url),
        ("EHR_KEYCLOAK_REALM", REALM),
        ("EHR_KEYCLOAK_AUDIENCES", AUDIENCE),
        ("EHR_KEYCLOAK_ROLE_MAP", &role_map),
    ];
    let sub = uuid::Uuid::new_v4().to_string();
    let token = |amr: Value| {
        idp.token(|c| {
            c["realm_access"] = json!({ "roles": ["auditor", "clinical-admin"] });
            c["sub"] = json!(sub);
            c["acr"] = json!("1");
            c["amr"] = amr;
        })
    };
    let (password, code) = (token(json!(["pwd"])), token(json!(["pwd", "otp"])));
    let silent = idp.token(|c| {
        c["realm_access"] = json!({ "roles": ["auditor"] });
        c["sub"] = json!(sub);
    });

    // Not asked for: a password is enough, as it was.
    request_with::<App, _, _>(&settings, |server, _ctx| async move {
        let (h, v) = bearer(&password);
        let r = server.get("/api/tokens").add_header(h, v).await;
        assert_eq!(r.status_code(), StatusCode::OK, "{}", r.text());
    })
    .await;

    let (password, sub) = (token(json!(["pwd"])), sub.clone());
    settings.push(("EHR_SECOND_FACTOR", "amr=otp"));
    request_with::<App, _, _>(&settings, |server, ctx| async move {
        for refused in [&password, &silent] {
            for path in ["/api/tokens", "/fhir/R4/Patient", "/api/no-such-route"] {
                let (h, v) = bearer(refused);
                let r = server.get(path).add_header(h, v).await;
                assert_eq!(r.status_code(), StatusCode::FORBIDDEN, "{path}: {}", r.text());
                let said: Value = serde_json::from_str(&r.text()).unwrap();
                let words = if path.starts_with("/fhir/") {
                    &said["issue"][0]["diagnostics"]
                } else {
                    assert_eq!(said["code"], "second_factor_required", "{said}");
                    &said["detail"]
                };
                assert!(
                    words.as_str().is_some_and(|w| w.contains("no second factor") && w.contains("sign in again")),
                    "{path}: {said}"
                );
            }
        }
        let rows = sqlx::query(
            "SELECT outcome, resource_ref, detail->>'denied' AS denied FROM audit_events WHERE agent = $1 AND outcome <> 0 ORDER BY id",
        )
        .bind(&sub)
        .fetch_all(&ctx.pool())
        .await
        .unwrap();
        let rows: Vec<(i16, String, String)> = rows
            .iter()
            .map(|r| (r.get("outcome"), r.get("resource_ref"), r.get("denied")))
            .collect();
        let one = ["/api/tokens", "/fhir/R4/Patient", "unmatched-route"]
            .map(|route| (4_i16, route.to_string(), "no-second-factor".to_string()));
        assert_eq!(rows, [one.clone(), one].concat());

        // The same person, with the code.
        let (h, v) = bearer(&code);
        let r = server.get("/api/tokens").add_header(h.clone(), v.clone()).await;
        assert_eq!(r.status_code(), StatusCode::OK, "{}", r.text());

        // A system signs in with its own token, and nobody asks it for a code.
        let made = server
            .post("/api/tokens")
            .add_header(h, v)
            .json(&json!({ "name": format!("second-factor-{sub}"), "scopes": ["referral-queue:create"], "expires_in_days": 1 }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let (h, v) = bearer(made.json::<Value>()["token"].as_str().unwrap());
        let r = server.get("/fhir/R4/Patient").add_header(h, v).await;
        assert!(!r.text().contains("second factor"), "{}", r.text());

        // The probes ask nobody, with a token or without.
        let (h, v) = bearer(&password);
        for r in [server.get("/_health/live").await, server.get("/_health/live").add_header(h, v).await] {
            assert_eq!(r.status_code(), StatusCode::OK, "{}", r.text());
        }
    })
    .await;
}
