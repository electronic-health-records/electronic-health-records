//! Change in weight between two readings.
//!
//! A missing weight gives Unknown, never "no change". A weight outside the range the caller supplies, or a change larger than
//! they allow for, is something to check (a unit, a scale, the wrong patient) before anybody acts on it. An answer built on an
//! estimated weight says so.

use crate::blank::says_nothing;
use crate::exact::{decimal, ratio, shifted};
use serde::{Deserialize, Serialize};

/// How a weight was got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum How {
    /// On a scale.
    Measured,
    /// Estimated, or as the patient told it.
    Estimated,
    /// Not recorded. Treated as an estimate.
    NotRecorded,
}

/// A weight.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    /// Kilograms.
    pub kg: Option<f64>,
    /// The day.
    pub day: i64,
    /// How it was got.
    pub how: How,
}

/// What is plausible.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Limits {
    /// The smallest plausible weight, in kilograms.
    pub min_kg: f64,
    /// The largest, in kilograms.
    pub max_kg: f64,
    /// The largest plausible change, in percent, either way.
    pub max_change_percent: f64,
    /// Where this comes from.
    pub source: String,
}

/// The change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Change {
    /// Cannot be told, and why. Never read as no change.
    Unknown {
        /// Why.
        reason: String,
    },
    /// The numbers are there and not plausible. Weigh again before acting.
    Check {
        /// Why.
        reason: String,
    },
    /// The change.
    Changed {
        /// Percent of the earlier weight. Below zero is a loss.
        percent: f64,
        /// Days between the two.
        days: i64,
        /// True when either weight was not measured.
        estimated: bool,
    },
}

fn unknown(reason: &str) -> Change {
    Change::Unknown {
        reason: reason.to_string(),
    }
}

fn check(reason: &str) -> Change {
    Change::Check {
        reason: reason.to_string(),
    }
}

/// The change as a percentage of the earlier weight, from the decimals the weights are written in.
fn percent_change(before: f64, after: f64) -> Option<f64> {
    let (a, a_places) = decimal(before)?;
    let (b, b_places) = decimal(after)?;
    let places = a_places.max(b_places);
    let a = shifted(a, places.checked_sub(a_places)?)?;
    let b = shifted(b, places.checked_sub(b_places)?)?;
    ratio(b.checked_sub(a)?.checked_mul(100)?, a)
}

/// The change from one weight to a later one. Pure.
#[must_use]
pub fn change(earlier: &Reading, later: &Reading, limits: &Limits) -> Change {
    let numbers = [limits.min_kg, limits.max_kg, limits.max_change_percent];
    if numbers.iter().any(|n| !n.is_finite() || *n <= 0.0_f64)
        || limits.min_kg > limits.max_kg
        || says_nothing(&limits.source)
    {
        return unknown("the limits have no source or are not usable numbers");
    }
    let (Some(before), Some(after)) = (earlier.kg, later.kg) else {
        return unknown("a weight is missing");
    };
    let Some(days) = later.day.checked_sub(earlier.day).filter(|d| *d > 0) else {
        return unknown("the later weight is not after the earlier one");
    };
    // Written so that a value that is not a number is outside the range.
    let plausible = |kg: f64| kg >= limits.min_kg && kg <= limits.max_kg;
    if !plausible(before) || !plausible(after) {
        return check(
            "a weight is outside the plausible range: check it, its unit and the patient",
        );
    }
    let Some(percent) = percent_change(before, after) else {
        return check("the weights cannot be compared: check them");
    };
    if percent.abs() > limits.max_change_percent {
        return check("the change is larger than is plausible: weigh again");
    }
    Change::Changed {
        percent,
        days,
        estimated: earlier.how != How::Measured || later.how != How::Measured,
    }
}
