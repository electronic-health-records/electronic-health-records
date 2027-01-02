//! May this vial be used now?
//!
//! What is not recorded about a vial is a reason not to know, never a reason to use it. Anything that rules the vial out is
//! shown first, whatever else is missing.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// Was the vial kept at the temperature it needs?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColdChain {
    /// Not recorded.
    NotRecorded,
    /// Kept throughout.
    Kept,
    /// Broken. Whether the vial may still be used is for somebody else to decide.
    Broken,
}

/// Whether the temperatures recorded for a vial stayed inside the range it needs. Pure.
///
/// `recorded` is the coldest and the warmest since the vial left its maker, in degrees Celsius, or `None` when nobody recorded
/// them. A value that is not a number, or a coldest above the warmest, is not a record. A range that makes no sense says nothing.
#[must_use]
pub fn cold_chain(recorded: Option<(f64, f64)>, from: f64, to: f64) -> ColdChain {
    match recorded {
        Some((coldest, warmest)) if coldest <= warmest && from <= to => {
            if coldest >= from && warmest <= to {
                ColdChain::Kept
            } else {
                ColdChain::Broken
            }
        }
        _ => ColdChain::NotRecorded,
    }
}

/// Was the vial opened?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Opened {
    /// Not recorded.
    NotRecorded,
    /// Still closed.
    No,
    /// Opened at this time, in Unix seconds.
    At(i64),
}

/// A vial.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Vial {
    /// The batch on the label.
    pub batch: Option<String>,
    /// The first moment at which it has expired, in Unix seconds.
    pub expires_unix: Option<i64>,
    /// The cold chain.
    pub cold_chain: ColdChain,
    /// Was it opened?
    pub opened: Opened,
    /// How long it may be used once opened, in seconds.
    pub use_within_seconds: Option<i64>,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Use {
    /// Something rules it out.
    DoNotUse {
        /// Everything that does.
        reasons: Vec<String>,
    },
    /// Cannot be told, and why. Never read as usable.
    Unknown {
        /// Everything that is missing.
        reasons: Vec<String>,
    },
    /// Nothing recorded rules it out.
    Usable,
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

/// A batch number's letters and digits: a space or hyphen is written in one place and left out in another.
fn bare(s: &str) -> String {
    norm(s).chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Look at a vial. `withdrawn` is the list of withdrawn batches of this product, or `None` when nobody checked. Pure.
#[must_use]
pub fn check(vial: &Vial, withdrawn: Option<&[String]>, now: i64) -> Use {
    let mut no: Vec<&str> = Vec::new();
    let mut unknown: Vec<&str> = Vec::new();

    match vial.expires_unix {
        Some(expires) if now >= expires => no.push("it has expired"),
        Some(_) => {}
        None => unknown.push("the expiry date is not recorded"),
    }
    match vial.cold_chain {
        ColdChain::Broken => no.push("the cold chain was broken"),
        ColdChain::NotRecorded => unknown.push("the cold chain is not recorded"),
        ColdChain::Kept => {}
    }
    match (vial.opened, vial.use_within_seconds) {
        (Opened::No, _) => {}
        (Opened::NotRecorded, _) => unknown.push("whether it was opened is not recorded"),
        (Opened::At(at), _) if at > now => unknown.push("the time it was opened is after now"),
        (Opened::At(at), Some(within)) if within > 0 => match now.checked_sub(at) {
            Some(open) if open < within => {}
            // A difference too large to hold is longer than any limit.
            _ => no.push("it has been open too long"),
        },
        (Opened::At(_), _) => unknown.push("how long it may be used once opened is not known"),
    }
    let batch = vial.batch.as_deref().map(norm).filter(|b| !says_nothing(b));
    match (batch, withdrawn) {
        (None, _) => unknown.push("the batch is not recorded"),
        (_, None) => unknown.push("nobody checked for withdrawn batches"),
        (Some(batch), Some(list)) => {
            if list.iter().any(|w| bare(w) == bare(&batch)) {
                no.push("the batch was withdrawn");
            } else if list.iter().any(|w| says_nothing(w)) {
                unknown.push("a batch on the withdrawn list has no name");
            }
        }
    }

    let owned = |list: Vec<&str>| list.into_iter().map(String::from).collect();
    if !no.is_empty() {
        Use::DoNotUse { reasons: owned(no) }
    } else if !unknown.is_empty() {
        Use::Unknown {
            reasons: owned(unknown),
        }
    } else {
        Use::Usable
    }
}
