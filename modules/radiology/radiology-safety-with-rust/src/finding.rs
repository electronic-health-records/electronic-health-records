//! An urgent finding: was the person responsible told, and until when may it wait?

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// Somebody was told.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Told {
    /// Who.
    pub to: String,
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// True when they repeated it back.
    pub repeated_back: bool,
}

/// An urgent finding.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Finding {
    /// When it was found, seconds since 1970-01-01T00:00:00Z.
    pub found_unix: i64,
    /// How soon it must be told, in seconds. The caller's, by the kind of finding.
    pub within_seconds: i64,
    /// The person who must act on it.
    pub responsible: String,
    /// Everybody who was told.
    pub told: Vec<Told>,
}

/// Where it stands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Standing {
    /// The person responsible was told and repeated it back.
    Told {
        /// When.
        at_unix: i64,
        /// True when that was after its time.
        late: bool,
    },
    /// Not yet, and there is time.
    Open {
        /// The seconds left.
        seconds_left: i64,
    },
    /// Not yet, and its time is over.
    Overdue,
    /// It cannot be told whether it is overdue. To be treated as if it were.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// Where an urgent finding stands now. Pure.
#[must_use]
pub fn standing(finding: &Finding, now: i64) -> Standing {
    let unknown = |reason: &str| Standing::Unknown {
        reason: reason.to_string(),
    };
    let responsible = finding.responsible.trim();
    if says_nothing(responsible) {
        return unknown("nobody is responsible for it");
    }
    if finding.within_seconds <= 0 || finding.found_unix > now {
        return unknown("its time cannot be used");
    }
    let Some(due) = finding.found_unix.checked_add(finding.within_seconds) else {
        return unknown("its time cannot be used");
    };
    let first = finding
        .told
        .iter()
        .filter(|t| t.repeated_back && t.to.trim() == responsible)
        .map(|t| t.at_unix)
        .filter(|at| (finding.found_unix..=now).contains(at))
        .min();
    if let Some(at_unix) = first {
        return Standing::Told {
            at_unix,
            late: at_unix > due,
        };
    }
    match due.checked_sub(now) {
        Some(seconds_left) if seconds_left >= 0 => Standing::Open { seconds_left },
        _ => Standing::Overdue,
    }
}
