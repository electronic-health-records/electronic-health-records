//! When is the next screening test due? From the newest test that could be read, by intervals the caller supplies.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What came of a test.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Outcome {
    /// Nothing yet.
    Waiting,
    /// The sample could not be read.
    CouldNotRead,
    /// A result, in the caller's words.
    Result(String),
}

/// A test.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Test {
    /// When the sample was taken, seconds since 1970-01-01T00:00:00Z.
    pub taken_unix: i64,
    /// What came of it.
    pub outcome: Outcome,
}

/// Recall was stopped.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stopped {
    /// Why.
    pub reason: String,
    /// Who stopped it.
    pub by: String,
}

/// Where somebody stands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Recall {
    /// The next test is due then.
    DueAt {
        /// When, seconds since 1970-01-01T00:00:00Z.
        at_unix: i64,
        /// True when that is past.
        overdue: bool,
    },
    /// The newest sample could not be read: another is needed now.
    Repeat,
    /// The newest test has no result yet. Somebody must follow it up.
    Waiting,
    /// A person must decide.
    NeedsAPerson {
        /// Why.
        reason: String,
    },
    /// No test is on record. Not the same as up to date.
    NoTest,
    /// Recall was stopped, for a reason and by somebody.
    Stopped,
}

/// Where somebody stands now. The intervals are in seconds, by result. Pure.
#[must_use]
pub fn recall(
    tests: &[Test],
    stopped: Option<&Stopped>,
    intervals: &BTreeMap<String, i64>,
    now: i64,
) -> Recall {
    let person = |reason: &str| Recall::NeedsAPerson {
        reason: reason.to_string(),
    };
    if let Some(s) = stopped {
        return if s.reason.trim().is_empty() || says_nothing(&s.by) {
            person("recall was stopped with no reason, or by nobody")
        } else {
            Recall::Stopped
        };
    }
    let Some(newest) = tests.iter().max_by_key(|t| t.taken_unix) else {
        return Recall::NoTest;
    };
    if newest.taken_unix > now {
        return person("a test is dated after now");
    }
    if tests
        .iter()
        .any(|t| t.taken_unix == newest.taken_unix && t.outcome != newest.outcome)
    {
        return person("two tests of one time do not agree");
    }
    let result = match &newest.outcome {
        Outcome::Waiting => return Recall::Waiting,
        Outcome::CouldNotRead => return Recall::Repeat,
        Outcome::Result(result) => result,
    };
    let due = intervals
        .get(result)
        .filter(|s| **s > 0)
        .and_then(|s| newest.taken_unix.checked_add(*s));
    match due {
        Some(at_unix) => Recall::DueAt {
            at_unix,
            overdue: now > at_unix,
        },
        None => person("no usable interval is given for this result"),
    }
}
