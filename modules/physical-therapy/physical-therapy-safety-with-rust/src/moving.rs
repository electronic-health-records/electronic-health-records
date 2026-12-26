//! Is there enough help to move somebody? What they needed before a fall or an operation is not what they need after it.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// What somebody was found to need.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assessed {
    /// Who found it.
    pub by: String,
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// How many people have to help. Nought when they move by themselves.
    pub people: u32,
    /// The equipment that has to be used.
    pub equipment: Vec<String>,
}

/// Whether something has happened since that can change it, such as a fall or an operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Since {
    /// Nobody asked.
    NotAsked,
    /// Nothing.
    Nothing,
    /// Something, the last time at this moment, seconds since 1970-01-01T00:00:00Z.
    Last(i64),
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Moving {
    /// The people and the equipment are there.
    Enough,
    /// They are not.
    NotEnough {
        /// How many more people are needed. Absent when there are enough.
        people_short: Option<u32>,
        /// The equipment that is not there.
        equipment_missing: Vec<String>,
    },
    /// Not known. Never read as enough.
    Unknown {
        /// Why.
        reason: String,
    },
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Is there enough help here? An assessment lasts no longer than the caller says. Pure.
#[must_use]
pub fn moving(
    assessed: Option<&Assessed>,
    lasts_seconds: i64,
    since: Since,
    people_here: u32,
    equipment_here: &[String],
    now: i64,
) -> Moving {
    let unknown = |reason: &str| Moving::Unknown {
        reason: reason.to_string(),
    };
    let Some(need) = assessed.filter(|a| !says_nothing(&a.by)) else {
        return unknown("nobody has said what help they need");
    };
    let age = now.checked_sub(need.at_unix);
    if !age.is_some_and(|age| (0_i64..=lasts_seconds).contains(&age)) {
        return unknown("what help they need was not looked at lately");
    }
    match since {
        Since::NotAsked => return unknown("nobody asked whether something has happened since"),
        Since::Last(at) if at >= need.at_unix => {
            return unknown("something has happened since, so they have to be looked at again");
        }
        Since::Nothing | Since::Last(_) => {}
    }
    if need.equipment.iter().any(|e| says_nothing(e)) {
        return unknown("a piece of equipment has no name");
    }
    let equipment_missing: Vec<String> = need
        .equipment
        .iter()
        .filter(|e| !equipment_here.iter().any(|h| norm(h) == norm(e)))
        .cloned()
        .collect();
    let people_short = need
        .people
        .checked_sub(people_here)
        .filter(|short| *short > 0_u32);
    if people_short.is_none() && equipment_missing.is_empty() {
        Moving::Enough
    } else {
        Moving::NotEnough {
            people_short,
            equipment_missing,
        }
    }
}
