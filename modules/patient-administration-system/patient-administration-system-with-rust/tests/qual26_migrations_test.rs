//! QUAL-26: every migration after the last forward-only one can be undone and done again. Needs
//! PostgreSQL: `cargo test -- --ignored`.
//!
//! The test makes its own empty databases on the server `DATABASE_URL` points at. One is migrated all the
//! way, taken down to just after `m20260601_000006_delegate_identity` (forward-only by design: undoing it
//! would lose identity data) and migrated up again; the other is migrated only to that point. A `down`
//! that does nothing leaves a column, index or constraint behind, so the schemas differ or the second
//! `up` fails on it.

use crate::common;

use patient_administration_system::db::connect;
use patient_administration_system::db::row::RowExt;
use patient_administration_system::db::sql::{Conn, Pool, Stmt};
use patient_administration_system::{Error, Result};

/// The last forward-only migration: it has no down file.
const FORWARD_ONLY: i64 = 20260601000006;

fn fail(e: sqlx::migrate::MigrateError) -> Error {
    Error::internal(e.to_string())
}

/// Every column, constraint and index in `public`, one sorted line each, without the migrations table.
async fn schema(db: &Pool) -> Result<Vec<String>> {
    let sql = "SELECT 'column ' || table_name || '.' || column_name || ' ' || data_type || ' ' || is_nullable \
                      || ' ' || coalesce(column_default, '') AS line \
                 FROM information_schema.columns \
                WHERE table_schema = 'public' AND table_name <> '_sqlx_migrations' \
               UNION ALL \
               SELECT 'constraint ' || conrelid::regclass || ' ' || conname || ' ' || pg_get_constraintdef(oid) \
                 FROM pg_constraint \
                WHERE connamespace = 'public'::regnamespace AND conrelid <> '_sqlx_migrations'::regclass \
               UNION ALL \
               SELECT 'index ' || tablename || ' ' || indexdef \
                 FROM pg_indexes \
                WHERE schemaname = 'public' AND tablename <> '_sqlx_migrations' \
               ORDER BY 1";
    db.all(Stmt::text(sql))
        .await?
        .iter()
        .map(|r| r.col::<String>("line"))
        .collect()
}

pub(super) async fn with_fresh_database<T>(
    url: &str,
    work: impl AsyncFnOnce(&Pool) -> Result<T>,
) -> T {
    let admin = connect(url).await.expect("connect");
    let name = format!("pas_qual26_{}", uuid::Uuid::new_v4().simple());
    admin
        .batch(&format!("CREATE DATABASE {name}"))
        .await
        .expect("create database");
    let result = async {
        let db = connect(&common::with_database(url, &name)).await?;
        let out = work(&db).await;
        db.close().await;
        out
    }
    .await;
    admin
        .batch(&format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)"))
        .await
        .expect("drop database");
    result.unwrap_or_else(|e| panic!("on a fresh database: {e}"))
}

#[tokio::test]
#[ignore]
async fn migrations_after_the_forward_only_one_go_down_and_up_again_and_leave_the_same_schema() {
    let url = common::database_url().unwrap();
    let undo = migration::MIGRATOR
        .iter()
        .filter(|m| m.migration_type.is_down_migration())
        .count() as u32;
    assert!(undo > 30, "only {undo} migrations would be exercised");

    let base = with_fresh_database(&url, async |db| {
        migration::up_to(db, FORWARD_ONLY).await.map_err(fail)?;
        schema(db).await
    })
    .await;

    let (full, down, again) = with_fresh_database(&url, async |db| {
        migration::up(db).await.map_err(fail)?;
        let full = schema(db).await?;
        migration::down(db, undo).await.map_err(fail)?;
        let down = schema(db).await?;
        migration::up(db).await.map_err(fail)?;
        Ok((full, down, schema(db).await?))
    })
    .await;

    let diff = |a: &[String], b: &[String]| -> Vec<String> {
        let mut d: Vec<String> = a
            .iter()
            .filter(|l| !b.contains(l))
            .map(|l| format!("- {l}"))
            .collect();
        d.extend(
            b.iter()
                .filter(|l| !a.contains(l))
                .map(|l| format!("+ {l}")),
        );
        d
    };
    assert_eq!(
        diff(&base, &down),
        Vec::<String>::new(),
        "after down, the schema is not what migrating only to {FORWARD_ONLY} gives"
    );
    assert_eq!(
        diff(&full, &again),
        Vec::<String>::new(),
        "migrating up again does not rebuild the same schema"
    );
}

// AD-101, FR-18, FR-48. A previous receipt is still a retry after migration.
// Never discard either carrier's row to restore the old global key.
#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL)"]
async fn carrier_upgrade_preserves_known_and_unknown_origins_and_refuses_a_lossy_rollback() {
    let url = common::database_url().unwrap();
    let (keys, refused, remaining) = with_fresh_database(&url, async |db| {
        migration::up_to(db, 20_261_227_000_105).await.map_err(fail)?;
        db.batch(
            "INSERT INTO inbound_texts (id, message_id, carrier, from_e164, body, received_at, person_id, intent, outcome, appointment_id)
             VALUES (gen_random_uuid(), 'matched', 'label', '+447700900123', 'YES', now(), gen_random_uuid(), 'confirm', 'applied', gen_random_uuid());
             INSERT INTO audit_log (id, entity_type, entity_id, action, user_id)
             SELECT gen_random_uuid(), 'inbound_text', id, 'received', 'carrier:first' FROM inbound_texts;
             INSERT INTO inbound_replies (id, message_id, action, appointment_id, person_id, channel, status, received_at)
             SELECT gen_random_uuid(), message_id, 'confirm', appointment_id, person_id, 'sms', 'applied', received_at FROM inbound_texts;
             INSERT INTO inbound_replies (id, message_id, action, appointment_id, person_id, status, received_at)
             VALUES (gen_random_uuid(), 'unknown', 'confirm', gen_random_uuid(), gen_random_uuid(), 'applied', now())"
        ).await?;
        migration::up_to(db, 20_261_228_000_106).await.map_err(fail)?;
        let keys = db.all(Stmt::text(
            "SELECT carrier_key FROM inbound_replies ORDER BY message_id"
        )).await?.iter().map(|row| row.col::<Option<String>>("carrier_key")).collect::<Result<Vec<_>>>()?;
        db.batch(
            "INSERT INTO inbound_replies (id, message_id, carrier_key, action, appointment_id, person_id, status, received_at)
             VALUES (gen_random_uuid(), 'matched', encode(sha256('second'::bytea), 'hex'), 'confirm', gen_random_uuid(), gen_random_uuid(), 'applied', now())"
        ).await?;
        let refused = migration::down(db, 1).await.is_err();
        let remaining = db.all(Stmt::text(
            "SELECT carrier_key FROM inbound_replies WHERE message_id = 'matched'"
        )).await?.len();
        Ok((keys, refused, remaining))
    }).await;
    let first = patient_administration_system::exports::digest(b"first");
    assert_eq!(keys, [Some(first), None]);
    assert!(refused);
    assert_eq!(remaining, 2);
}

// AD-100. Do not label the old 500-character copies as either exact or
// definitely shortened. A rollback must never trim a newer record.
#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL)"]
async fn old_texts_at_the_cap_have_unknown_completeness() {
    let url = common::database_url().unwrap();
    use patient_administration_system::api::rest::AppState;
    use patient_administration_system::streaming::InMemoryEventPublisher;
    use std::sync::Arc;

    let (flags, open, refused, retained) = with_fresh_database(&url, async |db| {
        migration::up_to(db, 20_261_228_000_106).await.map_err(fail)?;
        db.batch(
            "INSERT INTO inbound_texts (id, message_id, from_e164, body, received_at, intent, outcome)
             SELECT gen_random_uuid(), n::text, '+447700900123', 'HELP' || repeat('!', n - 4), now(), 'help', 'help'
               FROM generate_series(499, 500) AS n"
        ).await?;
        migration::up_to(db, 20_261_228_000_107).await.map_err(fail)?;
        // Help is normally handled automatically. Only the uncertain copy needs staff.
        let state = AppState::new(db.clone(), Arc::new(InMemoryEventPublisher::new()));
        let open = state.inbound.staff_list(10).await?;
        let flags = db.all(Stmt::text(
            "SELECT body_complete FROM inbound_texts ORDER BY message_id"
        )).await?.iter().map(|row| row.col::<Option<bool>>("body_complete")).collect::<Result<Vec<_>>>()?;
        db.batch(
            "INSERT INTO inbound_texts (id, message_id, from_e164, body, received_at, intent, outcome, body_complete)
             VALUES (gen_random_uuid(), 'new', '+447700900123', repeat('ŵ', 535), now(), 'unknown', 'unknown', true)"
        ).await?;
        let refused = migration::down(db, 1).await.is_err();
        let retained = db.all(Stmt::text(
            "SELECT id FROM inbound_texts WHERE message_id = 'new' AND char_length(body) = 535 AND body_complete"
        )).await?.len();
        Ok((flags, open, refused, retained))
    }).await;
    assert_eq!(flags, [Some(true), None]);
    assert_eq!(open.len(), 1);
    assert_eq!(open[0].body.chars().count(), 500);
    assert_eq!(open[0].body_complete, None);
    assert_eq!(open[0].outcome, "help");
    assert!(refused);
    assert_eq!(retained, 1);
}

// AD-99. A downgrade must preserve pending follow-up and the record of completed work.
#[tokio::test]
#[ignore = "requires PostgreSQL (DATABASE_URL)"]
async fn migration_keeps_a_pending_follow_up_and_its_queue_history_on_rollback() {
    let url = common::database_url().unwrap();
    // A rejected migration can hold its advisory lock until the connection closes.
    // Test each refusal on a separate database, as for a fresh migration command.
    for pending in [true, false] {
        let (refusal, retained) = with_fresh_database(&url, async |db| {
            migration::up_to(db, 20_261_228_000_108).await.map_err(fail)?;
            db.batch(
                "INSERT INTO pifu_episodes (id, person_id, service_type, conditions, opened_by, opened_at, expires_at, status)
                 VALUES (gen_random_uuid(), gen_random_uuid(), 'test', 'Synthetic instructions', 'Test clinician',
                         now() - interval '2 days', now() - interval '1 day', 'merge_review')"
            ).await?;
            let evidence = if pending {
                "SELECT id FROM pifu_episodes WHERE status = 'merge_review'"
            } else {
                db.batch(
                    "UPDATE pifu_episodes SET status = 'closed', closed_by = 'Test reviewer', closed_at = now();
                     INSERT INTO work_items (id, kind, source_id, person_id, subject_kind, subject_id, queue, priority, due_at, status, closed_at)
                     SELECT gen_random_uuid(), 'pifu_merge_review', id, person_id, 'pifu_episode', id, 'booking', 2,
                            expires_at, 'closed', now() FROM pifu_episodes"
                ).await?;
                "SELECT id FROM work_items WHERE kind = 'pifu_merge_review' AND status = 'closed'"
            };
            let refusal = migration::down(db, 1).await.err();
            let retained = db.all(Stmt::text(evidence)).await?.len();
            Ok((refusal, retained))
        }).await;
        let err = refusal.expect("migration 108 must refuse this downgrade");
        let constraint = if pending {
            "pifu_episodes_status_check"
        } else {
            "work_items_subject_kind_check"
        };
        assert!(err.to_string().contains(constraint), "{err}");
        assert_eq!(retained, 1);
    }
}
