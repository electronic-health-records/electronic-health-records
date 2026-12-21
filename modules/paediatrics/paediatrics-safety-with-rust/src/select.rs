//! Choose the chart for a child's age from charts the caller supplies, each with an age range in days.
//!
//! No chart for the age, or two charts that both claim it, gives **no choice**. A chart is never picked by guessing the
//! nearest. The upper limit of a range is exclusive, so a child on the boundary has exactly one chart.

use serde::{Deserialize, Serialize};

/// A chart's age range.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgeRange {
    /// The chart's name.
    pub chart: String,
    /// Inclusive lower limit, in days.
    pub from_days: u32,
    /// Exclusive upper limit, in days, or absent for no upper limit.
    pub to_days: Option<u32>,
}

/// The choice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Choice {
    /// This chart.
    Chart(String),
    /// None, and why.
    None {
        /// Why.
        reason: String,
    },
}

/// Pick the chart for an age in days. Pure.
#[must_use]
pub fn select(age_days: Option<u32>, ranges: &[AgeRange]) -> Choice {
    let none = |reason: &str| Choice::None {
        reason: reason.to_string(),
    };
    let Some(age) = age_days else {
        return none("the age is not known");
    };
    let matches: Vec<&AgeRange> = ranges
        .iter()
        .filter(|r| age >= r.from_days && r.to_days.is_none_or(|to| age < to))
        .collect();
    match matches.as_slice() {
        [] => none("no chart covers this age"),
        [one] => Choice::Chart(one.chart.clone()),
        _ => none("more than one chart covers this age"),
    }
}
