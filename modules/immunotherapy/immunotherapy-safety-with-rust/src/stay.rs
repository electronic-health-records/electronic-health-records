//! May somebody leave after an injection that can set off a severe reaction? Only after the whole wait, and when somebody has looked.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The least time that they have to be watched, in seconds. More than nothing.
    pub least_seconds: i64,
}

/// One look at them after the injection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    /// Who looked.
    pub by: String,
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// Whether there was any reaction. Absent when nobody wrote it.
    pub reaction: Option<bool>,
}

/// The answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stay {
    /// There was a reaction. Somebody has to say when they may leave: the time alone does not.
    Reaction,
    /// The wait is not over.
    Wait {
        /// Until then, seconds since 1970-01-01T00:00:00Z.
        until_unix: i64,
    },
    /// The wait is over and nobody has looked since. Look first.
    LookFirst,
    /// The wait is over, and somebody looked after it and saw no reaction.
    MayLeave,
    /// Not known. Never read as may leave.
    Unknown,
}

/// May they leave now? The last injection today was at a moment, seconds since 1970-01-01T00:00:00Z. Pure.
#[must_use]
pub fn stay(given_unix: Option<i64>, looks: &[Look], rule: &Rule, now: i64) -> Stay {
    let Some(given) = given_unix.filter(|at| *at <= now) else {
        return Stay::Unknown;
    };
    // A reaction stamped later than now is a clock that runs ahead, and no less a reaction.
    if looks
        .iter()
        .any(|l| l.at_unix >= given && l.reaction == Some(true))
    {
        return Stay::Reaction;
    }
    let since = || {
        looks
            .iter()
            .filter(|l| l.at_unix >= given && l.at_unix <= now)
    };
    if says_nothing(&rule.source) || rule.least_seconds <= 0_i64 {
        return Stay::Unknown;
    }
    let Some(until_unix) = given.checked_add(rule.least_seconds) else {
        return Stay::Unknown;
    };
    if now < until_unix {
        Stay::Wait { until_unix }
    } else if since()
        .any(|l| l.at_unix >= until_unix && l.reaction == Some(false) && !says_nothing(&l.by))
    {
        Stay::MayLeave
    } else {
        Stay::LookFirst
    }
}
