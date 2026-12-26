//! Does a value fall when somebody stands up? One reading taken lying down cannot say, and nor can one taken too soon.

use crate::blank::says_nothing;
use crate::decimal_difference::difference;
use serde::{Deserialize, Serialize};

/// One reading.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Taken {
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// The value.
    pub value: f64,
}

/// What happened when they were asked to stand.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Stood {
    /// Nobody asked, or it is not recorded.
    NotRecorded,
    /// They could not.
    CouldNot {
        /// Why.
        reason: String,
    },
    /// They stood up.
    Up {
        /// When.
        at_unix: i64,
        /// The readings taken standing.
        readings: Vec<Taken>,
    },
}

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The least fall that counts. More than nothing.
    pub least_fall: f64,
    /// How long before standing up the reading at rest may have been taken, in seconds.
    pub rest_within_seconds: i64,
    /// How long somebody must have stood before "did not fall" can be said, in seconds.
    pub stand_seconds: i64,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Fall {
    /// It fell.
    Fell {
        /// The greatest fall.
        by: f64,
    },
    /// It did not, for as long as the rule asks.
    DidNot,
    /// They could not stand. Never read as did not fall.
    CouldNotStand,
    /// Not known.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// Compare the readings taken standing with the one at rest. Pure.
#[must_use]
pub fn fall(rest: Option<Taken>, stood: &Stood, rule: &Rule) -> Fall {
    let unknown = |reason: &str| Fall::Unknown {
        reason: reason.to_string(),
    };
    let sensible = rule.least_fall.is_finite()
        && rule.least_fall > 0.0_f64
        && rule.rest_within_seconds > 0
        && rule.stand_seconds > 0;
    if !sensible || says_nothing(&rule.source) {
        return unknown("the rule has no source, or makes no sense");
    }
    let (up, readings) = match stood {
        Stood::NotRecorded => return unknown("nobody recorded that they stood up"),
        Stood::CouldNot { .. } => return Fall::CouldNotStand,
        Stood::Up { at_unix, readings } => (*at_unix, readings),
    };
    let since = |from: i64, to: i64| to.checked_sub(from).filter(|s| *s >= 0);
    let Some(rest) = rest.filter(|r| {
        r.value.is_finite() && since(r.at_unix, up).is_some_and(|s| s <= rule.rest_within_seconds)
    }) else {
        return unknown("there is no reading at rest from just before");
    };
    let mut unusable = false;
    let mut greatest_fall: Option<f64> = None;
    let mut long_enough = false;
    for reading in readings {
        let Some((seconds, change)) =
            since(up, reading.at_unix).zip(difference(rest.value, reading.value, rule.least_fall))
        else {
            unusable = true;
            continue;
        };
        if change.reaches {
            greatest_fall = Some(greatest_fall.map_or(change.by, |old| old.max(change.by)));
        }
        long_enough |= seconds >= rule.stand_seconds;
    }
    match greatest_fall {
        Some(by) => Fall::Fell { by },
        _ if unusable => unknown("a standing reading has an unusable value or time"),
        None if long_enough => Fall::DidNot,
        None if !readings.is_empty() => unknown("they did not stand for long enough to say"),
        None => unknown("no reading was taken standing"),
    }
}
