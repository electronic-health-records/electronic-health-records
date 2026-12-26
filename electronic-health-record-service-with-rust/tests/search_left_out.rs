//! DB-gated, through the real router with login on: a search says that it left somebody out, for legal reasons, only to staff
//! and only when it names exactly that patient (FH-15, H-107): by a number, or by a whole name and birth date. A looser
//! search says nothing, or typing a common name would tell who is a patient here.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main search_left_out:: -- --ignored --test-threads=1
//! ```

use crate::birth_dates::unshared as dob;
use crate::restricted_or_none::says_no_reason;
use authentication_verifier::test_idp::{AUDIENCE, REALM, TestIdp};
use axa_test::prelude::request_with;
use axum::http::{HeaderName, HeaderValue, StatusCode};
use electronic_health_record::app::App;
use electronic_health_record::policy::{Action, Resource};
use electronic_health_record::policy::{Role, permitted_actions};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const SYSTEM: &str = "urn:test:hospital-number";

/// The sentence of an `OperationOutcome` entry, if the bundle has one.
fn said(bundle: &Value) -> Option<&str> {
    bundle["entry"].as_array()?.iter().find_map(|e| {
        (e["search"]["mode"] == "outcome")
            .then(|| e["resource"]["issue"][0]["diagnostics"].as_str())
            .flatten()
    })
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_search_says_that_it_left_somebody_out_only_when_it_names_them_exactly() {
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
    let token = |role: Role| {
        idp.token(|c| {
            c["realm_access"] = json!({ "roles": [role.as_str()] });
            c["sub"] = json!(uuid::Uuid::new_v4().to_string());
        })
    };
    let (admin, doctor, auditor) = (
        token(Role::ClinicalAdmin),
        token(Role::Clinician),
        token(Role::Auditor),
    );
    let everybody: Vec<(Role, String)> = Role::ALL.into_iter().map(|r| (r, token(r))).collect();

    request_with::<App, _, _>(&settings, |server, _ctx| async move {
        let call = async |token: &str, method: &str, path: &str, purpose: &'static str, body: Option<Value>| -> (StatusCode, Value) {
            let mut r = if method == "GET" { server.get(path) } else if method == "PUT" { server.put(path) } else { server.post(path) };
            if let Some(b) = &body {
                r = r.json(b);
            }
            let answer = r
                .add_header(HeaderName::from_static("authorization"), HeaderValue::from_str(&format!("Bearer {token}")).unwrap())
                .add_header(HeaderName::from_static("x-purpose-of-use"), HeaderValue::from_static(purpose))
                .await;
            let status = answer.status_code();
            (status, serde_json::from_str(&answer.text()).unwrap_or(Value::Null))
        };
        let family: String = uuid::Uuid::new_v4().simple().to_string().chars().map(|c| if c.is_ascii_digit() { 'q' } else { c }).collect();
        let born = dob();
        let number = uuid::Uuid::new_v4().simple().to_string();
        let person = json!({ "names": [{ "family": family, "given": ["Zoë", "Ann"] }], "birth_date": born,
            "identifiers": [{ "system": SYSTEM, "value": number }] });
        let (status, made) = call(&admin, "POST", "/api/patients", "operations", Some(json!({ "patient": person }))).await;
        assert_eq!(status, StatusCode::CREATED, "{made}");
        let id = made["id"].as_str().unwrap().to_string();
        let (status, refusal) = call(&admin, "POST", &format!("/api/patients/{id}/consents"), "operations",
            Some(json!({ "consent": { "kind": "general", "status": "active", "provisions": [{ "effect": "deny" }] } }))).await;
        assert_eq!(status, StatusCode::CREATED, "{refusal}");

        // How often the patient's own trail says that somebody was told that the record exists.
        let on_the_trail = async || -> usize {
            let (status, trail) = call(&auditor, "GET", &format!("/api/audit?patient={id}"), "audit", None).await;
            assert_eq!(status, StatusCode::OK, "{trail}");
            trail["events"].as_array().unwrap().iter()
                .filter(|e| e["outcome"] == 4 && e["resource"] == "PatientIdentity/read" && e["detail"]["consent"] == json!([refusal["id"]]))
                .count()
        };

        let start: String = family.chars().take(12).collect();
        let upper = family.to_uppercase();
        let year = &born[..4];
        let exact = [
            format!("family={family}&given=Zo%C3%AB&{{born}}={born}"),
            format!("family={upper}&given=zoe&{{born}}={born}"),
            format!("family={family}&given=Ann&{{born}}={born}"),
            format!("family={family}&given=Zoe%20Ann&{{born}}={born}"),
            format!("identifier={SYSTEM}%7C{number}"),
        ];
        let loose = [
            format!("family={family}"),
            format!("family={family}&given=Zoe"),
            format!("family={family}&{{born}}={born}"),
            format!("family={start}&given=Zoe&{{born}}={born}"),
            format!("family={family}&given=Z&{{born}}={born}"),
            format!("family={family}&given=Zoe&{{born}}={year}"),
            format!("{{born}}={born}"),
        ];
        let mut told = 0;
        for (queries, tells) in [(&exact[..], true), (&loose[..], false)] {
            for query in queries {
                let rest = query.replace("{born}", "birth_date");
                let (status, body) = call(&doctor, "GET", &format!("/api/patients?{rest}"), "treatment", None).await;
                assert_eq!(status, StatusCode::OK, "{rest}: {body}");
                assert_eq!(body.get("not_viewable"), tells.then_some(&json!(true)), "{rest}: {body}");
                let text = body.to_string();
                assert!(!text.contains(&id) && !text.contains(&family) && says_no_reason(&text), "{rest}: {text}");
                told += usize::from(tells);
                for release in ["R4", "R5"] {
                    let query = query.replace("{born}", "birthdate");
                    let (status, body) = call(&doctor, "GET", &format!("/fhir/{release}/Patient?{query}"), "treatment", None).await;
                    assert_eq!(status, StatusCode::OK, "{release} {query}: {body}");
                    let sentence = said(&body);
                    assert_eq!(sentence.is_some(), tells, "{release} {query}: {body}");
                    assert!(sentence.is_none_or(|s| s.contains("exists") && s.contains("legal reasons")), "{body}");
                    let matches = body["entry"].as_array().into_iter().flatten().filter(|e| e["search"]["mode"] == "match").count();
                    assert_eq!(body["total"], matches, "an outcome is not counted as a match: {body}");
                    let text = body.to_string();
                    assert!(!text.contains(&id) && says_no_reason(&text), "{release} {query}: {text}");
                    told += usize::from(tells);
                }
                assert_eq!(on_the_trail().await, told, "{rest}: each telling, and nothing else, is on the patient's trail");
            }
        }

        // Every role that may search, and for each purpose it may give: staff are told, a program is not.
        let rest = exact[0].replace("{born}", "birth_date");
        let mut were_told = BTreeSet::new();
        for (role, auth) in &everybody {
            let may = permitted_actions(*role, Resource::PatientIdentity).contains(&Action::Search);
            for purpose in ["treatment", "operations", "patient-access"] {
                let (status, body) = call(auth, "GET", &format!("/api/patients?{rest}"), purpose, None).await;
                if status == StatusCode::OK {
                    assert!(may, "{}", role.as_str());
                    if body["not_viewable"] == true {
                        were_told.insert(role.as_str());
                    }
                } else {
                    assert_eq!(status, StatusCode::FORBIDDEN, "{} {purpose}: {body}", role.as_str());
                }
            }
        }
        let staff: BTreeSet<&str> = Role::ALL
            .into_iter()
            .filter(|r| permitted_actions(*r, Resource::PatientIdentity).contains(&Action::Search))
            .filter(|r| !matches!(r, Role::Patient | Role::Proxy | Role::Integrator))
            .map(Role::as_str)
            .collect();
        assert_eq!(were_told, staff);
        assert!(staff.len() > 3 && permitted_actions(Role::Integrator, Resource::PatientIdentity).contains(&Action::Search));

        // `$match`: the same number, or the same whole name and birth date; not somebody only like them.
        let supplied = |given: &str, born: &str, number: Option<&str>| {
            let mut patient = json!({ "resourceType": "Patient", "name": [{ "family": family, "given": [given] }], "birthDate": born });
            if let Some(n) = number {
                patient["identifier"] = json!([{ "system": SYSTEM, "value": n }]);
            }
            json!({ "resourceType": "Parameters", "parameter": [{ "name": "resource", "resource": patient }] })
        };
        for (body, tells) in [
            (supplied("Zoë", &born, None), true),
            (supplied("Zoë", &born, Some(&number)), true),
            (supplied("Zo", &born, None), false),
        ] {
            let (status, answer) = call(&doctor, "POST", "/fhir/R4/Patient/$match", "treatment", Some(body.clone())).await;
            assert_eq!(status, StatusCode::OK, "{answer}");
            assert_eq!(said(&answer).is_some(), tells, "{body}: {answer}");
            assert_eq!(answer["total"], 0, "{answer}");
            assert!(!answer.to_string().contains(&id), "{answer}");
        }

        // Withdrawn: the patient is found, and nothing is said.
        let withdrawn = json!({ "consent": { "kind": "general", "status": "inactive", "provisions": [{ "effect": "deny" }] },
            "expected_version": 1, "reason": "changed their mind" });
        let (status, body) = call(&admin, "PUT", &format!("/api/patients/{id}/consents/{}", refusal["id"].as_str().unwrap()), "operations", Some(withdrawn)).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let (_, body) = call(&doctor, "GET", &format!("/api/patients?{rest}"), "treatment", None).await;
        assert_eq!(body["results"][0]["id"], id.as_str(), "{body}");
        assert!(body.get("not_viewable").is_none(), "{body}");
    })
    .await;
}
