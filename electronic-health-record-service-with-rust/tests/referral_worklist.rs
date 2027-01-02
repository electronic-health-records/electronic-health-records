//! DB-gated (hazard H-044): the referrer's worklist. A referral the recipient has answered in a way the
//! referrer did not ask for waits on the sender's list until that version is acknowledged.
//!
//! Covered: a referral that is moving as asked (requested, accepted) is not listed; a request for information
//! is, with the version that waits; the list and the count are the sender's alone; an acknowledgement needs the
//! current version (409 otherwise and when repeated), from the sender (404 from anyone else), in a state that
//! waits (422 otherwise); an acknowledged version leaves the list and a later version that waits comes back;
//! the list carries no clinical text; the table is append-only.
//! Not covered: routes and authorisation (`http_referral_worklist.rs`), concurrent acknowledgements, and a
//! worklist for a recipient or a team (not built).
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main referral_worklist:: -- --ignored --test-threads=1
//! ```
use electronic_health_record::clock::{Clock, FixedClock};
use electronic_health_record::patients_store::{self, StoreError};
use electronic_health_record::referral::{Actor, Event, State};
use electronic_health_record::referral_timeouts::Timeouts;
use electronic_health_record::referral_worklist::{self as wl, Why};
use electronic_health_record::referrals_store::{self as store, Referral, Step};
use electronic_health_record::results::{ResultRecord, Status as ResultStatus};
use electronic_health_record::suspicion::Suspicion;
use electronic_health_record::{links, results_store, suspicions_store};
use electronic_health_record_matcher::{HumanName, Patient};
use sqlx::{AssertSqlSafe, PgPool};

async fn db() -> PgPool {
    let url = std::env::var("DB_URL").expect("DB_URL must be set for --ignored tests");
    let db = PgPool::connect(&url).await.expect("connect");
    electronic_health_record::MIGRATOR
        .run(&db)
        .await
        .expect("migrate");
    db
}

async fn referral(db: &PgPool) -> store::StoredReferral {
    referral_by(db, "dr-1").await
}

/// A referral sent by `author`.
async fn referral_by(db: &PgPool, author: &str) -> store::StoredReferral {
    referral_made(db, author, None).await
}

/// One typed now; `made` is when it was made on paper, if it was (CA-9).
async fn referral_made(
    db: &PgPool,
    author: &str,
    made: Option<jiff::Timestamp>,
) -> store::StoredReferral {
    let family = format!(
        "wl{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let patient = patients_store::create(
        db,
        author,
        Some("referral worklist test"),
        &Patient {
            names: vec![HumanName {
                family: Some(family.clone()),
                given: vec![family],
                goes_by: None,
                no_middle_name: false,
            }],
            birth_date: Some("1950-01-01".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let mut body = serde_json::json!({
        "recipient": "Cardiology outpatients", "reason": "Exertional chest pain",
        "question": "Is this angina?", "priority": "routine"
    });
    if let Some(at) = made {
        body["late_entry"] =
            serde_json::json!({ "occurred_at": at.to_string(), "source": "downtime" });
    }
    let referral: Referral = serde_json::from_value(body).unwrap();
    store::request(db, author, &patient.id, &referral, jiff::Timestamp::now())
        .await
        .unwrap()
}

async fn step(
    db: &PgPool,
    id: &str,
    version: i32,
    actor: Actor,
    by: &str,
    event: Event,
    note: Option<&str>,
) -> store::StoredReferral {
    store::advance(
        db,
        id,
        version,
        Step {
            actor,
            by,
            event,
            note,
            missed: None,
        },
        jiff::Timestamp::now(),
    )
    .await
    .unwrap()
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_referral_waits_for_its_sender_until_that_version_is_acknowledged() {
    let db = db().await;
    let r = referral(&db).await;
    let ids = |page: &electronic_health_record::page::Page<wl::Item>| -> Vec<String> {
        page.iter().map(|i| i.referral_id.clone()).collect()
    };

    // Moving as asked: not listed.
    assert!(!ids(&wl::list(&db, "dr-1").await.unwrap()).contains(&r.id));
    let accepted = step(
        &db,
        &r.id,
        1,
        Actor::Recipient,
        "cardio-1",
        Event::Accept,
        None,
    )
    .await;
    assert_eq!(accepted.state, State::Accepted);
    assert!(!ids(&wl::list(&db, "dr-1").await.unwrap()).contains(&r.id));

    // A decline waits; the list holds the version and state, not the text.
    let before = wl::count(&db, "dr-1").await.unwrap();
    let declined = step(
        &db,
        &r.id,
        2,
        Actor::Recipient,
        "cardio-1",
        Event::Decline,
        Some("Secret-note-heron"),
    )
    .await;
    assert_eq!(declined.version, 3);
    let list = wl::list(&db, "dr-1").await.unwrap();
    let item = list.iter().find(|i| i.referral_id == r.id).expect("listed");
    assert_eq!((item.version, item.state), (3, State::Declined));
    assert_eq!(item.patient_id, r.patient_id);
    assert!(
        !serde_json::to_string(item)
            .unwrap()
            .contains("Secret-note-heron")
    );
    assert_eq!(wl::count(&db, "dr-1").await.unwrap(), before + 1);

    // It is the sender's alone.
    assert!(!ids(&wl::list(&db, "someone-else").await.unwrap()).contains(&r.id));
    assert!(matches!(
        wl::acknowledge(&db, &r.id, 3, "someone-else").await,
        Err(StoreError::NotFound)
    ));
    assert!(matches!(
        wl::acknowledge(&db, "not-a-uuid", 3, "dr-1").await,
        Err(StoreError::NotFound)
    ));

    // Only the current version, once.
    assert!(matches!(
        wl::acknowledge(&db, &r.id, 2, "dr-1").await,
        Err(StoreError::Conflict { current: 3 })
    ));
    wl::acknowledge(&db, &r.id, 3, "dr-1").await.unwrap();
    assert!(matches!(
        wl::acknowledge(&db, &r.id, 3, "dr-1").await,
        Err(StoreError::Conflict { .. })
    ));
    assert!(!ids(&wl::list(&db, "dr-1").await.unwrap()).contains(&r.id));
    assert_eq!(wl::count(&db, "dr-1").await.unwrap(), before);
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_later_version_that_waits_comes_back_and_a_state_that_does_not_wait_cannot_be_acknowledged()
 {
    let db = db().await;
    let r = referral(&db).await;
    // Version 1 (requested) is not a state that waits.
    assert!(matches!(
        wl::acknowledge(&db, &r.id, 1, "dr-1").await,
        Err(StoreError::BadQuery(_))
    ));

    let asked = step(
        &db,
        &r.id,
        1,
        Actor::Recipient,
        "cardio-1",
        Event::RequestInformation,
        Some("which side?"),
    )
    .await;
    assert_eq!(asked.state, State::InformationRequested);
    assert!(
        wl::list(&db, "dr-1")
            .await
            .unwrap()
            .iter()
            .any(|i| i.referral_id == r.id && i.version == 2)
    );
    wl::acknowledge(&db, &r.id, 2, "dr-1").await.unwrap();

    let answered = step(
        &db,
        &r.id,
        2,
        Actor::Referrer,
        "dr-1",
        Event::ProvideInformation,
        Some("left"),
    )
    .await;
    assert_eq!(answered.state, State::Requested);
    assert!(
        !wl::list(&db, "dr-1")
            .await
            .unwrap()
            .iter()
            .any(|i| i.referral_id == r.id)
    );

    // The recipient asks again: version 4 is a new item although version 2 was acknowledged.
    step(
        &db,
        &r.id,
        3,
        Actor::Recipient,
        "cardio-1",
        Event::RequestInformation,
        Some("since when?"),
    )
    .await;
    assert!(
        wl::list(&db, "dr-1")
            .await
            .unwrap()
            .iter()
            .any(|i| i.referral_id == r.id && i.version == 4)
    );
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn the_database_refuses_to_edit_delete_or_truncate_an_acknowledgement() {
    let db = db().await;
    let r = referral(&db).await;
    step(
        &db,
        &r.id,
        1,
        Actor::Recipient,
        "cardio-1",
        Event::RequestInformation,
        Some("which side?"),
    )
    .await;
    wl::acknowledge(&db, &r.id, 2, "dr-1").await.unwrap();
    for sql in [
        format!(
            "UPDATE referral_acknowledgements SET acknowledged_by = 'x' WHERE referral_id = '{}'",
            r.id
        ),
        format!(
            "DELETE FROM referral_acknowledgements WHERE referral_id = '{}'",
            r.id
        ),
        "TRUNCATE referral_acknowledgements".to_string(),
    ] {
        let e = sqlx::raw_sql(AssertSqlSafe(sql.to_string()))
            .execute(&db)
            .await
            .unwrap_err();
        assert!(e.to_string().contains("append-only"), "{sql}: {e}");
    }
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_referral_made_on_paper_has_waited_since_then_and_not_since_it_was_typed() {
    // CA-9, H-044: three days on paper, then typed. It is already past a two-day period.
    let db = db().await;
    let now = jiff::Timestamp::now();
    let sender = format!("dr-paper-{}", now.as_nanosecond());
    let made = now
        .checked_sub(jiff::SignedDuration::from_hours(72))
        .unwrap();
    let r = referral_made(&db, &sender, Some(made)).await;
    let typed_today = referral_by(&db, &sender).await;
    let periods = Timeouts::parse(Some(
        r#"{"no_response_days":{"routine":2},"no_outcome_days":{"routine":5}}"#,
    ))
    .unwrap();
    let page = wl::list_at(&db, &sender, &periods, now).await.unwrap();
    let listed: Vec<_> = page.iter().collect();
    assert_eq!(listed.len(), 1, "not {}: {listed:?}", typed_today.id);
    assert_eq!(
        (&listed[0].referral_id, listed[0].why),
        (&r.id, Why::NoResponse)
    );
    let shown = serde_json::to_value(listed[0]).unwrap();
    let since: jiff::Timestamp = shown["waiting_since"].as_str().unwrap().parse().unwrap();
    assert_eq!(since.as_second(), made.as_second(), "{shown}");
    assert_eq!(
        shown["recorded_at"], r.recorded_at,
        "when it was typed stays as it was"
    );
    assert_eq!(wl::count_at(&db, &sender, &periods, now).await.unwrap(), 1);

    // Accepted today: the wait for an outcome counts from the acceptance, and the time on paper is kept.
    step(
        &db,
        &r.id,
        1,
        Actor::Recipient,
        "cardio-1",
        Event::Accept,
        None,
    )
    .await;
    assert_eq!(wl::count_at(&db, &sender, &periods, now).await.unwrap(), 0);
    let kept = serde_json::to_value(store::current(&db, &r.id).await.unwrap()).unwrap();
    assert!(
        kept["referral"]["late_entry"]["occurred_at"].is_string(),
        "{kept}"
    );
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_reply_is_listed_before_older_items_that_cannot_be_marked_as_seen() {
    // The list is capped: a decline must not wait behind referrals that only stay quiet.
    let db = db().await;
    let sender = format!(
        "dr-first-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let quiet = referral_by(&db, &sender).await;
    let declined = referral_by(&db, &sender).await;
    step(
        &db,
        &declined.id,
        1,
        Actor::Recipient,
        "cardio-1",
        Event::Decline,
        Some("not ours"),
    )
    .await;
    let periods = Timeouts::parse(Some(r#"{"no_response_days":{"routine":2}}"#)).unwrap();
    let later = jiff::Timestamp::now()
        .checked_add(electronic_health_record::clock::days(3).unwrap())
        .unwrap();
    let listed: Vec<(String, Why)> = wl::list_at(&db, &sender, &periods, later)
        .await
        .unwrap()
        .iter()
        .map(|i| (i.referral_id.clone(), i.why))
        .collect();
    assert_eq!(
        listed,
        [
            (declined.id.clone(), Why::Reply),
            (quiet.id.clone(), Why::NoResponse)
        ]
    );
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_referral_that_has_gone_quiet_is_listed_only_for_a_priority_with_a_period() {
    // PC-3, hazard H-044. Priority is `routine` in the helper's referral.
    let db = db().await;
    let sender = format!(
        "dr-clock-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let r = referral_by(&db, &sender).await;
    // The clock starts at the real time and is moved; no row is rewritten (PR-5).
    let clock = FixedClock::new(jiff::Timestamp::now());
    let ids = |page: &electronic_health_record::page::Page<wl::Item>| -> Vec<(String, Why)> {
        page.iter()
            .map(|i| (i.referral_id.clone(), i.why))
            .collect()
    };
    let none = Timeouts::default();
    let routine_2 = Timeouts::parse(Some(
        r#"{"no_response_days":{"routine":2},"no_outcome_days":{"routine":5}}"#,
    ))
    .unwrap();
    let urgent_only = Timeouts::parse(Some(r#"{"no_response_days":{"urgent":1}}"#)).unwrap();

    // New: not quiet yet.
    assert!(
        !ids(&wl::list_at(&db, &sender, &routine_2, clock.now())
            .await
            .unwrap())
        .iter()
        .any(|(i, _)| *i == r.id)
    );
    // Old and unanswered: listed with a reason, but only where a period is set for its priority.
    clock.advance(electronic_health_record::clock::days(3).unwrap());
    assert!(
        ids(&wl::list_at(&db, &sender, &routine_2, clock.now())
            .await
            .unwrap())
        .contains(&(r.id.clone(), Why::NoResponse))
    );
    assert!(
        !ids(&wl::list_at(&db, &sender, &none, clock.now()).await.unwrap())
            .iter()
            .any(|(i, _)| *i == r.id)
    );
    assert!(
        !ids(&wl::list_at(&db, &sender, &urgent_only, clock.now())
            .await
            .unwrap())
        .iter()
        .any(|(i, _)| *i == r.id)
    );
    let before = wl::count_at(&db, &sender, &none, clock.now())
        .await
        .unwrap();
    assert_eq!(
        wl::count_at(&db, &sender, &routine_2, clock.now())
            .await
            .unwrap(),
        before + 1
    );
    // It is the sender's alone, and a timeout cannot be acknowledged.
    assert!(
        !ids(&wl::list_at(&db, "someone-else", &routine_2, clock.now())
            .await
            .unwrap())
        .iter()
        .any(|(i, _)| *i == r.id)
    );
    assert!(matches!(
        wl::acknowledge(&db, &r.id, 1, &sender).await,
        Err(StoreError::BadQuery(_))
    ));

    // Accepted: the clock restarts and the reason changes to no outcome once that is old too.
    step(
        &db,
        &r.id,
        1,
        Actor::Recipient,
        "cardio-1",
        Event::Accept,
        None,
    )
    .await;
    assert!(
        !ids(&wl::list_at(&db, &sender, &routine_2, clock.now())
            .await
            .unwrap())
        .iter()
        .any(|(i, _)| *i == r.id)
    );
    clock.advance(electronic_health_record::clock::days(6).unwrap());
    assert!(
        ids(&wl::list_at(&db, &sender, &routine_2, clock.now())
            .await
            .unwrap())
        .contains(&(r.id.clone(), Why::NoOutcome))
    );

    // An outcome ends it: a completed referral waits as a reply, not a timeout.
    step(
        &db,
        &r.id,
        2,
        Actor::Recipient,
        "cardio-1",
        Event::Outcome,
        Some("seen"),
    )
    .await;
    assert!(
        ids(&wl::list_at(&db, &sender, &routine_2, clock.now())
            .await
            .unwrap())
        .contains(&(r.id.clone(), Why::Reply))
    );
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_cancellation_nobody_confirmed_is_listed_for_its_sender_until_it_is_answered() {
    // PC-4, hazard H-106: asking to cancel does not cancel, and the service may still see the patient.
    let db = db().await;
    let sender = format!(
        "dr-cancel-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let r = referral_by(&db, &sender).await;
    let periods = Timeouts::parse(Some(
        r#"{"no_response_days":{"routine":2},"no_outcome_days":{"routine":5}}"#,
    ))
    .unwrap();
    let clock = FixedClock::new(jiff::Timestamp::now());
    let listed = async || {
        let page = wl::list_at(&db, &sender, &periods, clock.now())
            .await
            .unwrap();
        let count = wl::count_at(&db, &sender, &periods, clock.now())
            .await
            .unwrap();
        let items: Vec<_> = page
            .iter()
            .map(|i| (i.referral_id.clone(), i.version, i.state, i.why))
            .collect();
        assert_eq!(usize::try_from(count).unwrap(), items.len());
        items
    };
    step(
        &db,
        &r.id,
        1,
        Actor::Referrer,
        &sender,
        Event::RequestCancel,
        Some("no longer needed"),
    )
    .await;
    assert_eq!(listed().await, [], "just asked");
    clock.advance(electronic_health_record::clock::days(3).unwrap());
    assert_eq!(
        listed().await,
        [(r.id.clone(), 2, State::CancelRequested, Why::NoResponse)]
    );
    // It cannot be marked as seen away: only an answer ends the wait.
    assert!(matches!(
        wl::acknowledge(&db, &r.id, 2, &sender).await,
        Err(StoreError::BadQuery(_))
    ));
    step(
        &db,
        &r.id,
        2,
        Actor::Recipient,
        "cardio-1",
        Event::ConfirmCancel,
        None,
    )
    .await;
    assert_eq!(listed().await, [], "confirmed");
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_referrer_asks_to_cancel_after_a_booking_and_not_once_care_has_begun() {
    // PC-10, hazard H-106: the appointment stands until the service answers, so nobody answering is listed as before.
    let db = db().await;
    let sender = format!("dr-booked-{}", uuid::Uuid::new_v4());
    let periods = Timeouts::parse(Some(
        r#"{"no_response_days":{"routine":2,"urgent":2,"asap":2,"stat":2}}"#,
    ))
    .unwrap();
    let now = jiff::Timestamp::now();
    let mut asked = Vec::new();
    for begun in [false, true] {
        let r = referral_by(&db, &sender).await;
        let recipient = [Event::Accept, Event::Book, Event::InterimNote];
        let steps = if begun { 3 } else { 2 };
        let mut version = 1;
        for event in recipient.into_iter().take(steps) {
            let note = (event == Event::InterimNote).then_some("seen once");
            step(
                &db,
                &r.id,
                version,
                Actor::Recipient,
                "cardio-1",
                event,
                note,
            )
            .await;
            version += 1;
        }
        let answer = store::advance(
            &db,
            &r.id,
            version,
            Step {
                actor: Actor::Referrer,
                by: &sender,
                event: Event::RequestCancel,
                note: Some("no longer needed"),
                missed: None,
            },
            now,
        )
        .await;
        if begun {
            assert!(answer.is_err(), "care has begun: {answer:?}");
        } else {
            let answer = answer.unwrap();
            assert_eq!(answer.state, State::CancelRequested);
            asked.push((r.id.clone(), version + 1));
        }
    }
    let later = now
        .checked_add(electronic_health_record::clock::days(3).unwrap())
        .unwrap();
    let waiting: Vec<_> = wl::list_at(&db, &sender, &periods, later)
        .await
        .unwrap()
        .iter()
        .filter(|i| i.why == Why::NoResponse)
        .map(|i| (i.referral_id.clone(), i.version))
        .collect();
    assert_eq!(waiting, asked, "nobody has confirmed it");
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_cancellation_answered_with_an_outcome_is_a_reply_and_never_a_cancellation() {
    // PC-4, hazard H-106: the service saw the patient after all. The sender must be told that, not left to think that
    // the referral was cancelled, and not only when the period for an unanswered referral runs out.
    let db = db().await;
    let sender = format!(
        "dr-seen-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let r = referral_by(&db, &sender).await;
    step(
        &db,
        &r.id,
        1,
        Actor::Referrer,
        &sender,
        Event::RequestCancel,
        Some("no longer needed"),
    )
    .await;
    step(
        &db,
        &r.id,
        2,
        Actor::Recipient,
        "cardio-1",
        Event::Outcome,
        Some("seen before the request was read"),
    )
    .await;
    // No period is set for any priority: a reply does not wait for one.
    let now = jiff::Timestamp::now();
    let listed = async || {
        wl::list_at(&db, &sender, &Timeouts::default(), now)
            .await
            .unwrap()
            .iter()
            .map(|i| (i.referral_id.clone(), i.version, i.state, i.why))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        listed().await,
        [(r.id.clone(), 3, State::Completed, Why::Reply)]
    );
    // It ended with the outcome: the cancellation cannot be confirmed afterwards.
    let late = store::advance(
        &db,
        &r.id,
        3,
        Step {
            actor: Actor::Recipient,
            by: "cardio-1",
            event: Event::ConfirmCancel,
            note: None,
            missed: None,
        },
        now,
    )
    .await;
    assert!(late.is_err(), "{late:?}");
    wl::acknowledge(&db, &r.id, 3, &sender).await.unwrap();
    assert_eq!(listed().await, [], "seen by the sender");
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn an_acknowledged_reply_on_a_referral_still_open_comes_back_when_it_goes_quiet() {
    // H-044: marking a reply as seen is not acting on it. These three leave the referral open.
    let db = db().await;
    let sender = format!("dr-quiet-{}", uuid::Uuid::new_v4());
    let periods = Timeouts::parse(Some(
        r#"{"no_response_days":{"routine":2},"no_outcome_days":{"routine":5}}"#,
    ))
    .unwrap();
    let mut open = Vec::new();
    for events in [
        &[Event::RequestInformation][..],
        &[Event::Accept, Event::Defer],
        &[Event::Accept, Event::Book, Event::RecordNoShow],
    ] {
        let r = referral_by(&db, &sender).await;
        let mut version = 1;
        for &event in events {
            store::advance(
                &db,
                &r.id,
                version,
                Step {
                    actor: Actor::Recipient,
                    by: "cardio-1",
                    event,
                    note: store::needs_note(event).then_some("as the service said"),
                    missed: (event == Event::RecordNoShow).then_some("unknown"),
                },
                jiff::Timestamp::now(),
            )
            .await
            .unwrap();
            version += 1;
        }
        wl::acknowledge(&db, &r.id, version, &sender).await.unwrap();
        open.push(r.id);
    }
    let now = jiff::Timestamp::now();
    let listed = async |days: i64, periods: &Timeouts| {
        let at = now
            .checked_add(electronic_health_record::clock::days(days).unwrap())
            .unwrap();
        let mut items: Vec<_> = wl::list_at(&db, &sender, periods, at)
            .await
            .unwrap()
            .iter()
            .map(|i| (i.referral_id.clone(), i.why))
            .collect();
        let count = wl::count_at(&db, &sender, periods, at).await.unwrap();
        assert_eq!(usize::try_from(count).unwrap(), items.len());
        items.sort_by(|a, b| a.0.cmp(&b.0));
        items
    };
    let still = |ids: &[String]| {
        let mut items: Vec<_> = ids.iter().map(|i| (i.clone(), Why::StillOpen)).collect();
        items.sort_by(|a, b| a.0.cmp(&b.0));
        items
    };
    assert_eq!(listed(1, &periods).await, [], "not quiet yet");
    // The request for information waits by the period for an answer; the accepted two by that for an outcome.
    assert_eq!(listed(3, &periods).await, still(&open[..1]));
    assert_eq!(listed(6, &periods).await, still(&open));
    assert_eq!(
        listed(400, &Timeouts::default()).await,
        [],
        "no period, never"
    );
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn undoing_a_merge_gives_a_carried_suspicion_back_to_the_record_it_was_on() {
    // AD-98, H-054: record X is merged into Y by mistake, X's redirected referral is replaced on Y, the merge is undone.
    let db = db().await;
    let sender = format!("dr-unmerge-{}", uuid::Uuid::new_v4());
    let now = jiff::Timestamp::now();
    let a = referral_by(&db, &sender).await;
    let y = referral_by(&db, &sender).await.patient_id;
    let x = a.patient_id.clone();
    let s: Suspicion = serde_json::from_value(serde_json::json!({
        "condition": "Suspected lower gastrointestinal cancer",
        "point_of_suspicion": "2026-11-20T09:30:00Z",
        "source": "clinician", "by": "Dr A",
        "grounds": { "kind": "criterion", "detail": "NG12 criterion met" },
        "patient_told": "told",
        "pathway": "suspected-cancer-wales", "pathway_version": 1
    }))
    .unwrap();
    suspicions_store::raise(&db, &x, &a.id, &sender, &s, now)
        .await
        .unwrap();
    step(
        &db,
        &a.id,
        1,
        Actor::Recipient,
        "cardio-1",
        Event::Redirect,
        Some("elsewhere"),
    )
    .await;
    let replacement: Referral = serde_json::from_value(serde_json::json!({
        "recipient": "Other site", "reason": "bleeding", "question": "please assess",
        "priority": "routine", "replaces": a.id
    }))
    .unwrap();
    links::merge(&db, &y, &x, "admin", "same person")
        .await
        .unwrap();
    let b = store::request(&db, &sender, &y, &replacement, now)
        .await
        .unwrap();
    suspicions_store::carry(&db, &y, &a.id, &b.id, &sender, now)
        .await
        .unwrap()
        .expect("carried");
    let carried = suspicions_store::history(&db, &y, &a.id, now)
        .await
        .unwrap();
    assert!(carried.carried_forward && !carried.open, "{carried:?}");
    assert_eq!(
        suspicions_store::told(&db, &y, &b.id).await.unwrap(),
        Some(true)
    );
    // Each replacement, once, on the chart.
    assert!(
        store::request(&db, &sender, &y, &replacement, now)
            .await
            .is_err()
    );

    links::unmerge(&db, &y, &x, "admin", "not the same person")
        .await
        .unwrap();
    let back = suspicions_store::history(&db, &x, &a.id, now)
        .await
        .unwrap();
    assert!(!back.carried_forward && back.open, "{back:?}");
    let listed = wl::list_at(&db, &sender, &Timeouts::default(), now)
        .await
        .unwrap();
    wl::acknowledge(&db, &a.id, 2, &sender).await.unwrap();
    let after = wl::list_at(&db, &sender, &Timeouts::default(), now)
        .await
        .unwrap();
    assert!(listed.iter().any(|i| i.referral_id == a.id));
    assert!(
        after
            .iter()
            .any(|i| i.referral_id == a.id && i.why == Why::OpenSuspicion),
        "{after:?}"
    );
    // What X was told says nothing about what Y was told: the outbox refuses anything but `Some(true)`.
    assert_ne!(
        suspicions_store::told(&db, &y, &b.id).await.unwrap(),
        Some(true)
    );
    assert_eq!(
        suspicions_store::told(&db, &x, &a.id).await.unwrap(),
        Some(true)
    );
    // The data check names the pair for a person.
    let pairs = sqlx::query(AssertSqlSafe(
        include_str!("../../operations/data-checks/ad-57-carried-suspicions.sql").to_string(),
    ))
    .fetch_all(&db)
    .await
    .unwrap();
    assert!(
        pairs.iter().any(|r| {
            sqlx::Row::get::<String, _>(r, "original") == a.id
                && sqlx::Row::get::<String, _>(r, "replacement") == b.id
        }),
        "not listed"
    );
    // X can send its own replacement, and the suspicion goes with it.
    let again = store::request(&db, &sender, &x, &replacement, now)
        .await
        .unwrap();
    suspicions_store::carry(&db, &x, &a.id, &again.id, &sender, now)
        .await
        .unwrap()
        .expect("carried again");
    let moved = suspicions_store::history(&db, &x, &a.id, now)
        .await
        .unwrap();
    assert!(moved.carried_forward, "{moved:?}");
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_result_marked_entered_in_error_is_not_cited_anew_as_grounds() {
    // H-054: a heart failure band rests on the measurement; a withdrawn one justifies nothing.
    let db = db().await;
    let r = referral_by(&db, "dr-grounds").await;
    let patient = r.patient_id.clone();
    let now = jiff::Timestamp::now();
    let measured = |status| ResultRecord {
        test: "NT-proBNP".into(),
        value: Some("2600".into()),
        unit: Some("ng/L".into()),
        reference_range: None,
        interpretation: None,
        status,
        issued: "2026-11-09T08:00:00Z".into(),
        performer: None,
    };
    let filed = async |status| {
        results_store::create_with_rules(&db, &patient, "lab-1", &measured(status), &[])
            .await
            .unwrap()
    };
    let withdraw = async |id: &str| {
        results_store::update_with_rules(
            &db,
            &patient,
            id,
            1,
            "lab-1",
            Some("wrong patient's sample"),
            &measured(ResultStatus::EnteredInError),
            &[],
        )
        .await
        .unwrap();
    };
    let citing = |id: &str, told: &str| -> Suspicion {
        serde_json::from_value(serde_json::json!({
            "condition": "Suspected heart failure", "point_of_suspicion": "2026-11-09T09:00:00Z",
            "source": "result", "by": "NT-proBNP",
            "grounds": { "kind": "result", "detail": "2600 ng/L", "result_id": id },
            "patient_told": told, "pathway": "heart-failure", "pathway_version": 1,
            "band": "nt-probnp-above-2000"
        }))
        .unwrap()
    };
    let refused = |answer: Result<suspicions_store::StoredSuspicion, StoreError>| match answer {
        Err(StoreError::BadQuery(why)) => assert!(why.contains("entered in error"), "{why}"),
        other => panic!("{other:?}"),
    };

    let gone = filed(ResultStatus::Final).await.id;
    withdraw(&gone).await;
    refused(
        suspicions_store::raise(&db, &patient, &r.id, "dr-1", &citing(&gone, "told"), now).await,
    );

    // Cited while it stood, withdrawn afterwards: other corrections are not blocked, and it cannot be moved onto
    // another withdrawn one.
    let stood = filed(ResultStatus::Final).await.id;
    suspicions_store::raise(&db, &patient, &r.id, "dr-1", &citing(&stood, "told"), now)
        .await
        .unwrap();
    withdraw(&stood).await;
    suspicions_store::amend(
        &db,
        &patient,
        &r.id,
        "dr-1",
        1,
        Some("asked again"),
        &citing(&stood, "not-told"),
        now,
    )
    .await
    .unwrap();
    refused(
        suspicions_store::amend(
            &db,
            &patient,
            &r.id,
            "dr-1",
            2,
            Some("other sample"),
            &citing(&gone, "not-told"),
            now,
        )
        .await,
    );
}
