//! DB-gated, through the real router with login **on** (EH-8): on each route of the three lists, that a labelled entry does
//! not appear to someone who may not see it; who may add and lift a label; that break-the-glass shows it and is flagged;
//! and that the audit trail names no label and holds no reason.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main http_entry_labels:: -- --ignored --test-threads=1
//! ```

use crate::birth_dates::unshared as dob;
use authentication_verifier::test_idp::{AUDIENCE, REALM, TestIdp};
use axa_test::prelude::request_with;
use axum::http::{HeaderName, HeaderValue, StatusCode};
use electronic_health_record::app::App;
use electronic_health_record::pool::Pool;
use electronic_health_record_matcher::{HumanName, Patient};
use serde_json::{Value, json};
use sqlx::Row;

fn nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos()
}

fn bearer(token: &str) -> (HeaderName, HeaderValue) {
    (
        HeaderName::from_static("authorization"),
        HeaderValue::from_str(&format!("Bearer {token}")).unwrap(),
    )
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_labelled_entry_does_not_appear_and_who_may_label_and_what_break_the_glass_shows() {
    let idp = TestIdp::start().await;
    let map: Value = ["clinical-admin", "clinician", "nurse", "pharmacist"]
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
    let sub = |n: u8| format!("0c4f1e2a-0000-4000-8000-00000000f1{n:02x}");
    let token = |role: &str, n: u8| {
        idp.token(|c| {
            c["realm_access"] = json!({ "roles": [role] });
            c["sub"] = json!(sub(n));
        })
    };
    let admin = token("clinical-admin", 0);
    let (doctor, other) = (token("clinician", 1), token("clinician", 2));
    // A nurse on the team, one who will break the glass on the team, and one with no relationship.
    let (nurse, urgent, stranger) = (token("nurse", 3), token("nurse", 4), token("nurse", 5));
    let outsider = token("clinician", 9);

    request_with::<App, _, _>(&settings, |server, ctx| async move {
        let server = &server;
        let call = |method: &'static str, token: &str, path: String, body: Value| {
            let (h, v) = bearer(token);
            async move {
                let r = match method {
                    "GET" => server.get(&path),
                    "POST" => server.post(&path).json(&body),
                    _ => server.put(&path).json(&body),
                };
                let r = r
                    .add_header(h, v)
                    .add_header(
                        HeaderName::from_static("x-purpose-of-use"),
                        HeaderValue::from_static("treatment"),
                    )
                    .await;
                (r.status_code(), r.text())
            }
        };
        let get = |token: &str, path: String| call("GET", token, path, Value::Null);
        let family = format!("lab{}", nanos());
        let (status, text) = call("POST", &admin, "/api/patients".into(),
            json!({ "patient": serde_json::to_value(Patient {
                names: vec![HumanName { family: Some(family.clone()), given: vec![family], goes_by: None, no_middle_name: false, }],
                birth_date: Some(dob()),
                ..Default::default()
            }).unwrap() })).await;
        assert_eq!(status, StatusCode::CREATED, "{text}");
        let made: Value = serde_json::from_str(&text).unwrap();
        let pid = made["id"].as_str().unwrap().to_string();
        for n in 1..=4 {
            let (status, text) = call("POST", &admin, format!("/api/patients/{pid}/relationships"),
                json!({ "relationship": { "subject": sub(n), "kind": "care-team", "status": "active" }, "reason": "test" })).await;
            assert_eq!(status, StatusCode::CREATED, "{text}");
        }
        for token in [&urgent, &stranger] {
            let (status, text) = call("POST", token, format!("/api/patients/{pid}/break-glass"), json!({ "reason": "collapsed", "emergency": { "threat": "life", "time_to_harm": "minutes", "can_be_asked": "no" } })).await;
            assert_eq!(status, StatusCode::CREATED, "{text}");
        }
        let kinds = [
            ("problems", "nothing", json!({ "title": "QUOKKA", "certainty": "confirmed", "status": "active" })),
            ("relative-history", "nothing", json!({ "genetic": "full-sibling", "environment": "childhood",
                "condition": "QUOKKA", "presence": "present", "source": "patient", "status": "recorded" })),
            ("vaccinations", "nothing", json!({ "outcome": "given", "vaccine": "QUOKKA", "against": ["polio"], "on": "2026-02-01", "evidence": "seen-in-a-record", "status": "recorded" })),
            ("nutrition-assessments", "nothing", json!({ "assessed_on": "2026-02-01", "weight_kg": 60.5, "weight_how": "measured", "height_not_known_because": "in bed", "muscle": "not-assessed", "reduced_intake": "yes", "inflammation": "not-assessed", "note": "QUOKKA", "status": "recorded" })),
            ("fluid-entries", "nothing", json!({ "at": "2026-02-01T08:00:00Z", "since": "2026-02-01T02:00:00Z", "route": "urine", "volume_ml": 250.5, "how": "estimated", "note": "QUOKKA", "status": "recorded" })),
            ("compatibility-typing", "abo", json!({ "finding": { "kind": "abo", "group": "o" }, "laboratory": "QUOKKA",
                "sample": "S1", "collected_at": "2026-11-20T09:00:00Z", "status": "reported" })),
        ];
        for (path, agrees, record) in kinds {
            let url = format!("/api/patients/{pid}/{path}");
            let (status, text) = call("POST", &doctor, url.clone(), json!({ "record": record })).await;
            assert_eq!(status, StatusCode::CREATED, "{text}");
            let made: Value = serde_json::from_str(&text).unwrap();
            let id = made["id"].as_str().unwrap().to_string();
            // The entry's own stamp, from the database's clock: a time from this process's clock can fall before it when
            // the two clocks differ by a few milliseconds (HO-12), and the as-at read then finds no entry at all.
            let at_first = made["recorded_at"].as_str().unwrap().to_string();
            crate::db_clock::passed(&at_first).await;
            let one = format!("{url}/{id}");
            let labels = format!("{one}/labels");
            let change = |act: &str, reason: Option<&str>| {
                let mut body = json!({ "act": act, "label": "V", "basis": "clinical" });
                if let Some(r) = reason {
                    body["reason"] = json!(r);
                }
                body
            };

            // With a grant and nothing hidden, the grant is not used: the count below leaves this read out.
            assert_eq!(get(&urgent, url.clone()).await.0, StatusCode::OK);
            // A nurse on the team sees it and may not label it. A pharmacist has no relationship.
            let (_, text) = get(&nurse, url.clone()).await;
            assert!(text.contains("QUOKKA") && text.contains("\"whole\""), "{text}");
            assert_eq!(call("POST", &nurse, labels.clone(), change("add", None)).await.0, StatusCode::FORBIDDEN);
            // Nor a stranger who broke the glass: that is for reading.
            assert_eq!(call("POST", &stranger, labels.clone(), change("add", None)).await.0, StatusCode::FORBIDDEN);
            // A person does not say custody, or an unknown label.
            for (key, value) in [("basis", "custody"), ("label", "v")] {
                let mut body = change("add", None);
                body[key] = json!(value);
                let (status, text) = call("POST", &doctor, labels.clone(), body).await;
                assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{text}");
            }
            assert_eq!(call("POST", &doctor, labels.clone(), change("add", None)).await.0, StatusCode::OK);

            // It is gone for the nurse from every route, as at a time before the label too.
            let reads = [url.clone(), format!("{url}/as-at?time={at_first}")];
            for at in &reads {
                let (status, text) = get(&nurse, at.clone()).await;
                assert_eq!(status, StatusCode::OK, "{text}");
                assert!(!text.contains("QUOKKA") && !text.contains(&id), "{at}: {text}");
                let body: Value = serde_json::from_str(&text).unwrap();
                assert_eq!((&body["completeness"], &body["withheld"]), (&json!("partial"), &json!(1)), "{at}");
                assert_eq!(body["summary"]["state"], "not-stated", "{at}");
                if agrees == "abo" {
                    assert_eq!(body["summary"]["abo"], "not-stated");
                }
            }
            // A total without it says that it is partial, to whoever it is withheld from (H-111).
            if path == "fluid-entries" {
                let at = format!("{url}/balance?from=2026-02-01T00:00:00Z&to=2026-02-01T12:00:00Z");
                for (token, completeness, amounts) in [(&nurse, "partial", 0), (&doctor, "whole", 1)] {
                    let (status, text) = get(token, at.clone()).await;
                    assert_eq!(status, StatusCode::OK, "{text}");
                    let body: Value = serde_json::from_str(&text).unwrap();
                    assert_eq!((&body["state"], &body["completeness"], &body["output"]["amounts"]), (&json!("partial"), &json!(completeness), &json!(amounts)), "{text}");
                }
            }
            // Derived schedule and criteria endpoints carry completeness and leak nothing withheld (EH-21).
            if path == "vaccinations" {
                let (status, text) = get(&nurse, format!("{url}/schedule")).await;
                assert_eq!(status, StatusCode::OK, "{text}");
                assert!(!text.contains("QUOKKA") && !text.contains(&id), "{text}");
                let body: Value = serde_json::from_str(&text).unwrap();
                assert_eq!((&body["completeness"], &body["withheld"], &body["questions_found"]), (&json!("partial"), &json!(1), &json!([])), "{text}");
                for release in ["R4", "R5"] {
                    let at = format!("/fhir/{release}/Immunization?patient={pid}");
                    let (status, text) = get(&nurse, at).await;
                    assert_eq!(status, StatusCode::OK, "{release}: {text}");
                    assert!(!text.contains("QUOKKA") && !text.contains(&id), "{release}: {text}");
                    assert!(text.contains("1 more withheld"), "{release}: {text}");
                    assert!(!text.contains("No vaccination is returned"), "{release}: {text}");
                }
            }
            if path == "nutrition-assessments" {
                let (status, text) = get(&nurse, format!("{url}/criteria")).await;
                assert_eq!(status, StatusCode::OK, "{text}");
                assert!(!text.contains("QUOKKA") && !text.contains(&id), "{text}");
                let body: Value = serde_json::from_str(&text).unwrap();
                assert_eq!((&body["completeness"], &body["withheld"], &body["assessments"]), (&json!("partial"), &json!(1), &json!([])), "{text}");
            }
            for at in [format!("{one}/versions"), labels.clone()] {
                assert_eq!(get(&nurse, at).await.0, StatusCode::NOT_FOUND);
            }
            // Nor is it in FHIR, in either release, and the reader is told that the list is not whole (EH-15, EH-21).
            if path == "problems" {
                for release in ["R4", "R5"] {
                    let at = format!("/fhir/{release}/Condition?patient={pid}");
                    let (status, text) = get(&nurse, at.clone()).await;
                    assert_eq!(status, StatusCode::OK, "{text}");
                    assert!(!text.contains("QUOKKA") && !text.contains(&id), "{release}: {text}");
                    assert!(text.contains("1 more withheld"), "{release}: {text}");
                    assert!(!text.contains("No problem has been recorded here"), "{release}: {text}");
                    assert!(get(&doctor, at).await.1.contains("QUOKKA"), "{release}");
                    // By its id: withheld is answered as an id that is not there, and someone with no relationship is
                    // refused.
                    let by_id = |id: &str| format!("/fhir/{release}/Condition/{id}");
                    let hidden = get(&nurse, by_id(&id)).await;
                    assert_eq!(hidden.0, StatusCode::NOT_FOUND, "{release}: {}", hidden.1);
                    assert_eq!(hidden, get(&nurse, by_id("00000000-0000-4000-8000-000000000000")).await);
                    let (status, text) = get(&doctor, by_id(&id)).await;
                    assert_eq!(status, StatusCode::OK, "{release}: {text}");
                    assert!(text.contains("QUOKKA"), "{release}: {text}");
                    let (status, text) = get(&outsider, by_id(&id)).await;
                    assert_eq!(status, StatusCode::FORBIDDEN, "{release}: {text}");
                    assert!(!text.contains("QUOKKA") && !text.contains(&pid), "{release}: {text}");
                }
            }
            // A write is answered as for an id that is not there (a nurse may write a problem and not a typing).
            let mut said = Vec::new();
            for id in [id.as_str(), "00000000-0000-4000-8000-000000000000"] {
                let body = json!({ "record": record, "expected_version": 9, "reason": "r" });
                said.push(call("PUT", &nurse, format!("{url}/{id}"), body).await);
            }
            assert_eq!(said[0], said[1]);
            if path == "problems" {
                assert_eq!(said[0].0, StatusCode::NOT_FOUND, "{}", said[0].1);
            }

            // Break-the-glass shows it, to a nurse on the team and to a stranger, and is flagged.
            for (token, n) in [(&urgent, 4), (&stranger, 5)] {
                for at in &reads {
                    let (_, text) = get(token, at.clone()).await;
                    assert!(text.contains("QUOKKA") && text.contains("\"whole\""), "{n} {at}: {text}");
                }
                for at in [format!("{one}/versions"), labels.clone()] {
                    assert_eq!(get(token, at).await.0, StatusCode::OK);
                }
                let flagged: i64 = sqlx::query(
                    "SELECT count(*) AS n FROM audit_events WHERE agent = $1 AND patient_ref = $2 AND action = 'R'
                     AND outcome = 0 AND break_glass AND resource_ref LIKE $3")
                    .bind(sub(n)).bind(format!("Patient/{pid}")).bind(match path {
                        "problems" => "Condition%", "relative-history" => "%elative%", "vaccinations" => "Vaccination%", "nutrition-assessments" => "Nutrition%", "fluid-entries" => "Fluid%", _ => "%yping%" })
                    .fetch_one(&ctx.pool()).await.unwrap().get("n");
                assert_eq!(flagged, 4, "{n} {path}: every read that showed it");
            }
            // Where nothing was hidden from the first nurse, nothing is flagged.
            let flagged: i64 = sqlx::query("SELECT count(*) AS n FROM audit_events WHERE agent = $1 AND patient_ref = $2 AND break_glass")
                .bind(sub(3)).bind(format!("Patient/{pid}"))
                .fetch_one(&ctx.pool()).await.unwrap().get("n");
            assert_eq!(flagged, 0);

            // Lifting: not by the one who added it, not by a nurse who sees it in an emergency, and with a reason.
            assert_eq!(call("POST", &doctor, labels.clone(), change("lift", Some("r"))).await.0, StatusCode::FORBIDDEN);
            assert_eq!(call("POST", &urgent, labels.clone(), change("lift", Some("r"))).await.0, StatusCode::FORBIDDEN);
            assert_eq!(call("POST", &other, labels.clone(), change("lift", Some("  "))).await.0, StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(call("POST", &other, labels.clone(), change("lift", None)).await.0, StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(call("POST", &other, labels.clone(), change("add", None)).await.0, StatusCode::CONFLICT);
            assert_eq!(call("POST", &other, labels.clone(), change("lift", Some("WOMBAT"))).await.0, StatusCode::OK);
            let (_, text) = get(&nurse, labels.clone()).await;
            let acts: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(acts["acts"][0]["by"], json!(sub(1)));
            assert_eq!((&acts["acts"][1]["by"], &acts["acts"][1]["reason"]), (&json!(sub(2)), &json!("WOMBAT")));
            let (_, text) = get(&nurse, url.clone()).await;
            assert!(text.contains("QUOKKA") && text.contains("\"whole\""), "{text}");
        }
        // The audit trail: that an entry's labels changed, how many were withheld, and no label, reason or content.
        let rows: Vec<String> = sqlx::query("SELECT detail::text AS d FROM audit_events WHERE patient_ref = $1 AND detail IS NOT NULL")
            .bind(format!("Patient/{pid}"))
            .fetch_all(&ctx.pool()).await.unwrap().iter().map(|r| r.get("d")).collect();
        let all = rows.join("\n");
        assert!(all.contains("\"withheld\": 1") && all.contains("\"labels\": \"changed\""), "{all}");
        for secret in ["QUOKKA", "WOMBAT", "\"V\"", "clinical\""] {
            assert!(!all.contains(secret), "{secret}: {all}");
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_consent_that_names_a_label_decides_for_the_entries_that_carry_it() {
    let idp = TestIdp::start().await;
    let map: Value = ["clinical-admin", "clinician", "nurse", "pharmacist"]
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
    let sub = |n: u8| format!("0c4f1e2a-0000-4000-8000-00000000f1{n:02x}");
    let token = |role: &str, n: u8| {
        idp.token(|c| {
            c["realm_access"] = json!({ "roles": [role] });
            c["sub"] = json!(sub(n));
        })
    };
    let admin = token("clinical-admin", 0x10);
    let (doctor, urgent) = (token("clinician", 0x11), token("clinician", 0x12));

    request_with::<App, _, _>(&settings, |server, ctx| async move {
        let server = &server;
        let call = |method: &'static str, token: &str, path: String, body: Value| {
            let (h, v) = bearer(token);
            async move {
                let r = match method {
                    "GET" => server.get(&path),
                    "POST" => server.post(&path).json(&body),
                    _ => server.put(&path).json(&body),
                };
                let r = r
                    .add_header(h, v)
                    .add_header(
                        HeaderName::from_static("x-purpose-of-use"),
                        HeaderValue::from_static("treatment"),
                    )
                    .await;
                (r.status_code(), r.text())
            }
        };
        let get = |token: &str, path: String| call("GET", token, path, Value::Null);
        let family = format!("con{}", nanos());
        let (status, text) = call(
            "POST",
            &admin,
            "/api/patients".into(),
            json!({ "patient": serde_json::to_value(Patient {
                names: vec![HumanName { family: Some(family.clone()), given: vec![family], goes_by: None, no_middle_name: false, }],
                birth_date: Some(dob()),
                ..Default::default()
            }).unwrap() }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{text}");
        let made: Value = serde_json::from_str(&text).unwrap();
        let pid = made["id"].as_str().unwrap().to_string();
        for n in [0x11, 0x12] {
            let (status, text) = call(
                "POST",
                &admin,
                format!("/api/patients/{pid}/relationships"),
                json!({ "relationship": { "subject": sub(n), "kind": "care-team", "status": "active" }, "reason": "test" }),
            )
            .await;
            assert_eq!(status, StatusCode::CREATED, "{text}");
        }
        let url = format!("/api/patients/{pid}/problems");
        for (title, label) in [("WALLABY", "SUD"), ("BANDICOOT", "HIV")] {
            let record = json!({ "title": title, "certainty": "confirmed", "status": "active" });
            let (_, text) = call("POST", &doctor, url.clone(), json!({ "record": record })).await;
            let made: Value = serde_json::from_str(&text).unwrap();
            let (status, text) = call(
                "POST",
                &doctor,
                format!("{url}/{}/labels", made["id"].as_str().unwrap()),
                json!({ "act": "add", "label": label, "basis": "patient-asked" }),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{text}");
        }
        let sees = async |token: &str| {
            let (status, text) = get(token, url.clone()).await;
            assert_eq!(status, StatusCode::OK, "{text}");
            (text.contains("WALLABY"), text.contains("BANDICOOT"))
        };
        // Substance use needs the patient's consent, for the one who labelled it too.
        assert_eq!(sees(&doctor).await, (false, true));
        // In an emergency it does not.
        let (status, text) = call(
            "POST",
            &urgent,
            format!("/api/patients/{pid}/break-glass"),
            json!({ "reason": "collapsed", "emergency": { "threat": "life", "time_to_harm": "minutes", "can_be_asked": "no" } }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{text}");
        assert_eq!(sees(&urgent).await, (true, true));

        let consent = async |effect: &str, label: &str| {
            let (status, text) = call(
                "POST",
                &admin,
                format!("/api/patients/{pid}/consents"),
                json!({ "consent": { "kind": "general", "status": "active", "provisions": [{ "effect": effect,
                    "purposes": ["treatment"], "labels": [label] }] }, "reason": "asked" }),
            )
            .await;
            assert_eq!(status, StatusCode::CREATED, "{text}");
        };
        consent("permit", "SUD").await;
        assert_eq!(sees(&doctor).await, (true, true));
        // A refusal for one label withholds the entries with it and no other, in an emergency too (OQ-PI8).
        consent("deny", "HIV").await;
        assert_eq!(sees(&doctor).await, (true, false));
        assert_eq!(sees(&urgent).await, (true, false));
        let (_, text) = get(&doctor, url.clone()).await;
        assert!(text.contains("\"withheld\":1"), "{text}");
        // Whoever wrote the withheld entry can still correct it by its id, and is told none of its labels (OQ-DR14); they
        // cannot lift the label unseen.
        let entry: String = sqlx::query_scalar(
            "SELECT problem_id::text FROM problem_current WHERE patient_id = $1::uuid AND body::text LIKE '%BANDICOOT%'",
        )
        .bind(&pid)
        .fetch_one(&ctx.pool())
        .await
        .unwrap();
        let (status, text) = call(
            "POST",
            &doctor,
            format!("{url}/{entry}/labels"),
            json!({ "act": "lift", "label": "HIV", "basis": "patient-asked", "reason": "r" }),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{text}");
        let (status, text) = call(
            "PUT",
            &doctor,
            format!("{url}/{entry}"),
            json!({ "record": { "title": "corrected", "certainty": "confirmed", "status": "active" },
                "expected_version": 1, "reason": "misheard" }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        assert!(text.contains("\"labels\":[]") && !text.contains("HIV"), "{text}");
        assert_eq!(sees(&doctor).await, (true, false));
    })
    .await;
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_masked_entry_leaks_nothing_through_summaries_links_or_audit_before_and_after() {
    let idp = TestIdp::start().await;
    let map: Value = ["clinical-admin", "clinician", "nurse"]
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
    let sub = |n: u8| format!("0c4f1e2a-0000-4000-8000-00000000f2{n:02x}");
    let token = |role: &str, n: u8| {
        idp.token(|c| {
            c["realm_access"] = json!({ "roles": [role] });
            c["sub"] = json!(sub(n));
        })
    };
    let admin = token("clinical-admin", 1);
    let (doctor, other) = (token("clinician", 2), token("clinician", 3));
    let nurse = token("nurse", 4);

    request_with::<App, _, _>(&settings, |server, ctx| async move {
        let server = &server;
        let call = |method: &'static str, token: &str, path: String, body: Value| {
            let (h, v) = bearer(token);
            async move {
                let r = match method {
                    "GET" => server.get(&path),
                    "POST" => server.post(&path).json(&body),
                    _ => server.put(&path).json(&body),
                };
                let r = r
                    .add_header(h, v)
                    .add_header(
                        HeaderName::from_static("x-purpose-of-use"),
                        HeaderValue::from_static("treatment"),
                    )
                    .await;
                (r.status_code(), r.text())
            }
        };
        let family = format!("eh21{}", nanos());
        let (status, text) = call(
            "POST",
            &admin,
            "/api/patients".into(),
            json!({ "patient": serde_json::to_value(Patient {
                names: vec![HumanName { family: Some(family.clone()), given: vec![family], goes_by: None, no_middle_name: false, }],
                birth_date: Some(dob()),
                ..Default::default()
            }).unwrap() }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{text}");
        let pid = serde_json::from_str::<Value>(&text).unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string();
        for n in [2, 3, 4] {
            let (status, text) = call(
                "POST",
                &admin,
                format!("/api/patients/{pid}/relationships"),
                json!({ "relationship": { "subject": sub(n), "kind": "care-team", "status": "active" }, "reason": "test" }),
            )
            .await;
            assert_eq!(status, StatusCode::CREATED, "{text}");
        }

        let url = format!("/api/patients/{pid}/problems");
        let (status, text) = call(
            "POST",
            &doctor,
            url.clone(),
            json!({ "record": { "title": "QUOKKA_CAUSE", "certainty": "confirmed", "status": "active" } }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{text}");
        let cause_id = serde_json::from_str::<Value>(&text).unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string();
        let (status, text) = call(
            "POST",
            &doctor,
            url.clone(),
            json!({ "record": { "title": "VISIBLE_EFFECT", "certainty": "confirmed", "status": "active", "due_to": cause_id } }),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED, "{text}");
        let effect = serde_json::from_str::<Value>(&text).unwrap();
        let effect_id = effect["id"].as_str().unwrap().to_string();
        let at_linked = effect["recorded_at"].as_str().unwrap().to_string();
        crate::db_clock::passed(&at_linked).await;

        // Label the cause, then update it so audit rows exist both before and after masking.
        let (status, text) = call(
            "POST",
            &doctor,
            format!("{url}/{cause_id}/labels"),
            json!({ "act": "add", "label": "V", "basis": "clinical" }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        let (status, text) = call(
            "PUT",
            &doctor,
            format!("{url}/{cause_id}"),
            json!({ "record": { "title": "QUOKKA_UPDATED", "certainty": "confirmed", "status": "active" }, "expected_version": 1, "reason": "QUOKKA_CHANGE_REASON" }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");

        // For the nurse, the linked effect carries neither the hidden cause id nor any "cause not shown" note
        // across JSON list, as-at, versions, and FHIR R4/R5 search and read (EH-21).
        for path in [
            url.clone(),
            format!("{url}/as-at?time={at_linked}"),
            format!("{url}/{effect_id}/versions"),
            format!("/fhir/R4/Condition?patient={pid}"),
            format!("/fhir/R5/Condition?patient={pid}"),
            format!("/fhir/R4/Condition/{effect_id}"),
            format!("/fhir/R5/Condition/{effect_id}"),
        ] {
            let (status, text) = call("GET", &nurse, path.clone(), Value::Null).await;
            assert_eq!(status, StatusCode::OK, "{path}: {text}");
            assert!(text.contains("VISIBLE_EFFECT"), "{path}: {text}");
            for secret in [
                cause_id.as_str(),
                "QUOKKA",
                electronic_health_record::interop::fhir_condition::DUE_TO,
                electronic_health_record::interop::fhir_condition::CAUSE_NOT_SHOWN,
                electronic_health_record::interop::fhir_condition::CAUSE_RULED_OUT,
            ] {
                assert!(!text.contains(secret), "{path} leaked {secret}: {text}");
            }
        }
        let (_, list_text) = call("GET", &nurse, url.clone(), Value::Null).await;
        let list_body: Value = serde_json::from_str(&list_text).unwrap();
        assert_eq!(list_body["summary"]["causes"]["cause_not_on_list"], json!([]));

        // Lift the label with a distinct reason, then verify every audit row written before and after
        // holds no clinical text, no update diff, no label code, and no lift reason.
        let (status, text) = call(
            "POST",
            &other,
            format!("{url}/{cause_id}/labels"),
            json!({ "act": "lift", "label": "V", "basis": "clinical", "reason": "QUOKKA_LIFT_REASON" }),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{text}");

        let rows: Vec<String> = sqlx::query(
            "SELECT detail::text AS d FROM audit_events WHERE patient_ref = $1 AND detail IS NOT NULL",
        )
        .bind(format!("Patient/{pid}"))
        .fetch_all(&ctx.pool())
        .await
        .unwrap()
        .iter()
        .map(|r| r.get("d"))
        .collect();
        let all = rows.join("\n");
        for secret in [
            "QUOKKA",
            "VISIBLE_EFFECT",
            "QUOKKA_CHANGE_REASON",
            "QUOKKA_LIFT_REASON",
            "\"V\"",
            "clinical\"",
            "due_to",
        ] {
            assert!(!all.contains(secret), "audit leaked {secret}: {all}");
        }
    })
    .await;
}
