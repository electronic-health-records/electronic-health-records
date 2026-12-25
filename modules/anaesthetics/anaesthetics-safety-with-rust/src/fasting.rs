//! Has somebody gone long enough without food and drink? A kind that nobody asked about is not known, and never fasted.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// A kind of food or drink, and how long somebody must go without it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kind {
    /// Its name, in the caller's words.
    pub name: String,
    /// The least time without it, in seconds. More than nothing.
    pub least_seconds: i64,
}

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// Every kind that has to be asked about.
    pub kinds: Vec<Kind>,
}

/// What somebody said about one kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    /// The kind.
    pub kind: String,
    /// When they last had it, or a time since which they had none, in seconds since 1970-01-01T00:00:00Z. Absent when
    /// nobody knows.
    pub none_since_unix: Option<i64>,
}

/// The result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fasting {
    /// These kinds are too recent.
    TooSoon {
        /// The kinds.
        kinds: Vec<String>,
        /// Until then, or absent when a kind is not known or the time cannot be worked out.
        until_unix: Option<i64>,
    },
    /// The least time has passed for every kind. This does not say that it is safe to go ahead.
    LongEnough,
    /// Not known. Never read as long enough.
    Unknown {
        /// The kinds that are not known, or none when the rule makes no sense.
        kinds: Vec<String>,
    },
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Has the least time passed since each kind of food and drink? Pure.
#[must_use]
pub fn check(answers: &[Answer], rule: &Rule, now: i64) -> Fasting {
    let makes_sense = |k: &Kind| !says_nothing(&k.name) && k.least_seconds > 0_i64;
    if says_nothing(&rule.source) || rule.kinds.is_empty() || !rule.kinds.iter().all(makes_sense) {
        return Fasting::Unknown { kinds: Vec::new() };
    }
    let mut unknown: Vec<String> = answers
        .iter()
        .filter(|a| !rule.kinds.iter().any(|k| norm(&k.name) == norm(&a.kind)))
        .map(|a| a.kind.clone())
        .collect();
    let mut too_soon = Vec::new();
    // Until when, for each kind that is too recent.
    let mut ends = Vec::new();
    for kind in &rule.kinds {
        let times: Vec<Option<i64>> = answers
            .iter()
            .filter(|a| norm(&a.kind) == norm(&kind.name))
            .map(|a| a.none_since_unix.filter(|at| *at <= now))
            .collect();
        if times.is_empty() || times.contains(&None) {
            unknown.push(kind.name.clone());
        }
        if let Some(last) = times.iter().flatten().max() {
            let end = last.checked_add(kind.least_seconds);
            if end.is_none_or(|e| e > now) {
                too_soon.push(kind.name.clone());
                ends.push(end);
            }
        }
    }
    if !too_soon.is_empty() {
        let all: Option<Vec<i64>> = ends.into_iter().collect();
        Fasting::TooSoon {
            kinds: too_soon,
            until_unix: all
                .filter(|_| unknown.is_empty())
                .and_then(|e| e.into_iter().max()),
        }
    } else if unknown.is_empty() {
        Fasting::LongEnough
    } else {
        Fasting::Unknown { kinds: unknown }
    }
}
