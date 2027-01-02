//! Was this part of the body treated with radiation before? Nobody having asked is not "never".

use crate::blank::says_nothing;
use crate::decimal_sum::Sum;
use serde::{Deserialize, Serialize};

/// One earlier course.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Course {
    /// The part of the body.
    pub part: String,
    /// The dose, worked out so that it can be added to the new one. Absent when nobody knows.
    pub dose: Option<f64>,
}

/// The earlier radiotherapy.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Earlier {
    /// Nobody asked.
    NotAsked,
    /// Somebody found that there was none.
    Never {
        /// Who.
        by: String,
    },
    /// These courses.
    These(Vec<Course>),
}

/// The caller's limit for one part of the body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Limit {
    /// The document it comes from.
    pub source: String,
    /// The part of the body.
    pub part: String,
    /// The most in a lifetime. More than nothing.
    pub most: f64,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Total {
    /// More than the most.
    Over {
        /// The doses that are known, with the new one.
        at_least: f64,
    },
    /// No more than the most.
    Within {
        /// The doses, with the new one.
        total: f64,
        /// The other parts that were treated. One of them may overlap this one: a name does not say.
        other_parts: Vec<String>,
    },
    /// Not known. Never read as within.
    Unknown {
        /// The doses that are known, with the new one, or absent when nothing could be added up.
        at_least: Option<f64>,
    },
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Add the new dose to the earlier ones for one part of the body. Doses can be added only when they were worked out to be alike,
/// which the caller has to do: the same dose in fewer treatments does more. Pure.
#[must_use]
pub fn total(earlier: &Earlier, new_dose: f64, limit: &Limit) -> Total {
    let some = |d: f64| d.is_finite() && d > 0.0_f64;
    if says_nothing(&limit.source)
        || says_nothing(&limit.part)
        || !some(limit.most)
        || !some(new_dose)
    {
        return Total::Unknown { at_least: None };
    }
    let (courses, mut all_known): (&[Course], bool) = match earlier {
        Earlier::NotAsked => (&[], false),
        Earlier::Never { by } => (&[], !says_nothing(by)),
        Earlier::These(list) => (list, !list.is_empty()),
    };
    let mut doses = vec![new_dose];
    let mut other_parts = Vec::new();
    for course in courses {
        if says_nothing(&course.part) {
            all_known = false;
        } else if norm(&course.part) != norm(&limit.part) {
            other_parts.push(course.part.clone());
        } else if let Some(dose) = course.dose.filter(|d| some(*d)) {
            doses.push(dose);
        } else {
            all_known = false;
        }
    }
    // Added and compared as the decimals are written, and rounded once for the answer.
    let (Some(exact), Some(most)) = (Sum::of(doses), Sum::of([limit.most])) else {
        return Total::Unknown { at_least: None };
    };
    let Some(sum) = exact.value() else {
        return Total::Unknown { at_least: None };
    };
    if exact > most {
        Total::Over { at_least: sum }
    } else if all_known {
        Total::Within {
            total: sum,
            other_parts,
        }
    } else {
        Total::Unknown {
            at_least: Some(sum),
        }
    }
}
