//! Can a new symptom come from immunotherapy that somebody had, perhaps months ago? It can come long after the last dose.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The treatment that they had.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Had {
    /// Nobody asked.
    NotAsked,
    /// Somebody found that they never had any.
    Never {
        /// Who.
        by: String,
    },
    /// They had it.
    Doses {
        /// The first, seconds since 1970-01-01T00:00:00Z. Absent when nobody knows.
        first_unix: Option<i64>,
        /// The last so far, seconds since 1970-01-01T00:00:00Z. Absent when nobody knows.
        last_unix: Option<i64>,
    },
}

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// How long after the last dose a symptom can still come from it, in seconds. More than nothing.
    pub within_seconds: i64,
}

/// The answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Late {
    /// It can. Somebody who knows the treatment should be asked before it is treated as something else.
    MayBeDue,
    /// It began before the first dose.
    BeganBefore,
    /// It began longer after the last dose than the rule's time.
    LongAfter,
    /// They never had any.
    NeverHad,
    /// Not known. Never read as "it cannot".
    Unknown,
}

/// Can a symptom that began at a moment, seconds since 1970-01-01T00:00:00Z, come from it? Pure.
#[must_use]
pub fn late(began_unix: Option<i64>, had: &Had, rule: &Rule) -> Late {
    let (first, last) = match had {
        Had::Never { by } if !says_nothing(by) => return Late::NeverHad,
        Had::Doses {
            first_unix,
            last_unix,
        } => (*first_unix, *last_unix),
        _ => return Late::Unknown,
    };
    let backwards = first.is_some_and(|f| last.is_some_and(|l| l < f));
    let Some(began) = began_unix.filter(|_| !backwards) else {
        return Late::Unknown;
    };
    if first.is_some_and(|f| began < f) {
        return Late::BeganBefore;
    }
    if says_nothing(&rule.source) || rule.within_seconds <= 0_i64 {
        return Late::Unknown;
    }
    match last.map(|l| began.checked_sub(l)) {
        Some(Some(after)) if after > rule.within_seconds => Late::LongAfter,
        // Between two doses, or not long after the last.
        Some(Some(after)) if after >= 0_i64 || first.is_some() => Late::MayBeDue,
        // No time for the last: it was no earlier than the first, so near the first is near enough.
        None if first
            .and_then(|f| began.checked_sub(f))
            .is_some_and(|after| after <= rule.within_seconds) =>
        {
            Late::MayBeDue
        }
        _ => Late::Unknown,
    }
}
