//! May somebody make this movement yet? A restriction holds until a named person lifts it, whatever its review date.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// A restriction was lifted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lifted {
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// By whom.
    pub by: String,
}

/// A movement that somebody may not make.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Restriction {
    /// Its identifier.
    pub id: String,
    /// The movement, in the caller's words.
    pub movement: String,
    /// When it began.
    pub from_unix: i64,
    /// When it is to be looked at again, or absent when nobody planned it. It lifts nothing.
    pub review_by_unix: Option<i64>,
    /// Its lifting, if it was lifted.
    pub lifted: Option<Lifted>,
}

/// What is recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Recorded {
    /// Nobody asked, or it is not recorded.
    NotRecorded,
    /// Somebody said that there are none.
    NoneNeeded {
        /// Who.
        by: String,
    },
    /// These, the lifted ones too.
    These(Vec<Restriction>),
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum May {
    /// These restrictions are against it.
    No {
        /// Their identifiers.
        restrictions: Vec<String>,
    },
    /// No restriction that is recorded is against it.
    NothingAgainst,
    /// Not known. Never read as allowed.
    Unknown {
        /// Why.
        reason: String,
    },
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Is it still in force?
fn holds(r: &Restriction, now: i64) -> bool {
    !r.lifted
        .as_ref()
        .is_some_and(|l| !says_nothing(&l.by) && l.at_unix <= now && l.at_unix >= r.from_unix)
}

/// Is a restriction against an exercise that makes these movements? Pure.
#[must_use]
pub fn may(movements: &[String], recorded: &Recorded, now: i64) -> May {
    let unknown = |reason: &str| May::Unknown {
        reason: reason.to_string(),
    };
    let list: &[Restriction] = match recorded {
        Recorded::NotRecorded => return unknown("nobody recorded whether there are restrictions"),
        Recorded::NoneNeeded { by } if says_nothing(by) => {
            return unknown("nobody says who found that there are no restrictions");
        }
        Recorded::NoneNeeded { .. } => &[],
        Recorded::These(list) if list.is_empty() => {
            return unknown("the record says that there are restrictions and names none");
        }
        Recorded::These(list) => list,
    };
    let moves: Vec<String> = movements
        .iter()
        .filter(|m| !says_nothing(m))
        .map(|m| norm(m))
        .collect();
    let in_force = || list.iter().filter(|r| holds(r, now));
    let restrictions: Vec<String> = in_force()
        .filter(|r| moves.contains(&norm(&r.movement)))
        .map(|r| r.id.clone())
        .collect();
    if !restrictions.is_empty() {
        May::No { restrictions }
    } else if moves.is_empty() || moves.len() != movements.len() {
        unknown("the exercise does not say every movement that it makes")
    } else if in_force().any(|r| says_nothing(&r.movement)) {
        unknown("a restriction does not say which movement it is against")
    } else {
        May::NothingAgainst
    }
}

/// The restrictions still in force that nobody looked at again in time, or planned to. Pure.
#[must_use]
pub fn to_review(list: &[Restriction], now: i64) -> Vec<&Restriction> {
    list.iter()
        .filter(|r| holds(r, now) && r.review_by_unix.is_none_or(|by| now > by))
        .collect()
}
