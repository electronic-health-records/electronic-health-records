//! Are the blood tests before the next supply in order? The latest test counts, not the latest good one.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// A test that the caller's rule asks for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asked {
    /// Its name.
    pub name: String,
    /// It may be this old, in seconds.
    pub within_seconds: i64,
}

/// The caller's rule for one medicine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The tests.
    pub tests: Vec<Asked>,
}

/// What became of a test.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    /// No result yet.
    NotBack,
    /// There is a result, and nobody looked at it.
    NotLookedAt,
    /// Somebody looked at it.
    LookedAt {
        /// Who.
        by: String,
        /// Did they say that it is acceptable for this medicine?
        acceptable: bool,
    },
}

/// A test that was taken.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Test {
    /// Its name.
    pub name: String,
    /// When it was taken, seconds since 1970-01-01T00:00:00Z.
    pub taken_unix: i64,
    /// What became of it.
    pub outcome: Outcome,
}

/// A problem with a test, the worst one first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Problem {
    /// Somebody said that it is not acceptable.
    NotAcceptable,
    /// Nobody who is named looked at it.
    NotLookedAt,
    /// Its result is not back.
    NotBack,
    /// It is too old.
    TooOld,
    /// A matching test is dated after now.
    Future,
    /// None is recorded.
    None,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tests {
    /// Every test that the rule asks for is recent, and a named person said that it is acceptable.
    InOrder,
    /// They are not in order.
    Problems {
        /// The name of each test, and what is wrong with it.
        list: Vec<(String, Problem)>,
    },
    /// The rule has no source, asks for nothing, or makes no sense. Never read as in order.
    Unknown,
}

fn same(a: &str, b: &str) -> bool {
    !says_nothing(a) && a.trim().to_lowercase() == b.trim().to_lowercase()
}

fn problem(asked: &Asked, tests: &[Test], now: i64) -> Option<Problem> {
    let mut future = None;
    let mut latest = None;
    for test in tests.iter().filter(|t| same(&t.name, &asked.name)) {
        if test.taken_unix > now {
            future = Some(Problem::Future);
        } else {
            latest = latest.max(Some(test.taken_unix));
        }
    }
    let Some(last) = latest else {
        return future.or(Some(Problem::None));
    };
    let outcome = tests
        .iter()
        .filter(|t| t.taken_unix == last && same(&t.name, &asked.name))
        .filter_map(|t| match &t.outcome {
            Outcome::NotBack => Some(Problem::NotBack),
            Outcome::LookedAt { acceptable, .. } if !acceptable => Some(Problem::NotAcceptable),
            Outcome::LookedAt { by, .. } if !says_nothing(by) => None,
            _ => Some(Problem::NotLookedAt),
        })
        .min();
    let too_old = now
        .checked_sub(last)
        .is_none_or(|old| old > asked.within_seconds);
    outcome.or(too_old.then_some(Problem::TooOld)).or(future)
}

/// Are the tests in order? Pure.
#[must_use]
pub fn check(tests: &[Test], rule: &Rule, now: i64) -> Tests {
    let nameless = rule.tests.iter().any(|a| says_nothing(&a.name));
    if says_nothing(&rule.source) || rule.tests.is_empty() || nameless {
        return Tests::Unknown;
    }
    let list: Vec<(String, Problem)> = rule
        .tests
        .iter()
        .filter_map(|a| problem(a, tests, now).map(|p| (a.name.clone(), p)))
        .collect();
    if list.is_empty() {
        Tests::InOrder
    } else {
        Tests::Problems { list }
    }
}
