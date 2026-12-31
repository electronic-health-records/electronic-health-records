//! DB-gated, through the real router (`controllers::all_routes()`, the route gate and the audit
//! chain, booted by `axa-test` with login off): the shapes of the duplicate refusal and
//! of the FHIR refusals (CQ-16). Not covered here: consent masking of candidates and the
//! break-glass flag (both are in `http_roles.rs`).
//!
//! ```text
//! TEST_DB_PORT=5543 podman compose -f compose.test.yaml up -d --wait
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main http_patients:: -- --ignored --test-threads=1
//! ```

use crate::birth_dates::unshared as dob;
use axa_test::prelude::request_with;
use axum::http::{HeaderName, HeaderValue, StatusCode};
use electronic_health_record::app::App;
use electronic_health_record::pool::Pool;
use electronic_health_record_matcher::{HumanName, Patient};

/// A family name no earlier run shares: letters only, from the clock, so the matcher's name
/// similarity stays low against patients left in the database by other runs.
fn tag(label: &str) -> String {
    let mut n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let mut letters = String::new();
    while n > 0 {
        letters.push((b'a' + (n % 26) as u8) as char);
        n /= 26;
    }
    format!("{label}{letters}")
}

fn patient(family: &str, dob: &str) -> serde_json::Value {
    serde_json::to_value(Patient {
        names: vec![HumanName {
            family: Some(family.into()),
            given: vec![family.into()],
            goes_by: None,
            no_middle_name: false,
        }],
        birth_date: Some(dob.into()),
        ..Default::default()
    })
    .unwrap()
}

/// This app's own settings: login off, no process environment written, so the file can join `main.rs`.
fn settings() -> Vec<(&'static str, &'static str)> {
    // Leaked on purpose: a test process is short, and `request_with` wants settings that outlive the call.
    let url: &'static str = Box::leak(
        std::env::var("DB_URL")
            .expect("DB_URL must be set for --ignored tests")
            .into_boxed_str(),
    );
    vec![("DB_URL", url), ("EHR_REQUIRE_AUTH", "false")]
}

/// ER-5, H-002. Registrations that arrive at once through the route: of one person, one is stored and the others are
/// refused with the candidate; of different people, each gets an identifier of its own.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn simultaneous_registrations_neither_double_a_person_nor_share_an_identifier() {
    let mut pooled = settings();
    // More than one connection, so that the requests really are in the database together.
    pooled.push(("DB_MAX_CONNECTIONS", "4"));
    request_with::<App, _, _>(&pooled, |server, _ctx| async move {
        let register = async |body: serde_json::Value| {
            let r = server.post("/api/patients").json(&body).await;
            (r.status_code(), r.json::<serde_json::Value>())
        };
        // A kept test database holds many people with any birth date, so the names must be unlike all of them: six
        // random Armenian letters, a script no other test writes, share almost nothing with any name.
        let random = || {
            uuid::Uuid::new_v4()
                .as_bytes()
                .iter()
                .take(6)
                .filter_map(|b| char::from_u32(0x0561 + u32::from(*b % 38)))
                .collect::<String>()
        };
        let one = serde_json::json!({ "patient": patient(&random(), &dob()) });
        let (a, b, c, d) = tokio::join!(
            register(one.clone()),
            register(one.clone()),
            register(one.clone()),
            register(one.clone())
        );
        let answers = [a, b, c, d];
        let created = answers
            .iter()
            .filter(|(status, _)| *status == StatusCode::CREATED)
            .count();
        assert_eq!(created, 1, "{answers:?}");
        assert!(
            answers
                .iter()
                .all(|(status, _)| [StatusCode::CREATED, StatusCode::CONFLICT].contains(status)),
            "{answers:?}"
        );

        // Different people: names and birth dates that share nothing.
        let other = || serde_json::json!({ "patient": patient(&random(), &dob()) });
        let (a, b, c, d) = tokio::join!(
            register(other()),
            register(other()),
            register(other()),
            register(other())
        );
        let mut ids = std::collections::BTreeSet::new();
        for (status, body) in [a, b, c, d] {
            assert_eq!(status, StatusCode::CREATED, "{body}");
            assert!(
                ids.insert(body["id"].as_str().unwrap().to_string()),
                "{body}"
            );
        }
    })
    .await;
}

/// GN-3: a given name narrows a search here and in FHIR, and is refused alone in both.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_given_name_narrows_a_search_and_is_no_search_alone() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let family = tag("Narrowed");
        let mut body = patient(&family, &dob());
        body["names"][0]["given"] = serde_json::json!(["James", "Robert"]);
        let made = server
            .post("/api/patients")
            .json(&serde_json::json!({ "patient": body }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        for (path, list) in [
            ("/api/patients", "results"),
            ("/fhir/R4/Patient", "entry"),
            ("/fhir/R5/Patient", "entry"),
        ] {
            for (given, expected) in [("robert", 1), ("James", 1), ("Robin", 0)] {
                let r = server
                    .get(&format!("{path}?family={family}&given={given}"))
                    .await;
                assert_eq!(r.status_code(), StatusCode::OK, "{path}: {}", r.text());
                let found = r.json::<serde_json::Value>()[list]
                    .as_array()
                    .map_or(0, Vec::len);
                assert_eq!(found, expected, "{path} {given}");
            }
            let alone = server.get(&format!("{path}?given=Robert")).await;
            assert_eq!(
                alone.status_code(),
                StatusCode::BAD_REQUEST,
                "{path}: {}",
                alone.text()
            );
        }
    })
    .await;
}

/// CQ-53: a read says the latest photo record version, so that a photo can follow a withdrawn one.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_photo_can_be_added_again_after_a_withdrawal_with_the_version_the_read_gives() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let png: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3];
        let body = serde_json::json!({ "patient": patient(&tag("photo"), &dob()) });
        let made = server.post("/api/patients").json(&body).await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let id = made.json::<serde_json::Value>()["id"]
            .as_str()
            .unwrap()
            .to_string();
        let read = async || {
            let r = server.get(&format!("/api/patients/{id}")).await;
            let v = r.json::<serde_json::Value>();
            (
                v["photo_version"].clone(),
                v["photo_record_version"].clone(),
            )
        };
        let put = async |expected: i64| {
            server
                .put(&format!(
                    "/api/patients/{id}/photo?expected_version={expected}"
                ))
                .bytes(png.to_vec().into())
                .await
                .status_code()
        };
        let none = serde_json::Value::Null;
        assert_eq!(read().await, (none.clone(), none.clone()));
        assert_eq!(put(0).await, StatusCode::OK);
        assert_eq!(read().await, (1.into(), 1.into()));
        let withdrawn = server
            .post(&format!(
                "/api/patients/{id}/photo/withdraw?expected_version=1"
            ))
            .await;
        assert_eq!(
            withdrawn.status_code(),
            StatusCode::OK,
            "{}",
            withdrawn.text()
        );
        assert_eq!(read().await, (none, 2.into()));
        // A writer who has not read since is still refused.
        assert_eq!(put(0).await, StatusCode::CONFLICT);
        assert_eq!(put(2).await, StatusCode::OK);
        assert_eq!(read().await, (3.into(), 3.into()));
    })
    .await;
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_likely_duplicate_is_409_with_candidates_and_an_override_needs_a_reason() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let family = tag("dup");
        let born = dob();
        let body = serde_json::json!({ "patient": patient(&family, &born) });
        let first = server.post("/api/patients").json(&body).await;
        assert_eq!(first.status_code(), StatusCode::CREATED, "{}", first.text());

        let again = server.post("/api/patients").json(&body).await;
        assert_eq!(again.status_code(), StatusCode::CONFLICT);
        let json: serde_json::Value = again.json();
        let candidates = json["candidates"]
            .as_array()
            .expect("candidates in the 409");
        assert!(!candidates.is_empty());
        assert!(candidates[0].get("score").is_some());

        let blank = serde_json::json!({
            "patient": patient(&family, &born), "override_reason": "  "
        });
        let refused = server.post("/api/patients").json(&blank).await;
        assert_eq!(refused.status_code(), StatusCode::CONFLICT);

        let with_reason = serde_json::json!({
            "patient": patient(&family, &born), "override_reason": "twins"
        });
        let ok = server.post("/api/patients").json(&with_reason).await;
        assert_eq!(ok.status_code(), StatusCode::CREATED, "{}", ok.text());
    })
    .await;
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_search_for_a_birth_date_written_another_way_is_refused_and_never_finds_nobody() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let family = tag("written");
        let made = server
            .post("/api/patients")
            .json(&serde_json::json!({ "patient": patient(&family, "1980-03-14"), "override_reason": "test setup" }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        for unreadable in ["14/03/1980", "19800314", "1980-3-14", "1980-02-30", "14.03.1980"] {
            for (path, name) in [("/api/patients", "birth_date"), ("/fhir/R4/Patient", "birthdate")] {
                let answer = server
                    .get(path)
                    .add_query_param("family", &family)
                    .add_query_param(name, unreadable)
                    .await;
                assert_eq!(answer.status_code(), StatusCode::BAD_REQUEST, "{path} {unreadable}");
                assert!(!answer.text().contains(unreadable), "the value is quoted");
                if path == "/api/patients" {
                    let body: serde_json::Value = answer.json();
                    assert_eq!(body["error_codes"], serde_json::json!(["birth_date_invalid"]));
                    assert_eq!(body["errors"].as_array().unwrap().len(), 1);
                }
            }
        }
        for (written, found) in [("1980-03-14", 1), (" 1980-03-14 ", 1), ("1980", 1), ("1981", 0), ("", 1)] {
            let answer = server
                .get("/api/patients")
                .add_query_param("family", &family)
                .add_query_param("birth_date", written)
                .await;
            assert_eq!(answer.status_code(), StatusCode::OK, "{written:?}");
            let body: serde_json::Value = answer.json();
            assert_eq!(body["results"].as_array().unwrap().len(), found, "{written:?}");
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_whole_birth_date_finds_a_record_that_holds_the_year_and_in_fhir_the_year_has_to_be_asked_for()
 {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let family = tag("onlyyear");
        let made = server
            .post("/api/patients")
            .json(&serde_json::json!({ "patient": patient(&family, "1980"), "override_reason": "test setup" }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let found = async |path: &str, name: &str, typed: &str| {
            let answer = server
                .get(path)
                .add_query_param("family", &family)
                .add_query_param(name, typed)
                .await;
            assert_eq!(answer.status_code(), StatusCode::OK, "{}", answer.text());
            answer.text().contains(&family)
        };
        for (typed, rest, fhir) in [("1980-03-14", true, false), ("1980", true, true), ("1981-03-14", false, false)] {
            assert_eq!(found("/api/patients", "birth_date", typed).await, rest, "{typed}");
            assert_eq!(found("/fhir/R4/Patient", "birthdate", typed).await, fhir, "{typed}");
        }
        // A request cannot ask to leave the less exact ones out: what it does not know is ignored.
        assert!(found("/api/patients?only_as_exact=true", "birth_date", "1980-03-14").await);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn fhir_refusals_are_operation_outcomes_and_never_carry_candidates() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let family = tag("fhir");
        let created = server
            .post("/api/patients")
            // Setup, not the thing under test: a long-lived test database can hold a record this one
            // resembles by chance (a birth date repeats), which would answer 409, so the override is given.
            .json(&serde_json::json!({
                "patient": patient(&family, &dob()),
                "override_reason": "test setup; earlier runs may have left a similar record"
            }))
            .await;
        assert_eq!(
            created.status_code(),
            StatusCode::CREATED,
            "{}",
            created.text()
        );
        let id = created.json::<serde_json::Value>()["id"]
            .as_str()
            .expect("id")
            .to_string();

        // The read carries the site's time zone for the banner's age (RC-9): UTC unless `EHR_SITE_TIME_ZONE` is set.
        let view = server.get(&format!("/api/patients/{id}")).await;
        assert_eq!(view.status_code(), StatusCode::OK);
        assert_eq!(view.json::<serde_json::Value>()["site_time_zone"], "UTC");
        assert_eq!(view.json::<serde_json::Value>()["site_time_zone_set"], false);

        // Update without If-Match: 428 OperationOutcome.
        let read = server.get(&format!("/fhir/R4/Patient/{id}")).await;
        assert_eq!(read.status_code(), StatusCode::OK);
        assert_eq!(read.header("etag"), "W/\"1\"");
        let resource: serde_json::Value = read.json();

        // A read is never 304, even holding the current tag (H-105): the tag is the version, and the answer says more
        // (a merge's `link`). It was 304 from `axa`'s stack (0.7) until 2026-12-14. A stale tag is a full 200 too.
        let fresh = server
            .get(&format!("/fhir/R4/Patient/{id}"))
            .add_header("if-none-match", "W/\"1\"")
            .await;
        assert_eq!(fresh.status_code(), StatusCode::OK);
        assert_eq!(fresh.header("etag"), "W/\"1\"");
        assert!(!fresh.text().is_empty());
        let older = server
            .get(&format!("/fhir/R4/Patient/{id}"))
            .add_header("if-none-match", "W/\"0\"")
            .await;
        assert_eq!(older.status_code(), StatusCode::OK);
        let put = server
            .put(&format!("/fhir/R4/Patient/{id}"))
            .json(&resource)
            .await;
        assert_eq!(put.status_code(), StatusCode::PRECONDITION_REQUIRED);
        assert_eq!(
            put.json::<serde_json::Value>()["resourceType"],
            "OperationOutcome"
        );

        // A stale If-Match: 412.
        let stale = server
            .put(&format!("/fhir/R4/Patient/{id}"))
            .add_header(
                HeaderName::from_static("if-match"),
                HeaderValue::from_static("W/\"7\""),
            )
            .json(&resource)
            .await;
        assert_eq!(stale.status_code(), StatusCode::PRECONDITION_FAILED);

        // A search parameter the facade does not read is a 400 naming it, never a silently
        // unfiltered list (IO-1); result-shaping `_count` still passes.
        for url in [
            format!("/fhir/R4/Patient?family={family}&gender=female"),
            format!("/fhir/R4/AllergyIntolerance?patient={id}&category=food"),
            "/fhir/R4/AuditEvent?_id=1".to_string(),
        ] {
            let refused = server.get(&url).await;
            assert_eq!(refused.status_code(), StatusCode::BAD_REQUEST, "{url}");
            let body: serde_json::Value = refused.json();
            assert_eq!(body["resourceType"], "OperationOutcome", "{url}");
            assert!(body.to_string().contains("not supported"), "{url}: {body}");
        }
        let counted = server
            .get(&format!("/fhir/R4/Patient?family={family}&_count=5"))
            .await;
        assert_eq!(counted.status_code(), StatusCode::OK);

        // What was entered in error is asked for by name (AG-3): it is not in the plain list, and is in both releases.
        let words = tag("substance");
        let allergy = |status: &str| serde_json::json!({ "substance": words, "status": status });
        let made = server
            .post(&format!("/api/patients/{id}/allergies"))
            .json(&serde_json::json!({ "allergy": allergy("active") }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let allergy_id = made.json::<serde_json::Value>()["id"]
            .as_str()
            .expect("id")
            .to_string();
        let retracted_url = |r: &str| {
            format!("/fhir/{r}/AllergyIntolerance?patient={id}&verification-status=entered-in-error")
        };
        let before = server.get(&retracted_url("R4")).await.text();
        assert!(!before.contains(&allergy_id), "it stands: {before}");
        let mistake = server
            .put(&format!("/api/patients/{id}/allergies/{allergy_id}"))
            .json(&serde_json::json!({
                "allergy": allergy("entered-in-error"), "expected_version": 1, "reason": "wrong patient"
            }))
            .await;
        assert_eq!(mistake.status_code(), StatusCode::OK, "{}", mistake.text());
        for release in ["R4", "R5"] {
            let plain = server
                .get(&format!("/fhir/{release}/AllergyIntolerance?patient={id}"))
                .await
                .text();
            assert!(!plain.contains(&allergy_id), "{release}: {plain}");
            let asked = server.get(&retracted_url(release)).await;
            assert_eq!(asked.status_code(), StatusCode::OK, "{release}: {}", asked.text());
            let body: serde_json::Value = asked.json();
            let sent = &body["entry"][0]["resource"];
            assert_eq!(sent["id"], allergy_id, "{release}: {body}");
            assert_eq!(sent["meta"]["versionId"], "2");
            assert_eq!(
                sent["verificationStatus"]["coding"][0]["code"],
                "entered-in-error"
            );
            assert!(!body.to_string().contains(&words), "{release}: {body}");
            let vitals = server
                .get(&format!(
                    "/fhir/{release}/Observation?patient={id}&status=entered-in-error"
                ))
                .await;
            assert_eq!(vitals.status_code(), StatusCode::OK, "{}", vitals.text());
        }
        let other = server
            .get(&format!(
                "/fhir/R4/AllergyIntolerance?patient={id}&verification-status=confirmed"
            ))
            .await;
        assert_eq!(other.status_code(), StatusCode::BAD_REQUEST);

        // Problems the same way (EH-15): how sure, a cause that is pointed at, and a mistake only when asked for.
        let title = tag("problem");
        let record = |certainty: &str, status: &str, due_to: Option<&str>| {
            let mut r = serde_json::json!({ "title": title, "certainty": certainty, "status": status });
            if let Some(cause) = due_to {
                r["due_to"] = serde_json::json!(cause);
            }
            r
        };
        let mut problems = Vec::new();
        for r in [record("confirmed", "active", None), record("differential", "active", None)] {
            let mut r = r;
            if let Some(first) = problems.first() {
                r["due_to"] = serde_json::json!(first);
            }
            let made = server
                .post(&format!("/api/patients/{id}/problems"))
                .json(&serde_json::json!({ "record": r }))
                .await;
            assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
            let made: serde_json::Value = made.json();
            problems.push(made["id"].as_str().expect("id").to_string());
        }
        let conditions = |r: &str, more: &str| format!("/fhir/{r}/Condition?patient={id}{more}");
        for release in ["R4", "R5"] {
            let body: serde_json::Value = server.get(&conditions(release, "")).await.json();
            let sent: Vec<&serde_json::Value> =
                body["entry"].as_array().expect("entries").iter().map(|e| &e["resource"]).collect();
            assert_eq!(sent.len(), 2, "{release}: {body}");
            for (r, certainty) in sent.iter().zip(["confirmed", "differential"]) {
                assert_eq!(r["verificationStatus"]["coding"][0]["code"], certainty, "{release}");
                assert_eq!(r["code"]["text"], title);
            }
            assert_eq!(
                sent[1]["extension"][0]["valueReference"]["reference"],
                format!("Condition/{}", problems[0])
            );
            // One by its id is the same resource, cause included, whatever the case of the id (EH-15).
            for (n, pid) in problems.iter().enumerate() {
                for asked in [pid.clone(), pid.to_uppercase()] {
                    let one = server.get(&format!("/fhir/{release}/Condition/{asked}")).await;
                    assert_eq!(one.status_code(), StatusCode::OK, "{release}: {}", one.text());
                    assert_eq!(&one.json::<serde_json::Value>(), sent[n], "{release}");
                }
            }
            for missing in ["00000000-0000-4000-8000-000000000000", "not-an-id", &id] {
                let none = server.get(&format!("/fhir/{release}/Condition/{missing}")).await;
                assert_eq!(none.status_code(), StatusCode::NOT_FOUND, "{release} {missing}: {}", none.text());
                assert_eq!(none.json::<serde_json::Value>()["resourceType"], "OperationOutcome");
            }
        }
        let mistake = server
            .put(&format!("/api/patients/{id}/problems/{}", problems[1]))
            .json(&serde_json::json!({
                "record": record("differential", "entered-in-error", Some(&problems[0])),
                "expected_version": 1, "reason": "wrong patient"
            }))
            .await;
        assert_eq!(mistake.status_code(), StatusCode::OK, "{}", mistake.text());
        for release in ["R4", "R5"] {
            let plain = server.get(&conditions(release, "")).await.text();
            assert!(plain.contains(&problems[0]) && !plain.contains(&problems[1]), "{release}: {plain}");
            let asked = server
                .get(&conditions(release, "&verification-status=entered-in-error"))
                .await;
            assert_eq!(asked.status_code(), StatusCode::OK, "{release}: {}", asked.text());
            let body: serde_json::Value = asked.json();
            assert_eq!(body["entry"][0]["resource"]["id"], problems[1], "{release}: {body}");
            assert!(!body.to_string().contains(&title), "{release}: {body}");
            // A receiver that holds its id is told that it is withdrawn, and nothing more.
            let one = server.get(&format!("/fhir/{release}/Condition/{}", problems[1])).await;
            assert_eq!(one.status_code(), StatusCode::OK, "{release}: {}", one.text());
            assert_eq!(one.json::<serde_json::Value>(), body["entry"][0]["resource"], "{release}");
        }
        for (more, status) in [
            ("&verification-status=confirmed", StatusCode::BAD_REQUEST),
            ("&clinical-status=active", StatusCode::BAD_REQUEST),
        ] {
            assert_eq!(server.get(&conditions("R4", more)).await.status_code(), status, "{more}");
        }

        // A duplicate through FHIR: 409, an OperationOutcome, no candidates.
        let mut dup = resource.clone();
        dup.as_object_mut().unwrap().remove("id");
        let conflict = server.post("/fhir/R4/Patient").json(&dup).await;
        assert_eq!(conflict.status_code(), StatusCode::CONFLICT);
        let outcome: serde_json::Value = conflict.json();
        assert_eq!(outcome["resourceType"], "OperationOutcome");
        assert!(!outcome.to_string().contains(&family));

        // An element the record cannot hold: 422, not stored with it dropped.
        let mut marital = dup;
        marital["maritalStatus"] = serde_json::json!({ "text": "married" });
        marital["name"][0]["family"] = serde_json::json!(tag("fhir2"));
        let unprocessable = server.post("/fhir/R4/Patient").json(&marital).await;
        assert_eq!(
            unprocessable.status_code(),
            StatusCode::UNPROCESSABLE_ENTITY
        );
    })
    .await;
}

/// A problem written on a record that was then merged away reads, by its id, as the search of the surviving record gives
/// it: the same subject, and a cause on either record.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn one_condition_by_its_id_is_on_the_surviving_record_after_a_merge() {
    request_with::<App, _, _>(&settings(), |server, ctx| async move {
        let mut people = Vec::new();
        // The same person registered twice: the matcher refuses to merge two who do not look alike.
        let person = patient(&tag("merged"), &dob());
        for _ in 0..2 {
            let made = server
                .post("/api/patients")
                .json(&serde_json::json!({ "patient": person, "override_reason": "test" }))
                .await;
            assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
            people.push(made.json::<serde_json::Value>()["id"].as_str().expect("id").to_string());
        }
        let (kept, gone) = (&people[0], &people[1]);
        let made = server
            .post(&format!("/api/patients/{gone}/problems"))
            .json(&serde_json::json!({ "record": { "title": "t", "certainty": "confirmed", "status": "active" } }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let id = made.json::<serde_json::Value>()["id"].as_str().expect("id").to_string();
        let subject = async |expected: &str| {
            for release in ["R4", "R5"] {
                let one = server.get(&format!("/fhir/{release}/Condition/{id}")).await;
                assert_eq!(one.status_code(), StatusCode::OK, "{release}: {}", one.text());
                assert_eq!(
                    one.json::<serde_json::Value>()["subject"]["reference"],
                    format!("Patient/{expected}"),
                    "{release}"
                );
            }
        };
        subject(gone).await;
        electronic_health_record::links::merge(&ctx.pool(), kept, gone, "admin", "same person")
            .await
            .expect("merge");
        subject(kept).await;
        electronic_health_record::links::unmerge(&ctx.pool(), kept, gone, "admin", "different people")
            .await
            .expect("unmerge");
        subject(gone).await;
    })
    .await;
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_refused_patient_carries_an_error_code_for_each_problem() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let mut bad = patient(&tag("codes"), "1980-02-30");
        bad["names"][0]["family"] = serde_json::json!("  ");
        let response = server
            .post("/api/patients")
            .json(&serde_json::json!({ "patient": bad }))
            .await;
        assert_eq!(response.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
        let body: serde_json::Value = response.json();
        assert_eq!(
            body["error_codes"],
            serde_json::json!(["family_name_required", "birth_date_invalid"])
        );
        assert_eq!(body["errors"].as_array().unwrap().len(), 2);
    })
    .await;
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn the_request_id_is_echoed_and_written_into_the_audit_row() {
    request_with::<App, _, _>(&settings(), |server, ctx| async move {
        let family = tag("rid");
        let body = serde_json::json!({ "patient": patient(&family, &dob()) });
        // A caller's id is kept, minus characters outside `[\w-@]`. Unique per run: the database persists.
        let supplied = format!("trace-{}drop", tag("id"));
        let response = server
            .post("/api/patients")
            .add_header(
                HeaderName::from_static("x-request-id"),
                HeaderValue::from_str(&supplied.replace("drop", ";drop")).unwrap(),
            )
            .json(&body)
            .await;
        assert_eq!(response.status_code(), StatusCode::CREATED);
        assert_eq!(response.header("x-request-id"), supplied.as_str());
        let rows = sqlx::query("SELECT detail->>'request_id' AS rid FROM audit_events WHERE detail->>'request_id' = $1")
.bind(supplied.clone())
.fetch_all(&ctx.pool())
            .await
            .unwrap();
        assert_eq!(rows.len(), 1, "the registration's audit row carries the id");

        // With none supplied the middleware makes one, and the row has the same.
        let made = server.post("/api/patients").json(&serde_json::json!({
            "patient": patient(&tag("rid2"), &dob())
        })).await;
        let id = made.header("x-request-id").to_str().unwrap().to_string();
        assert!(!id.is_empty());
        let rows = sqlx::query("SELECT 1 FROM audit_events WHERE detail->>'request_id' = $1")
.bind(id)
.fetch_all(&ctx.pool())
            .await
            .unwrap();
        assert_eq!(rows.len(), 1);
    })
    .await;
}

/// TT-1: the flag is stored, shown in FHIR, and survives every writer that replaces the whole
/// record, until a person gives a reason.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_temporary_identity_stays_until_a_person_gives_a_reason() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let family = tag("Whisky");
        let born = dob();
        let mut body = patient(&family, &born);
        body["temporary_identity"] = true.into();
        let made = server
            .post("/api/patients")
            .json(&serde_json::json!({ "patient": body }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let made: serde_json::Value = made.json();
        assert_eq!(made["patient"]["temporary_identity"], true);
        let id = made["id"].as_str().unwrap().to_string();

        // A second record with the same name and date is not a duplicate of it, and not linked to it.
        let same = server
            .post("/api/patients")
            .json(&serde_json::json!({ "patient": patient(&family, &born) }))
            .await;
        assert_eq!(same.status_code(), StatusCode::CREATED, "{}", same.text());

        // A writer that does not know the flag, with no reason, is refused and changes nothing.
        let plain = server
            .put(&format!("/api/patients/{id}"))
            .json(&serde_json::json!({
                "patient": patient(&family, &born), "expected_version": 1 }))
            .await;
        assert_eq!(plain.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
        let refused: serde_json::Value = plain.json();
        assert_eq!(
            refused["error_codes"][0],
            "temporary_identity_reason_required"
        );

        // A FHIR read shows it, and writing that resource back keeps it.
        let read: serde_json::Value = server.get(&format!("/fhir/R4/Patient/{id}")).await.json();
        assert_eq!(read["meta"]["tag"][0]["code"], "temporary-identity");
        let kept = server
            .put(&format!("/fhir/R4/Patient/{id}"))
            .add_header(
                HeaderName::from_static("if-match"),
                HeaderValue::from_static("W/\"1\""),
            )
            .json(&read)
            .await;
        assert_eq!(kept.status_code(), StatusCode::OK, "{}", kept.text());
        let mut untagged = read.clone();
        untagged["meta"].as_object_mut().unwrap().remove("tag");
        let refused = server
            .put(&format!("/fhir/R4/Patient/{id}"))
            .add_header(
                HeaderName::from_static("if-match"),
                HeaderValue::from_static("W/\"2\""),
            )
            .json(&untagged)
            .await;
        assert_eq!(refused.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            refused.json::<serde_json::Value>()["resourceType"],
            "OperationOutcome"
        );

        // With a reason, it ends.
        let cleared = server
            .put(&format!("/api/patients/{id}"))
            .json(&serde_json::json!({
                "patient": patient(&family, &born),
                "expected_version": 2,
                "reason": "identified by a relative" }))
            .await;
        assert_eq!(cleared.status_code(), StatusCode::OK, "{}", cleared.text());
        let cleared: serde_json::Value = cleared.json();
        assert!(cleared["patient"].get("temporary_identity").is_none());
    })
    .await;
}

/// GN-1. James Robert goes by Robert: kept, given back over REST and FHIR, found by whoever he tells his name to, and
/// refused when it is not one of his given names.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_middle_name_gone_by_is_kept_shown_in_fhir_and_must_be_a_given_name() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let mut body = patient(&tag("Middle"), &dob());
        body["names"][0]["given"] = serde_json::json!(["James", "Robert"]);
        body["names"][0]["goes_by"] = serde_json::json!("Bob");
        let refused = server
            .post("/api/patients")
            .json(&serde_json::json!({ "patient": body }))
            .await;
        assert_eq!(refused.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            refused.json::<serde_json::Value>()["error_codes"],
            serde_json::json!(["goes_by_not_a_given_name"])
        );

        body["names"][0]["goes_by"] = serde_json::json!("Robert");
        let made = server
            .post("/api/patients")
            .json(&serde_json::json!({ "patient": body }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let id = made.json::<serde_json::Value>()["id"]
            .as_str()
            .unwrap()
            .to_string();
        let read: serde_json::Value = server.get(&format!("/api/patients/{id}")).await.json();
        assert_eq!(read["patient"]["names"], body["names"]);
        for base in ["fhir/R4", "fhir/R5"] {
            let read = server.get(&format!("/{base}/Patient/{id}")).await;
            assert_eq!(
                read.status_code(),
                StatusCode::OK,
                "{base}: {}",
                read.text()
            );
            let read: serde_json::Value = read.json();
            assert_eq!(
                read["name"][0]["given"],
                serde_json::json!(["James", "Robert"])
            );
            assert_eq!(
                read["name"][0]["_given"][1]["extension"][0]["valueCode"], "CL",
                "{base}: {read}"
            );
        }
    })
    .await;
}

/// MB-1, H-001, H-020. Two babies of one birth, with one placeholder name and no number: marked, they are registered beside
/// each other with no warning and can be joined by nobody, not even through a third record. The mark goes only with a reason.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn two_marked_twins_are_never_joined_and_the_mark_goes_only_with_a_reason() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let family = tag("Twin");
        let born = dob();
        let baby = |birth: serde_json::Value| {
            let mut body = patient(&family, &born);
            body["names"][0]["given"] = serde_json::json!(["Baby"]);
            body["multiple_birth"] = birth;
            body
        };
        let twin = |order: u8| baby(serde_json::json!({ "kind": "twin", "order": order }));
        let register = async |body: serde_json::Value, anyway: Option<&str>| {
            let r = server
                .post("/api/patients")
                .json(&serde_json::json!({ "patient": body, "override_reason": anyway }))
                .await;
            assert_eq!(r.status_code(), StatusCode::CREATED, "{}", r.text());
            r.json::<serde_json::Value>()["id"]
                .as_str()
                .unwrap()
                .to_string()
        };
        // An order that cannot be is refused, and says so in a code.
        let impossible = server
            .post("/api/patients")
            .json(&serde_json::json!({ "patient": twin(3) }))
            .await;
        assert_eq!(impossible.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
        let refused: serde_json::Value = impossible.json();
        assert_eq!(
            refused["error_codes"],
            serde_json::json!(["birth_order_not_possible"])
        );

        let first = register(twin(1), None).await;
        let second = register(twin(2), None).await;
        let merge = async |target: &str, source: &str| {
            server
                .post(&format!("/api/patients/{target}/merge"))
                .json(
                    &serde_json::json!({ "source": source, "reason": "same name and birth date" }),
                )
                .await
        };
        let joined = merge(&first, &second).await;
        assert_eq!(
            joined.status_code(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{}",
            joined.text()
        );
        let why: serde_json::Value = joined.json();
        assert_eq!(why["conflict_codes"][0]["code"], "multiple_birth_differs");

        // Through a record that says nothing: the first joins it, and then the second may not.
        let unmarked = register(
            baby(serde_json::Value::Null),
            Some("a record made in a hurry"),
        )
        .await;
        let one = merge(&unmarked, &first).await;
        assert_eq!(one.status_code(), StatusCode::CREATED, "{}", one.text());
        let other = merge(&unmarked, &second).await;
        assert_eq!(
            other.status_code(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{}",
            other.text()
        );
        // Nor can the surviving record be edited into the other twin.
        let edit = server
            .put(&format!("/api/patients/{unmarked}"))
            .json(&serde_json::json!({ "patient": twin(2), "expected_version": 1 }))
            .await;
        assert_eq!(
            edit.status_code(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{}",
            edit.text()
        );

        // A writer that does not know the field would drop it: refused without a reason, and so is a change.
        let put = async |body: serde_json::Value, reason: Option<&str>| {
            server
                .put(&format!("/api/patients/{second}"))
                .json(&serde_json::json!({
                    "patient": body, "expected_version": 1, "reason": reason }))
                .await
        };
        for body in [baby(serde_json::Value::Null), twin(1)] {
            let r = put(body, Some(" ")).await;
            assert_eq!(r.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
            let refused: serde_json::Value = r.json();
            assert_eq!(
                refused["error_codes"],
                serde_json::json!(["multiple_birth_reason_required"])
            );
        }
        // FHIR shows it, in R4 and in R5, and writing the resource back keeps it.
        for version in ["R4", "R5"] {
            let read: serde_json::Value = server
                .get(&format!("/fhir/{version}/Patient/{second}"))
                .await
                .json();
            assert_eq!(read["multipleBirthInteger"], 2, "{version} {read}");
            assert_eq!(
                read["_multipleBirthInteger"]["extension"][0]["valuePositiveInt"], 2,
                "{version} {read}"
            );
        }
        let read: serde_json::Value = server
            .get(&format!("/fhir/R4/Patient/{second}"))
            .await
            .json();
        let kept = server
            .put(&format!("/fhir/R4/Patient/{second}"))
            .add_header(
                HeaderName::from_static("if-match"),
                HeaderValue::from_static("W/\"1\""),
            )
            .json(&read)
            .await;
        assert_eq!(kept.status_code(), StatusCode::OK, "{}", kept.text());
        let stored: serde_json::Value = server.get(&format!("/api/patients/{second}")).await.json();
        assert_eq!(
            stored["patient"]["multiple_birth"],
            serde_json::json!({ "kind": "twin", "order": 2 })
        );
        // With a reason, it is corrected.
        let triplet = server
            .put(&format!("/api/patients/{second}"))
            .json(&serde_json::json!({
                "patient": baby(serde_json::json!({ "kind": "triplet", "order": 2 })),
                "expected_version": 2,
                "reason": "there were three, the birth register says" }))
            .await;
        assert_eq!(triplet.status_code(), StatusCode::OK, "{}", triplet.text());
    })
    .await;
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_drill_registration_is_kept_apart_from_real_patients() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let family = tag("drill");
        let born = dob();
        let real = server
            .post("/api/patients")
            .json(&serde_json::json!({ "patient": patient(&family, &born) }))
            .await;
        assert_eq!(real.status_code(), StatusCode::CREATED, "{}", real.text());
        let real: serde_json::Value = real.json();
        assert_eq!(real["drill"], false);

        // The same person as a drill record is not a duplicate of the real one.
        let drill = server
            .post("/api/patients")
            .json(&serde_json::json!({ "patient": patient(&family, &born), "drill": true }))
            .await;
        assert_eq!(drill.status_code(), StatusCode::CREATED, "{}", drill.text());
        let drill: serde_json::Value = drill.json();
        assert_eq!(drill["drill"], true);

        let ids = |v: &serde_json::Value| -> Vec<String> {
            v["results"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| r["id"].as_str().unwrap().to_string())
                .collect()
        };
        let ordinary: serde_json::Value = server
            .get(&format!("/api/patients?family={family}"))
            .await
            .json();
        assert_eq!(ids(&ordinary), vec![real["id"].as_str().unwrap()]);
        let drills: serde_json::Value = server
            .get(&format!("/api/patients?family={family}&drill=true"))
            .await
            .json();
        assert_eq!(ids(&drills), vec![drill["id"].as_str().unwrap()]);

        // The FHIR facade lists real patients only, and a drill read says what it is.
        let bundle: serde_json::Value = server
            .get(&format!("/fhir/R4/Patient?family={family}"))
            .await
            .json();
        let in_bundle = bundle["entry"].as_array().map_or(0, Vec::len);
        assert_eq!(in_bundle, 1, "{bundle}");
        let read = server
            .get(&format!(
                "/fhir/R4/Patient/{}",
                drill["id"].as_str().unwrap()
            ))
            .await;
        let read: serde_json::Value = read.json();
        assert_eq!(read["meta"]["tag"][0]["code"], "drill");
    })
    .await;
}

/// `axa` 0.6, with its standard stack applied outside the service's own layers: an unmatched path and a
/// wrong method are problems that quote nothing the caller sent, and an answer from inside the service's layers carries the
/// stack's security headers and the request id.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_refusal_from_the_framework_is_a_problem_with_the_stacks_headers() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        for (response, status) in [
            (
                server.get("/api/no-such-thing").await,
                StatusCode::NOT_FOUND,
            ),
            (
                server
                    .method(axum::http::Method::DELETE, "/api/patients")
                    .await,
                StatusCode::METHOD_NOT_ALLOWED,
            ),
        ] {
            assert_eq!(response.status_code(), status);
            assert_eq!(response.header("content-type"), "application/problem+json");
            let body: serde_json::Value = response.json();
            assert_eq!(body["status"], status.as_u16());
            // A fixed sentence for a 404, nothing for a 405, and never the caller's path.
            let detail = (status == StatusCode::NOT_FOUND)
                .then(|| serde_json::json!("Resource was not found"));
            assert_eq!(body.get("detail").cloned(), detail, "{body}");
            assert!(!body.to_string().contains("no-such-thing"), "{body}");
            assert_eq!(response.header("x-content-type-options"), "nosniff");
            assert!(!response.header("x-request-id").is_empty());
        }
        let answered = server.get("/api/patients?family=Nobody").await;
        assert_eq!(answered.header("x-content-type-options"), "nosniff");
        assert_eq!(answered.header("x-frame-options"), "DENY");
    })
    .await;
}

/// `axa::extract` in place of Axum's: a body that is not JSON, one sent as something else, and one of the
/// wrong shape are each a problem with its own status and `code`, saying what was wrong without quoting
/// what the caller sent.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_bad_body_is_a_problem_that_says_what_was_wrong_and_quotes_nothing() {
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let secret = "SecretFamilyName";
        let json = HeaderValue::from_static("application/json");
        let cases = [
            (
                "{\"patient\": SecretFamilyName",
                json.clone(),
                StatusCode::BAD_REQUEST,
                "bad_request",
            ),
            (
                "{\"patient\": {}}",
                HeaderValue::from_static("text/plain"),
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "unsupported_media_type",
            ),
            (
                "{\"patient\": \"SecretFamilyName\"}",
                json,
                StatusCode::UNPROCESSABLE_ENTITY,
                "unprocessable_entity",
            ),
        ];
        for (body, content_type, status, code) in cases {
            let response = server
                .post("/api/patients")
                .content_type(content_type.to_str().unwrap())
                .bytes(body.as_bytes().to_vec().into())
                .await;
            assert_eq!(response.status_code(), status, "{body}");
            assert_eq!(response.header("content-type"), "application/problem+json");
            let problem: serde_json::Value = response.json();
            assert_eq!(problem["code"], code, "{problem}");
            assert!(
                problem["detail"].is_string(),
                "says what was wrong: {problem}"
            );
            assert!(!problem.to_string().contains(secret), "{problem}");
        }
    })
    .await;
}

/// CQ-20, H-060. The list limit is on the routes the service serves, not only on the middleware by itself: a
/// registration with one name too many is refused by name, and nothing is stored.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_list_over_the_limit_is_refused_by_the_served_route_and_nothing_is_stored() {
    use electronic_health_record::list_limits::MAX_ITEMS;
    request_with::<App, _, _>(&settings(), |server, _ctx| async move {
        let family = tag("Overlong");
        let mut body = patient(&family, &dob());
        body["names"][0]["given"] = serde_json::json!(vec!["Ann"; MAX_ITEMS + 1]);
        let refused = server
            .post("/api/patients")
            .json(&serde_json::json!({ "patient": body }))
            .await;
        assert_eq!(
            refused.status_code(),
            StatusCode::UNPROCESSABLE_ENTITY,
            "{}",
            refused.text()
        );
        assert_eq!(
            refused.json::<serde_json::Value>()["field"],
            "patient.names[0].given"
        );
        let found: serde_json::Value = server
            .get("/api/patients")
            .add_query_param("family", &family)
            .await
            .json();
        assert_eq!(found["results"], serde_json::json!([]), "{found}");
    })
    .await;
}

/// FHIR cannot say "no middle name", so sending a resource back as it was read must not remove it (audit of
/// 2026-12-31, finding 18; GN-4). A changed name is a different name, and does not keep it.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_fhir_update_of_an_unchanged_name_keeps_no_middle_name() {
    let settings = settings();
    request_with::<App, _, _>(&settings, |server, _ctx| async move {
        let family = tag("nomiddle");
        let born = "1961-03-04";
        let mut body = patient(&family, born);
        body["names"][0]["no_middle_name"] = serde_json::json!(true);
        let made = server
            .post("/api/patients")
            .json(&serde_json::json!({ "patient": body, "override_reason": "a new test patient" }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let id = made.json::<serde_json::Value>()["id"]
            .as_str()
            .unwrap()
            .to_string();

        let put = async |resource: &serde_json::Value, version: &'static str| {
            let r = server
                .put(&format!("/fhir/R4/Patient/{id}"))
                .add_header(
                    HeaderName::from_static("if-match"),
                    HeaderValue::from_static(version),
                )
                .json(resource)
                .await;
            assert_eq!(r.status_code(), StatusCode::OK, "{}", r.text());
            server
                .get(&format!("/api/patients/{id}"))
                .await
                .json::<serde_json::Value>()["patient"]["names"][0]
                .clone()
        };
        let mut resource: serde_json::Value =
            server.get(&format!("/fhir/R4/Patient/{id}")).await.json();
        let name = put(&resource, "W/\"1\"").await;
        assert_eq!(name["no_middle_name"], true, "{name}");

        resource["name"][0]["family"] = serde_json::json!(format!("{family}x"));
        let name = put(&resource, "W/\"2\"").await;
        assert_ne!(name["no_middle_name"], true, "{name}");
    })
    .await;
}
