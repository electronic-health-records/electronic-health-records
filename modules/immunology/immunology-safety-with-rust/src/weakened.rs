//! Does treatment weaken somebody's defences now? It may for a long time after it ended.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The end of a treatment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ended {
    /// It goes on.
    No,
    /// At this time, seconds since 1970-01-01T00:00:00Z.
    At(i64),
    /// Nobody knows.
    NotKnown,
}

/// A treatment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Treatment {
    /// Its name.
    pub name: String,
    /// Its end.
    pub ended: Ended,
}

/// What is recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Recorded {
    /// Nobody asked, or it is not recorded.
    NotAsked,
    /// Somebody asked, and there is none and was none.
    NoneTaken {
        /// Who asked.
        by: String,
    },
    /// These.
    These(Vec<Treatment>),
}

/// What a treatment does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    /// It does not weaken the defences.
    None,
    /// It weakens them while it is taken, and for this many seconds after.
    WeakensAndForSecondsAfter(i64),
}

/// A line of the caller's table.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    /// The treatment.
    pub name: String,
    /// What it does.
    pub effect: Effect,
    /// The document it comes from.
    pub source: String,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Weakened {
    /// These treatments weaken the defences now.
    By {
        /// Their names.
        treatments: Vec<String>,
        /// When the last of them stops counting, or absent when that is not known.
        until_unix: Option<i64>,
    },
    /// No treatment does. An illness still may.
    NotByTreatment,
    /// Not known. Never read as not weakened.
    Unknown {
        /// Why.
        reason: String,
    },
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

/// The one usable line for a treatment. Two that differ are none.
fn line(table: &[Line], name: &str) -> Option<Effect> {
    let mut found = table
        .iter()
        .filter(|l| !says_nothing(&l.source) && norm(&l.name) == norm(name))
        .map(|l| l.effect);
    let first = found.next()?;
    let usable = !matches!(first, Effect::WeakensAndForSecondsAfter(s) if s < 0);
    (usable && found.all(|e| e == first)).then_some(first)
}

/// Does treatment weaken somebody's defences now? Pure.
#[must_use]
pub fn weakened(recorded: &Recorded, table: &[Line], now: i64) -> Weakened {
    let unknown = |reason: &str| Weakened::Unknown {
        reason: reason.to_string(),
    };
    let list = match recorded {
        Recorded::NotAsked => return unknown("nobody asked about treatment"),
        Recorded::NoneTaken { by } if says_nothing(by) => {
            return unknown("nobody says who asked about treatment");
        }
        Recorded::NoneTaken { .. } => return Weakened::NotByTreatment,
        Recorded::These(list) if list.is_empty() => {
            return unknown("the record says that there is treatment and names none");
        }
        Recorded::These(list) => list,
    };
    let mut treatments = Vec::new();
    let mut last: Option<i64> = None;
    let mut open = false;
    let mut not_known = false;
    for treatment in list {
        let after = match line(table, &treatment.name) {
            Some(Effect::None) => continue,
            Some(Effect::WeakensAndForSecondsAfter(after)) if !says_nothing(&treatment.name) => {
                after
            }
            _ => {
                not_known = true;
                continue;
            }
        };
        let until = match treatment.ended {
            Ended::NotKnown => {
                not_known = true;
                continue;
            }
            Ended::No => None,
            Ended::At(end) if end > now => None,
            Ended::At(end) => match end.checked_add(after) {
                Some(until) if until <= now => continue,
                until => until,
            },
        };
        treatments.push(treatment.name.trim().to_string());
        open |= until.is_none();
        last = last.max(until);
    }
    if !treatments.is_empty() {
        Weakened::By {
            treatments,
            until_unix: last.filter(|_| !open && !not_known),
        }
    } else if not_known {
        unknown("a treatment is not in the table, or nobody knows when it ended")
    } else {
        Weakened::NotByTreatment
    }
}
