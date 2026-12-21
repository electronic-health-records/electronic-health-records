//! One phase of a surgical safety checklist. The items are data the caller supplies, with their source (for example the
//! WHO Surgical Safety Checklist, which has not been read for this crate); none is built in.
//!
//! An item nobody answered is **unrecorded**, never done. Not applicable needs a reason, and a blank reason is no reason
//! (it can arrive through serde). The phase may proceed only when every item is done, or not applicable with a reason.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The answer to one item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Answer {
    /// Done, or confirmed.
    Done,
    /// Not done.
    NotDone {
        /// Why.
        reason: String,
    },
    /// Does not apply.
    NotApplicable {
        /// Why.
        reason: String,
    },
}

/// How far a phase has got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    /// Items done.
    pub done: u32,
    /// Items not done.
    pub not_done: u32,
    /// Items that do not apply, with a reason.
    pub not_applicable: u32,
    /// Items nobody answered, or answered without a reason.
    pub unrecorded: u32,
    /// True only when there is at least one item and every one is done or not applicable with a reason.
    pub may_proceed: bool,
}

/// Progress through a phase. Answers about items that are not in the phase are ignored. Pure.
#[must_use]
pub fn progress(items: &[String], answers: &BTreeMap<String, Answer>) -> Progress {
    let mut p = Progress {
        done: 0,
        not_done: 0,
        not_applicable: 0,
        unrecorded: 0,
        may_proceed: false,
    };
    let bump = |n: &mut u32| *n = n.saturating_add(1);
    for item in items {
        match answers.get(item) {
            Some(Answer::Done) => bump(&mut p.done),
            Some(Answer::NotDone { reason }) if !reason.trim().is_empty() => bump(&mut p.not_done),
            Some(Answer::NotApplicable { reason }) if !reason.trim().is_empty() => {
                bump(&mut p.not_applicable);
            }
            _ => bump(&mut p.unrecorded),
        }
    }
    p.may_proceed = !items.is_empty() && p.not_done == 0 && p.unrecorded == 0;
    p
}
