//! Before an operation on one kidney: what is known of the other?

use serde::{Deserialize, Serialize};

/// A side of the patient.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    /// The patient's left.
    Left,
    /// The patient's right.
    Right,
}

/// What is known of a kidney.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kidney {
    /// It is recorded that it works.
    Works,
    /// It is there and does not work, or not well enough.
    DoesNotWork,
    /// There is none.
    Absent,
    /// Nobody recorded anything.
    NotKnown,
}

/// What to say before the operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Before {
    /// The other kidney is recorded to work.
    OtherWorks,
    /// The other is absent or does not work: this one is the only one that may.
    OnlyKidney,
    /// Nobody knows about the other. Never read as working.
    OtherNotKnown,
    /// There is no kidney on the side of the operation: the side, or the record, is wrong.
    NothingThere,
    /// Nobody said which side.
    SideNotSaid,
}

/// What to say before an operation on a side. Pure.
#[must_use]
pub const fn before(side: Option<Side>, left: Kidney, right: Kidney) -> Before {
    let (this, other) = match side {
        None => return Before::SideNotSaid,
        Some(Side::Left) => (left, right),
        Some(Side::Right) => (right, left),
    };
    match (this, other) {
        (Kidney::Absent, _) => Before::NothingThere,
        (_, Kidney::Works) => Before::OtherWorks,
        (_, Kidney::DoesNotWork | Kidney::Absent) => Before::OnlyKidney,
        (_, Kidney::NotKnown) => Before::OtherNotKnown,
    }
}
