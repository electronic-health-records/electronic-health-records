//! The service through its routes, one program.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use intensive_care_unit::{app, config::Config};
use serde_json::{Value, json};
use tower::ServiceExt;

fn router(officer: Option<&str>) -> Router {
    app::router(Config {
        bind: "127.0.0.1:0".parse().unwrap(),
        clinical_safety_officer: officer.map(str::to_owned),
    })
    .unwrap()
}

async fn send(router: Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = router.oneshot(request).await.unwrap();
    assert_eq!(response.headers()["cache-control"], "no-store");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

async fn post(path: &str, body: &Value) -> (StatusCode, Value) {
    let request = Request::post(path)
        .header(header::CONTENT_TYPE, "application/json")
        .body(body.to_string().into())
        .unwrap();
    send(router(None), request).await
}

async fn get(path: &str) -> (StatusCode, Value) {
    send(
        router(None),
        Request::get(path).body(Body::empty()).unwrap(),
    )
    .await
}

#[tokio::test]
async fn health_answers() {
    assert_eq!(get("/_health/live").await.0, StatusCode::OK);
    assert_eq!(get("/_health/ready").await.0, StatusCode::OK);
}

#[tokio::test]
async fn a_path_that_is_not_there_is_a_problem_not_a_page() {
    let (status, body) = get("/nowhere").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["status"], 404);
}

#[tokio::test]
async fn the_site_names_the_safety_officer_or_null() {
    let (_, body) = get("/api/site").await;
    assert_eq!(body["clinical_safety_officer"], Value::Null);
    let (_, named) = send(
        router(Some("A. Officer")),
        Request::get("/api/site").body(Body::empty()).unwrap(),
    )
    .await;
    assert_eq!(named["clinical_safety_officer"], "A. Officer");
}

#[tokio::test]
async fn the_tables_say_which_sofa_and_what_is_not_built() {
    let (status, body) = get("/api/tables").await;
    assert_eq!(status, StatusCode::OK);
    assert!(body["sofa"].as_str().unwrap().contains("original"));
    let not_built = body["not_built"].as_array().unwrap();
    assert!(not_built.iter().any(|n| n == "SOFA-2 (2025)"));
}

#[tokio::test]
async fn sofa_with_nothing_known_has_no_total_and_a_zero_floor() {
    let (status, body) = post("/api/sofa", &json!({})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], Value::Null);
    assert_eq!(body["at_least"], 0);
    assert_eq!(body["coagulation"]["score"], Value::Null);
}

#[tokio::test]
async fn sofa_scores_what_it_is_given_and_keeps_a_floor_for_the_rest() {
    let (_, body) = post(
        "/api/sofa",
        &json!({"glasgow_coma_scale": 7, "platelets_10e9_per_l": 19.0}),
    )
    .await;
    assert_eq!(body["central_nervous_system"]["score"], 3);
    assert_eq!(body["coagulation"]["score"], 4);
    assert_eq!(body["total"], Value::Null);
    assert_eq!(body["at_least"], 7);
}

fn full_sofa_input() -> Value {
    json!({
        "pao2_fio2_mmhg": 450.0, "respiratory_support": false,
        "platelets_10e9_per_l": 200.0, "bilirubin_umol_per_l": 10.0,
        "mean_arterial_pressure_mmhg": 80.0,
        "vasopressors": {"dopamine": 0.0, "dobutamine": 0.0, "epinephrine": 0.0, "norepinephrine": 0.0},
        "glasgow_coma_scale": 15, "creatinine_umol_per_l": 80.0, "urine_ml_per_day": 1500.0
    })
}

#[tokio::test]
async fn sofa_gives_a_total_when_everything_is_known() {
    let (status, body) = post("/api/sofa", &full_sofa_input()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 0);
}

#[tokio::test]
async fn unknown_sofa_fields_return_422_without_a_score() {
    let mut typo = full_sofa_input();
    typo.as_object_mut().unwrap().remove("urine_ml_per_day");
    typo["urine_ml_per_dya"] = json!(150.0);
    let mut extra = full_sofa_input();
    extra["vasopressors"]["dopamin"] = json!("synthetic-value");

    for input in [typo, extra] {
        let (status, problem) = post("/api/sofa", &input).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{problem}");
        assert_eq!(problem["status"], 422);
        assert!(problem.get("total").is_none());
        assert!(problem.get("at_least").is_none());
        assert!(!problem.to_string().contains("synthetic-value"));
    }
}

#[tokio::test]
async fn an_impossible_sofa_value_is_not_scored_and_not_an_error() {
    let (status, body) = post("/api/sofa", &json!({"glasgow_coma_scale": 99})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["central_nervous_system"]["score"], Value::Null);
}

#[tokio::test]
async fn a_body_that_is_not_json_for_the_endpoint_is_refused() {
    let (status, _) = post("/api/sofa", &json!({"glasgow_coma_scale": "high"})).await;
    assert!(status.is_client_error(), "{status}");
    let (status, _) = post("/api/sofa", &json!([1, 2])).await;
    assert!(status.is_client_error(), "{status}");
}

#[tokio::test]
async fn cam_icu_unassessable_is_not_negative() {
    let (_, body) = post(
        "/api/cam-icu",
        &json!({"rass": -4, "acute_change_or_fluctuation": false, "inattention": false, "disorganised_thinking": false}),
    )
    .await;
    assert_eq!(body, json!("Unassessable"));
}

#[tokio::test]
async fn cam_icu_positive_and_incomplete() {
    let (_, positive) = post(
        "/api/cam-icu",
        &json!({"rass": -1, "acute_change_or_fluctuation": true, "inattention": true}),
    )
    .await;
    assert_eq!(positive, json!("Positive"));
    let (_, incomplete) = post("/api/cam-icu", &json!({"rass": 0})).await;
    assert!(incomplete["Incomplete"]["missing"].is_array());
}

#[tokio::test]
async fn the_bundle_counts_a_blank_as_unrecorded_and_a_blank_reason_too() {
    let (_, empty) = post("/api/bundle", &json!({})).await;
    assert_eq!(empty["unrecorded"], 6);
    assert_eq!(empty["complete"], false);
    let (_, blank) = post(
        "/api/bundle",
        &json!({"a_pain": {"NotApplicable": {"reason": " "}}, "b_awakening_and_breathing": "Done",
                "c_sedation_choice": "Done", "d_delirium": "Done", "e_mobility": "Done", "f_family": "Done"}),
    )
    .await;
    assert_eq!(blank["unrecorded"], 1);
    assert_eq!(blank["complete"], false);
}

#[tokio::test]
async fn the_flowsheet_charts_only_validated_readings() {
    let (status, body) = post(
        "/api/flowsheet/charted",
        &json!({"readings": [
            {"unix_seconds": 100, "value": 80.0, "provenance": "RawDevice"},
            {"unix_seconds": 200, "value": 82.0, "provenance": {"Validated": {"by": "RN A"}}},
            {"unix_seconds": 3700, "value": 99.0, "provenance": "RawDevice"}
        ]}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let hours = body["hours"].as_array().unwrap();
    assert_eq!(hours.len(), 1, "{body}");
    assert_eq!(hours[0]["hour"], 0);
    assert_eq!(hours[0]["reading"]["value"], 82.0);
}

#[tokio::test]
async fn too_many_readings_are_refused() {
    let one = json!({"unix_seconds": 0, "value": 1.0, "provenance": "RawDevice"});
    let many: Vec<Value> = std::iter::repeat_n(one, app::MAX_READINGS + 1).collect();
    let (status, _) = post("/api/flowsheet/charted", &json!({ "readings": many })).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
}

#[test]
fn the_address_must_be_on_this_machine() {
    assert!(Config::from_lookup(|_| None).is_ok());
    let wide = |n: &str| (n == "ICU_BIND").then(|| "0.0.0.0:1261".to_owned());
    assert!(Config::from_lookup(wide).is_err());
    let bad = |n: &str| (n == "ICU_BIND").then(|| "nonsense".to_owned());
    assert!(Config::from_lookup(bad).is_err());
}

#[test]
fn the_safety_officer_is_one_short_line() {
    let long = |n: &str| (n == "ICU_CLINICAL_SAFETY_OFFICER").then(|| "x".repeat(201));
    assert!(Config::from_lookup(long).is_err());
    let multi = |n: &str| (n == "ICU_CLINICAL_SAFETY_OFFICER").then(|| "a\nb".to_owned());
    assert!(Config::from_lookup(multi).is_err());
}
