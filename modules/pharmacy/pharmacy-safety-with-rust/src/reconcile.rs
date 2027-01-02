//! Medicines reconciliation: every medicine on the list from before gets a decision.
//!
//! A medicine nobody decided about is **undecided**, never continued. A change or a stop needs a reason; a blank reason is
//! no reason, so that medicine is undecided too (it can arrive through serde, past any constructor). So is one with two
//! decisions that differ, and one on the list with no name.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What was decided about one medicine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Decision {
    /// Carry on as before.
    Continue,
    /// Carry on, changed.
    Change {
        /// Why.
        reason: String,
    },
    /// Stop.
    Stop {
        /// Why.
        reason: String,
    },
}

/// The state of the reconciliation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reconciliation {
    /// Medicines with a usable decision.
    pub decided: Vec<String>,
    /// Medicines with none, with a change or stop and no reason, or with decisions that clash. One with no name is here too, blank.
    pub undecided: Vec<String>,
    /// Decisions about medicines that are not on the list from before.
    pub unexpected: Vec<String>,
    /// True only when nothing is undecided and the list from before was not empty.
    pub complete: bool,
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

fn usable(d: &Decision) -> bool {
    match d {
        Decision::Continue => true,
        Decision::Change { reason } | Decision::Stop { reason } => !reason.trim().is_empty(),
    }
}

/// True when there is a usable decision and no other that differs from it.
fn agreed(decisions: &[&Decision]) -> bool {
    decisions
        .first()
        .is_some_and(|one| usable(one) && decisions.iter().all(|d| d == one))
}

/// Reconcile. Pure.
#[must_use]
pub fn reconcile(before: &[String], decisions: &BTreeMap<String, Decision>) -> Reconciliation {
    // Names that differ only in case or spaces are one medicine, so it can have been decided more than once.
    let mut by_name: BTreeMap<String, Vec<&Decision>> = BTreeMap::new();
    for (name, decision) in decisions {
        by_name.entry(norm(name)).or_default().push(decision);
    }
    let before: Vec<String> = before.iter().map(|m| norm(m)).collect();
    let (decided, undecided): (Vec<String>, Vec<String>) = before
        .iter()
        .cloned()
        .partition(|m| !says_nothing(m) && by_name.get(m).is_some_and(|d| agreed(d)));
    let unexpected = by_name
        .keys()
        .filter(|k| !before.contains(k))
        .cloned()
        .collect();
    let complete = undecided.is_empty() && !before.is_empty();
    Reconciliation {
        decided,
        undecided,
        unexpected,
        complete,
    }
}
