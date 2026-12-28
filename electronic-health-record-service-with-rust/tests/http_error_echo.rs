//! DB-gated (EH-22), through the real router with login off: a marker is put in turn into each query value, path
//! segment, header and body value of every served route, and no refusal may repeat it. A refusal names what was wrong
//! by its field or position, never by what was sent, which may be a patient's name or number.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main http_error_echo:: -- --ignored --test-threads=1
//! ```

use axum::http::{HeaderName, HeaderValue};
use electronic_health_record::routes;
use serde_json::{Value, json};

const MARK: &str = "zqxmarker7";

const HEADERS: [&str; 6] = [
    "accepts-version",
    "if-match",
    "idempotency-key",
    "purpose-of-use",
    "content-type",
    "accept",
];

/// Every copy of `body` with one value replaced by a marker: as a string, and as the start of a date and of a number,
/// which pass a first check and fail a later one.
fn marked(body: &Value) -> Vec<Value> {
    let marks = [
        json!(MARK),
        json!(format!("2026-01-01{MARK}")),
        json!(format!("1{MARK}")),
    ];
    match body {
        Value::Object(map) => map
            .iter()
            .flat_map(|(key, value)| {
                marked(value).into_iter().map(move |changed| {
                    let mut copy = map.clone();
                    copy.insert(key.clone(), changed);
                    Value::Object(copy)
                })
            })
            .chain(marks.iter().cloned())
            .collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .flat_map(|(i, value)| {
                marked(value).into_iter().map(move |changed| {
                    let mut copy = items.clone();
                    if let Some(slot) = copy.get_mut(i) {
                        *slot = changed;
                    }
                    Value::Array(copy)
                })
            })
            .chain(marks.iter().cloned())
            .collect(),
        _ => marks.to_vec(),
    }
}

/// Every property a schema names, filled in, so that each is there to be marked.
fn full(doc: &Value, schema: &Value, depth: usize) -> Value {
    if let Some(r) = schema.get("$ref").and_then(Value::as_str) {
        let name = r.rsplit('/').next().unwrap_or("");
        return full(doc, &doc["components"]["schemas"][name], depth);
    }
    match schema.get("properties").and_then(Value::as_object) {
        Some(properties) if depth < 5 => properties
            .iter()
            .map(|(name, p)| {
                let value = match p.get("items") {
                    Some(items) => json!([full(doc, items, depth + 1)]),
                    None => full(doc, p, depth + 1),
                };
                (name.clone(), value)
            })
            .collect::<serde_json::Map<_, _>>()
            .into(),
        _ => crate::database_down_sweep::sample(doc, schema, depth),
    }
}

/// The strings of an answer that hold the marker.
fn repeating(answer: &Value, said: &mut Vec<String>) {
    match answer {
        Value::String(s) if s.contains(MARK) => said.push(s.chars().take(200).collect()),
        Value::Array(a) => a.iter().for_each(|v| repeating(v, said)),
        Value::Object(o) => o.values().for_each(|v| repeating(v, said)),
        _ => {}
    }
}

fn fhir_patient() -> Value {
    json!({
        "resourceType": "Patient",
        "id": "x", "active": true, "gender": "female", "birthDate": "1980-01-01",
        "name": [{ "use": "official", "family": "F", "given": ["G"], "period": { "start": "2000" } }],
        "identifier": [{ "use": "official", "system": "urn:x", "value": "1", "type": { "coding": [{ "system": "urn:x", "code": "c" }] } }],
        "telecom": [{ "system": "phone", "value": "1", "use": "home" }],
        "address": [{ "use": "home", "line": ["l"], "city": "c", "postalCode": "p", "country": "c" }],
        "deceasedBoolean": false, "multipleBirthInteger": 1,
        "maritalStatus": { "coding": [{ "system": "urn:x", "code": "M" }] },
        "meta": { "versionId": "1", "tag": [{ "system": "urn:x", "code": "c" }] }
    })
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn no_refusal_repeats_what_was_sent() {
    let doc: Value = serde_json::from_str(include_str!("../openapi.json")).expect("openapi.json");
    let server = crate::hostile_input_sweep::in_memory().await;
    let born = crate::birth_dates::unshared();
    let made = server
            .post("/api/patients")
            .json(&json!({ "patient": { "names": [{ "family": "Echo", "given": ["Test"] }], "birth_date": born } }))
            .await;
    let id = made.json::<Value>()["id"]
        .as_str()
        .unwrap_or_else(|| panic!("a patient: {}", made.text()))
        .to_string();
    let (mut sent, mut refused) = (0_u32, 0_u32);
    let mut echoed = std::collections::BTreeSet::new();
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
            names.extend(crate::hostile_input_sweep::FHIR_NAMES);
        }
        // (kind, url, header, body)
        let mut requests = Vec::new();
        for value in [
            MARK.to_string(),
            format!("2026-01-01{MARK}"),
            format!("ge{MARK}"),
            format!("urn:x%7C{MARK}"),
        ] {
            for name in &names {
                requests.push((
                    format!("query {name}"),
                    format!("{}?{name}={value}", fill(&id)),
                    None,
                    None,
                ));
            }
            if template.contains('{') {
                requests.push(("path".to_string(), fill(&value), None, None));
            }
        }
        for header in HEADERS {
            requests.push((
                format!("header {header}"),
                fill(&id),
                Some((header, MARK)),
                None,
            ));
        }
        // A FHIR release named in a media type is read, not only compared.
        requests.push((
            "header accept fhirVersion".to_string(),
            fill(&id),
            Some(("accept", "application/fhir+json; fhirVersion=zqxmarker7")),
            None,
        ));
        if matches!(*method, "POST" | "PUT" | "PATCH") {
            let schema = &operation["requestBody"]["content"]["application/json"]["schema"];
            let mut samples = Vec::new();
            if schema.is_object() {
                samples.push(full(&doc, schema, 0));
                samples.push(crate::database_down_sweep::sample(&doc, schema, 0));
            }
            if template.starts_with("/fhir/") {
                samples.push(fhir_patient());
                samples.push(json!({ "resourceType": "Parameters", "parameter": [
                        { "name": "resource", "resource": fhir_patient() },
                        { "name": "count", "valueInteger": 1 },
                        { "name": "onlyCertainMatches", "valueBoolean": true }] }));
            }
            for sample in samples {
                for body in marked(&sample) {
                    requests.push(("body".to_string(), fill(&id), None, Some(body)));
                }
            }
        }
        for (kind, url, header, body) in requests {
            let mut request = match *method {
                "GET" => server.get(&url),
                "POST" => server.post(&url),
                "PUT" => server.put(&url),
                "PATCH" => server.patch(&url),
                _ => server.delete(&url),
            };
            if let Some((name, value)) = header {
                request = request.add_header(
                    HeaderName::from_static(name),
                    HeaderValue::from_static(value),
                );
            }
            if let Some(body) = &body {
                request = request.json(body);
            }
            let response = request.await;
            sent += 1;
            let status = response.status_code().as_u16();
            if status < 400 {
                continue;
            }
            refused += 1;
            let text = response.text();
            if text.contains(MARK) {
                let mut said = Vec::new();
                match serde_json::from_str::<Value>(&text) {
                    Ok(answer) => repeating(&answer, &mut said),
                    Err(_) => said.push(text.chars().take(200).collect()),
                }
                for sentence in said {
                    echoed.insert(format!("{method} {template} [{kind}] {status}: {sentence}"));
                }
            }
        }
    }
    println!("{sent} requests, {refused} refused");
    assert!(refused > 1000, "only {refused} refusals of {sent}");
    assert!(
        echoed.is_empty(),
        "{} refusals repeat what was sent: {echoed:#?}",
        echoed.len()
    );
}
