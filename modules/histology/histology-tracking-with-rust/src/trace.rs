//! Specimens, the blocks cut from them and the slides cut from those: does each lead back to one specimen of its own case?

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// What a part is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    /// What was taken from the patient.
    Specimen,
    /// A block made from a specimen.
    Block,
    /// A slide made from a block, or straight from a specimen.
    Slide,
}

/// One part.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Part {
    /// Its identifier.
    pub id: String,
    /// The case it belongs to.
    pub case_id: String,
    /// What it is.
    pub kind: Kind,
    /// The part it was made from. A specimen has none.
    pub made_from: Option<String>,
}

/// Something wrong with a part.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Problem {
    /// The part.
    pub id: String,
    /// What is wrong.
    pub why: String,
}

/// Where a part came from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Origin {
    /// This specimen.
    Specimen {
        /// Its identifier.
        id: String,
    },
    /// Not known. Never a guess.
    Unknown {
        /// Why.
        reason: String,
    },
}

fn step<'a>(parts: &'a [Part], part: &Part) -> Result<Option<&'a Part>, &'static str> {
    if says_nothing(&part.id) || says_nothing(&part.case_id) {
        return Err("it has no identifier or no case");
    }
    if parts.iter().filter(|p| p.id == part.id).count() != 1 {
        return Err("its identifier is used more than once");
    }
    let Some(from) = &part.made_from else {
        return match part.kind {
            Kind::Specimen => Ok(None),
            Kind::Block | Kind::Slide => Err("it does not say what it was made from"),
        };
    };
    let mut parents = parts.iter().filter(|p| p.id == *from);
    let Some(parent) = parents.next() else {
        return Err("what it was made from is not there");
    };
    if parents.next().is_some() {
        return Err("the identifier of what it was made from is used more than once");
    }
    if parent.case_id != part.case_id {
        return Err("what it was made from belongs to another case");
    }
    match (part.kind, parent.kind) {
        (Kind::Block | Kind::Slide, Kind::Specimen) | (Kind::Slide, Kind::Block) => {
            Ok(Some(parent))
        }
        _ => Err("it cannot be made from that kind of part"),
    }
}

/// Everything wrong in a set of parts, in their order. Pure.
#[must_use]
pub fn problems(parts: &[Part]) -> Vec<Problem> {
    parts
        .iter()
        .filter_map(|p| {
            step(parts, p).err().map(|why| Problem {
                id: p.id.clone(),
                why: why.to_string(),
            })
        })
        .collect()
}

/// The specimen a part came from. Each step is to a kind that comes earlier, so the walk ends. Pure.
#[must_use]
pub fn origin(parts: &[Part], id: &str) -> Origin {
    let Some(mut part) = parts.iter().find(|p| p.id == id) else {
        return Origin::Unknown {
            reason: "there is no such part".to_string(),
        };
    };
    loop {
        match step(parts, part) {
            Ok(Some(parent)) => part = parent,
            Ok(None) => {
                return Origin::Specimen {
                    id: part.id.clone(),
                };
            }
            Err(why) => {
                return Origin::Unknown {
                    reason: format!("{}: {why}", part.id),
                };
            }
        }
    }
}
