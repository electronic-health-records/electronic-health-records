//! Does an allergy label still stand? It does until a named person removes it with grounds, and again after a new reaction.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// A reaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reaction {
    /// When, seconds since 1970-01-01T00:00:00Z, or absent when nobody knows.
    pub at_unix: Option<i64>,
    /// What happened.
    pub what: String,
}

/// The removal of a label.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Removal {
    /// When.
    pub at_unix: i64,
    /// By whom.
    pub by: String,
    /// On what grounds, such as a test.
    pub grounds: String,
}

/// An allergy label.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Label {
    /// What it is about.
    pub substance: String,
    /// The reactions on record.
    pub reactions: Vec<Reaction>,
    /// Its removal, if somebody removed it.
    pub removal: Option<Removal>,
}

/// Where a label stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Standing {
    /// Nobody removed it.
    Stands,
    /// Its removal does not say by whom or on what grounds, or is dated after now. The label stands.
    StandsRemovalNotUsable,
    /// It was removed, and there was a reaction then or later, or one at a time nobody knows. The label stands.
    StandsAfterReaction,
    /// It was removed, and nothing on record has brought it back.
    Removed,
}

/// Where a label stands now. Pure.
#[must_use]
pub fn standing(label: &Label, now: i64) -> Standing {
    let Some(removal) = &label.removal else {
        return Standing::Stands;
    };
    if says_nothing(&removal.by) || says_nothing(&removal.grounds) || removal.at_unix > now {
        return Standing::StandsRemovalNotUsable;
    }
    let before = |r: &Reaction| r.at_unix.is_some_and(|at| at < removal.at_unix);
    if label.reactions.iter().all(before) {
        Standing::Removed
    } else {
        Standing::StandsAfterReaction
    }
}
