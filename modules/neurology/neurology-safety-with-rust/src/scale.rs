//! An examination scale with parts, such as a coma scale. The scale is the caller's.
//!
//! A part that could not be tested is not a number. With one there is no total: neither the worst score nor the best is true.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One part of a scale.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Part {
    /// Its key.
    pub key: String,
    /// The lowest score.
    pub lowest: u32,
    /// The highest score.
    pub highest: u32,
}

/// What was found in one part.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Found {
    /// A score.
    Score(u32),
    /// It could not be tested.
    CouldNotTest {
        /// Why.
        reason: String,
    },
}

/// The total, or why there is none.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Total {
    /// Each part was scored.
    Is(u32),
    /// There is none.
    None {
        /// Parts that could not be tested, for a reason that is given.
        could_not_test: Vec<String>,
        /// Parts with no usable finding.
        missing: Vec<String>,
    },
}

/// The change between two examinations.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Change {
    /// Parts that got worse.
    pub worse: Vec<String>,
    /// Parts that got better.
    pub better: Vec<String>,
    /// Parts that were not scored both times. Never read as unchanged.
    pub not_compared: Vec<String>,
}

/// Whether the scale lists this part's key more than once, so that no finding can be said to be for one of them.
fn twice(scale: &[Part], part: &Part) -> bool {
    scale.iter().filter(|p| p.key == part.key).count() > 1
}

fn scored(part: &Part, found: &BTreeMap<String, Found>) -> Option<u32> {
    match found.get(&part.key) {
        Some(Found::Score(score)) if (part.lowest..=part.highest).contains(score) => Some(*score),
        _ => None,
    }
}

/// The total. Pure.
#[must_use]
pub fn total(scale: &[Part], found: &BTreeMap<String, Found>) -> Total {
    let mut could_not_test = Vec::new();
    let mut missing = Vec::new();
    let mut sum = Some(0_u32);
    for part in scale {
        if twice(scale, part) {
            if !missing.contains(&part.key) {
                missing.push(part.key.clone());
            }
        } else if let Some(score) = scored(part, found) {
            sum = sum.and_then(|s| s.checked_add(score));
        } else if matches!(found.get(&part.key), Some(Found::CouldNotTest { reason }) if !reason.trim().is_empty())
        {
            could_not_test.push(part.key.clone());
        } else {
            missing.push(part.key.clone());
        }
    }
    match sum {
        Some(sum) if !scale.is_empty() && could_not_test.is_empty() && missing.is_empty() => {
            Total::Is(sum)
        }
        _ => Total::None {
            could_not_test,
            missing,
        },
    }
}

/// The change, part by part. Pure.
#[must_use]
pub fn change(
    scale: &[Part],
    higher_is_worse: bool,
    before: &BTreeMap<String, Found>,
    now: &BTreeMap<String, Found>,
) -> Change {
    let mut out = Change::default();
    for part in scale {
        if twice(scale, part) {
            if !out.not_compared.contains(&part.key) {
                out.not_compared.push(part.key.clone());
            }
            continue;
        }
        match (scored(part, before), scored(part, now)) {
            (Some(a), Some(b)) if a == b => {}
            (Some(a), Some(b)) if (b > a) == higher_is_worse => out.worse.push(part.key.clone()),
            (Some(_), Some(_)) => out.better.push(part.key.clone()),
            _ => out.not_compared.push(part.key.clone()),
        }
    }
    out
}
