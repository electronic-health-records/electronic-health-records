//! Does a dose, or an order, come too soon after the last? A medicine that is taken once a week must not be taken daily.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The caller's rule for one medicine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The least time between two doses, in seconds. More than nothing.
    pub least_gap_seconds: i64,
}

/// Does an order come too often?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Order {
    /// Its doses are closer together than the least gap.
    TooOften,
    /// They are not.
    FarEnoughApart,
    /// Not known. Never read as far enough.
    Unknown,
}

/// The doses that were taken.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Taken {
    /// Nobody asked.
    NotAsked,
    /// Somebody found that there was none.
    Never {
        /// Who.
        by: String,
    },
    /// At these times, seconds since 1970-01-01T00:00:00Z. Absent for a time that nobody knows.
    At(Vec<Option<i64>>),
}

/// Does a dose come too soon?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dose {
    /// Too soon.
    TooSoon {
        /// Until then, or absent when it cannot be worked out.
        until_unix: Option<i64>,
    },
    /// The least gap has passed, or there was no dose. This does not say that one should be given.
    GapPassed,
    /// Not known. Never read as passed.
    Unknown,
}

fn usable(rule: &Rule) -> bool {
    !says_nothing(&rule.source) && rule.least_gap_seconds > 0_i64
}

/// Does an order come too often? The time between its doses is absent when it does not say. Pure.
#[must_use]
pub fn order(gap_seconds: Option<i64>, rule: &Rule) -> Order {
    match gap_seconds {
        Some(gap) if usable(rule) && gap > 0_i64 => {
            if gap < rule.least_gap_seconds {
                Order::TooOften
            } else {
                Order::FarEnoughApart
            }
        }
        _ => Order::Unknown,
    }
}

/// Does a dose now come too soon? Pure.
#[must_use]
pub fn dose(taken: &Taken, rule: &Rule, now: i64) -> Dose {
    if !usable(rule) {
        return Dose::Unknown;
    }
    let times = match taken {
        Taken::Never { by } if !says_nothing(by) => return Dose::GapPassed,
        Taken::At(times) => times,
        _ => return Dose::Unknown,
    };
    let all_known = times.iter().all(|at| at.is_some_and(|at| at <= now));
    let last = times.iter().flatten().filter(|at| **at <= now).max();
    let next = last.map(|at| at.checked_add(rule.least_gap_seconds));
    match next {
        Some(until) if until.is_none_or(|u| u > now) => Dose::TooSoon {
            until_unix: until.filter(|_| all_known),
        },
        Some(_) if all_known => Dose::GapPassed,
        _ => Dose::Unknown,
    }
}
