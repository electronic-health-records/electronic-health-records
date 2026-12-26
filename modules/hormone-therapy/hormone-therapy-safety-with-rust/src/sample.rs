//! Was a blood sample for a hormone level taken at the right time? One that was not says nothing about the dose.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The caller's rule for one way of giving one hormone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The least time from a dose to the sample, in seconds.
    pub from_seconds: i64,
    /// The longest time from a dose to the sample, in seconds.
    pub to_seconds: i64,
    /// How long the dose has to have been the same, in seconds.
    pub settled_seconds: i64,
}

/// The answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Sample {
    /// It was taken at the right time. This does not say that the level is right.
    Usable,
    /// It was taken too soon after the last dose.
    TooSoonAfterDose,
    /// It was taken too long after the last dose.
    TooLongAfterDose,
    /// The dose was changed, or started, too short a time before.
    NotSettled,
    /// Not known. Never read as usable.
    Unknown,
}

/// Was the sample taken at the right time? All times are seconds since 1970-01-01T00:00:00Z: when the sample was taken, the
/// last dose before it, and when the dose was last changed, or started if it never was. Each is absent when nobody knows. Pure.
#[must_use]
pub fn sample(
    taken: Option<i64>,
    last_dose: Option<i64>,
    same_since: Option<i64>,
    rule: &Rule,
    now: i64,
) -> Sample {
    let sensible = 0_i64 <= rule.from_seconds
        && rule.from_seconds <= rule.to_seconds
        && 0_i64 <= rule.settled_seconds;
    if says_nothing(&rule.source) || !sensible {
        return Sample::Unknown;
    }
    let Some(taken) = taken.filter(|t| *t <= now) else {
        return Sample::Unknown;
    };
    // A time after the sample is not the last before it.
    let before = |at: Option<i64>| {
        at.and_then(|at| taken.checked_sub(at))
            .filter(|s| *s >= 0_i64)
    };
    let (after_dose, same_for) = (before(last_dose), before(same_since));
    match (after_dose, same_for) {
        (Some(after), _) if after < rule.from_seconds => Sample::TooSoonAfterDose,
        (Some(after), _) if after > rule.to_seconds => Sample::TooLongAfterDose,
        (_, Some(same)) if same < rule.settled_seconds => Sample::NotSettled,
        (Some(_), Some(_)) => Sample::Usable,
        _ => Sample::Unknown,
    }
}
