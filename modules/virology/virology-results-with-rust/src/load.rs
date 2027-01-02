//! The change between two viral loads, in powers of ten.
//!
//! A load under the limit of a test is somewhere from nothing to the limit. It is compared only when each value it may have
//! gives the same answer.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// A load.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Load {
    /// Measured.
    Is(f64),
    /// Under what the test can measure.
    Under(f64),
    /// Over what the test can measure.
    Over(f64),
}

/// A result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Taken {
    /// The load, or absent when there is no result.
    pub load: Option<Load>,
    /// Its unit.
    pub unit: String,
    /// The test that was used.
    pub test: String,
}

/// The change.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Change {
    /// It fell by at least the least change.
    Fell,
    /// It rose by at least the least change.
    Rose,
    /// It changed by less than that.
    Little,
    /// Both are under the limit of the test. Not the same as equal, and not nothing.
    BothUnder,
    /// It cannot be told.
    NotComparable {
        /// Why.
        reason: String,
    },
}

/// More than the error of two logarithms, and far less than any test can tell apart.
const ROUNDING: f64 = 1e-9;

/// The lowest and the highest power of ten a load may have.
fn powers(load: Load) -> Option<(f64, f64)> {
    let power = |v: f64| (v.is_finite() && v > 0.0_f64).then(|| v.log10());
    match load {
        Load::Is(v) => power(v).map(|p| (p, p)),
        Load::Under(v) => power(v).map(|p| (f64::NEG_INFINITY, p)),
        Load::Over(v) => power(v).map(|p| (p, f64::INFINITY)),
    }
}

/// The change from the first load to the second, against the least change in powers of ten that matters. Pure.
#[must_use]
pub fn change(first: &Taken, second: &Taken, least_powers: f64) -> Change {
    let not = |reason: &str| Change::NotComparable {
        reason: reason.to_string(),
    };
    if !least_powers.is_finite() || least_powers <= 0.0_f64 {
        return not("the least change cannot be used");
    }
    if [&first.unit, &first.test, &second.unit, &second.test]
        .iter()
        .any(|named| says_nothing(named))
    {
        return not("a unit or a test is not named");
    }
    if first.unit.trim() != second.unit.trim() || first.test.trim() != second.test.trim() {
        return not("they are in two units or by two tests");
    }
    let (Some(a), Some(b)) = (first.load, second.load) else {
        return not("a result is missing");
    };
    let (Some((a_low, a_high)), Some((b_low, b_high))) = (powers(a), powers(b)) else {
        return not("a load is not a usable number");
    };
    if matches!((a, b), (Load::Under(_), Load::Under(_))) {
        return Change::BothUnder;
    }
    // The least and the most it can have risen, over every value the two may have.
    let (least, most) = (b_low - a_high, b_high - a_low);
    // The logarithm of 40 less that of 4 is not quite 1: a change of exactly the least counts.
    let enough = least_powers - ROUNDING;
    if most <= -enough {
        Change::Fell
    } else if least >= enough {
        Change::Rose
    } else if least > -enough && most < enough {
        Change::Little
    } else {
        not("a load is outside what the test can measure, and the change could be either")
    }
}
