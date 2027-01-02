//! Which way does somebody breathe? An opening in the neck that is the only way is told, whatever is recorded later.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// A way to breathe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Way {
    /// Only through an opening in the neck. Nothing reaches the lungs from the mouth or nose.
    OnlyNeck,
    /// Through an opening in the neck, and through the mouth and nose.
    NeckAndMouth,
    /// There is no opening in the neck.
    NoOpening,
}

/// One entry in the record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// By whom.
    pub by: String,
    /// What it says.
    pub way: Way,
}

/// The answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Breathes {
    /// Only through the neck.
    OnlyNeck {
        /// Does a later entry, or one of the same moment, say otherwise? Somebody has to look.
        conflict: bool,
    },
    /// Through the neck, and through the mouth and nose.
    NeckAndMouth,
    /// Through the mouth and nose.
    MouthAndNose,
    /// Not known. Never read as the mouth and nose.
    Unknown,
}

/// Which way does somebody breathe? Pure.
#[must_use]
pub fn breathes(entries: &[Entry]) -> Breathes {
    let named = || entries.iter().filter(|e| !says_nothing(&e.by));
    let only = named()
        .filter(|e| e.way == Way::OnlyNeck)
        .map(|e| e.at_unix)
        .max();
    if let Some(only) = only {
        let conflict = named().any(|e| e.way != Way::OnlyNeck && e.at_unix >= only);
        return Breathes::OnlyNeck { conflict };
    }
    // An "only way" that nobody put a name to is not enough to tell, and too much to read past.
    if entries.iter().any(|e| e.way == Way::OnlyNeck) {
        return Breathes::Unknown;
    }
    let last = named().map(|e| e.at_unix).max();
    let mut latest = named().filter(|e| Some(e.at_unix) == last).map(|e| e.way);
    match latest.next() {
        Some(way) if latest.all(|w| w == way) => {
            if way == Way::NeckAndMouth {
                Breathes::NeckAndMouth
            } else {
                Breathes::MouthAndNose
            }
        }
        _ => Breathes::Unknown,
    }
}
