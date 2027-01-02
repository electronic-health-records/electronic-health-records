//! Is a new weight in line with the last one? Every dose for a child is worked out from it, so a slip of the decimal point
//! or pounds written as kilograms becomes a slip in every dose.

use crate::blank::says_nothing;
use crate::decimal_product::product;
use crate::dose::Weight;
use serde::{Deserialize, Serialize};

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// Where this comes from.
    pub source: String,
    /// A new weight more than this many times the last one, or the last one more than this many times the new, is out of
    /// line. More than 1.
    pub most_times: f64,
    /// How long before the new weight the last one may have been taken, in seconds.
    pub within_seconds: i64,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Line {
    /// It is not in line: weigh again before it is used.
    Out {
        /// How many times the last weight it is.
        times: f64,
    },
    /// It is in line. This does not say that it is right.
    In,
    /// Not known, and why. Never read as in line.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// Compare a new weight with the last one. Pure.
#[must_use]
pub fn compare(new: &Weight, last: Option<&Weight>, rule: &Rule) -> Line {
    let unknown = |reason: &str| Line::Unknown {
        reason: reason.to_string(),
    };
    if says_nothing(&rule.source) || !rule.most_times.is_finite() || rule.most_times <= 1.0_f64 {
        return unknown("the rule has no source, or makes no sense");
    }
    let Some(last) = last else {
        return unknown("there is no earlier weight");
    };
    let usable = |w: &Weight| w.kg.is_finite() && w.kg > 0.0_f64;
    if !usable(new) || !usable(last) {
        return unknown("a weight is not a usable number");
    }
    let apart = new.taken_unix.checked_sub(last.taken_unix);
    if !apart.is_some_and(|s| (0_i64..=rule.within_seconds).contains(&s)) {
        return unknown("the last weight is too old, or was taken after this one");
    }
    if new.kg > product(last.kg, rule.most_times) || last.kg > product(new.kg, rule.most_times) {
        Line::Out {
            times: new.kg / last.kg,
        }
    } else {
        Line::In
    }
}
