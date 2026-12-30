//! DB-gated, through the real router with login off (PR-6): `GET /api/patients/{id}` and a versioned change answer
//! with an `ETag` (the read's covers its whole answer, so a merge under one version is never a 304); `If-Match` stands in for the body's `expected_version`, a stale one is the same 409, and one that
//! disagrees with the body, one on a route that changes no version, or one that is not a version is 422.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main http_rest_versions:: -- --ignored --test-threads=1
//! ```

use axa_test::prelude::request_with;
use axum::http::{HeaderName, HeaderValue, StatusCode, header};
use electronic_health_record::app::App;
use electronic_health_record_matcher::{HumanName, Patient};
use serde_json::{Value, json};

fn settings() -> Vec<(&'static str, &'static str)> {
    let url: &'static str = Box::leak(
        std::env::var("DB_URL")
            .expect("DB_URL must be set for --ignored tests")
            .into_boxed_str(),
    );
    vec![("DB_URL", url), ("EHR_REQUIRE_AUTH", "false")]
}

fn letters() -> String {
    let mut n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let mut s = String::new();
    while n > 0 {
        s.push((b'a' + (n % 26) as u8) as char);
        n /= 26;
    }
    s
}

fn if_match(v: &'static str) -> (HeaderName, HeaderValue) {
    (header::IF_MATCH, HeaderValue::from_static(v))
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn if_match_stands_in_for_expected_version_and_a_versioned_record_carries_its_etag() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let person = serde_json::to_value(Patient {
            names: vec![HumanName {
                family: Some(format!("rv{}", letters())),
                given: vec!["Sam".into()], goes_by: None, no_middle_name: false, }],
            birth_date: Some("1975-06-01".into()),
            ..Default::default()
        })
        .unwrap();
        let made = server
            .post("/api/patients")
            .json(&json!({ "patient": person, "override_reason": "test setup" }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let id = made.json::<Value>()["id"].as_str().unwrap().to_string();

        // The one versioned read carries its version; a list does not.
        let read = server.get(&format!("/api/patients/{id}")).await;
        assert_eq!(read.status_code(), StatusCode::OK, "{}", read.text());
        // The read's tag is its version and a digest of the whole answer (H-105).
        let read_tag = read.headers()[header::ETAG].to_str().unwrap().to_string();
        assert!(read_tag.starts_with("W/\"1-") && read_tag.len() == "W/\"1-\"".len() + 16, "{read_tag}");
        let list = server.get(&format!("/api/patients/{id}/allergies")).await;
        assert!(list.headers().get(header::ETAG).is_none());

        let path = format!("/api/patients/{id}/allergies");
        let allergy = json!({ "substance": "Latex", "status": "active" });
        // A create changes no version: If-Match there is refused, never ignored.
        let (h, v) = if_match("W/\"1\"");
        let r = server.post(&path).add_header(h, v).json(&json!({ "allergy": allergy })).await;
        assert_eq!(r.status_code(), StatusCode::UNPROCESSABLE_ENTITY, "{}", r.text());
        let r = server.post(&path).json(&json!({ "allergy": allergy })).await;
        assert_eq!(r.status_code(), StatusCode::CREATED, "{}", r.text());
        let one = format!("{path}/{}", r.json::<Value>()["id"].as_str().unwrap());

        // If-Match alone is the expected version; the answer carries the new one.
        let ended = json!({ "allergy": { "substance": "Latex", "status": "inactive" }, "reason": "outgrown" });
        let (h, v) = if_match("W/\"1\"");
        let r = server.put(&one).add_header(h, v).json(&ended).await;
        assert_eq!(r.status_code(), StatusCode::OK, "{}", r.text());
        assert_eq!(r.headers()[header::ETAG], "W/\"2\"");
        // A stale one is the same 409 as a stale expected_version.
        let (h, v) = if_match("\"1\"");
        let r = server.put(&one).add_header(h, v).json(&ended).await;
        assert_eq!(r.status_code(), StatusCode::CONFLICT, "{}", r.text());
        // Disagreeing with the body, or not a version, is 422.
        let mut both = ended.clone();
        both["expected_version"] = json!(1);
        let (h, v) = if_match("W/\"2\"");
        let r = server.put(&one).add_header(h, v).json(&both).await;
        assert_eq!(r.status_code(), StatusCode::UNPROCESSABLE_ENTITY, "{}", r.text());
        assert!(r.text().contains("If-Match and expected_version"), "{}", r.text());
        // A version that is there and is not a whole number is refused, never replaced by the header's (AC-8).
        for bad in [json!("2"), json!(null), json!(2.5), json!(true), json!([2])] {
            let mut body = ended.clone();
            body["expected_version"] = bad.clone();
            let (h, v) = if_match("W/\"2\"");
            let r = server.put(&one).add_header(h, v).json(&body).await;
            assert_eq!(r.status_code(), StatusCode::UNPROCESSABLE_ENTITY, "{bad}: {}", r.text());
            assert!(r.text().contains("expected_version must be a whole number"), "{bad}: {}", r.text());
        }
        for bad in ["*", "2", "W/\"0\""] {
            let (h, v) = if_match(bad);
            let r = server.put(&one).add_header(h, v).json(&ended).await;
            assert_eq!(r.status_code(), StatusCode::UNPROCESSABLE_ENTITY, "{bad}: {}", r.text());
        }
        // Without If-Match nothing changes: the body's expected_version is still the way.
        let mut plain = ended.clone();
        plain["expected_version"] = json!(2);
        let r = server.put(&one).json(&plain).await;
        assert_eq!(r.status_code(), StatusCode::OK, "{}", r.text());
        assert_eq!(r.headers()[header::ETAG], "W/\"3\"");
    })
    .await;
}

/// A 304 for a patient whose merge status changed under the same version would show a clinician a record without
/// "this record replaces another" (H-105). The read's tag covers the whole answer, not the version alone.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_read_is_not_modified_only_while_its_whole_answer_is_the_same() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let family = format!("rv{}", letters());
        let mut ids = Vec::new();
        for _ in 0..2 {
            let made = server
                .post("/api/patients")
                .json(&json!({
                    "patient": { "names": [{ "family": family, "given": ["Sam"] }], "birth_date": "1975-06-01",
                                 "identifiers": [], "addresses": [], "telecom": [] },
                    "override_reason": "test: two records of one person"
                }))
                .await;
            assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
            ids.push(made.json::<Value>()["id"].as_str().unwrap().to_string());
        }
        let (target, source) = (&ids[0], &ids[1]);
        let path = format!("/api/patients/{target}");
        let first = server.get(&path).await;
        assert_eq!(first.status_code(), StatusCode::OK, "{}", first.text());
        let tag = first.headers()[header::ETAG].clone();

        // Unchanged: the tag held is the tag of the answer, so 304.
        let again = server.get(&path).add_header(header::IF_NONE_MATCH, tag.clone()).await;
        assert_eq!(again.status_code(), StatusCode::NOT_MODIFIED, "{}", again.text());

        // A merge changes what the read says, not the record's version.
        let merged = server
            .post(&format!("{path}/merge"))
            .json(&json!({ "source": source, "reason": "same person" }))
            .await;
        assert_eq!(merged.status_code(), StatusCode::CREATED, "{}", merged.text());
        let after = server.get(&path).add_header(header::IF_NONE_MATCH, tag.clone()).await;
        assert_eq!(after.status_code(), StatusCode::OK, "a stale tag must not hide the merge");
        let body = after.json::<Value>();
        assert_eq!(body["version"], first.json::<Value>()["version"], "the version did not move: {body}");
        assert!(body.to_string().contains(source.as_str()), "the answer names what it replaces: {body}");
        assert_ne!(after.headers()[header::ETAG], tag);

        // The read's tag is still taken by If-Match on a write: only its version counts there.
        let read_tag = after.headers()[header::ETAG].clone();
        let mut patient = body["patient"].clone();
        patient["birth_date"] = json!("1975-06-02");
        let r = server
            .put(&path)
            .add_header(header::IF_MATCH, read_tag)
            .json(&json!({ "patient": patient, "reason": "typo" }))
            .await;
        assert_eq!(r.status_code(), StatusCode::OK, "{}", r.text());
    })
    .await;
}

/// The FHIR Patient read must carry the bare version as its tag (FHIR's rule), and its answer says more (`link`,
/// `active` after a merge): so it never answers 304, whatever `If-None-Match` holds (H-105).
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_fhir_patient_read_is_never_not_modified() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let family = format!("rv{}", letters());
        let mut ids = Vec::new();
        for _ in 0..2 {
            let made = server
                .post("/api/patients")
                .json(&json!({
                    "patient": { "names": [{ "family": family, "given": ["Sam"] }], "birth_date": "1975-06-01",
                                 "identifiers": [], "addresses": [], "telecom": [] },
                    "override_reason": "test: two records of one person"
                }))
                .await;
            assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
            ids.push(made.json::<Value>()["id"].as_str().unwrap().to_string());
        }
        let (target, source) = (&ids[0], &ids[1]);
        for release in ["R4", "R5"] {
            let path = format!("/fhir/{release}/Patient/{target}");
            let first = server.get(&path).await;
            assert_eq!(first.status_code(), StatusCode::OK, "{}", first.text());
            let tag = first.headers()[header::ETAG].clone();
            let again = server.get(&path).add_header(header::IF_NONE_MATCH, tag.clone()).await;
            assert_eq!(again.status_code(), StatusCode::OK, "{release}: never a 304");
        }
        let tag = server.get(&format!("/fhir/R4/Patient/{target}")).await.headers()[header::ETAG].clone();
        let merged = server
            .post(&format!("/api/patients/{target}/merge"))
            .json(&json!({ "source": source, "reason": "same person" }))
            .await;
        assert_eq!(merged.status_code(), StatusCode::CREATED, "{}", merged.text());
        for release in ["R4", "R5"] {
            let after = server
                .get(&format!("/fhir/{release}/Patient/{target}"))
                .add_header(header::IF_NONE_MATCH, tag.clone())
                .await;
            assert_eq!(after.status_code(), StatusCode::OK, "{release}: a stale tag must not hide the merge");
            assert_eq!(after.headers()[header::ETAG], tag, "{release}: the version did not move");
            assert!(after.text().contains("replaces"), "{release}: {}", after.text());
        }
        let cap = server.get("/fhir/R4/metadata").await.json::<Value>();
        let patient = cap["rest"][0]["resource"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["type"] == "Patient")
            .unwrap()
            .clone();
        assert_eq!(patient["conditionalRead"], "not-supported");
    })
    .await;
}

/// Every route the document says takes `expected_version` takes `If-Match` (PR-6's acceptance, one route at a time):
/// a tag that disagrees with the body's `expected_version` is the layer's 422 on each, so the header reaches each one.
/// That it then becomes the route's own stale-version 409 is shown on the allergy route above; it is one code path.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn every_versioned_route_takes_if_match() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let (writes, _) = electronic_health_record::rest_versions::from_document(
            &electronic_health_record::openapi::document(),
        );
        assert!(writes.len() >= 29, "{}", writes.len());
        let any_id = "00000000-0000-4000-8000-000000000001";
        for (method, template) in &writes {
            let mut path = template.clone();
            while let (Some(a), Some(b)) = (path.find('{'), path.find('}')) {
                path.replace_range(a..=b, any_id);
            }
            let body = json!({ "expected_version": 1 });
            let (h, v) = if_match("W/\"2\"");
            let r = match method.as_str() {
                "PUT" => server.put(&path).add_header(h, v).json(&body).await,
                "POST" => server.post(&path).add_header(h, v).json(&body).await,
                "PATCH" => server.patch(&path).add_header(h, v).json(&body).await,
                other => panic!("{other} {template}: a versioned method this test does not send"),
            };
            assert_eq!(
                r.status_code(),
                StatusCode::UNPROCESSABLE_ENTITY,
                "{method} {template}: {}",
                r.text()
            );
            assert!(
                r.text().contains("If-Match and expected_version"),
                "{method} {template}: {}",
                r.text()
            );
        }
    })
    .await;
}
