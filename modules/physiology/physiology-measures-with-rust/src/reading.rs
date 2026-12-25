//! Can a measurement be used? A slipped probe, a swapped unit and yesterday's value all look like the patient.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// One measurement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    /// The value, or absent when there is none. Never zero for none.
    pub value: Option<f64>,
    /// Its unit.
    pub unit: String,
    /// When it was taken, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// The person or the device that took it.
    pub by: String,
}

/// What a living body can have, from the caller. Not what is normal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Limits {
    /// The document they come from.
    pub source: String,
    /// The unit.
    pub unit: String,
    /// The lowest value that can be.
    pub lowest: f64,
    /// The highest value that can be.
    pub highest: f64,
    /// How long a measurement says something of now, in seconds.
    pub fresh_seconds: i64,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Use {
    /// It can be used. It may still be wrong.
    Usable {
        /// The value.
        value: f64,
    },
    /// Somebody has to look before anybody acts on it.
    Check {
        /// Why.
        reason: String,
    },
    /// It was taken too long ago.
    Old {
        /// When.
        at_unix: i64,
    },
    /// There is no value, or no usable limits. Never zero and never normal.
    Missing {
        /// Why.
        reason: String,
    },
}

/// Look at one measurement. Pure.
#[must_use]
pub fn check(reading: Option<&Reading>, limits: &Limits, now: i64) -> Use {
    let missing = |reason: &str| Use::Missing {
        reason: reason.to_string(),
    };
    let look = |reason: &str| Use::Check {
        reason: reason.to_string(),
    };
    let sensible = limits.lowest.is_finite()
        && limits.highest.is_finite()
        && limits.lowest < limits.highest
        && limits.fresh_seconds > 0;
    if !sensible || says_nothing(&limits.source) || says_nothing(&limits.unit) {
        return missing("the limits have no source, or make no sense");
    }
    let Some((reading, value)) = reading.and_then(|r| Some((r, r.value?))) else {
        return missing("nothing was measured");
    };
    if reading.unit.trim() != limits.unit.trim() {
        return look("it is in another unit");
    }
    if !(value >= limits.lowest && value <= limits.highest) {
        return look("no living body can have this value");
    }
    if says_nothing(&reading.by) {
        return look("nobody says who or what took it");
    }
    match now.checked_sub(reading.at_unix) {
        Some(age) if age < 0 => look("its time is after now"),
        Some(age) if age <= limits.fresh_seconds => Use::Usable { value },
        _ => Use::Old {
            at_unix: reading.at_unix,
        },
    }
}
