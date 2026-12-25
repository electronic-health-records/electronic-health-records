//! When was somebody last dialysed in full? A session that was cut short or missed is not dialysis.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// How a session went.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    /// It ran as it was ordered.
    Whole,
    /// It was stopped before that.
    CutShort,
    /// It did not take place.
    Missed,
}

/// One session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    /// When it ended, or should have, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// How it went.
    pub outcome: Outcome,
    /// Who recorded it.
    pub by: String,
}

/// The plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    /// The order or document it comes from.
    pub source: String,
    /// The longest time from one whole session to the next, in seconds.
    pub longest_gap_seconds: i64,
}

/// Where somebody stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Standing {
    /// The next whole session should have been by now.
    Overdue {
        /// When it should have been.
        since_unix: i64,
        /// Sessions after the last whole one that do not count.
        not_counted: usize,
    },
    /// There is time.
    InTime {
        /// When the next whole session must be done.
        due_by_unix: i64,
        /// Sessions after the last whole one that do not count.
        not_counted: usize,
    },
    /// Not known. Never read as in time.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// Where somebody stands now. Pure.
#[must_use]
pub fn standing(sessions: &[Session], plan: Option<&Plan>, now: i64) -> Standing {
    let unknown = |reason: &str| Standing::Unknown {
        reason: reason.to_string(),
    };
    let Some(plan) = plan.filter(|p| !says_nothing(&p.source) && p.longest_gap_seconds > 0) else {
        return unknown("there is no usable plan");
    };
    let past = || sessions.iter().filter(|s| s.at_unix <= now);
    let Some(last) = past()
        .filter(|s| s.outcome == Outcome::Whole && !says_nothing(&s.by))
        .map(|s| s.at_unix)
        .max()
    else {
        return unknown("no whole session is recorded");
    };
    let not_counted = past().filter(|s| s.at_unix > last).count();
    match last.checked_add(plan.longest_gap_seconds) {
        None => unknown("the times cannot be worked out"),
        Some(since_unix) if now > since_unix => Standing::Overdue {
            since_unix,
            not_counted,
        },
        Some(due_by_unix) => Standing::InTime {
            due_by_unix,
            not_counted,
        },
    }
}
