//! DB-gated: two people at one moment. A rule that looks at what is already stored, and then writes, holds only if the
//! second writer waits for the first: in each test the first has written and not yet committed, and the second must wait
//! and then be judged by what the first stored. (Emergency grants: `break_glass_store.rs`. Problem causes: `entries_store.rs`.)
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main races:: -- --ignored --test-threads=1
//! ```

use electronic_health_record::adjustments::{Adjustment, Status};
use electronic_health_record::allergies::{self, AllergyRecord, Summary};
use electronic_health_record::patients_store::{self, StoreError};
use electronic_health_record::referral::{Actor, Event};
use electronic_health_record::suspicion::{Outcome, Suspicion};
use electronic_health_record::{adjustments_store, links, referrals_store, suspicions_store};
use electronic_health_record_matcher::{HumanName, Patient};
use serde_json::json;
use sqlx::{PgPool, Row};
use std::time::Duration;

async fn db() -> PgPool {
    let db = PgPool::connect(&std::env::var("DB_URL").expect("DB_URL must be set"))
        .await
        .expect("connect");
    electronic_health_record::MIGRATOR
        .run(&db)
        .await
        .expect("migrate");
    db
}

async fn patient(db: &PgPool) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let p = Patient {
        names: vec![HumanName {
            family: Some(format!("Zzrace{nanos}")),
            given: vec!["Em".into()],
            goes_by: None,
            no_middle_name: false,
        }],
        birth_date: Some("1985-01-01".into()),
        ..Default::default()
    };
    patients_store::create(db, "t", None, &p).await.unwrap().id
}

/// Wait long enough to see that `task` is still waiting, then commit `first` and give the task's answer.
async fn waits<T: Send + 'static>(
    first: sqlx::Transaction<'static, sqlx::Postgres>,
    task: tokio::task::JoinHandle<T>,
) -> T {
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(!task.is_finished(), "the second did not wait for the first");
    first.commit().await.unwrap();
    tokio::time::timeout(Duration::from_secs(5), task)
        .await
        .expect("the second goes on when the first is done")
        .unwrap()
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn one_need_recorded_by_two_people_is_stored_once() {
    let db = db().await;
    let p = patient(&db).await;
    let today = electronic_health_record::clock::parse_day("2026-11-25").unwrap();
    let need = Adjustment {
        code: "interpreter-spoken".into(),
        note: Some("Polish".into()),
        status: Status::Active,
        review_by: None,
        reason: "they asked".into(),
        late_entry: None,
    };
    let mut first = db.begin().await.unwrap();
    adjustments_store::record(&mut *first, &p, "nurse-1", &need, today)
        .await
        .unwrap();
    let (other, at, same) = (db.clone(), p.clone(), need.clone());
    let second = tokio::spawn(async move {
        adjustments_store::record(&other, &at, "nurse-2", &same, today).await
    });
    // Another patient's need does not wait.
    let elsewhere = patient(&db).await;
    tokio::time::timeout(
        Duration::from_secs(5),
        adjustments_store::record(&db, &elsewhere, "nurse-3", &need, today),
    )
    .await
    .expect("another patient does not wait")
    .unwrap();
    match waits(first, second).await {
        Err(StoreError::BadQuery(m)) => assert!(m.contains("already recorded"), "{m}"),
        other => panic!("{other:?}"),
    }
    let all = adjustments_store::list(&db, &p, today).await.unwrap();
    assert_eq!(all.len(), 1);
}

async fn raised(db: &PgPool) -> (String, String, Suspicion, jiff::Timestamp) {
    let p = patient(db).await;
    let now: jiff::Timestamp = "2026-11-25T12:00:00Z".parse().unwrap();
    let referral = serde_json::from_value(json!({
        "recipient": "Cardiology", "reason": "r", "question": "q", "priority": "urgent"
    }))
    .unwrap();
    let id = referrals_store::request(db, "dr-1", &p, &referral, now)
        .await
        .unwrap()
        .id;
    let s: Suspicion = serde_json::from_value(json!({
        "condition": "Suspected lower gastrointestinal cancer",
        "point_of_suspicion": "2026-11-20T09:30:00Z",
        "source": "clinician", "by": "Dr A",
        "grounds": { "kind": "criterion", "detail": "NG12 criterion met" },
        "patient_told": "told",
        "pathway": "suspected-cancer-wales", "pathway_version": 1
    }))
    .unwrap();
    suspicions_store::raise(db, &p, &id, "dr-1", &s, now)
        .await
        .unwrap();
    (p, id, s, now)
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_suspicion_is_not_amended_while_another_person_ends_it() {
    let db = db().await;
    let (p, id, s, now) = raised(&db).await;
    let ruled_out: Outcome = serde_json::from_value(json!({
        "kind": "ruled-out", "by": "dr-2", "detail": "a test"
    }))
    .unwrap();
    let mut first = db.begin().await.unwrap();
    suspicions_store::end(&mut *first, &p, &id, "dr-2", 1, &ruled_out, now)
        .await
        .unwrap();
    let (other, pp, rr) = (db.clone(), p.clone(), id.clone());
    let changed = Suspicion {
        condition: "another condition".into(),
        ..s
    };
    let second = tokio::spawn(async move {
        suspicions_store::amend(&other, &pp, &rr, "dr-1", 1, Some("seen"), &changed, now).await
    });
    match waits(first, second).await {
        Err(StoreError::BadQuery(m)) => assert!(m.contains("has an outcome"), "{m}"),
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_suspicion_ended_by_two_people_has_one_outcome() {
    let db = db().await;
    let (p, id, _, now) = raised(&db).await;
    let outcome = |kind: &str| -> Outcome {
        serde_json::from_value(json!({
            "kind": kind, "detail": "a test",
            "by": (kind == "ruled-out").then_some("dr-2"),
            "diagnosis": (kind == "confirmed").then_some("the condition"),
        }))
        .unwrap()
    };
    let mut first = db.begin().await.unwrap();
    suspicions_store::end(&mut *first, &p, &id, "dr-2", 1, &outcome("ruled-out"), now)
        .await
        .unwrap();
    let (other, pp, rr, confirmed) = (db.clone(), p.clone(), id.clone(), outcome("confirmed"));
    let second = tokio::spawn(async move {
        suspicions_store::end(&other, &pp, &rr, "dr-3", 1, &confirmed, now).await
    });
    match waits(first, second).await {
        Err(StoreError::BadQuery(m)) => assert!(m.contains("already has an outcome"), "{m}"),
        other => panic!("{other:?}"),
    }
}

/// One person marks the outcome in error, amends the suspicion and records a new outcome while another is reading its
/// history. The reader sees it as it was before or as it is after, never the old versions beside the new outcome (AD-58).
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_suspicion_corrected_while_its_history_is_read_is_shown_as_it_was_at_one_moment() {
    let db = db().await;
    let (p, id, s, now) = raised(&db).await;
    let outcome = |detail: &str| -> Outcome {
        serde_json::from_value(json!({ "kind": "ruled-out", "by": "dr-2", "detail": detail }))
            .unwrap()
    };
    suspicions_store::end(&db, &p, &id, "dr-2", 1, &outcome("a test"), now)
        .await
        .unwrap();

    // Hold the table of errors, so that the reader stops after the versions and before the outcome.
    let mut writer = db.begin().await.unwrap();
    sqlx::query("LOCK TABLE referral_suspicion_outcome_errors IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *writer)
        .await
        .unwrap();
    let reading = tokio::spawn({
        let (db, p, id) = (db.clone(), p.clone(), id.clone());
        async move { suspicions_store::history(&db, &p, &id, now).await }
    });
    let mut waiting = false;
    for _ in 0..200 {
        waiting = sqlx::query(
            "SELECT EXISTS (SELECT 1 FROM pg_locks WHERE NOT granted
                 AND relation = 'referral_suspicion_outcome_errors'::regclass) AS w",
        )
        .fetch_one(&db)
        .await
        .unwrap()
        .try_get("w")
        .unwrap();
        if waiting {
            break;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    assert!(waiting, "the reader never reached the outcome");
    suspicions_store::mark_outcome_in_error(&mut *writer, &p, &id, "dr-2", 1, "wrong person", now)
        .await
        .unwrap();
    let changed = Suspicion {
        condition: "another condition".into(),
        ..s
    };
    suspicions_store::amend(
        &mut *writer,
        &p,
        &id,
        "dr-1",
        1,
        Some("seen"),
        &changed,
        now,
    )
    .await
    .unwrap();
    suspicions_store::end(&mut *writer, &p, &id, "dr-2", 2, &outcome("another"), now)
        .await
        .unwrap();

    let before = waits(writer, reading).await.unwrap();
    assert_eq!(before.versions.len(), 1);
    let ended = before.outcome.expect("it had ended when it was read");
    assert_eq!((ended.seq, ended.suspicion_version), (1, 1));
    assert!(
        before.outcomes_in_error.is_empty(),
        "current and in error at once"
    );

    let after = suspicions_store::history(&db, &p, &id, now).await.unwrap();
    assert_eq!(after.versions.len(), 2);
    let ended = after.outcome.expect("the new outcome");
    assert_eq!((ended.seq, ended.suspicion_version), (2, 2));
    assert_eq!(after.outcomes_in_error.len(), 1);
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_redirected_referral_replaced_by_two_people_is_replaced_once() {
    let db = db().await;
    let (p, old, _, now) = raised(&db).await;
    let redirect = referrals_store::Step {
        actor: Actor::Recipient,
        by: "clinic-1",
        event: Event::Redirect,
        note: Some("not ours"),
        missed: None,
    };
    referrals_store::advance(&db, &old, 1, redirect, now)
        .await
        .unwrap();
    let replacement: referrals_store::Referral = serde_json::from_value(json!({
        "recipient": "Surgery", "reason": "r", "question": "q", "priority": "urgent",
        "replaces": old
    }))
    .unwrap();
    let mut first = db.begin().await.unwrap();
    let made = referrals_store::request(&mut *first, "dr-1", &p, &replacement, now)
        .await
        .unwrap();
    let (other, pp, same) = (db.clone(), p.clone(), replacement.clone());
    let second =
        tokio::spawn(
            async move { referrals_store::request(&other, "dr-2", &pp, &same, now).await },
        );
    match waits(first, second).await {
        Err(StoreError::BadQuery(m)) => assert!(m.contains("already been replaced"), "{m}"),
        other => panic!("{other:?}"),
    }
    let all = referrals_store::for_patient(&db, &p).await.unwrap();
    let replacing: Vec<&str> = all
        .iter()
        .filter(|r| r.referral.replaces.is_some())
        .map(|r| r.id.as_str())
        .collect();
    assert_eq!(replacing, [made.id.as_str()]);
}

#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_carry_waits_for_an_amendment_and_freezes_the_source() {
    let db = db().await;
    let (p, old, mut s, now) = raised(&db).await;
    let redirect = referrals_store::Step {
        actor: Actor::Recipient,
        by: "clinic-1",
        event: Event::Redirect,
        note: Some("not ours"),
        missed: None,
    };
    referrals_store::advance(&db, &old, 1, redirect, now)
        .await
        .unwrap();
    let replacement = serde_json::from_value(json!({
        "recipient": "Surgery", "reason": "r", "question": "q", "priority": "urgent",
        "replaces": old
    }))
    .unwrap();
    let mut first = db.begin().await.unwrap();
    s.condition = "amended before transfer".into();
    suspicions_store::amend(&mut *first, &p, &old, "dr-1", 1, Some("checked"), &s, now)
        .await
        .unwrap();
    let (other, pp, rr) = (db.clone(), p.clone(), old.clone());
    let second = tokio::spawn(async move {
        let mut tx = other.begin().await.unwrap();
        let new = referrals_store::request(&mut *tx, "dr-1", &pp, &replacement, now)
            .await
            .unwrap();
        let copy = suspicions_store::carry(&mut *tx, &pp, &rr, &new.id, "dr-1", now)
            .await
            .unwrap()
            .unwrap();
        tx.commit().await.unwrap();
        copy
    });
    let copy = waits(first, second).await;
    assert_eq!(copy.suspicion, s);
    let new = copy.referral_id;
    assert_eq!(suspicions_store::told(&db, &p, &old).await.unwrap(), None);
    assert_eq!(
        suspicions_store::told(&db, &p, &new).await.unwrap(),
        Some(true)
    );
    s.condition = "amended after transfer".into();
    suspicions_store::amend(&db, &p, &new, "dr-1", 1, Some("checked"), &s, now)
        .await
        .unwrap();
    let history = suspicions_store::history(&db, &p, &old, now).await.unwrap();
    assert!(history.carried_forward && !history.open);
    assert!(matches!(
        suspicions_store::amend(&db, &p, &old, "dr-1", 2, Some("checked"), &s, now).await,
        Err(StoreError::BadQuery(_))
    ));

    // Simulate an outcome on the original from before AD-57. The data check must flag it,
    // but a legitimate amendment on the replacement alone is not a discrepancy.
    const CHECK: &str = include_str!("../../operations/data-checks/ad-57-carried-suspicions.sql");
    let flagged = || async {
        sqlx::query(CHECK)
            .fetch_all(&db)
            .await
            .unwrap()
            .iter()
            .any(|row| {
                row.get::<String, _>("original") == old
                    && row.get::<String, _>("replacement") == new
            })
    };
    assert!(!flagged().await);
    sqlx::query(
        "INSERT INTO referral_suspicion_outcomes
        (referral_id, suspicion_version, patient_id, author, kind, body)
        VALUES ($1::uuid, 2, $2::uuid, 'dr-1', 'withdrawn', $3)",
    )
    .bind(&old)
    .bind(&p)
    .bind(json!({"kind":"withdrawn","detail":"old entry"}))
    .execute(&db)
    .await
    .unwrap();
    assert!(flagged().await);
    assert!(matches!(
        suspicions_store::mark_outcome_in_error(&db, &p, &old, "dr-1", 1, "checked", now).await,
        Err(StoreError::BadQuery(_))
    ));
}

fn allergy(substance: &str, status: &str) -> AllergyRecord {
    serde_json::from_value(json!({ "substance": substance, "status": status })).unwrap()
}

/// State "no known allergies" for `p` in another task, as a second person would.
fn states_none(
    db: &PgPool,
    p: &str,
) -> tokio::task::JoinHandle<Result<allergies::Assertion, StoreError>> {
    let (db, p) = (db.clone(), p.to_string());
    tokio::spawn(
        async move { allergies::assert_none_known(&db, &p, 0, "dr-2", None, true, true).await },
    )
}

fn refused_as_active(got: Result<allergies::Assertion, StoreError>) {
    match got {
        Err(StoreError::BadQuery(m)) => assert!(m.contains("active allergy"), "{m}"),
        other => panic!("{other:?}"),
    }
}

/// AC-6, H-018: "no known allergies" is refused while an allergy stands, so it must also wait for one being written.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn no_known_allergies_is_not_stated_while_an_allergy_is_being_recorded_or_made_active_again()
{
    let db = db().await;
    let p = patient(&db).await;
    let mut first = db.begin().await.unwrap();
    allergies::create(
        &mut *first,
        &p,
        "nurse-1",
        None,
        &allergy("Latex", "active"),
    )
    .await
    .unwrap();
    let second = states_none(&db, &p);
    // Another patient's statement does not wait.
    let elsewhere = patient(&db).await;
    tokio::time::timeout(Duration::from_secs(5), states_none(&db, &elsewhere))
        .await
        .expect("another patient does not wait")
        .unwrap()
        .unwrap();
    refused_as_active(waits(first, second).await);

    let q = patient(&db).await;
    let ended = allergies::create(&db, &q, "nurse-1", None, &allergy("Dust", "inactive"))
        .await
        .unwrap();
    let mut first = db.begin().await.unwrap();
    allergies::update(
        &mut *first,
        &q,
        &ended.id,
        1,
        "nurse-1",
        None,
        &allergy("Dust", "active"),
    )
    .await
    .unwrap();
    refused_as_active(waits(first, states_none(&db, &q)).await);
}

/// The other way round: the statement was first, so the allergy waits, is recorded, and outranks it.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn an_allergy_recorded_while_none_known_is_being_stated_waits_and_then_outranks_it() {
    let db = db().await;
    let p = patient(&db).await;
    let mut first = db.begin().await.unwrap();
    allergies::assert_none_known(&mut *first, &p, 0, "dr-2", None, true, true)
        .await
        .unwrap();
    let (other, at) = (db.clone(), p.clone());
    let second = tokio::spawn(async move {
        allergies::create(&other, &at, "nurse-1", None, &allergy("Latex", "active")).await
    });
    waits(first, second).await.unwrap();
    let all = allergies::list(&db, &p).await.unwrap();
    let said = allergies::statement(&db, &p).await.unwrap();
    assert!(said.as_ref().is_some_and(|s| s.no_known_allergies));
    assert!(
        matches!(
            allergies::summarise(&all, said.as_ref()),
            Summary::Active { .. }
        ),
        "an active allergy outranks the statement"
    );
}

/// A record being merged in brings its allergies: the statement waits for the merge, and is refused by what it brought.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn no_known_allergies_is_not_stated_while_a_record_with_an_allergy_is_being_merged_in() {
    let db = db().await;
    let (target, source) = (patient(&db).await, patient(&db).await);
    allergies::create(&db, &source, "nurse-1", None, &allergy("Latex", "active"))
        .await
        .unwrap();
    let mut first = db.begin().await.unwrap();
    links::merge(&mut *first, &target, &source, "dr-1", "the same person")
        .await
        .unwrap();
    refused_as_active(waits(first, states_none(&db, &target)).await);
}

/// The other way round: a merge waits for the statement, and then the allergy it brings outranks it.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_merge_waits_while_none_known_is_being_stated_and_its_allergy_then_outranks_it() {
    let db = db().await;
    let (target, source) = (patient(&db).await, patient(&db).await);
    allergies::create(&db, &source, "nurse-1", None, &allergy("Latex", "active"))
        .await
        .unwrap();
    let mut first = db.begin().await.unwrap();
    allergies::assert_none_known(&mut *first, &target, 0, "dr-2", None, true, true)
        .await
        .unwrap();
    let (other, t, s) = (db.clone(), target.clone(), source.clone());
    let second =
        tokio::spawn(async move { links::merge(&other, &t, &s, "dr-1", "the same person").await });
    waits(first, second).await.unwrap();
    assert!(matches!(
        allergies::summary(&db, &target).await.unwrap(),
        Summary::Active { .. }
    ));
}
