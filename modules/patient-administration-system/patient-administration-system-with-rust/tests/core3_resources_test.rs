//! CORE-3: a room, clinician or piece of equipment cannot be in two places at once.
//! Needs PostgreSQL: `cargo test -- --ignored`.

use crate::common;

use jiff::{SignedDuration, Timestamp};
use patient_administration_system::api::rest::AppState;
use patient_administration_system::db::repositories::audit::UserContext;
use patient_administration_system::db::repositories::schedule::ScheduleRepository;
use patient_administration_system::db::repositories::slot::SlotRepository;
use patient_administration_system::models::schedule::{Schedule, ScheduleOwner, Slot, SlotStatus};
use uuid::Uuid;

fn sys() -> UserContext {
    UserContext::system()
}

async fn schedule(s: &AppState, owner: ScheduleOwner, service: &str) -> Uuid {
    ScheduleRepository::create(&s.db, &Schedule::new(owner, service.into()))
        .await
        .unwrap()
        .id
}

async fn slot(s: &AppState, schedule: Uuid, start: Timestamp, mins: i64) -> Uuid {
    SlotRepository::create(
        &s.db,
        &Slot::new(schedule, start, start + SignedDuration::from_mins(mins)),
    )
    .await
    .unwrap()
    .id
}

fn when() -> Timestamp {
    Timestamp::now()
        + patient_administration_system::time::try_days(
            30 + (Uuid::new_v4().as_u128() % 3000) as i64,
        )
        .unwrap()
}

async fn state() -> AppState {
    common::build_state(&common::database_url().unwrap()).await
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn two_schedules_of_one_room_cannot_both_hold_a_busy_slot_at_the_same_time() {
    let s = state().await;
    let room = Uuid::new_v4();
    let (a, b) = (
        schedule(&s, ScheduleOwner::Room(room), "cardiology").await,
        schedule(&s, ScheduleOwner::Room(room), "dermatology").await,
    );
    let t = when();
    let (sa, sb) = (
        slot(&s, a, t, 30).await,
        slot(&s, b, t + SignedDuration::from_mins(15), 30).await,
    );
    s.scheduling
        .book_slot(sa, Uuid::new_v4(), &sys())
        .await
        .unwrap();
    let err = s
        .scheduling
        .book_slot(sb, Uuid::new_v4(), &sys())
        .await
        .unwrap_err();
    assert!(err.to_string().contains("already booked"), "{err}");
    // The refused slot is untouched.
    let after = SlotRepository::find_by_id(&s.db, sb)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(after.status, SlotStatus::Free);
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn different_owners_and_back_to_back_slots_are_fine_and_a_cancel_frees_the_room() {
    let s = state().await;
    let t = when();
    // Different rooms at the same time.
    let (r1, r2) = (
        schedule(&s, ScheduleOwner::Room(Uuid::new_v4()), "x").await,
        schedule(&s, ScheduleOwner::Room(Uuid::new_v4()), "x").await,
    );
    let (s1, s2) = (slot(&s, r1, t, 30).await, slot(&s, r2, t, 30).await);
    s.scheduling
        .book_slot(s1, Uuid::new_v4(), &sys())
        .await
        .unwrap();
    s.scheduling
        .book_slot(s2, Uuid::new_v4(), &sys())
        .await
        .unwrap();

    // The same room, one slot ending exactly when the next starts: no overlap.
    let room = Uuid::new_v4();
    let (a, b) = (
        schedule(&s, ScheduleOwner::Room(room), "x").await,
        schedule(&s, ScheduleOwner::Room(room), "y").await,
    );
    let (sa, sb) = (
        slot(&s, a, t, 30).await,
        slot(&s, b, t + SignedDuration::from_mins(30), 30).await,
    );
    let appt = s
        .scheduling
        .book_slot(sa, Uuid::new_v4(), &sys())
        .await
        .unwrap();
    s.scheduling
        .book_slot(sb, Uuid::new_v4(), &sys())
        .await
        .unwrap();

    // Cancelling frees the room for an overlapping booking through the other schedule.
    let sc = slot(&s, b, t, 30).await;
    assert!(
        s.scheduling
            .book_slot(sc, Uuid::new_v4(), &sys())
            .await
            .is_err()
    );
    s.scheduling
        .cancel(
            appt.id,
            patient_administration_system::models::appointment::CancellationReason::PatientRequest,
            &sys(),
        )
        .await
        .unwrap();
    s.scheduling
        .book_slot(sc, Uuid::new_v4(), &sys())
        .await
        .unwrap();
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn a_clinician_and_a_piece_of_equipment_are_resources_too() {
    let s = state().await;
    let t = when();
    for owner in [
        ScheduleOwner::Practitioner(Uuid::new_v4()),
        ScheduleOwner::Equipment(Uuid::new_v4()),
        ScheduleOwner::Bed(Uuid::new_v4()),
    ] {
        let (a, b) = (
            schedule(&s, owner.clone(), "x").await,
            schedule(&s, owner.clone(), "y").await,
        );
        let (sa, sb) = (slot(&s, a, t, 30).await, slot(&s, b, t, 30).await);
        s.scheduling
            .book_slot(sa, Uuid::new_v4(), &sys())
            .await
            .unwrap();
        assert!(
            s.scheduling
                .book_slot(sb, Uuid::new_v4(), &sys())
                .await
                .is_err(),
            "{owner:?}"
        );
    }
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn equipment_is_a_stored_owner_kind() {
    let s = state().await;
    let eq = Uuid::new_v4();
    let id = schedule(&s, ScheduleOwner::Equipment(eq), "mri").await;
    let back = ScheduleRepository::find_by_id(&s.db, id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(back.owner, ScheduleOwner::Equipment(eq));
    let by_owner = ScheduleRepository::list_by_owner(&s.db, "equipment", eq)
        .await
        .unwrap();
    assert_eq!(by_owner.len(), 1);
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn two_bookings_arriving_together_through_two_schedules_cannot_both_win() {
    let s = state().await;
    let room = Uuid::new_v4();
    let (a, b) = (
        schedule(&s, ScheduleOwner::Room(room), "x").await,
        schedule(&s, ScheduleOwner::Room(room), "y").await,
    );
    let t = when();
    let (sa, sb) = (slot(&s, a, t, 30).await, slot(&s, b, t, 30).await);
    let ctx = sys();
    let (p, q) = (Uuid::new_v4(), Uuid::new_v4());
    let (r1, r2) = tokio::join!(
        s.scheduling.book_slot(sa, p, &ctx),
        s.scheduling.book_slot(sb, q, &ctx)
    );
    assert_eq!(
        [r1.is_ok(), r2.is_ok()].iter().filter(|x| **x).count(),
        1,
        "exactly one booking wins"
    );
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn moving_a_patient_into_a_taken_room_is_refused_and_leaves_them_where_they_were() {
    let s = state().await;
    let room = Uuid::new_v4();
    let (a, b) = (
        schedule(&s, ScheduleOwner::Room(room), "x").await,
        schedule(&s, ScheduleOwner::Room(room), "y").await,
    );
    let t = when();
    let (own, taken, target) = (
        slot(&s, a, t, 30).await,
        slot(&s, a, t + SignedDuration::from_hours(3), 30).await,
        slot(&s, b, t + SignedDuration::from_hours(3), 30).await,
    );
    let person = Uuid::new_v4();
    let appt = s.scheduling.book_slot(own, person, &sys()).await.unwrap();
    s.scheduling
        .book_slot(taken, Uuid::new_v4(), &sys())
        .await
        .unwrap();
    assert!(s.scheduling.rebook(appt.id, target, &sys()).await.is_err());
    let now = patient_administration_system::db::repositories::appointment::AppointmentRepository::find_by_id(&s.db, appt.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        now.status,
        patient_administration_system::models::appointment::AppointmentStatus::Booked
    );
}

/// How many booked appointments the person holds.
async fn live_appointments(s: &AppState, person: Uuid) -> usize {
    patient_administration_system::db::repositories::appointment::AppointmentRepository::list_by_patient(&s.db, person)
        .await
        .unwrap()
        .iter()
        .filter(|a| {
            a.status == patient_administration_system::models::appointment::AppointmentStatus::Booked
        })
        .count()
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn one_patient_cannot_be_booked_with_two_clinicians_at_once() {
    let s = state().await;
    let a = schedule(&s, ScheduleOwner::Practitioner(Uuid::new_v4()), "x").await;
    let b = schedule(&s, ScheduleOwner::Practitioner(Uuid::new_v4()), "y").await;
    let t = when();
    let ctx = sys();
    for i in 0..20 {
        let at = t + SignedDuration::from_hours(2 * i);
        let (sa, sb) = (slot(&s, a, at, 30).await, slot(&s, b, at, 30).await);
        let person = Uuid::new_v4();
        let (r1, r2) = tokio::join!(
            s.scheduling.book_slot(sa, person, &ctx),
            s.scheduling.book_slot(sb, person, &ctx)
        );
        assert!(r1.is_ok() != r2.is_ok(), "exactly one wins, round {i}");
        assert_eq!(live_appointments(&s, person).await, 1);
    }
    // Back to back is not at once.
    let first = slot(&s, a, t - SignedDuration::from_hours(3), 30).await;
    let next = slot(&s, b, t - SignedDuration::from_mins(150), 30).await;
    let person = Uuid::new_v4();
    let (r1, r2) = tokio::join!(
        s.scheduling.book_slot(first, person, &ctx),
        s.scheduling.book_slot(next, person, &ctx)
    );
    assert!(r1.is_ok() && r2.is_ok());
}

#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn a_series_racing_a_slot_booking_cannot_double_book() {
    use patient_administration_system::models::appointment_series::{
        Frequency, RecurrenceEnd, RecurrenceRule,
    };
    use patient_administration_system::scheduling::series::CreateSeriesInput;
    let s = state().await;
    let a = schedule(&s, ScheduleOwner::Practitioner(Uuid::new_v4()), "x").await;
    let t = when();
    let ctx = sys();
    for i in 0..20 {
        let at = t + SignedDuration::from_hours(2 * i);
        let sa = slot(&s, a, at, 30).await;
        let person = Uuid::new_v4();
        let series = CreateSeriesInput {
            person_id: person,
            worker_id: None,
            service_type: "x".into(),
            start_datetime: at,
            duration_minutes: 30,
            rule: RecurrenceRule {
                frequency: Frequency::Daily,
                interval: 1,
                by_weekday: None,
                end: RecurrenceEnd::Count { count: 1 },
            },
            reason: None,
        };
        let (r1, r2) = tokio::join!(
            s.scheduling.book_slot(sa, person, &ctx),
            s.series.create(series, &ctx)
        );
        assert!(r1.is_ok() != r2.is_ok(), "exactly one wins, round {i}");
        assert_eq!(live_appointments(&s, person).await, 1);
    }
}

/// FND-70: a series is read back with its appointments, alone and in the patient's list.
#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn a_series_is_read_back_with_its_appointments() {
    use patient_administration_system::models::appointment_series::{
        Frequency, RecurrenceEnd, RecurrenceRule,
    };
    use patient_administration_system::scheduling::series::CreateSeriesInput;
    let s = state().await;
    let person = Uuid::new_v4();
    let input = CreateSeriesInput {
        person_id: person,
        worker_id: None,
        service_type: "x".into(),
        start_datetime: when(),
        duration_minutes: 30,
        rule: RecurrenceRule {
            frequency: Frequency::Daily,
            interval: 1,
            by_weekday: None,
            end: RecurrenceEnd::Count { count: 3 },
        },
        reason: None,
    };
    let made = s.series.create(input, &sys()).await.unwrap();
    let read = s.series.get_with_occurrences(made.series.id).await.unwrap();
    let read = read.expect("the series");
    assert_eq!(read.series.id, made.series.id);
    let ids = |list: &[patient_administration_system::models::appointment::Appointment]| {
        list.iter()
            .map(|a| a.id)
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert_eq!(read.appointments.len(), 3);
    assert_eq!(ids(&read.appointments), ids(&made.appointments));
    let listed = s.series.list_by_patient(person).await.unwrap();
    assert_eq!(
        listed.iter().map(|l| l.id).collect::<Vec<_>>(),
        [made.series.id]
    );
    let nobody = s.series.get_with_occurrences(Uuid::new_v4()).await.unwrap();
    assert!(nobody.is_none());
}

/// One occurrence at `at`, for a new patient, with `clinician`.
fn series_with(
    clinician: Uuid,
    at: Timestamp,
) -> patient_administration_system::scheduling::series::CreateSeriesInput {
    use patient_administration_system::models::appointment_series::{
        Frequency, RecurrenceEnd, RecurrenceRule,
    };
    patient_administration_system::scheduling::series::CreateSeriesInput {
        person_id: Uuid::new_v4(),
        worker_id: Some(clinician),
        service_type: "x".into(),
        start_datetime: at,
        duration_minutes: 30,
        rule: RecurrenceRule {
            frequency: Frequency::Daily,
            interval: 1,
            by_weekday: None,
            end: RecurrenceEnd::Count { count: 1 },
        },
        reason: None,
    }
}

// AD-48: a series checked the patient's other bookings and not the clinician's, and booking a slot did not
// look at the series, so one clinician could be given two patients at once.
#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL); run with `cargo test -- --ignored`"]
async fn a_series_and_a_slot_cannot_book_one_clinician_at_once() {
    use patient_administration_system::models::appointment::CancellationReason;
    let s = state().await;
    let ctx = sys();
    let clinician = Uuid::new_v4();
    let clinic = schedule(&s, ScheduleOwner::Practitioner(clinician), "x").await;
    let t = when();
    let h = |n: i64| t + SignedDuration::from_hours(n);
    let half_past = |n: i64| h(n) + SignedDuration::from_mins(15);

    // The clinician's slot is taken: no series at that time, but one straight after it.
    let taken = slot(&s, clinic, h(0), 30).await;
    s.scheduling
        .book_slot(taken, Uuid::new_v4(), &ctx)
        .await
        .unwrap();
    let refused = series_with(clinician, half_past(0));
    let patient = refused.person_id;
    let err = s.series.create(refused, &ctx).await.unwrap_err();
    assert!(err.to_string().contains("already booked"), "{err}");
    assert_eq!(live_appointments(&s, patient).await, 0, "nothing is left");
    let after = h(0) + SignedDuration::from_mins(30);
    s.series
        .create(series_with(clinician, after), &ctx)
        .await
        .unwrap();

    // A series has the clinician: no second series and no slot, until it is cancelled.
    let first = s
        .series
        .create(series_with(clinician, h(2)), &ctx)
        .await
        .unwrap();
    assert!(
        s.series
            .create(series_with(clinician, half_past(2)), &ctx)
            .await
            .is_err()
    );
    let free = slot(&s, clinic, half_past(2), 30).await;
    let err = s
        .scheduling
        .book_slot(free, Uuid::new_v4(), &ctx)
        .await
        .unwrap_err();
    assert!(err.to_string().contains("already booked"), "{err}");
    // Somebody else is free then.
    s.series
        .create(series_with(Uuid::new_v4(), h(2)), &ctx)
        .await
        .unwrap();
    s.series
        .cancel(first.series.id, CancellationReason::Other, &ctx)
        .await
        .unwrap();
    s.scheduling
        .book_slot(free, Uuid::new_v4(), &ctx)
        .await
        .unwrap();

    // Arriving together, exactly one gets the clinician.
    for i in 0..20 {
        let at = h(4 + i);
        let open = slot(&s, clinic, at, 30).await;
        let (r1, r2) = tokio::join!(
            s.scheduling.book_slot(open, Uuid::new_v4(), &ctx),
            s.series.create(series_with(clinician, at), &ctx)
        );
        assert!(r1.is_ok() != r2.is_ok(), "exactly one wins, round {i}");
    }
}

/// AD-49, FR-101. Load older bookings directly, since the current booking guards refuse clashes.
#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL)"]
async fn the_double_booking_report_lists_each_clinician_clash_once() {
    use patient_administration_system::db::repositories::appointment::AppointmentRepository;
    use patient_administration_system::db::row::RowExt;
    use patient_administration_system::db::sql::{Conn, Stmt, Transact};
    use patient_administration_system::models::appointment::{Appointment, AppointmentStatus};

    let s = state().await;
    let worker = Uuid::new_v4();
    let clinic = schedule(&s, ScheduleOwner::Practitioner(worker), "x").await;
    let other = schedule(&s, ScheduleOwner::Practitioner(worker), "y").await;
    let room = schedule(&s, ScheduleOwner::Room(worker), "x").await;
    let t: Timestamp = "2026-01-12T09:00:00Z".parse().unwrap();
    let at = |minutes| t + SignedDuration::from_mins(minutes);
    let series = s
        .series
        .create(series_with(worker, t), &sys())
        .await
        .unwrap();
    let occurrence = series.appointments[0].id;

    // A slot booking takes its clinician from the schedule. A group slot may still read free.
    let visit = |minute, slot_id| {
        let mut a = Appointment::new(Uuid::new_v4(), at(minute), at(minute + 30));
        a.slot_id = slot_id;
        if slot_id.is_none() {
            a.worker_id = Some(worker);
        }
        a.status = AppointmentStatus::Booked;
        a
    };
    let mut direct = visit(0, None);
    direct.status = AppointmentStatus::Fulfilled;
    let first = visit(15, Some(slot(&s, clinic, at(15), 30).await));
    let next = visit(30, Some(slot(&s, clinic, at(30), 30).await));
    let cross = visit(45, Some(slot(&s, other, at(45), 30).await));
    let mut tied = [occurrence, direct.id];
    tied.sort_unstable();
    let [a, b] = tied;
    // A long visit overlaps both shorter visits, even across the gap between them.
    let mut long = visit(90, None);
    long.end_datetime = at(180);
    let early = visit(100, None);
    let late = visit(140, None);
    let expected = [
        (a, b),
        (a, first.id),
        (b, first.id),
        (next.id, cross.id),
        (long.id, early.id),
        (long.id, late.id),
    ];

    let mut cancelled = visit(5, None);
    cancelled.status = AppointmentStatus::Cancelled;
    let mut missed = visit(5, None);
    missed.status = AppointmentStatus::NoShow;
    let mut deleted = visit(5, None);
    deleted.deleted_at = Some(t);
    let mut elsewhere = visit(5, None);
    elsewhere.worker_id = Some(Uuid::new_v4());
    let mut empty = visit(5, None);
    empty.end_datetime = empty.start_datetime;
    for booking in [
        direct,
        first,
        next,
        cross,
        long,
        early,
        late,
        cancelled,
        missed,
        deleted,
        elsewhere,
        empty,
        visit(5, Some(slot(&s, room, at(5), 30).await)),
    ] {
        AppointmentRepository::create(&s.db, &booking)
            .await
            .unwrap();
    }

    let tx = s.db.begin_txn().await.unwrap();
    tx.run(Stmt::text("SET TRANSACTION READ ONLY"))
        .await
        .unwrap();
    let rows = tx
        .all(Stmt::text(include_str!(
            "../../operations/ad-49-double-bookings.sql"
        )))
        .await
        .unwrap();
    let mut pairs = Vec::new();
    for row in rows {
        if row.col::<Uuid>("worker_id").unwrap() == worker {
            pairs.push((
                row.col::<Uuid>("first_id").unwrap(),
                row.col::<Uuid>("second_id").unwrap(),
            ));
        }
    }
    tx.rollback().await.unwrap();
    assert_eq!(pairs, expected);
}

fn series_check() -> std::process::Command {
    let mut cmd = common::bare_command(env!("CARGO_BIN_EXE_pas-check-series"));
    cmd.env("APP_ENV", "test");
    cmd
}

// NFR-41, AD-49. A configuration error must not look like an empty report.
#[test]
fn series_check_requires_the_clinic_zone_and_withholds_connection_details() {
    let secret = "synthetic-connection-marker";
    for zone in [None, Some("Invalid/Zone"), Some("Europe/London")] {
        let mut cmd = series_check();
        if let Some(zone) = zone {
            cmd.env("PAS_TIMEZONE", zone);
        }
        let out = cmd.env("DATABASE_URL", secret).output().unwrap();
        let error = String::from_utf8(out.stderr).unwrap();
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        assert!(!error.contains(secret));
        assert_eq!(
            error.contains("PAS_TIMEZONE"),
            zone != Some("Europe/London")
        );
    }
    let out = series_check()
        .env("APP_ENV", "production")
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("development or test")
    );
}

// FR-268, AD-49, H-26. Recreate old series directly, without using the
// corrected scheduling code to generate either the data or the answers.
#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL)"]
async fn series_check_reports_clock_and_week_shifts_without_moving_visits() {
    use patient_administration_system::db::repositories::appointment::AppointmentRepository;
    use patient_administration_system::db::repositories::appointment_series::AppointmentSeriesRepository;
    use patient_administration_system::models::appointment::{Appointment, AppointmentStatus};
    use patient_administration_system::models::appointment_series::{
        AppointmentSeries, Frequency, RecurrenceEnd, RecurrenceRule, SeriesStatus,
    };
    use serde_json::{Value, json};

    let s = state().await;
    let series = |first: &str, interval, count| {
        AppointmentSeries::new(
            Uuid::new_v4(),
            "synthetic service",
            first.parse().unwrap(),
            30,
            RecurrenceRule {
                frequency: Frequency::Weekly,
                interval,
                by_weekday: None,
                end: RecurrenceEnd::Count { count },
            },
        )
    };
    let visit = |plan: &AppointmentSeries, at: &str| {
        let start = at.parse::<Timestamp>().unwrap();
        let mut a = Appointment::new(plan.person_id, start, start + SignedDuration::from_mins(30));
        a.series_id = Some(plan.id);
        a.status = AppointmentStatus::Booked;
        a
    };

    let spring = series("2026-03-23T09:00:00Z", 1, 3);
    let mut winter = series("2024-12-23T09:00:00Z", 2, 2);
    winter.status = SeriesStatus::Cancelled;
    let autumn = series("2026-10-19T08:00:00Z", 1, 2);
    let invalid = series("2024-02-01T10:00:00Z", 0, 1);
    // More than a page of missing visits. A report that stops after 64
    // series must fail this test even on an otherwise empty database.
    let missing_at = "2026-07-06T10:00:00Z";
    let missing: Vec<_> = (0..65).map(|_| series(missing_at, 1, 1)).collect();
    let mut plans = vec![&spring, &winter, &autumn, &invalid];
    plans.extend(&missing);
    for &plan in &plans {
        AppointmentSeriesRepository::create(&s.db, plan)
            .await
            .unwrap();
    }
    let late = visit(&spring, "2026-03-30T09:00:00Z");
    let mut skipped = visit(&winter, "2025-01-13T09:00:00Z");
    skipped.status = AppointmentStatus::Cancelled;
    let mut deleted = visit(&spring, "2026-03-30T08:00:00Z");
    deleted.deleted_at = Some(Timestamp::now());
    let mut cancelled = visit(&autumn, "2026-10-26T09:00:00Z");
    cancelled.status = AppointmentStatus::Cancelled;
    for a in [
        &visit(&spring, "2026-03-23T09:00:00Z"),
        &late,
        &deleted,
        &visit(&spring, "2026-04-06T08:00:00Z"),
        &visit(&winter, "2024-12-23T09:00:00Z"),
        &skipped,
        &visit(&autumn, "2026-10-19T08:00:00Z"),
        &cancelled,
    ] {
        AppointmentRepository::create(&s.db, a).await.unwrap();
    }

    let out = series_check()
        .env("PAS_TIMEZONE", "Europe/London")
        .env("DATABASE_URL", common::database_url().unwrap())
        .output()
        .unwrap();
    assert!(out.status.success(), "series check failed");
    let rows = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|row| plans.iter().any(|p| row["series_id"] == json!(p.id)))
        .collect::<Vec<_>>();
    let difference = |id: Uuid, start: &str, count: usize, ids: Vec<Uuid>| {
        json!({
            "finding":"difference", "series_id":id, "start":start,
            "planned_count":count, "appointment_ids":ids,
        })
    };
    let mut expected = vec![
        difference(spring.id, "2026-03-30T08:00:00Z", 1, vec![]),
        difference(spring.id, "2026-03-30T09:00:00Z", 0, vec![late.id]),
        difference(winter.id, "2025-01-06T09:00:00Z", 1, vec![]),
        difference(winter.id, "2025-01-13T09:00:00Z", 0, vec![skipped.id]),
        json!({"finding":"uncheckable", "series_id":invalid.id}),
    ];
    expected.extend(
        missing
            .iter()
            .map(|p| difference(p.id, missing_at, 1, vec![])),
    );
    expected.sort_by_key(|r| r["series_id"].as_str().unwrap().to_owned());
    assert_eq!(rows, expected);
    for a in [late, skipped] {
        let read = AppointmentRepository::find_by_id(&s.db, a.id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(read.start_datetime, a.start_datetime);
    }
}
