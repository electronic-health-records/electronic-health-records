//! May a feeding tube be used? Only after a check made since it was put in and since it last moved.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// Where a check found the end of the tube.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum End {
    /// Where it should be.
    InPlace,
    /// Somewhere else.
    Elsewhere,
    /// The check did not tell.
    NotClear,
}

/// One check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// By whom.
    pub by: String,
    /// In which way, in the caller's words.
    pub way: String,
    /// What it found.
    pub end: End,
}

/// A tube.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tube {
    /// When it was put in.
    pub put_in_unix: i64,
    /// Each time it moved or may have moved. Absent for a time that nobody knows.
    pub moved: Vec<Option<i64>>,
    /// Its checks.
    pub checks: Vec<Check>,
}

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The ways of checking that are accepted.
    pub ways: Vec<String>,
    /// How long a check lasts, in seconds.
    pub lasts_seconds: i64,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Use {
    /// Its latest check allows it.
    Checked,
    /// The latest check found it elsewhere. Do not use it.
    No,
    /// Do not use it before a new check.
    CheckFirst {
        /// Why.
        reason: String,
    },
}

fn same(a: &str, b: &str) -> bool {
    !says_nothing(a) && a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// May the tube be used now? Pure.
#[must_use]
pub fn may_use(tube: &Tube, rule: &Rule, now: i64) -> Use {
    let first = |reason: &str| Use::CheckFirst {
        reason: reason.to_string(),
    };
    let after_now = tube.checks.iter().any(|c| c.at_unix > now);
    let since = || {
        tube.checks
            .iter()
            .filter(|c| c.at_unix >= tube.put_in_unix && c.at_unix <= now)
    };
    let last = since().map(|c| c.at_unix).max();
    if since().any(|c| Some(c.at_unix) == last && c.end == End::Elsewhere) {
        return Use::No;
    }
    if after_now {
        return first("a check is dated after now");
    }
    let Some(last) = last else {
        return first("nobody checked it since it was put in");
    };
    if says_nothing(&rule.source) {
        return first("the rule has no source");
    }
    let counts = |c: &Check| {
        c.end == End::InPlace
            && !says_nothing(&c.by)
            && rule.ways.iter().any(|way| same(way, &c.way))
    };
    if !since().filter(|c| c.at_unix == last).all(counts) {
        return first("its latest check did not tell, or does not count");
    }
    if tube.moved.iter().any(|at| at.is_none_or(|at| at >= last)) {
        return first("it moved, or may have moved, since its latest check");
    }
    if now
        .checked_sub(last)
        .is_none_or(|age| age > rule.lasts_seconds)
    {
        return first("its latest check is too old");
    }
    Use::Checked
}
