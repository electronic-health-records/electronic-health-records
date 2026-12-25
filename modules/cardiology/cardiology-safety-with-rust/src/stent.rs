//! Has the time passed that a medicine must go on for a stent? Every stent has to be past it.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// A stent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stent {
    /// Its identifier.
    pub id: String,
    /// Its kind, in the caller's words.
    pub kind: String,
    /// When it was put in, seconds since 1970-01-01T00:00:00Z, or absent when nobody knows.
    pub put_in_unix: Option<i64>,
}

/// What is recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Recorded {
    /// Nobody asked.
    NotAsked,
    /// Somebody found that there is none.
    None {
        /// Who.
        by: String,
    },
    /// These.
    These(Vec<Stent>),
}

/// One line of the caller's table: how long the medicine goes on for one kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    /// The kind.
    pub kind: String,
    /// How long, in seconds.
    pub go_on_seconds: i64,
    /// The document it comes from.
    pub source: String,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Medicine {
    /// It must go on.
    GoOn {
        /// The stents that are too new.
        stents: Vec<String>,
        /// Until then, or absent when another stent may need it for longer.
        until_unix: Option<i64>,
    },
    /// The time has passed for every stent, or there is none. This does not say that it may be stopped.
    TimePassed,
    /// Not known. Never read as passed.
    Unknown {
        /// Why.
        reason: String,
    },
}

fn same(a: &str, b: &str) -> bool {
    !says_nothing(a) && a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// Until when does one stent need it?
fn until(stent: &Stent, table: &[Line], now: i64) -> Option<i64> {
    let mut lines = table.iter().filter(|l| same(&l.kind, &stent.kind));
    let line = lines.next().filter(|_| lines.next().is_none())?;
    if says_nothing(&line.source) || line.go_on_seconds < 0_i64 {
        return None;
    }
    let put_in = stent.put_in_unix.filter(|at| *at <= now)?;
    put_in.checked_add(line.go_on_seconds)
}

/// Must the medicine go on? Pure.
#[must_use]
pub fn medicine(recorded: &Recorded, table: &[Line], now: i64) -> Medicine {
    let unknown = |reason: &str| Medicine::Unknown {
        reason: reason.to_string(),
    };
    let list = match recorded {
        Recorded::NotAsked => return unknown("nobody asked whether there is a stent"),
        Recorded::None { by } if says_nothing(by) => {
            return unknown("nobody says who found that there is no stent");
        }
        Recorded::None { .. } => return Medicine::TimePassed,
        Recorded::These(list) if list.is_empty() => {
            return unknown("the record says that there are stents and names none");
        }
        Recorded::These(list) => list,
    };
    let times: Vec<(&Stent, Option<i64>)> =
        list.iter().map(|s| (s, until(s, table, now))).collect();
    let too_new: Vec<(&Stent, i64)> = times
        .iter()
        .filter_map(|(s, at)| at.filter(|at| *at > now).map(|at| (*s, at)))
        .collect();
    let all_known = times.iter().all(|(_, at)| at.is_some());
    if !too_new.is_empty() {
        Medicine::GoOn {
            stents: too_new.iter().map(|(s, _)| s.id.clone()).collect(),
            until_unix: too_new
                .iter()
                .map(|(_, at)| *at)
                .max()
                .filter(|_| all_known),
        }
    } else if all_known {
        Medicine::TimePassed
    } else {
        unknown("a stent has no date, or its kind is not in the table once, with a source")
    }
}
