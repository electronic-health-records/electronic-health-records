//! Does a joint move less than the one on the other side? Only like is compared with like, and "it hurt too much to test"
//! is not "nothing found".

use crate::blank::says_nothing;
use crate::decimal_difference::difference;
use serde::{Deserialize, Serialize};

/// A side of the body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    /// The patient's left.
    Left,
    /// The patient's right.
    Right,
}

/// Who moved the joint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MovedBy {
    /// The patient.
    Patient,
    /// The examiner.
    Examiner,
}

/// What was found.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Found {
    /// It moved this far, in degrees.
    Degrees(f64),
    /// It could not be tested.
    CouldNotTest {
        /// Why.
        reason: String,
    },
}

/// One measurement.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Measure {
    /// The joint.
    pub joint: String,
    /// The movement.
    pub movement: String,
    /// The side, or absent when nobody wrote it.
    pub side: Option<Side>,
    /// Who moved it.
    pub moved_by: MovedBy,
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// What was found.
    pub found: Found,
}

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The least difference that counts, in degrees. More than nothing.
    pub least_difference: f64,
    /// The longest time between the two measurements, in seconds.
    pub within_seconds: i64,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Compared {
    /// This side moves less.
    Less {
        /// The side.
        side: Side,
        /// By this many degrees.
        by: f64,
    },
    /// The difference is less than the rule asks. Both may be limited.
    Alike,
    /// Not known. Never read as alike.
    Unknown {
        /// Why.
        reason: String,
    },
}

fn same(a: &str, b: &str) -> bool {
    !says_nothing(a) && a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// Compare two measurements, one of each side. Pure.
#[must_use]
pub fn compare(a: &Measure, b: &Measure, rule: &Rule) -> Compared {
    let unknown = |reason: &str| Compared::Unknown {
        reason: reason.to_string(),
    };
    if says_nothing(&rule.source)
        || !rule.least_difference.is_finite()
        || rule.least_difference <= 0.0_f64
    {
        return unknown("the rule has no source, or makes no sense");
    }
    let (Some(side_a), Some(side_b)) = (a.side, b.side) else {
        return unknown("a measurement does not say which side it is of");
    };
    if side_a == side_b {
        return unknown("both measurements are of one side");
    }
    if !same(&a.joint, &b.joint) || !same(&a.movement, &b.movement) || a.moved_by != b.moved_by {
        return unknown("the measurements are not of the same movement, made in the same way");
    }
    let apart = a.at_unix.checked_sub(b.at_unix).and_then(i64::checked_abs);
    if apart.is_none_or(|s| s > rule.within_seconds) {
        return unknown("the measurements were taken too far apart");
    }
    let (Found::Degrees(x), Found::Degrees(y)) = (&a.found, &b.found) else {
        return unknown("a side could not be tested");
    };
    // No joint turns further than a full circle.
    if !(x.abs() <= 360.0_f64 && y.abs() <= 360.0_f64) {
        return unknown("an angle cannot be right");
    }
    let (less, more, side) = if x < y {
        (*x, *y, side_a)
    } else {
        (*y, *x, side_b)
    };
    match difference(more, less, rule.least_difference) {
        Some(gap) if gap.reaches => Compared::Less { side, by: gap.by },
        Some(_) => Compared::Alike,
        None => unknown("the angle difference cannot be represented"),
    }
}
