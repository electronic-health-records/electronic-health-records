//! The side that was asked for, the side that was examined and the side that was reported.

use serde::{Deserialize, Serialize};

/// A side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    /// The patient's left.
    Left,
    /// The patient's right.
    Right,
    /// Both.
    Both,
    /// The part of the body has no side.
    NoSide,
}

/// Whether they agree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Agreement {
    /// All three are recorded and the same.
    Agree(Side),
    /// Two that are recorded differ.
    Differ,
    /// None differ, and at least one is not recorded.
    NotKnown,
}

/// Compare the three. A difference is told even when the third is missing. Pure.
#[must_use]
pub fn compare(asked: Option<Side>, examined: Option<Side>, reported: Option<Side>) -> Agreement {
    let recorded: Vec<Side> = [asked, examined, reported].into_iter().flatten().collect();
    if recorded.windows(2).any(|w| w.first() != w.get(1)) {
        return Agreement::Differ;
    }
    match (asked, examined, reported) {
        (Some(side), Some(_), Some(_)) => Agreement::Agree(side),
        _ => Agreement::NotKnown,
    }
}
