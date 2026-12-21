//! Is a bed available? Only a bed that is **known** to be free, recently, is available.
//!
//! A bed whose status is unknown, or whose "free" is older than the caller's limit, or has no time, or has a time in the
//! future, is **Unknown**: never available. A bed that is occupied, being cleaned or blocked is not available.

use serde::{Deserialize, Serialize};

/// What is recorded about a bed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    /// Free.
    Free,
    /// A patient is in it.
    Occupied,
    /// Being cleaned.
    Cleaning,
    /// Out of use, with a reason.
    Blocked {
        /// Why. A blank reason still blocks the bed.
        reason: String,
    },
    /// Not known.
    Unknown,
}

/// A bed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bed {
    /// An identifier for the bed.
    pub id: String,
    /// Its status.
    pub status: Status,
    /// When the status was recorded, seconds since 1970-01-01T00:00:00Z, or absent.
    pub updated_unix: Option<i64>,
}

/// Whether a bed can be used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Availability {
    /// Known to be free.
    Available,
    /// Known not to be free.
    NotAvailable,
    /// Not known, and why. Never read as available.
    Unknown {
        /// Why.
        reason: String,
    },
}

fn unknown(reason: &str) -> Availability {
    Availability::Unknown {
        reason: reason.to_string(),
    }
}

/// The availability of a bed at `now`, trusting a "free" no older than `max_age_seconds`. Pure.
#[must_use]
pub fn availability(bed: &Bed, now: i64, max_age_seconds: i64) -> Availability {
    match &bed.status {
        Status::Occupied | Status::Cleaning | Status::Blocked { .. } => Availability::NotAvailable,
        Status::Unknown => unknown("the status is not known"),
        Status::Free => {
            if max_age_seconds < 0 {
                return unknown("the age limit is negative");
            }
            let Some(updated) = bed.updated_unix else {
                return unknown("nobody recorded when it was last confirmed free");
            };
            match now.checked_sub(updated) {
                None => unknown("the times cannot be compared"),
                Some(age) if age < 0 => unknown("the status is dated in the future"),
                Some(age) if age > max_age_seconds => unknown("the status is too old to trust"),
                Some(_) => Availability::Available,
            }
        }
    }
}
