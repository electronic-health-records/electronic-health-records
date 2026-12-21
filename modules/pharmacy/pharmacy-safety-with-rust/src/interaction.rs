//! Interaction check over a knowledge base the caller supplies, with its source and version.
//!
//! A medicine the knowledge base does not mention at all is **unchecked**: the answer is "this could not be checked",
//! never "no interaction". Only a medicine the knowledge base knows, paired with another it knows, can be found clear.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// How serious. The order is the order of seriousness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Severity {
    /// Minor.
    Minor,
    /// Moderate.
    Moderate,
    /// Major.
    Major,
    /// Not to be given together.
    Contraindicated,
}

/// One pair in the knowledge base.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Interaction {
    /// One medicine.
    pub a: String,
    /// The other.
    pub b: String,
    /// How serious.
    pub severity: Severity,
    /// What happens.
    pub note: String,
    /// Where this comes from.
    pub source: String,
}

/// What the check found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Interactions {
    /// Pairs found, most serious first.
    pub found: Vec<Interaction>,
    /// Medicines the knowledge base does not mention: not checked, and not clear.
    pub unchecked: Vec<String>,
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Check a list of medicines. Pure.
#[must_use]
pub fn check(medicines: &[String], knowledge: &[Interaction]) -> Interactions {
    let list: BTreeSet<String> = medicines
        .iter()
        .map(|m| norm(m))
        .filter(|m| !m.is_empty())
        .collect();
    let known: BTreeSet<String> = knowledge
        .iter()
        .flat_map(|i| [norm(&i.a), norm(&i.b)])
        .collect();
    let mut found: Vec<Interaction> = knowledge
        .iter()
        .filter(|i| {
            list.contains(&norm(&i.a)) && list.contains(&norm(&i.b)) && norm(&i.a) != norm(&i.b)
        })
        .cloned()
        .collect();
    found.sort_by(|x, y| y.severity.cmp(&x.severity).then_with(|| x.a.cmp(&y.a)));
    let unchecked = list.into_iter().filter(|m| !known.contains(m)).collect();
    Interactions { found, unchecked }
}
