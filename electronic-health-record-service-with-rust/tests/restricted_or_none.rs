//! Whether an answer tells a patient who refuses disclosure from one who does not exist (FH-5). Every route about one patient
//! is asked by every role, with no relationship to the patient, for two records: one that refuses, and one that is not there.
//!
//! The roles in [`MAY_TELL`] can tell, and how is listed in `spec/09-api-surface.md`. Staff among them are told that the record
//! exists and cannot be viewed for legal reasons, and never that the patient refused (OQ-FH2, decided 2026-12-26). No other
//! role can tell, from any status or body. That is what this holds: a new role fails here until somebody says which it is.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main restricted_or_none:: -- --ignored --test-threads=1
//! ```

use crate::birth_dates::unshared as dob;
use crate::refusal_census::{NOWHERE, STAYS_OPEN, STAYS_WRITABLE, of_one_patient, write_body};
use authentication_verifier::test_idp::{AUDIENCE, REALM, TestIdp};
use axa_test::prelude::request_with;
use axum::http::{HeaderName, HeaderValue, Method, StatusCode};
use electronic_health_record::api_error::NOT_VIEWABLE;
use electronic_health_record::app::App;
use electronic_health_record::policy::Role;
use electronic_health_record::routes::TABLE;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// Staff who may look a patient up by id, or write for one, and an integration that may write.
const MAY_TELL: &[Role] = &[
    Role::Clinician,
    Role::Nurse,
    Role::Pharmacist,
    Role::AlliedHealth,
    Role::Receptionist,
    Role::ClinicalAdmin,
    Role::Integrator,
    Role::OnDutyClinician,
    Role::Vaccinator,
];

const TREATS: &str = "0c4f1e2a-0000-4000-8000-0000000005c1";

/// The ids that a path is filled with.
struct Record {
    patient: String,
    problem: String,
    implant: String,
}

fn fill(method: &str, template: &str, record: &Record) -> String {
    let id = &record.patient;
    let mut path = template
        .replace("/Condition/{id}", &format!("/Condition/{}", record.problem))
        .replace("/Device/{id}", &format!("/Device/{}", record.implant))
        .replace("{id}", id);
    while let (Some(a), Some(b)) = (path.find('{'), path.find('}')) {
        path.replace_range(a..=b, NOWHERE);
    }
    match template {
        t if t.ends_with("/as-at") => format!("{path}?time=2026-12-01T00:00:00Z"),
        t if t.ends_with("/fluid-entries/balance") => {
            format!("{path}?from=2026-02-01T00:00:00Z&to=2026-02-01T12:00:00Z")
        }
        t if t.ends_with("/observations/average") => {
            format!("{path}?rule=nice-ng136-home-blood-pressure&readings={NOWHERE}")
        }
        t if t.starts_with("/fhir/") && !t.contains("{id}") => format!("{path}?patient={id}"),
        t if t.contains("/photo") && method != "GET" => format!("{path}?expected_version=99"),
        _ => path,
    }
}

/// Whether an answer to staff keeps to itself that the patient refused.
pub(crate) fn says_no_reason(text: &str) -> bool {
    let text = text.to_lowercase();
    !["refus", "consent", "disclos"]
        .iter()
        .any(|word| text.contains(word))
}

/// How one answer differs from the other, in the words of the specification, or why it should not.
fn how(
    role: Role,
    method: &str,
    template: &str,
    refuses: &(StatusCode, String),
    nobody: &(StatusCode, String),
) -> Result<(), String> {
    let end = template
        .strip_prefix("/api/patients/{id}")
        .unwrap_or(template);
    let known = if method == "GET" {
        // Told that the record exists and not why it is closed; or a record that a refusal leaves open.
        (refuses.0 == StatusCode::FORBIDDEN
            && role != Role::Integrator
            && refuses.1.contains(NOT_VIEWABLE)
            && says_no_reason(&refuses.1)
            && matches!(nobody.0, StatusCode::NOT_FOUND | StatusCode::FORBIDDEN)
            && !nobody.1.contains(NOT_VIEWABLE))
            // The refusal itself is open to whoever can withdraw it, and to no other staff (FH-14).
            || (STAYS_OPEN.iter().any(|(p, _)| end.starts_with(p))
                && (end != "/consents" || role == Role::ClinicalAdmin))
    } else {
        // A refusal does not stop a write, and there is nothing to write to for nobody.
        nobody.0 == StatusCode::NOT_FOUND
    };
    if known {
        Ok(())
    } else {
        Err(format!(
            "{method} {template}: {refuses:?}, and for nobody {nobody:?}"
        ))
    }
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn only_staff_can_tell_a_patient_who_refuses_from_nobody() {
    let idp = TestIdp::start().await;
    let map: Value = Role::ALL
        .iter()
        .map(|r| (r.as_str().to_string(), json!({ "role": [r.as_str()] })))
        .collect();
    let db_url = std::env::var("DB_URL").expect("DB_URL must be set for --ignored tests");
    let role_map = map.to_string();
    let settings: Vec<(&str, &str)> = vec![
        ("DB_URL", &db_url),
        ("EHR_REQUIRE_AUTH", "true"),
        ("EHR_CALCULATORS", "true"),
        ("EHR_KEYCLOAK_URL", &idp.base_url),
        ("EHR_KEYCLOAK_REALM", REALM),
        ("EHR_KEYCLOAK_AUDIENCES", AUDIENCE),
        ("EHR_KEYCLOAK_ROLE_MAP", &role_map),
    ];
    let token = |role: Role, sub: &str| {
        let t = idp.token(|c| {
            c["realm_access"] = json!({ "roles": [role.as_str()] });
            c["sub"] = json!(sub);
        });
        HeaderValue::from_str(&format!("Bearer {t}")).unwrap()
    };
    let strangers: Vec<(Role, HeaderValue)> = Role::ALL
        .into_iter()
        .map(|r| (r, token(r, &uuid::Uuid::new_v4().to_string())))
        .collect();
    let admin = token(Role::ClinicalAdmin, &uuid::Uuid::new_v4().to_string());
    let treats = token(Role::Clinician, TREATS);

    request_with::<App, _, _>(&settings, |server, _ctx| async move {
        let make = async |who: &HeaderValue, path: &str, body: Value| -> String {
            let r = server
                .post(path)
                .add_header(HeaderName::from_static("authorization"), who.clone())
                .json(&body)
                .await;
            assert_eq!(r.status_code(), StatusCode::CREATED, "{path}: {}", r.text());
            r.json::<Value>()["id"].as_str().expect("an id").to_string()
        };
        let letters = uuid::Uuid::new_v4().simple().to_string();
        let family = letters.replace(|c: char| c.is_ascii_digit(), "q");
        let person = json!({ "names": [{ "family": family, "given": ["Vee"] }], "birth_date": dob() });
        let patient = make(&admin, "/api/patients", json!({ "patient": person, "override_reason": "a test" })).await;
        let p = format!("/api/patients/{patient}");
        make(&admin, &format!("{p}/relationships"), json!({ "relationship": { "subject": TREATS, "kind": "care-team", "status": "active" }, "reason": "passport seen" })).await;
        let refuses = Record {
            problem: make(&treats, &format!("{p}/problems"), json!({ "record": { "title": "Asthma", "certainty": "confirmed", "status": "active" } })).await,
            implant: make(&treats, &format!("{p}/implants"), json!({ "implant": { "device": "a pacemaker", "site": "left chest",
                "implanted_on": "2024-03-14", "mri": "not-known", "source": "implant card" } })).await,
            patient,
        };
        make(&admin, &format!("{p}/consents"), json!({ "consent": { "kind": "general", "status": "active", "provisions": [{ "effect": "deny" }] } })).await;
        let id = || uuid::Uuid::new_v4().to_string();
        let nobody = Record { patient: id(), problem: id(), implant: id() };

        let ask = async |auth: &HeaderValue, role: Role, method: &str, template: &str, record: &Record| {
            let mut r = server
                .method(Method::from_bytes(method.as_bytes()).unwrap(), &fill(method, template, record))
                .add_header(HeaderName::from_static("authorization"), auth.clone());
            if matches!(role, Role::Patient | Role::Proxy) {
                r = r.add_header(HeaderName::from_static("x-purpose-of-use"), HeaderValue::from_static("patient-access"));
            }
            if method != "GET" {
                if template.starts_with("/fhir/") {
                    r = r.add_header(HeaderName::from_static("if-match"), HeaderValue::from_static("W/\"99\""));
                }
                r = if template.contains("/photo") {
                    r.add_header(HeaderName::from_static("content-type"), HeaderValue::from_static("image/png"))
                        .bytes(vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 1, 2, 3].into())
                } else if STAYS_WRITABLE.iter().any(|(p, _)| template.contains(p)) {
                    r.json(&json!({}))
                } else {
                    r.json(&write_body(method, template))
                };
            }
            let answer = r.await;
            let mut text = answer.text();
            for (own, word) in [(&record.patient, "PATIENT"), (&record.problem, "PROBLEM"), (&record.implant, "IMPLANT")] {
                text = text.replace(own.as_str(), word);
            }
            (answer.status_code(), text)
        };

        let mut told: BTreeSet<&str> = BTreeSet::new();
        let mut wrong = Vec::new();
        let mut asked = 0_u32;
        let mut reports = Vec::new();
        for (method, template, ..) in TABLE.iter().filter(|(_, t, ..)| of_one_patient(t)) {
            for (role, auth) in &strangers {
                let one = ask(auth, *role, method, template, &refuses).await;
                let none = ask(auth, *role, method, template, &nobody).await;
                asked += 1;
                if *method == "POST" && template.ends_with("/death/assertions") && one.0 == StatusCode::CREATED {
                    let made: Value = serde_json::from_str(&one.1).unwrap();
                    reports.push(made["id"].as_str().expect("an id").to_string());
                }
                if one == none {
                    continue;
                }
                told.insert(role.as_str());
                if !MAY_TELL.contains(role) {
                    wrong.push(format!("{}: {method} {template}: {one:?}, and for nobody {none:?}", role.as_str()));
                } else if let Err(e) = how(*role, method, template, &one, &none) {
                    wrong.push(format!("{}: {e}", role.as_str()));
                }
            }
        }
        // The reports of a death wait on a list with an end, which other tests read: take these off it.
        assert!(!reports.is_empty(), "nobody could report a death");
        for report in reports {
            let r = server
                .put(&format!("/api/patients/{}/death/assertions/{report}", refuses.patient))
                .add_header(HeaderName::from_static("authorization"), treats.clone())
                .add_header(HeaderName::from_static("x-purpose-of-use"), HeaderValue::from_static("operations"))
                .json(&json!({ "expected_version": 1, "to": "withdrawn-in-error", "reason": "a test" }))
                .await;
            assert_eq!(r.status_code(), StatusCode::OK, "{}", r.text());
        }
        assert!(asked > 1000, "only {asked} questions were asked");
        assert!(wrong.is_empty(), "{} tell more than they should:\n{}", wrong.len(), wrong.join("\n"));
        let listed: BTreeSet<&str> = MAY_TELL.iter().map(|r| r.as_str()).collect();
        assert_eq!(told, listed, "a role is listed that cannot tell");
    })
    .await;
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_refusal_is_not_shown_to_the_staff_it_is_against() {
    let idp = TestIdp::start().await;
    let map: Value = Role::ALL
        .iter()
        .map(|r| (r.as_str().to_string(), json!({ "role": [r.as_str()] })))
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
    let token = |roles: &[Role], sub: &str| {
        let names: Vec<&str> = roles.iter().map(|r| r.as_str()).collect();
        let t = idp.token(|c| {
            c["realm_access"] = json!({ "roles": names });
            c["sub"] = json!(sub);
        });
        HeaderValue::from_str(&format!("Bearer {t}")).unwrap()
    };
    let new = || uuid::Uuid::new_v4().to_string();
    let themselves_sub = new();
    let admin = token(&[Role::ClinicalAdmin], &new());
    let auditor = token(&[Role::Auditor], &new());
    let themselves = token(&[Role::Patient], &themselves_sub);
    let both = token(&[Role::Clinician, Role::ClinicalAdmin], &new());
    let also_a_patient = token(&[Role::Clinician, Role::Patient], &new());
    let staff: Vec<(Role, HeaderValue)> = Role::ALL
        .into_iter()
        .filter(|r| !matches!(r, Role::Patient | Role::ClinicalAdmin))
        .map(|r| (r, token(&[r], &new())))
        .collect();

    request_with::<App, _, _>(&settings, |server, _ctx| async move {
        let call = async |who: &HeaderValue, method: &str, path: &str, purpose: Option<&str>, body: Option<Value>| {
            let mut r = server
                .method(Method::from_bytes(method.as_bytes()).unwrap(), path)
                .add_header(HeaderName::from_static("authorization"), who.clone());
            if let Some(purpose) = purpose {
                r = r.add_header(HeaderName::from_static("x-purpose-of-use"), HeaderValue::from_str(purpose).unwrap());
            }
            if let Some(body) = body {
                r = r.json(&body);
            }
            let answer = r.await;
            (answer.status_code(), answer.text())
        };
        let make = async |path: &str, body: Value| -> String {
            let (status, text) = call(&admin, "POST", path, None, Some(body)).await;
            assert_eq!(status, StatusCode::CREATED, "{path}: {text}");
            serde_json::from_str::<Value>(&text).unwrap()["id"].as_str().expect("an id").to_string()
        };
        let person = json!({ "names": [{ "family": new().replace(|c: char| !c.is_ascii_alphabetic(), "q"), "given": ["Vee"] }], "birth_date": dob() });
        let patient = make("/api/patients", json!({ "patient": person, "override_reason": "a test" })).await;
        let list = format!("/api/patients/{patient}/consents");
        make(
            &format!("/api/patients/{patient}/relationships"),
            json!({ "relationship": { "subject": themselves_sub, "kind": "self", "status": "active" }, "reason": "passport seen" }),
        )
        .await;
        let deny = |provision: Value| json!({ "kind": "general", "status": "active", "provisions": [provision] });
        let (clinician, nurse) = (Role::Clinician, Role::Nurse);
        // What is recorded, and whom of the staff who may read consents it closes the list to.
        let cases = [
            (deny(json!({ "effect": "permit" })), vec![]),
            (json!({ "kind": "national-data-opt-out", "status": "active" }), vec![]),
            (deny(json!({ "effect": "deny", "period": { "end": "2020-01-01", "time_zone": "UTC" } })), vec![]),
            (deny(json!({ "effect": "deny", "actors": ["receptionist"] })), vec![]),
            (deny(json!({ "effect": "deny", "actors": ["nurse"] })), vec![nurse]),
            // Limited to a purpose, a kind of record or a label, it is still theirs, whatever purpose they give now.
            (deny(json!({ "effect": "deny", "purposes": ["treatment"] })), vec![clinician, nurse]),
            (deny(json!({ "effect": "deny", "resources": ["Observation"] })), vec![clinician, nurse]),
            (deny(json!({ "effect": "deny", "labels": ["HIV"] })), vec![clinician, nurse]),
            (deny(json!({ "effect": "deny" })), vec![clinician, nurse]),
        ];
        for (consent, closed_to) in cases {
            let id = make(&list, json!({ "consent": consent })).await;
            for purpose in ["treatment", "operations"] {
                for (role, auth) in &staff {
                    let (status, text) = call(auth, "GET", &list, Some(purpose), None).await;
                    let at = format!("{} for {purpose}, {consent}: {status} {text}", role.as_str());
                    if closed_to.contains(role) {
                        assert_eq!(status, StatusCode::FORBIDDEN, "{at}");
                        assert!(text.contains(NOT_VIEWABLE) && says_no_reason(&text), "{at}");
                    } else if [clinician, nurse].contains(role) {
                        assert_eq!(status, StatusCode::OK, "{at}");
                        assert!(text.contains(&id), "{at}");
                    } else {
                        assert_eq!(status, StatusCode::FORBIDDEN, "{at}");
                        assert!(!text.contains(NOT_VIEWABLE), "{at}");
                    }
                }
            }
            // The patient sees it, and so does whoever can withdraw it, also one who treats patients as well.
            for (who, purpose) in [(&themselves, "patient-access"), (&admin, "operations"), (&both, "treatment")] {
                let (status, text) = call(who, "GET", &list, Some(purpose), None).await;
                assert_eq!(status, StatusCode::OK, "{text}");
                assert!(text.contains(&id), "{text}");
            }
            // Being somebody else's patient, or saying so, opens nothing.
            if closed_to.contains(&clinician) {
                for purpose in ["treatment", "patient-access"] {
                    let (status, text) = call(&also_a_patient, "GET", &list, Some(purpose), None).await;
                    assert_eq!(status, StatusCode::FORBIDDEN, "{purpose}: {text}");
                }
                // The trail says who was stopped by which consent, and not what it says.
                let (status, text) = call(&auditor, "GET", &format!("/api/audit?patient={patient}"), Some("audit"), None).await;
                assert_eq!(status, StatusCode::OK, "{text}");
                let trail: Value = serde_json::from_str(&text).unwrap();
                assert!(
                    trail["events"].as_array().expect("events").iter().any(|e| e["outcome"] == 4
                        && e["resource"] == "Consent/read"
                        && e["detail"]["denied"] == "ConsentDenied"
                        && e["detail"]["consent"] == json!([id])),
                    "{text}"
                );
            }
            // Withdrawn, it is against nobody.
            let mut withdrawn = consent;
            withdrawn["status"] = json!("inactive");
            let (status, text) = call(&admin, "PUT", &format!("{list}/{id}"), None, Some(json!({ "consent": withdrawn, "expected_version": 1, "reason": "changed their mind" }))).await;
            assert_eq!(status, StatusCode::OK, "{text}");
            for (role, auth) in staff.iter().filter(|(r, _)| [clinician, nurse].contains(r)) {
                let (status, text) = call(auth, "GET", &list, Some("treatment"), None).await;
                assert_eq!(status, StatusCode::OK, "{}: {text}", role.as_str());
            }
        }
    })
    .await;
}
