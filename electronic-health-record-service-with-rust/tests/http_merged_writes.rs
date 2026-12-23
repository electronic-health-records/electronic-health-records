//! DB-gated, through the real router with sign-in on (AD-44, H-011): who is told where a merged record went when they try to
//! write on it. Only somebody who may make the change gets the 409 that names the surviving record; anybody else is
//! refused as on any other record, and the refusal is audited.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main http_merged_writes:: -- --ignored --test-threads=1
//! ```

use crate::birth_dates::unshared as dob;
use authentication_verifier::test_idp::{AUDIENCE, REALM, TestIdp};
use axa_test::prelude::request_with;
use axum::http::{HeaderName, HeaderValue, StatusCode};
use electronic_health_record::app::App;
use electronic_health_record::pool::Pool;
use serde_json::{Value, json};

const ON_THE_TEAM: &str = "0c4f1e2a-0000-4000-8000-0000000007b1";
const STRANGER: &str = "0c4f1e2a-0000-4000-8000-0000000007b2";

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn only_a_caller_who_may_write_is_told_where_a_merged_record_went() {
    let idp = TestIdp::start().await;
    let map: Value = ["clinical-admin", "clinician", "auditor"]
        .iter()
        .map(|r| ((*r).to_string(), json!({ "role": [r] })))
        .collect();
    let (db_url, role_map) = (
        std::env::var("DB_URL").expect("DB_URL must be set for --ignored tests"),
        map.to_string(),
    );
    let settings: Vec<(&str, &str)> = vec![
        ("DB_URL", &db_url),
        ("EHR_REQUIRE_AUTH", "true"),
        ("EHR_KEYCLOAK_URL", &idp.base_url),
        ("EHR_KEYCLOAK_REALM", REALM),
        ("EHR_KEYCLOAK_AUDIENCES", AUDIENCE),
        ("EHR_KEYCLOAK_ROLE_MAP", &role_map),
    ];
    let token = |role: &str, sub: &str| {
        let t = idp.token(|c| {
            c["realm_access"] = json!({ "roles": [role] });
            c["sub"] = json!(sub);
        });
        HeaderValue::from_str(&format!("Bearer {t}")).unwrap()
    };
    let admin = token("clinical-admin", "0c4f1e2a-0000-4000-8000-0000000007a1");
    let on_the_team = token("clinician", ON_THE_TEAM);
    let stranger = token("clinician", STRANGER);

    request_with::<App, _, _>(&settings, |server, ctx| async move {
        let post = async |who: &HeaderValue, path: &str, body: Value| {
            let answer = server
                .post(path)
                .add_header(HeaderName::from_static("authorization"), who.clone())
                .json(&body)
                .await;
            (answer.status_code(), answer.text())
        };
        let (family, born) = (format!("Merged{}", uuid::Uuid::new_v4().simple()), dob());
        let mut pair = Vec::new();
        for _ in 0..2 {
            let (status, text) = post(&admin, "/api/patients", json!({ "patient": { "names": [{ "family": family, "given": ["Sam"] }],
                "birth_date": born }, "override_reason": "test setup" })).await;
            assert_eq!(status, StatusCode::CREATED, "{text}");
            pair.push(serde_json::from_str::<Value>(&text).unwrap()["id"].as_str().unwrap().to_string());
        }
        let (kept, old) = (&pair[0], &pair[1]);
        let (status, text) = post(&admin, &format!("/api/patients/{old}/relationships"),
            json!({ "relationship": { "subject": ON_THE_TEAM, "kind": "care-team", "status": "active" } })).await;
        assert_eq!(status, StatusCode::CREATED, "{text}");
        let (status, text) = post(&admin, &format!("/api/patients/{kept}/merge"), json!({ "source": old, "reason": "same person" })).await;
        assert!(status.is_success(), "{text}");

        let problem = json!({ "record": { "title": "Asthma", "certainty": "confirmed", "status": "active" } });
        let path = format!("/api/patients/{old}/problems");
        let (status, text) = post(&on_the_team, &path, problem.clone()).await;
        assert_eq!(status, StatusCode::CONFLICT, "{text}");
        assert_eq!(serde_json::from_str::<Value>(&text).unwrap()["replaced_by"], kept.as_str(), "{text}");

        let (status, text) = post(&stranger, &path, problem).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{text}");
        assert!(!text.contains(kept.as_str()), "the surviving record is named to somebody with no care relationship: {text}");
        let refusals: i64 = sqlx::query_scalar("SELECT count(*) FROM audit_events WHERE agent = $1 AND patient_ref = $2 AND outcome = 4")
            .bind(STRANGER)
            .bind(format!("Patient/{old}"))
            .fetch_one(&ctx.pool())
            .await
            .unwrap();
        assert_eq!(refusals, 1, "the refusal is not in the audit trail");
    })
    .await;
}
