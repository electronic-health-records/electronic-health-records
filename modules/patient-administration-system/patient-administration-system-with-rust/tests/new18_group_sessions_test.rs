//! NEW-18: group consultations. A slot declares its capacity before booking; concurrent bookings never
//! exceed it, and a one-to-one slot still holds one appointment. Needs PostgreSQL: `cargo test -- --ignored`.

use crate::common;

use patient_administration_system::db::repositories::audit::UserContext;
use patient_administration_system::db::row::RowExt;
use patient_administration_system::db::sql::{Conn, Stmt};
use patient_administration_system::group_sessions::GroupSessionService;
use patient_administration_system::models::appointment::CancellationReason;
use uuid::Uuid;

fn sys() -> UserContext {
    UserContext::system()
}

async fn live(db: &patient_administration_system::db::sql::Pool, slot: Uuid) -> i64 {
    db.one(Stmt::new(
        "SELECT count(*)::bigint AS n FROM appointments WHERE slot_id = $1 AND deleted_at IS NULL \
         AND status IN ('booked','arrived','fulfilled')",
        [slot.into()],
    ))
    .await
    .unwrap()
    .unwrap()
    .col("n")
    .unwrap()
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn a_crowd_booking_a_group_session_at_once_fills_it_exactly_and_no_further() {
    let s = common::build_state(&common::database_url().unwrap()).await;
    let groups = GroupSessionService::new(s.db.clone());
    for round in 0..3 {
        let schedule = common::new_schedule(&s.db).await.id;
        let slot = common::free_slot(&s.db, schedule, 420 + round).await;
        groups
            .set_capacity(slot.id, 6, "Clinic coordinator", &sys())
            .await
            .unwrap();
        let mut tasks = Vec::new();
        for _ in 0..25 {
            let scheduling = s.scheduling.clone();
            let person = Uuid::new_v4();
            tasks.push(tokio::spawn(async move {
                scheduling.book_slot(slot.id, person, &sys()).await
            }));
        }
        let mut won = 0;
        for t in tasks {
            if t.await.expect("a booking task panicked").is_ok() {
                won += 1;
            }
        }
        assert_eq!(won, 6, "round {round}: {won} bookings for six places");
        assert_eq!(live(&s.db, slot.id).await, 6, "round {round}");
        let session = groups.session(slot.id).await.unwrap();
        assert_eq!(
            (session.capacity, session.booked, session.attendees.len()),
            (6, 6, 6)
        );
    }
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn a_one_to_one_slot_still_holds_one_appointment() {
    let s = common::build_state(&common::database_url().unwrap()).await;
    let schedule = common::new_schedule(&s.db).await.id;
    let slot = common::free_slot(&s.db, schedule, 430).await;
    s.scheduling
        .book_slot(slot.id, Uuid::new_v4(), &sys())
        .await
        .unwrap();
    assert!(
        s.scheduling
            .book_slot(slot.id, Uuid::new_v4(), &sys())
            .await
            .is_err()
    );
    assert_eq!(live(&s.db, slot.id).await, 1);
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn each_attendee_has_their_own_outcome_and_a_cancellation_frees_one_place() {
    let s = common::build_state(&common::database_url().unwrap()).await;
    let groups = GroupSessionService::new(s.db.clone());
    let schedule = common::new_schedule(&s.db).await.id;
    let slot = common::free_slot(&s.db, schedule, 432).await;
    groups
        .set_capacity(slot.id, 2, "Clinic coordinator", &sys())
        .await
        .unwrap();
    let a = s
        .scheduling
        .book_slot(slot.id, Uuid::new_v4(), &sys())
        .await
        .unwrap();
    let b = s
        .scheduling
        .book_slot(slot.id, Uuid::new_v4(), &sys())
        .await
        .unwrap();
    assert!(
        s.scheduling
            .book_slot(slot.id, Uuid::new_v4(), &sys())
            .await
            .is_err(),
        "full"
    );

    // One attendee cancels: the other is still booked, and one place opens.
    s.scheduling
        .cancel(a.id, CancellationReason::PatientRequest, &sys())
        .await
        .unwrap();
    let session = groups.session(slot.id).await.unwrap();
    let status = |id: Uuid| {
        session
            .attendees
            .iter()
            .find(|x| x.appointment_id == id)
            .unwrap()
            .status
    };
    assert_eq!(
        (status(a.id).as_str(), status(b.id).as_str()),
        ("cancelled", "booked")
    );
    assert_eq!(session.booked, 1);
    s.scheduling
        .book_slot(slot.id, Uuid::new_v4(), &sys())
        .await
        .unwrap();
    assert!(
        s.scheduling
            .book_slot(slot.id, Uuid::new_v4(), &sys())
            .await
            .is_err(),
        "full again"
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn the_capacity_is_declared_by_a_named_person_and_never_below_those_booked() {
    let s = common::build_state(&common::database_url().unwrap()).await;
    let groups = GroupSessionService::new(s.db.clone());
    let schedule = common::new_schedule(&s.db).await.id;
    let slot = common::free_slot(&s.db, schedule, 434).await;
    for (cap, by) in [
        (0, "Clinic coordinator"),
        (51, "Clinic coordinator"),
        (4, "  "),
    ] {
        assert!(
            groups.set_capacity(slot.id, cap, by, &sys()).await.is_err(),
            "{cap} {by:?}"
        );
    }
    groups
        .set_capacity(slot.id, 4, "Clinic coordinator", &sys())
        .await
        .unwrap();
    for _ in 0..3 {
        s.scheduling
            .book_slot(slot.id, Uuid::new_v4(), &sys())
            .await
            .unwrap();
    }
    assert!(
        groups
            .set_capacity(slot.id, 2, "Clinic coordinator", &sys())
            .await
            .is_err(),
        "3 booked"
    );
    // Down to exactly those booked: the session is full.
    groups
        .set_capacity(slot.id, 3, "Clinic coordinator", &sys())
        .await
        .unwrap();
    assert!(
        s.scheduling
            .book_slot(slot.id, Uuid::new_v4(), &sys())
            .await
            .is_err()
    );
    // And back up: a place opens.
    groups
        .set_capacity(slot.id, 4, "Clinic coordinator", &sys())
        .await
        .unwrap();
    s.scheduling
        .book_slot(slot.id, Uuid::new_v4(), &sys())
        .await
        .unwrap();

    let audit =
        s.db.one(Stmt::new(
            "SELECT count(*) AS n FROM audit_log WHERE entity_id = $1 AND action = 'set_capacity'",
            [slot.id.into()],
        ))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(audit.col::<i64>("n").unwrap(), 3);
}

/// FND-10: a slot is busy only once its last place is taken, so with places left it is free, and a patient who left it
/// could not be cancelled, marked missed or moved.
#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn a_session_with_places_left_lets_its_patients_cancel_miss_and_move() {
    let s = common::build_state(&common::database_url().unwrap()).await;
    let groups = GroupSessionService::new(s.db.clone());
    let schedule = common::new_schedule(&s.db).await.id;
    let slot = common::free_slot(&s.db, schedule, 440).await;
    let later = common::free_slot(&s.db, schedule, 442).await;
    groups
        .set_capacity(slot.id, 10, "Clinic coordinator", &sys())
        .await
        .unwrap();
    let mut booked = Vec::new();
    for _ in 0..3 {
        let a = s
            .scheduling
            .book_slot(slot.id, Uuid::new_v4(), &sys())
            .await
            .unwrap();
        booked.push(a.id);
    }
    s.scheduling
        .cancel(booked[0], CancellationReason::PatientRequest, &sys())
        .await
        .unwrap();
    assert_eq!(live(&s.db, slot.id).await, 2);
    s.scheduling.mark_no_show(booked[1], &sys()).await.unwrap();
    assert_eq!(live(&s.db, slot.id).await, 1);
    s.scheduling
        .rebook(booked[2], later.id, &sys())
        .await
        .unwrap();
    assert_eq!(groups.session(slot.id).await.unwrap().booked, 0);
    assert_eq!(live(&s.db, later.id).await, 1);

    // All ten places can be taken again, and no eleventh.
    for _ in 0..10 {
        s.scheduling
            .book_slot(slot.id, Uuid::new_v4(), &sys())
            .await
            .unwrap();
    }
    assert!(
        s.scheduling
            .book_slot(slot.id, Uuid::new_v4(), &sys())
            .await
            .is_err()
    );
}

/// AD-9: a group session is free until it is full, so giving up a place in one with places left changes
/// nothing about the slot. Each of these was refused, and the patient stayed booked.
#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn a_place_can_be_given_up_in_every_way_however_full_the_session_is() {
    let s = common::build_state(&common::database_url().unwrap()).await;
    let groups = GroupSessionService::new(s.db.clone());
    let schedule = common::new_schedule(&s.db).await.id;
    let slot = common::free_slot(&s.db, schedule, 434).await;
    let elsewhere = common::free_slot(&s.db, schedule, 436).await;
    groups
        .set_capacity(slot.id, 4, "Clinic coordinator", &sys())
        .await
        .unwrap();
    let mut a = Vec::new();
    for _ in 0..4 {
        let booked = s
            .scheduling
            .book_slot(slot.id, Uuid::new_v4(), &sys())
            .await
            .unwrap();
        a.push(booked.id);
    }
    // The first leaves a full session, the others one with places left.
    for id in &a[..2] {
        s.scheduling
            .cancel(*id, CancellationReason::PatientRequest, &sys())
            .await
            .unwrap();
    }
    s.scheduling
        .rebook(a[2], elsewhere.id, &sys())
        .await
        .unwrap();
    s.scheduling.mark_no_show(a[3], &sys()).await.unwrap();
    assert_eq!(live(&s.db, slot.id).await, 0);

    // Four places are open again, and no more.
    for n in 0..5 {
        let booked = s
            .scheduling
            .book_slot(slot.id, Uuid::new_v4(), &sys())
            .await;
        assert_eq!(booked.is_ok(), n < 4, "booking {n}");
    }

    // A slot someone blocked is not opened by a cancellation.
    let blocked = common::free_slot(&s.db, schedule, 438).await;
    let booked = s
        .scheduling
        .book_slot(blocked.id, Uuid::new_v4(), &sys())
        .await
        .unwrap();
    s.db.run(Stmt::new(
        "UPDATE slots SET status = 'blocked_out' WHERE id = $1",
        [blocked.id.into()],
    ))
    .await
    .unwrap();
    s.scheduling
        .cancel(booked.id, CancellationReason::PatientRequest, &sys())
        .await
        .unwrap();
    assert!(
        s.scheduling
            .book_slot(blocked.id, Uuid::new_v4(), &sys())
            .await
            .is_err()
    );
}

/// AD-49. A failed cancellation could roll back its own receipt. Review those bookings too.
#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL)"]
async fn group_review_includes_former_groups_and_distinguishes_recorded_rejections() {
    use patient_administration_system::db::sql::Transact;
    let s = common::build_state(&common::database_url().unwrap()).await;
    let groups = GroupSessionService::new(s.db.clone());
    let schedule = common::new_schedule(&s.db).await.id;
    let slot = common::free_slot(&s.db, schedule, 437).await.id;
    let solo = common::free_slot(&s.db, schedule, 438).await.id;
    groups
        .set_capacity(slot, 4, "Coordinator", &sys())
        .await
        .unwrap();
    let book = async |id| {
        s.scheduling
            .book_slot(id, Uuid::new_v4(), &sys())
            .await
            .unwrap()
    };
    let booking = book(slot).await;
    let missed = book(slot).await;
    let cancelled = book(slot).await;
    book(solo).await;
    let full = common::free_slot(&s.db, schedule, 439).await.id;
    groups
        .set_capacity(full, 2, "Coordinator", &sys())
        .await
        .unwrap();
    let first = book(full).await;
    let second = book(full).await;
    s.scheduling.mark_no_show(missed.id, &sys()).await.unwrap();
    s.scheduling
        .cancel(cancelled.id, CancellationReason::PatientRequest, &sys())
        .await
        .unwrap();
    groups
        .set_capacity(slot, 1, "Coordinator", &sys())
        .await
        .unwrap();
    for (id, person, action, status, day) in [
        (booking.id, booking.person_id, "cancel", "rejected", 1),
        (booking.id, booking.person_id, "cancel", "rejected", 2),
        (missed.id, booking.person_id, "cancel", "rejected", 3),
        (missed.id, missed.person_id, "confirm", "rejected", 4),
        (missed.id, missed.person_id, "cancel", "applied", 5),
    ] {
        s.db.run(Stmt::new(
            "INSERT INTO inbound_replies (id, message_id, appointment_id, person_id, action, status, received_at)
             VALUES ($1, $2, $3, $4, $5, $6, timestamptz '2026-01-01 00:00Z' + $7::int * interval '1 day')",
            [
                Uuid::new_v4().into(),
                Uuid::new_v4().to_string().into(),
                id.into(),
                person.into(),
                action.to_string().into(),
                status.to_string().into(),
                day.into(),
            ],
        )).await.unwrap();
    }
    let tx = s.db.begin_txn().await.unwrap();
    tx.run(Stmt::text("SET TRANSACTION READ ONLY"))
        .await
        .unwrap();
    let rows = tx
        .all(Stmt::text(include_str!(
            "../../operations/ad-49-group-cancellations.sql"
        )))
        .await
        .unwrap();
    tx.rollback().await.unwrap();
    let mut seen = Vec::new();
    for row in rows {
        let found = row.col::<Uuid>("slot_id").unwrap();
        assert_ne!(found, solo);
        if found == slot || found == full {
            let id = row.col::<Uuid>("appointment_id").unwrap();
            let latest = row
                .col::<Option<jiff::Timestamp>>("last_rejected_at")
                .unwrap();
            assert_eq!(
                latest,
                (id == booking.id).then(|| "2026-01-03T00:00:00Z".parse().unwrap())
            );
            seen.push(id);
        }
    }
    let mut expected = [booking.id, missed.id, first.id, second.id];
    seen.sort();
    expected.sort();
    assert_eq!(seen, expected);
}
