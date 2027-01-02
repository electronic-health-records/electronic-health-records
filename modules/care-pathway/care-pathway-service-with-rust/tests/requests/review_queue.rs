//! Request-level integration tests for the batch `/deduplicate` scan and
//! the duplicate review queue it (and the bulk-import pipeline) feed
//! (spec `13-tasks.md` CP-T1).
//!
//! These boot the real axa app against the `test` environment config,
//! so they require a reachable PostgreSQL instance and are `#[ignore]`d
//! (family convention; run with `cargo test -- --ignored`).

use axa_test::prelude::*;
use care_pathway_service::app::App;
use serde_json::{Value, json};
use serial_test::serial;

/// Full round trip: scan finds a likely duplicate, the pair is listed
/// pending, deciding it confirms it, a second decision on the same pair
/// is `422` (first-writer-wins), and deciding an unknown id is `404`.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn scan_list_decide_round_trip() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        // A unique name (per test run) so this run's pairwise scan is
        // not muddied by other tests' fixtures sharing the corpus.
        let name = format!(
            "DedupScan {}",
            &uuid::Uuid::new_v4().simple().to_string()[..8]
        );

        let a: Value = request
            .post("/api/care-pathways")
            .json(&json!({"name": name}))
            .await
            .json();
        let b: Value = request
            .post("/api/care-pathways")
            .json(&json!({"name": name}))
            .await
            .json();
        let pid_a = a["pid"].as_str().expect("pid").to_string();
        let pid_b = b["pid"].as_str().expect("pid").to_string();

        // Scan: an identical-name pair is a certain match (score 1.0 via
        // the name component alone, with no other fields to disagree).
        let scan: Value = request
            .post("/api/care-pathways/deduplicate")
            .json(&json!({}))
            .await
            .json();
        assert!(
            scan["pathways_scanned"].as_u64().unwrap() >= 2,
            "scan: {scan:?}"
        );
        let items = scan["review_items"].as_array().expect("review_items");
        let pair = items
            .iter()
            .find(|i| {
                let a_ = i["pathway_id_a"].as_str().unwrap();
                let b_ = i["pathway_id_b"].as_str().unwrap();
                (a_ == pid_a && b_ == pid_b) || (a_ == pid_b && b_ == pid_a)
            })
            .unwrap_or_else(|| panic!("scan must find the seeded pair: {scan:?}"));
        assert_eq!(pair["provenance"], "operator");
        assert_eq!(pair["detection_method"], "batch_deduplication");
        assert_eq!(pair["status"], "pending");
        let item_id = pair["id"].as_str().expect("id").to_string();

        // List: the pair appears under the pending filter.
        let queued: Value = request
            .get("/api/care-pathways/review-queue?status=pending")
            .await
            .json();
        let listed = queued["items"]
            .as_array()
            .expect("items")
            .iter()
            .any(|i| i["id"] == item_id);
        assert!(listed, "queue: {queued:?}");

        // Re-scanning the same corpus upserts the same row rather than
        // duplicating it (normalized-pair upsert, stable id).
        let rescan: Value = request
            .post("/api/care-pathways/deduplicate")
            .json(&json!({}))
            .await
            .json();
        let rescanned_id = rescan["review_items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| {
                let a_ = i["pathway_id_a"].as_str().unwrap();
                let b_ = i["pathway_id_b"].as_str().unwrap();
                (a_ == pid_a && b_ == pid_b) || (a_ == pid_b && b_ == pid_a)
            })
            .expect("re-scan must still find the pair")["id"]
            .as_str()
            .unwrap()
            .to_string();
        assert_eq!(rescanned_id, item_id, "re-scan must upsert, not duplicate");

        // Decide: confirm the pending pair.
        let decide_url = format!("/api/care-pathways/review-queue/{item_id}/decision");
        let decided = request
            .post(&decide_url)
            .json(&json!({"status": "confirmed"}))
            .await;
        assert_eq!(decided.status_code(), 200, "body: {:?}", decided.text());
        let decided_json: Value = decided.json();
        assert_eq!(decided_json["status"], "confirmed");

        // Decide again: first-writer-wins, already-decided is 422.
        let second = request
            .post(&decide_url)
            .json(&json!({"status": "rejected"}))
            .await;
        assert_eq!(second.status_code(), 422, "body: {:?}", second.text());

        // Deciding an unknown id is 404.
        let unknown_url = format!(
            "/api/care-pathways/review-queue/{}/decision",
            uuid::Uuid::new_v4()
        );
        let unknown = request
            .post(&unknown_url)
            .json(&json!({"status": "confirmed"}))
            .await;
        assert_eq!(unknown.status_code(), 404);
    })
    .await;
}

/// An unrelated pair (distinct names, nothing else in common) scores
/// below the matcher's threshold and is never queued.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn unrelated_pathways_are_not_queued() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let suffix = &uuid::Uuid::new_v4().simple().to_string()[..8];
        let a: Value = request
            .post("/api/care-pathways")
            .json(&json!({"name": format!("Unrelated Alpha {suffix}")}))
            .await
            .json();
        let b: Value = request
            .post("/api/care-pathways")
            .json(&json!({"name": format!("Totally Different Zeta {suffix}")}))
            .await
            .json();
        let pid_a = a["pid"].as_str().expect("pid").to_string();
        let pid_b = b["pid"].as_str().expect("pid").to_string();

        let scan: Value = request
            .post("/api/care-pathways/deduplicate")
            .json(&json!({}))
            .await
            .json();
        let items = scan["review_items"].as_array().expect("review_items");
        let found = items.iter().any(|i| {
            let a_ = i["pathway_id_a"].as_str().unwrap();
            let b_ = i["pathway_id_b"].as_str().unwrap();
            (a_ == pid_a && b_ == pid_b) || (a_ == pid_b && b_ == pid_a)
        });
        assert!(!found, "an unrelated pair must not be queued: {scan:?}");
    })
    .await;
}

/// Create two pathways from `a` and `b`, run the batch scan, and return
/// the scan's item for that pair plus the same item as the list returns it.
async fn scan_pair(request: &axa_test::TestServer, a: Value, b: Value) -> (Value, Value) {
    let a: Value = request.post("/api/care-pathways").json(&a).await.json();
    let b: Value = request.post("/api/care-pathways").json(&b).await.json();
    let pid_a = a["pid"].as_str().expect("pid a").to_string();
    let pid_b = b["pid"].as_str().expect("pid b").to_string();
    let is_pair = |i: &&Value| {
        let x = i["pathway_id_a"].as_str().unwrap_or_default();
        let y = i["pathway_id_b"].as_str().unwrap_or_default();
        (x == pid_a && y == pid_b) || (x == pid_b && y == pid_a)
    };
    let scan: Value = request
        .post("/api/care-pathways/deduplicate")
        .json(&json!({}))
        .await
        .json();
    let scanned = scan["review_items"]
        .as_array()
        .expect("review_items")
        .iter()
        .find(is_pair)
        .unwrap_or_else(|| panic!("scan must find the pair: {scan:?}"))
        .clone();
    let listed: Value = request
        .get("/api/care-pathways/review-queue?limit=500")
        .await
        .json();
    let listed = listed["items"]
        .as_array()
        .expect("items")
        .iter()
        .find(is_pair)
        .unwrap_or_else(|| panic!("list must return the pair: {listed:?}"))
        .clone();
    (scanned, listed)
}

/// A unique suffix for this test run's fixtures.
fn suffix() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

/// Two pathways agreeing only on their name score `1.0`, above the
/// auto-merge threshold, but the evidence is only `consistent`: the pair
/// stays `pending`, and the stored evidence comes back from the list
/// (match-evidence.md §4).
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn a_name_only_pair_is_consistent_and_stays_pending() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let name = format!("EvidenceName {}", &suffix()[..8]);
        let (scanned, listed) =
            scan_pair(&request, json!({"name": name}), json!({"name": name})).await;
        assert!(
            scanned["match_score"].as_f64().unwrap() >= 0.95,
            "{scanned:?}"
        );
        assert_eq!(scanned["status"], "pending");
        assert_eq!(scanned["evidence"]["strength"], "consistent");
        assert_eq!(listed["status"], "pending");
        assert_eq!(listed["evidence"]["strength"], "consistent");
        assert_eq!(listed["evidence"], scanned["evidence"]);
    })
    .await;
}

/// A pair sharing a DOI is `proven` and, at score `1.0`, `automerged`. Nothing was merged, so it is still work: the
/// `undecided` filter lists it and a person can decide it, once.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn a_shared_identifier_is_proven_and_automerged() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let s = suffix();
        let doi = format!("10.1000/{s}");
        let a = json!({"name": format!("EvidenceDoi A {s}"),
                       "identifiers": [{"scheme": "Doi", "value": doi}]});
        let b = json!({"name": format!("Unrelated Title {s}"),
                       "identifiers": [{"scheme": "Doi", "value": doi}]});
        let (scanned, listed) = scan_pair(&request, a, b).await;
        assert_eq!(scanned["evidence"]["strength"], "proven", "{scanned:?}");
        assert_eq!(scanned["status"], "automerged");
        assert_eq!(listed["status"], "automerged");
        assert_eq!(listed["evidence"]["strength"], "proven");

        let item_id = scanned["id"].as_str().expect("id").to_string();
        let undecided: Value = request
            .get("/api/care-pathways/review-queue?status=undecided")
            .await
            .json();
        assert!(
            undecided["items"]
                .as_array()
                .expect("items")
                .iter()
                .any(|i| i["id"] == item_id.as_str() && i["status"] == "automerged"),
            "{undecided:?}"
        );
        let decision = format!("/api/care-pathways/review-queue/{item_id}/decision");
        let rejected = request
            .post(&decision)
            .json(&json!({"status": "rejected"}))
            .await;
        assert_eq!(rejected.status_code(), 200, "{}", rejected.text());
        assert_eq!(rejected.json::<Value>()["status"], "rejected");
        // Decided once: the first verdict stands, and it is no longer work.
        let again = request
            .post(&decision)
            .json(&json!({"status": "confirmed"}))
            .await;
        assert_eq!(again.status_code(), 422);
        let after: Value = request
            .get("/api/care-pathways/review-queue?status=undecided")
            .await
            .json();
        assert!(
            !after["items"]
                .as_array()
                .expect("items")
                .iter()
                .any(|i| i["id"] == item_id.as_str()),
            "{after:?}"
        );
    })
    .await;
}

/// A same-named pair with two different DOIs is `contradicted` and stays
/// `pending` at score `1.0`.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn conflicting_identifiers_are_contradicted_and_stay_pending() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let s = suffix();
        let name = format!("EvidenceConflict {}", &s[..8]);
        let a = json!({"name": name,
                       "identifiers": [{"scheme": "Doi", "value": format!("10.1000/a{s}")}]});
        let b = json!({"name": name,
                       "identifiers": [{"scheme": "Doi", "value": format!("10.1000/b{s}")}]});
        let (scanned, listed) = scan_pair(&request, a, b).await;
        assert!(
            scanned["match_score"].as_f64().unwrap() >= 0.95,
            "{scanned:?}"
        );
        assert_eq!(scanned["evidence"]["strength"], "contradicted");
        assert_eq!(
            scanned["evidence"]["contradictions"][0]["field"],
            "identifier:doi"
        );
        assert_eq!(scanned["status"], "pending");
        assert_eq!(listed["status"], "pending");
    })
    .await;
}

/// A pair is work only while both pathways are there (H-003), with sign-in off as with it on.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with: cargo test -- --ignored"]
async fn a_pair_with_a_retired_pathway_is_neither_listed_nor_decided() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let name = format!(
            "DedupGone {}",
            &uuid::Uuid::new_v4().simple().to_string()[..8]
        );
        let mut pids = Vec::new();
        for _ in 0..2 {
            let made: Value = request
                .post("/api/care-pathways")
                .json(&json!({"name": name}))
                .await
                .json();
            pids.push(made["pid"].as_str().expect("pid").to_string());
        }
        let scan: Value = request
            .post("/api/care-pathways/deduplicate")
            .json(&json!({}))
            .await
            .json();
        let item = scan["review_items"]
            .as_array()
            .expect("review_items")
            .iter()
            .find(|i| {
                let pair = [&i["pathway_id_a"], &i["pathway_id_b"]];
                pids.iter().all(|p| pair.iter().any(|v| **v == p.as_str()))
            })
            .unwrap_or_else(|| panic!("scan must find the seeded pair: {scan:?}"))["id"]
            .as_str()
            .expect("id")
            .to_string();
        let gone = request
            .delete(&format!("/api/care-pathways/{}", pids[1]))
            .await;
        assert!(gone.status_code().is_success(), "{}", gone.text());
        let queued: Value = request
            .get("/api/care-pathways/review-queue?status=undecided&limit=500")
            .await
            .json();
        assert!(
            !queued["items"]
                .as_array()
                .expect("items")
                .iter()
                .any(|i| i["id"] == item.as_str()),
            "{queued:?}"
        );
        let decided = request
            .post(&format!("/api/care-pathways/review-queue/{item}/decision"))
            .json(&json!({"status": "confirmed"}))
            .await;
        assert_eq!(decided.status_code(), 404, "{}", decided.text());
    })
    .await;
}
