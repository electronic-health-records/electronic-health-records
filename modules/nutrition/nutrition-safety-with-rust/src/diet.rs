//! May this food be served to this patient? The order and what the food holds are data the caller supplies.
//!
//! No order is **not** "eats anything", nobody asked is **not** "no known allergies", and food whose ingredients are not
//! declared is **not** free of an allergen: each is Unknown. Anything that rules the food out is shown first, whatever else is
//! missing. Names are compared after trimming and ignoring case; no spelling is guessed.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// What the patient may take by mouth.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ByMouth {
    /// There is no order, or it is not recorded.
    NotRecorded,
    /// Nothing.
    Nothing,
    /// Food and drink of these textures.
    Textures(Vec<String>),
}

/// What is recorded about food allergies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Allergies {
    /// Nobody has asked, or it is not recorded.
    NotAsked,
    /// Somebody asked, and there are none known.
    NoneKnown,
    /// These.
    Known(Vec<String>),
}

/// A diet order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Order {
    /// What may be taken by mouth.
    pub by_mouth: ByMouth,
    /// Food allergies.
    pub allergies: Allergies,
    /// What else to leave out: for a treatment, a belief or a choice.
    pub avoid: Vec<String>,
}

/// Food or drink.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Food {
    /// Its texture.
    pub texture: Option<String>,
    /// What it holds, or `None` when that is not declared.
    pub contains: Option<Vec<String>>,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Serve {
    /// Something rules it out.
    DoNotServe {
        /// Everything that does.
        reasons: Vec<String>,
    },
    /// Cannot be told, and why. Never read as safe.
    Unknown {
        /// Everything that is missing.
        reasons: Vec<String>,
    },
    /// Nothing recorded rules it out.
    MayServe,
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

fn has_blank(list: &[String]) -> bool {
    list.iter().any(|s| says_nothing(s))
}

/// Check food against an order. Pure.
#[must_use]
pub fn check(order: &Order, food: &Food) -> Serve {
    let mut no: Vec<String> = Vec::new();
    let mut unknown: Vec<String> = Vec::new();

    let texture = food
        .texture
        .as_deref()
        .map(norm)
        .filter(|t| !says_nothing(t));
    match (&order.by_mouth, texture) {
        (ByMouth::Nothing, _) => no.push("the patient is to have nothing by mouth".into()),
        (ByMouth::NotRecorded, _) => unknown.push("there is no diet order".into()),
        (ByMouth::Textures(allowed), _) if allowed.is_empty() || has_blank(allowed) => {
            unknown.push("the order does not name the textures allowed".into());
        }
        (ByMouth::Textures(_), None) => unknown.push("the texture is not recorded".into()),
        (ByMouth::Textures(allowed), Some(texture)) => {
            if !allowed.iter().any(|a| norm(a) == texture) {
                no.push(format!("the texture is not allowed: {texture}"));
            }
        }
    }

    let allergens: &[String] = match &order.allergies {
        Allergies::NotAsked => {
            unknown.push("food allergies were not asked about or not recorded".into());
            &[]
        }
        Allergies::NoneKnown => &[],
        Allergies::Known(list) => {
            if list.is_empty() || has_blank(list) {
                unknown.push("the allergy list has an entry with no name, or none".into());
            }
            list
        }
    };
    if has_blank(&order.avoid) {
        unknown.push("the list of what to leave out has an entry with no name".into());
    }

    let excluded: Vec<String> = allergens
        .iter()
        .chain(&order.avoid)
        .map(|s| norm(s))
        .filter(|s| !says_nothing(s))
        .collect();
    match &food.contains {
        Some(contains) => {
            for name in contains.iter().map(|c| norm(c)) {
                if excluded.contains(&name) {
                    no.push(format!("it contains {name}"));
                }
            }
            if has_blank(contains) && !excluded.is_empty() {
                unknown.push("an ingredient has no name".into());
            }
        }
        None if excluded.is_empty() => {}
        None => unknown.push("what it contains is not declared".into()),
    }

    if !no.is_empty() {
        Serve::DoNotServe { reasons: no }
    } else if !unknown.is_empty() {
        Serve::Unknown { reasons: unknown }
    } else {
        Serve::MayServe
    }
}
