//! A weight-based dose. The rate per kilogram and the ceiling are data the caller supplies with their source; none is built
//! in.
//!
//! A weight that is missing, not a usable number, or older than the caller's limit gives **Unknown**, never a dose. The
//! dose is capped at the ceiling and says so. A weight that is out of line with the last one gives Unknown until somebody
//! weighs again, and a dose says whether there was a last one to compare with. A rate with no source is refused. The answer is a number to be checked by a
//! person, never an order.

use crate::blank::says_nothing;
use crate::decimal_product::product;
use crate::weight::{self, Line, compare};
use serde::{Deserialize, Serialize};

/// A weight and when it was taken.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Weight {
    /// Kilograms.
    pub kg: f64,
    /// When it was taken, seconds since 1970-01-01T00:00:00Z.
    pub taken_unix: i64,
}

/// The rule for one medicine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// Milligrams per kilogram per dose.
    pub mg_per_kg: f64,
    /// The largest single dose, in milligrams.
    pub max_dose_mg: f64,
    /// Where this comes from.
    pub source: String,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Dose {
    /// No dose can be given, and why.
    Unknown {
        /// Why.
        reason: String,
    },
    /// A dose, in milligrams.
    Mg {
        /// The dose.
        mg: f64,
        /// True when the ceiling cut it.
        capped: bool,
        /// True when the weight was compared with the last one and is in line. When false, nothing has checked it.
        weight_compared: bool,
    },
}

fn unknown(reason: &str) -> Dose {
    Dose::Unknown {
        reason: reason.to_string(),
    }
}

/// Work out a dose. `last` is the weight before this one, if there is one, and `max_weight_age_seconds` is how old the
/// weight may be. Pure.
#[must_use]
pub fn dose(
    weight: Option<&Weight>,
    last: Option<&Weight>,
    line: &weight::Rule,
    now_unix: i64,
    max_weight_age_seconds: i64,
    rule: &Rule,
) -> Dose {
    let Some(weight) = weight else {
        return unknown("there is no weight");
    };
    if !weight.kg.is_finite() || weight.kg <= 0.0_f64 {
        return unknown("the weight is not a usable number");
    }
    if !(rule.mg_per_kg.is_finite() && rule.max_dose_mg.is_finite())
        || rule.mg_per_kg <= 0.0_f64
        || rule.max_dose_mg <= 0.0_f64
    {
        return unknown("the rule is not a usable number");
    }
    if says_nothing(&rule.source) {
        return unknown("the rule has no source");
    }
    let Some(age) = now_unix.checked_sub(weight.taken_unix) else {
        return unknown("the times cannot be compared");
    };
    if age < 0 {
        return unknown("the weight was taken after the current time");
    }
    if age > max_weight_age_seconds {
        return unknown("the weight is too old");
    }
    let weight_compared = match compare(weight, last, line) {
        Line::Out { .. } => {
            return unknown("the weight is out of line with the last one: weigh again");
        }
        Line::In => true,
        Line::Unknown { .. } => false,
    };
    let raw = product(weight.kg, rule.mg_per_kg);
    if raw > rule.max_dose_mg {
        Dose::Mg {
            mg: rule.max_dose_mg,
            capped: true,
            weight_compared,
        }
    } else {
        Dose::Mg {
            mg: raw,
            capped: false,
            weight_compared,
        }
    }
}
