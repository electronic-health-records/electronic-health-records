//! The time by the **database's** clock, for a test that asks for a record as at a time.
//!
//! What was stored by then is decided by the times the database wrote. A test that took "now" from its own clock was
//! comparing two clocks: with the database in a virtual machine 3 ms behind, a version written after "now" was stored as
//! if before it, and the test failed or passed by chance (2026-12-18).

use sqlx::PgPool;

/// The furthest apart the two clocks may be. Further, and the failure should say so and not look like the test's own.
const APART: jiff::SignedDuration = jiff::SignedDuration::from_secs(5);

/// Now, by the database. Everything already committed was written before it, and everything begun after it is later. The
/// service refuses a time still to come by its own clock, so this waits until that clock has passed it.
pub async fn now(pool: &PgPool) -> String {
    let text: String = sqlx::query_scalar(
        "SELECT to_char(clock_timestamp() AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS.US\"Z\"')",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    passed(&text).await;
    text
}

/// Wait until this machine's clock has passed `time`, which the database wrote (a `recorded_at`, say). Asked for at
/// once, such a time is still to come by the service's clock when the database's is ahead, and is refused. Text that
/// is not a time, and a time long past, pass straight through.
pub async fn passed(time: &str) {
    let Some(at) = electronic_health_record::clock::parse_rfc3339(time) else {
        return;
    };
    let ahead = at.duration_since(jiff::Timestamp::now());
    assert!(
        ahead < APART,
        "the database's clock is {ahead:#} ahead of this machine's: set the virtual machine's clock (AGENTS.md)"
    );
    while jiff::Timestamp::now() <= at {
        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
    }
}
