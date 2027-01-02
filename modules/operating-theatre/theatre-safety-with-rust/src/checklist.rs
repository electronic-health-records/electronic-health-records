//! One phase of a surgical safety checklist. The items are data the caller supplies, with their source (for example the
//! WHO Surgical Safety Checklist, which has not been read for this crate); none is built in.
//!
//! An item nobody answered is **unrecorded**, never done. Not applicable needs a reason, and a blank reason is no reason
//! (it can arrive through serde). The phase may proceed only when every item is done, or not applicable with a reason.

use crate::blank::says_nothing;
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
    pub done: usize,
    /// Items not done.
    pub not_done: usize,
    /// Items that do not apply, with a reason.
    pub not_applicable: usize,
    /// Items nobody answered, or answered without a reason.
    pub unrecorded: usize,
    /// True only when there is at least one item and every one is done or not applicable with a reason.
    pub may_proceed: bool,
}

#[derive(PartialEq, Eq)]
enum Kind {
    Done,
    NotDone,
    NotApplicable,
    Unrecorded,
}

fn kind(answer: Option<&Answer>) -> Kind {
    match answer {
        Some(Answer::Done) => Kind::Done,
        Some(Answer::NotDone { reason }) if !says_nothing(reason) => Kind::NotDone,
        Some(Answer::NotApplicable { reason }) if !says_nothing(reason) => Kind::NotApplicable,
        _ => Kind::Unrecorded,
    }
}

/// Progress through a phase. Answers about items that are not in the phase are ignored. Pure.
#[must_use]
pub fn progress(items: &[String], answers: &BTreeMap<String, Answer>) -> Progress {
    let kinds: Vec<Kind> = items.iter().map(|i| kind(answers.get(i))).collect();
    let count = |k: Kind| kinds.iter().filter(|x| **x == k).count();
    let not_done = count(Kind::NotDone);
    let unrecorded = count(Kind::Unrecorded);
    Progress {
        done: count(Kind::Done),
        not_done,
        not_applicable: count(Kind::NotApplicable),
        unrecorded,
        may_proceed: !items.is_empty() && not_done == 0 && unrecorded == 0,
    }
}
