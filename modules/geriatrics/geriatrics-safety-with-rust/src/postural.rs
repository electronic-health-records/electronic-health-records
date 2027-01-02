//! Does blood pressure fall when somebody stands up? Somebody who could not stand is not known, and never "no fall".

use crate::blank::says_nothing;
use crate::decimal_difference::difference;
use serde::{Deserialize, Serialize};

/// A blood pressure.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    /// The upper figure, in mmHg.
    pub systolic: f64,
    /// The lower figure, in mmHg.
    pub diastolic: f64,
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
}

/// What happened when somebody was asked to stand.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Stood {
    /// Nobody asked them to.
    NotTried,
    /// They could not.
    CouldNot {
        /// Why.
        reason: String,
    },
    /// They stood up.
    At {
        /// When, seconds since 1970-01-01T00:00:00Z.
        up_unix: i64,
        /// The readings while they stood.
        readings: Vec<Reading>,
    },
}

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The least fall of the upper figure that counts, in mmHg. More than nothing.
    pub systolic_fall: f64,
    /// The least fall of the lower figure that counts, in mmHg. More than nothing.
    pub diastolic_fall: f64,
    /// The longest time from the reading lying down to standing up, in seconds.
    pub lying_within_seconds: i64,
    /// The least time of standing before no fall can be said, in seconds.
    pub stand_seconds: i64,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Postural {
    /// It falls. This is the first reading that shows it.
    Falls {
        /// By how much the upper figure fell. Less than nothing when it rose.
        systolic_by: f64,
        /// By how much the lower figure fell. Less than nothing when it rose.
        diastolic_by: f64,
    },
    /// No reading shows a fall, and somebody stood long enough.
    NoFallSeen,
    /// Not known. Never read as no fall.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// Can a reading be right?
fn can_be(r: &Reading) -> bool {
    r.systolic.is_finite() && r.diastolic > 0.0_f64 && r.systolic > r.diastolic
}

/// Does the pressure fall on standing? Pure.
#[must_use]
pub fn check(lying: Option<&Reading>, stood: &Stood, rule: &Rule, now: i64) -> Postural {
    let unknown = |reason: &str| Postural::Unknown {
        reason: reason.to_string(),
    };
    let counts = |fall: f64| fall.is_finite() && fall > 0.0_f64;
    if says_nothing(&rule.source)
        || !counts(rule.systolic_fall)
        || !counts(rule.diastolic_fall)
        || rule.lying_within_seconds < 0_i64
        || rule.stand_seconds < 0_i64
    {
        return unknown("the rule has no source, or makes no sense");
    }
    let (up, readings) = match stood {
        Stood::NotTried => return unknown("nobody asked them to stand"),
        Stood::CouldNot { .. } => return unknown("they could not stand"),
        Stood::At { up_unix, readings } => (*up_unix, readings),
    };
    let Some(lying) = lying.filter(|r| can_be(r)) else {
        return unknown("there is no usable reading lying down");
    };
    let lay = up.checked_sub(lying.at_unix);
    if !lay.is_some_and(|s| (0_i64..=rule.lying_within_seconds).contains(&s)) {
        return unknown("the reading lying down was not taken shortly before standing");
    }
    let while_standing = |r: &Reading| can_be(r) && r.at_unix >= up && r.at_unix <= now;
    let mut unusable = false;
    let mut in_time: Vec<&Reading> = readings.iter().collect();
    in_time.sort_by_key(|r| r.at_unix);
    for reading in in_time {
        let changes = || {
            let upper = difference(lying.systolic, reading.systolic, rule.systolic_fall)?;
            let lower = difference(lying.diastolic, reading.diastolic, rule.diastolic_fall)?;
            Some((upper, lower))
        };
        let Some((upper, lower)) = while_standing(reading).then(changes).flatten() else {
            unusable = true;
            continue;
        };
        if upper.reaches || lower.reaches {
            return Postural::Falls {
                systolic_by: upper.by,
                diastolic_by: lower.by,
            };
        }
    }
    if unusable {
        return unknown("a standing reading, or its time, cannot be right");
    }
    let long_enough = |r: &Reading| {
        r.at_unix
            .checked_sub(up)
            .is_some_and(|s| s >= rule.stand_seconds)
    };
    if readings.iter().any(long_enough) {
        Postural::NoFallSeen
    } else {
        unknown("no reading was taken after standing long enough")
    }
}
