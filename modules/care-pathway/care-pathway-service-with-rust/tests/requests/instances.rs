//! The instance-layer round-trip: enrol on a template, the lifecycle
//! (hold / close / review cadence / urgency escalation), steps, care
//! team, and the derived caseload / overdue-reviews / cohort /
//! care-team-load views.

use axa_test::prelude::*;
use care_pathway_service::app::App;
use serde_json::{Value, json};
use serial_test::serial;
use uuid::Uuid;

#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with `cargo test -- --ignored`"]
#[allow(clippy::too_many_lines)] // one seeded pathway, the whole instance surface
async fn instance_layer_round_trip() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        // A chronic-condition template (PrimaryCare).
        let template: Value = request
            .post("/api/care-pathways")
            .json(&json!({
                "name": "Type 2 diabetes management",
                "care_setting": "PrimaryCare",
                "condition_codes": [{"system": "Icd10", "code": "E11"}],
            }))
            .await
            .json();
        let pathway = template["pid"].as_str().unwrap().to_string();
        let subject = format!("person:{}", uuid::Uuid::new_v4());
        let worker = format!("worker:{}", uuid::Uuid::new_v4());

        // ── Enrol (bad subject refused, then valid with two steps).
        assert_eq!(
            request
                .post(&format!("/api/care-pathways/{pathway}/instances"))
                .json(&json!({ "subject_ref": "nobody" }))
                .await
                .status_code(),
            422,
            "subject must be a person URN"
        );
        let instance: Value = request
            .post(&format!("/api/care-pathways/{pathway}/instances"))
            .json(&json!({
                "subject_ref": subject,
                "next_review_on": "2020-01-01",
                "steps": ["HbA1c test", "Foot check"],
            }))
            .await
            .json();
        let i_pid = instance["pid"].as_str().unwrap().to_string();
        assert_eq!(instance["status"], "active");
        assert_eq!(instance["urgency"], "routine");

        // ── Steps: fetch, complete one.
        let detail: Value = request.get(&format!("/api/instances/{i_pid}")).await.json();
        assert_eq!(detail["steps"].as_array().unwrap().len(), 2);
        let step_pid = detail["steps"][0]["pid"].as_str().unwrap().to_string();
        let done: Value = request
            .post(&format!("/api/instances/{i_pid}/steps/{step_pid}/complete"))
            .await
            .json();
        assert_eq!(done["done"], true);
        assert!(done["done_on"].is_string());

        // ── Care team: add a GP; duplicate role refused.
        request
            .post(&format!("/api/instances/{i_pid}/team"))
            .json(&json!({ "member_ref": worker, "role": "gp" }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post(&format!("/api/instances/{i_pid}/team"))
                .json(&json!({ "member_ref": worker, "role": "gp" }))
                .await
                .status_code(),
            422,
            "duplicate (member, role) refused"
        );

        // ── Urgency escalation records an escalation event.
        request
            .post(&format!("/api/instances/{i_pid}/urgency"))
            .json(&json!({ "to": "urgent", "note": "hypo episode" }))
            .await
            .assert_status_ok();

        // ── Overdue reviews: next_review_on is 2020 ⇒ overdue.
        let overdue: Value = request.get("/api/instances/overdue-reviews").await.json();
        assert!(
            overdue["overdue"]
                .as_array()
                .unwrap()
                .iter()
                .any(|o| o["pid"] == json!(i_pid))
        );

        // ── Record a review ⇒ reschedules, drops off overdue.
        request
            .post(&format!("/api/instances/{i_pid}/review"))
            .json(&json!({ "next_review_on": "2099-01-01", "note": "stable" }))
            .await
            .assert_status_ok();
        let overdue: Value = request.get("/api/instances/overdue-reviews").await.json();
        assert!(
            !overdue["overdue"]
                .as_array()
                .unwrap()
                .iter()
                .any(|o| o["pid"] == json!(i_pid)),
            "no longer overdue"
        );

        // ── Caseload: one open, urgent, in PrimaryCare.
        let caseload: Value = request.get("/api/instances/caseload").await.json();
        assert_eq!(caseload["open"], 1);
        assert_eq!(caseload["by_setting"]["PrimaryCare"], 1);
        assert_eq!(caseload["by_urgency"]["urgent"], 1);
        assert_eq!(caseload["urgent_or_emergency"], 1);

        // ── Cohort on the pathway.
        let cohort: Value = request
            .get(&format!("/api/care-pathways/{pathway}/cohort"))
            .await
            .json();
        assert_eq!(cohort["instances"], 1);
        assert_eq!(cohort["by_status"]["active"], 1);
        assert_eq!(cohort["step_completion"]["done"], 1);
        assert_eq!(cohort["step_completion"]["total"], 2);

        // ── Care-team load: the GP carries one open instance.
        let load: Value = request.get("/api/instances/care-team-load").await.json();
        let member = load["members"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["member_ref"] == json!(worker))
            .expect("gp row")
            .clone();
        assert_eq!(member["open_instances"], 1);

        // ── Measures: numeric HbA1c reading, then a second lower.
        assert_eq!(
            request
                .post(&format!("/api/instances/{i_pid}/measures"))
                .json(&json!({ "name": "HbA1c" }))
                .await
                .status_code(),
            422,
            "a value is required"
        );
        request
            .post(&format!("/api/instances/{i_pid}/measures"))
            .json(
                &json!({ "name": "HbA1c", "value_numeric": 64.0, "unit": "mmol/mol",
                            "recorded_on": "2026-06-01" }),
            )
            .await
            .assert_status_ok();
        request
            .post(&format!("/api/instances/{i_pid}/measures"))
            .json(
                &json!({ "name": "HbA1c", "value_numeric": 52.0, "unit": "mmol/mol",
                            "recorded_on": "2026-07-01" }),
            )
            .await
            .assert_status_ok();
        let detail: Value = request.get(&format!("/api/instances/{i_pid}")).await.json();
        assert_eq!(detail["measures"].as_array().unwrap().len(), 2);

        // ── Lifecycle: hold → active → complete; then no review.
        request
            .post(&format!("/api/instances/{i_pid}/status"))
            .json(&json!({ "to": "on_hold" }))
            .await
            .assert_status_ok();
        assert_eq!(
            request
                .post(&format!("/api/instances/{i_pid}/status"))
                .json(&json!({ "to": "on_hold" }))
                .await
                .status_code(),
            422,
            "no self-loop"
        );
        // A bogus outcome is refused; a valid one is recorded at close.
        assert_eq!(
            request
                .post(&format!("/api/instances/{i_pid}/status"))
                .json(&json!({ "to": "completed", "outcome": "vibes" }))
                .await
                .status_code(),
            422,
            "unknown outcome refused"
        );
        let closed: Value = request
            .post(&format!("/api/instances/{i_pid}/status"))
            .json(&json!({ "to": "completed", "reason": "target met", "outcome": "improved" }))
            .await
            .json();
        assert!(closed["closed_on"].is_string());
        assert_eq!(closed["outcome"], "improved");
        assert_eq!(
            request
                .post(&format!("/api/instances/{i_pid}/status"))
                .json(&json!({ "to": "active" }))
                .await
                .status_code(),
            422,
            "completed is terminal"
        );
        assert_eq!(
            request
                .post(&format!("/api/instances/{i_pid}/review"))
                .json(&json!({ "next_review_on": "2099-06-01" }))
                .await
                .status_code(),
            422,
            "a closed instance is not reviewed"
        );
        // Caseload now empty.
        let caseload: Value = request.get("/api/instances/caseload").await.json();
        assert_eq!(caseload["open"], 0);

        // ── Outcomes: one closed instance, outcome improved; the
        // latest HbA1c (52) is the measure average.
        let outcomes: Value = request
            .get(&format!("/api/care-pathways/{pathway}/outcomes"))
            .await
            .json();
        assert_eq!(outcomes["closed_instances"], 1);
        assert_eq!(outcomes["outcome_distribution"]["improved"], 1);
        let hba1c = outcomes["measure_summary"]
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["name"] == "HbA1c")
            .expect("HbA1c summary")
            .clone();
        assert_eq!(hba1c["instances_with_measure"], 1);
        assert!((hba1c["latest_value_average"].as_f64().unwrap() - 52.0).abs() < 1e-9);
    })
    .await;
}

/// Catalogued instruments (spec §13 T-15b): a measure naming one is a
/// range-checked total score with a derived `screen_positive`; a
/// free-named measure round-trips exactly as before; and the catalogue is
/// served as reference data.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with `cargo test -- --ignored`"]
async fn instrument_measures_are_range_checked_and_screened() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let template: Value = request
            .post("/api/care-pathways")
            .json(&json!({ "name": "Critical care recovery", "care_setting": "Inpatient" }))
            .await
            .json();
        let pathway = template["pid"].as_str().unwrap().to_string();
        let instance: Value = request
            .post(&format!("/api/care-pathways/{pathway}/instances"))
            .json(&json!({ "subject_ref": format!("person:{}", uuid::Uuid::new_v4()) }))
            .await
            .json();
        let i_pid = instance["pid"].as_str().unwrap().to_string();
        let url = format!("/api/instances/{i_pid}/measures");

        // IPAT at the threshold is a positive screen; the name defaults.
        let at: Value = request
            .post(&url)
            .json(&json!({ "instrument": "ipat", "value_numeric": 7 }))
            .await
            .json();
        assert_eq!(at["instrument"], "ipat", "{at}");
        assert_eq!(at["screen_positive"], true);
        assert!(at["name"].as_str().unwrap().contains("IPAT"), "{at}");

        // One below it is not.
        let below: Value = request
            .post(&url)
            .json(&json!({ "instrument": "ipat", "value_numeric": 6 }))
            .await
            .json();
        assert_eq!(below["screen_positive"], false);

        // An instrument with no defended threshold derives nothing.
        let ies: Value = request
            .post(&url)
            .json(&json!({ "instrument": "ies_r", "value_numeric": 80 }))
            .await
            .json();
        assert!(ies["screen_positive"].is_null(), "{ies}");

        // Refusals: out of range, no score, unknown instrument.
        for bad in [
            json!({ "instrument": "ipat", "value_numeric": 21 }),
            json!({ "instrument": "ipat", "value_numeric": -1 }),
            json!({ "instrument": "ipat", "value_text": "seven" }),
            json!({ "instrument": "no_such", "value_numeric": 1 }),
        ] {
            assert_eq!(
                request.post(&url).json(&bad).await.status_code(),
                422,
                "{bad}"
            );
        }

        // A free-named measure is untouched: no instrument, no screen.
        let free: Value = request
            .post(&url)
            .json(&json!({ "name": "nihss", "value_numeric": 4 }))
            .await
            .json();
        assert!(free["instrument"].is_null());
        assert!(free["screen_positive"].is_null());
        assert_eq!(
            request
                .post(&url)
                .json(&json!({ "name": " ", "value_numeric": 1 }))
                .await
                .status_code(),
            422,
            "a blank name with no instrument is still refused"
        );

        // The detail read carries the derived flag for each stored row.
        let detail: Value = request.get(&format!("/api/instances/{i_pid}")).await.json();
        let measures = detail["measures"].as_array().unwrap();
        assert_eq!(measures.len(), 4);
        let positives = measures
            .iter()
            .filter(|m| m["screen_positive"] == true)
            .count();
        assert_eq!(
            positives, 1,
            "only the IPAT 7 is a positive screen: {measures:?}"
        );

        // The catalogue is reference data, with a licence note on each.
        let catalogue: Value = request.get("/api/instances/instruments").await.json();
        let list = catalogue["instruments"].as_array().unwrap();
        assert!(list.iter().any(|i| i["id"] == "ipat"));
        assert!(
            list.iter()
                .all(|i| !i["licence_note"].as_str().unwrap_or("").is_empty())
        );
    })
    .await;
}

/// Screening reach (spec §13 T-15c): an unscreened instance is in the
/// denominator, and one small cell withholds reach and positive share
/// together.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with `cargo test -- --ignored`"]
async fn screening_reach_counts_the_unscreened_and_withholds_a_small_cell() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        // Enrol `total` people on a fresh pathway; the first `scored.len()`
        // get an IPAT score each.
        async fn cohort(
            request: &axa_test::TestServer,
            name: &str,
            total: usize,
            scored: &[u32],
        ) -> String {
            let template: Value = request
                .post("/api/care-pathways")
                .json(&json!({ "name": name, "care_setting": "Inpatient" }))
                .await
                .json();
            let pathway = template["pid"].as_str().unwrap().to_string();
            for n in 0..total {
                let instance: Value = request
                    .post(&format!("/api/care-pathways/{pathway}/instances"))
                    .json(&json!({ "subject_ref": format!("person:{}", uuid::Uuid::new_v4()) }))
                    .await
                    .json();
                if let Some(score) = scored.get(n) {
                    let pid = instance["pid"].as_str().unwrap();
                    let r = request
                        .post(&format!("/api/instances/{pid}/measures"))
                        .json(&json!({ "instrument": "ipat", "value_numeric": score }))
                        .await;
                    assert_eq!(r.status_code(), 200, "{}", r.text());
                }
            }
            pathway
        }

        // 20 enrolled; 12 screened (6 at the threshold, 6 below); 8 not.
        let scores: Vec<u32> = (0..12).map(|n| if n < 6 { 7 } else { 3 }).collect();
        let big = cohort(&request, "Screened widely", 20, &scores).await;
        let shown: Value = request
            .get(&format!(
                "/api/care-pathways/{big}/screening?instrument=ipat"
            ))
            .await
            .json();
        let figures = &shown["figures"];
        assert_eq!(figures["withheld"], false, "{shown}");
        assert_eq!(figures["denominator"]["enrolled"], 20, "{shown}");
        assert_eq!(figures["reach"]["screened"], 12);
        assert_eq!(
            figures["reach"]["unscreened"], 8,
            "the unscreened are counted"
        );
        assert_eq!(figures["positive"]["of_screened"], 12);
        assert_eq!(figures["positive"]["count"], 6);
        assert_eq!(shown["anchor"], "clock_start");
        assert!(shown["attrition"].is_array());

        // 8 enrolled, 1 screened: a small cell, so everything is withheld.
        let small = cohort(&request, "Screened barely", 8, &[9]).await;
        let held: Value = request
            .get(&format!(
                "/api/care-pathways/{small}/screening?instrument=ipat"
            ))
            .await
            .json();
        assert_eq!(held["figures"]["withheld"], true, "{held}");
        assert!(held["figures"].get("reach").is_none(), "{held}");
        assert!(held["figures"].get("positive").is_none(), "{held}");

        // The instrument is required and must be catalogued.
        for bad in [
            format!("/api/care-pathways/{big}/screening"),
            format!("/api/care-pathways/{big}/screening?instrument=nope"),
        ] {
            assert_eq!(request.get(&bad).await.status_code(), 422, "{bad}");
        }
    })
    .await;
}

/// Stepped-care tier (spec §13 T-15e): audited transitions record
/// `tier_stepped_up` / `tier_stepped_down` into `event_log`, caseload/cohort
/// views count `by_tier`, and terminal instances refuse further changes.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with `cargo test -- --ignored`"]
async fn stepped_care_tier_transitions_audit_caseload_and_event_log() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let tpl: Value = request
            .post("/api/care-pathways")
            .json(&json!({ "name": "Trauma Stepped Care", "care_setting": "Outpatient" }))
            .await
            .json();
        let pathway = tpl["pid"].as_str().unwrap().to_string();

        let enrolled: Value = request
            .post(&format!("/api/care-pathways/{pathway}/instances"))
            .json(&json!({
                "subject_ref": format!("person:{}", uuid::Uuid::new_v4()),
                "tier": "universal",
            }))
            .await
            .json();
        assert_eq!(enrolled["tier"], "universal");
        let pid = enrolled["pid"].as_str().unwrap().to_string();

        for to in ["targeted", "specialist", "targeted"] {
            let moved = request
                .post(&format!("/api/instances/{pid}/tier"))
                .json(&json!({ "to": to }))
                .await;
            moved.assert_status_ok();
            assert_eq!(moved.json::<Value>()["tier"], to);
        }

        let caseload: Value = request.get("/api/instances/caseload").await.json();
        assert!(
            caseload["by_tier"]["targeted"]
                .as_u64()
                .is_some_and(|n| n >= 1),
            "{caseload}"
        );
        let cohort: Value = request
            .get(&format!("/api/care-pathways/{pathway}/cohort"))
            .await
            .json();
        assert_eq!(cohort["by_tier"]["targeted"], 1);

        let audit: Value = request
            .get(&format!("/api/care-pathways/{pid}/audit"))
            .await
            .json();
        let tier_audits = audit
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["action"] == "instance_tier_changed")
            .count();
        assert_eq!(tier_audits, 3);

        let event_log = request
            .get(&format!("/api/care-pathways/{pathway}/export/event-log"))
            .await
            .text();
        assert!(event_log.contains("event:tier_stepped_up"), "{event_log}");
        assert!(event_log.contains("event:tier_stepped_down"), "{event_log}");

        // Close instance: further tier changes are refused with 422.
        request
            .post(&format!("/api/instances/{pid}/status"))
            .json(&json!({ "to": "completed", "outcome": "improved" }))
            .await
            .assert_status_ok();
        let closed_resp = request
            .post(&format!("/api/instances/{pid}/tier"))
            .json(&json!({ "to": "specialist" }))
            .await;
        assert_eq!(closed_resp.status_code(), 422);
    })
    .await;
}

/// Follow-up screening run chart (spec §13 T-15d): flags falling response
/// rate alongside falling positive share, suppresses small periods, always
/// labels `design = "uncontrolled_before_after"`, and never computes a
/// causal reduction.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with `cargo test -- --ignored`"]
async fn screening_run_chart_flags_attrition_bias_suppresses_small_periods_and_labels_design() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let tpl: Value = request
            .post("/api/care-pathways")
            .json(&json!({ "name": "Follow-up Cohort", "care_setting": "Outpatient" }))
            .await
            .json();
        let pathway = tpl["pid"].as_str().unwrap().to_string();

        // Month 1 (2026-01): 12 eligible, 12 measured (100% RR), 6 positive (50%).
        for i in 0..12 {
            let inst: Value = request
                .post(&format!("/api/care-pathways/{pathway}/instances"))
                .json(&json!({
                    "subject_ref": format!("person:{}", uuid::Uuid::new_v4()),
                    "enrolled_on": "2026-01-10",
                }))
                .await
                .json();
            let pid = inst["pid"].as_str().unwrap();
            request
                .post(&format!("/api/instances/{pid}/measures"))
                .json(&json!({ "name": "follow_up", "instrument": "phq9", "value_numeric": if i < 6 { 14 } else { 4 } }))
                .await
                .assert_status_ok();
        }
        // Month 2 (2026-02): small period (3 eligible -> suppressed).
        for _ in 0..3 {
            let inst: Value = request
                .post(&format!("/api/care-pathways/{pathway}/instances"))
                .json(&json!({
                    "subject_ref": format!("person:{}", uuid::Uuid::new_v4()),
                    "enrolled_on": "2026-02-10",
                }))
                .await
                .json();
            let pid = inst["pid"].as_str().unwrap();
            request
                .post(&format!("/api/instances/{pid}/measures"))
                .json(&json!({ "name": "follow_up", "instrument": "phq9", "value_numeric": 15 }))
                .await
                .assert_status_ok();
        }
        // Month 3 (2026-03): 25 eligible, 15 measured (60% RR), 5 positive (33.3% pos).
        for i in 0..25 {
            let inst: Value = request
                .post(&format!("/api/care-pathways/{pathway}/instances"))
                .json(&json!({
                    "subject_ref": format!("person:{}", uuid::Uuid::new_v4()),
                    "enrolled_on": "2026-03-10",
                }))
                .await
                .json();
            if i < 15 {
                let pid = inst["pid"].as_str().unwrap();
                request
                    .post(&format!("/api/instances/{pid}/measures"))
                    .json(&json!({ "name": "follow_up", "instrument": "phq9", "value_numeric": if i < 5 { 14 } else { 4 } }))
                    .await
                    .assert_status_ok();
            }
        }

        let resp = request
            .get(&format!(
                "/api/care-pathways/{pathway}/screening/run-chart?instrument=phq9&timepoint=follow_up&split_on=2026-03-01"
            ))
            .await;
        resp.assert_status_ok();
        let body: Value = resp.json();
        assert_eq!(body["design"], "uncontrolled_before_after");
        let periods = body["run_chart"]["periods"].as_array().unwrap();
        assert_eq!(periods.len(), 3);
        assert_eq!(periods[0]["suppressed"], false);
        assert_eq!(periods[1]["suppressed"], true);
        assert!(periods[1].get("eligible").is_none());
        assert_eq!(periods[2]["suppressed"], false);
        assert_eq!(periods[2]["attrition_bias_flag"], true);
        assert!(periods[2]["ucl"].as_f64().is_some());
        assert!(periods[2]["lcl"].as_f64().is_some());
        assert!(body["run_chart"]["center_line"].as_f64().is_some());
        assert_eq!(body["split"]["mode"], "enrolled_on");
        assert!(body["split"].get("reduction").is_none());
    })
    .await;
}

/// Create a pathway through the API, returning its pid.
async fn create_pathway(request: &TestServer, name: &str) -> String {
    let created: Value = request
        .post("/api/care-pathways")
        .json(&json!({ "name": format!("{name} {}", uuid::Uuid::new_v4()) }))
        .await
        .json();
    created["pid"].as_str().unwrap().to_string()
}

/// Enrol a new person on `pathway`, returning the instance's pid.
async fn enrol(request: &TestServer, pathway: &str) -> String {
    enrol_subject(request, pathway, &format!("person:{}", Uuid::new_v4())).await
}

/// Keep the submitted spelling of a synthetic subject reference.
async fn enrol_subject(request: &TestServer, pathway: &str, subject: &str) -> String {
    let instance: Value = request
        .post(&format!("/api/care-pathways/{pathway}/instances"))
        .json(&json!({ "subject_ref": subject }))
        .await
        .json();
    instance["pid"].as_str().unwrap().to_string()
}

/// Move an instance to `status`.
async fn set_status(request: &TestServer, instance: &str, status: &str) {
    let moved = request
        .post(&format!("/api/instances/{instance}/status"))
        .json(&json!({ "to": status }))
        .await;
    assert_eq!(moved.status_code(), 200, "{instance} to {status}");
}

/// The pids of a pathway's instances, sorted.
async fn instances_of(request: &TestServer, pathway: &str) -> Vec<String> {
    let rows: Value = request
        .get(&format!("/api/care-pathways/{pathway}/instances"))
        .await
        .json();
    let mut pids: Vec<String> = rows
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["pid"].as_str().unwrap().to_string())
        .collect();
    pids.sort();
    pids
}

// AD-53: these rows' `updated_at` was a column default that nothing advanced,
// so a changed enrolment, step or segment gave its creation time.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with `cargo test -- --ignored`"]
async fn a_change_moves_updated_at_on_an_enrolment_its_step_and_its_segment() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let pathway = create_pathway(&request, "Updated At Pathway").await;
        let enrolled: Value = request
            .post(&format!("/api/care-pathways/{pathway}/instances"))
            .json(&json!({
                "subject_ref": format!("person:{}", Uuid::new_v4()),
                "steps": ["First", "Second"],
            }))
            .await
            .json();
        let instance = enrolled["pid"].as_str().unwrap().to_string();
        let detail = async || -> Value {
            request
                .get(&format!("/api/instances/{instance}"))
                .await
                .json()
        };
        // Both are RFC 3339 in UTC; compare them as instants.
        let at = |row: &Value, field: &str| -> jiff::Timestamp {
            row[field].as_str().expect(field).parse().expect(field)
        };
        let before = detail().await;
        assert_eq!(
            at(&before["instance"], "updated_at"),
            at(&before["instance"], "created_at")
        );

        set_status(&request, &instance, "on_hold").await;
        let held = detail().await;
        assert!(at(&held["instance"], "updated_at") > at(&held["instance"], "created_at"));

        let step = before["steps"][0]["pid"].as_str().unwrap();
        let done: Value = request
            .post(&format!("/api/instances/{instance}/steps/{step}/complete"))
            .await
            .json();
        assert!(at(&done, "updated_at") > at(&done, "created_at"));
        // The step that was not completed did not change.
        let after = detail().await;
        assert_eq!(
            after["steps"][1]["updated_at"],
            before["steps"][1]["updated_at"]
        );

        let segment: Value = request
            .post(&format!("/api/instances/{instance}/segments"))
            .json(&json!({
                "label": "Waiting for a slot",
                "stage": "referral",
                "category": "necessary_non_value_adding",
                "started_at": "2026-01-05T09:00:00Z",
            }))
            .await
            .json();
        assert_eq!(at(&segment, "updated_at"), at(&segment, "created_at"));
        let closed: Value = request
            .post(&format!(
                "/api/instances/{instance}/segments/{}/close",
                segment["pid"].as_str().unwrap()
            ))
            .json(&json!({ "ended_at": "2026-01-06T09:00:00Z" }))
            .await
            .json();
        assert!(at(&closed, "updated_at") > at(&closed, "created_at"));
    })
    .await;
}

// AD-6: a merge retired the duplicate and left its patients behind, on a
// pathway nobody could open. They belong to the survivor afterwards, open
// and closed alike, and each one's audit trail says so.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with `cargo test -- --ignored`"]
async fn merging_a_pathway_moves_its_patients_to_the_survivor() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let main = create_pathway(&request, "Merge Enrolments Survivor").await;
        let duplicate = create_pathway(&request, "Merge Enrolments Duplicate").await;
        let already_there = enrol(&request, &main).await;
        let open = enrol(&request, &duplicate).await;
        let closed = enrol(&request, &duplicate).await;
        set_status(&request, &closed, "completed").await;

        let merged = request
            .post("/api/care-pathways/merge")
            .json(&json!({ "main_pid": main, "duplicate_pid": duplicate }))
            .await;
        assert_eq!(merged.status_code(), 200);
        assert_eq!(merged.json::<Value>()["enrolments_moved"], 2);

        let mut expected = vec![already_there.clone(), open.clone(), closed.clone()];
        expected.sort();
        assert_eq!(instances_of(&request, &main).await, expected);

        for (instance, moved) in [(&open, true), (&closed, true), (&already_there, false)] {
            let detail: Value = request
                .get(&format!("/api/instances/{instance}"))
                .await
                .json();
            assert_eq!(detail["instance"]["pathway_pid"], main.as_str());
            let audit: Value = request
                .get(&format!("/api/care-pathways/{instance}/audit"))
                .await
                .json();
            let row = audit
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["action"] == "instance_pathway_merged");
            assert_eq!(row.is_some(), moved, "{audit}");
            if let Some(row) = row {
                assert_eq!(row["snapshot"]["from_pathway_pid"], duplicate.as_str());
                assert_eq!(row["snapshot"]["to_pathway_pid"], main.as_str());
            }
        }
    })
    .await;
}

/// Run the operator's exact SQL with writes forbidden. The report must
/// not expose the person reference, even as an extra column.
async fn enrolment_report(db: &sqlx::PgPool) -> Vec<(String, Uuid, Vec<Uuid>)> {
    use sqlx::Row as _;

    let mut tx = db.begin().await.unwrap();
    sqlx::query("SET TRANSACTION READ ONLY")
        .execute(&mut *tx)
        .await
        .unwrap();
    let rows = sqlx::query(include_str!(
        "../../../operations/ad-49-open-enrolments.sql"
    ))
    .fetch_all(&mut *tx)
    .await
    .unwrap();
    tx.rollback().await.unwrap();
    rows.iter()
        .map(|row| {
            let names: Vec<_> = row.columns().iter().map(sqlx::Column::name).collect();
            assert_eq!(names, ["finding", "pathway_pid", "enrolment_pids"]);
            (
                row.get("finding"),
                row.get("pathway_pid"),
                row.get("enrolment_pids"),
            )
        })
        .collect()
}

// AD-49, H-006. Today's merge preserves both enrolments. Neither an
// unrelated patient nor the same person's closed enrolment belongs in the group.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
async fn enrolment_report_groups_open_instances_after_a_merge() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let main = create_pathway(&request, "Survivor").await;
        let other = create_pathway(&request, "Duplicate").await;
        let person = Uuid::new_v4();
        let subject = format!("person:{person}");
        let active = enrol_subject(&request, &main, &subject).await;
        let held = enrol_subject(&request, &other, &format!("person:{:X}", person.simple())).await;
        set_status(&request, &held, "on_hold").await;
        let closed = enrol_subject(&request, &other, &subject).await;
        set_status(&request, &closed, "completed").await;
        enrol(&request, &main).await;
        assert!(enrolment_report(&ctx.db).await.is_empty());

        let merged = request
            .post("/api/care-pathways/merge")
            .json(&json!({ "main_pid": main, "duplicate_pid": other }))
            .await;
        assert_eq!(merged.status_code(), 200);
        let survivor = Uuid::parse_str(&main).unwrap();
        let mut pids = vec![
            Uuid::parse_str(&active).unwrap(),
            Uuid::parse_str(&held).unwrap(),
        ];
        pids.sort_unstable();
        assert_eq!(
            enrolment_report(&ctx.db).await,
            [("multiple_open".to_owned(), survivor, pids.clone())]
        );

        // More occurrences stay in the same group.
        for subject in [
            format!("person:URN:UUID:{person}"),
            format!("person:{{{person}}}"),
        ] {
            let pid = enrol_subject(&request, &main, &subject).await;
            pids.push(Uuid::parse_str(&pid).unwrap());
        }
        pids.sort_unstable();
        assert_eq!(
            enrolment_report(&ctx.db).await,
            [("multiple_open".to_owned(), survivor, pids)]
        );
    })
    .await;
}

// AD-49, H-006. Recreate legacy rows the API now prevents, including
// unavailable templates and unparseable references.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL"]
async fn enrolment_report_finds_open_instances_on_unavailable_pathways() {
    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let retired = create_pathway(&request, "Retired").await;
        let deleted = request
            .delete(&format!("/api/care-pathways/{retired}"))
            .await;
        assert_eq!(deleted.status_code(), 200);
        let retired = Uuid::parse_str(&retired).unwrap();
        let missing = Uuid::new_v4();
        let live = Uuid::parse_str(&create_pathway(&request, "Live").await).unwrap();
        let mut expected = Vec::new();
        let id = Uuid::new_v4();
        let person = format!("person:{id}");
        // PostgreSQL accepts an extra hyphen here, but the enrolment API does not.
        let mut malformed = id.to_string();
        malformed.insert(4, '-');
        assert!(Uuid::parse_str(&malformed).is_err());
        let extra_hyphen = format!("person:{malformed}");
        let nil = format!("person:{}", Uuid::nil());
        for (pathway, subject, status, removed, report) in [
            (retired, person.as_str(), "active", false, true),
            (retired, person.as_str(), "on_hold", false, true),
            (missing, "person:invalid", "active", false, true),
            (retired, person.as_str(), "discontinued", false, false),
            (missing, "person:invalid", "on_hold", true, false),
            (live, person.as_str(), "active", false, false),
            (live, person.as_str(), "active", true, false),
            (live, extra_hyphen.as_str(), "active", false, false),
            (live, "person:invalid", "active", false, false),
            (live, "person:invalid", "active", false, false),
            (live, nil.as_str(), "active", false, false),
            (live, nil.as_str(), "active", false, false),
        ] {
            let pid = Uuid::new_v4();
            sqlx::query(
                "INSERT INTO pathway_instances (pid, pathway_pid, subject_ref, status, deleted_at)
                 VALUES ($1, $2, $3, $4, CASE WHEN $5 THEN now() END)",
            )
            .bind(pid)
            .bind(pathway)
            .bind(subject)
            .bind(status)
            .bind(removed)
            .execute(&ctx.db)
            .await
            .unwrap();
            if report {
                expected.push(("pathway_unavailable".to_owned(), pathway, vec![pid]));
            }
        }
        expected.sort_unstable();
        assert_eq!(enrolment_report(&ctx.db).await, expected);
    })
    .await;
}

// AD-6: deleting or erasing a pathway hid the patients on it. Both are
// refused, on the native and the FHIR route, until none is open.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with `cargo test -- --ignored`"]
async fn a_pathway_with_an_open_enrolment_cannot_be_deleted_or_erased() {
    super::isolate_search_index();
    request::<App, _, _>(|request, _ctx| async move {
        let pathway = create_pathway(&request, "Still In Use").await;
        let native = format!("/api/care-pathways/{pathway}");
        let instance = enrol(&request, &pathway).await;

        for status in ["active", "on_hold"] {
            if status == "on_hold" {
                set_status(&request, &instance, status).await;
            }
            let deleted = request.delete(&native).await;
            assert_eq!(deleted.status_code(), 409, "delete, {status}");
            assert!(deleted.text().contains("still open on this pathway: 1"));
            let erased = request.post(&format!("{native}/erase")).await;
            assert_eq!(erased.status_code(), 409, "erase, {status}");
            let fhir = request
                .delete(&format!("/fhir/PlanDefinition/{pathway}"))
                .await;
            assert_eq!(fhir.status_code(), 409, "FHIR delete, {status}");
            assert_eq!(fhir.json::<Value>()["issue"][0]["code"], "conflict");
        }
        // Nothing was half done.
        let kept: Value = request.get(&native).await.json();
        assert!(kept["name"].as_str().unwrap().starts_with("Still In Use"));
        assert_eq!(
            instances_of(&request, &pathway).await,
            std::slice::from_ref(&instance)
        );

        set_status(&request, &instance, "discontinued").await;
        assert_eq!(request.delete(&native).await.status_code(), 200);
        assert_eq!(request.get(&native).await.status_code(), 404);
    })
    .await;
}

// AD-6, concurrently: the enrol handler reads the template unlocked, so a
// delete or merge may retire it before the enrolment is written. The
// enrolment must wait for that lock, then be refused.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with `cargo test -- --ignored`"]
async fn enrolling_waits_for_a_concurrent_retirement_then_is_refused() {
    use sqlx::Connection as _;

    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        let pathway = create_pathway(&request, "Retired While Enrolling").await;
        let pid = uuid::Uuid::parse_str(&pathway).unwrap();
        let options = ctx.db.connect_options();
        let mut holder = sqlx::PgConnection::connect_with(&options).await.unwrap();
        let mut watcher = sqlx::PgConnection::connect_with(&options).await.unwrap();
        let mut held = holder.begin().await.unwrap();
        sqlx::query("UPDATE care_pathways SET active = false, deleted_at = now() WHERE pid = $1")
            .bind(pid)
            .execute(&mut *held)
            .await
            .unwrap();

        let enrolling = async {
            request
                .post(&format!("/api/care-pathways/{pathway}/instances"))
                .json(&json!({ "subject_ref": format!("person:{}", uuid::Uuid::new_v4()) }))
                .await
        };
        let retiring = async {
            // Until Postgres reports the enrolment blocked on the row lock,
            // for 10 seconds; if it never blocks, the 404 below fails.
            for _ in 0..500 {
                let waiting: i64 = sqlx::query_scalar(
                    "SELECT count(*) FROM pg_stat_activity \
                     WHERE datname = current_database() AND wait_event_type = 'Lock' \
                       AND query ILIKE '%care_pathways%'",
                )
                .fetch_one(&mut watcher)
                .await
                .unwrap();
                if waiting > 0 {
                    break;
                }
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
            held.commit().await.unwrap();
        };
        let (refused, ()) = tokio::join!(enrolling, retiring);

        assert_eq!(refused.status_code(), 404);
        let left: i64 =
            sqlx::query_scalar("SELECT count(*) FROM pathway_instances WHERE pathway_pid = $1")
                .bind(pid)
                .fetch_one(&ctx.db)
                .await
                .unwrap();
        assert_eq!(left, 0, "nobody may be enrolled on a retired pathway");
    })
    .await;
}

// AD-48 (e): a hold read "active", waited while a close committed, and then
// put the closed enrolment on hold: the patient was back on the caseload,
// with a closing date. Deterministic: the close holds the row until Postgres
// reports the hold blocked on it.
#[tokio::test]
#[serial]
#[ignore = "requires PostgreSQL (config/test.yaml); run with `cargo test -- --ignored`"]
async fn a_hold_that_meets_a_close_does_not_reopen_the_enrolment() {
    use sqlx::Connection as _;

    super::isolate_search_index();
    request::<App, _, _>(|request, ctx| async move {
        for (path, body) in [
            ("status", json!({ "to": "on_hold" })),
            ("review", json!({ "next_review_on": "2030-01-01" })),
            ("tier", json!({ "to": "targeted" })),
        ] {
            let pathway: Value = request
                .post("/api/care-pathways")
                .json(&json!({ "name": format!("Pathway for {path}") }))
                .await
                .json();
            let instance: Value = request
                .post(&format!(
                    "/api/care-pathways/{}/instances",
                    pathway["pid"].as_str().unwrap()
                ))
                .json(&json!({ "subject_ref": format!("person:{}", uuid::Uuid::new_v4()) }))
                .await
                .json();
            let pid: uuid::Uuid = instance["pid"].as_str().unwrap().parse().unwrap();

            let options = ctx.db.connect_options();
            let mut closer = sqlx::PgConnection::connect_with(&options).await.unwrap();
            let mut close = closer.begin().await.unwrap();
            sqlx::query(
                "UPDATE pathway_instances SET status = 'completed', closed_on = current_date \
                 WHERE pid = $1",
            )
            .bind(pid)
            .execute(&mut *close)
            .await
            .unwrap();

            let changing = async {
                request
                    .post(&format!("/api/instances/{pid}/{path}"))
                    .json(&body)
                    .await
            };
            let committing = async {
                let mut watcher = sqlx::PgConnection::connect_with(&options).await.unwrap();
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
                loop {
                    let waiting: i64 = sqlx::query_scalar(
                        "SELECT count(*) FROM pg_stat_activity \
                         WHERE datname = current_database() AND wait_event_type = 'Lock' \
                           AND query ILIKE '%pathway_instances%'",
                    )
                    .fetch_one(&mut watcher)
                    .await
                    .unwrap();
                    if waiting > 0 {
                        break;
                    }
                    assert!(
                        std::time::Instant::now() < deadline,
                        "{path} did not wait for the close"
                    );
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                }
                close.commit().await.unwrap();
            };
            let (changed, ()) = tokio::join!(changing, committing);
            assert_eq!(changed.status_code(), 422, "{path}: {}", changed.text());
            let after: Value = request.get(&format!("/api/instances/{pid}")).await.json();
            assert_eq!(after["instance"]["status"], "completed", "{path}");
            assert_eq!(after["instance"]["next_review_on"], Value::Null, "{path}");
            assert_eq!(after["instance"]["tier"], Value::Null, "{path}");
            assert!(after["events"].as_array().unwrap().is_empty(), "{path}");
        }
    })
    .await;
}
