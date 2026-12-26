//! DB-gated, through the real router with login **on** (AD-23): the list of the records a person is, or is a proxy for,
//! leaves out one the patient has refused them, says which was merged into another, and fails, instead of leaving a
//! record out in silence, when whether it may be shown cannot be found out.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main http_own_records:: -- --ignored --test-threads=1
//! ```

use authentication_verifier::test_idp::{AUDIENCE, REALM, TestIdp};
use axa_test::prelude::request_with;
use axum::http::{HeaderName, HeaderValue, StatusCode};
use electronic_health_record::app::App;
use electronic_health_record::pool::Pool;
use serde_json::{Value, json};

fn nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos()
}

fn letters() -> String {
    let mut n = nanos();
    let mut s = String::new();
    while n > 0 {
        s.push((b'a' + (n % 26) as u8) as char);
        n /= 26;
    }
    s
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn my_records_says_which_was_replaced_and_never_leaves_one_out_in_silence() {
    let idp = TestIdp::start().await;
    let db_url = std::env::var("DB_URL").expect("DB_URL must be set for --ignored tests");
    let role_map =
        json!({ "clinical-admin": { "role": ["clinical-admin"] }, "proxy": { "role": ["proxy"] } })
            .to_string();
    let settings: Vec<(&str, &str)> = vec![
        ("DB_URL", &db_url),
        ("EHR_REQUIRE_AUTH", "true"),
        ("EHR_KEYCLOAK_URL", &idp.base_url),
        ("EHR_KEYCLOAK_REALM", REALM),
        ("EHR_KEYCLOAK_AUDIENCES", AUDIENCE),
        ("EHR_KEYCLOAK_ROLE_MAP", &role_map),
    ];
    // A person of this run alone, so that a run before on the same database leaves them no records.
    let carer = format!("carer-{}", nanos());
    let bearer = |role: &str, sub: &str| {
        let token = idp.token(|c| {
            c["realm_access"] = json!({ "roles": [role] });
            c["sub"] = json!(sub);
        });
        (
            HeaderName::from_static("authorization"),
            HeaderValue::from_str(&format!("Bearer {token}")).unwrap(),
        )
    };
    let admin = bearer("clinical-admin", "0c4f1e2a-0000-4000-8000-000000000240");
    let proxy = bearer("proxy", &carer);
    let until = u64::try_from(nanos() / 1_000_000_000).unwrap() + 3600;

    request_with::<App, _, _>(&settings, |server, ctx| async move {
        let send = |path: String, body: Value| {
            let (server, admin) = (&server, admin.clone());
            async move {
                let r = server
                    .post(&path)
                    .add_header(admin.0, admin.1)
                    .json(&body)
                    .await;
                assert_eq!(r.status_code(), StatusCode::CREATED, "{path}: {}", r.text());
                r.json::<Value>()["id"].as_str().unwrap().to_string()
            }
        };
        let family = format!("or{}", letters());
        let born = crate::birth_dates::unshared();
        let mut ids = Vec::new();
        for _ in 0..6 {
            ids.push(
                send(
                    "/api/patients".into(),
                    json!({ "patient": {
                    "names": [{ "family": family, "given": ["Sam"] }], "birth_date": born },
                    "override_reason": "test setup" }),
                )
                .await,
            );
        }
        let [plain, old, kept, refused] = [&ids[0], &ids[1], &ids[2], &ids[3]];
        for id in [plain, old, refused] {
            send(
                format!("/api/patients/{id}/relationships"),
                json!({
                "relationship": { "subject": carer, "kind": "proxy", "status": "active", "proxy": {
                    "basis": "patient-request", "scopes": ["identity"], "expires_at": until } },
                "reason": "asked in person" }),
            )
            .await;
        }
        send(
            format!("/api/patients/{refused}/consents"),
            json!({ "consent": { "kind": "general",
            "status": "active", "provisions": [{ "effect": "deny", "actors": ["proxy"] }] } }),
        )
        .await;
        let merged = server
            .post(&format!("/api/patients/{kept}/merge"))
            .add_header(admin.0.clone(), admin.1.clone())
            .json(&json!({ "source": old, "reason": "same person" }))
            .await;
        assert_eq!(
            merged.status_code(),
            StatusCode::CREATED,
            "{}",
            merged.text()
        );
        // AD-52: the administrator is told who stays behind with the old record.
        assert_eq!(
            merged.json::<Value>()["access_not_moved"],
            json!(["proxy"]),
            "{}",
            merged.text()
        );
        // Nobody stays behind: a proxy of the survivor too, one whose access has ended, and staff.
        let (left, into) = (&ids[4], &ids[5]);
        for (id, relationship) in [
            (left, json!({ "subject": format!("both-{carer}"), "kind": "proxy", "status": "active", "proxy": {
                "basis": "patient-request", "scopes": ["identity"], "expires_at": until } })),
            (into, json!({ "subject": format!("both-{carer}"), "kind": "proxy", "status": "active", "proxy": {
                "basis": "patient-request", "scopes": ["identity"], "expires_at": until } })),
            (left, json!({ "subject": format!("was-{carer}"), "kind": "self", "status": "ended" })),
            (left, json!({ "subject": format!("nurse-{carer}"), "kind": "care-team", "status": "active" })),
        ] {
            send(
                format!("/api/patients/{id}/relationships"),
                json!({ "relationship": relationship, "reason": "asked in person" }),
            )
            .await;
        }
        let act = |path: String, source: String| {
            let (server, admin) = (&server, admin.clone());
            async move {
                server
                    .post(&path)
                    .add_header(admin.0, admin.1)
                    .json(&json!({ "source": source, "reason": "same person" }))
                    .await
                    .json::<Value>()
            }
        };
        let none = act(format!("/api/patients/{into}/merge"), left.clone()).await;
        assert_eq!(none["access_not_moved"], json!([]), "{none}");
        // An unmerge has nothing to say about it. The patient's own link is named first.
        let undone = act(format!("/api/patients/{into}/unmerge"), left.clone()).await;
        assert_eq!(undone["status"], "reversed", "{undone}");
        assert!(undone.get("access_not_moved").is_none(), "{undone}");
        for (subject, kind) in [("other", "proxy"), ("patient", "self")] {
            let mut relationship =
                json!({ "subject": format!("{subject}-{carer}"), "kind": kind, "status": "active" });
            if kind == "proxy" {
                relationship["proxy"] = json!({
                    "basis": "patient-request", "scopes": ["identity"], "expires_at": until });
            }
            send(
                format!("/api/patients/{left}/relationships"),
                json!({ "relationship": relationship, "reason": "asked in person" }),
            )
            .await;
        }
        let both = act(format!("/api/patients/{into}/merge"), left.clone()).await;
        assert_eq!(both["access_not_moved"], json!(["self", "proxy"]), "{both}");
        for word in [&carer, "patient-", "other-"] {
            assert!(!both.to_string().contains(word), "says who: {both}");
        }

        let mine = || {
            let (server, proxy) = (&server, proxy.clone());
            async move {
                server
                    .get("/api/me/patients")
                    .add_header(proxy.0, proxy.1)
                    .await
            }
        };
        let r = mine().await;
        assert_eq!(r.status_code(), StatusCode::OK, "{}", r.text());
        let text = r.text();
        let mut shown: Vec<(String, bool)> = r.json::<Value>()["records"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                (
                    e["patient"]["id"].as_str().unwrap().to_string(),
                    e["replaced"].as_bool().unwrap(),
                )
            })
            .collect();
        shown.sort();
        let mut expected = vec![(plain.clone(), false), (old.clone(), true)];
        expected.sort();
        assert_eq!(shown, expected, "the refused one is left out");
        assert!(
            !text.contains(kept.as_str()),
            "the surviving record is not named: {text}"
        );

        // A consent that cannot be read: whether the record may be shown is not known, which is no refusal.
        sqlx::query(
            "INSERT INTO consent_versions (consent_id, version, patient_id, author, status, body)
             VALUES ($2::uuid, 1, $1::uuid, 't', 'active', '{\"kind\": 7}')",
        )
        .bind(plain)
        .bind(plain)
        .execute(&ctx.pool())
        .await
        .unwrap();
        let r = mine().await;
        // It is ended before anything is asserted: while it stands, no one who resembles this person can be registered, by
        // any test on this database, since the duplicate check reads the consent of each candidate.
        sqlx::query(
            "INSERT INTO consent_versions (consent_id, version, patient_id, author, status, body)
             VALUES ($1::uuid, 2, $1::uuid, 't', 'inactive', '{\"kind\": 7}')",
        )
        .bind(plain)
        .execute(&ctx.pool())
        .await
        .unwrap();
        assert_eq!(
            r.status_code(),
            StatusCode::INTERNAL_SERVER_ERROR,
            "{}",
            r.text()
        );
    })
    .await;
}
