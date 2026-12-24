//! The time-based-analysis **flow gauges** refresh loop (spec §15
//! TBA-11).
//!
//! Prometheus gauges are pull-based: something has to compute the value
//! before a scrape reads it. The three options were to compute on
//! scrape, to update on write, or to refresh periodically.
//!
//! **Periodic wins here, and the other two are worse in specific ways.**
//! Computing on scrape puts a cohort analysis over every pathway on the
//! scrape path, so a 15-second scrape interval quietly becomes a
//! 15-second full-estate query — and an unauthenticated endpoint that
//! does real database work is a denial-of-service lever. Updating on
//! write cannot work at all: these are *derived* figures, and a
//! journey's value-adding ratio changes when time passes and nothing is
//! recorded, which is precisely the case with no write to hang an
//! update on.
//!
//! The loop is **off unless configured**, like every other control in
//! this crate:
//!
//! | Variable | Default | Effect |
//! |---|---|---|
//! | `CARE_PATHWAY_FLOW_METRICS_SECS` | unset | Refresh interval. Unset or `0` ⇒ the loop never starts and the gauges never appear. |
//! | `CARE_PATHWAY_FLOW_METRICS_MAX_PATHWAYS` | 50 | Cap on per-pathway series. |
//! | `CARE_PATHWAY_FLOW_METRICS_MIN_COHORT` | 5 | Cohorts below this are counted, never labelled. |
//!
//! See [`crate::metrics`] for why the cap and the suppression floor are
//! not optional, and [`crate::tba::flow_metric_rows`] for the selection
//! itself.

use std::time::Duration;

use axa::prelude::*;

use crate::envcfg::{self, EnvError};
use crate::metrics::Metrics;
use crate::models::care_pathways::Model as PathwayModel;
use crate::tba;

/// The default cohort floor: below this, a pathway is counted but never
/// labelled (spec §12.2).
pub const DEFAULT_MIN_COHORT: usize = 5;

/// The refresh interval's variable.
const INTERVAL_VAR: &str = "CARE_PATHWAY_FLOW_METRICS_SECS";

/// Parse a refresh interval, or `None` when the loop is switched off.
///
/// Absent or zero is **off**, not "every instant". A value that is supplied and
/// not a whole number is an error, not "off": a typo must be seen, and must not
/// turn into a busy loop against the database either. Pure, so the whole matrix
/// is testable without touching the process environment — which this crate could
/// not do in a unit test anyway, since it forbids `unsafe`.
///
/// # Errors
///
/// [`EnvError::Invalid`] when `raw` is supplied and is not a whole number.
pub fn parse_interval(raw: Option<&str>) -> Result<Option<Duration>, EnvError> {
    let Some(raw) = raw.filter(|r| !r.trim().is_empty()) else {
        return Ok(None);
    };
    let secs: u64 = envcfg::parse_value(INTERVAL_VAR, raw, "a whole number of seconds (0 is off)")?;
    Ok((secs > 0).then(|| Duration::from_secs(secs)))
}

/// Parse a positive bound; absent (or blank) is `default`.
///
/// Zero is an error, not a fallback: a cap of zero would export nothing while
/// looking configured, and a quiet default would hide the mistake.
///
/// # Errors
///
/// [`EnvError::Invalid`] when `raw` is supplied and is not a whole number above zero.
pub fn parse_bound(name: &str, raw: Option<&str>, default: usize) -> Result<usize, EnvError> {
    let Some(raw) = raw.filter(|r| !r.trim().is_empty()) else {
        return Ok(default); // RCA-IN-3: absent means the default
    };
    let value: usize = envcfg::parse_value(name, raw, "a whole number above zero")?;
    if value == 0 {
        return Err(EnvError::Invalid {
            name: name.to_string(),
            expected: "a whole number above zero",
        });
    }
    Ok(value)
}

/// The refresh interval from the environment.
///
/// # Errors
///
/// [`EnvError`] when the setting is supplied and invalid.
pub fn interval_from_env() -> Result<Option<Duration>, EnvError> {
    parse_interval(envcfg::text(INTERVAL_VAR)?.as_deref())
}

/// The per-pathway series cap.
///
/// # Errors
///
/// [`EnvError`] when the setting is supplied and invalid.
pub fn max_pathways_from_env() -> Result<usize, EnvError> {
    parse_bound(
        "CARE_PATHWAY_FLOW_METRICS_MAX_PATHWAYS",
        envcfg::text("CARE_PATHWAY_FLOW_METRICS_MAX_PATHWAYS")?.as_deref(),
        tba::DEFAULT_METRIC_MAX_PATHWAYS,
    )
}

/// The cohort size below which a pathway is counted but not labelled.
///
/// # Errors
///
/// [`EnvError`] when the setting is supplied and invalid.
pub fn min_cohort_from_env() -> Result<usize, EnvError> {
    parse_bound(
        "CARE_PATHWAY_FLOW_METRICS_MIN_COHORT",
        envcfg::text("CARE_PATHWAY_FLOW_METRICS_MIN_COHORT")?.as_deref(),
        DEFAULT_MIN_COHORT,
    )
}

/// Run one refresh pass: analyse every pathway's cohort, choose what may
/// be published, and write the gauges.
///
/// # Errors
///
/// Propagates a database error. The caller logs and retries on the next
/// tick rather than aborting the loop — a metrics refresh must never be
/// able to take the service down.
pub async fn refresh_once(ctx: &AppContext) -> Result<tba::FlowMetricSet> {
    let as_of = crate::time::Stamp::now();
    let as_of_ms = as_of.timestamp_millis();

    // The same cap the insight views use, so a large registry cannot
    // turn a refresh into an unbounded scan.
    let pathways = PathwayModel::list(&ctx.db, 1000).await?;
    let mut per_pathway = Vec::with_capacity(pathways.len());
    let mut withheld = 0usize;
    for pathway in &pathways {
        // `/metrics.prom` is public and labelled by pathway, so it has no
        // caller to take a record-level decision for. With enforcement on,
        // a special-category pathway (spec T-15h) is counted and never
        // labelled: a series for it would tell an anonymous scraper that
        // the pathway has a cohort and how its journeys run.
        if crate::auth::require_auth()
            && pathway.to_pathway().is_ok_and(|p| {
                crate::auth::care_pathway_resource_attrs(&p)
                    .get("sensitive_setting")
                    .is_some_and(|v| v.iter().any(|x| x == "true"))
            })
        {
            withheld += 1;
            continue;
        }
        let instances = crate::controllers::tba::load_cohort(ctx, pathway.pid, None).await?;
        if instances.is_empty() {
            continue;
        }
        let analyses = crate::controllers::tba::analyze_cohort(ctx, &instances, as_of_ms).await?;
        per_pathway.push((pathway.pid.to_string(), tba::cohort(&analyses)));
    }

    let max_pathways = max_pathways_from_env().map_err(|e| Error::Message(e.to_string()))?;
    let min_cohort = min_cohort_from_env().map_err(|e| Error::Message(e.to_string()))?;
    let mut set = tba::flow_metric_rows(&per_pathway, max_pathways, min_cohort);
    set.suppressed_pathways += withheld;
    #[allow(clippy::cast_precision_loss)] // seconds since the epoch
    Metrics::global().publish_flow(&set, as_of.timestamp() as f64);
    Ok(set)
}

/// Spawn the refresh loop. A no-op unless
/// `CARE_PATHWAY_FLOW_METRICS_SECS` is set to a positive number.
pub fn spawn(ctx: &AppContext) {
    let period = match interval_from_env() {
        Ok(Some(period)) => period,
        Ok(None) => {
            tracing::debug!(
                "flow metrics: CARE_PATHWAY_FLOW_METRICS_SECS unset; gauges not exported"
            );
            return;
        }
        Err(err) => {
            tracing::error!("{err}; the flow-metrics refresh will NOT start");
            return;
        }
    };
    let ctx = ctx.clone();
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(period);
        // A missed tick is skipped rather than queued: falling behind
        // must not produce a burst of catch-up passes against the
        // database.
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            ticker.tick().await;
            match refresh_once(&ctx).await {
                Ok(set) => tracing::debug!(
                    exported = set.rows.len(),
                    suppressed = set.suppressed_pathways,
                    dropped = set.dropped_pathways,
                    "flow metrics refreshed"
                ),
                // Logged and retried on the next tick. The stale
                // `last_refresh_timestamp` is what a scraper alerts on.
                Err(error) => tracing::error!(%error, "flow metrics refresh failed"),
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The loop is off unless explicitly configured; a value that is
    /// supplied and nonsense is an error, not a quiet "off".
    #[test]
    fn the_interval_is_off_when_absent_or_zero_and_an_error_when_invalid() {
        assert_eq!(parse_interval(None), Ok(None), "unset ⇒ off");
        for raw in ["0", "", "   "] {
            assert_eq!(parse_interval(Some(raw)), Ok(None), "for {raw:?}");
        }
        for raw in ["nonsense", "-5", "1.5"] {
            assert!(parse_interval(Some(raw)).is_err(), "for {raw:?}");
        }
        assert_eq!(
            parse_interval(Some("30")),
            Ok(Some(Duration::from_secs(30)))
        );
        assert_eq!(
            parse_interval(Some("  45  ")),
            Ok(Some(Duration::from_secs(45)))
        );
    }

    /// A bound is the default only when absent. A cap of zero, or a typo, is
    /// an error that names the setting: zero would export nothing while
    /// looking configured.
    #[test]
    fn a_bound_is_the_default_only_when_absent() {
        assert_eq!(parse_bound("X", None, 50), Ok(50));
        assert_eq!(parse_bound("X", Some(""), 50), Ok(50), "blank is absent");
        for raw in ["0", "oops", "-1", "1.5"] {
            assert!(parse_bound("X", Some(raw), 50).is_err(), "for {raw:?}");
        }
        assert_eq!(parse_bound("X", Some("10"), 50), Ok(10));
        assert_eq!(parse_bound("X", Some(" 7 "), 50), Ok(7));
    }

    /// The defaults are the ones the module docs promise.
    #[test]
    fn the_documented_defaults_hold() {
        assert_eq!(tba::DEFAULT_METRIC_MAX_PATHWAYS, 50);
        assert_eq!(DEFAULT_MIN_COHORT, 5);
    }
}
