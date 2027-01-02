//! A lifetime dose of one agent against a limit the caller supplies.
//!
//! What is on record is only the least that was given. The answer is Within only when somebody has established that the
//! history is whole. A sum that is over the limit is Over, whole or not: more history can only add to it.

use crate::decimal_sum::Sum;
use serde::{Deserialize, Serialize};

/// What was given before.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Course {
    /// The agent.
    pub agent: String,
    /// The dose, or absent when it was given and nobody knows how much.
    pub dose: Option<f64>,
    /// Its unit.
    pub unit: String,
}

/// The limit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lifetime {
    /// The agent.
    pub agent: String,
    /// The most that may be given in a life.
    pub limit: f64,
    /// Its unit.
    pub unit: String,
    /// Where it comes from.
    pub source: String,
}

/// Whether the list of courses is all there was.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum History {
    /// Somebody established that it is.
    Whole {
        /// Who.
        by: String,
    },
    /// Nobody did.
    MayBeMissing,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Total {
    /// With the next dose it stays at or under the limit.
    Within {
        /// The total with the next dose.
        total: f64,
        /// What is left after it.
        left: f64,
    },
    /// With the next dose it is over the limit.
    Over {
        /// The least the total can be.
        at_least: f64,
    },
    /// Not known.
    Unknown {
        /// Why.
        reason: String,
    },
}

fn unknown(reason: &str) -> Total {
    Total::Unknown {
        reason: reason.to_string(),
    }
}

fn dose_ok(dose: f64) -> bool {
    dose.is_finite() && dose > 0.0_f64
}

/// The lifetime total with the next dose. Pure.
#[must_use]
pub fn total(history: &History, courses: &[Course], next: f64, lifetime: &Lifetime) -> Total {
    if lifetime.source.trim().is_empty() || !dose_ok(lifetime.limit) {
        return unknown("the limit has no source or is not a usable number");
    }
    if !dose_ok(next) {
        return unknown("the next dose is not a usable number");
    }
    let same = |c: &Course| {
        c.agent.trim() == lifetime.agent.trim() && c.unit.trim() == lifetime.unit.trim()
    };
    let known = courses
        .iter()
        .filter(|c| same(c))
        .filter_map(|c| c.dose)
        .filter(|d| dose_ok(*d));
    // Added and compared as the decimals are written, and rounded once for the answer.
    let exact = Sum::of(known.chain([next]));
    let (Some(exact), Some(limit)) = (exact, Sum::of([lifetime.limit])) else {
        return unknown("the doses cannot be added");
    };
    // A total too large for a number is over any limit.
    let at_least = exact.value().unwrap_or(f64::INFINITY);
    if exact > limit {
        return Total::Over { at_least };
    }
    if !courses.iter().all(same) {
        return unknown("a course is of another agent or in another unit: nothing was converted");
    }
    if !courses.iter().all(|c| c.dose.is_some_and(dose_ok)) {
        return unknown("the dose of a course is not known");
    }
    match history {
        History::Whole { by } if !by.trim().is_empty() => Total::Within {
            total: at_least,
            left: lifetime.limit - at_least,
        },
        _ => unknown("nobody has established that the history is whole"),
    }
}
