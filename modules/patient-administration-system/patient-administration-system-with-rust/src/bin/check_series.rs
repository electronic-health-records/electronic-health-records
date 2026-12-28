//! AD-49, FR-268. Compare recorded visits to the plan without changing either.
//! See the PAS runbook for the read-only account and interpretation of the output.
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::unreachable,
        clippy::todo,
        clippy::unimplemented,
        clippy::indexing_slicing,
        clippy::string_slice,
        clippy::panic_in_result_fn,
        clippy::unwrap_in_result,
        // RCA-ENF-3: an arithmetic operation that can overflow is checked, or carries a written proof (RCA-EXC-2).
        clippy::arithmetic_side_effects,
        // RCA-CONV-1, RCA-CONV-2: a numeric conversion is lossless (`From`), checked (`TryFrom`), or carries a written proof.
        clippy::as_conversions,
        clippy::cast_lossless,
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss,
        // RCA-DIV-3: a division that drops its remainder says so. RCA-ENF-1: a number's type is written, not guessed.
        clippy::integer_division,
        clippy::modulo_arithmetic,
        clippy::default_numeric_fallback,
        // RCA-FLT-1, RCA-FLT-2: floats are for statistics, each with its reason; money is never one.
        clippy::float_arithmetic,
        clippy::float_cmp,
        clippy::lossy_float_literal,
        // RCA-EXC-6: an exception is expected, with its reason, so it is reported when it is no longer needed.
        clippy::allow_attributes
    )
)]
#![cfg_attr(not(test), forbid(unsafe_code))]

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::process::ExitCode;

use axa_environment::Environment;
use jiff::{Timestamp, tz::TimeZone};
use patient_administration_system::config::env;
use patient_administration_system::db::row::RowExt;
use patient_administration_system::db::sql::{Conn, Pool, Stmt, Transact};
use patient_administration_system::models::appointment_series::{
    RecurrenceRule, compute_occurrences,
};
use patient_administration_system::{db, entry_time, inbound::messages};
use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use uuid::Uuid;

#[derive(Deserialize)]
struct Visit {
    id: Uuid,
    start: Timestamp,
}

#[derive(Serialize)]
#[serde(tag = "finding", rename_all = "snake_case")]
enum Finding {
    Difference {
        series_id: Uuid,
        start: Timestamp,
        planned_count: usize,
        appointment_ids: Vec<Uuid>,
    },
    Uncheckable {
        series_id: Uuid,
    },
}

fn plan(rule: serde_json::Value, start: Timestamp, zone: &TimeZone) -> Option<Vec<Timestamp>> {
    // The API accepts "now" at entry. Replaying it against today's clock
    // would give a different answer every time the report runs.
    if rule
        .pointer("/end/until")
        .and_then(serde_json::Value::as_str)
        .is_some_and(entry_time::is_now)
    {
        return None;
    }
    let rule: RecurrenceRule = serde_json::from_value(rule).ok()?;
    compute_occurrences(&rule, start, zone)
        .ok()
        .filter(|v| !v.is_empty())
}

fn write_finding(out: &mut impl Write, finding: Finding) -> io::Result<()> {
    serde_json::to_writer(&mut *out, &finding)?;
    writeln!(out)
}

/// Match exact instants. Comparing by position would mark every later
/// appointment as wrong after a single missing week.
fn compare(
    out: &mut impl Write,
    series_id: Uuid,
    planned: Option<Vec<Timestamp>>,
    visits: Vec<Visit>,
) -> io::Result<()> {
    let Some(planned) = planned else {
        return write_finding(out, Finding::Uncheckable { series_id });
    };
    let mut times = BTreeMap::<Timestamp, (usize, Vec<Uuid>)>::new();
    for start in planned {
        let (count, _) = times.entry(start).or_default();
        *count = count
            .checked_add(1)
            .ok_or_else(|| io::Error::other("visit count overflow"))?;
    }
    for visit in visits {
        times.entry(visit.start).or_default().1.push(visit.id);
    }
    for (start, (planned_count, mut appointment_ids)) in times {
        if appointment_ids.len() != planned_count {
            appointment_ids.sort_unstable();
            write_finding(
                out,
                Finding::Difference {
                    series_id,
                    start,
                    planned_count,
                    appointment_ids,
                },
            )?;
        }
    }
    Ok(())
}

/// Keep the plan and its visits in one snapshot. Page whole series, so
/// a group of visits cannot straddle two batches.
async fn check(db: &Pool, zone: &TimeZone) -> Result<(), Box<dyn std::error::Error>> {
    let mut out = io::BufWriter::new(io::stdout());
    let tx = db.begin_txn().await?;
    tx.run(Stmt::text(
        "SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY",
    ))
    .await?;
    let mut after: Option<Uuid> = None;
    loop {
        let rows = tx.all(Stmt::new(
            "SELECT s.id, s.start_datetime, s.rule,
                    COALESCE((SELECT jsonb_agg(jsonb_build_object('id', a.id, 'start', a.start_datetime))
                                FROM appointments a
                               WHERE a.series_id = s.id AND a.deleted_at IS NULL), '[]'::jsonb) AS visits
               FROM appointment_series s
              WHERE $1::uuid IS NULL OR s.id > $1
              ORDER BY s.id LIMIT 64",
            [after.into()],
        )).await?;
        if rows.is_empty() {
            break;
        }
        for row in rows {
            let id = row.col("id")?;
            let planned = plan(row.col("rule")?, row.col("start_datetime")?, zone);
            let Json(visits) = row.col("visits")?;
            compare(&mut out, id, planned, visits)?;
            after = Some(id);
        }
    }
    tx.rollback().await?;
    out.flush()?;
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    if Environment::from_env().is_production_like() {
        eprintln!("pas-check-series requires development or test");
        return ExitCode::FAILURE;
    }
    let Ok(zone) = messages::timezone() else {
        eprintln!("pas-check-series requires a valid PAS_TIMEZONE");
        return ExitCode::FAILURE;
    };
    let Some(url) = env::text("DATABASE_URL") else {
        eprintln!("pas-check-series requires DATABASE_URL");
        return ExitCode::FAILURE;
    };
    let Ok(pool) = db::connect(&url).await else {
        eprintln!("pas-check-series could not connect to the database");
        return ExitCode::FAILURE;
    };
    if check(&pool, &zone).await.is_err() {
        eprintln!("pas-check-series failed. Discard any partial output.");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_relative_end_is_not_replayed_at_report_time() {
        let start = "2026-05-01T08:00:00Z".parse().unwrap();
        let until = "2026-05-02T08:00:00Z".parse().unwrap();
        let rule = |end| {
            json!({
                "frequency": "daily", "interval": 1,
                "end": { "kind": "until", "until": end }
            })
        };
        entry_time::with_received(until, || {
            assert_eq!(plan(rule(" NoW "), start, &TimeZone::UTC), None);
            assert_eq!(
                plan(rule("2026-05-02T08:00:00Z"), start, &TimeZone::UTC),
                Some(vec![start, until])
            );
        });
    }

    #[test]
    fn a_repeated_start_lists_both_ids_and_a_missing_start_has_none() {
        let first = "2026-05-01T08:00:00Z".parse().unwrap();
        let second = "2026-05-08T08:00:00Z".parse().unwrap();
        let series_id = Uuid::new_v4();
        let mut ids = [Uuid::new_v4(), Uuid::new_v4()];
        ids.sort_unstable();
        let visits = ids
            .into_iter()
            .rev()
            .map(|id| Visit { id, start: first })
            .collect();
        let mut out = Vec::new();
        compare(&mut out, series_id, Some(vec![first, second]), visits).unwrap();
        let rows: Vec<serde_json::Value> = String::from_utf8(out)
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(
            rows,
            [
                json!({"finding":"difference", "series_id":series_id, "start":first, "planned_count":1, "appointment_ids":ids}),
                json!({"finding":"difference", "series_id":series_id, "start":second, "planned_count":1, "appointment_ids":[]}),
            ]
        );
    }
}
