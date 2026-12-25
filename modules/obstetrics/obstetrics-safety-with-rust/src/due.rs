//! How far is a pregnancy? It is counted only from the one due date that a named person agreed.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// A due date.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Due {
    /// The day, in days since 1970-01-01.
    pub day: i64,
    /// Who agreed that this is the one to count from, or absent when nobody did.
    pub agreed_by: Option<String>,
}

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The length of a pregnancy on its due date, in days. More than nothing.
    pub full_days: i64,
    /// The greatest length that can be, in days. Not less than the one above.
    pub greatest_days: i64,
}

/// How far a pregnancy is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Length {
    /// This far.
    Known {
        /// Whole weeks.
        weeks: i64,
        /// Days beyond them, from 0 to 6.
        days: i64,
    },
    /// Not known.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// How far is the pregnancy on this day? `today` is in days since 1970-01-01. Pure.
#[must_use]
pub fn length(dates: &[Due], today: i64, rule: &Rule) -> Length {
    let unknown = |reason: &str| Length::Unknown {
        reason: reason.to_string(),
    };
    if says_nothing(&rule.source) || rule.full_days <= 0_i64 || rule.greatest_days < rule.full_days
    {
        return unknown("the rule has no source, or makes no sense");
    }
    let mut agreed = dates
        .iter()
        .filter(|d| d.agreed_by.as_deref().is_some_and(|by| !says_nothing(by)))
        .map(|d| d.day);
    let Some(day) = agreed.next() else {
        return unknown("nobody agreed a due date");
    };
    if agreed.any(|other| other != day) {
        return unknown("two due dates were agreed, and they differ");
    }
    let so_far = day
        .checked_sub(today)
        .and_then(|left| rule.full_days.checked_sub(left))
        .filter(|d| (0_i64..=rule.greatest_days).contains(d));
    match so_far.and_then(|d| Some((d.checked_div(7_i64)?, d.checked_rem(7_i64)?))) {
        Some((weeks, days)) => Length::Known { weeks, days },
        None => unknown("a pregnancy cannot be that far on this day"),
    }
}
