//! DB-gated (CQ-56): a result and its signatures are read as they stood at one moment.
//!
//! ```text
//! DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test \
//!   cargo test --test main results_store:: -- --ignored --test-threads=1
//! ```

use electronic_health_record::patients_store;
use electronic_health_record::results::{ResultRecord, SignOff};
use electronic_health_record::results_store as results;
use electronic_health_record_matcher::{HumanName, Patient};
use serde_json::json;
use sqlx::{PgPool, Row};
use std::time::Duration;

async fn db() -> PgPool {
    let url = std::env::var("DB_URL").expect("DB_URL must be set for --ignored tests");
    let db = PgPool::connect(&url).await.expect("connect");
    electronic_health_record::MIGRATOR
        .run(&db)
        .await
        .expect("migrate");
    db
}

fn record(value: &str, status: &str) -> ResultRecord {
    serde_json::from_value(json!({
        "test": "Serum potassium", "value": value, "unit": "mmol/L",
        "status": status, "issued": "2026-11-09T09:00:00Z", "performer": "Pathology"
    }))
    .unwrap()
}

/// A correction and its signature land after the list has read the current versions and before it reads the
/// signatures. The list must not show version 1 beside a signature of version 2.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn a_signature_made_while_the_list_is_read_is_not_shown_above_the_version_read() {
    let db = db().await;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let person = Patient {
        names: vec![HumanName {
            family: Some(format!("Zzresult{nanos}")),
            given: vec!["Res".into()],
            goes_by: None,
            no_middle_name: false,
        }],
        birth_date: Some("1971-07-07".into()),
        ..Default::default()
    };
    let p = patients_store::create(&db, "t", None, &person)
        .await
        .unwrap()
        .id;
    let filed = results::create(&db, &p, "lab", &record("4.0", "final"))
        .await
        .unwrap();

    // Hold the signatures table, so the list stops between its two reads.
    let mut writer = db.begin().await.unwrap();
    sqlx::query("LOCK TABLE result_signoffs IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *writer)
        .await
        .unwrap();
    let reading = tokio::spawn({
        let (db, p) = (db.clone(), p.clone());
        async move { results::list(&db, &p).await }
    });
    let mut waiting = false;
    for _ in 0..200 {
        waiting = sqlx::query(
            "SELECT EXISTS (SELECT 1 FROM pg_locks WHERE NOT granted
                 AND relation = 'result_signoffs'::regclass) AS w",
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
    assert!(waiting, "the list never reached the signatures");
    results::update(
        &mut *writer,
        &p,
        &filed.id,
        1,
        "lab",
        Some("recalibrated"),
        &record("6.9", "corrected"),
    )
    .await
    .unwrap();
    results::sign_off(&mut *writer, &p, &filed.id, 2, "dr")
        .await
        .unwrap();
    writer.commit().await.unwrap();

    let seen = reading.await.unwrap().unwrap().remove(0);
    assert_eq!(seen.current.version, 1, "what was current when read");
    assert!(
        seen.last_sign_off.is_none(),
        "a signature of a version the reader was not shown: {:?}",
        seen.last_sign_off
    );
    assert_eq!(seen.sign_off, SignOff::Unsigned);
    // And the next read has both.
    let now = results::list(&db, &p).await.unwrap().remove(0);
    assert_eq!(now.current.version, 2);
    assert_eq!(now.sign_off, SignOff::Signed);
}

/// Each result is judged by its own signatures, whatever else is on the list (AD-60): one signed again after a correction,
/// one corrected and not signed again, one withdrawn after it was signed, and one never signed.
#[tokio::test]
#[ignore = "needs Postgres: set DB_URL"]
async fn each_result_on_a_list_has_its_own_signatures_and_the_last_of_them() {
    let db = db().await;
    let person = Patient {
        names: vec![HumanName {
            family: Some(format!("Zzresult{}", uuid::Uuid::new_v4().simple())),
            given: vec!["Many".into()],
            goes_by: None,
            no_middle_name: false,
        }],
        birth_date: Some("1971-07-07".into()),
        ..Default::default()
    };
    let p = patients_store::create(&db, "t", None, &person)
        .await
        .unwrap()
        .id;
    let mut ids = Vec::new();
    // (signed at version 1, what version 2 is, signed at version 2)
    let cases = [
        (true, Some("corrected"), true),
        (true, Some("corrected"), false),
        (true, Some("entered-in-error"), false),
        (false, None, false),
    ];
    for (first, second, again) in cases {
        let id = results::create(&db, &p, "lab", &record("4.0", "final"))
            .await
            .unwrap()
            .id;
        if first {
            results::sign_off(&db, &p, &id, 1, "dr-1").await.unwrap();
        }
        if let Some(status) = second {
            let next = record("6.9", status);
            results::update(&db, &p, &id, 1, "lab", Some("recalibrated"), &next)
                .await
                .unwrap();
        }
        if again {
            results::sign_off(&db, &p, &id, 2, "dr-2").await.unwrap();
        }
        ids.push(id);
    }
    let expected = [
        (SignOff::Signed, Some((2, "dr-2")), None),
        (SignOff::ChangedSinceSignOff, Some((1, "dr-1")), Some(1)),
        (SignOff::NotApplicable, Some((1, "dr-1")), Some(1)),
        (SignOff::Unsigned, None, None),
    ];
    let now = results::list(&db, &p).await.unwrap();
    let past = results::list_at(&db, &p, jiff::Timestamp::now() + Duration::from_secs(60))
        .await
        .unwrap();
    assert_eq!((now.len(), past.len()), (4, 4));
    for (id, (state, last, signed_version)) in ids.iter().zip(expected) {
        let one = now.iter().find(|r| &r.current.id == id).unwrap();
        let of = |s: &results::StoredSignOff| (s.result_id.clone(), s.version, s.signed_by.clone());
        let last = last.map(|(version, by)| (id.clone(), version, by.to_string()));
        assert_eq!(one.sign_off, state);
        assert_eq!(one.last_sign_off.as_ref().map(of), last);
        assert_eq!(
            one.signed_version.as_ref().map(|v| v.version),
            signed_version
        );
        let then = past.iter().find(|r| &r.stored.id == id).unwrap();
        assert_eq!(then.sign_off, state);
        assert_eq!(then.last_sign_off.as_ref().map(of), last);
    }
}
