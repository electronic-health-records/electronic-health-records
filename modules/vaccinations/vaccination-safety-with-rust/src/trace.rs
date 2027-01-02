//! Who had a withdrawn batch?
//!
//! A dose whose batch or product nobody recorded **cannot be ruled out**, and the person is listed as such, never left out. So
//! is one with the batch of the recall and another product's name: one of the two may be written wrong. A word such as "unknown" is no batch.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// One dose given.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Dose {
    /// Who had it: an identifier.
    pub person: String,
    /// The product.
    pub product: Option<String>,
    /// The batch.
    pub batch: Option<String>,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trace {
    /// The recall names no product or no batch, so nobody can be ruled in or out.
    Unknown {
        /// Why.
        reason: String,
    },
    /// Who had it, and who may have.
    Traced {
        /// People recorded as having had the batch.
        affected: Vec<String>,
        /// People who may have had it.
        cannot_rule_out: Vec<String>,
        /// Doses that match, or may, and do not say who had them.
        no_person: usize,
    },
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

/// A batch number's letters and digits.
fn bare(s: &str) -> String {
    norm(s).chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Does a recorded value match? `None` when it is not recorded.
fn matches(value: Option<&String>, wanted: &str) -> Option<bool> {
    value
        .map(|v| norm(v))
        .filter(|v| !says_nothing(v))
        .map(|v| v == wanted)
}

/// Trace a batch of a product. Pure.
#[must_use]
pub fn trace(doses: &[Dose], product: &str, batch: &str) -> Trace {
    let (product, batch) = (norm(product), norm(batch));
    if says_nothing(&product) || says_nothing(&batch) {
        return Trace::Unknown {
            reason: "the recall names no product or no batch".to_string(),
        };
    }
    let mut affected = BTreeSet::new();
    let mut maybe = BTreeSet::new();
    let mut nameless = Vec::new();
    for dose in doses {
        // The same letters and digits written another way: not surely the batch, and not surely another.
        let near = dose
            .batch
            .as_ref()
            .is_some_and(|b| norm(b) != batch && bare(b) == bare(&batch));
        let list = match (
            matches(dose.product.as_ref(), &product),
            matches(dose.batch.as_ref(), &batch),
        ) {
            (Some(true), Some(true)) => &mut affected,
            _ if near => &mut maybe,
            // Another batch, or another product with no batch recorded.
            (_, Some(false)) | (Some(false), None) => continue,
            _ => &mut maybe,
        };
        let person = dose.person.trim();
        if says_nothing(person) {
            nameless.push(dose);
        } else {
            list.insert(person.to_string());
        }
    }
    Trace::Traced {
        cannot_rule_out: maybe.difference(&affected).cloned().collect(),
        affected: affected.into_iter().collect(),
        no_person: nameless.len(),
    }
}
