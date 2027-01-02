//! Does an ordered dose agree with the one worked out from the person's weight or body surface?

use crate::blank::says_nothing;
use crate::decimal_product::product;
use crate::decimal_sum::Sum;
use serde::{Deserialize, Serialize};

/// How the dose is worked out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Basis {
    /// The protocol it comes from.
    pub source: String,
    /// The dose for one unit of the measure, such as for each square metre.
    pub for_one_unit: f64,
    /// The most that may be given at once, when the protocol has one.
    pub most: Option<f64>,
    /// How far an order may be from the dose worked out, in percent of it.
    pub tolerance_percent: f64,
    /// How long a measure lasts, in seconds.
    pub measure_lasts_seconds: i64,
}

/// The person's weight or body surface, in the unit that the protocol uses.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Measure {
    /// How much.
    pub value: f64,
    /// When it was measured, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
}

/// A dose that was lowered on purpose.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lowered {
    /// What is left of the full dose, in percent: more than nothing and less than 100.
    pub to_percent: f64,
    /// Why.
    pub reason: String,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Dose {
    /// They agree. This does not say that the medicine is right.
    Agrees {
        /// The dose worked out.
        expected: f64,
    },
    /// The order is higher than the tolerance allows.
    TooHigh {
        /// The dose worked out.
        expected: f64,
    },
    /// It is lower.
    TooLow {
        /// The dose worked out.
        expected: f64,
    },
    /// Not known. Never read as agrees.
    Unknown {
        /// Why.
        reason: String,
    },
}

fn some(n: f64) -> bool {
    n.is_finite() && n > 0.0_f64
}

/// Compare the order. Pure.
#[must_use]
pub fn dose(
    ordered: Option<f64>,
    measure: Option<&Measure>,
    lowered: Option<&Lowered>,
    basis: &Basis,
    now: i64,
) -> Dose {
    let unknown = |reason: &str| Dose::Unknown {
        reason: reason.to_string(),
    };
    if says_nothing(&basis.source)
        || !some(basis.for_one_unit)
        || !basis.most.is_none_or(some)
        || !(0.0_f64..100.0_f64).contains(&basis.tolerance_percent)
    {
        return unknown("the protocol has no source, or makes no sense");
    }
    let Some(ordered) = ordered.filter(|d| some(*d)) else {
        return unknown("there is no ordered dose that can be right");
    };
    let fresh = |m: &&Measure| {
        some(m.value)
            && now
                .checked_sub(m.at_unix)
                .is_some_and(|age| (0_i64..=basis.measure_lasts_seconds).contains(&age))
    };
    let Some(measure) = measure.filter(fresh) else {
        return unknown("the weight or body surface was not measured lately");
    };
    let share = match lowered {
        None => 100.0_f64,
        Some(l) if some(l.to_percent) && l.to_percent < 100.0_f64 && !says_nothing(&l.reason) => {
            l.to_percent
        }
        Some(_) => return unknown("the dose was lowered with no reason, or by no sensible amount"),
    };
    // Worked as the decimals are written, so that an order exactly on the tolerance is on it.
    let full = product(
        product(product(basis.for_one_unit, measure.value), share),
        0.01_f64,
    );
    let expected = basis.most.map_or(full, |most| full.min(most));
    let slack = product(product(expected, basis.tolerance_percent), 0.01_f64);
    if !some(expected) || !slack.is_finite() {
        unknown("the dose cannot be worked out")
    } else if Sum::of([ordered]) > Sum::of([expected, slack]) {
        Dose::TooHigh { expected }
    } else if Sum::of([ordered, slack]) < Sum::of([expected]) {
        Dose::TooLow { expected }
    } else {
        Dose::Agrees { expected }
    }
}
