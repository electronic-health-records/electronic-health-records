//! May the next treatment of a course be given? Not one too many, not too soon, and not to a plan that has changed.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The course that was prescribed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    /// Who prescribed it.
    pub by: String,
    /// Which version of the plan is in force.
    pub version: String,
    /// How many treatments. More than nothing.
    pub treatments: u32,
    /// The least time between two of them, in seconds.
    pub least_gap_seconds: i64,
}

/// One treatment that was given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Given {
    /// When, seconds since 1970-01-01T00:00:00Z. Absent when nobody knows.
    pub at_unix: Option<i64>,
    /// Whether the whole of it was given. Absent when nobody knows.
    pub whole: Option<bool>,
}

/// The treatments that were given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum So {
    /// Nobody looked.
    NotAsked,
    /// Somebody found that there was none.
    None {
        /// Who.
        by: String,
    },
    /// These.
    These(Vec<Given>),
}

/// The answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Next {
    /// Every treatment that was prescribed has been given. Give no more.
    Complete,
    /// The plan that is about to be used is not the one in force.
    AnotherPlan,
    /// One was broken off. Somebody has to say what is to be made up.
    BrokenOff,
    /// The last one was too short a time ago.
    TooSoon {
        /// Until then, seconds since 1970-01-01T00:00:00Z.
        until_unix: i64,
    },
    /// Nothing here is against giving it.
    Number(u32),
    /// Not known. Never read as may be given.
    Unknown,
}

/// May the next be given now? Pure.
#[must_use]
pub fn next(so: &So, loaded_version: &str, plan: &Plan, now: i64) -> Next {
    if says_nothing(&plan.by)
        || says_nothing(&plan.version)
        || plan.treatments == 0_u32
        || plan.least_gap_seconds < 0_i64
    {
        return Next::Unknown;
    }
    let given: &[Given] = match so {
        So::NotAsked => return Next::Unknown,
        So::None { by } if says_nothing(by) => return Next::Unknown,
        So::None { .. } => &[],
        So::These(list) if list.is_empty() => return Next::Unknown,
        So::These(list) => list,
    };
    // More than can be counted is more than was prescribed.
    let count = u32::try_from(given.len()).unwrap_or(u32::MAX);
    let broken_off = given.iter().any(|g| g.whole == Some(false));
    if count >= plan.treatments {
        // No more is numbered either way; a treatment cut short is still said.
        return if broken_off {
            Next::BrokenOff
        } else {
            Next::Complete
        };
    }
    if says_nothing(loaded_version) {
        return Next::Unknown;
    }
    if loaded_version.trim() != plan.version.trim() {
        return Next::AnotherPlan;
    }
    if broken_off {
        return Next::BrokenOff;
    }
    let last = given.iter().filter_map(|g| g.at_unix).max();
    match last.map(|at| at.checked_add(plan.least_gap_seconds)) {
        Some(None) => return Next::Unknown,
        Some(Some(until_unix)) if until_unix > now => return Next::TooSoon { until_unix },
        _ => {}
    }
    if given
        .iter()
        .any(|g| g.whole.is_none() || g.at_unix.is_none())
    {
        return Next::Unknown;
    }
    count.checked_add(1_u32).map_or(Next::Unknown, Next::Number)
}
