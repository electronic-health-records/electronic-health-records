//! Is this the place that was biopsied? Confirmed only from what was written and photographed then.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// A side of the body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    /// The patient's left.
    Left,
    /// The patient's right.
    Right,
    /// In the middle.
    Middle,
}

/// A place on the skin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    /// The part of the body, in the caller's words.
    pub body_site: String,
    /// The side, or absent when nobody wrote it.
    pub side: Option<Side>,
}

/// What the patient says about the place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Patient {
    /// It is the place.
    Agrees,
    /// It is not.
    Disagrees,
    /// The patient was asked and cannot say, as with a place on the back.
    CannotSay,
    /// Nobody asked.
    NotAsked,
}

/// What was done to confirm the place.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Confirming {
    /// The identifier of the photograph taken at the biopsy, if there is one.
    pub photograph: Option<String>,
    /// Who compared the place with it, if somebody did.
    pub compared_by: Option<String>,
    /// What the patient says.
    pub patient: Patient,
}

/// A thing against the place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Against {
    /// The part of the body differs, or is not written.
    BodySite,
    /// The side is not written.
    SideNotWritten,
    /// The side differs.
    Side,
    /// There is no photograph from the biopsy.
    NoPhotograph,
    /// Nobody who is named compared the place with it.
    NobodyCompared,
    /// The patient says that it is another place.
    PatientDisagrees,
    /// Nobody asked the patient.
    PatientNotAsked,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Site {
    /// Nothing is against it.
    Confirmed,
    /// Do not cut yet.
    NotConfirmed {
        /// Every thing against it.
        against: Vec<Against>,
    },
}

fn same(a: &str, b: &str) -> bool {
    !says_nothing(a) && a.trim().to_lowercase() == b.trim().to_lowercase()
}

fn written(text: Option<&String>) -> bool {
    text.is_some_and(|t| !says_nothing(t))
}

/// Is this the place that was biopsied? Pure.
#[must_use]
pub fn confirm(biopsied: &Place, here: &Place, how: &Confirming) -> Site {
    let mut against = Vec::new();
    if !same(&biopsied.body_site, &here.body_site) {
        against.push(Against::BodySite);
    }
    match (biopsied.side, here.side) {
        (Some(a), Some(b)) if a == b => {}
        (Some(_), Some(_)) => against.push(Against::Side),
        _ => against.push(Against::SideNotWritten),
    }
    if !written(how.photograph.as_ref()) {
        against.push(Against::NoPhotograph);
    } else if !written(how.compared_by.as_ref()) {
        against.push(Against::NobodyCompared);
    }
    match how.patient {
        Patient::Agrees | Patient::CannotSay => {}
        Patient::Disagrees => against.push(Against::PatientDisagrees),
        Patient::NotAsked => against.push(Against::PatientNotAsked),
    }
    if against.is_empty() {
        Site::Confirmed
    } else {
        Site::NotConfirmed { against }
    }
}
