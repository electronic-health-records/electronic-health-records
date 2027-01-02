//! A delta check: has a result moved further, in the time between two results, than a rule allows?
//!
//! The rule (the size and the window) is data the caller supplies with its source. Two results that cannot be compared (a
//! different unit, a prior that is not before the current, one outside the window, a value that is not a number) are
//! **not comparable**. That is not "within".

use crate::decimal_sum::Sum;
use serde::{Deserialize, Serialize};

/// An earlier result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Prior {
    /// Its value.
    pub value: f64,
    /// Its unit.
    pub unit: String,
    /// When it was taken, seconds since 1970-01-01T00:00:00Z.
    pub taken_unix: i64,
}

/// The rule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// The unit the rule is in.
    pub unit: String,
    /// The largest absolute change that is not flagged.
    pub max_change: f64,
    /// The longest time between the two results for the rule to apply, in seconds.
    pub window_seconds: i64,
    /// Where the rule comes from.
    pub source: String,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Delta {
    /// The change is no more than the rule allows.
    Within,
    /// The change is more than the rule allows.
    Exceeded {
        /// The absolute change.
        change: f64,
    },
    /// The two cannot be compared, and why.
    NotComparable {
        /// Why.
        reason: String,
    },
}

fn not_comparable(reason: &str) -> Delta {
    Delta::NotComparable {
        reason: reason.to_string(),
    }
}

/// Compare a current result with a prior one. Pure.
#[must_use]
pub fn delta(prior: &Prior, value: f64, unit: &str, taken_unix: i64, rule: &Rule) -> Delta {
    if !(prior.value.is_finite() && value.is_finite() && rule.max_change.is_finite())
        || rule.max_change < 0.0_f64
    {
        return not_comparable("a value or the rule is not a usable number");
    }
    let rule_unit = rule.unit.trim();
    if prior.unit.trim() != rule_unit || unit.trim() != rule_unit {
        return not_comparable("the units differ: nothing was converted");
    }
    let Some(elapsed) = taken_unix.checked_sub(prior.taken_unix) else {
        return not_comparable("the times cannot be compared");
    };
    if elapsed <= 0 {
        return not_comparable("the prior result is not before the current one");
    }
    if elapsed > rule.window_seconds {
        return not_comparable("the prior result is outside the rule's window");
    }
    let change = (value - prior.value).abs();
    // Whether the change is over the most is told from the decimals as they are written: a change below nothing is moved
    // to the other side, so that both sides are sums.
    let (high, low) = (value.max(prior.value), value.min(prior.value));
    let (Some(risen), Some(allowed)) = (
        Sum::of([high.max(0.0_f64), (-low).max(0.0_f64)]),
        Sum::of([low.max(0.0_f64), (-high).max(0.0_f64), rule.max_change]),
    ) else {
        return not_comparable("the change cannot be worked out");
    };
    if risen > allowed {
        Delta::Exceeded { change }
    } else {
        Delta::Within
    }
}
