//! Interaction check over a knowledge base the caller supplies, with its source and version.
//!
//! A medicine the knowledge base does not mention at all is **unchecked**: the answer is "this could not be checked",
//! never "no interaction". Only a medicine the knowledge base knows, paired with another it knows, can be found clear.
//! A medicine with no name (blank, or only spaces) is unchecked too: it is listed once, as an empty string.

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
    /// Medicines the knowledge base does not mention: not checked, and not clear. An empty string stands for one or
    /// more medicines that had no name.
    pub unchecked: Vec<String>,
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Check a list of medicines. Pure.
#[must_use]
pub fn check(medicines: &[String], knowledge: &[Interaction]) -> Interactions {
    // A blank stays on the list, so that it is reported as unchecked and not dropped.
    let list: BTreeSet<String> = medicines.iter().map(|m| norm(m)).collect();
    // A blank in the knowledge base names no medicine, so it matches none.
    let known: BTreeSet<String> = knowledge
        .iter()
        .flat_map(|i| [norm(&i.a), norm(&i.b)])
        .filter(|name| !name.is_empty())
        .collect();
    let mut found: Vec<Interaction> = knowledge
        .iter()
        .filter(|i| {
            let (a, b) = (norm(&i.a), norm(&i.b));
            known.contains(&a)
                && known.contains(&b)
                && list.contains(&a)
                && list.contains(&b)
                && a != b
        })
        .cloned()
        .collect();
    found.sort_by(|x, y| y.severity.cmp(&x.severity).then_with(|| x.a.cmp(&y.a)));
    let unchecked = list.into_iter().filter(|m| !known.contains(m)).collect();
    Interactions { found, unchecked }
}
