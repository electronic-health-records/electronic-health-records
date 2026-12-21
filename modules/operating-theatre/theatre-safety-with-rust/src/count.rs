//! Reconciling a count of instruments, swabs or needles.
//!
//! What should be counted, and when, is the site's. This is only the arithmetic: what there was at the start plus what was
//! added, against what was counted at the close. A close that was not counted is **not counted**, never correct.

use serde::{Deserialize, Serialize};

/// One counted kind of item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
    /// What is counted.
    pub item: String,
    /// The count at the start.
    pub start: u32,
    /// Added during the operation.
    pub added: u32,
    /// The count at the close, or absent when it was not counted.
    pub counted_at_close: Option<u32>,
}

/// The result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Result {
    /// The close was not counted.
    NotCounted,
    /// The numbers do not make sense (they overflow).
    Invalid,
    /// The close matches the start plus the additions.
    Correct,
    /// Fewer at the close than there should be: something may be missing.
    Missing {
        /// How many.
        by: u32,
    },
    /// More at the close than there should be.
    Surplus {
        /// How many.
        by: u32,
    },
}

/// Reconcile one count. Pure.
#[must_use]
pub fn reconcile(count: &Count) -> Result {
    let Some(closed) = count.counted_at_close else {
        return Result::NotCounted;
    };
    let Some(expected) = count.start.checked_add(count.added) else {
        return Result::Invalid;
    };
    match closed.cmp(&expected) {
        std::cmp::Ordering::Equal => Result::Correct,
        std::cmp::Ordering::Less => expected
            .checked_sub(closed)
            .map_or(Result::Invalid, |by| Result::Missing { by }),
        std::cmp::Ordering::Greater => closed
            .checked_sub(expected)
            .map_or(Result::Invalid, |by| Result::Surplus { by }),
    }
}

/// True only when every count is correct and there is at least one. A missing or uncounted item stops the whole set.
#[must_use]
pub fn all_correct(counts: &[Count]) -> bool {
    !counts.is_empty() && counts.iter().all(|c| reconcile(c) == Result::Correct)
}
