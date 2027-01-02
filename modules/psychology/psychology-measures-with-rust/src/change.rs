//! A change between two scores of one questionnaire, against the least change the caller says can be told from chance.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// A score that was taken.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Taken {
    /// The questionnaire.
    pub name: String,
    /// Its version.
    pub version: String,
    /// The total.
    pub total: u32,
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
}

/// How to read a change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Reading {
    /// True when a higher total is worse.
    pub higher_is_worse: bool,
    /// The least change that can be told from chance.
    pub least_change: u32,
    /// Where that comes from.
    pub source: String,
}

/// The change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Change {
    /// Better, by this much.
    Better(u32),
    /// Worse, by this much.
    Worse(u32),
    /// Less than can be told from chance. Not the same as no change.
    TooSmallToTell(u32),
    /// The two cannot be compared.
    NotComparable {
        /// Why.
        reason: String,
    },
}

fn not_comparable(reason: &str) -> Change {
    Change::NotComparable {
        reason: reason.to_string(),
    }
}

/// The change from the first score to the second. Pure.
#[must_use]
pub fn change(first: &Taken, second: &Taken, reading: &Reading) -> Change {
    if says_nothing(&first.name) || first.name.trim() != second.name.trim() {
        return not_comparable("they are not of one questionnaire");
    }
    if says_nothing(&first.version) || says_nothing(&second.version) {
        return not_comparable("a version is not named");
    }
    if first.version.trim() != second.version.trim() {
        return not_comparable("they are of two versions");
    }
    if first.at_unix >= second.at_unix {
        return not_comparable("the first is not before the second");
    }
    if reading.least_change == 0 || says_nothing(&reading.source) {
        return not_comparable("the least change is nothing or has no source");
    }
    let by = first.total.abs_diff(second.total);
    if by < reading.least_change {
        Change::TooSmallToTell(by)
    } else if (second.total > first.total) == reading.higher_is_worse {
        Change::Worse(by)
    } else {
        Change::Better(by)
    }
}
