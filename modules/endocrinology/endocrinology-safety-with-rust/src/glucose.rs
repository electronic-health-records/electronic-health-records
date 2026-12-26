//! Is a glucose reading low, and was a low one checked again? A word on the meter is a reading too.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The unit of a reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unit {
    /// Millimoles in a litre.
    MmolPerL,
    /// Milligrams in a decilitre.
    MgPerDl,
}

/// What the meter showed.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Shown {
    /// A number.
    Number(f64, Unit),
    /// Its word for a glucose too high to measure.
    TooHigh,
    /// Its word for a glucose too low to measure.
    TooLow,
    /// A fault.
    Fault,
}

/// One reading.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// What the meter showed.
    pub shown: Shown,
}

/// The caller's limits.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Limits {
    /// The document they come from.
    pub source: String,
    /// Their unit.
    pub unit: Unit,
    /// Below this is low. More than nothing.
    pub low: f64,
    /// Above this is high. More than the lower limit.
    pub high: f64,
    /// How soon a low reading is checked again, in seconds.
    pub again_within_seconds: i64,
}

/// What a reading says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Level {
    /// Below the lower limit.
    Low,
    /// Between the limits, or on one.
    Between,
    /// Above the upper limit.
    High,
    /// Not known. Never read as between.
    Unknown,
}

/// Is a low reading open?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Open {
    /// The latest reading that can be used was low.
    CheckBy {
        /// The time of the next check, or absent when it cannot be worked out.
        at_unix: Option<i64>,
        /// Has it passed?
        overdue: bool,
    },
    /// The latest reading can be used and is not low.
    No,
    /// Not known. Never read as no.
    Unknown,
}

/// What does a reading say? Pure.
#[must_use]
pub fn level(shown: Shown, limits: &Limits) -> Level {
    match shown {
        Shown::TooHigh => Level::High,
        Shown::TooLow => Level::Low,
        Shown::Fault => Level::Unknown,
        Shown::Number(x, unit) => {
            let usable =
                limits.low > 0.0_f64 && limits.high > limits.low && limits.high.is_finite();
            let right = x.is_finite() && x > 0.0_f64;
            if says_nothing(&limits.source) || !usable || unit != limits.unit || !right {
                Level::Unknown
            } else if x < limits.low {
                Level::Low
            } else if x > limits.high {
                Level::High
            } else {
                Level::Between
            }
        }
    }
}

/// Does a low reading still wait for a check that is not low? Pure.
#[must_use]
pub fn open(readings: &[Reading], limits: &Limits, now: i64) -> Open {
    let levels = || {
        readings
            .iter()
            .filter(|r| r.at_unix <= now)
            .map(|r| (r.at_unix, level(r.shown, limits)))
    };
    // Only readings through now can establish or close a low. A later timestamp
    // still prevents No, so compare the usable time with the entire history.
    let Some(latest) = readings.iter().map(|r| r.at_unix).max() else {
        return Open::Unknown;
    };
    let known = levels()
        .filter(|(_, l)| *l != Level::Unknown)
        .map(|(at, _)| at)
        .max();
    let low_at = known.filter(|k| levels().any(|(at, l)| at == *k && l == Level::Low));
    if let Some(low_at) = low_at {
        let at_unix = low_at.checked_add(limits.again_within_seconds);
        return Open::CheckBy {
            at_unix,
            overdue: at_unix.is_none_or(|by| now > by),
        };
    }
    if known == Some(latest) {
        Open::No
    } else {
        Open::Unknown
    }
}
