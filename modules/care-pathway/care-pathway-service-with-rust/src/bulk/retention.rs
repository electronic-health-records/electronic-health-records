//! The files of a bulk job are deleted when its retention window has passed
//! (AD-53).
//!
//! A job's row says until when it is kept (`expires_at`): fifteen minutes for
//! a FHIR Bulk Data `$export`, seven days for a native import or export. After
//! that its status and its files are no longer served, and this sweep deletes
//! the files: the uploaded input, the export output and the error report. The
//! row stays, with those references cleared.
//!
//! Only a job that has ended is swept. One still `queued` or `running` may have
//! a worker reading or writing; `reconcile` ends a lost one, and the
//! next sweep takes its files.
//!
//! A file that cannot be deleted keeps its reference, is logged, and is tried
//! again by the next sweep.

use std::time::Duration;

use axa::AppContext;
use sqlx::PgPool;
use uuid::Uuid;

use crate::bulk::store::{self, ArtifactStore};
use crate::models::bulk_jobs;
use crate::time::Stamp;

/// How often the sweep runs.
const SWEEP_INTERVAL: Duration = Duration::from_mins(5);

/// How many jobs one statement of a sweep reads.
const PAGE: i64 = 100;

/// Delete the files of every ended job that expired before `now`.
///
/// # Errors
///
/// When the jobs cannot be read or a row cannot be written. A file the store
/// cannot delete is not an error: it is logged and kept for the next sweep.
pub async fn purge_expired(
    db: &PgPool,
    store: &dyn ArtifactStore,
    now: Stamp,
) -> Result<(), sqlx::Error> {
    let mut after = Uuid::nil();
    loop {
        let jobs = bulk_jobs::expired_with_files(db, now, after, PAGE).await?;
        let Some(last) = jobs.last() else {
            return Ok(());
        };
        // By id, not by what is left: a job whose file stays is passed over,
        // so it cannot hold the sweep on one page.
        after = last.id;
        for job in jobs {
            let input = delete(store, job.id, job.input_url.as_deref()).await;
            let result = delete(store, job.id, job.result_url.as_deref()).await;
            let report = delete(store, job.id, job.error_report_url.as_deref()).await;
            bulk_jobs::forget_files(db, job.id, input, result, report).await?;
            tracing::info!(job_id = %job.id, "swept the files of an expired bulk job");
        }
    }
}

/// Delete the file `reference` names, if there is one. Whether it is gone.
async fn delete(store: &dyn ArtifactStore, job_id: Uuid, reference: Option<&str>) -> bool {
    let Some(reference) = reference else {
        return false;
    };
    match store.delete(reference).await {
        Ok(()) => true,
        Err(error) => {
            tracing::error!(%job_id, reference, %error, "an expired file could not be deleted");
            false
        }
    }
}

/// Sweep straight away, for what expired while no process was running, and
/// then on a timer.
async fn run(db: PgPool) {
    loop {
        match store::from_env().await {
            Ok(store) => {
                if let Err(error) = purge_expired(&db, store.as_ref(), Stamp::now()).await {
                    tracing::error!(%error, "could not sweep expired bulk jobs");
                }
            }
            Err(error) => tracing::error!(%error, "no usable artifact store to sweep"),
        }
        tokio::time::sleep(SWEEP_INTERVAL).await;
    }
}

/// Spawn the sweep in a process that runs jobs, the one that writes their
/// files: one that serves the queue, or any when there is no queue.
pub fn spawn(ctx: &AppContext, serving_queue: bool) {
    if serving_queue || ctx.queue_provider.is_none() {
        tokio::spawn(run(ctx.db.clone()));
    }
}

#[cfg(test)]
mod db_tests {
    use super::*;
    use crate::bulk::store::LocalFsArtifactStore;
    use crate::models::bulk_jobs::{Model, NATIVE_BULK_TTL_SECS, kind};
    use serial_test::serial;

    async fn connect() -> PgPool {
        let url = std::env::var("DB_URL").expect("DB_URL must be set for DB tests");
        let db = PgPool::connect(&url).await.expect("connect to DB_URL");
        crate::models::MIGRATOR
            .run(&db)
            .await
            .expect("run migrations");
        db
    }

    /// A job in `status` with an input, an output and an error report in
    /// `store`, expiring `ttl_secs` from now.
    async fn job_with_files(
        db: &PgPool,
        store: &dyn ArtifactStore,
        status: &str,
        ttl_secs: i64,
    ) -> (Uuid, Vec<String>) {
        let (job, _reused) = Model::submit_with_ttl(
            db,
            crate::streaming::ENTITY,
            kind::IMPORT,
            "jsonl",
            serde_json::json!({}),
            None,
            None,
            ttl_secs,
        )
        .await
        .expect("create job");
        let mut references = Vec::new();
        for name in ["input", "result", "errors"] {
            let key = format!("{}/{name}", job.id);
            references.push(store.put(&key, b"x").await.expect("put"));
        }
        sqlx::query!(
            "UPDATE bulk_jobs SET status = $2, input_url = $3, result_url = $4,
                 error_report_url = $5 WHERE id = $1",
            job.id,
            status,
            references.first(),
            references.get(1),
            references.get(2),
        )
        .execute(db)
        .await
        .expect("statement runs");
        (job.id, references)
    }

    /// The references the row still holds.
    async fn kept(db: &PgPool, id: Uuid) -> usize {
        let job = Model::find_by_id(db, id)
            .await
            .expect("query runs")
            .expect("the row stays");
        [job.input_url, job.result_url, job.error_report_url]
            .iter()
            .flatten()
            .count()
    }

    async fn on_disk(store: &dyn ArtifactStore, references: &[String]) -> usize {
        let mut found: usize = 0;
        for reference in references {
            if store.get(reference).await.is_ok() {
                found += 1;
            }
        }
        found
    }

    /// AD-53: the files of an ended job go when it expires, and not before; a
    /// job that may still have a worker keeps them.
    #[tokio::test]
    #[serial]
    #[ignore = "requires a running PostgreSQL via DB_URL"]
    async fn the_files_of_an_expired_job_are_deleted() {
        let db = connect().await;
        let dir = std::env::temp_dir().join(format!("cpw-retention-{}", Uuid::new_v4()));
        let store = LocalFsArtifactStore::new(&dir);
        let ttl = NATIVE_BULK_TTL_SECS;

        let mut expired = Vec::new();
        for status in ["completed", "completed_with_errors", "failed", "cancelled"] {
            expired.push(job_with_files(&db, &store, status, -60).await);
        }
        let mut live = Vec::new();
        for status in ["queued", "running"] {
            live.push(job_with_files(&db, &store, status, -60).await);
        }
        live.push(job_with_files(&db, &store, "completed", ttl).await);

        purge_expired(&db, &store, Stamp::now())
            .await
            .expect("sweep");

        for (id, references) in &expired {
            assert_eq!(on_disk(&store, references).await, 0);
            assert_eq!(kept(&db, *id).await, 0);
        }
        for (id, references) in &live {
            assert_eq!(on_disk(&store, references).await, 3);
            assert_eq!(kept(&db, *id).await, 3);
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A file the store will not delete keeps its reference for the next
    /// sweep, and does not stop the others from going.
    #[tokio::test]
    #[serial]
    #[ignore = "requires a running PostgreSQL via DB_URL"]
    async fn a_file_that_cannot_be_deleted_keeps_its_reference() {
        let db = connect().await;
        let dir = std::env::temp_dir().join(format!("cpw-retention-{}", Uuid::new_v4()));
        let store = LocalFsArtifactStore::new(&dir);
        let (id, references) = job_with_files(&db, &store, "completed", -60).await;
        // Outside the store, so it refuses to delete it.
        sqlx::query!(
            "UPDATE bulk_jobs SET result_url = 'file:///nowhere/else' WHERE id = $1",
            id,
        )
        .execute(&db)
        .await
        .expect("statement runs");

        purge_expired(&db, &store, Stamp::now())
            .await
            .expect("sweep");

        let job = Model::find_by_id(&db, id)
            .await
            .expect("query runs")
            .expect("the row stays");
        assert_eq!(job.input_url, None);
        assert_eq!(job.result_url.as_deref(), Some("file:///nowhere/else"));
        assert_eq!(job.error_report_url, None);
        assert_eq!(on_disk(&store, &references).await, 1);

        sqlx::query!("DELETE FROM bulk_jobs WHERE id = $1", id)
            .execute(&db)
            .await
            .expect("statement runs");
        let _ = std::fs::remove_dir_all(dir);
    }
}
