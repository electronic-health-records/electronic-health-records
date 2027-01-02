//! The service through its routes, one program.

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use clinical_decision_support::{app, config::Config};
use jiff::{Timestamp, ToSpan};
use serde_json::{Value, json};
use std::path::PathBuf;
use tower::ServiceExt;

const LOCAL: &str = "urn:clinical-decision-support:observation";

fn router(feedback_file: Option<PathBuf>) -> Router {
    app::router(Config {
        bind: "127.0.0.1:0".parse().unwrap(),
        feedback_file,
        clinical_safety_officer: None,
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
    send(router(None), json_request(path, body)).await
}

fn json_request(path: &str, body: &Value) -> Request<Body> {
    Request::post(path)
        .header(header::CONTENT_TYPE, "application/json")
        .body(body.to_string().into())
        .unwrap()
}

async fn get(path: &str) -> (StatusCode, Value) {
    send(
        router(None),
        Request::get(path).body(Body::empty()).unwrap(),
    )
    .await
}

fn ago(minutes: i64) -> String {
    (Timestamp::now() - minutes.minutes()).to_string()
}

fn observation(system: &str, code: &str, minutes: i64, value: (&str, Value)) -> Value {
    let mut o = json!({
        "resourceType": "Observation", "status": "final", "subject": {"reference": "Patient/p1"},
        "code": {"coding": [{"system": system, "code": code}]}, "effectiveDateTime": ago(minutes)
    });
    o[value.0] = value.1;
    o
}

fn vital(code: &str, n: f64, unit: &str, minutes: i64) -> Value {
    let q = json!({"value": n, "system": "http://unitsofmeasure.org", "code": unit});
    observation("http://loinc.org", code, minutes, ("valueQuantity", q))
}

fn local(code: &str, value: &str, minutes: i64) -> Value {
    let concept = json!({"coding": [{"system": LOCAL, "code": value}]});
    observation(LOCAL, code, minutes, ("valueCodeableConcept", concept))
}

fn blood_pressure(systolic: f64) -> Value {
    json!({
        "resourceType": "Observation", "status": "final", "subject": {"reference": "Patient/p1"},
        "code": {"coding": [{"system": "http://loinc.org", "code": "85354-9"}]}, "effectiveDateTime": ago(10),
        "component": [{
            "code": {"coding": [{"system": "http://loinc.org", "code": "8480-6"}]},
            "valueQuantity": {"value": systolic, "system": "http://unitsofmeasure.org", "code": "mm[Hg]"}
        }]
    })
}

/// A complete set ten minutes old that scores 0. The pulse is item 4.
fn normal() -> Vec<Value> {
    vec![
        vital("9279-1", 16.0, "/min", 10),
        vital("2708-6", 98.0, "%", 10),
        observation(
            LOCAL,
            "supplemental-oxygen",
            10,
            ("valueBoolean", json!(false)),
        ),
        blood_pressure(120.0),
        vital("8867-4", 70.0, "/min", 10),
        local("acvpu", "alert", 10),
        vital("8310-5", 37.0, "Cel", 10),
    ]
}

fn bundle(resources: &[Value]) -> Value {
    let entry: Vec<Value> = resources.iter().map(|r| json!({"resource": r})).collect();
    json!({"resourceType": "Bundle", "type": "searchset", "entry": entry})
}

fn patient_view(observations: &[Value]) -> Value {
    json!({
        "hook": "patient-view", "hookInstance": "d1577c69-dfbe-44ad-ba6d-3e05e953b2ea",
        "context": {"userId": "Practitioner/1", "patientId": "p1"},
        "prefetch": {
            "patient": {"resourceType": "Patient", "id": "p1", "birthDate": "1970-01-01"},
            "observations": bundle(observations),
            "standing": bundle(&[])
        }
    })
}

async fn news2(body: &Value) -> (StatusCode, Value) {
    post("/cds-services/news2-patient-view", body).await
}

/// The one card of a successful answer.
async fn news2_card(observations: &[Value]) -> Value {
    let (status, body) = news2(&patient_view(observations)).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["cards"].as_array().unwrap().len(), 1);
    body["cards"][0].clone()
}

fn summary(card: &Value) -> &str {
    card["summary"].as_str().unwrap()
}

#[tokio::test]
async fn discovery_has_every_field_cds_hooks_requires() {
    let (status, body) = get("/cds-services").await;
    assert_eq!(status, StatusCode::OK);
    let services = body["services"].as_array().unwrap();
    assert_eq!(services.len(), 2);
    for s in services {
        for field in ["hook", "description", "id"] {
            assert!(!s[field].as_str().unwrap().is_empty());
        }
        for query in s["prefetch"].as_object().unwrap().values() {
            assert!(query.as_str().unwrap().contains("{{context.patientId}}"));
        }
    }
}

#[tokio::test]
async fn a_complete_normal_set_is_scored_and_quiet() {
    let card = news2_card(&normal()).await;
    assert_eq!(card["indicator"], "info");
    assert_eq!(summary(&card), "NEWS2 is 0: low clinical risk");
    assert!(
        card["source"]["label"]
            .as_str()
            .unwrap()
            .contains("Royal College of Physicians")
    );
    assert!(
        card["detail"]
            .as_str()
            .unwrap()
            .contains("Not for clinical use")
    );
    assert!(card.get("overrideReasons").is_none());
}

#[tokio::test]
async fn a_high_score_is_critical_and_offers_override_reasons_with_words() {
    let mut set = normal();
    set[0] = vital("9279-1", 26.0, "/min", 10);
    set[3] = blood_pressure(88.0);
    set[4] = vital("8867-4", 95.0, "/min", 10);
    let card = news2_card(&set).await;
    assert_eq!(
        (summary(&card), &card["indicator"]),
        ("NEWS2 is 7: high clinical risk", &json!("critical"))
    );
    for reason in card["overrideReasons"].as_array().unwrap() {
        assert!(!reason["display"].as_str().unwrap().is_empty());
    }
}

#[tokio::test]
async fn a_missing_parameter_gives_no_score() {
    let mut set = normal();
    set.remove(4);
    let card = news2_card(&set).await;
    assert!(summary(&card).contains("6 of 7"), "{card}");
    assert!(
        card["detail"]
            .as_str()
            .unwrap()
            .contains("| pulse | not scored | not recorded |")
    );
}

#[tokio::test]
async fn an_incomplete_set_that_is_already_serious_is_still_loud() {
    let mut set = normal();
    set[0] = vital("9279-1", 30.0, "/min", 10);
    set.remove(4);
    let card = news2_card(&set).await;
    assert_eq!(card["indicator"], "warning");
    assert!(summary(&card).contains("at least 3"), "{card}");
}

/// What is done to the pulse, and what the card must then say about it.
#[tokio::test]
async fn an_unusable_newest_reading_is_explained_and_never_replaced_by_an_older_one() {
    let mut retired = vital("8867-4", 70.0, "/min", 10);
    retired["status"] = json!("entered-in-error");
    let mut empty = vital("8867-4", 70.0, "/min", 1);
    empty.as_object_mut().unwrap().remove("valueQuantity");
    let mut untimed = vital("8867-4", 140.0, "/min", 1);
    untimed["effectiveDateTime"] = json!("2026-12-20");
    let twin = |n| {
        let mut v = vital("8867-4", n, "/min", 1);
        v["effectiveDateTime"] = json!(ago(5).split('.').next().unwrap().to_owned() + "Z");
        v
    };
    let old = || vital("8867-4", 70.0, "/min", 10);
    let cases = [
        (vec![retired], "not recorded"),
        (vec![old(), empty], "no value"),
        (vec![old(), untimed], "has no time"),
        (vec![old(), vital("8867-4", 70.0, "Hz", 1)], "not in /min"),
        (
            vec![vital("8867-4", 70.0, "/min", 90)],
            "before the rest of the set",
        ),
        (vec![vital("8867-4", 70.0, "/min", -30)], "in the future"),
        (vec![twin(70.0), twin(140.0)], "two different readings"),
    ];
    for (pulses, why) in cases {
        let mut set = normal();
        set.remove(4);
        set.extend(pulses);
        let card = news2_card(&set).await;
        let detail = card["detail"].as_str().unwrap();
        let row = detail.lines().find(|l| l.starts_with("| pulse")).unwrap();
        assert!(
            row.contains("not scored") && row.contains(why),
            "{row} should say {why}"
        );
    }
}

#[tokio::test]
async fn a_newer_blood_pressure_with_no_systolic_is_not_passed_over() {
    let panel = |component: Value, minutes| {
        let mut o = blood_pressure(120.0);
        o["effectiveDateTime"] = json!(ago(minutes));
        o["component"] = component;
        o
    };
    let diastolic = json!([{
        "code": {"coding": [{"system": "http://loinc.org", "code": "8462-4"}]},
        "valueQuantity": {"value": 60.0, "system": "http://unitsofmeasure.org", "code": "mm[Hg]"}
    }]);
    for component in [diastolic.clone(), json!([])] {
        let mut set = normal();
        set.push(panel(component, 1));
        let card = news2_card(&set).await;
        let detail = card["detail"].as_str().unwrap();
        let row = detail
            .lines()
            .find(|l| l.starts_with("| systolic"))
            .unwrap();
        assert!(
            row.contains("not scored") && row.contains("no systolic"),
            "{row}"
        );
    }
    // An older panel without one changes nothing.
    let mut set = normal();
    set.push(panel(diastolic, 30));
    assert!(summary(&news2_card(&set).await).starts_with("NEWS2 is 0"));
}

#[tokio::test]
async fn the_newest_reading_wins_whatever_the_order() {
    let mut set = normal();
    set.insert(0, vital("8867-4", 140.0, "/min", 5));
    assert!(summary(&news2_card(&set).await).starts_with("NEWS2 is 3"));
    set.rotate_left(1);
    assert!(summary(&news2_card(&set).await).starts_with("NEWS2 is 3"));
}

/// As in the US Core pulse oximetry profile 9.0.0: the saturation is the observation's own value, and the components say
/// how much oxygen.
fn pulse_oximetry(spo2: Option<f64>, minutes: i64) -> Value {
    let mut o = spo2.map_or_else(
        || observation("http://loinc.org", "59408-5", minutes, ("note", json!([]))),
        |n| vital("59408-5", n, "%", minutes),
    );
    let part = |code: &str, n: f64, unit: &str| {
        json!({
            "code": {"coding": [{"system": "http://loinc.org", "code": code}]},
            "valueQuantity": {"value": n, "system": "http://unitsofmeasure.org", "code": unit}
        })
    };
    o["component"] = json!([part("3151-8", 6.0, "L/min"), part("3150-0", 40.0, "%")]);
    o
}

/// The row of one parameter in the card's table.
fn row<'a>(card: &'a Value, parameter: &str) -> &'a str {
    let detail = card["detail"].as_str().unwrap();
    detail
        .lines()
        .find(|l| l.starts_with(&format!("| {parameter} |")))
        .unwrap()
}

#[tokio::test]
async fn a_reading_with_components_is_not_passed_over_for_an_older_one() {
    // 86% now, with the oxygen it was measured on, and 97% forty minutes ago (AD-4).
    let mut set = normal();
    set[1] = vital("2708-6", 97.0, "%", 40);
    set.push(pulse_oximetry(Some(86.0), 5));
    let card = news2_card(&set).await;
    assert!(row(&card, "oxygen saturation").contains("| 3 |"), "{card}");
    assert!(summary(&card).starts_with("NEWS2 is 3:"), "{card}");

    // The newest has no value: the older one does not take its place.
    set.pop();
    set.push(pulse_oximetry(None, 5));
    let card = news2_card(&set).await;
    assert!(
        row(&card, "oxygen saturation").contains("the newest reading has no value"),
        "{card}"
    );
    assert!(summary(&card).contains("incomplete"), "{card}");
}

#[tokio::test]
async fn an_observation_that_says_two_things_is_not_believed() {
    let mut set = normal();
    let mut pressure = blood_pressure(120.0);
    pressure["code"]["coding"][0]["code"] = json!("8480-6");
    set[3] = pressure.clone();
    // A systolic code with its only value in a component is that value.
    let card = news2_card(&set).await;
    assert!(summary(&card).starts_with("NEWS2 is 0:"), "{card}");
    // Its own value and the component's differ.
    pressure["valueQuantity"] =
        json!({"value": 85.0, "system": "http://unitsofmeasure.org", "code": "mm[Hg]"});
    set[3] = pressure;
    let card = news2_card(&set).await;
    assert!(
        row(&card, "systolic blood pressure").contains("two different readings"),
        "{card}"
    );
}

#[tokio::test]
async fn a_set_more_than_twelve_hours_old_is_not_scored() {
    let mut set = normal();
    for o in &mut set {
        o["effectiveDateTime"] = json!(ago(721));
    }
    assert!(summary(&news2_card(&set).await).contains("0 of 7"));
}

#[tokio::test]
async fn scale_2_is_used_only_when_recorded() {
    let mut set = normal();
    set[1] = vital("2708-6", 90.0, "%", 10);
    let card = news2_card(&set).await;
    assert!(summary(&card).starts_with("NEWS2 is 3"));
    assert!(
        card["detail"]
            .as_str()
            .unwrap()
            .contains("scale 1 was used")
    );
    set.push(local("spo2-scale", "2", 100_000));
    assert!(summary(&news2_card(&set).await).starts_with("NEWS2 is 0"));
    set.push(local("spo2-scale", "nonsense", 1));
    assert!(summary(&news2_card(&set).await).contains("6 of 7"));
}

/// A page of a longer list.
fn cut(resources: &[Value]) -> Value {
    let mut page = bundle(resources);
    page["link"] = json!([{"relation": "next", "url": "https://ehr.example/fhir?page=2"}]);
    page
}

fn pregnant(yes: bool, minutes: i64) -> Value {
    observation(LOCAL, "pregnant", minutes, ("valueBoolean", json!(yes)))
}

/// 97% on oxygen, among so many newer observations that the page of vital signs is cut (AD-5).
fn on_oxygen() -> Value {
    let mut set = normal();
    set[1] = vital("2708-6", 97.0, "%", 10);
    set[2] = observation(
        LOCAL,
        "supplemental-oxygen",
        10,
        ("valueBoolean", json!(true)),
    );
    let mut body = patient_view(&set);
    body["prefetch"]["observations"] = cut(&set);
    body
}

#[tokio::test]
async fn a_scale_or_pregnancy_recorded_long_ago_is_asked_for_apart_from_the_vital_signs() {
    let (_, discovery) = get("/cds-services").await;
    let prefetch = &discovery["services"][0]["prefetch"];
    for code in ["spo2-scale", "pregnant"] {
        assert!(!prefetch["observations"].as_str().unwrap().contains(code));
        assert!(prefetch["standing"].as_str().unwrap().contains(code));
    }

    let mut body = on_oxygen();
    body["prefetch"]["standing"] = bundle(&[local("spo2-scale", "2", 100_000)]);
    let (_, answer) = news2(&body).await;
    assert!(
        summary(&answer["cards"][0]).starts_with("NEWS2 is 5:"),
        "3 for 97% on scale 2 and 2 for oxygen: {answer}"
    );
    body["prefetch"]["standing"] = bundle(&[pregnant(true, 50_000)]);
    let (_, answer) = news2(&body).await;
    assert!(
        summary(&answer["cards"][0]).contains("pregnancy"),
        "{answer}"
    );
    // Not supplied is not "none recorded".
    body["prefetch"].as_object_mut().unwrap().remove("standing");
    assert_eq!(news2(&body).await.0, StatusCode::PRECONDITION_FAILED);
    body["prefetch"]["standing"] = json!({"resourceType": "OperationOutcome"});
    assert_eq!(news2(&body).await.0, StatusCode::PRECONDITION_FAILED);
    let mut other = pregnant(false, 1);
    other["subject"]["reference"] = json!("Patient/p2");
    body["prefetch"]["standing"] = bundle(&[other]);
    assert_eq!(news2(&body).await.0, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn part_of_the_scales_and_pregnancies_gives_no_total_when_one_is_missing() {
    let mut body = on_oxygen();
    let mut ask = async |standing: &[Value]| {
        body["prefetch"]["standing"] = cut(standing);
        news2(&body).await.1["cards"][0].clone()
    };
    let scale = || local("spo2-scale", "2", 100_000);

    let card = ask(&[pregnant(false, 5)]).await;
    assert!(summary(&card).contains("6 of 7"), "{card}");
    assert!(
        row(&card, "oxygen saturation").contains("which SpO2 scale applies is not known"),
        "{card}"
    );
    assert!(!card.to_string().contains("scale 1 was used"), "{card}");

    // Every parameter is scored, but the person may be pregnant. What is already serious stays loud.
    let card = ask(&[scale()]).await;
    assert_eq!(
        summary(&card),
        "NEWS2 is incomplete (pregnancy not known) but at least 5: medium risk or more"
    );
    assert_eq!(card["indicator"], "warning");

    // Both are there: the rest of the list is older.
    let card = ask(&[scale(), pregnant(false, 5)]).await;
    assert!(summary(&card).starts_with("NEWS2 is 5:"), "{card}");
}

#[tokio::test]
async fn children_and_pregnancy_are_not_scored() {
    let mut body = patient_view(&normal());
    body["prefetch"]["patient"]["birthDate"] = json!("2020-01-01");
    let (_, answer) = news2(&body).await;
    assert!(summary(&answer["cards"][0]).contains("under 16"));
    let mut set = normal();
    set.push(observation(
        LOCAL,
        "pregnant",
        50_000,
        ("valueBoolean", json!(true)),
    ));
    assert!(summary(&news2_card(&set).await).contains("pregnancy"));
}

#[tokio::test]
async fn a_pregnancy_that_is_recorded_but_cannot_be_read_gives_no_total() {
    let date_only = {
        let mut o = pregnant(true, 5);
        o["effectiveDateTime"] = json!("2026-09-01");
        o
    };
    let period = {
        let mut o = pregnant(true, 5);
        o.as_object_mut().unwrap().remove("effectiveDateTime");
        o["effectivePeriod"] = json!({"start": "2026-09-01"});
        o
    };
    let worded = observation(LOCAL, "pregnant", 5, ("valueString", json!("yes")));
    let cases = [vec![date_only], vec![period], vec![worded], {
        let first = pregnant(true, 5);
        let mut second = pregnant(false, 5);
        second["effectiveDateTime"] = first["effectiveDateTime"].clone();
        vec![first, second]
    }];
    for records in cases {
        let mut set = normal();
        set.extend(records.clone());
        let card = news2_card(&set).await;
        assert_eq!(
            summary(&card),
            "NEWS2 is incomplete (pregnancy not known), so there is no score",
            "{records:?}"
        );
        assert!(!card.to_string().contains("is not recorded"), "{card}");
        assert!(card.to_string().contains("cannot be read"), "{card}");
    }
}

/// Somebody chose a scale, and it cannot be used: the card must not say that nobody did.
#[tokio::test]
async fn a_scale_that_is_recorded_but_cannot_be_used_is_not_called_unrecorded() {
    let clash = {
        let first = local("spo2-scale", "1", 5);
        let mut second = local("spo2-scale", "2", 5);
        second["effectiveDateTime"] = first["effectiveDateTime"].clone();
        vec![first, second]
    };
    for records in [vec![local("spo2-scale", "3", 5)], clash] {
        let mut set = normal();
        set.extend(records.clone());
        let card = news2_card(&set).await;
        let row = row(&card, "oxygen saturation");
        assert!(
            row.contains("SpO2 scale cannot be read"),
            "{records:?}: {card}"
        );
        assert!(!row.contains("not recorded"), "{card}");
        assert!(!card.to_string().contains("scale 1 was used"), "{card}");
    }
}

#[tokio::test]
async fn data_about_another_patient_stops_everything() {
    let mut body = patient_view(&normal());
    body["prefetch"]["patient"]["id"] = json!("p2");
    assert_eq!(news2(&body).await.0, StatusCode::UNPROCESSABLE_ENTITY);
    let mut set = normal();
    set[6]["subject"]["reference"] = json!("Patient/p2");
    let (status, answer) = news2(&patient_view(&set)).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        !answer.to_string().contains("p2"),
        "a refusal does not repeat an identifier"
    );
}

#[tokio::test]
async fn absent_prefetch_is_412_and_null_is_no_data() {
    let mut body = patient_view(&[]);
    body["prefetch"]["observations"] = Value::Null;
    assert_eq!(news2(&body).await, (StatusCode::OK, json!({"cards": []})));
    body["prefetch"]["observations"] = json!({"resourceType": "OperationOutcome"});
    assert_eq!(news2(&body).await.0, StatusCode::PRECONDITION_FAILED);
    body["prefetch"]
        .as_object_mut()
        .unwrap()
        .remove("observations");
    assert_eq!(news2(&body).await.0, StatusCode::PRECONDITION_FAILED);
}

#[tokio::test]
async fn a_wrong_hook_context_service_or_body_is_refused() {
    let good = patient_view(&normal());
    let mut body = good.clone();
    body["hook"] = json!("order-sign");
    assert_eq!(news2(&body).await.0, StatusCode::BAD_REQUEST);
    let mut body = good.clone();
    body["context"].as_object_mut().unwrap().remove("userId");
    assert_eq!(news2(&body).await.0, StatusCode::BAD_REQUEST);
    let mut body = good.clone();
    body["hookInstance"] = json!("not-a-uuid");
    assert_eq!(news2(&body).await.0, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        post("/cds-services/none", &good).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(get("/nothing").await.0, StatusCode::NOT_FOUND);
}

fn order(code: Option<&str>, name: &str) -> Value {
    let mut concept = json!({"text": name});
    if let Some(code) = code {
        concept["coding"] = json!([{"system": "http://example.org/drugs", "code": code}]);
    }
    json!({
        "resourceType": "MedicationRequest", "status": "draft", "intent": "order",
        "subject": {"reference": "Patient/p1"}, "medicationCodeableConcept": concept
    })
}

fn allergy(code: &str, clinical: &str, verification: &str) -> Value {
    json!({
        "resourceType": "AllergyIntolerance", "patient": {"reference": "Patient/p1"},
        "clinicalStatus": {"coding": [{"system": "http://example.org/clinical", "code": clinical}]},
        "verificationStatus": {"coding": [{"system": "http://example.org/verification", "code": verification}]},
        "code": {"coding": [{"system": "http://example.org/drugs", "code": code}]}
    })
}

async fn sign(orders: &[Value], allergies: &Value) -> (StatusCode, Value) {
    let body = json!({
        "hook": "order-sign", "hookInstance": "d1577c69-dfbe-44ad-ba6d-3e05e953b2ea",
        "context": {"userId": "Practitioner/1", "patientId": "p1", "draftOrders": bundle(orders)},
        "prefetch": {"allergies": allergies}
    });
    post("/cds-services/allergy-same-code-order-sign", &body).await
}

#[tokio::test]
async fn an_order_with_the_code_of_a_standing_allergy_is_critical() {
    for verification in ["confirmed", "unconfirmed"] {
        let recorded = bundle(&[allergy("a", "active", verification)]);
        let (_, body) = sign(
            &[order(Some("a"), "Madeupicillin"), order(Some("b"), "Other")],
            &recorded,
        )
        .await;
        assert_eq!(body["cards"].as_array().unwrap().len(), 1);
        assert_eq!(body["cards"][0]["indicator"], "critical");
        assert!(summary(&body["cards"][0]).contains("Madeupicillin"));
    }
}

#[tokio::test]
async fn a_refuted_or_resolved_allergy_does_not_warn() {
    for (clinical, verification) in [
        ("active", "refuted"),
        ("resolved", "confirmed"),
        ("inactive", "confirmed"),
    ] {
        let (_, body) = sign(
            &[order(Some("a"), "x")],
            &bundle(&[allergy("a", clinical, verification)]),
        )
        .await;
        assert_eq!(body, json!({"cards": []}), "{clinical} {verification}");
    }
}

#[tokio::test]
async fn an_allergy_entered_in_error_does_not_establish_an_allergy_status() {
    let mistake = || allergy("a", "active", "entered-in-error");
    let (_, body) = sign(&[order(Some("a"), "x")], &bundle(&[mistake(), mistake()])).await;
    assert_eq!(body["cards"].as_array().unwrap().len(), 1);
    assert_eq!(body["cards"][0]["indicator"], "warning");
    assert_eq!(
        summary(&body["cards"][0]),
        "No allergy status is recorded for this patient"
    );
    // Beside an entry that somebody did establish, the mistake changes nothing.
    for other in [
        allergy("b", "active", "confirmed"),
        allergy("b", "active", "refuted"),
    ] {
        let (_, body) = sign(&[order(Some("a"), "x")], &bundle(&[mistake(), other])).await;
        assert_eq!(body, json!({"cards": []}));
    }
}

#[tokio::test]
async fn what_could_not_be_compared_is_said() {
    let (_, body) = sign(&[order(Some("a"), "x")], &Value::Null).await;
    assert_eq!(
        summary(&body["cards"][0]),
        "No allergy status is recorded for this patient"
    );
    let recorded = bundle(&[allergy("b", "active", "confirmed")]);
    let (_, body) = sign(&[order(None, "free text")], &recorded).await;
    assert!(summary(&body["cards"][0]).starts_with("Not checked"));
    let mut uncoded = allergy("b", "active", "confirmed");
    uncoded["code"] = json!({"text": "something"});
    let (_, body) = sign(&[order(Some("a"), "x")], &bundle(&[uncoded])).await;
    assert!(summary(&body["cards"][0]).contains("no code"));
}

/// H-005: a code that says "unknown", or a blank one, is not a substance. It matches nothing, and the reader is told.
#[tokio::test]
async fn a_code_that_names_no_substance_is_said_to_be_not_compared() {
    let null_flavor = "http://terminology.hl7.org/CodeSystem/v3-NullFlavor";
    for (system, code) in [(null_flavor, "UNK"), ("http://example.org/drugs", " ")] {
        let concept = json!({"text": "something", "coding": [{"system": system, "code": code}]});
        let mut unnamed = allergy("b", "active", "confirmed");
        unnamed["code"] = concept.clone();
        let mut vague = order(None, "x");
        vague["medicationCodeableConcept"] = concept;
        let (_, body) = sign(&[order(Some("a"), "x"), vague], &bundle(&[unnamed])).await;
        let cards = body["cards"].as_array().unwrap();
        assert_eq!(cards.len(), 2, "{body}");
        assert!(summary(&cards[0]).starts_with("Not checked"), "{body}");
        assert!(
            summary(&cards[1]).ends_with("not compared with the order: 1"),
            "{body}"
        );
        assert!(cards.iter().all(|c| c["indicator"] == "info"), "{body}");
    }
}

#[tokio::test]
async fn part_of_an_allergy_list_is_refused() {
    let mut recorded = bundle(&[allergy("b", "active", "confirmed")]);
    recorded["link"] = json!([{"relation": "next", "url": "https://ehr.example/next"}]);
    assert_eq!(
        sign(&[order(Some("a"), "x")], &recorded).await.0,
        StatusCode::PRECONDITION_FAILED
    );
}

#[tokio::test]
async fn feedback_is_appended_without_the_comment_and_refused_whole_when_wrong() {
    let path = std::env::temp_dir().join(format!("cds-feedback-{}.jsonl", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let to = "/cds-services/news2-patient-view/feedback";
    let good = json!({
        "card": "9368d37b-283f-44a0-93ea-547cebab93ed", "outcome": "overridden",
        "overrideReason": {"reason": {"code": "already-known", "system": "urn:x"}, "userComment": "Mr Invented"},
        "outcomeTimestamp": "2026-12-11T00:00:00Z"
    });
    let mut accepted = good.clone();
    accepted["outcome"] = json!("accepted");
    let mut local_time = good.clone();
    local_time["outcomeTimestamp"] = json!("2026-12-11T00:00:00+01:00");
    for wrong in [
        json!([good, accepted]),
        json!([good, local_time]),
        json!([]),
    ] {
        let (status, _) = send(
            router(Some(path.clone())),
            json_request(to, &json!({"feedback": wrong})),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
    assert!(!path.exists(), "nothing is kept from a refused call");
    for _ in 0..2 {
        let (status, _) = send(
            router(Some(path.clone())),
            json_request(to, &json!({"feedback": [good]})),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
    }
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(text.lines().count(), 2);
    assert!(
        text.contains("already-known")
            && text.contains("\"had_comment\":true")
            && !text.contains("Invented")
    );
    assert_eq!(
        post(to, &json!({"feedback": [good]})).await.0,
        StatusCode::NOT_IMPLEMENTED
    );
}

#[tokio::test]
async fn the_native_api_scores_lists_sources_and_evaluates_a_rule() {
    let (_, scored) = post("/api/news2", &json!({"age_years": 40, "pulse": 140})).await;
    assert_eq!(
        (&scored["total"], &scored["at_least"]),
        (&Value::Null, &json!(3))
    );
    assert_eq!(
        post("/api/news2", &json!({"puls": 140})).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let (_, known) = get("/api/knowledge").await;
    for k in known.as_array().unwrap() {
        for field in ["label", "citation", "url", "limits"] {
            assert!(!k["source"][field].as_str().unwrap().is_empty());
        }
        assert_eq!(
            k["source"]["reviewed_by"],
            Value::Null,
            "nobody has reviewed anything yet"
        );
    }
    let facts = json!({
        "example-analyte": {"number": 11, "unit": "mmol/L", "age_minutes": 1}, "example-exemption": {"flag": false}
    });
    assert_eq!(
        post("/api/rules/example-analyte-high/evaluate", &facts)
            .await
            .1["fires"],
        json!(true)
    );
    assert_eq!(
        post("/api/rules/none/evaluate", &facts).await.0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn the_native_api_is_versioned_by_header() {
    for (version, expected) in [("1", StatusCode::OK), ("2", StatusCode::NOT_ACCEPTABLE)] {
        let request = Request::get("/api/knowledge")
            .header("accepts-version", version)
            .body(Body::empty())
            .unwrap();
        assert_eq!(send(router(None), request).await.0, expected);
    }
}

#[test]
fn it_listens_on_this_machine_only() {
    let with = |bind: &'static str| {
        Config::from_lookup(move |n| (n == "CDS_BIND").then(|| bind.to_owned()))
    };
    assert!(with("127.0.0.1:9000").is_ok() && with("[::1]:9000").is_ok());
    assert!(
        with("0.0.0.0:1251").is_err() && with("[::]:1251").is_err() && with("localhost").is_err()
    );
    assert_eq!(
        Config::from_lookup(|_| None).unwrap().bind.to_string(),
        "127.0.0.1:1251"
    );
}

#[tokio::test]
async fn a_page_of_another_site_can_neither_write_nor_read() {
    let body = json!({"pulse": 70});
    let mut request = json_request("/api/news2", &body);
    request
        .headers_mut()
        .insert("sec-fetch-site", "cross-site".parse().unwrap());
    assert_eq!(send(router(None), request).await.0, StatusCode::FORBIDDEN);

    let request = Request::get("/api/knowledge")
        .header(header::ORIGIN, "https://example.com")
        .body(Body::empty())
        .unwrap();
    let response = router(None).oneshot(request).await.unwrap();
    assert!(
        !response
            .headers()
            .contains_key("access-control-allow-origin")
    );
}

#[tokio::test]
async fn every_refusal_is_a_problem_that_does_not_repeat_the_body() {
    let secret = "Zebedee";
    let wrong = json_request("/api/news2", &json!({"pulse": secret}));
    let broken = Request::post("/api/news2")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(secret))
        .unwrap();
    let untyped = Request::post("/api/news2")
        .body(Body::from(secret))
        .unwrap();
    let large = json_request("/api/news2", &json!({"pulse": "x".repeat(2_100_000)}));
    let method = Request::delete("/cds-services")
        .body(Body::empty())
        .unwrap();
    for (request, status) in [
        (wrong, 422),
        (broken, 400),
        (untyped, 415),
        (large, 413),
        (method, 405),
    ] {
        let response = router(None).oneshot(request).await.unwrap();
        assert_eq!(response.status().as_u16(), status);
        assert_eq!(
            response.headers()["content-type"],
            "application/problem+json"
        );
        assert_eq!(response.headers()["x-content-type-options"], "nosniff");
        assert!(response.headers().contains_key("x-request-id"));
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        assert!(!String::from_utf8(bytes.to_vec()).unwrap().contains(secret));
    }
}

#[tokio::test]
async fn the_answer_says_which_version_served_it_and_health_answers() {
    let response = router(None)
        .oneshot(Request::get("/api/knowledge").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.headers()["accepts-version"], "1.0");
    assert_eq!(get("/_health/live").await.0, StatusCode::OK);
    assert_eq!(get("/_health/ready").await.0, StatusCode::OK);
}

#[tokio::test]
async fn the_site_names_its_clinical_safety_officer_or_says_there_is_none() {
    assert_eq!(
        get("/api/site").await.1,
        json!({"clinical_safety_officer": null})
    );

    let read = |name: &str| {
        let name = name.to_owned();
        Config::from_lookup(move |k| (k == "CDS_CLINICAL_SAFETY_OFFICER").then(|| name.clone()))
    };
    assert_eq!(read("  ").unwrap().clinical_safety_officer, None);
    assert!(read("Dr A\nExample").is_err());
    assert!(read(&"x".repeat(201)).is_err());
    let named = app::router(read(" Dr A Example ").unwrap()).unwrap();
    let request = Request::get("/api/site").body(Body::empty()).unwrap();
    assert_eq!(
        send(named, request).await.1,
        json!({"clinical_safety_officer": "Dr A Example"})
    );
}

#[tokio::test]
async fn each_level_of_consciousness_is_read_as_itself() {
    // Each but alert scores 3, and a code this service does not know scores nothing.
    for (code, score) in [
        ("alert", "| 0 |"),
        ("confusion", "| 3 |"),
        ("voice", "| 3 |"),
        ("pain", "| 3 |"),
        ("unresponsive", "| 3 |"),
        ("drowsy", "no value this service knows"),
    ] {
        let mut set = normal();
        set[5] = local("acvpu", code, 10);
        let card = news2_card(&set).await;
        assert!(
            row(&card, "consciousness").contains(score),
            "{code}: {card}"
        );
    }
}

#[tokio::test]
async fn a_reading_that_is_a_limit_and_not_a_value_is_not_scored() {
    let mut set = normal();
    set[1]["valueQuantity"]["comparator"] = json!("<");
    let card = news2_card(&set).await;
    assert!(
        row(&card, "oxygen saturation").contains("a limit, not a value"),
        "{card}"
    );
    assert!(summary(&card).contains("incomplete"), "{card}");
}

#[tokio::test]
async fn scale_1_when_recorded_is_scale_1() {
    // 93% on air is 2 on scale 1 and 0 on scale 2.
    let mut set = normal();
    set[1] = vital("2708-6", 93.0, "%", 10);
    set.push(local("spo2-scale", "1", 10));
    let card = news2_card(&set).await;
    assert!(row(&card, "oxygen saturation").contains("| 2 |"), "{card}");
}

#[tokio::test]
async fn an_order_or_an_allergy_of_another_patient_stops_everything() {
    let mine = order(Some("a"), "Madeupicillin");
    let recorded = allergy("a", "active", "confirmed");
    let mut their_order = mine.clone();
    their_order["subject"]["reference"] = json!("Patient/p2");
    let mut their_allergy = recorded.clone();
    their_allergy["patient"]["reference"] = json!("Patient/p2");
    for (orders, allergies) in [
        (
            vec![mine.clone(), their_order],
            bundle(std::slice::from_ref(&recorded)),
        ),
        (vec![mine], bundle(&[recorded.clone(), their_allergy])),
    ] {
        let (status, body) = sign(&orders, &allergies).await;
        assert!(status.is_client_error(), "{status} {body}");
        assert_eq!(body.get("cards"), None);
    }
    let (status, body) = sign(&[], &bundle(&[recorded])).await;
    assert_eq!((status, &body["cards"]), (StatusCode::OK, &json!([])));
}

#[tokio::test]
async fn feedback_that_could_not_be_written_is_not_called_stored() {
    // A directory cannot be opened for appending.
    let (status, body) = send(
        router(Some(std::env::temp_dir())),
        json_request(
            "/cds-services/news2-patient-view/feedback",
            &json!({"feedback": [{
                "card": "9368d37b-283f-44a0-93ea-547cebab93ed", "outcome": "overridden",
                "outcomeTimestamp": "2026-12-11T00:00:00Z"
            }]}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(body.to_string().contains("not stored"), "{body}");
}

#[tokio::test]
async fn a_record_of_not_being_pregnant_that_has_lapsed_is_not_called_absent() {
    let with = |minutes: i64| {
        let mut body = patient_view(&normal());
        body["prefetch"]["standing"] = bundle(&[pregnant(false, minutes)]);
        body
    };
    let (_, lapsed) = news2(&with(721)).await;
    let text = lapsed.to_string();
    assert!(text.contains("over 12 hours old"), "{text}");
    assert!(!text.contains("is not recorded"), "{text}");
    let (_, current) = news2(&with(719)).await;
    let text = current.to_string();
    assert!(!text.contains("over 12 hours old"), "{text}");
    assert!(!text.contains("is not recorded"), "{text}");
}

#[tokio::test]
async fn one_reading_sent_twice_in_two_spellings_is_one_reading() {
    let mut set = normal();
    let mut twin = set[0].clone();
    twin["valueQuantity"]["value"] = json!(16);
    twin["valueQuantity"]["unit"] = json!("breaths/min");
    set.push(twin);
    let mut awake = set[5].clone();
    awake["valueCodeableConcept"]["coding"][0]["display"] = json!("Alert");
    set.push(awake);
    let card = news2_card(&set).await;
    assert!(summary(&card).starts_with("NEWS2 is 0"), "{card}");
    let mut other = set[0].clone();
    other["valueQuantity"]["value"] = json!(17);
    set.push(other);
    let card = news2_card(&set).await;
    assert!(
        card.to_string().contains("two different readings"),
        "{card}"
    );
}

#[tokio::test]
async fn a_drug_code_recorded_under_the_reaction_is_compared() {
    let mut recorded = allergy("class", "active", "confirmed");
    recorded["code"] = json!({"text": "penicillins"});
    recorded["reaction"] =
        json!([{"substance": {"coding": [{"system": "http://example.org/drugs", "code": "a"}]}}]);
    let (_, body) = sign(
        &[order(Some("a"), "Madeupicillin")],
        &bundle(&[recorded.clone()]),
    )
    .await;
    assert_eq!(body["cards"].as_array().unwrap().len(), 1, "{body}");
    assert_eq!(body["cards"][0]["indicator"], "critical", "{body}");
    recorded["verificationStatus"]["coding"][0]["code"] = json!("refuted");
    let (_, body) = sign(&[order(Some("a"), "x")], &bundle(&[recorded])).await;
    assert_eq!(body, json!({"cards": []}));
}
