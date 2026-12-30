//! Coordinate two store operations on real PostgreSQL connections.
use sqlx::{PgConnection, Postgres, Transaction};
use std::time::Duration;

/// Identify the waiting connection before lending it to the second operation.
pub async fn backend_pid(conn: &mut PgConnection) -> i32 {
    sqlx::query_scalar("SELECT pg_backend_pid()")
        .fetch_one(conn)
        .await
        .unwrap()
}

/// Finish the first transaction only once PostgreSQL reports it blocking the second.
/// A slow or unscheduled second operation is not evidence that the lock works.
pub async fn after_contention<T>(
    mut first: Transaction<'_, Postgres>,
    commit_first: bool,
    pid: i32,
    second: impl Future<Output = T>,
) -> T {
    tokio::time::timeout(Duration::from_secs(20), async {
        tokio::pin!(second);
        let blocked = async {
            loop {
                let waiting: bool =
                    sqlx::query_scalar("SELECT pg_backend_pid() = ANY(pg_blocking_pids($1))")
                        .bind(pid)
                        .fetch_one(&mut *first)
                        .await
                        .unwrap();
                if waiting {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        };
        tokio::select! {
            () = blocked => {}
            _ = &mut second => panic!("second operation finished before the first transaction ended"),
        }
        if commit_first {
            first.commit().await.unwrap();
        } else {
            first.rollback().await.unwrap();
        }
        second.await
    })
    .await
    .expect("second operation must wait for the first transaction and then finish")
}
