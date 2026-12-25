//! Has a marker of kidney function risen from what is usual for this patient? A result inside the laboratory's range can be
//! twice the patient's own.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// One result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    /// When the sample was taken, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// The value. More than nothing.
    pub value: f64,
    /// Its unit.
    pub unit: String,
}

/// A stage of the caller's rule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stage {
    /// Its name.
    pub name: String,
    /// It is reached at this many times the usual value. More than 1.
    pub times_usual: f64,
}

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The unit of every result.
    pub unit: String,
    /// How long before the latest result the usual value is looked for, in seconds.
    pub look_back_seconds: i64,
    /// How old the latest result may be, in seconds.
    pub latest_within_seconds: i64,
    /// The stages, the lowest first.
    pub stages: Vec<Stage>,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Rise {
    /// This stage is reached, and none above it.
    Reached {
        /// The stage.
        stage: String,
        /// The usual value it was compared with.
        usual: f64,
        /// The latest value.
        latest: f64,
    },
    /// No stage is reached. The usual value may itself have been raised.
    NotReached {
        /// The usual value it was compared with.
        usual: f64,
        /// The latest value.
        latest: f64,
    },
    /// Not known. Never read as no rise.
    Unknown {
        /// Why.
        reason: String,
    },
}

fn usable(rule: &Rule) -> bool {
    let rising = rule
        .stages
        .iter()
        .zip(rule.stages.iter().skip(1))
        .all(|(a, b)| a.times_usual < b.times_usual);
    let whole = rule
        .stages
        .iter()
        .all(|s| !says_nothing(&s.name) && s.times_usual.is_finite() && s.times_usual > 1.0_f64);
    !says_nothing(&rule.source)
        && !says_nothing(&rule.unit)
        && rule.latest_within_seconds > 0
        && !rule.stages.is_empty()
        && rising
        && whole
}

/// Compare the latest result with the lowest of the patient's own before it. Pure.
#[must_use]
pub fn rise(readings: &[Reading], rule: &Rule, now: i64) -> Rise {
    let unknown = |reason: &str| Rise::Unknown {
        reason: reason.to_string(),
    };
    if !usable(rule) {
        return unknown("the rule has no source, or makes no sense");
    }
    let good = |r: &Reading| {
        r.value.is_finite()
            && r.value > 0.0_f64
            && r.at_unix <= now
            && r.unit.trim() == rule.unit.trim()
    };
    if !readings.iter().all(good) {
        return unknown("a result has another unit, no usable value or a time after now");
    }
    // Of two results of one moment the higher counts: it is the one that could be missed.
    let Some(latest) = readings
        .iter()
        .max_by(|a, b| a.at_unix.cmp(&b.at_unix).then(a.value.total_cmp(&b.value)))
    else {
        return unknown("there is no result");
    };
    let within = |from: i64, to: i64, most: i64| to.checked_sub(from).is_some_and(|s| s <= most);
    if !within(latest.at_unix, now, rule.latest_within_seconds) {
        return unknown("the latest result is too old to say anything of now");
    }
    let Some(usual) = readings
        .iter()
        .filter(|r| {
            r.at_unix < latest.at_unix && within(r.at_unix, latest.at_unix, rule.look_back_seconds)
        })
        .map(|r| r.value)
        .min_by(f64::total_cmp)
    else {
        return unknown("there is no earlier result of this patient to compare with");
    };
    let latest = latest.value;
    match rule
        .stages
        .iter()
        .rev()
        .find(|s| latest >= usual * s.times_usual)
    {
        Some(stage) => Rise::Reached {
            stage: stage.name.trim().to_string(),
            usual,
            latest,
        },
        None => Rise::NotReached { usual, latest },
    }
}
