//! A container that arrives, against the request that asked for it.
//!
//! What must be compared is the caller's. Text is compared as written but for spaces at the ends: a difference in spelling
//! is a difference, for a person to settle.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What is against accepting a container.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Against {
    /// The laboratory compares nothing, so nothing was checked.
    NothingCompared,
    /// Something is not on the container, or not on the request.
    Blank {
        /// What.
        what: String,
    },
    /// The two do not say the same.
    Differs {
        /// What.
        what: String,
    },
    /// The number of containers received, or the number sent, was not written.
    NumberNotKnown,
    /// Another number arrived than was sent.
    NumberDiffers {
        /// How many were sent.
        sent: u32,
        /// How many arrived.
        received: u32,
    },
}

/// The number of containers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Containers {
    /// Sent, as the request says.
    pub sent: Option<u32>,
    /// Received.
    pub received: Option<u32>,
}

/// Everything against accepting a container. Only an empty answer accepts it. Pure.
#[must_use]
pub fn against(
    compare: &[String],
    container: &BTreeMap<String, String>,
    request: &BTreeMap<String, String>,
    containers: Containers,
) -> Vec<Against> {
    let mut found = Vec::new();
    if compare.is_empty() {
        found.push(Against::NothingCompared);
    }
    for what in compare {
        let text = |on: &BTreeMap<String, String>| {
            on.get(what)
                .map(|v| v.trim().to_string())
                .filter(|v| !says_nothing(v))
        };
        match (text(container), text(request)) {
            (Some(a), Some(b)) if a == b => {}
            (Some(_), Some(_)) => found.push(Against::Differs { what: what.clone() }),
            _ => found.push(Against::Blank { what: what.clone() }),
        }
    }
    match (containers.sent, containers.received) {
        (Some(sent), Some(received)) if sent == received && sent > 0 => {}
        (Some(sent), Some(received)) => found.push(Against::NumberDiffers { sent, received }),
        _ => found.push(Against::NumberNotKnown),
    }
    found
}
