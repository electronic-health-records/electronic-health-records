//! Allergy check. What a person is allergic to, and which substances cross-react, are data the caller supplies with
//! their source; none is built in.
//!
//! "Nobody asked" is **not** "no known allergies": it is Unknown. A list that claims known allergies but names none is
//! Unknown too, and so is one with a blank beside the names, unless a name matches. A word such as "unknown" or "N/A" is a blank. Names are compared after trimming and ignoring case; no spelling is guessed.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// What is recorded about a patient's allergies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AllergyStatus {
    /// Nobody has asked, or it is not recorded.
    NotAsked,
    /// Someone asked, and there are none known.
    NoKnownAllergies,
    /// These substances.
    Known(Vec<String>),
}

/// A pair that cross-react: an allergy to `allergen` is a reason to question `substance`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrossReaction {
    /// The substance the patient is allergic to.
    pub allergen: String,
    /// The substance that may react.
    pub substance: String,
    /// Where this comes from.
    pub source: String,
}

/// The result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AllergyCheck {
    /// Not known, and why. Never read as clear.
    Unknown {
        /// Why.
        reason: String,
    },
    /// Allergies were asked about and none matches.
    Clear,
    /// A match: the medicine, and the allergy it matched.
    Conflict {
        /// The medicine's substance.
        substance: String,
        /// The recorded allergy.
        allergen: String,
    },
}

fn same(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// Check one substance against what is recorded. Pure.
#[must_use]
pub fn check(status: &AllergyStatus, substance: &str, cross: &[CrossReaction]) -> AllergyCheck {
    if says_nothing(substance) {
        return AllergyCheck::Unknown {
            reason: "the medicine has no name".to_string(),
        };
    }
    let allergens = match status {
        AllergyStatus::NotAsked => {
            return AllergyCheck::Unknown {
                reason: "allergies were not asked about or not recorded".to_string(),
            };
        }
        AllergyStatus::NoKnownAllergies => return AllergyCheck::Clear,
        AllergyStatus::Known(list) if list.iter().all(|a| says_nothing(a)) => {
            return AllergyCheck::Unknown {
                reason: "the allergy list says there are allergies but names none".to_string(),
            };
        }
        AllergyStatus::Known(list) => list,
    };
    for allergen in allergens.iter().filter(|a| !says_nothing(a)) {
        let direct = same(allergen, substance);
        let crossed = cross
            .iter()
            .any(|c| same(&c.allergen, allergen) && same(&c.substance, substance));
        if direct || crossed {
            return AllergyCheck::Conflict {
                substance: substance.trim().to_string(),
                allergen: allergen.trim().to_string(),
            };
        }
    }
    if allergens.iter().any(|a| says_nothing(a)) {
        return AllergyCheck::Unknown {
            reason: "none of the named allergies matches, and one on the list has no name"
                .to_string(),
        };
    }
    AllergyCheck::Clear
}
