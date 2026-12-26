//! Will an oxygen cylinder last the journey, with some to spare?

use serde::{Deserialize, Serialize};

/// A cylinder in use.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Cylinder {
    /// The oxygen in it, in litres. Absent when nobody read the gauge.
    pub litres: Option<f64>,
    /// The flow, in litres a minute. Absent when nobody knows.
    pub litres_a_minute: Option<f64>,
}

/// The answer.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Lasts {
    /// It lasts the journey and the time to spare.
    LongEnough {
        /// How long it lasts at this flow, in minutes.
        minutes: f64,
    },
    /// It does not.
    TooShort {
        /// How long it lasts at this flow, in minutes.
        minutes: f64,
    },
    /// Not known. Never read as long enough.
    Unknown,
}

/// Does it last? The journey and the time to spare are in minutes; the time to spare is the caller's, and may not be left
/// out: nought is a choice that somebody makes. Pure.
#[must_use]
pub fn lasts(cylinder: &Cylinder, journey_minutes: f64, spare_minutes: f64) -> Lasts {
    let (Some(litres), Some(flow)) = (cylinder.litres, cylinder.litres_a_minute) else {
        return Lasts::Unknown;
    };
    let needed = journey_minutes + spare_minutes;
    let minutes = litres / flow;
    let sensible = litres >= 0.0_f64
        && flow > 0.0_f64
        && journey_minutes > 0.0_f64
        && spare_minutes >= 0.0_f64
        && needed.is_finite()
        && minutes.is_finite();
    if !sensible {
        Lasts::Unknown
    } else if minutes >= needed {
        Lasts::LongEnough { minutes }
    } else {
        Lasts::TooShort { minutes }
    }
}
