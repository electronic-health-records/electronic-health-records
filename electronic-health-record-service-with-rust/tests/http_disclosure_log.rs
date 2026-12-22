//! EHDS-1: whoever is shown a patient leaves that in the patient's own access log. A search, `Patient/$match` and
//! the refusal of a likely duplicate each show a patient's identity; each must be in that patient's log, and in
//! nobody else's. So must the report of merged groups that clash. The other lists across patients are checked by their own
//! tests, through `tests/shown`; `tests/refusal_census.rs` holds the whole set.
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

        let r5 = server
            .get("/fhir/R5/Patient")
            .add_query_param("family", family)
            .await;
        assert_eq!(r5.status_code(), StatusCode::OK, "{}", r5.text());
        assert_eq!(listed(&db, shown).await, ["search"; 3]);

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
        assert_eq!(
            listed(&db, shown).await,
            ["search", "search", "search", "$match"]
        );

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
            ["search", "search", "search", "$match", "duplicate-check"]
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

/// A valid national number that no other test or earlier run is likely to hold.
fn national_number() -> String {
    (0..)
        .find_map(|_| {
            let nine = uuid::Uuid::new_v4().as_u128() % 1_000_000_000;
            (0..10)
                .map(|check| format!("{nine:09}{check}"))
                .find(|n| electronic_health_record_matcher::is_valid_national_number(n))
        })
        .unwrap()
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn records_named_in_the_report_of_clashing_groups_have_it_in_their_logs() {
    request_with::<App, _, _>(&settings(), |server, ctx| async move {
        let db = ctx.pool();
        let mut ids = Vec::new();
        for _ in 0..2 {
            let patient = json!({
                "names": [{ "family": name(), "given": [name()] }],
                "birth_date": crate::birth_dates::unshared(),
                "identifiers": [{
                    "system": electronic_health_record_matcher::NATIONAL_NUMBER_SYSTEM,
                    "value": national_number(),
                }],
            });
            let made = server.post("/api/patients").json(&json!({ "patient": patient })).await;
            assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
            ids.push(made.json::<Value>()["id"].as_str().unwrap().to_string());
        }
        // A merge refuses to make such a group now, so it is written as one once was (tests/links_store.rs).
        sqlx::query(
            "INSERT INTO patient_link_versions
                 (link_id, version, author, reason, source_patient_id, target_patient_id, status, match_score,
                  match_decision)
             VALUES (gen_random_uuid(), 1, 't', 'joined before the check', $1::uuid, $2::uuid, 'active', 0.75, 'review')",
        )
        .bind(&ids[0])
        .bind(&ids[1])
        .execute(&db)
        .await
        .unwrap();
        let mut after = Value::Null;
        loop {
            let mut ask = server.get("/api/patient-links/clashes");
            if let Some(a) = after.as_str() {
                ask = ask.add_query_param("after", a);
            }
            let page = ask.await;
            assert_eq!(page.status_code(), StatusCode::OK, "{}", page.text());
            let report = page.json::<Value>();
            if report["clashes"].to_string().contains(&ids[0]) {
                break;
            }
            after = report["next"].clone();
            assert!(after.is_string(), "the group is not in the report");
        }
        // Each once, though the survivor is named twice.
        for id in &ids {
            assert_eq!(listed(&db, id).await, ["link-clashes"], "{id}");
        }
    })
    .await;
}
