//! Did a mark on the skin change since last time? "Nobody could find it" is not "it is gone".

use crate::blank::says_nothing;
use crate::decimal_difference::difference;
use serde::{Deserialize, Serialize};

/// What a look found.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Seen {
    /// The mark, this long at its longest, in millimetres.
    Measured {
        /// Millimetres.
        longest_mm: f64,
    },
    /// Somebody looked for it and did not find it.
    NotFound,
    /// Nobody looked.
    NotLookedAt {
        /// Why.
        reason: String,
    },
}

/// One look at one mark.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Look {
    /// The identifier of the mark.
    pub mark: String,
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// What was found.
    pub seen: Seen,
    /// Does it look different from the time before, in shape or colour? Absent when nobody said.
    pub looks_different: Option<bool>,
}

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The least growth that counts, in millimetres. More than nothing.
    pub least_growth_mm: f64,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Change {
    /// It grew by at least the least growth.
    Grew {
        /// Millimetres.
        by_mm: f64,
    },
    /// It looks different, whatever its size.
    LooksDifferent,
    /// It was looked for and not found. Not the same as gone.
    NotFoundNow,
    /// Neither growth that counts nor another look.
    NoneSeen,
    /// Not known. Never read as unchanged.
    Unknown {
        /// Why.
        reason: String,
    },
}

fn same(a: &str, b: &str) -> bool {
    !says_nothing(a) && a.trim().to_lowercase() == b.trim().to_lowercase()
}

fn size(seen: &Seen) -> Option<f64> {
    match seen {
        Seen::Measured { longest_mm } if longest_mm.is_finite() && *longest_mm > 0.0_f64 => {
            Some(*longest_mm)
        }
        _ => None,
    }
}

/// Compare a look with the one before it. Pure.
#[must_use]
pub fn compare(before: &Look, after: &Look, rule: &Rule) -> Change {
    let unknown = |reason: &str| Change::Unknown {
        reason: reason.to_string(),
    };
    if !same(&before.mark, &after.mark) {
        return unknown("the looks are not of one mark");
    }
    if after.at_unix <= before.at_unix {
        return unknown("the second look is not after the first");
    }
    match after.seen {
        Seen::NotFound => return Change::NotFoundNow,
        Seen::NotLookedAt { .. } => return unknown("nobody looked at it"),
        Seen::Measured { .. } => {}
    }
    let rule_is_usable = !says_nothing(&rule.source)
        && rule.least_growth_mm.is_finite()
        && rule.least_growth_mm > 0.0_f64;
    let growth = size(&before.seen)
        .zip(size(&after.seen))
        .filter(|_| rule_is_usable)
        .and_then(|(was, is)| difference(is, was, rule.least_growth_mm));
    match (growth, after.looks_different) {
        (Some(change), _) if change.reaches => Change::Grew { by_mm: change.by },
        (_, Some(true)) => Change::LooksDifferent,
        (Some(_), Some(false)) => Change::NoneSeen,
        (None, _) => unknown("a size, or the rule, is missing or cannot be right"),
        (_, None) => unknown("nobody said whether it looks different"),
    }
}
