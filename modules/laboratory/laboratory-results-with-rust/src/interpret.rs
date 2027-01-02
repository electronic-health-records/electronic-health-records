//! A result against a reference range. The range is data the caller supplies, with its source; none is built in.
//!
//! A result with no value, a different unit, a range that does not make sense, or no range at all is **Unknown**. So is one
//! that crosses no supplied limit when either ordinary limit is missing. Units are never converted.
//!
//! When both are given, the low and high limits are inclusive of normal. The critical limits are the other way:
//! a value equal to a critical limit is Critical, which is the alarming side. That is an engineer's choice, not a clinical
//! one (LAB-OQ-1).

use serde::{Deserialize, Serialize};

/// What was measured.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Measurement {
    /// The value, or absent when none was reported.
    pub value: Option<f64>,
    /// Its unit, as reported.
    pub unit: String,
}

/// A reference range, in one unit. Every limit may be absent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Range {
    /// The unit the limits are in.
    pub unit: String,
    /// Below this is Low.
    pub low: Option<f64>,
    /// Above this is High.
    pub high: Option<f64>,
    /// At or below this is Critical Low.
    pub critical_low: Option<f64>,
    /// At or above this is Critical High.
    pub critical_high: Option<f64>,
    /// Where the range comes from (a document, a laboratory). Required in practice, and not checked here.
    pub source: String,
}

/// The flag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Flag {
    /// Inside the range.
    Normal,
    /// Below the low limit.
    Low,
    /// Above the high limit.
    High,
    /// At or below the critical low limit.
    CriticalLow,
    /// At or above the critical high limit.
    CriticalHigh,
    /// Not known, and why. Never read as Normal.
    Unknown {
        /// Why.
        reason: String,
    },
}

fn unknown(reason: &str) -> Flag {
    Flag::Unknown {
        reason: reason.to_string(),
    }
}

fn limits(range: &Range) -> [Option<f64>; 4] {
    [
        range.critical_low,
        range.low,
        range.high,
        range.critical_high,
    ]
}

/// True when the limits are finite and in order: critical low, low, high, critical high, wherever given.
fn consistent(range: &Range) -> bool {
    let given: Vec<f64> = limits(range).into_iter().flatten().collect();
    given.iter().all(|v| v.is_finite()) && given.windows(2).all(|w| w.first() <= w.get(1))
}

/// Flag one result. Pure.
#[must_use]
pub fn interpret(measurement: &Measurement, range: &Range) -> Flag {
    let Some(value) = measurement.value else {
        return unknown("no value was reported");
    };
    if !value.is_finite() {
        return unknown("the value is not a number");
    }
    if measurement.unit.trim() != range.unit.trim() {
        return unknown("the unit differs from the range's: nothing was converted");
    }
    if limits(range).iter().all(Option::is_none) {
        return unknown("there is no reference range");
    }
    if !consistent(range) {
        return unknown("the range's limits are not finite and in order");
    }
    if range.critical_low.is_some_and(|c| value <= c) {
        Flag::CriticalLow
    } else if range.critical_high.is_some_and(|c| value >= c) {
        Flag::CriticalHigh
    } else if range.low.is_none() && range.high.is_none() {
        // Critical limits say what is critical, not what is normal.
        unknown("there are critical limits and no reference range, and neither limit is reached")
    } else if range.low.is_some_and(|l| value < l) {
        Flag::Low
    } else if range.high.is_some_and(|h| value > h) {
        Flag::High
    } else if range.low.is_none() || range.high.is_none() {
        unknown("both low and high limits are needed to establish a normal result")
    } else {
        Flag::Normal
    }
}
