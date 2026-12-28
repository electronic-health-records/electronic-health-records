//! DB-gated (EH-23), through the real router with login off: every served route is sent awkward characters in its
//! path, query and headers, and nesting and awkward characters in its body. None may answer 500 or end the process.
//! The routes come from the route table and the query names and bodies from the served OpenAPI document, so a route
//! added later is swept without a line here.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main hostile_input_sweep:: -- --ignored --test-threads=1
//! ```

use axum::extract::connect_info::MockConnectInfo;
use axum::http::{HeaderName, HeaderValue};
use electronic_health_record::app::App;
use electronic_health_record::routes;
use serde_json::{Value, json};

/// Two-, three- and four-byte characters, a prefix a date search cuts, the separator of a token search, a NUL, bytes
/// that are not UTF-8, and a long run.
fn awkward_query() -> Vec<String> {
    [
        "%C3%A9%E4%B8%AD%F0%9D%84%9E",
        "g%E4%B8%AD",
        "ge%F0%9D%84%9E",
        "%C3%A9%7C%E4%B8%AD",
        "2026-%C3%A9",
        "%00",
        "%FF%C3",
        "-99999999999999999999",
    ]
    .iter()
    .map(ToString::to_string)
    .chain(std::iter::once("%E4%B8%AD".repeat(200)))
    .collect()
}

/// Query names a FHIR search reads that the document does not list.
pub(crate) const FHIR_NAMES: [&str; 12] = [
    "_id",
    "_count",
    "_cursor",
    "_lastUpdated",
    "identifier",
    "birthdate",
    "family",
    "given",
    "date",
    "patient",
    "code",
    "category",
];

const HEADERS: [&str; 6] = [
    "accepts-version",
    "if-match",
    "idempotency-key",
    "purpose-of-use",
    "x-request-id",
    "accept",
];

fn hostile_bodies(sample: &Value) -> Vec<Vec<u8>> {
    let deep = 100_000;
    let mut nested = "\"é\"".to_string();
    for _ in 0..120 {
        nested = format!("{{\"a\":[{nested}]}}");
    }
    let mut contained = r#"{"resourceType":"Patient"}"#.to_string();
    for _ in 0..63 {
        contained = format!(r#"{{"resourceType":"Patient","contained":[{contained}]}}"#);
    }
    let parameters = format!(
        r#"{{"resourceType":"Parameters","parameter":[{{"name":"resource","resource":{contained}}}]}}"#
    );
    vec![
        "[".repeat(deep).into_bytes(),
        "{\"a\":".repeat(deep).into_bytes(),
        nested.into_bytes(),
        contained.into_bytes(),
        parameters.into_bytes(),
        awkward_strings(sample).to_string().into_bytes(),
        b"{\"a\":\"\xff\xc3\"}".to_vec(),
        "\u{feff}{}".to_string().into_bytes(),
    ]
}

/// The sample with every string replaced by awkward text.
fn awkward_strings(value: &Value) -> Value {
    match value {
        Value::String(_) => json!("é中𝄞\u{301}\u{200f}\u{0}"),
        Value::Array(a) => Value::Array(a.iter().map(awkward_strings).collect()),
        Value::Object(o) => Value::Object(
            o.iter()
                .map(|(k, v)| (k.clone(), awkward_strings(v)))
                .collect(),
        ),
        other => other.clone(),
    }
}

/// The service, called in memory. A sweep sends thousands of requests, and over TCP the two of them used up the
/// machine's local ports ("can't assign requested address").
pub(crate) async fn in_memory() -> axa_test::TestServer {
    let boot = axa_test::boot_test::<App>()
        .await
        .expect("the service boots");
    let router = boot.router.expect("the service has a router");
    let caller = std::net::SocketAddr::from(([127, 0, 0, 1], 40_000));
    axa_test::TestServer::new(router.layer(MockConnectInfo(caller)))
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn no_route_answers_500_to_hostile_input() {
    let doc: Value = serde_json::from_str(include_str!("../openapi.json")).expect("openapi.json");
    let server = crate::hostile_input_sweep::in_memory().await;
    // A patient who exists, so that a patient's own routes get as far as the database with the hostile value.
    let born = crate::birth_dates::unshared();
    let made = server
            .post("/api/patients")
            .json(&json!({ "patient": { "names": [{ "family": "Sweepé", "given": ["中"] }], "birth_date": born } }))
            .await;
    let id = made.json::<Value>()["id"]
        .as_str()
        .unwrap_or_else(|| panic!("a patient: {}", made.text()))
        .to_string();
    let mut statuses = std::collections::BTreeMap::new();
    let (mut sent, mut bad) = (0_u32, Vec::new());
    for (method, template, ..) in routes::TABLE {
        let fill = |value: &str| {
            let mut url = (*template).to_string();
            while let (Some(a), Some(b)) = (url.find('{'), url.find('}')) {
                url.replace_range(a..=b, value);
            }
            url
        };
        let operation = &doc["paths"][template][method.to_lowercase()];
        let mut names: Vec<&str> = operation["parameters"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|p| p["in"] == "query")
            .filter_map(|p| p["name"].as_str())
            .collect();
        if template.starts_with("/fhir/") {
            names.extend(FHIR_NAMES);
        }
        let make = |url: &str| match *method {
            "GET" => server.get(url),
            "POST" => server.post(url),
            "PUT" => server.put(url),
            "PATCH" => server.patch(url),
            _ => server.delete(url),
        };
        let mut requests = Vec::new();
        for value in awkward_query() {
            let all: Vec<String> = names.iter().map(|n| format!("{n}={value}")).collect();
            requests.push((format!("{}?{}", fill(&id), all.join("&")), None, None));
            for name in &names {
                requests.push((format!("{}?{name}={value}", fill(&id)), None, None));
            }
            if template.contains('{') {
                requests.push((fill(&value), None, None));
            }
        }
        for header in HEADERS {
            requests.push((fill(&id), Some(header), None));
        }
        if matches!(*method, "POST" | "PUT" | "PATCH") {
            let schema = &operation["requestBody"]["content"]["application/json"]["schema"];
            let sample = if schema.is_object() {
                crate::database_down_sweep::sample(&doc, schema, 0)
            } else {
                json!({})
            };
            for body in hostile_bodies(&sample) {
                requests.push((fill(&id), None, Some(body)));
            }
        }
        for (url, header, body) in requests {
            let mut request = make(&url);
            if let Some(name) = header {
                request = request.add_header(
                    HeaderName::from_static(name),
                    HeaderValue::from_bytes("é中𝄞".as_bytes()).expect("obs-text"),
                );
            }
            let size = body.as_ref().map(Vec::len);
            if let Some(body) = body {
                request = request.bytes(body.into()).content_type("application/json");
            }
            let status = request.await.status_code().as_u16();
            sent += 1;
            *statuses.entry(status).or_insert(0_u32) += 1;
            if status >= 500 {
                let shown: String = url.chars().take(120).collect();
                bad.push(format!(
                    "{method} {shown} header={header:?} body={size:?}: {status}"
                ));
            }
        }
    }
    bad.sort();
    bad.dedup();
    assert!(
        bad.is_empty(),
        "answered 5xx ({} of {sent}): {:#?}",
        bad.len(),
        bad.iter().take(40).collect::<Vec<_>>()
    );
    println!("{sent} requests: {statuses:?}");
    assert!(sent > 1000, "only {sent} requests");
    // Some of them must have been understood well enough to be answered, or the sweep reaches nothing.
    assert!(statuses.get(&200).is_some_and(|n| *n > 100), "{statuses:?}");
}
