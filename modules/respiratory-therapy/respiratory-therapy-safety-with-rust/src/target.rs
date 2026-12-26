//! Is the oxygen in somebody's blood in the range that was prescribed for them? Too much oxygen harms some people too.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The range prescribed for this person.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Target {
    /// Who prescribed it.
    pub by: String,
    /// The lowest saturation that is right for them, in percent.
    pub low: f64,
    /// The highest one while they are given oxygen, in percent.
    pub high: f64,
}

/// What they were breathing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Breathing {
    /// Nobody wrote it.
    NotKnown,
    /// Air only.
    Air,
    /// Added oxygen.
    Oxygen,
}

/// A saturation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    /// In percent.
    pub percent: f64,
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// What they were breathing.
    pub breathing: Breathing,
}

/// The answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Saturation {
    /// Lower than the range.
    Below,
    /// In it.
    Within,
    /// Higher than the range while they are given oxygen.
    AboveOnOxygen,
    /// Higher than the range on air: nobody is giving them too much.
    AboveOnAir,
    /// Not known. Never read as within.
    Unknown,
}

/// Is it in the range? A reading lasts no longer than the caller says. Pure.
#[must_use]
pub fn saturation(
    reading: Option<&Reading>,
    target: Option<&Target>,
    lasts_seconds: i64,
    now: i64,
) -> Saturation {
    let percent = |p: f64| p > 0.0_f64 && p <= 100.0_f64;
    let fresh = |r: &&Reading| {
        percent(r.percent)
            && now
                .checked_sub(r.at_unix)
                .is_some_and(|age| (0_i64..=lasts_seconds).contains(&age))
    };
    let sensible =
        |t: &&Target| !says_nothing(&t.by) && percent(t.low) && percent(t.high) && t.low <= t.high;
    let (Some(reading), Some(target)) = (reading.filter(fresh), target.filter(sensible)) else {
        return Saturation::Unknown;
    };
    if reading.percent < target.low {
        Saturation::Below
    } else if reading.percent <= target.high {
        Saturation::Within
    } else {
        match reading.breathing {
            Breathing::Oxygen => Saturation::AboveOnOxygen,
            Breathing::Air => Saturation::AboveOnAir,
            Breathing::NotKnown => Saturation::Unknown,
        }
    }
}
