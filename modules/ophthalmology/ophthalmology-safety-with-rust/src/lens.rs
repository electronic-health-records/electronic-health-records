//! Is the lens in the hand the one that was planned for this eye? Every difference is told.

use crate::acuity::Eye;
use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plan {
    /// The patient's identifier.
    pub patient: String,
    /// The eye, or absent when nobody wrote it.
    pub eye: Option<Eye>,
    /// The model of the lens.
    pub model: String,
    /// Its power, in hundredths of a dioptre.
    pub power_hundredths: i32,
    /// Who checked the plan.
    pub checked_by: String,
}

/// The lens in the hand, and where it is about to go.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InHand {
    /// The identifier of the patient on the table.
    pub patient: String,
    /// The eye that is prepared, or absent when it is not marked.
    pub eye: Option<Eye>,
    /// The model on the box.
    pub model: String,
    /// The power on the box, in hundredths of a dioptre.
    pub power_hundredths: i32,
    /// The first moment it may no longer be used, or absent when it cannot be read.
    pub expires_unix: Option<i64>,
}

/// A difference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difference {
    /// The patient is another, or is not named.
    Patient,
    /// The eye is another, or is not written on both.
    Eye,
    /// The model is another, or is not written.
    Model,
    /// The power is another.
    Power,
    /// It has expired, or nobody can read when it does.
    Expired,
    /// Nobody who is named checked the plan.
    PlanNotChecked,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lens {
    /// Nothing differs from the plan.
    AsPlanned,
    /// Stop.
    Stop {
        /// Every difference.
        differences: Vec<Difference>,
    },
}

fn same(a: &str, b: &str) -> bool {
    !says_nothing(a) && a.trim() == b.trim()
}

/// Compare the lens in the hand with the plan. Pure.
#[must_use]
pub fn check(plan: &Plan, hand: &InHand, now: i64) -> Lens {
    let differences: Vec<Difference> = [
        (!same(&plan.patient, &hand.patient), Difference::Patient),
        (plan.eye.is_none() || plan.eye != hand.eye, Difference::Eye),
        (!same(&plan.model, &hand.model), Difference::Model),
        (
            plan.power_hundredths != hand.power_hundredths,
            Difference::Power,
        ),
        (
            hand.expires_unix.is_none_or(|at| now >= at),
            Difference::Expired,
        ),
        (says_nothing(&plan.checked_by), Difference::PlanNotChecked),
    ]
    .into_iter()
    .filter_map(|(differs, what)| differs.then_some(what))
    .collect();
    if differences.is_empty() {
        Lens::AsPlanned
    } else {
        Lens::Stop { differences }
    }
}
