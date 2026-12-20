//! Does a draft order carry the same code as a recorded allergy?
//!
//! Exact code comparison and nothing more: no ingredients, classes or cross-sensitivity, which need a licensed drug
//! knowledge base. So there is no "safe" outcome, only "no exact match".

use crate::source::Source;
use serde::{Deserialize, Serialize};

/// A code in a code system.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coding {
    /// Code system URI.
    pub system: String,
    /// The code.
    pub code: String,
}

/// What the comparison found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "outcome")]
pub enum Outcome {
    /// The order and an allergy share this code.
    SameCode {
        /// The shared code.
        coding: Coding,
    },
    /// Nothing identical. This does not mean the order is safe.
    NoExactMatch {
        /// Allergies that carry no code and so were not compared.
        uncoded_allergies: usize,
    },
    /// The comparison could not be made.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// Provenance of this module.
#[must_use]
pub fn source() -> Source {
    Source {
        label: "Clinical Decision Support project: exact code check".into(),
        citation: "An engineering rule: the order and the allergy carry the same system and code. No guideline.".into(),
        url: "https://hl7.org/fhir/R4/allergyintolerance.html".into(),
        limits: "Finds only identical codes. Misses ingredients, drug classes, cross-sensitivity and free text. No \
            message does not mean no allergy."
            .into(),
        reviewed_by: None,
    }
}

fn usable(c: &Coding) -> bool {
    !c.system.trim().is_empty() && !c.code.trim().is_empty()
}

/// Compare one order with the recorded allergies, each given as its codings.
#[must_use]
pub fn check(order: &[Coding], allergies: &[Vec<Coding>]) -> Outcome {
    if !order.iter().any(usable) {
        return Outcome::Unknown {
            reason: "the order has no code to compare".into(),
        };
    }
    if allergies.is_empty() {
        return Outcome::Unknown {
            reason: "no allergy status is recorded".into(),
        };
    }
    let same = order
        .iter()
        .filter(|c| usable(c))
        .find(|c| allergies.iter().flatten().any(|a| a == *c));
    match same {
        Some(c) => Outcome::SameCode { coding: c.clone() },
        None => Outcome::NoExactMatch {
            uncoded_allergies: allergies.iter().filter(|a| !a.iter().any(usable)).count(),
        },
    }
}
