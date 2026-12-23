//! Integration tests for the v0.44.0 Phase 3a inbound merge webhooks:
//! `POST /api/upstream/person-merged` and
//! `POST /api/upstream/worker-merged`.
//!
//! These tests do touch the DB — they exercise `upstream_inbox` dedupe
//! and audit_log writes — so they gate on `DATABASE_URL`. They run
//! against a freshly-migrated DB.

use crate::common;

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use hmac::{Hmac, KeyInit, Mac};
use serde_json::Value;
use sha2::Sha256;
use tower::ServiceExt;
use uuid::Uuid;

/// The tests below set and clear process-wide environment variables (the webhook
/// secrets). Cargo runs a binary's tests on parallel threads, so they take this
/// lock to run one at a time.
static ENV_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn body_json(resp: axum::response::Response) -> Value {
    let bytes = to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
    serde_json::from_slice(&bytes).unwrap_or(Value::Null)
}

fn sign(secret: &[u8], body: &[u8]) -> String {
    let mut mac = <Hmac<Sha256>>::new_from_slice(secret).unwrap();
    mac.update(body);
    format!(
        "sha256={}",
        mac.finalize()
            .into_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    )
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn test_person_merged_webhook_without_secret_returns_503() {
    let _env_guard = ENV_LOCK.lock().await;
    let Some(url) = common::database_url() else {
        return;
    };
    // SAFETY: tests are serial via cargo's per-binary process model; only
    // one test in this binary touches PERSON_SERVICE_WEBHOOK_SECRET
    // at a time.
    unsafe {
        std::env::remove_var("PERSON_SERVICE_WEBHOOK_SECRET");
    }
    let state = common::build_state(&url).await;
    let app = patient_administration_system::api::rest::router(state);

    let body = serde_json::json!({
        "source_id": Uuid::new_v4(),
        "target_id": Uuid::new_v4(),
    });
    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/upstream/person-merged")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&body).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn test_person_merged_webhook_wrong_signature_returns_401() {
    let _env_guard = ENV_LOCK.lock().await;
    let Some(url) = common::database_url() else {
        return;
    };
    unsafe {
        std::env::set_var("PERSON_SERVICE_WEBHOOK_SECRET", "right");
    }
    let state = common::build_state(&url).await;
    let app = patient_administration_system::api::rest::router(state);

    let body = serde_json::json!({
        "source_id": Uuid::new_v4(),
        "target_id": Uuid::new_v4(),
    });
    let body_bytes = serde_json::to_vec(&body).unwrap();
    let bad_sig = sign(b"wrong", &body_bytes);
    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/upstream/person-merged")
                .header("content-type", "application/json")
                .header("x-upstream-signature", bad_sig)
                .body(Body::from(body_bytes))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    let env = body_json(resp).await;
    assert_eq!(env["code"], serde_json::json!("unsigned_webhook"));
    unsafe {
        std::env::remove_var("PERSON_SERVICE_WEBHOOK_SECRET");
    }
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn test_person_merged_webhook_happy_path_applied_then_dedupe() {
    let _env_guard = ENV_LOCK.lock().await;
    let Some(url) = common::database_url() else {
        return;
    };
    unsafe {
        std::env::set_var("PERSON_SERVICE_WEBHOOK_SECRET", "shared");
    }
    let state = common::build_state(&url).await;

    // Two fresh PAS-owned ids; nothing else in the DB references them.
    let body = serde_json::json!({
        "source_id": Uuid::new_v4(),
        "target_id": Uuid::new_v4(),
        "event_id": Uuid::new_v4(),
    });
    let body_bytes = serde_json::to_vec(&body).unwrap();
    let sig = sign(b"shared", &body_bytes);

    // First call — applied.
    let resp = patient_administration_system::api::rest::router(state.clone())
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/upstream/person-merged")
                .header("content-type", "application/json")
                .header("x-upstream-signature", &sig)
                .body(Body::from(body_bytes.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let env = body_json(resp).await;
    assert_eq!(env["data"]["applied"], Value::Bool(true));

    // Second call with the same body — duplicate (idempotent).
    let resp = patient_administration_system::api::rest::router(state.clone())
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/upstream/person-merged")
                .header("content-type", "application/json")
                .header("x-upstream-signature", &sig)
                .body(Body::from(body_bytes))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let env = body_json(resp).await;
    assert_eq!(env["data"]["applied"], Value::Bool(false));
    assert_eq!(env["data"]["reason"], serde_json::json!("duplicate"));

    unsafe {
        std::env::remove_var("PERSON_SERVICE_WEBHOOK_SECRET");
    }
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn test_person_merged_self_merge_returns_400() {
    let _env_guard = ENV_LOCK.lock().await;
    let Some(url) = common::database_url() else {
        return;
    };
    unsafe {
        std::env::set_var("PERSON_SERVICE_WEBHOOK_SECRET", "shared");
    }
    let state = common::build_state(&url).await;
    let app = patient_administration_system::api::rest::router(state);
    let same = Uuid::new_v4();
    let body = serde_json::json!({ "source_id": same, "target_id": same });
    let body_bytes = serde_json::to_vec(&body).unwrap();
    let sig = sign(b"shared", &body_bytes);
    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/upstream/person-merged")
                .header("content-type", "application/json")
                .header("x-upstream-signature", sig)
                .body(Body::from(body_bytes))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    unsafe {
        std::env::remove_var("PERSON_SERVICE_WEBHOOK_SECRET");
    }
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn test_worker_merged_webhook_happy_path() {
    let _env_guard = ENV_LOCK.lock().await;
    let Some(url) = common::database_url() else {
        return;
    };
    unsafe {
        std::env::set_var("WORKER_SERVICE_WEBHOOK_SECRET", "wsecret");
    }
    let state = common::build_state(&url).await;
    let body = serde_json::json!({
        "source_id": Uuid::new_v4(),
        "target_id": Uuid::new_v4(),
        "event_id": Uuid::new_v4(),
    });
    let body_bytes = serde_json::to_vec(&body).unwrap();
    let sig = sign(b"wsecret", &body_bytes);
    let resp = patient_administration_system::api::rest::router(state)
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/upstream/worker-merged")
                .header("content-type", "application/json")
                .header("x-upstream-signature", sig)
                .body(Body::from(body_bytes))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let env = body_json(resp).await;
    assert_eq!(env["data"]["applied"], Value::Bool(true));
    unsafe {
        std::env::remove_var("WORKER_SERVICE_WEBHOOK_SECRET");
    }
}

async fn post_webhook(
    app: &axum::Router,
    path: &str,
    body: &[u8],
    signature: Option<&str>,
    event_header: Option<&str>,
) -> (StatusCode, Value) {
    let mut b = Request::builder()
        .method("POST")
        .uri(path)
        .header("content-type", "application/json");
    if let Some(s) = signature {
        b = b.header("x-upstream-signature", s);
    }
    if let Some(e) = event_header {
        b = b.header("x-upstream-event-id", e);
    }
    let resp = app
        .clone()
        .oneshot(b.body(Body::from(body.to_vec())).unwrap())
        .await
        .unwrap();
    let st = resp.status();
    (st, body_json(resp).await)
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn the_worker_webhook_refuses_what_it_cannot_trust_and_ignores_a_replay() {
    let _env_guard = ENV_LOCK.lock().await;
    let url = common::database_url().unwrap();
    let app = patient_administration_system::api::rest::router(common::build_state(&url).await);
    let path = "/api/upstream/worker-merged";
    let body = serde_json::to_vec(&serde_json::json!({
        "source_id": Uuid::new_v4(), "target_id": Uuid::new_v4()
    }))
    .unwrap();

    // No secret configured: refused outright.
    unsafe { std::env::remove_var("WORKER_SERVICE_WEBHOOK_SECRET") };
    let (st, _) = post_webhook(&app, path, &body, Some(&sign(b"s", &body)), None).await;
    assert!(st.is_server_error(), "{st}");

    unsafe { std::env::set_var("WORKER_SERVICE_WEBHOOK_SECRET", "wsecret") };
    // Every way a signature can be wrong is a 401.
    for bad in [
        None,
        Some("deadbeef"),
        Some("sha256=zz"),
        Some("sha256=abc"),
        Some("sha256=00"),
    ] {
        let (st, _) = post_webhook(&app, path, &body, bad, None).await;
        assert_eq!(st, StatusCode::UNAUTHORIZED, "{bad:?}");
    }
    let wrong = sign(b"other", &body);
    let (st, _) = post_webhook(&app, path, &body, Some(&wrong), None).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    // Signed, but not a merge: malformed, and a merge of a record into itself.
    let junk = b"not json".to_vec();
    let (st, _) = post_webhook(&app, path, &junk, Some(&sign(b"wsecret", &junk)), None).await;
    assert!(st.is_client_error());
    let same = Uuid::new_v4();
    let selfmerge =
        serde_json::to_vec(&serde_json::json!({"source_id": same, "target_id": same})).unwrap();
    let (st, _) = post_webhook(
        &app,
        path,
        &selfmerge,
        Some(&sign(b"wsecret", &selfmerge)),
        None,
    )
    .await;
    assert!(st.is_client_error());

    // Without an event id the pair makes one, so the same message twice is applied once; an id in the header
    // wins over the pair's, so the same pair under a new header is a new event.
    let good = sign(b"wsecret", &body);
    let (st, v) = post_webhook(&app, path, &body, Some(&good), None).await;
    assert_eq!(
        (st, &v["data"]["applied"]),
        (StatusCode::OK, &Value::Bool(true))
    );
    let (_, v) = post_webhook(&app, path, &body, Some(&good), None).await;
    assert_eq!(v["data"]["applied"], Value::Bool(false));
    assert_eq!(v["data"]["reason"], "duplicate");
    let header_id = Uuid::new_v4().to_string();
    let (_, v) = post_webhook(&app, path, &body, Some(&good), Some(&header_id)).await;
    assert_eq!(v["data"]["applied"], Value::Bool(true));
    let (_, v) = post_webhook(&app, path, &body, Some(&good), Some(&header_id)).await;
    assert_eq!(v["data"]["applied"], Value::Bool(false));
    // A header that is there and is not an id is refused; it is not replaced by the pair's id (RCA-IN-2).
    let (st, v) = post_webhook(&app, path, &body, Some(&good), Some("not-a-uuid")).await;
    assert!(st.is_client_error(), "{st} {v}");
    assert!(v.to_string().contains("x-upstream-event-id"), "{v}");
    assert!(v["data"]["applied"].is_null(), "nothing was applied: {v}");

    unsafe { std::env::remove_var("WORKER_SERVICE_WEBHOOK_SECRET") };
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn a_merge_moves_the_rows_of_the_old_record_to_the_new_one_and_audits_it() {
    use patient_administration_system::db::row::RowExt;
    use patient_administration_system::db::sql::{Conn, Stmt};
    let _env_guard = ENV_LOCK.lock().await;
    let url = common::database_url().unwrap();
    let state = common::build_state(&url).await;
    let db = state.db.clone();
    let app = patient_administration_system::api::rest::router(state);
    unsafe {
        std::env::set_var("PERSON_SERVICE_WEBHOOK_SECRET", "psecret");
        std::env::set_var("WORKER_SERVICE_WEBHOOK_SECRET", "wsecret");
    }
    let (old_person, new_person) = (Uuid::new_v4(), Uuid::new_v4());
    let (old_worker, new_worker) = (Uuid::new_v4(), Uuid::new_v4());
    let appt = Uuid::new_v4();
    db.run(Stmt::new(
        "INSERT INTO appointments (id, person_id, worker_id, start_datetime, end_datetime, status, created_at, updated_at) \
         VALUES ($1,$2,$3, now() + interval '30 days', now() + interval '30 days 30 minutes', 'booked', now(), '2001-01-01Z')",
        [appt.into(), old_person.into(), old_worker.into()],
    ))
    .await
    .unwrap();
    // TSC-6: an adjustment moved to the surviving person is a change a Flag poll sees.
    let adj = Uuid::new_v4();
    db.run(Stmt::new(
        "INSERT INTO reasonable_adjustments (id, person_id, category, code, recorded_by, recorded_at, updated_at) \
         VALUES ($1, $2, 'physical_access', 'step_free', 'Receptionist', '2001-01-01Z', '2001-01-01Z')",
        [adj.into(), old_person.into()],
    ))
    .await
    .unwrap();

    let send = |path: &'static str, secret: &'static [u8], src: Uuid, dst: Uuid| {
        let app = app.clone();
        async move {
            let body = serde_json::to_vec(&serde_json::json!({"source_id": src, "target_id": dst}))
                .unwrap();
            post_webhook(&app, path, &body, Some(&sign(secret, &body)), None).await
        }
    };
    let (st, _) = send(
        "/api/upstream/person-merged",
        b"psecret",
        old_person,
        new_person,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = send(
        "/api/upstream/worker-merged",
        b"wsecret",
        old_worker,
        new_worker,
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let row = db
        .one(Stmt::new(
            "SELECT person_id, worker_id, updated_at > now() - interval '1 hour' AS fresh FROM appointments WHERE id = $1",
            [appt.into()],
        ))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.col::<Uuid>("person_id").unwrap(), new_person);
    assert_eq!(row.col::<Uuid>("worker_id").unwrap(), new_worker);
    assert!(
        row.col::<bool>("fresh").unwrap(),
        "TSC-6: the merge sets the moved appointment's updated_at"
    );
    let moved = db
        .one(Stmt::new(
            "SELECT person_id, updated_at > now() - interval '1 hour' AS fresh FROM reasonable_adjustments WHERE id = $1",
            [adj.into()],
        ))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(moved.col::<Uuid>("person_id").unwrap(), new_person);
    assert!(
        moved.col::<bool>("fresh").unwrap(),
        "the move sets updated_at"
    );
    for action in ["upstream_person_merged", "upstream_worker_merged"] {
        let n = db
            .count(Stmt::new(
                "SELECT count(*) AS n FROM audit_log WHERE action = $1 AND entity_id = ANY($2)",
                [action.into(), vec![old_person, old_worker].into()],
            ))
            .await
            .unwrap();
        assert!(n >= 1, "{action} is audited");
    }
    unsafe {
        std::env::remove_var("PERSON_SERVICE_WEBHOOK_SECRET");
        std::env::remove_var("WORKER_SERVICE_WEBHOOK_SECRET");
    }
}

/// TSC-6: a worker merge marks the rows it moves to the surviving worker as changed.
#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn a_worker_merge_marks_the_moved_appointment_changed() {
    use patient_administration_system::db::row::RowExt;
    use patient_administration_system::db::sql::{Conn, Stmt};
    let _env_guard = ENV_LOCK.lock().await;
    let state = common::build_state(&common::database_url().unwrap()).await;
    let db = state.db.clone();
    let app = patient_administration_system::api::rest::router(state);
    unsafe {
        std::env::set_var("WORKER_SERVICE_WEBHOOK_SECRET", "wsecret");
    }
    let (old_worker, new_worker, appt) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    db.run(Stmt::new(
        "INSERT INTO appointments (id, person_id, worker_id, start_datetime, end_datetime, status, created_at, updated_at) \
         VALUES ($1, $2, $3, now() + interval '30 days', now() + interval '30 days 30 minutes', 'booked', now(), '2001-01-01Z')",
        [appt.into(), Uuid::new_v4().into(), old_worker.into()],
    ))
    .await
    .unwrap();
    let body =
        serde_json::to_vec(&serde_json::json!({"source_id": old_worker, "target_id": new_worker}))
            .unwrap();
    let (st, _) = post_webhook(
        &app,
        "/api/upstream/worker-merged",
        &body,
        Some(&sign(b"wsecret", &body)),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let row = db
        .one(Stmt::new(
            "SELECT worker_id, updated_at > now() - interval '1 hour' AS fresh FROM appointments WHERE id = $1",
            [appt.into()],
        ))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(row.col::<Uuid>("worker_id").unwrap(), new_worker);
    assert!(
        row.col::<bool>("fresh").unwrap(),
        "the worker merge sets updated_at"
    );
    unsafe {
        std::env::remove_var("WORKER_SERVICE_WEBHOOK_SECRET");
    }
}

/// RCA-IN-2: an event-id header that is present and not an id is refused; it is not replaced by an id made up
/// from the body, which would let a bad header pass as a fresh event.
#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn a_webhook_event_id_header_that_is_not_an_id_is_refused() {
    let _env_guard = ENV_LOCK.lock().await;
    let Some(url) = common::database_url() else {
        return;
    };
    unsafe {
        std::env::set_var("PERSON_SERVICE_WEBHOOK_SECRET", "shared");
        std::env::set_var("WORKER_SERVICE_WEBHOOK_SECRET", "wsecret");
    }
    let state = common::build_state(&url).await;
    let body_bytes = serde_json::to_vec(&serde_json::json!({
        "source_id": Uuid::new_v4(),
        "target_id": Uuid::new_v4(),
    }))
    .unwrap();
    for (path, secret) in [
        ("/api/upstream/person-merged", &b"shared"[..]),
        ("/api/upstream/worker-merged", &b"wsecret"[..]),
    ] {
        let sig = sign(secret, &body_bytes);
        let resp = patient_administration_system::api::rest::router(state.clone())
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(path)
                    .header("content-type", "application/json")
                    .header("x-upstream-signature", &sig)
                    .header("x-upstream-event-id", "not-an-id")
                    .body(Body::from(body_bytes.clone()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = resp.status();
        let text = body_json(resp).await.to_string();
        assert!(
            status.is_client_error() && status != StatusCode::UNAUTHORIZED,
            "{path}: {status} {text}"
        );
        assert!(text.contains("x-upstream-event-id"), "{path}: {text}");
    }
    unsafe {
        std::env::remove_var("PERSON_SERVICE_WEBHOOK_SECRET");
        std::env::remove_var("WORKER_SERVICE_WEBHOOK_SECRET");
    }
}

/// AD-30: both people have a communication profile and refusals. The stricter answer is kept, and what differs waits for a person.
#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn a_merge_keeps_letter_only_interpreter_needs_and_refusals_and_asks_a_person_about_the_rest()
{
    use patient_administration_system::db::repositories::audit::UserContext;
    use patient_administration_system::db::row::RowExt;
    use patient_administration_system::db::sql::{Conn, Stmt};
    let _env_guard = ENV_LOCK.lock().await;
    let state = common::build_state(&common::database_url().unwrap()).await;
    let db = state.db.clone();
    let app = patient_administration_system::api::rest::router(state);
    unsafe {
        std::env::set_var("PERSON_SERVICE_WEBHOOK_SECRET", "psecret");
    }
    let merge = async |from: Uuid, to: Uuid| {
        let body =
            serde_json::to_vec(&serde_json::json!({"source_id": from, "target_id": to})).unwrap();
        let signature = sign(b"psecret", &body);
        let path = "/api/upstream/person-merged";
        let (status, answer) = post_webhook(&app, path, &body, Some(&signature), None).await;
        assert_eq!(status, StatusCode::OK, "{answer}");
    };

    let (old, new) = (Uuid::new_v4(), Uuid::new_v4());
    db.run(Stmt::new(
        "INSERT INTO patient_communication_profiles (person_id, mobile_e164, preferred_channel, accessibility_needs, \
           interpreter_kind, needs_reviewed_at, needs_reviewed_by) VALUES \
         ($1, '+447700900111', 'print', '{letter_only,large_print}', 'bsl', now(), 'Nurse'), \
         ($2, '+447700900222', 'sms', '{large_print,audio}', NULL, now(), 'Nurse')",
        [old.into(), new.into()],
    ))
    .await
    .unwrap();
    let subjects = [format!("person:{old}"), format!("person:{new}")];
    db.run(Stmt::new(
        "INSERT INTO message_kind_refusals (subject, kind, source, resumed_at) VALUES \
         ($1, 'survey', 'staff', NULL), ($1, 'experiment', 'staff', NULL), ($2, 'survey', 'staff', now())",
        [subjects[0].clone().into(), subjects[1].clone().into()],
    ))
    .await
    .unwrap();
    db.run(Stmt::new(
        "INSERT INTO whatsapp_optins (person_id, source, recorded_by, withdrawn_at) VALUES \
         ($1, 'portal', 'x', now()), ($2, 'portal', 'x', NULL)",
        [old.into(), new.into()],
    ))
    .await
    .unwrap();

    merge(old, new).await;

    assert!(
        patient_administration_system::contact::letter_only(&db, new)
            .await
            .unwrap(),
        "the person who asked for letters only still gets letters only"
    );
    let kept = db
        .one(Stmt::new(
            "SELECT mobile_e164, preferred_channel, accessibility_needs, interpreter_kind, needs_reviewed_at IS NULL AS to_review \
             FROM patient_communication_profiles WHERE person_id = $1",
            [new.into()],
        ))
        .await
        .unwrap()
        .unwrap();
    let mut needs: Vec<String> = kept.col("accessibility_needs").unwrap();
    needs.sort();
    assert_eq!(needs, ["audio", "large_print", "letter_only"]);
    assert_eq!(kept.col::<String>("preferred_channel").unwrap(), "print");
    assert_eq!(kept.col::<String>("interpreter_kind").unwrap(), "bsl");
    assert_eq!(
        kept.col::<String>("mobile_e164").unwrap(),
        "+447700900222",
        "the surviving record's own number"
    );
    assert!(kept.col::<bool>("to_review").unwrap());
    let refused = db
        .count(Stmt::new(
            "SELECT count(*) AS n FROM message_kind_refusals WHERE subject = $1 AND resumed_at IS NULL",
            [subjects[1].clone().into()],
        ))
        .await
        .unwrap();
    assert_eq!(refused, 2, "surveys and experiments are both still refused");
    let withdrawn = db
        .count(Stmt::new(
            "SELECT count(*) AS n FROM whatsapp_optins WHERE person_id = $1 AND withdrawn_at IS NOT NULL",
            [new.into()],
        ))
        .await
        .unwrap();
    assert_eq!(
        withdrawn, 1,
        "a withdrawn agreement to WhatsApp stays withdrawn"
    );
    let left = db
        .count(Stmt::new(
            "SELECT count(*) AS n FROM patient_communication_profiles WHERE person_id = $1",
            [old.into()],
        ))
        .await
        .unwrap();
    assert_eq!(left, 0, "nothing is left under the merged-in id");

    // What the surviving record did not take waits for a person, who sees it, until they have reviewed it.
    let reviews = patient_administration_system::needs_review::NeedsReviewService::new(db.clone());
    let due = async |person: Uuid| {
        let all = reviews.due(jiff::Timestamp::now(), 12, 501).await.unwrap();
        all.into_iter().find(|d| d.person_id == person)
    };
    let waiting = due(new).await.expect("a person has to look");
    assert_eq!(
        waiting.merge_conflicts,
        Some(serde_json::json!({
            "mobile_e164": ["+447700900111"],
            "preferred_channel": ["sms"],
        }))
    );
    reviews
        .record_review(new, "Nurse", jiff::Timestamp::now(), &UserContext::system())
        .await
        .unwrap();
    assert!(due(new).await.is_none());

    // A difference is work for a person even when neither has an accessibility need.
    let (old, new) = (Uuid::new_v4(), Uuid::new_v4());
    db.run(Stmt::new(
        "INSERT INTO patient_communication_profiles (person_id, interpreter_kind, interpreter_language) VALUES \
         ($1, 'spoken', 'pl'), ($2, 'spoken', 'cy')",
        [old.into(), new.into()],
    ))
    .await
    .unwrap();
    merge(old, new).await;
    assert_eq!(
        due(new)
            .await
            .expect("a person has to look")
            .merge_conflicts,
        Some(serde_json::json!({ "interpreter": [{ "kind": "spoken", "language": "pl" }] }))
    );
    let queue = patient_administration_system::work_queue::WorkQueueService::new(db.clone());
    queue.sync(jiff::Timestamp::now()).await.unwrap();
    let items = db
        .count(Stmt::new(
            "SELECT count(*) AS n FROM work_items WHERE kind = 'needs_review' AND person_id = $1 AND status <> 'closed'",
            [new.into()],
        ))
        .await
        .unwrap();
    assert_eq!(items, 1, "it is in the work queue");
    unsafe {
        std::env::remove_var("PERSON_SERVICE_WEBHOOK_SECRET");
    }
}
