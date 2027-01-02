//! A census of beds. An occupancy that cannot be exact is given as a **range**, never as one number that pretends.
//!
//! Beds whose availability is unknown are counted on their own. Occupancy is in basis points (hundredths of a percent), as
//! whole numbers; there is none for an empty set of beds.

use crate::bed::{Availability, Bed, Status, availability};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Census {
    /// All beds.
    pub total: usize,
    /// Known to be free.
    pub available: usize,
    /// With a patient in them.
    pub occupied: usize,
    /// Cleaning or blocked.
    pub out_of_use: usize,
    /// Not known to be free, and not known not to be.
    pub unknown: usize,
    /// Occupied beds as basis points of all beds, assuming every unknown bed is free. Absent with no beds.
    pub occupancy_bp_low: Option<u32>,
    /// The same, assuming every unknown bed is occupied. Absent with no beds.
    pub occupancy_bp_high: Option<u32>,
}

fn basis_points(part: usize, whole: usize) -> Option<u32> {
    if whole == 0 {
        return None;
    }
    let part = u64::try_from(part).ok()?;
    let whole = u64::try_from(whole).ok()?;
    let scaled = part.checked_mul(10_000)?;
    u32::try_from(scaled.checked_div(whole)?).ok()
}

/// What one row says of a bed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    Available,
    Occupied,
    OutOfUse,
    Unknown,
}

fn class(bed: &Bed, now: i64, max_age_seconds: i64) -> Class {
    match bed.status {
        Status::Occupied => Class::Occupied,
        Status::Cleaning | Status::Blocked { .. } => Class::OutOfUse,
        _ if availability(bed, now, max_age_seconds) == Availability::Available => Class::Available,
        _ => Class::Unknown,
    }
}

/// Count beds at `now`. A bed listed more than once, by its id, counts once, and as unknown where its rows differ; a row
/// with no id is a bed of its own.
/// Pure.
#[must_use]
pub fn census(beds: &[Bed], now: i64, max_age_seconds: i64) -> Census {
    let mut by_id: BTreeMap<&str, Class> = BTreeMap::new();
    let mut nameless = Vec::new();
    for bed in beds {
        let says = class(bed, now, max_age_seconds);
        // With no id there is nothing to say two rows are one bed.
        if bed.id.trim().is_empty() {
            nameless.push(says);
            continue;
        }
        by_id
            .entry(bed.id.trim())
            .and_modify(|held| {
                if *held != says {
                    *held = Class::Unknown;
                }
            })
            .or_insert(says);
    }
    let classes: Vec<Class> = by_id.into_values().chain(nameless).collect();
    let count = |wanted: Class| classes.iter().filter(|c| **c == wanted).count();
    let total = classes.len();
    let occupied = count(Class::Occupied);
    let unknown = count(Class::Unknown);
    // An unknown bed may be occupied, so the high end counts it. Occupancy is occupied beds over all beds.
    let high = occupied.checked_add(unknown);
    Census {
        total,
        available: count(Class::Available),
        occupied,
        out_of_use: count(Class::OutOfUse),
        unknown,
        occupancy_bp_low: basis_points(occupied, total),
        occupancy_bp_high: high.and_then(|h| basis_points(h, total)),
    }
}

/// How short of beds a number of waiting patients leaves a site.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shortfall {
    /// Short by at least this many, if every unknown bed is free.
    pub best_case: usize,
    /// Short by at most this many, if no unknown bed is free.
    pub worst_case: usize,
}

fn short_by(wanted: usize, have: usize) -> usize {
    if wanted > have {
        wanted.abs_diff(have)
    } else {
        0
    }
}

/// The shortfall of beds for `waiting` patients. Pure.
#[must_use]
pub fn shortfall(waiting: usize, census: &Census) -> Shortfall {
    let worst_case = short_by(waiting, census.available);
    Shortfall {
        best_case: short_by(worst_case, census.unknown),
        worst_case,
    }
}
