//! DB-gated, through the real router with login **on** (WL-6): a watch list entry needs a reason; one
//! active entry per clinician and patient; only its owner ends it, with a reason; an ended or lapsed
//! entry leaves the owner's list and stays on the patient's record; the owner's list carries no reason;
//! a clinician without a care relationship, and reception, are refused; and no reason reaches the
//! audit. The app is booted with its own settings, so this file runs inside `main.rs`.
//!
//! ```text
//! TEST_DB_PORT=5543 podman compose -f compose.test.yaml up -d --wait
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main http_watch_list:: -- --ignored --test-threads=1
//! ```

use crate::birth_dates::unshared as dob;
use authentication_verifier::test_idp::{AUDIENCE, REALM, TestIdp};
use axa_test::prelude::request_with;
use axum::http::{HeaderName, HeaderValue, StatusCode};
use electronic_health_record::app::App;
use electronic_health_record::pool::Pool;
use electronic_health_record_matcher::{HumanName, Patient};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, Row};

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
async fn a_watch_list_entry_has_a_reason_and_an_end_and_stays_in_the_history() {
    let idp = TestIdp::start().await;
    let roles = ["clinical-admin", "clinician", "receptionist"];
    let map: Value = roles
        .iter()
        .map(|r| ((*r).to_string(), json!({ "role": [r] })))
        .collect();
    // This app's own settings: no process environment is written, so the file can join `main.rs`.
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
    let token = |role: &str, sub: &str| {
        idp.token(|c| {
            c["realm_access"] = json!({ "roles": [role] });
            c["sub"] = json!(sub);
        })
    };
    const OWNER: &str = "0c4f1e2a-0000-4000-8000-0000000000e1";
    const COLLEAGUE: &str = "0c4f1e2a-0000-4000-8000-0000000000e2";
    let admin = token("clinical-admin", "0c4f1e2a-0000-4000-8000-0000000000e0");
    let owner = token("clinician", OWNER);
    let colleague = token("clinician", COLLEAGUE);
    let stranger = token("clinician", "0c4f1e2a-0000-4000-8000-0000000000e3");
    let receptionist = token("receptionist", "0c4f1e2a-0000-4000-8000-0000000000e4");

    request_with::<App, _, _>(&settings, |server, ctx| async move {
        let (ah, av) = bearer(&admin);
        let (oh, ov) = bearer(&owner);
        let (ch, cv) = bearer(&colleague);
        let (sh, sv) = bearer(&stranger);
        let (rh, rv) = bearer(&receptionist);
        let family = format!("watch{}", nanos());
        let made = server
            .post("/api/patients")
            .add_header(ah.clone(), av.clone())
            .json(&json!({ "drill": true, "patient": serde_json::to_value(Patient {
                names: vec![HumanName { family: Some(family.clone()), given: vec![family], goes_by: None, no_middle_name: false, }],
                birth_date: Some(dob()),
                ..Default::default()
            }).unwrap() }))
            .await;
        assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
        let pid = made.json::<Value>()["id"].as_str().unwrap().to_string();
        for subject in [OWNER, COLLEAGUE] {
            let rel = server
                .post(&format!("/api/patients/{pid}/relationships"))
                .add_header(ah.clone(), av.clone())
                .json(&json!({ "relationship": { "subject": subject, "kind": "care-team", "status": "active" },
                               "reason": "test" }))
                .await;
            assert_eq!(rel.status_code(), StatusCode::CREATED, "{}", rel.text());
        }
        let url = format!("/api/patients/{pid}/watch-list");

        // A reason is required, and an end day that has passed is refused.
        for entry in [json!({ "reason": " " }), json!({ "reason": "r", "until": "2000-01-01" })] {
            let r = server
                .post(&url)
                .add_header(oh.clone(), ov.clone())
                .json(&json!({ "entry": entry }))
                .await;
            assert_eq!(r.status_code(), StatusCode::UNPROCESSABLE_ENTITY, "{entry}: {}", r.text());
        }
        // CA-9: one decided on earlier says when, and a time not yet come, or with no offset, is refused.
        for at in ["2999-01-01T00:00:00Z", "2026-12-13T21:15:00"] {
            let r = server
                .post(&url)
                .add_header(oh.clone(), ov.clone())
                .json(&json!({ "entry": { "reason": "r", "late_entry": { "occurred_at": at, "source": "downtime" } } }))
                .await;
            assert_eq!(r.status_code(), StatusCode::UNPROCESSABLE_ENTITY, "{at}: {}", r.text());
            assert!(r.text().contains("late_entry.occurred_at"), "{}", r.text());
        }
        let added = server
            .post(&url)
            .add_header(oh.clone(), ov.clone())
            .json(&json!({ "entry": { "reason": "Sodium 128 after discharge; recheck Friday",
                "late_entry": { "occurred_at": "2026-12-13T22:15:00+01:00", "source": "downtime" } } }))
            .await;
        assert_eq!(added.status_code(), StatusCode::CREATED, "{}", added.text());
        let entry: Value = added.json();
        let late = json!({ "occurred_at": "2026-12-13T21:15:00.000000Z", "source": "downtime" });
        assert_eq!(entry["late_entry"], late, "kept in UTC");
        assert_ne!(entry["since"], late["occurred_at"], "on the list since it was added, not before");
        let entry_id = entry["id"].as_str().unwrap().to_string();
        assert_eq!(entry["state"], "active");
        let twice = server
            .post(&url)
            .add_header(oh.clone(), ov.clone())
            .json(&json!({ "entry": { "reason": "again" } }))
            .await;
        assert_eq!(twice.status_code(), StatusCode::CONFLICT, "{}", twice.text());

        // No care relationship, or reception: refused.
        let r = server
            .post(&url)
            .add_header(sh.clone(), sv.clone())
            .json(&json!({ "entry": { "reason": "curious" } }))
            .await;
        assert_eq!(r.status_code(), StatusCode::FORBIDDEN, "{}", r.text());
        assert_eq!(
            server.get(&url).add_header(rh.clone(), rv.clone()).await.status_code(),
            StatusCode::FORBIDDEN
        );

        // The owner's own list: a pointer, no reason.
        let own = |h: HeaderName, v: HeaderValue| {
            let server = &server;
            async move { server.get("/api/watch-list").add_header(h, v).await.json::<Value>() }
        };
        let mine = own(oh.clone(), ov.clone()).await;
        let item = mine["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["id"] == json!(entry_id))
            .unwrap_or_else(|| panic!("on the owner's list: {mine}"))
            .clone();
        assert!(item.get("reason").is_none(), "no reason on the own list: {item}");
        assert_eq!(item["patient_id"], json!(pid));
        crate::shown::assert_logged(&ctx.pool(), &mine, "watch-list", &pid).await;
        assert_eq!(item["drill"], true, "the patient is a drill record, and the entry says so (EC-10)");

        // Only the owner ends it, and only with a reason.
        let end_url = format!("{url}/{entry_id}");
        let by_colleague = server
            .put(&end_url)
            .add_header(ch.clone(), cv.clone())
            .json(&json!({ "expected_version": 1, "end_reason": "not mine" }))
            .await;
        assert_eq!(by_colleague.status_code(), StatusCode::NOT_FOUND, "{}", by_colleague.text());
        for (body, status) in [
            (json!({ "expected_version": 1 }), StatusCode::UNPROCESSABLE_ENTITY),
            (json!({ "expected_version": 2, "end_reason": "sodium normal" }), StatusCode::CONFLICT),
            (json!({ "expected_version": 1, "end_reason": "sodium normal" }), StatusCode::OK),
            (json!({ "expected_version": 2, "end_reason": "again" }), StatusCode::UNPROCESSABLE_ENTITY),
        ] {
            let r = server.put(&end_url).add_header(oh.clone(), ov.clone()).json(&body).await;
            assert_eq!(r.status_code(), status, "{body}: {}", r.text());
        }

        // A lapsed entry: written as it would have been added a while ago, with a last day now passed.
        sqlx::query(
            "INSERT INTO watch_entry_versions (entry_id, version, owner, patient_id, author, status, body)
             VALUES (gen_random_uuid(), 1, $1, $2::uuid, $1, 'active',
                     jsonb_build_object('reason', 'post-op wound check', 'until', '2001-01-01'))",
        )
        .bind(COLLEAGUE)
        .bind(&pid)
        .execute(&ctx.pool())
        .await
        .unwrap();

        // Ended and lapsed entries leave the owners' lists and stay on the patient's record.
        assert!(
            !own(oh.clone(), ov.clone()).await["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["patient_id"] == json!(pid)),
            "ended: off the owner's list"
        );
        assert!(
            !own(ch.clone(), cv.clone()).await["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["patient_id"] == json!(pid)),
            "lapsed: off the colleague's list"
        );
        let history: Value = server.get(&url).add_header(ch.clone(), cv.clone()).await.json();
        let states: Vec<&str> = history["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["state"].as_str().unwrap())
            .collect();
        assert_eq!(states.len(), 2, "{history}");
        assert!(states.contains(&"ended") && states.contains(&"lapsed"), "{states:?}");

        // The owner learns of a lapse: it is on their own `lapsed` list until they end it with a reason.
        let gone = history["entries"].as_array().unwrap().iter()
            .find(|e| e["state"] == "lapsed").unwrap().clone();
        let theirs = own(ch.clone(), cv.clone()).await;
        assert!(
            theirs["lapsed"].as_array().unwrap().iter().any(|i| i["id"] == gone["id"] && i["drill"] == json!(true)),
            "lapsed: on the colleague's lapsed list, and marked as a drill: {theirs}"
        );
        assert!(
            !own(oh.clone(), ov.clone()).await["lapsed"].as_array().unwrap().iter()
                .any(|i| i["id"] == gone["id"]),
            "someone else's lapse is not on mine"
        );
        // Adding the patient again takes the lapse off the owner's list: it has been acted on.
        let r = server
            .post(&url)
            .add_header(ch.clone(), cv.clone())
            .json(&json!({ "entry": { "reason": "wound check again" } }))
            .await;
        assert_eq!(r.status_code(), StatusCode::CREATED, "{}", r.text());
        let after = own(ch.clone(), cv.clone()).await;
        assert!(
            !after["lapsed"].as_array().unwrap().iter().any(|i| i["id"] == gone["id"]),
            "added again: off the lapsed list: {after}"
        );

        let r = server
            .put(&format!("{url}/{}", gone["id"].as_str().unwrap()))
            .add_header(ch.clone(), cv.clone())
            .json(&json!({ "expected_version": gone["version"], "end_reason": "wound healed" }))
            .await;
        assert_eq!(r.status_code(), StatusCode::OK, "a lapsed entry can be ended: {}", r.text());
        assert!(
            !own(ch.clone(), cv.clone()).await["lapsed"].as_array().unwrap().iter()
                .any(|i| i["id"] == gone["id"]),
            "ended: off the lapsed list"
        );
        let ended = history["entries"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["state"] == "ended")
            .unwrap();
        assert_eq!(ended["end_reason"], "sodium normal");
        assert_eq!(ended["reason"], "Sodium 128 after discharge; recheck Friday");
        assert_eq!(ended["late_entry"], late, "ending it keeps when it was decided");
        assert!(gone["late_entry"].is_null(), "added on the day: {gone}");

        // The trail holds ids, versions and states, never a reason.
        let rows = sqlx::query(AssertSqlSafe(format!(
            "SELECT detail::text AS d FROM audit_events
             WHERE resource_ref IN ('WatchList', 'OwnWatchList')
               AND (patient_ref = 'Patient/{pid}' OR patient_ref IS NULL)
               AND recorded_at > now() - interval '10 minutes'"
        )))
        .fetch_all(&ctx.pool())
        .await
        .unwrap();
        assert!(rows.len() >= 5, "adds, an end and reads: {}", rows.len());
        for row in rows {
            let d: String = row.try_get("d").unwrap();
            for secret in ["Sodium", "sodium", "Friday", "wound", "curious"] {
                assert!(!d.contains(secret), "{secret} leaked into the audit row: {d}");
            }
        }

        // An entry follows a merge: the owner's own list names the record that now holds the chart, which is where
        // it can be opened and ended. The same for one that has lapsed.
        let mut records = Vec::new();
        let family = format!("watchmerge{}", nanos());
        // One date for both: `dob` answers a new one each call, and two dates are two people.
        let born = dob();
        for _ in 0..2 {
            let made = server
                .post("/api/patients")
                .add_header(ah.clone(), av.clone())
                .json(&json!({ "drill": true, "override_reason": "watch list merge test", "patient": serde_json::to_value(Patient {
                    names: vec![HumanName { family: Some(family.clone()), given: vec![family.clone()], goes_by: None, no_middle_name: false, }],
                    birth_date: Some(born.clone()),
                    ..Default::default()
                }).unwrap() }))
                .await;
            assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
            let id = made.json::<Value>()["id"].as_str().unwrap().to_string();
            let rel = server
                .post(&format!("/api/patients/{id}/relationships"))
                .add_header(ah.clone(), av.clone())
                .json(&json!({ "relationship": { "subject": OWNER, "kind": "care-team", "status": "active" },
                               "reason": "test" }))
                .await;
            assert_eq!(rel.status_code(), StatusCode::CREATED, "{}", rel.text());
            records.push(id);
        }
        let (old, kept) = (records[0].clone(), records[1].clone());
        let watched = server
            .post(&format!("/api/patients/{old}/watch-list"))
            .add_header(oh.clone(), ov.clone())
            .json(&json!({ "entry": { "reason": "recheck" } }))
            .await;
        assert_eq!(watched.status_code(), StatusCode::CREATED, "{}", watched.text());
        let watched_id = watched.json::<Value>()["id"].clone();
        let lapsed_id: String = sqlx::query_scalar(
            "INSERT INTO watch_entry_versions (entry_id, version, owner, patient_id, author, status, body)
             VALUES (gen_random_uuid(), 1, $1, $2::uuid, $1, 'active',
                     jsonb_build_object('reason', 'wound', 'until', '2001-01-01'))
             RETURNING entry_id::text",
        )
        .bind(COLLEAGUE)
        .bind(&old)
        .fetch_one(&ctx.pool())
        .await
        .unwrap();
        let merged = server
            .post(&format!("/api/patients/{kept}/merge"))
            .add_header(ah.clone(), av.clone())
            .json(&json!({ "source": old, "reason": "same person" }))
            .await;
        assert!(merged.status_code().is_success(), "{}", merged.text());
        let find = |list: &Value, id: &Value| {
            list.as_array().unwrap().iter().find(|i| i["id"] == *id).cloned()
        };
        let mine = own(oh.clone(), ov.clone()).await;
        let item = find(&mine["items"], &watched_id).expect("still on the owner's list");
        assert_eq!(item["patient_id"], json!(kept), "{mine}");
        let theirs = own(ch.clone(), cv.clone()).await;
        let gone = find(&theirs["lapsed"], &json!(lapsed_id)).expect("still lapsed");
        assert_eq!(gone["patient_id"], json!(kept), "{theirs}");
        let r = server
            .put(&format!("/api/patients/{kept}/watch-list/{}", watched_id.as_str().unwrap()))
            .add_header(oh.clone(), ov.clone())
            .json(&json!({ "expected_version": 1, "end_reason": "seen" }))
            .await;
        assert_eq!(r.status_code(), StatusCode::OK, "ended where the list sends: {}", r.text());
    })
    .await;
}
