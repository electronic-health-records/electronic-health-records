//! May a splint stay on? A mark on the skin, or too long since anybody looked, says no.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The caller's rule for one splint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// Who prescribed it, or the document it comes from.
    pub source: String,
    /// The longest time that it may be worn at once, in seconds. More than nothing.
    pub longest_seconds: i64,
    /// The longest time between two looks at the skin, in seconds. More than nothing.
    pub look_every_seconds: i64,
}

/// One look at the skin under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// Whether there was a mark, a sore, numbness or swelling. Absent when nobody wrote it.
    pub mark: Option<bool>,
}

/// Where the splint is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Worn {
    /// Nobody knows.
    NotKnown,
    /// It is off.
    Off,
    /// It is on.
    On {
        /// Since when, seconds since 1970-01-01T00:00:00Z.
        since_unix: i64,
        /// The looks at the skin since then.
        looks: Vec<Look>,
    },
}

/// The answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Splint {
    /// It is off.
    NotOn,
    /// Take it off: somebody saw a mark since it was put on.
    OffForTheSkin,
    /// Take it off: it has been on as long as it may be.
    OffForTheTime,
    /// Look at the skin now.
    LookNow,
    /// It may stay on.
    MayStay {
        /// Until the next look or the end of its time, whichever comes first, seconds since 1970-01-01T00:00:00Z.
        until_unix: i64,
    },
    /// Not known. Never read as may stay.
    Unknown,
}

/// May it stay on? Pure.
#[must_use]
pub fn splint(worn: &Worn, rule: &Rule, now: i64) -> Splint {
    let (since, looks) = match worn {
        Worn::NotKnown => return Splint::Unknown,
        Worn::Off => return Splint::NotOn,
        Worn::On { since_unix, looks } => (*since_unix, looks),
    };
    let here = || {
        looks
            .iter()
            .filter(|l| l.at_unix >= since && l.at_unix <= now)
    };
    // Whatever the rule says, and whatever a later look says.
    if here().any(|l| l.mark == Some(true)) {
        return Splint::OffForTheSkin;
    }
    if says_nothing(&rule.source)
        || rule.longest_seconds <= 0_i64
        || rule.look_every_seconds <= 0_i64
        || since > now
    {
        return Splint::Unknown;
    }
    let last = here()
        .filter(|l| l.mark == Some(false))
        .map(|l| l.at_unix)
        .max()
        .unwrap_or(since);
    let ends = since.checked_add(rule.longest_seconds);
    let look = last.checked_add(rule.look_every_seconds);
    match (ends, look) {
        (Some(ends), _) if ends <= now => Splint::OffForTheTime,
        (Some(_), Some(look)) if look <= now => Splint::LookNow,
        (Some(ends), Some(look)) => Splint::MayStay {
            until_unix: ends.min(look),
        },
        _ => Splint::Unknown,
    }
}
