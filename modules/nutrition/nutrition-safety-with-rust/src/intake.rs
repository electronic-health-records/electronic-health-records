//! What was eaten or drunk against a target.
//!
//! A meal nobody recorded is **unrecorded**, never nothing eaten and never all of it. A target is missed only when every meal is
//! recorded, and met only when what is recorded reaches it.

use serde::{Deserialize, Serialize};

/// Was the target met?
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Met {
    /// What is recorded reaches it.
    Yes,
    /// Every meal is recorded, and together they do not.
    No {
        /// By how much.
        short_by: u32,
    },
    /// Cannot be told, and why.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// The intake.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Intake {
    /// The total of what is recorded: with meals unrecorded, at least this much. Absent when it is too large to add.
    pub at_least: Option<u32>,
    /// How many are not recorded.
    pub unrecorded: usize,
    /// Was the target met?
    pub met: Met,
}

/// Compare what was taken with a target. `amounts` has one entry for each meal or drink expected, `None` where nobody
/// recorded it, all in the unit of the target. Pure.
#[must_use]
pub fn compare(amounts: &[Option<u32>], target: Option<u32>) -> Intake {
    let unrecorded = amounts.iter().filter(|a| a.is_none()).count();
    let at_least = amounts
        .iter()
        .flatten()
        .try_fold(0_u32, |sum, amount| sum.checked_add(*amount));
    let unknown = |reason: &str| Met::Unknown {
        reason: reason.to_string(),
    };
    let met = match (at_least, target) {
        _ if amounts.is_empty() => unknown("no meal was expected, so there is nothing to compare"),
        (None, _) => unknown("the amounts are too large to add"),
        (_, None | Some(0)) => unknown("there is no target"),
        (Some(sum), Some(target)) => match target.checked_sub(sum) {
            None | Some(0) => Met::Yes,
            Some(_) if unrecorded > 0 => unknown("not every meal is recorded"),
            Some(short_by) => Met::No { short_by },
        },
    };
    Intake {
        at_least,
        unrecorded,
        met,
    }
}
