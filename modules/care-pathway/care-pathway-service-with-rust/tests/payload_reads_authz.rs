//! AD-7: with `CARE_PATHWAY_REQUIRE_AUTH` on, every read that returns a
//! pathway's payload takes the record-level decision `GET /{pid}` takes:
//! the masked view, the insights, the merge history, the audit trail and
//! the event stream. An export, native or FHIR, leaves out what its caller
//! may not read, and belongs to the caller who asked for it; the FHIR
//! `$export` needs the permission of the native unmasked export.
//!
//! Its **own test binary**: `require_auth`/`policy`/`verifier` are
//! process-wide `OnceLock`s, as in `tests/fhir_record_level.rs`.
//! `#[ignore]`d — run with
//! `DB_URL=… cargo test --test payload_reads_authz -- --ignored`.

#![cfg(feature = "paseto")]

use axa_test::prelude::*;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use care_pathway_service::app::App;
use ed25519_dalek::SigningKey;
use rusty_paseto::core::{Footer, Key, Paseto, PasetoAsymmetricPrivateKey, Payload, Public, V4};
use serde_json::{Value, json};
use serial_test::serial;
use sha2::{Digest, Sha256};

const SEED: [u8; 32] = [7; 32];
const ISSUER: &str = "authentication-service";
const AUDIENCE: &str = "main-x-service";

fn keys_and_kid() -> (Value, String) {
    let public = SigningKey::from_bytes(&SEED).verifying_key().to_bytes();
    let kid = URL_SAFE_NO_PAD.encode(Sha256::digest(public));
    let keys = json!({
        "keys": [{ "kty": "OKP", "crv": "Ed25519", "use": "sig",
                   "kid": kid, "x": URL_SAFE_NO_PAD.encode(public) }]
    });
    (keys, kid)
}

fn mint(kid: &str, sub: &str, attrs: &[(&str, &[&str])]) -> String {
    let attrs_map: serde_json::Map<String, Value> = attrs
        .iter()
        .map(|(k, vs)| {
            (
                (*k).to_string(),
                Value::Array(vs.iter().map(|v| Value::String((*v).to_string())).collect()),
            )
        })
        .collect();
    let iat: i64 = 1_700_000_000;
    let payload = json!({
        "sub": sub,
        "email": "alice@example.com", "name": "Alice",
        "iss": ISSUER, "aud": AUDIENCE,
        "exp": iat + 10_000_000_000_i64, "iat": iat,
        "sid": "test-sid", "attrs": attrs_map,
    })
    .to_string();
    let keypair = SigningKey::from_bytes(&SEED).to_keypair_bytes();
    let key = Key::<64>::from(keypair);
    let private = PasetoAsymmetricPrivateKey::<V4, Public>::from(&key);
    let footer = format!(r#"{{"kid":"{kid}"}}"#);
    let mut builder = Paseto::<V4, Public>::builder();
    builder.set_payload(Payload::from(payload.as_str()));
    builder.set_footer(Footer::from(footer.as_str()));
    builder.try_sign(&private).expect("sign")
}

fn auth_header(token: &str) -> (axum::http::HeaderName, axum::http::HeaderValue) {
    (
        axum::http::header::AUTHORIZATION,
        format!("Bearer {token}").parse().unwrap(),
    )
}

fn pathway(name: &str, setting: &str, provider_name: &str) -> Value {
    json!({
        "name": name,
        "care_setting": setting,
        // The providers view shows the id, so it carries the name as well.
        "provider_id": format!("id-{provider_name}"),
        "provider_name": provider_name,
        "pathway_code": format!("AD7-{}", uuid::Uuid::new_v4().simple()),
    })
}

const ALICE: &str = "11111111-1111-1111-1111-111111111111";
const BOB: &str = "22222222-2222-2222-2222-222222222222";

type Header = (axum::http::HeaderName, axum::http::HeaderValue);

/// Turn sign-in on, with the policy of these tests: `dept=outsider` may not
/// read a sensitive-setting pathway, `dept=masked` reads every pathway
/// under a `mask` obligation, `access=admin` may export unmasked. Returns
/// the key id.
fn sign_in_on() -> String {
    let (keys, kid) = keys_and_kid();
    let policy = json!({
        "rules": [
            { "effect": "deny", "actions": ["read"],
              "when": { "dept": ["outsider"], "resource.sensitive_setting": ["true"] } },
            { "effect": "allow", "actions": ["read"],
              "when": { "dept": ["masked"] }, "obligations": ["mask"] },
            { "effect": "allow", "actions": ["destructive"], "when": { "access": ["admin"] } },
            { "effect": "allow", "actions": ["write"], "when": { "access": ["write", "admin"] } }
        ]
    });
    unsafe {
        std::env::set_var("CARE_PATHWAY_REQUIRE_AUTH", "1");
        std::env::set_var("CARE_PATHWAY_PASETO_KEYS", keys.to_string());
        std::env::set_var("CARE_PATHWAY_ABAC_POLICY", policy.to_string());
        std::env::set_var(
            "CARE_PATHWAY_SEARCH_INDEX_PATH",
            std::env::temp_dir().join(format!(
                "care-pathway-payload-reads-index-{}",
                std::process::id()
            )),
        );
        std::env::set_var("CARE_PATHWAY_SEARCH_BOOT_REINDEX", "0");
    }
    kid
}

async fn get(server: &axum_test::TestServer, who: &Header, path: &str) -> axum_test::TestResponse {
    server
        .get(path)
        .add_header(who.0.clone(), who.1.clone())
        .await
}

async fn post(
    server: &axum_test::TestServer,
    who: &Header,
    path: &str,
    body: &Value,
) -> axum_test::TestResponse {
    server
        .post(path)
        .add_header(who.0.clone(), who.1.clone())
        .json(body)
        .await
}

async fn create(server: &axum_test::TestServer, who: &Header, body: &Value) -> String {
    let created = post(server, who, "/api/care-pathways", body).await;
    assert_eq!(created.status_code(), 200, "{}", created.text());
    created.json::<Value>()["pid"].as_str().unwrap().to_string()
}

/// `body` for the condition `code` (ICD-10).
fn for_condition(mut body: Value, code: &str) -> Value {
    body["condition_codes"] = json!([{ "system": "Icd10", "code": code }]);
    body
}

/// The reads that show many pathways, or their history.
const LISTS: [&str; 7] = [
    "/api/care-pathways/insights/directory",
    "/api/care-pathways/insights/variants",
    "/api/care-pathways/insights/providers",
    "/api/care-pathways/insights/coverage",
    "/api/care-pathways/audit/recent",
    "/api/care-pathways/events/recent",
    "/api/care-pathways/merges/recent",
];

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with `cargo test --test payload_reads_authz -- --ignored`"]
async fn every_payload_read_takes_the_record_decision() {
    let kid = sign_in_on();
    request::<App, _, _>(|server, _ctx| async move {
        let tag = uuid::Uuid::new_v4().simple().to_string();
        let writer = auth_header(&mint(&kid, ALICE, &[("access", &["admin"])]));
        let outsider = auth_header(&mint(&kid, BOB, &[("dept", &["outsider"])]));
        let masked = auth_header(&mint(&kid, BOB, &[("dept", &["masked"])]));

        let hidden_provider = format!("HiddenTrust{tag}");
        let open_provider = format!("OpenTrust{tag}");
        let hidden_name = format!("Zephyr crisis {tag}");
        let open_name = format!("Zephyr hip {tag}");
        let hidden = create(
            &server,
            &writer,
            &for_condition(
                pathway(&hidden_name, "MentalHealth", &hidden_provider),
                "F32",
            ),
        )
        .await;
        let open = create(
            &server,
            &writer,
            &for_condition(pathway(&open_name, "Inpatient", &open_provider), "S72"),
        )
        .await;
        // A second provider for each condition: the variants view lists
        // only conditions that have two.
        for (setting, code) in [("MentalHealth", "F32"), ("Inpatient", "S72")] {
            let body = pathway(&format!("Second {code} {tag}"), setting, "Second provider");
            create(&server, &writer, &for_condition(body, code)).await;
        }
        // A merge whose duplicate is sensitive, and one that is not. The
        // duplicates are retired by it, and stay in the audit trail.
        let mut retired = Vec::new();
        for (main, name, setting, provider) in [
            (&hidden, &hidden_name, "MentalHealth", &hidden_provider),
            (&open, &open_name, "Inpatient", &open_provider),
        ] {
            let duplicate = create(
                &server,
                &writer,
                &pathway(&format!("{name} copy"), setting, provider),
            )
            .await;
            let merge = post(
                &server,
                &writer,
                "/api/care-pathways/merge",
                &json!({ "main_pid": main, "duplicate_pid": duplicate }),
            )
            .await;
            assert_eq!(merge.status_code(), 200, "{}", merge.text());
            retired.push(duplicate);
        }

        // Control: the writer, whom no rule restricts, sees both.
        for path in LISTS {
            let text = get(&server, &writer, path).await.text();
            // Coverage names no pathway, only its condition.
            let shown = if path.ends_with("coverage") {
                text.contains("F32")
            } else {
                text.contains(&hidden) || text.contains(&hidden_provider)
            };
            assert!(
                shown,
                "{path} should show the sensitive pathway to the writer: {text}"
            );
        }

        for path in LISTS {
            // Denied: no trace of the pathway, of its provider or its name.
            let response = get(&server, &outsider, path).await;
            assert_eq!(response.status_code(), 200, "{path}");
            let text = response.text();
            for secret in [
                hidden.as_str(),
                &hidden_provider,
                &hidden_name,
                &retired[0],
                "F32",
            ] {
                assert!(!text.contains(secret), "{path} shows {secret}: {text}");
            }
            let shown = if path.ends_with("coverage") {
                text.contains("S72")
            } else {
                text.contains(&open) || text.contains(&open_provider)
            };
            assert!(
                shown,
                "{path} should still show the ordinary pathway: {text}"
            );
            // Masked: neither provider whole.
            let text = get(&server, &masked, path).await.text();
            for secret in [&hidden_provider, &open_provider] {
                assert!(
                    !text.contains(secret.as_str()),
                    "{path} shows {secret}: {text}"
                );
            }
        }

        // By its own id: the audit trail of a denied pathway, or of one
        // merged away, is not found, like that of an unknown one.
        let unknown = uuid::Uuid::new_v4().to_string();
        for pid in [&hidden, &retired[0], &unknown] {
            for path in ["audit", "audit/disclosures"] {
                let response = get(
                    &server,
                    &outsider,
                    &format!("/api/care-pathways/{pid}/{path}"),
                )
                .await;
                assert_eq!(response.status_code(), 404, "{path} of {pid}");
            }
        }
        for pid in [&open, &retired[1]] {
            let trail = get(
                &server,
                &outsider,
                &format!("/api/care-pathways/{pid}/audit"),
            )
            .await;
            assert_eq!(trail.status_code(), 200);
            assert!(trail.text().contains(&open_provider));
            let trail = get(&server, &masked, &format!("/api/care-pathways/{pid}/audit")).await;
            assert_eq!(trail.status_code(), 200);
            assert!(!trail.text().contains(&open_provider));
        }

        // The masked view hides two fields, not the record's existence.
        let view = get(
            &server,
            &outsider,
            &format!("/api/care-pathways/{hidden}/masked"),
        )
        .await;
        assert_eq!(view.status_code(), 403, "{}", view.text());
        let view = get(
            &server,
            &outsider,
            &format!("/api/care-pathways/{open}/masked"),
        )
        .await;
        assert_eq!(view.status_code(), 200);
        assert!(!view.text().contains(&open_provider));
    })
    .await;
}

/// The artifact of a finished native export, read from the local store.
fn artifact(status: &Value) -> String {
    let url = status["download_url"].as_str().expect("download_url");
    std::fs::read_to_string(url.strip_prefix("file://").expect("a local file")).expect("artifact")
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with `cargo test --test payload_reads_authz -- --ignored`"]
async fn an_export_holds_what_its_caller_may_read_and_is_theirs_alone() {
    let kid = sign_in_on();
    request::<App, _, _>(|server, _ctx| async move {
        let tag = uuid::Uuid::new_v4().simple().to_string();
        let writer = auth_header(&mint(&kid, ALICE, &[("access", &["admin"])]));
        let reader = auth_header(&mint(&kid, ALICE, &[("access", &["write"])]));
        // An administrator who may not read the sensitive pathway.
        let outsider = auth_header(&mint(
            &kid,
            ALICE,
            &[("access", &["admin"]), ("dept", &["outsider"])],
        ));
        let bob = auth_header(&mint(&kid, BOB, &[("access", &["admin"])]));
        let provider = format!("RiversideTrust{tag}");
        let hidden_name = format!("Zephyr crisis {tag}");
        let open_name = format!("Zephyr hip {tag}");
        create(
            &server,
            &writer,
            &pathway(&hidden_name, "MentalHealth", &provider),
        )
        .await;
        create(
            &server,
            &writer,
            &pathway(&open_name, "Inpatient", &provider),
        )
        .await;

        // Native, under both profiles: the denied pathway is left out.
        for profile in ["masked", "full"] {
            let accepted = post(
                &server,
                &outsider,
                "/api/care-pathways/export",
                &json!({ "format": "jsonl", "masking_profile": profile }),
            )
            .await;
            assert_eq!(accepted.status_code(), 202, "{}", accepted.text());
            let id = accepted.json::<Value>()["job_id"]
                .as_str()
                .unwrap()
                .to_string();
            let path = format!("/api/care-pathways/export/{id}");
            let status: Value = get(&server, &outsider, &path).await.json();
            assert_eq!(status["status"], "completed", "{status}");
            let text = artifact(&status);
            assert!(text.contains(&open_name), "{profile}: {text}");
            assert!(!text.contains(&hidden_name), "{profile}: {text}");
            assert_eq!(text.contains(&provider), profile == "full");

            // Somebody else's job is not found, and not listed; nor is an
            // unmasked one once its owner may not make one.
            assert_eq!(get(&server, &bob, &path).await.status_code(), 404);
            assert!(
                !get(&server, &bob, "/api/care-pathways/bulk-jobs")
                    .await
                    .text()
                    .contains(&id)
            );
            assert!(
                get(&server, &outsider, "/api/care-pathways/bulk-jobs")
                    .await
                    .text()
                    .contains(&id)
            );
            let expected = if profile == "full" { 404 } else { 200 };
            assert_eq!(get(&server, &reader, &path).await.status_code(), expected);
            // Nor is a native job a FHIR one.
            let fhir = format!("/fhir/$export-status/{id}");
            assert_eq!(get(&server, &outsider, &fhir).await.status_code(), 404);
        }

        // FHIR: refused without the permission to export unmasked.
        let refused = get(&server, &reader, "/fhir/$export").await;
        assert_eq!(refused.status_code(), 403, "{}", refused.text());
        assert_eq!(refused.json::<Value>()["resourceType"], "OperationOutcome");

        let kickoff = get(&server, &outsider, "/fhir/$export").await;
        assert_eq!(kickoff.status_code(), 202, "{}", kickoff.text());
        let location = kickoff.headers()["content-location"]
            .to_str()
            .unwrap()
            .to_string();
        let id = location.rsplit('/').next().unwrap().to_string();
        let output = format!("/fhir/$export-file/{id}/PlanDefinition.ndjson");
        let text = get(&server, &outsider, &output).await.text();
        assert!(text.contains(&open_name), "{text}");
        assert!(!text.contains(&hidden_name), "{text}");

        for other in [&bob, &reader] {
            for path in [&format!("/fhir/$export-status/{id}"), &output] {
                assert_eq!(get(&server, other, path).await.status_code(), 404, "{path}");
            }
            let cancel = server
                .delete(&format!("/fhir/$export-status/{id}"))
                .add_header(other.0.clone(), other.1.clone())
                .await;
            // The guard refuses a DELETE to who may not delete at all.
            assert!([403, 404].contains(&cancel.status_code().as_u16()));
        }
        let still = get(&server, &outsider, &output).await;
        assert_eq!(still.status_code(), 200, "nobody else cancelled it");
    })
    .await;
}
