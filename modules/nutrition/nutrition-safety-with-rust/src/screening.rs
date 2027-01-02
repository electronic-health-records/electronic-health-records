//! A nutrition screening score, by a tool the caller supplies with its source.
//!
//! A question nobody answered is **missing**, never no points: the total is then not a score, and only the lowest band it can
//! end in is told. A person nobody screened is due for screening, never at low risk.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// An answer the tool offers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    /// The answer.
    pub answer: String,
    /// Its points.
    pub points: u32,
}

/// A question of the tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    /// Its name.
    pub id: String,
    /// The answers it takes.
    pub choices: Vec<Choice>,
}

/// A band of the total.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Band {
    /// The fewest points in it.
    pub from_points: u32,
    /// Its name.
    pub name: String,
    /// Screen again after this many days.
    pub repeat_after_days: i64,
}

/// A screening tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tool {
    /// Its questions.
    pub items: Vec<Item>,
    /// Its bands, from no points upward.
    pub bands: Vec<Band>,
    /// Where this comes from.
    pub source: String,
}

/// The result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Screening {
    /// Cannot be told, and why.
    Unknown {
        /// Why.
        reason: String,
    },
    /// Not finished, so there is no score.
    Incomplete {
        /// The lowest band it can end in.
        at_least: String,
        /// Questions with no answer, or one the tool does not know.
        missing: Vec<String>,
    },
    /// Every question is answered.
    Complete {
        /// The total.
        points: u32,
        /// The band.
        band: String,
        /// Screen again after this many days.
        repeat_after_days: i64,
    },
}

fn distinct<'a>(names: impl Iterator<Item = &'a String>) -> bool {
    let mut seen = BTreeSet::new();
    let mut any = false;
    for name in names {
        any = true;
        if name.trim().is_empty() || !seen.insert(name) {
            return false;
        }
    }
    any
}

fn usable(tool: &Tool) -> bool {
    let rising = tool
        .bands
        .iter()
        .zip(tool.bands.iter().skip(1))
        .all(|(a, b)| a.from_points < b.from_points);
    !says_nothing(&tool.source)
        && distinct(tool.items.iter().map(|i| &i.id))
        && tool
            .items
            .iter()
            .all(|i| distinct(i.choices.iter().map(|c| &c.answer)))
        && distinct(tool.bands.iter().map(|b| &b.name))
        && rising
        && tool.bands.iter().all(|b| b.repeat_after_days > 0)
}

fn unknown(reason: &str) -> Screening {
    Screening::Unknown {
        reason: reason.to_string(),
    }
}

/// Work out the score. Pure.
#[must_use]
pub fn score(tool: &Tool, answers: &BTreeMap<String, String>) -> Screening {
    if !usable(tool) {
        return unknown("the tool has no source, or its questions or bands make no sense");
    }
    if answers
        .keys()
        .any(|k| !tool.items.iter().any(|i| i.id == *k))
    {
        return unknown("there is an answer to a question the tool does not have");
    }
    let mut missing = Vec::new();
    let mut total: Option<u32> = Some(0);
    for item in &tool.items {
        let choice = answers
            .get(&item.id)
            .and_then(|a| item.choices.iter().find(|c| c.answer == *a));
        match choice {
            Some(c) => total = total.and_then(|t| t.checked_add(c.points)),
            None => missing.push(item.id.clone()),
        }
    }
    let Some(points) = total else {
        return unknown("the points are too many to add");
    };
    // An unanswered question will score at least its lowest choice.
    let Some(points) = tool
        .items
        .iter()
        .filter(|i| missing.contains(&i.id))
        .filter_map(|i| i.choices.iter().map(|c| c.points).min())
        .try_fold(points, u32::checked_add)
    else {
        return unknown("the points are too many to add");
    };
    let Some(band) = tool.bands.iter().rfind(|b| b.from_points <= points) else {
        return unknown("no band of the tool holds this total");
    };
    if missing.is_empty() {
        Screening::Complete {
            points,
            band: band.name.clone(),
            repeat_after_days: band.repeat_after_days,
        }
    } else {
        Screening::Incomplete {
            at_least: band.name.clone(),
            missing,
        }
    }
}

/// The last screening that was finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Last {
    /// Its day.
    pub day: i64,
    /// Screen again after this many days.
    pub repeat_after_days: i64,
}

/// Is a screening due?
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Due {
    /// No finished screening is recorded, so it is due.
    NeverScreened,
    /// Not before this day.
    NotYet {
        /// The day.
        on_day: i64,
    },
    /// Due since this day.
    Since {
        /// The day.
        day: i64,
    },
    /// Cannot be told, and why.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// Is a screening due today? Pure.
#[must_use]
pub fn due(last: Option<Last>, today: i64) -> Due {
    let Some(last) = last else {
        return Due::NeverScreened;
    };
    match last.day.checked_add(last.repeat_after_days) {
        Some(next) if last.day <= today && last.repeat_after_days > 0 => {
            if today < next {
                Due::NotYet { on_day: next }
            } else {
                Due::Since { day: next }
            }
        }
        _ => Due::Unknown {
            reason: "the last screening is after today, or its repeat makes no sense".to_string(),
        },
    }
}
