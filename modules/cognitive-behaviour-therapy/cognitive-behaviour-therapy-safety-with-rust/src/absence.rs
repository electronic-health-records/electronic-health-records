//! Has somebody missed so many sessions in a row that they should be contacted? One that the service cancelled is not missed.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What came of one appointment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Came {
    /// Nobody wrote it.
    NotKnown,
    /// They came.
    Yes,
    /// They did not come.
    No,
    /// The service cancelled it. It counts neither way.
    ServiceCancelled,
}

/// One appointment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Appointment {
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// What came of it.
    pub came: Came,
}

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// How many missed in a row are enough. More than nothing.
    pub missed_in_a_row: u32,
}

/// The answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Absence {
    /// Somebody should contact them.
    Contact {
        /// How many they missed in a row, at least.
        missed: u32,
    },
    /// They missed fewer than that, or were reached since.
    Fewer,
    /// Not known. Never read as fewer.
    Unknown,
}

/// Should somebody contact them? The last time that somebody spoke to them is absent when nobody has. Leaving a message is not
/// speaking to them. Pure.
#[must_use]
pub fn absence(
    appointments: &[Appointment],
    spoken_unix: Option<i64>,
    rule: &Rule,
    now: i64,
) -> Absence {
    if says_nothing(&rule.source) || rule.missed_in_a_row == 0_u32 {
        return Absence::Unknown;
    }
    let spoken = spoken_unix.filter(|at| *at <= now);
    // One time is one appointment. Two outcomes written for it cannot both be right.
    let mut by_time: BTreeMap<i64, Came> = BTreeMap::new();
    for a in appointments
        .iter()
        .filter(|a| a.at_unix <= now && spoken.is_none_or(|s| a.at_unix > s))
    {
        by_time
            .entry(a.at_unix)
            .and_modify(|held| {
                if *held != a.came {
                    *held = Came::NotKnown;
                }
            })
            .or_insert(a.came);
    }
    // The least that they can have missed in a row up to now, and the most.
    let (mut least, mut most) = (Some(0_u32), Some(0_u32));
    let mut certain = true;
    // The latest first.
    for came in by_time.values().rev() {
        match came {
            Came::Yes => break,
            Came::ServiceCancelled => {}
            Came::NotKnown => {
                certain = false;
                most = most.and_then(|n| n.checked_add(1_u32));
            }
            Came::No => {
                most = most.and_then(|n| n.checked_add(1_u32));
                if certain {
                    least = least.and_then(|n| n.checked_add(1_u32));
                }
            }
        }
    }
    match (least, most) {
        (Some(missed), _) if missed >= rule.missed_in_a_row => Absence::Contact { missed },
        (Some(_), Some(most)) if most < rule.missed_in_a_row => Absence::Fewer,
        _ => Absence::Unknown,
    }
}
