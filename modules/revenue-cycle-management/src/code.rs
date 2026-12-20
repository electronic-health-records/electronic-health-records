//! Coded diagnoses, procedures and services.
//!
//! Only the shape of a code is checked. No code set is included: several are licensed (CPT is the American Medical
//! Association's, SNOMED CT is SNOMED International's), and whether a code exists, or is billable on a date, is a
//! question for a terminology service.

use crate::error::{Error, invalid};
use serde::{Deserialize, Serialize};

/// The system a code belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum CodeSystem {
    /// ICD-10 as the World Health Organization publishes it, and the national editions with its shape.
    Icd10,
    /// ICD-10-CM, the United States clinical modification.
    Icd10Cm,
    /// OPCS-4, interventions and procedures in the United Kingdom.
    Opcs4,
    /// Current Procedural Terminology.
    Cpt,
    /// HCPCS Level II.
    Hcpcs,
    /// SNOMED CT concept identifiers.
    SnomedCt,
    /// Any other system, by a name or URI the caller chooses. Only an empty code is refused.
    Other(String),
}

/// A code and its system.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "RawCode")]
pub struct Code {
    system: CodeSystem,
    code: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCode {
    system: CodeSystem,
    code: String,
}

impl TryFrom<RawCode> for Code {
    type Error = Error;
    fn try_from(raw: RawCode) -> Result<Self, Error> {
        Self::new(raw.system, raw.code)
    }
}

impl Code {
    /// A code whose shape fits its system. It is kept as written: upper case is expected, and nothing is corrected.
    ///
    /// # Errors
    /// [`Error::Invalid`] when the shape does not fit.
    pub fn new(system: CodeSystem, code: impl Into<String>) -> Result<Self, Error> {
        let code = code.into();
        if fits(&system, &code) {
            Ok(Self { system, code })
        } else {
            Err(invalid(
                "code",
                "does not have the shape of its code system",
            ))
        }
    }

    /// The system.
    #[must_use]
    pub const fn system(&self) -> &CodeSystem {
        &self.system
    }

    /// The code as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.code
    }
}

fn digit(c: char) -> bool {
    c.is_ascii_digit()
}

fn upper(c: char) -> bool {
    c.is_ascii_uppercase()
}

fn upper_or_digit(c: char) -> bool {
    upper(c) || digit(c)
}

/// A three-character category, then at most `longest` characters after an optional point. A point needs something after it.
fn category(code: &str, third: fn(char) -> bool, rest: fn(char) -> bool, longest: usize) -> bool {
    let mut chars = code.chars();
    let head = chars.next().is_some_and(upper)
        && chars.next().is_some_and(digit)
        && chars.next().is_some_and(third);
    let tail = chars.as_str();
    let after = tail.strip_prefix('.').unwrap_or(tail);
    let pointless = after.len() == tail.len() || !after.is_empty();
    head && pointless && after.len() <= longest && after.chars().all(rest)
}

fn fits(system: &CodeSystem, code: &str) -> bool {
    match system {
        CodeSystem::Icd10 => category(code, digit, upper_or_digit, 2),
        CodeSystem::Icd10Cm => category(code, upper_or_digit, upper_or_digit, 4),
        CodeSystem::Opcs4 => category(code, digit, digit, 1),
        CodeSystem::Cpt => {
            code.len() == 5
                && code.chars().take(4).all(digit)
                && code.chars().last().is_some_and(upper_or_digit)
        }
        CodeSystem::Hcpcs => {
            code.len() == 5
                && code.chars().next().is_some_and(upper)
                && code.chars().skip(1).all(digit)
        }
        CodeSystem::SnomedCt => {
            (6..=18).contains(&code.len()) && code.chars().all(digit) && !code.starts_with('0')
        }
        CodeSystem::Other(name) => !name.trim().is_empty() && !code.trim().is_empty(),
    }
}
