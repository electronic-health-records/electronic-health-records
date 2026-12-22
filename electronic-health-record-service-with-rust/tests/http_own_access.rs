//! AD-2, H-011: nobody records their own access to a chart. DB-gated, through the real router with login on.
//!
//! A person who is both a clinical administrator and a clinician is refused every kind of relationship with themselves as
//! its subject, on create and on a change that leaves it in force; nothing is written, and the attempt is in the
//! patient's log. Another administrator can record them, and they can always end their own access. Not covered: two
//! logins of one person, which are two people here.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main http_own_access:: -- --ignored --test-threads=1
//! ```

use authentication_verifier::test_idp::{AUDIENCE, REALM, TestIdp};
use axa_test::prelude::request_with;
use axum::http::{HeaderName, HeaderValue, Method, StatusCode};
use electronic_health_record::app::App;
use electronic_health_record::pool::Pool;
use serde_json::{Value, json};

const BOTH: &str = "0c4f1e2a-0000-4000-8000-00000000ad21";
const OTHER: &str = "0c4f1e2a-0000-4000-8000-00000000ad22";

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn an_administrator_cannot_record_or_extend_their_own_access_and_can_end_it() {
    let idp = TestIdp::start().await;
    let map: Value = ["clinical-admin", "clinician"]
        .iter()
        .map(|r| ((*r).to_string(), json!({ "role": [r] })))
        .collect();
    let db_url = std::env::var("DB_URL").expect("DB_URL must be set for --ignored tests");
    let role_map = map.to_string();
    let settings: Vec<(&str, &str)> = vec![
        ("DB_URL", &db_url),
        ("EHR_REQUIRE_AUTH", "true"),
        ("EHR_KEYCLOAK_URL", &idp.base_url),
        ("EHR_KEYCLOAK_REALM", REALM),
        ("EHR_KEYCLOAK_AUDIENCES", AUDIENCE),
        ("EHR_KEYCLOAK_ROLE_MAP", &role_map),
    ];
    let token = |roles: &[&str], sub: &str| {
        let t = idp.token(|c| {
            c["realm_access"] = json!({ "roles": roles });
            c["sub"] = json!(sub);
        });
        HeaderValue::from_str(&format!("Bearer {t}")).unwrap()
    };
    let both = token(&["clinical-admin", "clinician"], BOTH);
    let other = token(&["clinical-admin"], OTHER);

    request_with::<App, _, _>(&settings, |server, ctx| async move {
        let server = &server;
        let call = |who: &HeaderValue, method: Method, path: String, body: Option<Value>| {
            let who = who.clone();
            async move {
                let mut r = server
                    .method(method, &path)
                    .add_header(HeaderName::from_static("authorization"), who);
                if let Some(b) = body {
                    r = r.json(&b);
                }
                let r = r.await;
                (r.status_code(), r.text())
            }
        };
        let person = json!({ "names": [{ "family": "Ownaccess", "given": ["Ada"] }],
            "birth_date": crate::birth_dates::unshared() });
        let (status, text) = call(&other, Method::POST, "/api/patients".into(),
            Some(json!({ "patient": person, "override_reason": "own access test" }))).await;
        assert_eq!(status, StatusCode::CREATED, "{text}");
        let id = serde_json::from_str::<Value>(&text).unwrap()["id"].as_str().unwrap().to_string();
        let relationships = format!("/api/patients/{id}/relationships");
        let chart = format!("/api/patients/{id}/observations");
        let reads = async || {
            let r = server
                .get(&chart)
                .add_header(HeaderName::from_static("authorization"), both.clone())
                .add_header(HeaderName::from_static("x-purpose-of-use"), HeaderValue::from_static("treatment"))
                .await;
            r.status_code()
        };
        let record = |kind: &str, status: &str| json!({ "subject": BOTH, "kind": kind, "status": status });

        assert_eq!(reads().await, StatusCode::FORBIDDEN);
        for kind in ["care-team", "active-encounter", "self"] {
            let (status, text) = call(&both, Method::POST, relationships.clone(),
                Some(json!({ "relationship": record(kind, "active"), "reason": "I say so" }))).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{kind}: {text}");
            assert!(text.contains("your own access"), "{kind}: {text}");
        }
        let proxy = json!({ "subject": BOTH, "kind": "proxy", "status": "active", "proxy": {
            "basis": "parental-responsibility", "scopes": ["identity"],
            "expires_at": jiff::Timestamp::now().as_second() + 3600 } });
        let (status, text) = call(&both, Method::POST, relationships.clone(),
            Some(json!({ "relationship": proxy, "reason": "I say so" }))).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "proxy: {text}");
        let (_, text) = call(&other, Method::GET, relationships.clone(), None).await;
        assert_eq!(serde_json::from_str::<Value>(&text).unwrap()["relationships"], json!([]), "nothing is written");
        assert_eq!(reads().await, StatusCode::FORBIDDEN);
        let refused = async || -> i64 {
            sqlx::query_scalar("SELECT count(*) FROM audit_events WHERE patient_ref = $1 AND agent = $2
                AND resource_ref = 'CareRelationship' AND outcome = 4 AND detail->>'refused' = 'own_access'")
                .bind(format!("Patient/{id}"))
                .bind(BOTH)
                .fetch_one(&ctx.pool())
                .await
                .unwrap()
        };
        assert_eq!(refused().await, 4, "each attempt is in the patient's log");

        // Somebody else records them, and then the chart opens.
        let (status, text) = call(&other, Method::POST, relationships.clone(),
            Some(json!({ "relationship": record("care-team", "active") }))).await;
        assert_eq!(status, StatusCode::CREATED, "{text}");
        let made: Value = serde_json::from_str(&text).unwrap();
        let one = format!("{relationships}/{}", made["id"].as_str().unwrap());
        assert_eq!(reads().await, StatusCode::OK);

        // They cannot make it last longer, and they can end it.
        let mut longer = record("care-team", "active");
        longer["period"] = json!({ "end": "2999-01-01" });
        let (status, text) = call(&both, Method::PUT, one.clone(),
            Some(json!({ "relationship": longer, "expected_version": 1 }))).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{text}");
        assert_eq!(refused().await, 5);
        let (status, text) = call(&both, Method::PUT, one,
            Some(json!({ "relationship": record("care-team", "ended"), "expected_version": 1 }))).await;
        assert_eq!(status, StatusCode::OK, "still version 1, so the refused change was not kept: {text}");
        assert_eq!(reads().await, StatusCode::FORBIDDEN);
    })
    .await;
}
