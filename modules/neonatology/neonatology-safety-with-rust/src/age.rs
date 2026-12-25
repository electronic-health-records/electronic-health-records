//! How old is a baby born early? An age is corrected only when the length of the pregnancy is known.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// A pregnancy shorter than this counts as short, in days.
    pub short_below_days: u32,
    /// The full term that an age is corrected to, in days. Not less than the one above.
    pub full_term_days: u32,
    /// The least length that can be, in days.
    pub least_days: u32,
    /// The greatest length that can be, in days.
    pub greatest_days: u32,
    /// The age since birth from which nothing is corrected any more, in days.
    pub correct_until_days: u32,
}

/// The answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Age {
    /// The age as if the baby had been born at full term.
    Corrected {
        /// In days. Less than nothing before the day of full term.
        days: i64,
    },
    /// The age since birth, which needs no correction.
    SinceBirth {
        /// In days.
        days: u32,
    },
    /// Not known. Never read as full term.
    Unknown,
}

/// How old is the baby? The length of the pregnancy is absent when nobody knows it. Pure.
#[must_use]
pub fn age(pregnancy_days: Option<u32>, since_birth_days: u32, rule: &Rule) -> Age {
    let usable = !says_nothing(&rule.source) && rule.short_below_days <= rule.full_term_days;
    if !usable {
        return Age::Unknown;
    }
    let days = since_birth_days;
    if days >= rule.correct_until_days {
        return Age::SinceBirth { days };
    }
    match pregnancy_days {
        Some(p) if p < rule.least_days || p > rule.greatest_days => Age::Unknown,
        None => Age::Unknown,
        Some(p) if p >= rule.short_below_days => Age::SinceBirth { days },
        Some(p) => rule
            .full_term_days
            .checked_sub(p)
            .and_then(|early| i64::from(days).checked_sub(i64::from(early)))
            .map_or(Age::Unknown, |days| Age::Corrected { days }),
    }
}
