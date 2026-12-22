//! EHDS-1: whoever is shown a patient leaves that in the patient's own access log. A search, `Patient/$match` and
//! the refusal of a likely duplicate each show a patient's identity; each must be in that patient's log, and in
//! nobody else's.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main http_disclosure_log:: -- --ignored --test-threads=1
//! ```

use axa_test::prelude::request_with;
use axum::http::StatusCode;
use electronic_health_record::app::App;
use electronic_health_record::pool::Pool;
use serde_json::{Value, json};
use sqlx::{PgPool, Row};

fn settings() -> Vec<(&'static str, &'static str)> {
    let url: &'static str = Box::leak(
        std::env::var("DB_URL")
            .expect("DB_URL must be set for --ignored tests")
            .into_boxed_str(),
    );
    vec![("DB_URL", url), ("EHR_REQUIRE_AUTH", "false")]
}

/// Six random Armenian letters: unlike every other name in a kept test database.
fn name() -> String {
    uuid::Uuid::new_v4()
        .as_bytes()
        .iter()
        .take(6)
        .filter_map(|b| char::from_u32(0x0561 + u32::from(*b % 38)))
        .collect()
}

/// How the patient's log says each access that listed them came about.
async fn listed(db: &PgPool, id: &str) -> Vec<String> {
    sqlx::query(
        "SELECT detail->>'listed_by' AS how FROM audit_events
          WHERE patient_ref = $1 AND action = 'R' AND outcome = 0 AND detail ? 'listed_by' ORDER BY id",
    )
    .bind(format!("Patient/{id}"))
    .fetch_all(db)
    .await
    .unwrap()
    .iter()
    .map(|r| r.get("how"))
    .collect()
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_patient_shown_by_search_match_or_duplicate_check_has_it_in_their_log() {
    request_with::<App, _, _>(&settings(), |server, ctx| async move {
        let db = ctx.pool();
        let mut people = Vec::new();
        for _ in 0..2 {
            let family = name();
            let born = crate::birth_dates::unshared();
            let patient =
                json!({ "names": [{ "family": family, "given": [name()] }], "birth_date": born });
            let made = server
                .post("/api/patients")
                .json(&json!({ "patient": patient }))
                .await;
            assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
            let id = made.json::<Value>()["id"].as_str().unwrap().to_string();
            people.push((id, family, patient));
        }
        let (shown, family, patient) = &people[0];
        let (other, ..) = &people[1];
        assert!(listed(&db, shown).await.is_empty());

        let found = server
            .get("/api/patients")
            .add_query_param("family", family)
            .await;
        assert_eq!(found.status_code(), StatusCode::OK, "{}", found.text());
        assert_eq!(listed(&db, shown).await, ["search"]);

        let fhir = server
            .get("/fhir/R4/Patient")
            .add_query_param("family", family)
            .await;
        assert_eq!(fhir.status_code(), StatusCode::OK, "{}", fhir.text());
        assert_eq!(listed(&db, shown).await, ["search", "search"]);

        let supplied = json!({
            "resourceType": "Parameters",
            "parameter": [{ "name": "resource", "resource": {
                "resourceType": "Patient",
                "name": [{ "family": family, "given": patient["names"][0]["given"] }],
                "birthDate": patient["birth_date"],
            }}],
        });
        let matched = server
            .post("/fhir/R4/Patient/$match")
            .text(supplied.to_string())
            .await;
        assert_eq!(matched.status_code(), StatusCode::OK, "{}", matched.text());
        assert_eq!(listed(&db, shown).await, ["search", "search", "$match"]);

        let again = server
            .post("/api/patients")
            .json(&json!({ "patient": patient }))
            .await;
        assert_eq!(
            again.status_code(),
            StatusCode::CONFLICT,
            "{}",
            again.text()
        );
        assert_eq!(
            listed(&db, shown).await,
            ["search", "search", "$match", "duplicate-check"]
        );

        // A search that finds nobody, and everything above, put nothing in the other person's log.
        let nobody = server
            .get("/api/patients")
            .add_query_param("family", name())
            .await;
        assert_eq!(nobody.status_code(), StatusCode::OK);
        assert!(listed(&db, other).await.is_empty());
    })
    .await;
}
