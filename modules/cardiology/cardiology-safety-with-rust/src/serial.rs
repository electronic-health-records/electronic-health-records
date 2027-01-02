//! Did a blood test change between two samples? "Steady" is told only when it can be known.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// A result.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Value {
    /// This much.
    Is(f64),
    /// Less than the method can measure, which is this much.
    Below(f64),
    /// No result yet.
    NotBack,
}

/// One sample.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sample {
    /// The test.
    pub test: String,
    /// The unit.
    pub unit: String,
    /// The method that measured it.
    pub method: String,
    /// When it was taken, seconds since 1970-01-01T00:00:00Z.
    pub taken_unix: i64,
    /// The result.
    pub value: Value,
}

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The least change that counts, up or down, in the unit of the samples. More than nothing.
    pub least_change: f64,
    /// The least time between the samples, in seconds. More than nothing.
    pub apart_seconds: i64,
    /// The least time from the start of the pain to the later sample, in seconds.
    pub after_start_seconds: i64,
}

/// The answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Serial {
    /// It went up by at least the least change.
    Rose,
    /// It went down by at least the least change.
    Fell,
    /// It changed by less, and the samples were taken late enough to say so.
    Steady,
    /// Not known. Never read as steady.
    Unknown(Why),
}

/// Why it is not known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Why {
    /// The rule has no source, or makes no sense.
    Rule,
    /// The samples are not of one test, in one unit, by one method.
    NotAlike,
    /// They were not taken in this order, far enough apart.
    TooClose,
    /// A result is not back, cannot be right or cannot be compared at the required precision.
    NoResult,
    /// A result is too low to measure, so the change may count or not.
    TooLowToTell,
    /// It was steady, but the start of the pain is not known.
    StartNotKnown,
    /// It was steady, but the later sample was taken too soon.
    TooEarly,
}

fn same(a: &str, b: &str) -> bool {
    !says_nothing(a) && a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// The least and the most that a result may be.
fn range(value: Value) -> Option<(f64, f64)> {
    let (low, high) = match value {
        Value::Is(x) => (x, x),
        Value::Below(x) => (0.0_f64, x),
        Value::NotBack => return None,
    };
    (low >= 0.0_f64 && high.is_finite()).then_some((low, high))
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

/// Put all inputs in the same decimal units before subtracting. Zero fits any scale.
fn common_units<const N: usize>(values: [f64; N]) -> Option<([i128; N], i32)> {
    let parts = values.map(decimal);
    let power = parts
        .iter()
        .flatten()
        .filter(|(n, _)| *n != 0)
        .map(|(_, p)| *p)
        .min()
        .unwrap_or(0_i32);
    let mut result = [0_i128; N];
    for (slot, part) in result.iter_mut().zip(parts) {
        let (n, p) = part?;
        if n != 0 {
            *slot = n.checked_mul(10_i128.checked_pow(p.abs_diff(power))?)?;
        }
    }
    Some((result, power))
}

/// Compare two samples. The start of the pain is absent when nobody knows it. Pure.
#[must_use]
pub fn compare(first: &Sample, second: &Sample, start_unix: Option<i64>, rule: &Rule) -> Serial {
    let least = rule.least_change;
    let usable = least.is_finite()
        && least > 0.0_f64
        && rule.apart_seconds > 0_i64
        && rule.after_start_seconds >= 0_i64;
    if says_nothing(&rule.source) || !usable {
        return Serial::Unknown(Why::Rule);
    }
    if !same(&first.test, &second.test)
        || !same(&first.unit, &second.unit)
        || !same(&first.method, &second.method)
    {
        return Serial::Unknown(Why::NotAlike);
    }
    let long_enough = |from: i64, to: i64, least: i64| {
        to.checked_sub(from).is_some_and(|between| between >= least)
    };
    if !long_enough(first.taken_unix, second.taken_unix, rule.apart_seconds) {
        return Serial::Unknown(Why::TooClose);
    }
    let (Some((low1, high1)), Some((low2, high2))) = (range(first.value), range(second.value))
    else {
        return Serial::Unknown(Why::NoResult);
    };
    let Some(([low1, high1, low2, high2, least], _)) =
        common_units([low1, high1, low2, high2, least])
    else {
        return Serial::Unknown(Why::NoResult);
    };
    // All bounds are non-negative, so a signed difference always fits.
    let changed = |a: i128, b| a.checked_sub(b).is_some_and(|d| d >= least);
    if changed(low2, high1) {
        return Serial::Rose;
    }
    if changed(low1, high2) {
        return Serial::Fell;
    }
    if changed(high2, low1) || changed(high1, low2) {
        return Serial::Unknown(Why::TooLowToTell);
    }
    match start_unix {
        None => Serial::Unknown(Why::StartNotKnown),
        Some(start) if long_enough(start, second.taken_unix, rule.after_start_seconds) => {
            Serial::Steady
        }
        Some(_) => Serial::Unknown(Why::TooEarly),
    }
}
