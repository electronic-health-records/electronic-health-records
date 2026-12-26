//! Can somebody's "yes" and "no" be relied on? After a stroke, a person can say one and mean the other.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The least number of questions of each kind: those whose right answer is yes, and those whose right answer is no. More
    /// than nothing.
    pub least_of_each: u32,
    /// How long the check lasts, in seconds. More than nothing.
    pub lasts_seconds: i64,
}

/// One question whose right answer everybody knows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asked {
    /// The right answer.
    pub right: bool,
    /// What they answered. Absent when they gave no answer that could be read.
    pub answered: Option<bool>,
}

/// The answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reliable {
    /// Every answer was right. This does not say that they can decide something.
    Yes,
    /// At least one was wrong.
    No,
    /// Not known. Never read as reliable.
    Unknown,
}

/// Can their yes and no be relied on now? The check was made at a moment, seconds since 1970-01-01T00:00:00Z. Pure.
#[must_use]
pub fn reliable(asked: &[Asked], at_unix: i64, rule: &Rule, now: i64) -> Reliable {
    let age = now.checked_sub(at_unix);
    if says_nothing(&rule.source)
        || rule.least_of_each == 0_u32
        || rule.lasts_seconds <= 0_i64
        || !age.is_some_and(|a| (0_i64..=rule.lasts_seconds).contains(&a))
    {
        return Reliable::Unknown;
    }
    if asked.iter().any(|q| q.answered == Some(!q.right)) {
        return Reliable::No;
    }
    // Somebody who says yes to everything gets every "yes" question right.
    let enough = |right: bool| {
        let n = asked.iter().filter(|q| q.right == right).count();
        !u32::try_from(n).is_ok_and(|n| n < rule.least_of_each)
    };
    if asked.iter().all(|q| q.answered.is_some()) && enough(true) && enough(false) {
        Reliable::Yes
    } else {
        Reliable::Unknown
    }
}
