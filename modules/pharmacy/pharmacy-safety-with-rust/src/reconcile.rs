//! Medicines reconciliation: every medicine on the list from before gets a decision.
//!
//! A medicine nobody decided about is **undecided**, never continued. A change or a stop needs a reason; a blank reason is
//! no reason, so that medicine is undecided too (it can arrive through serde, past any constructor).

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
    /// Medicines with none, or with a change or stop and no reason.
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

/// Reconcile. Pure.
#[must_use]
pub fn reconcile(before: &[String], decisions: &BTreeMap<String, Decision>) -> Reconciliation {
    let decisions: BTreeMap<String, &Decision> =
        decisions.iter().map(|(k, v)| (norm(k), v)).collect();
    let before: Vec<String> = before
        .iter()
        .map(|m| norm(m))
        .filter(|m| !m.is_empty())
        .collect();
    let (decided, undecided): (Vec<String>, Vec<String>) = before
        .iter()
        .cloned()
        .partition(|m| decisions.get(m).is_some_and(|d| usable(d)));
    let unexpected = decisions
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
