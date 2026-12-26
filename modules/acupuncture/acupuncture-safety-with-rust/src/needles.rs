//! Did every needle that went in come out again? One left in a place that nobody counted is still a needle left in.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The needles at one place on the body.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    /// The place.
    pub name: String,
    /// How many went in. Absent when nobody counted.
    pub put_in: Option<u32>,
    /// How many came out. Absent when nobody counted.
    pub taken_out: Option<u32>,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Needles {
    /// Some may still be in. Look there before the person gets up.
    StillIn {
        /// The places where fewer came out than went in.
        places: Vec<String>,
        /// The places where the count is not known, or where more came out than went in.
        not_known: Vec<String>,
    },
    /// As many came out as went in, at every place.
    AllOut,
    /// Not known. Never read as all out.
    Unknown {
        /// The places where the count is not known, or where more came out than went in.
        not_known: Vec<String>,
    },
}

/// Are they all out? The places are each counted by themselves: one too many here does not make up for one too few there. Absent
/// when nobody wrote where needles went. Pure.
#[must_use]
pub fn needles(places: Option<&[Place]>) -> Needles {
    let (mut still, mut not_known) = (Vec::new(), Vec::new());
    let places = places.filter(|p| !p.is_empty());
    let Some(places) = places else {
        return Needles::Unknown { not_known };
    };
    for place in places {
        let name = place.name.clone();
        match (place.put_in, place.taken_out) {
            (Some(put), Some(out)) if out < put => still.push(name),
            (Some(put), Some(out)) if out == put && !says_nothing(&name) => {}
            _ => not_known.push(name),
        }
    }
    if !still.is_empty() {
        Needles::StillIn {
            places: still,
            not_known,
        }
    } else if not_known.is_empty() {
        Needles::AllOut
    } else {
        Needles::Unknown { not_known }
    }
}
