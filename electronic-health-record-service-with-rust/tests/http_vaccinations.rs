//! DB-gated, through the real router (RC-5): vaccinations are recorded whole or refused; an empty list is `not-recorded`;
//! a change is a new version; the schedule is worked out from what is recorded, and never for a person recorded as having
//! died; FHIR never says "none"; the audit trail holds no word of it.
//!
//! Its own program, because the country packs are loaded once for a process and these tests have one switched on. The
//! answer with none switched on is in `openapi_responses.rs`, whose program has no pack.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test http_vaccinations -- --ignored --test-threads=1
//! ```

use authentication_verifier::test_idp::{AUDIENCE, REALM, TestIdp};
use axa_test::prelude::request_with;
use axum::http::{HeaderName, HeaderValue, StatusCode};
use electronic_health_record::app::App;
use electronic_health_record::pool::Pool;
use serde_json::{Value, json};
use sqlx::Row;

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

fn db_url() -> &'static str {
    Box::leak(
        std::env::var("DB_URL")
            .expect("DB_URL must be set for --ignored tests")
            .into_boxed_str(),
    )
}

/// The settings of every test here: the UK pack, which names a schedule.
fn settings(login: &'static str) -> Vec<(&'static str, &'static str)> {
    vec![
        ("DB_URL", db_url()),
        ("EHR_REQUIRE_AUTH", login),
        ("EHR_PACKS", "uk"),
        (
            "EHR_PACKS_DIR",
            concat!(env!("CARGO_MANIFEST_DIR"), "/../packs"),
        ),
    ]
}

fn dose(on: &str) -> Value {
    json!({ "outcome": "given", "vaccine": "QUOKKA six-in-one",
        "against": ["diphtheria", "tetanus", "pertussis", "polio", "hib", "hepatitis-b"], "on": on,
        "evidence": "given-here", "batch": "WOMBAT1", "expires": "2030-01", "site": "left thigh",
        "dose": "0.50 mL", "status": "recorded" })
}

/// A day this many days before the site's today, which is what the service works from.
fn days_ago(n: i64) -> String {
    electronic_health_record::site::today()
        .checked_sub(jiff::Span::new().days(n))
        .unwrap()
        .to_string()
}

fn standing<'a>(answer: &'a Value, against: &str) -> &'a Value {
    answer["standing"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["against"] == against)
        .unwrap_or_else(|| panic!("{against}: {answer}"))
}

async fn register(server: &axa_test::prelude::TestServer, born: &str) -> String {
    let made = server
        .post("/api/patients")
        .json(&json!({ "patient": { "names": [{ "family": format!("vx{}", letters()), "given": ["G"] }], "birth_date": born },
            "override_reason": "test setup" }))
        .await;
    assert_eq!(made.status_code(), StatusCode::CREATED, "{}", made.text());
    made.json::<Value>()["id"].as_str().unwrap().to_string()
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn vaccinations_are_recorded_whole_and_the_schedule_follows_what_is_recorded() {
    request_with::<App, _, _>(&settings("false"), |server, ctx| async move {
        // A hundred days old: the first dose is offered from 56 days, the next from 84 and four weeks after the one before.
        let pid = register(&server, &days_ago(100)).await;
        let list = format!("/api/patients/{pid}/vaccinations");
        let schedule = format!("{list}/schedule");
        let fhir = format!("/fhir/R4/Immunization?patient={pid}");
        let read = async |url: &str| {
            let r = server.get(url).await;
            assert_eq!(r.status_code(), StatusCode::OK, "{url}: {}", r.text());
            r.json::<Value>()
        };

        let empty = read(&list).await;
        assert_eq!((&empty["entries"], &empty["summary"]["state"]), (&json!([]), &json!("not-recorded")));
        let none = read(&fhir).await;
        assert_eq!(none["entry"][0]["search"]["mode"], "outcome");
        assert!(none.to_string().contains("does not mean the patient has had none"));
        let before = read(&schedule).await;
        assert_eq!(before["schedule"]["id"], "uk-routine-2026-09");
        assert_eq!(before["schedule"]["reviewed_by"], Value::Null);
        assert_eq!(before["basis"], "what-is-recorded-here");
        let polio = standing(&before, "polio");
        assert_eq!((&polio["state"], &polio["why"]), (&json!("unknown"), &json!("nothing-recorded")));

        // No batch and no reason; a day to come: each refused, nothing kept.
        let mut bare = dose(&days_ago(10));
        bare["batch"] = Value::Null;
        for bad in [bare, dose(&days_ago(-1))] {
            let r = server.post(&list).json(&json!({ "record": bad })).await;
            assert_eq!(r.status_code(), StatusCode::UNPROCESSABLE_ENTITY, "{}", r.text());
        }

        let r = server.post(&list).json(&json!({ "record": dose(&days_ago(10)) })).await;
        assert_eq!(r.status_code(), StatusCode::CREATED, "{}", r.text());
        let id = r.json::<Value>()["id"].as_str().unwrap().to_string();
        // EH-25: a dose of 0.50 mL keeps its trailing zero through store, REST, FHIR R4 and FHIR R5.
        let rest_text = server.get(&list).await.text();
        assert!(rest_text.contains("\"dose\":\"0.50 mL\""), "{rest_text}");
        let r4_text = server.get(&fhir).await.text();
        assert!(r4_text.contains("\"value\":0.50"), "{r4_text}");
        let r5_res = server.get(&format!("/fhir/R5/Immunization?patient={pid}")).await;
        assert_eq!(r5_res.status_code(), StatusCode::OK, "{}", r5_res.text());
        let r5_text = r5_res.text();
        assert!(r5_text.contains("\"value\":0.50"), "{r5_text}");
        let after = read(&schedule).await;
        let polio = standing(&after, "polio");
        assert_eq!((&polio["state"], &polio["counted"]), (&json!("not-yet"), &json!([days_ago(10)])));
        assert_eq!(polio["day"], days_ago(-18), "28 days after the first");
        // No dose against rotavirus, and nobody recorded that there was none before: unknown, never due (VX-1).
        let rotavirus = standing(&after, "rotavirus");
        assert_eq!((&rotavirus["state"], &rotavirus["why"]), (&json!("unknown"), &json!("nothing-recorded")));

        // The day was wrong: a new version, with a reason, and a stale one is a 409.
        let one = format!("{list}/{id}");
        let change = json!({ "record": dose(&days_ago(12)), "expected_version": 1, "reason": "the wrong day" });
        assert_eq!(server.put(&one).json(&change).await.status_code(), StatusCode::OK);
        assert_eq!(server.put(&one).json(&change).await.status_code(), StatusCode::CONFLICT);
        assert_eq!(standing(&read(&schedule).await, "polio")["day"], days_ago(-16));

        // Entered in error: it stays, and counts for nothing.
        let mut wrong = dose(&days_ago(12));
        wrong["status"] = json!("entered-in-error");
        let r = server
            .put(&one)
            .json(&json!({ "record": wrong, "expected_version": 2, "reason": "the wrong child" }))
            .await;
        assert_eq!(r.status_code(), StatusCode::OK, "{}", r.text());
        assert_eq!(standing(&read(&schedule).await, "polio")["why"], "nothing-recorded");
        let shown = read(&list).await;
        assert_eq!((shown["entries"].as_array().unwrap().len(), &shown["summary"]["state"]), (1, &json!("not-recorded")));
        assert_eq!(read(&fhir).await["entry"][0]["resource"]["status"], "entered-in-error");

        // The table refuses a change made around the service.
        let changed = sqlx::query("UPDATE vaccination_versions SET author = 'x' WHERE vaccination_id = $1::uuid")
            .bind(&id)
            .execute(&ctx.pool())
            .await;
        assert!(changed.is_err());

        // The audit trail holds ids, versions and states; never the vaccine, the batch or a reason.
        let rows: Vec<String> = sqlx::query("SELECT detail::text AS d FROM audit_events WHERE patient_ref = $1 AND detail IS NOT NULL")
            .bind(format!("Patient/{pid}"))
            .fetch_all(&ctx.pool())
            .await
            .unwrap()
            .iter()
            .map(|r| r.get("d"))
            .collect();
        assert!(rows.len() > 5, "{rows:?}");
        let all = rows.join("\n");
        for word in ["QUOKKA", "WOMBAT", "polio", "left thigh", "wrong child"] {
            assert!(!all.contains(word), "{word}: {all}");
        }
    })
    .await;
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn nobody_is_told_a_dose_is_due_for_a_person_who_died_or_whom_the_schedule_is_not_for() {
    request_with::<App, _, _>(&settings("false"), |server, _ctx| async move {
        let older = register(&server, "1980-05-05").await;
        let answer = server
            .get(&format!("/api/patients/{older}/vaccinations/schedule"))
            .await
            .json::<Value>();
        assert_eq!(standing(&answer, "measles")["state"], "not-covered");
        assert!(!answer["schedule"]["not_covered"].as_array().unwrap().is_empty());

        let child = register(&server, &days_ago(200)).await;
        let r = server
            .post(&format!("/api/patients/{child}/vaccinations"))
            .json(&json!({ "record": { "outcome": "none-before", "on": days_ago(1), "evidence": "reported",
                "because": "the parent says so", "status": "recorded" } }))
            .await;
        assert_eq!(r.status_code(), StatusCode::CREATED, "{}", r.text());
        let url = format!("/api/patients/{child}/vaccinations/schedule");
        let before = server.get(&url).await.json::<Value>();
        assert_eq!((&before["stopped"], &standing(&before, "polio")["state"]), (&Value::Null, &json!("due")));
        let r = server
            .post(&format!("/api/patients/{child}/death/assertions"))
            .json(&json!({ "source": "hospital", "occurred": { "kind": "known", "at": days_ago(0) }, "reason": "the ward rang" }))
            .await;
        assert_eq!(r.status_code(), StatusCode::CREATED, "{}", r.text());
        let after = server.get(&url).await.json::<Value>();
        assert_eq!((&after["stopped"], &after["standing"]), (&json!("death-recorded"), &json!([])));
    })
    .await;
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn those_who_vaccinate_record_the_vaccinator_view_reads_and_reception_does_not() {
    let idp = TestIdp::start().await;
    let roles = [
        "clinical-admin",
        "clinician",
        "nurse",
        "pharmacist",
        "vaccinator",
        "receptionist",
        "patient",
    ];
    let map: Value = roles
        .iter()
        .map(|r| ((*r).to_string(), json!({ "role": [r] })))
        .collect();
    let role_map = map.to_string();
    let mut settings: Vec<(&str, &str)> = settings("true");
    settings.extend([
        ("EHR_KEYCLOAK_URL", idp.base_url.as_str()),
        ("EHR_KEYCLOAK_REALM", REALM),
        ("EHR_KEYCLOAK_AUDIENCES", AUDIENCE),
        ("EHR_KEYCLOAK_ROLE_MAP", role_map.as_str()),
    ]);
    let sub = |n: usize| format!("0c4f1e2a-0000-4000-8000-00000000f9{n:02x}");
    let tokens: Vec<String> = roles
        .iter()
        .enumerate()
        .map(|(n, role)| {
            idp.token(|c| {
                c["realm_access"] = json!({ "roles": [role] });
                c["sub"] = json!(sub(n));
            })
        })
        .collect();
    request_with::<App, _, _>(&settings, |server, _ctx| async move {
        let (server, tokens) = (&server, &tokens);
        let call = |who: &str, purpose: &'static str, method: &'static str, path: String, body: Option<Value>| {
            let n = roles.iter().position(|r| *r == who).unwrap();
            let auth = HeaderValue::from_str(&format!("Bearer {}", tokens[n])).unwrap();
            async move {
                let r = match (method, &body) {
                    ("PUT", Some(b)) => server.put(&path).json(b),
                    (_, Some(b)) => server.post(&path).json(b),
                    _ => server.get(&path),
                };
                let r = r
                    .add_header(HeaderName::from_static("authorization"), auth)
                    .add_header(HeaderName::from_static("x-purpose-of-use"), HeaderValue::from_static(purpose))
                    .await;
                (r.status_code(), r.text())
            }
        };
        let (status, text) = call("clinical-admin", "operations", "POST", "/api/patients".into(), Some(json!({
            "patient": { "names": [{ "family": format!("vx{}", letters()), "given": ["G"] }], "birth_date": days_ago(200) },
            "override_reason": "test setup" }))).await;
        assert_eq!(status, StatusCode::CREATED, "{text}");
        let pid = serde_json::from_str::<Value>(&text).unwrap()["id"].as_str().unwrap().to_string();
        for (n, role) in roles.iter().enumerate().skip(1) {
            let kind = if *role == "patient" { "self" } else { "care-team" };
            let (status, text) = call("clinical-admin", "operations", "POST", format!("/api/patients/{pid}/relationships"),
                Some(json!({ "relationship": { "subject": sub(n), "kind": kind, "status": "active" }, "reason": "test" }))).await;
            assert_eq!(status, StatusCode::CREATED, "{text}");
        }
        let list = format!("/api/patients/{pid}/vaccinations");
        let body = json!({ "record": dose(&days_ago(5)) });
        for (who, purpose, expected) in [
            ("vaccinator", "treatment", StatusCode::FORBIDDEN),
            ("receptionist", "operations", StatusCode::FORBIDDEN),
            ("patient", "patient-access", StatusCode::FORBIDDEN),
            ("nurse", "treatment", StatusCode::CREATED),
            ("pharmacist", "treatment", StatusCode::CREATED),
        ] {
            let (status, text) = call(who, purpose, "POST", list.clone(), Some(body.clone())).await;
            assert_eq!(status, expected, "{who}: {text}");
        }
        let (_, text) = call("clinician", "treatment", "GET", list.clone(), None).await;
        let id = serde_json::from_str::<Value>(&text).unwrap()["entries"][0]["id"].as_str().unwrap().to_string();
        let mut wrong = dose(&days_ago(5));
        wrong["status"] = json!("entered-in-error");
        let eie = json!({ "record": wrong, "expected_version": 1, "reason": "duplicate" });
        assert_eq!(call("nurse", "treatment", "PUT", format!("{list}/{id}"), Some(eie.clone())).await.0, StatusCode::FORBIDDEN);
        assert_eq!(call("clinician", "treatment", "PUT", format!("{list}/{id}"), Some(eie)).await.0, StatusCode::OK);
        // A security label on an entry withholds it from a pharmacist, and then nothing is worked out for them.
        let (_, text) = call("clinician", "treatment", "GET", list.clone(), None).await;
        let other = serde_json::from_str::<Value>(&text).unwrap()["entries"][1]["id"].as_str().unwrap().to_string();
        let label = json!({ "act": "add", "label": "V", "basis": "clinical" });
        let (status, text) = call("clinician", "treatment", "POST", format!("{list}/{other}/labels"), Some(label)).await;
        assert_eq!(status, StatusCode::OK, "{text}");
        for (who, state, seen) in [("clinician", "not-yet", true), ("pharmacist", "unknown", false)] {
            let (_, text) = call(who, "treatment", "GET", format!("{list}/schedule"), None).await;
            let answer: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(standing(&answer, "polio")["state"], state, "{who}: {answer}");
            assert_eq!(standing(&answer, "polio")["why"] == "entries-withheld", !seen, "{who}");
            let (_, text) = call(who, "treatment", "GET", format!("/fhir/R4/Immunization?patient={pid}"), None).await;
            assert_eq!(text.contains(&other), seen, "{who}: {text}");
            assert_eq!(text.contains("may be withheld") || text.contains("withheld from this reader"), !seen, "{who}: {text}");
        }
        for path in [list.clone(), format!("{list}/schedule"), format!("/fhir/R4/Immunization?patient={pid}")] {
            for (who, purpose, expected) in [
                ("vaccinator", "treatment", StatusCode::OK),
                ("pharmacist", "treatment", StatusCode::OK),
                ("receptionist", "operations", StatusCode::FORBIDDEN),
                ("patient", "patient-access", StatusCode::FORBIDDEN),
            ] {
                let (status, text) = call(who, purpose, "GET", path.clone(), None).await;
                assert_eq!(status, expected, "{who} {path}: {text}");
            }
        }
    })
    .await;
}
