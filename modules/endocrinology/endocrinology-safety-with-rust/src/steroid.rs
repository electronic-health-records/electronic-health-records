//! May somebody depend on steroid medicine? Every course in the look-back counts, one that has ended too.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// When a course ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ended {
    /// It goes on.
    No,
    /// Then, seconds since 1970-01-01T00:00:00Z.
    At(i64),
    /// Nobody knows.
    NotKnown,
}

/// One course.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Course {
    /// When it began, seconds since 1970-01-01T00:00:00Z, or absent when nobody knows.
    pub began_unix: Option<i64>,
    /// When it ended.
    pub ended: Ended,
}

/// What is recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Recorded {
    /// Nobody asked.
    NotAsked,
    /// Somebody found that there was none.
    None {
        /// Who.
        by: String,
    },
    /// These.
    These(Vec<Course>),
}

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// How far back to look, in seconds. More than nothing.
    pub look_back_seconds: i64,
    /// This long on the medicine in that time may be enough to depend on it, in seconds. More than nothing.
    pub enough_seconds: i64,
}

/// The answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Depends {
    /// May depend on it.
    May {
        /// The time on it that is known, in seconds.
        for_seconds: i64,
    },
    /// Not by the courses that are recorded.
    NotByThese,
    /// Not known. Never read as no.
    Unknown,
}

/// The part of a course that falls in the look-back, in seconds. Absent when it is not known.
fn taken(course: Course, from: i64, now: i64) -> Option<i64> {
    let end = match course.ended {
        Ended::No => now,
        Ended::At(at) => at.min(now),
        Ended::NotKnown => return None,
    };
    if let (Some(began), Ended::At(at)) = (course.began_unix, course.ended)
        && began > at
    {
        return None;
    }
    if end <= from {
        return Some(0);
    }
    let began = course.began_unix.filter(|b| *b <= end)?;
    end.checked_sub(began.max(from))
}

/// May somebody depend on it? Pure.
#[must_use]
pub fn may_depend(recorded: &Recorded, rule: &Rule, now: i64) -> Depends {
    if says_nothing(&rule.source) || rule.look_back_seconds <= 0_i64 || rule.enough_seconds <= 0_i64
    {
        return Depends::Unknown;
    }
    let list = match recorded {
        Recorded::None { by } if !says_nothing(by) => return Depends::NotByThese,
        Recorded::These(list) if !list.is_empty() => list,
        _ => return Depends::Unknown,
    };
    let Some(from) = now.checked_sub(rule.look_back_seconds) else {
        return Depends::Unknown;
    };
    let parts: Vec<Option<i64>> = list.iter().map(|c| taken(*c, from, now)).collect();
    let total = parts
        .iter()
        .flatten()
        .try_fold(0_i64, |sum, part| sum.checked_add(*part));
    match total {
        Some(for_seconds) if for_seconds >= rule.enough_seconds => Depends::May { for_seconds },
        Some(_) if parts.iter().all(Option::is_some) => Depends::NotByThese,
        _ => Depends::Unknown,
    }
}
