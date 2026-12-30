//! CAP-13: voice reminders with keypad options. Needs PostgreSQL: `cargo test -- --ignored`.

use crate::common;

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use jiff::SignedDuration;
use patient_administration_system::api::rest::AppState;
use patient_administration_system::contact::ProfileInput;
use patient_administration_system::db::repositories::appointment::AppointmentRepository;
use patient_administration_system::db::repositories::audit::UserContext;
use patient_administration_system::db::sql::{Conn, Stmt};
use patient_administration_system::models::appointment::{Appointment, AppointmentStatus};
use patient_administration_system::reply_links;
use tower::ServiceExt;
use uuid::Uuid;

fn sys() -> UserContext {
    UserContext::system()
}

struct W {
    s: AppState,
    person: Uuid,
    schedule: Uuid,
    service: String,
    appt: Appointment,
    token: String,
}

async fn world(with_alternatives: bool, welsh: bool) -> W {
    let s = common::build_state(&common::database_url().unwrap()).await;
    world_in(s, with_alternatives, welsh).await
}

async fn world_in(s: AppState, with_alternatives: bool, welsh: bool) -> W {
    let service = format!("svc-{}", Uuid::new_v4());
    let schedule = common::new_schedule_for(&s.db, &service).await.id;
    let person = Uuid::new_v4();
    let own = common::free_slot(&s.db, schedule, 5).await;
    if with_alternatives {
        for d in [6, 7, 8] {
            common::free_slot(&s.db, schedule, d).await;
        }
    }
    let appt = s
        .scheduling
        .book_slot(own.id, person, &sys())
        .await
        .unwrap();
    if welsh {
        s.contact
            .put(
                person,
                ProfileInput {
                    preferred_language: Some("cy-001".into()),
                    ..Default::default()
                },
                &sys(),
            )
            .await
            .unwrap();
    }
    let token = reply_links::mint(&s.db, appt.id, person, appt.start_datetime)
        .await
        .unwrap();
    W {
        s,
        person,
        schedule,
        service,
        appt,
        token,
    }
}

impl W {
    async fn status(&self) -> AppointmentStatus {
        AppointmentRepository::find_by_id(&self.s.db, self.appt.id)
            .await
            .unwrap()
            .unwrap()
            .status
    }
    async fn press(&self, state: &str, d: char) -> patient_administration_system::ivr::IvrReply {
        self.s
            .ivr
            .press(&self.token, state, d, &sys())
            .await
            .unwrap()
    }
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn the_call_opens_with_one_choice_per_key_in_the_patients_language() {
    let w = world(false, false).await;
    let m = w.s.ivr.menu(&w.token).await.unwrap();
    assert_eq!((m.state.as_str(), m.done), ("menu", false));
    assert_eq!(m.accepts, vec!['1', '2', '3', '9']);
    for want in [
        "Press 1 to confirm",
        "Press 2",
        "Press 3 to cancel",
        "Press 9",
    ] {
        assert!(m.say.contains(want), "{}", m.say);
    }
    assert!(!m.say.contains("http"), "no link is read out");

    let cy = world(false, true).await;
    let m = cy.s.ivr.menu(&cy.token).await.unwrap();
    assert!(
        m.say.contains("Pwyswch 1 i'w gadarnhau") && m.say.contains("Pwyswch 3 i'w ganslo"),
        "{}",
        m.say
    );
    assert_eq!(
        m.accepts,
        vec!['1', '2', '3', '9'],
        "the same keys in both languages"
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn key_1_confirms_once_and_a_used_link_ends_the_call_without_changing_anything() {
    let w = world(false, false).await;
    let r = w.press("menu", '1').await;
    assert!(r.done && r.say.contains("confirmed"), "{}", r.say);
    let a = AppointmentRepository::find_by_id(&w.s.db, w.appt.id)
        .await
        .unwrap()
        .unwrap();
    assert!(a.confirmed_at.is_some());
    // The token is used: a repeat (a carrier retry, or a second call) is told so and nothing happens.
    let again = w.s.ivr.menu(&w.token).await.unwrap();
    assert!(again.done && again.accepts.is_empty());
    let again = w.press("menu", '3').await;
    assert!(again.done);
    assert_eq!(w.status().await, AppointmentStatus::Booked);
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn cancel_asks_twice_and_keeping_changes_nothing() {
    let w = world(false, false).await;
    let sure = w.press("menu", '3').await;
    assert_eq!(
        (sure.state.as_str(), sure.accepts.clone()),
        ("cancel_sure", vec!['1', '2'])
    );
    assert!(sure.say.contains("Are you sure"), "{}", sure.say);
    assert_eq!(
        w.status().await,
        AppointmentStatus::Booked,
        "the first key only asks"
    );
    // Keep it: back to the menu with a plain statement, and the appointment stands.
    let kept = w.press("cancel_sure", '2').await;
    assert!(kept.say.contains("has not been changed") && kept.state == "menu");
    assert_eq!(w.status().await, AppointmentStatus::Booked);
    // A stray key at the question asks it again rather than cancelling.
    let stray = w.press("cancel_sure", '7').await;
    assert!(stray.say.contains("not one of the choices") && stray.say.contains("Are you sure"));
    assert_eq!(w.status().await, AppointmentStatus::Booked);
    // Confirmed: cancelled.
    let done = w.press("cancel_sure", '1').await;
    assert!(done.done && done.say.contains("cancelled"), "{}", done.say);
    assert_eq!(w.status().await, AppointmentStatus::Cancelled);
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn a_cancel_on_an_urgent_pathway_is_held_for_a_person_whatever_key_is_pressed() {
    let w = world(false, false).await;
    w.s.follow_up
        .approve_policy(&w.service, "Dr A. Clinician", &sys())
        .await
        .unwrap();
    w.press("menu", '3').await;
    let done = w.press("cancel_sure", '1').await;
    assert!(
        done.done && done.say.contains("someone will phone you first"),
        "{}",
        done.say
    );
    assert_eq!(
        w.status().await,
        AppointmentStatus::Booked,
        "the slot is kept"
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn key_2_offers_real_times_and_one_key_books_one() {
    let w = world(true, false).await;
    let t = w.press("menu", '2').await;
    assert!(t.state.starts_with("times:"));
    assert!(
        t.say.contains("Press 1 for")
            && t.say.contains("Press 2 for")
            && t.say.contains("Press 0 to go back"),
        "{}",
        t.say
    );
    assert!(t.accepts.contains(&'1') && t.accepts.contains(&'0'));
    assert_eq!(
        w.status().await,
        AppointmentStatus::Booked,
        "listing times changes nothing"
    );
    // 0 goes back; a key that is not a time asks again.
    assert_eq!(w.press(&t.state, '0').await.state, "menu");
    let bad = w.press(&t.state, '9').await;
    assert!(bad.say.contains("not one of the choices") && bad.state == t.state);
    assert_eq!(w.status().await, AppointmentStatus::Booked);
    // 1 books the first.
    let done = w.press(&bad.state, '1').await;
    assert!(done.done && done.say.contains("moved to"), "{}", done.say);
    assert_eq!(
        w.status().await,
        AppointmentStatus::Cancelled,
        "the old appointment is released"
    );
    let _ = (w.person, w.schedule);
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn key_2_with_nothing_to_offer_hands_over_to_a_person() {
    let w = world(false, false).await;
    let r = w.press("menu", '2').await;
    assert!(r.done && r.say.contains("contact you"), "{}", r.say);
    assert_eq!(
        w.status().await,
        AppointmentStatus::Booked,
        "the appointment stands"
    );
    // Looked up directly: the staff list is soonest first and stops at 500, and a reused database can hold more.
    let open =
        w.s.db
            .count(patient_administration_system::db::sql::Stmt::new(
                "SELECT count(*) AS n FROM staff_call_tasks \
             WHERE appointment_id = $1 AND reason = 'reschedule_request' AND handled_at IS NULL",
                [w.appt.id.into()],
            ))
            .await
            .unwrap();
    assert_eq!(open, 1, "a person has been asked to call");
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn a_stray_key_repeats_the_menu_and_9_hears_it_again() {
    let w = world(false, false).await;
    let r = w.press("menu", '5').await;
    assert!(
        r.say.contains("not one of the choices")
            && r.say.contains("Press 1 to confirm")
            && r.state == "menu"
    );
    let again = w.press("menu", '9').await;
    assert!(again.say.starts_with("Your appointment is on") && !again.say.contains("not one of"));
    assert_eq!(w.status().await, AppointmentStatus::Booked);
    assert!(
        w.s.ivr
            .press(&w.token, "nonsense", '1', &sys())
            .await
            .is_err()
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn the_http_endpoints_work_and_a_bad_token_or_key_is_refused() {
    let w = world(false, false).await;
    let app = patient_administration_system::api::rest::router(w.s.clone());
    let call = |uri: &'static str, body: serde_json::Value| {
        let app = app.clone();
        async move {
            let r = app
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri(uri)
                        .header("content-type", "application/json")
                        .body(Body::from(body.to_string()))
                        .unwrap(),
                )
                .await
                .unwrap();
            let st = r.status();
            (
                st,
                serde_json::from_slice::<serde_json::Value>(
                    &to_bytes(r.into_body(), 1 << 20).await.unwrap(),
                )
                .unwrap_or_default(),
            )
        }
    };
    let (st, v) = call(
        "/api/write-back/ivr/menu",
        serde_json::json!({ "token": w.token }),
    )
    .await;
    assert_eq!(
        (st, v["data"]["state"].as_str()),
        (StatusCode::OK, Some("menu"))
    );
    let (st, _) = call(
        "/api/write-back/ivr/menu",
        serde_json::json!({ "token": "0".repeat(64) }),
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _) = call(
        "/api/write-back/ivr/press",
        serde_json::json!({ "token": w.token, "state": "menu", "digit": "12" }),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let body = |id: Uuid| serde_json::json!({ "token": w.token, "state": "menu", "digit": "1", "press_id": id });
    let uri = "/api/write-back/ivr/press";
    assert_eq!(
        call(uri, body(Uuid::nil())).await.0,
        StatusCode::BAD_REQUEST
    );
    let id = Uuid::new_v4();
    let (st, v) = call(uri, body(id)).await;
    assert_eq!(call(uri, body(id)).await.1["data"], v["data"]);
    assert_ne!(call(uri, body(Uuid::new_v4())).await.1["data"], v["data"]);
    assert_eq!(
        (st, v["data"]["done"].as_bool()),
        (StatusCode::OK, Some(true))
    );
    let _ = SignedDuration::ZERO;
}

#[tokio::test]
#[ignore = "needs PostgreSQL"]
async fn a_key_cannot_book_from_a_changed_menu() {
    let w = world(true, false).await;
    let menu = w.press("menu", '2').await;
    let offered = w.s.rebooking.offer(w.appt.id).await.unwrap();
    assert_eq!(offered.options.len(), 3);
    w.s.scheduling
        .book_slot(offered.options[0].slot_id, Uuid::new_v4(), &sys())
        .await
        .unwrap();
    let refreshed = w.press(&menu.state, '2').await;
    assert!(!refreshed.done, "{}", refreshed.say);
    assert_ne!(menu.state, refreshed.state);
    assert!(
        refreshed
            .say
            .starts_with("Your appointment has not been changed.")
    );
    assert_eq!(w.status().await, AppointmentStatus::Booked);
    assert_eq!(refreshed.accepts, ['1', '2', '0']);
    let repeated = w.press("times", '2').await;
    assert_eq!(repeated.state, refreshed.state);
    assert_eq!(w.status().await, AppointmentStatus::Booked);
    let done = w.press(&repeated.state, '1').await;
    assert!(done.done);
    let chosen = w.s.db.count(patient_administration_system::db::sql::Stmt::new(
        "SELECT count(*) AS n FROM rebook_offers WHERE appointment_id = $1 AND chosen_slot_id = $2",
        [w.appt.id.into(), offered.options[1].slot_id.into()],
    )).await.unwrap();
    assert_eq!(chosen, 1, "key one now means the second original slot");
}

#[tokio::test]
#[ignore = "needs PostgreSQL"]
async fn an_expired_voice_offer_needs_a_new_key_even_for_the_same_times() {
    let w = world(true, true).await;
    let menu = w.press("menu", '2').await;
    w.s.db.run(patient_administration_system::db::sql::Stmt::new(
        "UPDATE rebook_offers SET expires_at = now() - interval '1 minute' WHERE appointment_id = $1",
        [w.appt.id.into()],
    )).await.unwrap();
    let next = w.press(&menu.state, '1').await;
    assert!(!next.done);
    assert_ne!(menu.state, next.state);
    assert!(next.say.starts_with("Nid yw eich apwyntiad"));
    assert_eq!(w.status().await, AppointmentStatus::Booked);
    let offer = w.s.rebooking.offer(w.appt.id).await.unwrap();
    for slot in offer.options {
        w.s.scheduling
            .book_slot(slot.slot_id, Uuid::new_v4(), &sys())
            .await
            .unwrap();
    }
    let handover = w.press(&next.state, '1').await;
    assert!(handover.done && handover.accepts.is_empty());
    assert_eq!(w.status().await, AppointmentStatus::Booked);
}

fn voice_carrier(name: &str) -> UserContext {
    UserContext {
        user_id: Some(format!("carrier:{name}")),
        ..Default::default()
    }
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL)"]
async fn only_the_same_voice_press_gets_the_saved_cancellation() {
    let w = world(false, false).await;
    let id = Uuid::new_v4();
    let carrier = voice_carrier("one");
    let press = || {
        w.s.ivr
            .press_with_id(&w.token, "cancel_sure", '1', Some(id), &carrier)
    };
    let (a, b) = tokio::join!(press(), press());
    let done = a.unwrap();
    assert!(done.done && done.say.contains("cancelled"));
    assert_eq!(done.say, b.unwrap().say);
    assert_eq!(w.status().await, AppointmentStatus::Cancelled);
    let ended = w.press("cancel_sure", '1').await;
    assert_ne!(done.say, ended.say);
    for (state, digit, key, sender) in [
        ("cancel_sure", '1', Uuid::new_v4(), "one"),
        ("menu", '1', id, "one"),
        ("cancel_sure", '2', id, "one"),
        ("cancel_sure", '1', id, "two"),
    ] {
        let r =
            w.s.ivr
                .press_with_id(&w.token, state, digit, Some(key), &voice_carrier(sender))
                .await
                .unwrap();
        assert!(r.done && r.accepts.is_empty());
        assert_eq!(r.say, ended.say);
    }
    let replies =
        w.s.db
            .count(Stmt::new(
                "SELECT count(*) AS n FROM inbound_replies WHERE appointment_id = $1",
                [w.appt.id.into()],
            ))
            .await
            .unwrap();
    assert_eq!(replies, 1);
    let export = patient_administration_system::subject_access::export(&w.s.db, w.person, vec![])
        .await
        .unwrap();
    let receipt = &export["tables"]["reply_tokens"][0];
    assert_eq!(receipt["voice_answer"], done.say);
    assert!(receipt.get("token_hash").is_none());
    assert!(receipt.get("voice_press_hash").is_none());
    w.s.db.run(Stmt::new(
        "UPDATE reply_tokens SET expires_at = now() - interval '1 second' WHERE appointment_id = $1",
        [w.appt.id.into()],
    )).await.unwrap();
    assert_eq!(press().await.unwrap().say, ended.say);
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL)"]
async fn voice_retries_keep_the_original_confirmation_hold_move_or_callback() {
    let carrier = voice_carrier("voice");
    for (action, expected) in [
        ("confirm", "confirmed"),
        ("hold", "someone will phone you first"),
        ("move", "moved to"),
        ("callback", "contact you"),
    ] {
        let w = world(action == "move", false).await;
        let (state, digit) = match action {
            "hold" => {
                w.s.follow_up
                    .approve_policy(&w.service, "Test", &sys())
                    .await
                    .unwrap();
                (w.press("menu", '3').await.state, '1')
            }
            "move" => (w.press("menu", '2').await.state, '1'),
            "callback" => ("menu".to_string(), '2'),
            _ => ("menu".to_string(), '1'),
        };
        let id = Uuid::new_v4();
        let press = || {
            w.s.ivr
                .press_with_id(&w.token, &state, digit, Some(id), &carrier)
        };
        let done = press().await.unwrap();
        assert!(
            done.done && done.say.contains(expected),
            "{action}: {}",
            done.say
        );
        w.s.contact
            .put(
                w.person,
                ProfileInput {
                    preferred_language: Some("cy-001".into()),
                    ..Default::default()
                },
                &sys(),
            )
            .await
            .unwrap();
        let again = press().await.unwrap();
        assert_eq!(again.say, done.say);
        assert!(again.done && again.accepts.is_empty() && again.state == "done");
        if action == "hold" || action == "callback" {
            assert_eq!(w.status().await, AppointmentStatus::Booked);
            let count =
                w.s.db
                    .count(Stmt::new(
                        "SELECT count(*) AS n FROM staff_call_tasks WHERE appointment_id = $1",
                        [w.appt.id.into()],
                    ))
                    .await
                    .unwrap();
            assert_eq!(count, 1);
        }
    }
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL)"]
async fn a_failed_voice_receipt_rolls_back_the_action_and_claim() {
    use patient_administration_system::streaming::InMemoryEventPublisher;
    use std::sync::Arc;

    let url = common::database_url().unwrap();
    super::qual26_migrations_test::with_fresh_database(&url, async |db| {
        migration::up(db).await.unwrap();
        let events = Arc::new(InMemoryEventPublisher::new());
        let w = world_in(AppState::new(db.clone(), events.clone()), false, false).await;
        let carrier = voice_carrier("voice");
        let id = Uuid::new_v4();
        let cancel = || w.s.ivr.press_with_id(&w.token, "cancel_sure", '1', Some(id), &carrier);
        db.batch("ALTER TABLE reply_tokens ADD CONSTRAINT reject_test_voice CHECK (voice_answer IS NULL)").await?;
        let before = events.events().await.len();
        let err = cancel().await.unwrap_err();
        assert!(err.to_string().contains("reject_test_voice"), "{err}");
        assert_eq!(w.status().await, AppointmentStatus::Booked);
        assert_eq!(w.s.reply_links.info(&w.token).await?.state, "open");
        assert_eq!(events.events().await.len(), before);
        assert_eq!(db.count(Stmt::text("SELECT count(*) AS n FROM inbound_replies")).await?, 0);
        db.batch("ALTER TABLE reply_tokens DROP CONSTRAINT reject_test_voice").await?;
        let answer = cancel().await?;
        assert!(answer.say.contains("cancelled"));
        assert_eq!(cancel().await?.say, answer.say);
        assert_eq!(w.status().await, AppointmentStatus::Cancelled);
        let error = migration::down(db, 1).await.unwrap_err();
        assert!(error.to_string().contains("reply_tokens_no_voice_receipts"), "{error}");
        assert_eq!(cancel().await?.say, answer.say);
        Ok(())
    }).await;
}
