//! ADT movements that must be refused, and leave the beds as they were: a transfer to the bed already held,
//! to a bed someone else holds, a transfer or its cancellation for an admission that has no bed or no transfer.
//! Needs PostgreSQL: `cargo test -- --ignored`.
use crate::common;
use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use patient_administration_system::models::Address;
use patient_administration_system::models::facility::{Bed, Facility, Room, Ward};
use tower::ServiceExt;
use uuid::Uuid;

async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    body: &str,
) -> (StatusCode, serde_json::Value) {
    let r = app
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .header("content-type", "application/json")
                .header("if-match", "*")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = r.status();
    let v = serde_json::from_slice(&to_bytes(r.into_body(), 1 << 20).await.unwrap())
        .unwrap_or_default();
    (status, v)
}

fn text<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_string(v).unwrap()
}

/// A ward with `n` free beds, as bed ids.
async fn beds(app: &Router, n: usize) -> Vec<Uuid> {
    let unique = Uuid::new_v4().simple().to_string();
    let facility = Facility::new("F".into(), format!("F{unique}"), Address::default());
    call(app, "POST", "/api/facilities", &text(&facility)).await;
    let ward = Ward::new(facility.id, "W".into(), format!("W{unique}"), 8);
    call(app, "POST", "/api/wards", &text(&ward)).await;
    let room = Room::new(ward.id, "R".into(), format!("R{unique}"));
    call(app, "POST", "/api/rooms", &text(&room)).await;
    let mut out = Vec::new();
    for i in 0..n {
        let bed = Bed::new(room.id, format!("B{i}"), format!("B{i}{unique}"));
        call(app, "POST", "/api/beds", &text(&bed)).await;
        out.push(bed.id);
    }
    out
}

async fn admit(app: &Router, bed: Uuid) -> String {
    let body = serde_json::json!({ "person_id": Uuid::new_v4(), "bed_id": bed }).to_string();
    let (status, v) = call(app, "POST", "/api/admissions", &body).await;
    assert_eq!(status, StatusCode::OK, "{v}");
    v["data"]["admission"]["id"].as_str().unwrap().to_string()
}

#[tokio::test]
#[ignore = "needs PostgreSQL"]
async fn a_transfer_to_the_same_bed_or_to_a_held_bed_is_refused() {
    let s = common::build_state(&common::database_url().unwrap()).await;
    let app = patient_administration_system::api::rest::router(s);
    let b = beds(&app, 3).await;
    let a = admit(&app, b[0]).await;
    let other = admit(&app, b[1]).await;
    let to = |bed: Uuid| serde_json::json!({ "new_bed_id": bed }).to_string();

    let (status, v) = call(
        &app,
        "POST",
        &format!("/api/admissions/{a}/transfer"),
        &to(b[0]),
    )
    .await;
    assert!(
        status.is_client_error() && status != StatusCode::CONFLICT,
        "{status} {v}"
    );
    assert!(v.to_string().contains("same bed"), "{v}");

    let (status, v) = call(
        &app,
        "POST",
        &format!("/api/admissions/{a}/transfer"),
        &to(b[1]),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert!(v.to_string().contains("not available"), "{v}");

    // Nothing moved: the patient is still in their own bed and a transfer to the free one works.
    let (status, v) = call(
        &app,
        "POST",
        &format!("/api/admissions/{a}/transfer"),
        &to(b[2]),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let _ = other;
}

#[tokio::test]
#[ignore = "needs PostgreSQL"]
async fn a_transfer_or_its_cancellation_with_nothing_to_move_is_not_found() {
    let s = common::build_state(&common::database_url().unwrap()).await;
    let app = patient_administration_system::api::rest::router(s);
    let b = beds(&app, 2).await;
    let a = admit(&app, b[0]).await;

    // No transfer has been made, so there is none to cancel.
    let (status, v) = call(
        &app,
        "POST",
        &format!("/api/admissions/{a}/cancel-transfer"),
        "{}",
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{v}");
    assert!(v.to_string().contains("no transfer to cancel"), "{v}");

    // Once discharged the admission holds no bed, so neither a transfer nor a cancellation has anything to act on.
    let (status, v) = call(
        &app,
        "POST",
        &format!("/api/admissions/{a}/discharge"),
        "{}",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
    let body = serde_json::json!({ "new_bed_id": b[1] }).to_string();
    let (status, v) = call(
        &app,
        "POST",
        &format!("/api/admissions/{a}/transfer"),
        &body,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{v}");
    assert!(v.to_string().contains("no active bed assignment"), "{v}");
    let (status, v) = call(
        &app,
        "POST",
        &format!("/api/admissions/{a}/cancel-transfer"),
        "{}",
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{v}");
}

async fn try_admit(app: &Router, person: Uuid, bed: Uuid) -> (StatusCode, serde_json::Value) {
    let body = serde_json::json!({ "person_id": person, "bed_id": bed }).to_string();
    call(app, "POST", "/api/admissions", &body).await
}

/// The beds a person is in now.
async fn beds_of(s: &patient_administration_system::api::rest::AppState, person: Uuid) -> i64 {
    use patient_administration_system::db::row::RowExt;
    use patient_administration_system::db::sql::{Conn, Stmt};
    s.db.one(Stmt::new(
        "SELECT count(*) AS n FROM bed_assignments b JOIN encounters e ON e.id = b.encounter_id \
         WHERE e.person_id = $1 AND b.released_at IS NULL",
        [person.into()],
    ))
    .await
    .unwrap()
    .unwrap()
    .col("n")
    .unwrap()
}

/// AD-11, FR-262.
#[tokio::test]
#[ignore = "needs PostgreSQL"]
async fn a_patient_who_is_in_a_bed_is_not_admitted_to_another() {
    use patient_administration_system::db::repositories::{
        audit::UserContext, encounter::EncounterRepository,
    };
    use patient_administration_system::models::encounter::{Encounter, EncounterClass};
    let s = common::build_state(&common::database_url().unwrap()).await;
    let app = patient_administration_system::api::rest::router(s.clone());
    let b = beds(&app, 2).await;
    let person = Uuid::new_v4();
    let (status, v) = try_admit(&app, person, b[0]).await;
    assert_eq!(status, StatusCode::OK, "{v}");

    let (status, v) = try_admit(&app, person, b[1]).await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert!(v.to_string().contains("already admitted"), "{v}");

    // Nor from a clinic or the emergency department (ADT^A06).
    let mut visit = Encounter::new(person, EncounterClass::Outpatient);
    visit.status = patient_administration_system::models::encounter::EncounterStatus::Arrived;
    EncounterRepository::create(&s.db, &visit).await.unwrap();
    let refused = s
        .adt
        .change_to_inpatient(person, b[1], None, &UserContext::system())
        .await;
    assert!(
        matches!(&refused, Err(e) if e.to_string().contains("already admitted")),
        "{refused:?}"
    );
    assert_eq!(beds_of(&s, person).await, 1);

    // The bed they were refused is still free.
    let (status, v) = try_admit(&app, Uuid::new_v4(), b[1]).await;
    assert_eq!(status, StatusCode::OK, "{v}");
}

/// AD-11, FR-262.
#[tokio::test]
#[ignore = "needs PostgreSQL"]
async fn one_patient_admitted_to_two_beds_at_once_gets_one() {
    let s = common::build_state(&common::database_url().unwrap()).await;
    let app = patient_administration_system::api::rest::router(s.clone());
    for _ in 0..4 {
        let b = beds(&app, 2).await;
        let person = Uuid::new_v4();
        let ((s1, v1), (s2, v2)) =
            tokio::join!(try_admit(&app, person, b[0]), try_admit(&app, person, b[1]));
        let mut got = [s1, s2];
        got.sort();
        assert_eq!(got, [StatusCode::OK, StatusCode::CONFLICT], "{v1} {v2}");
        assert_eq!(beds_of(&s, person).await, 1);
    }
}

/// AD-11, FR-262.
#[tokio::test]
#[ignore = "needs PostgreSQL"]
async fn a_discharge_is_not_undone_while_the_patient_is_in_another_bed() {
    let s = common::build_state(&common::database_url().unwrap()).await;
    let app = patient_administration_system::api::rest::router(s.clone());
    let b = beds(&app, 2).await;
    let person = Uuid::new_v4();
    let id = |v: &serde_json::Value| v["data"]["admission"]["id"].as_str().unwrap().to_string();
    let first = id(&try_admit(&app, person, b[0]).await.1);
    let post = |admission: &str, what: &str| {
        let uri = format!("/api/admissions/{admission}/{what}");
        let app = app.clone();
        async move { call(&app, "POST", &uri, "{}").await }
    };
    assert_eq!(post(&first, "discharge").await.0, StatusCode::OK);
    let (status, v) = try_admit(&app, person, b[1]).await;
    assert_eq!(status, StatusCode::OK, "readmitted: {v}");
    let second = id(&v);

    let (status, v) = post(&first, "cancel-discharge").await;
    assert_eq!(status, StatusCode::CONFLICT, "{v}");
    assert!(v.to_string().contains("already admitted"), "{v}");
    assert_eq!(beds_of(&s, person).await, 1);

    // Once they leave the second bed, the first discharge can be undone.
    assert_eq!(post(&second, "discharge").await.0, StatusCode::OK);
    let (status, v) = post(&first, "cancel-discharge").await;
    assert_eq!(status, StatusCode::OK, "{v}");
    assert_eq!(beds_of(&s, person).await, 1);
}
