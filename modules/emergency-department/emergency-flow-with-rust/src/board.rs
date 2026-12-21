//! The order of a tracking board.
//!
//! A patient with **no triage category** is shown first, longest waiting first: an untriaged patient is the one nobody has
//! looked at, so never the last. Triaged patients follow, most urgent first (a lower number is more urgent; what the
//! numbers mean is the site's, with its source), then by who has waited longest.

use serde::{Deserialize, Serialize};

/// One patient on the board.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Patient {
    /// An identifier for the board. Never a name.
    pub id: String,
    /// When they arrived, seconds since 1970-01-01T00:00:00Z.
    pub arrived: i64,
    /// Triage priority, 1 the most urgent, or absent when not yet triaged.
    pub priority: Option<u8>,
}

/// The identifiers in board order.
#[must_use]
pub fn order(patients: &[Patient]) -> Vec<String> {
    let mut sorted: Vec<&Patient> = patients.iter().collect();
    // None sorts before Some, so the untriaged come first; then the lower number; then the earlier arrival; then the id,
    // so that the order is the same however the input was ordered.
    sorted.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then_with(|| a.arrived.cmp(&b.arrived))
            .then_with(|| a.id.cmp(&b.id))
    });
    sorted.into_iter().map(|p| p.id.clone()).collect()
}
