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

/// The shortest round-trip decimal as a signed coefficient times a power of ten.
/// A finite f64 needs at most 17 significant digits, including for subnormal values.
fn decimal(value: f64) -> Option<(i128, i32)> {
    let text = format!("{value:e}");
    let (digits, exponent) = text.split_once('e')?;
    let places = digits.split_once('.').map_or(0, |(_, tail)| tail.len());
    let power = exponent
        .parse::<i32>()
        .ok()?
        .checked_sub(i32::try_from(places).ok()?)?;
    Some((digits.replace('.', "").parse().ok()?, power))
}

/// Compare positive decimals. Only the side with the larger power is scaled up.
/// If that overflows it necessarily exceeds the other side (at most 34 digits).
fn reaches(latest: (i128, i32), usual: (i128, i32), times: f64) -> Option<bool> {
    let (factor, power) = decimal(times)?;
    let target = usual.0.checked_mul(factor)?;
    let target_power = usual.1.checked_add(power)?;
    let (value, value_power) = latest;
    let shift = value_power.abs_diff(target_power);
    let scale = |n: i128| n.checked_mul(10_i128.checked_pow(shift)?);
    Some(if value_power >= target_power {
        scale(value).is_none_or(|n| n >= target)
    } else {
        scale(target).is_some_and(|n| value >= n)
    })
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
    classify(usual, latest.value, &rule.stages)
        .unwrap_or_else(|| unknown("the stage cannot be compared at the required precision"))
}

/// No answer on a conversion failure, even if a lower stage could be checked.
fn classify(usual: f64, latest: f64, stages: &[Stage]) -> Option<Rise> {
    let current = decimal(latest)?;
    let baseline = decimal(usual)?;
    for stage in stages.iter().rev() {
        if reaches(current, baseline, stage.times_usual)? {
            return Some(Rise::Reached {
                stage: stage.name.trim().to_string(),
                usual,
                latest,
            });
        }
    }
    Some(Rise::NotReached { usual, latest })
}
