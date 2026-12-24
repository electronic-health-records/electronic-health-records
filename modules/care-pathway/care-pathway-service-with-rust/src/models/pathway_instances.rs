//! `pathway_instances` model — a patient enrolled on a pathway template:
//! the status/urgency lifecycle, the review schedule, the closure record
//! and the time-based-analysis clock.
//!
//! Operational state, deliberately **not** part of the matcher payload:
//! an instance references the template by `pathway_pid` and the subject
//! by a `person:` URN. Every update writes only the columns it changes,
//! keyed on `id`, and a row that has gone is `RowNotFound` (`500`).

use crate::time::{Day, Stamp};
use axa::postgres_sqlx::Db;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{ModelError, ModelResult, to_i64};

/// One enrolment row. Serialized as-is by the instance endpoints, so the
/// field order and the `Stamp` timestamps are a fixed wire
/// shape.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Model {
    /// Row creation timestamp (column default).
    pub created_at: Stamp,
    /// Row update timestamp: the column default, never bumped.
    pub updated_at: Stamp,
    /// Internal auto-increment primary key.
    pub id: i32,
    /// Public identifier.
    pub pid: Uuid,
    /// The pathway template's `pid`.
    pub pathway_pid: Uuid,
    /// The enrolled subject, a `person:<uuid>` URN.
    pub subject_ref: String,
    /// Lifecycle status (`active`, `on_hold`, `completed`, `discontinued`).
    pub status: String,
    /// Urgency level.
    pub urgency: String,
    /// Stepped-care tier (`universal`, `targeted`, `specialist`), if set.
    pub tier: Option<String>,
    /// The enrolment date.
    pub enrolled_on: Day,
    /// The next scheduled review, if any.
    pub next_review_on: Option<Day>,
    /// The closure date, once closed.
    pub closed_on: Option<Day>,
    /// Why the instance closed.
    pub closure_reason: Option<String>,
    /// The declared outcome, recorded at close.
    pub outcome: Option<String>,
    /// The time-based-analysis clock start.
    pub clock_start_at: Option<Stamp>,
    /// The time-based-analysis clock stop.
    pub clock_stop_at: Option<Stamp>,
    /// Soft-delete timestamp; `None` while live.
    pub deleted_at: Option<Stamp>,
}

/// The columns a new enrolment is written with. `id`, `created_at` and
/// `updated_at` are column defaults, and `deleted_at` starts `NULL`.
#[derive(Debug, Clone)]
pub struct NewInstance<'a> {
    /// The pathway template's `pid`.
    pub pathway_pid: Uuid,
    /// The enrolled subject URN.
    pub subject_ref: &'a str,
    /// Initial status.
    pub status: &'a str,
    /// Initial urgency.
    pub urgency: &'a str,
    /// Initial stepped-care tier, if set.
    pub tier: Option<&'a str>,
    /// Enrolment date.
    pub enrolled_on: Day,
    /// First scheduled review.
    pub next_review_on: Option<Day>,
    /// Closure date (a seeded closed journey).
    pub closed_on: Option<Day>,
    /// Closure reason.
    pub closure_reason: Option<&'a str>,
    /// Declared outcome.
    pub outcome: Option<&'a str>,
    /// Clock start.
    pub clock_start_at: Option<Stamp>,
    /// Clock stop.
    pub clock_stop_at: Option<Stamp>,
}

/// The `status = ANY(...)` set for a cohort's status lens: `open` is
/// active + on hold, `closed` is completed + discontinued, and anything
/// else (or none) is every status.
fn status_lens(status: Option<&str>) -> Option<Vec<String>> {
    let set: &[&str] = match status {
        Some("open") => &["active", "on_hold"],
        Some("closed") => &["completed", "discontinued"],
        _ => return None,
    };
    Some(set.iter().map(ToString::to_string).collect())
}

/// A whole-row `RETURNING` that matched no row.
fn gone<T>(row: Option<T>) -> ModelResult<T> {
    row.ok_or(ModelError::Sqlx(sqlx::Error::RowNotFound))
}

impl Model {
    /// Insert one enrolment, returning the row.
    ///
    /// # Errors
    ///
    /// When the insert fails.
    pub async fn insert(db: impl Into<Db<'_>>, new: &NewInstance<'_>) -> ModelResult<Self> {
        let mut conn = db.into().acquire().await?;
        let row = sqlx::query_as!(
            Self,
            r#"INSERT INTO pathway_instances
                   (pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on,
                    next_review_on, closed_on, closure_reason, outcome,
                    clock_start_at, clock_stop_at, deleted_at)
               VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, NULL)
               RETURNING created_at AS "created_at: _", updated_at AS "updated_at: _",
                         id, pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on AS "enrolled_on: _",
                         next_review_on AS "next_review_on: _", closed_on AS "closed_on: _", closure_reason, outcome,
                         clock_start_at AS "clock_start_at: _",
                         clock_stop_at AS "clock_stop_at: _",
                         deleted_at AS "deleted_at: _""#,
            Uuid::new_v4(),
            new.pathway_pid,
            new.subject_ref,
            new.status,
            new.urgency,
            new.tier,
            new.enrolled_on as _,
            new.next_review_on as _,
            new.closed_on as _,
            new.closure_reason,
            new.outcome,
            new.clock_start_at as _,
            new.clock_stop_at as _,
        )
        .fetch_one(&mut *conn)
        .await?;
        Ok(row)
    }

    /// One live (not soft-deleted) instance by `pid`, or `None`.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_live(db: &PgPool, pid: Uuid) -> ModelResult<Option<Self>> {
        let row = sqlx::query_as!(
            Self,
            r#"SELECT created_at AS "created_at: _", updated_at AS "updated_at: _",
                      id, pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on AS "enrolled_on: _",
                      next_review_on AS "next_review_on: _", closed_on AS "closed_on: _", closure_reason, outcome,
                      clock_start_at AS "clock_start_at: _",
                      clock_stop_at AS "clock_stop_at: _",
                      deleted_at AS "deleted_at: _"
               FROM pathway_instances
               WHERE pid = $1 AND deleted_at IS NULL
               LIMIT 1"#,
            pid,
        )
        .fetch_optional(db)
        .await?;
        Ok(row)
    }

    /// Every instance with `pid`, soft-deleted ones included (the DB
    /// tests' read-back), or `None`.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_any(db: &PgPool, pid: Uuid) -> ModelResult<Option<Self>> {
        let row = sqlx::query_as!(
            Self,
            r#"SELECT created_at AS "created_at: _", updated_at AS "updated_at: _",
                      id, pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on AS "enrolled_on: _",
                      next_review_on AS "next_review_on: _", closed_on AS "closed_on: _", closure_reason, outcome,
                      clock_start_at AS "clock_start_at: _",
                      clock_stop_at AS "clock_stop_at: _",
                      deleted_at AS "deleted_at: _"
               FROM pathway_instances
               WHERE pid = $1
               LIMIT 1"#,
            pid,
        )
        .fetch_optional(db)
        .await?;
        Ok(row)
    }

    /// A template's live instances, newest first.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn for_pathway_newest_first(
        db: &PgPool,
        pathway_pid: Uuid,
    ) -> ModelResult<Vec<Self>> {
        let rows = sqlx::query_as!(
            Self,
            r#"SELECT created_at AS "created_at: _", updated_at AS "updated_at: _",
                      id, pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on AS "enrolled_on: _",
                      next_review_on AS "next_review_on: _", closed_on AS "closed_on: _", closure_reason, outcome,
                      clock_start_at AS "clock_start_at: _",
                      clock_stop_at AS "clock_stop_at: _",
                      deleted_at AS "deleted_at: _"
               FROM pathway_instances
               WHERE pathway_pid = $1 AND deleted_at IS NULL
               ORDER BY id DESC"#,
            pathway_pid,
        )
        .fetch_all(db)
        .await?;
        Ok(rows)
    }

    /// How many of a template's live instances are open (active or on
    /// hold), read on the caller's transaction. Read it with the template
    /// row locked ([`super::care_pathways::Model::lock_for_update`]):
    /// enrolling takes the same lock, so the count cannot go stale before
    /// the caller commits.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn count_open(conn: &mut PgConnection, pathway_pid: Uuid) -> ModelResult<u64> {
        let n = sqlx::query_scalar!(
            r#"SELECT count(*) AS "n!" FROM pathway_instances
               WHERE pathway_pid = $1 AND deleted_at IS NULL
                 AND status IN ('active', 'on_hold')"#,
            pathway_pid,
        )
        .fetch_one(conn)
        .await?;
        Ok(u64::try_from(n).unwrap_or(0))
    }

    /// Move every instance on the template `from` to the template `to`,
    /// closed and soft-deleted ones included, and return their pids in
    /// enrolment order. For a merge, on its transaction.
    ///
    /// # Errors
    ///
    /// When the update fails.
    pub async fn move_to_pathway(
        conn: &mut PgConnection,
        from: Uuid,
        to: Uuid,
    ) -> ModelResult<Vec<Uuid>> {
        let mut rows = sqlx::query!(
            "UPDATE pathway_instances SET pathway_pid = $2 WHERE pathway_pid = $1 RETURNING id, pid",
            from,
            to,
        )
        .fetch_all(conn)
        .await?;
        rows.sort_by_key(|row| row.id);
        Ok(rows.into_iter().map(|row| row.pid).collect())
    }

    /// Every instance ever enrolled on a template, soft-deleted ones
    /// included, in no particular order (the seed task's read-back).
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn for_pathway_any(db: &PgPool, pathway_pid: Uuid) -> ModelResult<Vec<Self>> {
        let rows = sqlx::query_as!(
            Self,
            r#"SELECT created_at AS "created_at: _", updated_at AS "updated_at: _",
                      id, pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on AS "enrolled_on: _",
                      next_review_on AS "next_review_on: _", closed_on AS "closed_on: _", closure_reason, outcome,
                      clock_start_at AS "clock_start_at: _",
                      clock_stop_at AS "clock_stop_at: _",
                      deleted_at AS "deleted_at: _"
               FROM pathway_instances
               WHERE pathway_pid = $1"#,
            pathway_pid,
        )
        .fetch_all(db)
        .await?;
        Ok(rows)
    }

    /// The open (active + on hold) live instances, in no particular order.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn open(db: &PgPool) -> ModelResult<Vec<Self>> {
        let rows = sqlx::query_as!(
            Self,
            r#"SELECT created_at AS "created_at: _", updated_at AS "updated_at: _",
                      id, pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on AS "enrolled_on: _",
                      next_review_on AS "next_review_on: _", closed_on AS "closed_on: _", closure_reason, outcome,
                      clock_start_at AS "clock_start_at: _",
                      clock_stop_at AS "clock_stop_at: _",
                      deleted_at AS "deleted_at: _"
               FROM pathway_instances
               WHERE deleted_at IS NULL AND status IN ('active', 'on_hold')"#,
        )
        .fetch_all(db)
        .await?;
        Ok(rows)
    }

    /// A template's live instances under a status lens (`open`, `closed`,
    /// or anything else for all), in no particular order, capped at
    /// `limit` when one is given.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn cohort(
        db: &PgPool,
        pathway_pid: Uuid,
        status: Option<&str>,
        limit: Option<u64>,
    ) -> ModelResult<Vec<Self>> {
        let lens = status_lens(status);
        let rows = sqlx::query_as!(
            Self,
            r#"SELECT created_at AS "created_at: _", updated_at AS "updated_at: _",
                      id, pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on AS "enrolled_on: _",
                      next_review_on AS "next_review_on: _", closed_on AS "closed_on: _", closure_reason, outcome,
                      clock_start_at AS "clock_start_at: _",
                      clock_stop_at AS "clock_stop_at: _",
                      deleted_at AS "deleted_at: _"
               FROM pathway_instances
               WHERE pathway_pid = $1 AND deleted_at IS NULL
                 AND ($2::text[] IS NULL OR status = ANY($2))
               LIMIT $3"#,
            pathway_pid,
            lens.as_deref(),
            limit.map(to_i64),
        )
        .fetch_all(db)
        .await?;
        Ok(rows)
    }

    /// How many live instances a template has under a status lens —
    /// unbounded, unlike [`Self::cohort`] with a limit.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn count_cohort(
        db: &PgPool,
        pathway_pid: Uuid,
        status: Option<&str>,
    ) -> ModelResult<u64> {
        let lens = status_lens(status);
        let n = sqlx::query_scalar!(
            r#"SELECT count(*) AS "n!"
               FROM pathway_instances
               WHERE pathway_pid = $1 AND deleted_at IS NULL
                 AND ($2::text[] IS NULL OR status = ANY($2))"#,
            pathway_pid,
            lens.as_deref(),
        )
        .fetch_one(db)
        .await?;
        Ok(u64::try_from(n).unwrap_or(0))
    }

    /// The live instances, of one template when `pathway_pid` is given,
    /// in no particular order, capped at `limit` — the flow analysis.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn live(
        db: &PgPool,
        pathway_pid: Option<Uuid>,
        limit: u64,
    ) -> ModelResult<Vec<Self>> {
        let rows = sqlx::query_as!(
            Self,
            r#"SELECT created_at AS "created_at: _", updated_at AS "updated_at: _",
                      id, pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on AS "enrolled_on: _",
                      next_review_on AS "next_review_on: _", closed_on AS "closed_on: _", closure_reason, outcome,
                      clock_start_at AS "clock_start_at: _",
                      clock_stop_at AS "clock_stop_at: _",
                      deleted_at AS "deleted_at: _"
               FROM pathway_instances
               WHERE deleted_at IS NULL
                 AND ($1::uuid IS NULL OR pathway_pid = $1)
               LIMIT $2"#,
            pathway_pid,
            to_i64(limit),
        )
        .fetch_all(db)
        .await?;
        Ok(rows)
    }

    /// The live row with this pid, locked until the transaction `conn` is in
    /// ends, or `None`. A change that depends on what the row says (its
    /// status, its tier) reads it here first, so that two that meet are
    /// checked one after the other (AD-48).
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn lock_live(conn: &mut PgConnection, pid: Uuid) -> ModelResult<Option<Self>> {
        let row = sqlx::query_as!(
            Self,
            r#"SELECT created_at AS "created_at: _", updated_at AS "updated_at: _",
                      id, pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on AS "enrolled_on: _",
                      next_review_on AS "next_review_on: _", closed_on AS "closed_on: _", closure_reason, outcome,
                      clock_start_at AS "clock_start_at: _",
                      clock_stop_at AS "clock_stop_at: _",
                      deleted_at AS "deleted_at: _"
               FROM pathway_instances
               WHERE pid = $1 AND deleted_at IS NULL
               FOR UPDATE"#,
            pid,
        )
        .fetch_optional(conn)
        .await?;
        Ok(row)
    }

    /// Move a non-terminal status: writes `status` only.
    ///
    /// # Errors
    ///
    /// When the update fails, including `RowNotFound` when the row is gone.
    pub async fn set_status(self, conn: &mut PgConnection, status: &str) -> ModelResult<Self> {
        let row = sqlx::query_as!(
            Self,
            r#"UPDATE pathway_instances SET status = $2 WHERE id = $1
               RETURNING created_at AS "created_at: _", updated_at AS "updated_at: _",
                         id, pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on AS "enrolled_on: _",
                         next_review_on AS "next_review_on: _", closed_on AS "closed_on: _", closure_reason, outcome,
                         clock_start_at AS "clock_start_at: _",
                         clock_stop_at AS "clock_stop_at: _",
                         deleted_at AS "deleted_at: _""#,
            self.id,
            status,
        )
        .fetch_optional(conn)
        .await?;
        gone(row)
    }

    /// Close the instance: the terminal `status`, `closed_on`, the clock
    /// stop, the closure reason and outcome, and no further review.
    ///
    /// # Errors
    ///
    /// When the update fails, including `RowNotFound` when the row is gone.
    pub async fn close(
        self,
        conn: &mut PgConnection,
        status: &str,
        closed_on: Day,
        clock_stop_at: Stamp,
        closure_reason: Option<&str>,
        outcome: Option<&str>,
    ) -> ModelResult<Self> {
        let row = sqlx::query_as!(
            Self,
            r#"UPDATE pathway_instances
               SET status = $2, closed_on = $3, clock_stop_at = $4,
                   closure_reason = $5, outcome = $6, next_review_on = NULL
               WHERE id = $1
               RETURNING created_at AS "created_at: _", updated_at AS "updated_at: _",
                         id, pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on AS "enrolled_on: _",
                         next_review_on AS "next_review_on: _", closed_on AS "closed_on: _", closure_reason, outcome,
                         clock_start_at AS "clock_start_at: _",
                         clock_stop_at AS "clock_stop_at: _",
                         deleted_at AS "deleted_at: _""#,
            self.id,
            status,
            closed_on as _,
            clock_stop_at as _,
            closure_reason,
            outcome,
        )
        .fetch_optional(conn)
        .await?;
        gone(row)
    }

    /// Reschedule the next review.
    ///
    /// # Errors
    ///
    /// When the update fails, including `RowNotFound` when the row is gone.
    pub async fn set_next_review(
        self,
        conn: &mut PgConnection,
        next_review_on: Day,
    ) -> ModelResult<Self> {
        let row = sqlx::query_as!(
            Self,
            r#"UPDATE pathway_instances SET next_review_on = $2 WHERE id = $1
               RETURNING created_at AS "created_at: _", updated_at AS "updated_at: _",
                         id, pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on AS "enrolled_on: _",
                         next_review_on AS "next_review_on: _", closed_on AS "closed_on: _", closure_reason, outcome,
                         clock_start_at AS "clock_start_at: _",
                         clock_stop_at AS "clock_stop_at: _",
                         deleted_at AS "deleted_at: _""#,
            self.id,
            next_review_on as _,
        )
        .fetch_optional(conn)
        .await?;
        gone(row)
    }

    /// Change the urgency.
    ///
    /// # Errors
    ///
    /// When the update fails, including `RowNotFound` when the row is gone.
    pub async fn set_urgency(self, conn: &mut PgConnection, urgency: &str) -> ModelResult<Self> {
        let row = sqlx::query_as!(
            Self,
            r#"UPDATE pathway_instances SET urgency = $2 WHERE id = $1
               RETURNING created_at AS "created_at: _", updated_at AS "updated_at: _",
                         id, pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on AS "enrolled_on: _",
                         next_review_on AS "next_review_on: _", closed_on AS "closed_on: _", closure_reason, outcome,
                         clock_start_at AS "clock_start_at: _",
                         clock_stop_at AS "clock_stop_at: _",
                         deleted_at AS "deleted_at: _""#,
            self.id,
            urgency,
        )
        .fetch_optional(conn)
        .await?;
        gone(row)
    }

    /// Change the stepped-care tier.
    ///
    /// # Errors
    ///
    /// When the update fails, including `RowNotFound` when the row is gone.
    pub async fn set_tier(self, conn: &mut PgConnection, tier: &str) -> ModelResult<Self> {
        let row = sqlx::query_as!(
            Self,
            r#"UPDATE pathway_instances SET tier = $2 WHERE id = $1
               RETURNING created_at AS "created_at: _", updated_at AS "updated_at: _",
                         id, pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on AS "enrolled_on: _",
                         next_review_on AS "next_review_on: _", closed_on AS "closed_on: _", closure_reason, outcome,
                         clock_start_at AS "clock_start_at: _",
                         clock_stop_at AS "clock_stop_at: _",
                         deleted_at AS "deleted_at: _""#,
            self.id,
            tier,
        )
        .fetch_optional(conn)
        .await?;
        gone(row)
    }

    /// Set the time-based-analysis clock start.
    ///
    /// # Errors
    ///
    /// When the update fails, including `RowNotFound` when the row is gone.
    pub async fn set_clock_start(self, db: &PgPool, at: Stamp) -> ModelResult<Self> {
        let row = sqlx::query_as!(
            Self,
            r#"UPDATE pathway_instances SET clock_start_at = $2 WHERE id = $1
               RETURNING created_at AS "created_at: _", updated_at AS "updated_at: _",
                         id, pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on AS "enrolled_on: _",
                         next_review_on AS "next_review_on: _", closed_on AS "closed_on: _", closure_reason, outcome,
                         clock_start_at AS "clock_start_at: _",
                         clock_stop_at AS "clock_stop_at: _",
                         deleted_at AS "deleted_at: _""#,
            self.id,
            at as _,
        )
        .fetch_optional(db)
        .await?;
        gone(row)
    }

    /// Set the time-based-analysis clock stop.
    ///
    /// # Errors
    ///
    /// When the update fails, including `RowNotFound` when the row is gone.
    pub async fn set_clock_stop(self, db: &PgPool, at: Stamp) -> ModelResult<Self> {
        let row = sqlx::query_as!(
            Self,
            r#"UPDATE pathway_instances SET clock_stop_at = $2 WHERE id = $1
               RETURNING created_at AS "created_at: _", updated_at AS "updated_at: _",
                         id, pid, pathway_pid, subject_ref, status, urgency, tier, enrolled_on AS "enrolled_on: _",
                         next_review_on AS "next_review_on: _", closed_on AS "closed_on: _", closure_reason, outcome,
                         clock_start_at AS "clock_start_at: _",
                         clock_stop_at AS "clock_stop_at: _",
                         deleted_at AS "deleted_at: _""#,
            self.id,
            at as _,
        )
        .fetch_optional(db)
        .await?;
        gone(row)
    }
}
