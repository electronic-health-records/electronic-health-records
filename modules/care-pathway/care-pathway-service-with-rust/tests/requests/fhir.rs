//! `GET /fhir/PlanDefinition` search now resolves a text-bearing param
//! (`name` / `identifier`) through the Tantivy index rather than the
//! capped in-memory Postgres scan (CP-T4).
//!
//! Literally exceeding the old `FHIR_SEARCH_SCAN_CAP` (1000 rows) to
//! prove the scan would have missed a hit is impractical here — it would
//! mean creating 1000+ live rows (and indexing them) in one test, which
//! is exactly the kind of cost the family's fast-suite convention avoids
//! elsewhere (see organization-service's identical ORG-T5 test for the
//! same reasoning). The claim this test pins instead: retrieval no
//! longer depends on `PathwayModel::list`'s recency ordering at all —
//! the target pathway is created **first** (so it has the lowest/oldest
//! id, the position a newest-first list scan would reach last) and is
//! still found ahead of several newer distractors.

use axa_test::prelude::*;
use care_pathway_service::app::App;
use serde_json::{Value, json};
use serial_test::serial;

/// Every `Bundle.entry[].resource.id` in a searchset response.
fn entry_ids(bundle: &Value) -> Vec<&str> {
    bundle["entry"]
        .as_array()
        .expect("entry array")
        .iter()
        .map(|e| e["resource"]["id"].as_str().expect("id"))
        .collect()
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn fhir_search_by_name_resolves_through_the_index() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        // The target is created FIRST — the oldest, lowest-id row, the
        // position `PathwayModel::list`'s `ORDER BY id DESC` scan
        // reaches last, not first.
        let target: Value = request
            .post("/api/care-pathways")
            .json(&json!({ "name": "Zephyrine Neuro-Rehabilitation Pathway" }))
            .await
            .json();
        let target_pid = target["pid"].as_str().expect("pid").to_string();

        // Several newer distractors, none sharing the target's name.
        for i in 0..5 {
            let created = request
                .post("/api/care-pathways")
                .json(&json!({ "name": format!("Distractor Pathway {i}") }))
                .await;
            assert_eq!(created.status_code(), 200, "distractor {i} should create");
        }

        // `name=` resolves via the index and finds the (oldest) target.
        let bundle: Value = request
            .get("/fhir/PlanDefinition?name=Zephyrine")
            .await
            .json();
        assert_eq!(bundle["resourceType"], "Bundle");
        assert_eq!(bundle["type"], "searchset");
        assert!(
            entry_ids(&bundle).contains(&target_pid.as_str()),
            "name search should find the target pathway, got {bundle}"
        );
    })
    .await;
}

/// AD-53: the same update instant is used for a scan, an id lookup and an index hit.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn fhir_search_applies_last_updated_before_counting() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let mut ids = Vec::new();
        for (name, date) in [
            ("Zephyrine Alpha", "2024-02-29"),
            ("Zephyrine Beta", "2024-03-01"),
        ] {
            let row: Value = request
                .post("/api/care-pathways")
                .json(&json!({"name": name}))
                .await
                .json();
            let id = row["pid"].as_str().unwrap().to_owned();
            sqlx::query(
                "UPDATE care_pathways SET updated_at = $1::timestamptz WHERE pid = $2::uuid",
            )
            .bind(format!("{date}T00:00:00Z"))
            .bind(&id)
            .execute(&ctx.db)
            .await
            .unwrap();
            ids.push(id);
        }
        let get = async |query: &str| -> Value {
            let response = request.get(&format!("/fhir/PlanDefinition?{query}")).await;
            assert_eq!(response.status_code(), 200, "{}", response.text());
            response.json()
        };
        let feb = get("_lastUpdated=2024-02&_count=1").await;
        assert_eq!(entry_ids(&feb), vec![ids[0].as_str()]);
        assert_eq!(feb["total"], 1);
        let march = get("name=Zephyrine&_lastUpdated=ge2024-03-01&_lastUpdated=lt2024-04").await;
        assert_eq!(entry_ids(&march), vec![ids[1].as_str()]);
        assert_eq!(march["total"], 1);
        let empty = get("_lastUpdated=ge2024-03-01&_lastUpdated=lt2024-03-01").await;
        assert_eq!(empty["total"], 0);
        let stale = get(&format!("_id={}&_lastUpdated=gt2024-02-29", ids[0])).await;
        assert_eq!(stale["total"], 0);
        let same = get(&format!(
            "_id={}&_lastUpdated=2024-02-29T01:00:00%2B01:00",
            ids[0]
        ))
        .await;
        assert_eq!(same["total"], 1);
        for invalid in [
            "_lastUpdated=",
            "_lastUpdated=2023-02-29",
            "_lastUpdated=ap2024",
            "_lastUpdated=ge2024&_lastUpdated=bad",
            "_count=bad",
            "_id=first&_id=second",
        ] {
            let response = request
                .get(&format!("/fhir/PlanDefinition?{invalid}"))
                .await;
            assert_eq!(response.status_code(), 400);
            assert_eq!(response.json::<Value>()["resourceType"], "OperationOutcome");
        }
    })
    .await;
}

/// A request with no text-bearing param (bare `_id`) is looked up by the id.
/// `meta.lastUpdated` moves with a change to a pathway, so a system that asks
/// for what changed since a time receives the correction. It was the creation
/// time for good.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn an_edit_moves_last_updated() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let created: Value = request
            .post("/api/care-pathways")
            .json(&json!({ "name": "Zephyrine Before Correction" }))
            .await
            .json();
        let pid = created["pid"].as_str().expect("pid").to_string();
        let last_updated = async || {
            let resource: Value = request
                .get(&format!("/fhir/PlanDefinition/{pid}"))
                .await
                .json();
            resource["meta"]["lastUpdated"]
                .as_str()
                .expect("lastUpdated")
                .to_string()
        };
        let save = async |name: &str| {
            let saved = request
                .put(&format!("/api/care-pathways/{pid}"))
                .json(&json!({ "name": name }))
                .await;
            assert_eq!(saved.status_code(), 200);
        };
        let at = |text: &str| text.parse::<jiff::Timestamp>().expect("a time");

        let first = last_updated().await;
        save("Zephyrine After Correction").await;
        let second = last_updated().await;
        assert!(at(&second) > at(&first), "{first} then {second}");

        let changed: Value = request
            .get(&format!(
                "/fhir/PlanDefinition?_id={pid}&_lastUpdated=gt{}",
                first.replace('+', "%2B")
            ))
            .await
            .json();
        assert_eq!(entry_ids(&changed), [pid.as_str()]);

        // Nothing changed: not by saving the same again, nor by a rewrite of
        // the integrity tag, which is all a re-sign does.
        save("Zephyrine After Correction").await;
        assert_eq!(last_updated().await, second);
        sqlx::query("UPDATE care_pathways SET content_mac = 'resigned' WHERE pid = $1::uuid")
            .bind(&pid)
            .execute(&ctx.db)
            .await
            .expect("statement runs");
        assert_eq!(last_updated().await, second);
    })
    .await;
}

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn fhir_search_by_id_alone_still_works() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let created: Value = request
            .post("/api/care-pathways")
            .json(&json!({ "name": "Solo Id Search Pathway" }))
            .await
            .json();
        let pid = created["pid"].as_str().expect("pid").to_string();

        let bundle: Value = request
            .get(&format!("/fhir/PlanDefinition?_id={pid}"))
            .await
            .json();
        assert_eq!(
            entry_ids(&bundle),
            vec![pid.as_str()],
            "a bare _id search finds the pathway"
        );
    })
    .await;
}

/// A `PlanDefinition` create → read → update → delete round trip, and the
/// `OperationOutcome` each malformed or unknown request gets. Search,
/// `$validate`, `$export` and SMART discovery are covered elsewhere.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL; run with: cargo test -- --ignored"]
async fn fhir_plan_definition_crud_and_errors() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let json_of = |text: String| serde_json::from_str::<Value>(&text).unwrap();
        let plan = |title: &str| json!({ "resourceType": "PlanDefinition", "status": "active", "title": title });

        let meta = json_of(request.get("/fhir/metadata").await.text());
        assert_eq!(meta["resourceType"], "CapabilityStatement");
        assert!(meta.to_string().contains("PlanDefinition"));

        let created = request.post("/fhir/PlanDefinition").json(&plan("Roundtrip pathway")).await;
        assert_eq!(created.status_code(), 201, "{}", created.text());
        let id = json_of(created.text())["id"].as_str().unwrap().to_string();

        let read = request.get(&format!("/fhir/PlanDefinition/{id}")).await;
        assert_eq!(read.status_code(), 200, "{}", read.text());
        assert_eq!(json_of(read.text())["title"], "Roundtrip pathway");

        let mut changed = plan("Renamed pathway");
        changed["id"] = json!(id);
        let updated = request.put(&format!("/fhir/PlanDefinition/{id}")).json(&changed).await;
        assert_eq!(updated.status_code(), 200, "{}", updated.text());
        assert_eq!(json_of(updated.text())["title"], "Renamed pathway");

        let deleted = request.delete(&format!("/fhir/PlanDefinition/{id}")).await;
        assert!(deleted.status_code().is_success(), "{}", deleted.text());
        let gone = request.get(&format!("/fhir/PlanDefinition/{id}")).await;
        assert_eq!(gone.status_code(), 404);
        assert_eq!(json_of(gone.text())["resourceType"], "OperationOutcome");

        for put in [false, true] {
            let uri = if put { format!("/fhir/PlanDefinition/{id}") } else { "/fhir/PlanDefinition".to_string() };
            let builder = if put { request.put(&uri) } else { request.post(&uri) };
            let bad = builder.bytes("not json".into()).content_type("application/fhir+json").await;
            assert_eq!(bad.status_code(), 400, "{}", bad.text());
            assert_eq!(json_of(bad.text())["resourceType"], "OperationOutcome");
        }
        let untitled = request
            .post("/fhir/PlanDefinition")
            .json(&json!({ "resourceType": "PlanDefinition", "status": "active" }))
            .await;
        assert!(untitled.status_code().is_client_error(), "{}", untitled.text());
        assert_eq!(json_of(untitled.text())["resourceType"], "OperationOutcome");
        let long = request.post("/fhir/PlanDefinition").json(&plan(&"x".repeat(5000))).await;
        assert_eq!(long.status_code(), 422, "the native validation applies: {}", long.text());

        let missing = uuid::Uuid::new_v4();
        assert_eq!(request.get(&format!("/fhir/PlanDefinition/{missing}")).await.status_code(), 404);
        let r = request.put(&format!("/fhir/PlanDefinition/{missing}")).json(&plan("Nobody")).await;
        assert_eq!(r.status_code(), 404, "{}", r.text());
        assert_eq!(request.delete(&format!("/fhir/PlanDefinition/{missing}")).await.status_code(), 404);
    })
    .await;
}

/// AD-47: only the newest 1,000 pathways were looked at, so an older one was not found by its id, was counted as absent by
/// the registry's own views, and `total` was the number in the answer.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn a_pathway_older_than_a_thousand_others_is_found_and_counted() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let old: Value = request
            .post("/api/care-pathways")
            .json(&json!({ "name": "The oldest", "care_setting": "PrimaryCare",
                "condition_codes": [{ "system": "Icd10", "code": "Z99" }] }))
            .await
            .json();
        let pid = old["pid"].as_str().expect("pid").to_string();
        sqlx::query(
            "INSERT INTO care_pathways (pid, name, data)
             SELECT gen_random_uuid(), 'Newer ' || n, jsonb_set(data, '{name}', to_jsonb('Newer ' || n))
                    || '{\"care_setting\": \"Community\"}'
             FROM care_pathways, generate_series(1, 1001) AS n WHERE pid = $1::uuid",
        )
        .bind(&pid)
        .execute(&ctx.db)
        .await
        .unwrap();
        let get = async |path: &str| -> Value { request.get(path).await.json() };

        let by_id = get(&format!("/fhir/PlanDefinition?_id={pid}")).await;
        assert_eq!(entry_ids(&by_id), vec![pid.as_str()]);
        assert_eq!(by_id["total"], 1);
        // More match than the page holds: no total is said, rather than a wrong one.
        let page = get("/fhir/PlanDefinition?_count=2").await;
        assert_eq!(entry_ids(&page).len(), 2);
        assert_eq!(page.get("total"), None, "{page}");
        // Nothing matches, and the whole registry was looked at.
        let none = get("/fhir/PlanDefinition?status=retired").await;
        assert_eq!(none["total"], 0);
        assert_eq!(get("/fhir/PlanDefinition?_id=not-an-id").await["total"], 0);

        let directory = get("/api/care-pathways/insights/directory").await;
        assert_eq!(directory["total"], 1002);
        let coverage = get("/api/care-pathways/insights/coverage").await;
        assert!(
            !coverage["gaps"].as_array().unwrap().iter().any(|g| g["rule"] == "no_primary_care_pathway"),
            "the oldest pathway is in primary care: {}", coverage["gaps"]
        );
    })
    .await;
}
