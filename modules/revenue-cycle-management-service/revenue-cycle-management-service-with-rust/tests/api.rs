//! Requests to the whole router, middleware included. Every person, payer and price is made up.

use axa::Environment;
use axa_test::prelude::request_with;
use revenue_cycle_management_service::app::{App, refuse_production};
use serde_json::{Value, json};

fn gbp(minor: i64) -> Value {
    json!({"minor": minor, "currency": "GBP"})
}

fn line(id: &str, amount: i64) -> Value {
    json!({
        "id": id, "date": "2026-03-02", "code": {"system": {"other": "test"}, "code": "visit"},
        "quantity": 1, "amount": gbp(amount)
    })
}

fn claim() -> Value {
    json!({"id": "claim-1", "patient": "patient-1", "coverage_id": "cover-1", "currency": "GBP",
           "lines": [line("1", 1000)]})
}

fn check(status: Value) -> Value {
    json!({
        "claim": claim(),
        "coverage": {"id": "cover-1", "patient": "patient-1", "payer": {"insurer": "insurer-1"},
                     "status": status, "valid_from": "2026-01-01", "valid_to": null},
        "on": "2026-03-10"
    })
}

async fn post(path: &'static str, body: Value) -> (u16, Value) {
    let (send, receive) = std::sync::mpsc::channel();
    request_with::<App, _, _>(&[], |server, _ctx| async move {
        let response = server.post(path).json(&body).await;
        send.send((response.status_code().as_u16(), response.json::<Value>()))
            .unwrap();
    })
    .await;
    receive.recv().unwrap()
}

#[tokio::test]
async fn health_answers() {
    request_with::<App, _, _>(&[], |server, _ctx| async move {
        for path in ["/_health/live", "/_health/ready"] {
            assert_eq!(server.get(path).await.status_code(), 200, "{path}");
        }
    })
    .await;
}

#[tokio::test]
async fn a_claim_goes_from_check_to_payment_with_nothing_kept_between() {
    let (status, checked) = post("/api/claims/check", check(json!("active"))).await;
    assert_eq!(status, 200, "{checked}");
    assert_eq!(checked["status"], "ready");
    assert_eq!(checked["clean"], true);
    assert_eq!(checked["total"], gbp(1000));
    assert_eq!(checked["next"], json!(["submitted", "draft", "void"]));

    let step = json!({"claim": checked["claim"], "to": "submitted", "on": "2026-03-11"});
    let (status, sent) = post("/api/claims/advance", step).await;
    assert_eq!((status, &sent["status"]), (200, &json!("submitted")));

    let remittance = json!({"id": "r1", "claim_id": "claim-1", "on": "2026-04-01", "lines": [
        {"line_id": "1", "paid": gbp(700), "adjusted": gbp(0), "patient_owes": gbp(100), "denial": null}]});
    let body = json!({
        "claim": sent["claim"], "remittances": [remittance],
        "patient_payments": [{"id": "p1", "amount": gbp(40)}],
        "expected": [{"line_id": "1", "amount": gbp(900)}]
    });
    let (status, account) = post("/api/accounts", body).await;
    assert_eq!(status, 200, "{account}");
    assert_eq!(account["outstanding"], gbp(200));
    assert_eq!(account["patient_balance"], gbp(60));
    assert_eq!(account["review"]["underpaid"][0]["shortfall"], gbp(100));

    let takeback = json!({"id": "tb1", "claim_id": "claim-1", "on": "2026-04-15", "lines": [
        {"line_id": "1", "paid": gbp(200), "adjusted": gbp(0), "patient_owes": gbp(50), "reason": "recoup"}]});
    let with_adjustments = json!({
        "claim": sent["claim"],
        "remittances": [remittance],
        "takebacks": [takeback],
        "patient_payments": [{"id": "p1", "amount": gbp(80)}],
        "patient_refunds": [{"id": "rf1", "amount": gbp(30)}]
    });
    let (status, adjusted) = post("/api/accounts", with_adjustments).await;
    assert_eq!(status, 200, "{adjusted}");
    assert_eq!(adjusted["outstanding"], gbp(450));
    assert_eq!(adjusted["patient_balance"], gbp(0));
    let kept = &adjusted["lines"][0]["taken_back"][0];
    assert_eq!(
        (&kept["on"], &kept["reason"]),
        (&json!("2026-04-15"), &json!("recoup"))
    );

    let mut early = takeback.clone();
    early["on"] = json!("2026-03-31");
    let body = json!({"claim": sent["claim"], "remittances": [remittance], "takebacks": [early]});
    let (status, problem) = post("/api/accounts", body).await;
    assert_eq!((status, &problem["code"]), (422, &json!("invalid")));

    let bad_refund = json!({
        "claim": sent["claim"],
        "patient_payments": [{"id": "p1", "amount": gbp(20)}],
        "patient_refunds": [{"id": "rf1", "amount": gbp(25)}]
    });
    let (status, problem) = post("/api/accounts", bad_refund).await;
    assert_eq!((status, &problem["code"]), (422, &json!("invalid")));
}

#[tokio::test]
async fn unknown_eligibility_leaves_a_claim_a_draft_and_says_why() {
    let (status, checked) = post("/api/claims/check", check(Value::Null)).await;
    assert_eq!(status, 200);
    assert_eq!(checked["status"], "draft");
    assert_eq!(checked["clean"], false);
    assert_eq!(
        checked["next"],
        json!(["void"]),
        "ready is given by a check only"
    );
    assert_eq!(
        checked["report"]["findings"][0],
        json!({"line_id": "1", "kind": {"eligibility-unknown": ["status"]}})
    );
}

#[tokio::test]
async fn a_refusal_is_a_problem_with_a_code() {
    let step = json!({"claim": claim(), "to": "paid", "on": "2026-03-11"});
    let (status, problem) = post("/api/claims/advance", step).await;
    assert_eq!((status, &problem["code"]), (422, &json!("transition")));
    let ready = json!({"claim": claim(), "to": "ready", "on": "2026-03-11"});
    assert_eq!(post("/api/claims/advance", ready).await.0, 422);
    let plan = json!({"balance": gbp(2), "count": 3, "first_due": "2026-01-31"});
    let (status, problem) = post("/api/payment-plans", plan).await;
    assert_eq!((status, &problem["code"]), (422, &json!("invalid")));
    let mixed = json!({"receivables": [{"id": "a", "balance": gbp(1), "since": "2026-01-01"}],
                       "currency": "USD", "on": "2026-01-02"});
    let (status, problem) = post("/api/receivables/age", mixed).await;
    assert_eq!(
        (status, &problem["code"]),
        (422, &json!("currency_mismatch"))
    );
}

#[tokio::test]
async fn a_body_the_library_would_not_build_is_refused_without_quoting_it() {
    let mut forged = claim();
    forged["patient"] = json!("secret-person");
    forged["history"] = json!([{"to": "paid", "on": "2026-03-11", "reason": null}]);
    let step = json!({"claim": forged, "to": "closed", "on": "2026-03-12"});
    let (status, problem) = post("/api/claims/advance", step).await;
    assert_eq!(status, 422);
    assert!(!problem.to_string().contains("secret-person"));
    // The problem points at a field that should not be there; it never says what was in it.
    let extra =
        json!({"balance": gbp(2), "count": 1, "first_due": "2026-01-31", "note": "secret-note"});
    let (status, problem) = post("/api/payment-plans", extra).await;
    assert_eq!(status, 422);
    assert_eq!(problem["errors"][0]["pointer"], "#/note");
    assert!(!problem.to_string().contains("secret-note"), "{problem}");
}

#[tokio::test]
async fn a_line_for_another_patient_is_refused_without_naming_them() {
    let mut body = check(json!("active"));
    body["claim"]["lines"][0]["patient"] = json!("patient-1");
    assert_eq!(post("/api/claims/check", body.clone()).await.0, 200);
    body["claim"]["lines"][0]["patient"] = json!("secret-person");
    let (status, problem) = post("/api/claims/check", body).await;
    assert_eq!(status, 422, "{problem}");
    assert!(!problem.to_string().contains("secret-person"), "{problem}");
}

#[tokio::test]
async fn the_calculations_answer() {
    let activity = |id: &str, code: &str| {
        json!({"id": id, "patient": "p", "date": "2026-03-02", "quantity": 2,
               "code": {"system": {"other": "test"}, "code": code}})
    };
    let body = json!({
        "activities": [activity("a", "visit"), activity("b", "unpriced")],
        "price_list": {"currency": "GBP", "prices": [
            {"code": {"system": {"other": "test"}, "code": "visit"}, "unit": gbp(500),
             "valid_from": "2026-01-01", "valid_to": null}]}
    });
    let (status, captured) = post("/api/captures", body).await;
    assert_eq!(status, 200, "{captured}");
    assert_eq!(captured["charges"][0]["amount"], gbp(1000));
    assert_eq!(
        captured["uncaptured"],
        json!([{"activity_id": "b", "reason": "no-price"}])
    );

    let plan = json!({"balance": gbp(100), "count": 3, "first_due": "2026-01-31"});
    let (_, plan) = post("/api/payment-plans", plan).await;
    assert_eq!(
        plan["instalments"][1],
        json!({"due": "2026-02-28", "amount": gbp(33)})
    );

    let aged = json!({"receivables": [{"id": "a", "balance": gbp(5), "since": "2026-01-01"}],
                      "currency": "GBP", "on": "2026-02-15"});
    assert_eq!(
        post("/api/receivables/age", aged).await.1["days_31_to_60"],
        gbp(5)
    );

    let none = json!({"accepted_first_time": 0, "sent": 0, "owed": gbp(1), "charged": gbp(0), "period_days": 90});
    let (_, measures) = post("/api/measures", none).await;
    assert_eq!(
        measures,
        json!({"clean_claim_rate": null, "days_in_receivables": null})
    );
}

#[test]
fn it_does_not_start_in_production() {
    assert!(refuse_production(&Environment::Production).is_err());
    assert!(refuse_production(&Environment::Other("live".into())).is_err());
    assert!(refuse_production(&Environment::Development).is_ok());
}
