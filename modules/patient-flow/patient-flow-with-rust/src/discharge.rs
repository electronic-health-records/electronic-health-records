//! Is a patient ready to leave, and for how long have they waited? The criteria are data the caller supplies, with their
//! source. A criterion nobody recorded is **unrecorded**, never met.
//!
//! A reason is needed for "not done" and "not applicable", and a blank reason is no reason (it can arrive through serde).
//! A patient is ready only when there is at least one criterion and every one is met or not applicable with a reason. How long
//! they have waited needs the time they became ready; without it the wait is unknown, never zero.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The answer to one criterion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Answer {
    /// Met.
    Met,
    /// Not met.
    NotMet {
        /// Why.
        reason: String,
    },
    /// Does not apply.
    NotApplicable {
        /// Why.
        reason: String,
    },
}

/// Where discharge stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Discharge {
    /// Already left.
    Left,
    /// Not ready.
    NotReady {
        /// Criteria nobody recorded, or recorded without a reason.
        unrecorded: usize,
        /// Criteria recorded as not met.
        not_met: usize,
    },
    /// Ready.
    Ready {
        /// Seconds since they became ready, or absent when that time was not recorded.
        waiting_seconds: Option<i64>,
    },
    /// Cannot be told, and why.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// Work out where discharge stands. Pure.
#[must_use]
pub fn status(
    criteria: &[String],
    answers: &BTreeMap<String, Answer>,
    ready_since_unix: Option<i64>,
    left_unix: Option<i64>,
    now: i64,
) -> Discharge {
    match left_unix {
        Some(left) if left > now => {
            return Discharge::Unknown {
                reason: "the time they left is in the future".to_string(),
            };
        }
        Some(_) => return Discharge::Left,
        None => {}
    }
    let not_met = criteria
        .iter()
        .filter(|c| matches!(answers.get(*c), Some(Answer::NotMet { reason }) if !reason.trim().is_empty()))
        .count();
    let unrecorded = criteria
        .iter()
        .filter(|c| match answers.get(*c) {
            Some(Answer::Met) => false,
            Some(Answer::NotApplicable { reason } | Answer::NotMet { reason }) => {
                reason.trim().is_empty()
            }
            None => true,
        })
        .count();
    if criteria.is_empty() || not_met > 0 || unrecorded > 0 {
        return Discharge::NotReady {
            unrecorded: if criteria.is_empty() { 1 } else { unrecorded },
            not_met,
        };
    }
    let Some(since) = ready_since_unix else {
        return Discharge::Ready {
            waiting_seconds: None,
        };
    };
    match now.checked_sub(since) {
        Some(wait) if wait >= 0 => Discharge::Ready {
            waiting_seconds: Some(wait),
        },
        _ => Discharge::Unknown {
            reason: "the time they became ready is in the future or cannot be compared".to_string(),
        },
    }
}
