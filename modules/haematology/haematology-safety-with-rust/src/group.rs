//! Is a blood group confirmed? By two samples taken apart that agree. One sample may be somebody else's.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// A sample that was grouped.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sample {
    /// The sample's identifier.
    pub id: String,
    /// The patient's identifier on it.
    pub patient_id: String,
    /// Who took it.
    pub taken_by: String,
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub taken_unix: i64,
    /// The group that was found, in the caller's words, or absent when there is none yet.
    pub group: Option<String>,
}

/// What makes two samples be taken apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Apart {
    /// The least time between them, in seconds. More than nothing.
    pub least_seconds: i64,
    /// True when two people must have taken them.
    pub by_two_people: bool,
}

/// The group.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Group {
    /// Two samples taken apart agree, and none disagrees.
    Confirmed {
        /// The group.
        group: String,
    },
    /// Samples agree, and none was taken apart from another.
    NotConfirmed {
        /// The group they give.
        group: String,
    },
    /// Samples disagree: one may be of another person.
    Conflict,
    /// Not known.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// A name or an identifier as compared: capitals and extra spaces do not make two of one.
fn one_spelling(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

fn apart(a: &Sample, b: &Sample, rule: Apart) -> bool {
    one_spelling(&a.id) != one_spelling(&b.id)
        && a.taken_unix
            .checked_sub(b.taken_unix)
            .is_some_and(|s| s >= rule.least_seconds)
        && (!rule.by_two_people
            || (!says_nothing(&a.taken_by)
                && !says_nothing(&b.taken_by)
                && one_spelling(&a.taken_by) != one_spelling(&b.taken_by)))
}

/// The blood group of a patient, by their samples. Pure.
#[must_use]
pub fn group(patient_id: &str, samples: &[Sample], rule: Apart) -> Group {
    let unknown = |reason: &str| Group::Unknown {
        reason: reason.to_string(),
    };
    if says_nothing(patient_id) || rule.least_seconds <= 0 {
        return unknown("there is no patient, or no usable rule");
    }
    if samples
        .iter()
        .any(|s| s.patient_id.trim() != patient_id.trim() || says_nothing(&s.id))
    {
        return unknown("a sample is of another patient or has no identifier");
    }
    let grouped: Vec<(&Sample, &str)> = samples
        .iter()
        .filter_map(|s| {
            s.group
                .as_deref()
                .map(str::trim)
                .filter(|g| !says_nothing(g))
                .map(|g| (s, g))
        })
        .collect();
    let Some((_, first)) = grouped.first() else {
        return unknown("no sample was grouped");
    };
    if grouped.iter().any(|(_, g)| g != first) {
        return Group::Conflict;
    }
    let group = (*first).to_string();
    if grouped
        .iter()
        .any(|(a, _)| grouped.iter().any(|(b, _)| apart(a, b, rule)))
    {
        Group::Confirmed { group }
    } else {
        Group::NotConfirmed { group }
    }
}
