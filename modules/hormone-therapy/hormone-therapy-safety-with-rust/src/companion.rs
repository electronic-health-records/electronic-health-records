//! Does a hormone that must not be taken alone have its companion beside it?

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The caller's rule for one hormone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The hormone.
    pub hormone: String,
    /// Any one of these has to be taken with it.
    pub companions: Vec<String>,
}

/// Whether the reason for the companion is absent, as when the organ that it protects was taken out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Exempt {
    /// Nobody asked.
    NotAsked,
    /// The reason is there: they need a companion.
    No,
    /// The reason is absent: they do not.
    Yes {
        /// Who found that.
        by: String,
    },
}

/// The answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Companion {
    /// They do not take the hormone.
    NotTaken,
    /// They take it with a companion.
    Beside,
    /// They take it, and need no companion.
    NotNeeded,
    /// They take it alone and should not.
    Missing,
    /// Not known. Never read as in order.
    Unknown,
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Is the companion there? The list is what they take, and absent when nobody asked. Pure.
#[must_use]
pub fn companion(taken: Option<&[String]>, exempt: &Exempt, rule: &Rule) -> Companion {
    let Some(taken) = taken else {
        return Companion::Unknown;
    };
    if says_nothing(&rule.source)
        || says_nothing(&rule.hormone)
        || rule.companions.is_empty()
        || rule
            .companions
            .iter()
            .any(|c| says_nothing(c) || norm(c) == norm(&rule.hormone))
    {
        return Companion::Unknown;
    }
    let takes = |name: &str| taken.iter().any(|t| norm(t) == norm(name));
    let unnamed = taken.iter().any(|t| says_nothing(t));
    if !takes(&rule.hormone) {
        // One that nobody could name may be the hormone.
        return if unnamed {
            Companion::Unknown
        } else {
            Companion::NotTaken
        };
    }
    if rule.companions.iter().any(|c| takes(c)) {
        return Companion::Beside;
    }
    match exempt {
        Exempt::Yes { by } if !says_nothing(by) => Companion::NotNeeded,
        Exempt::No if !unnamed => Companion::Missing,
        _ => Companion::Unknown,
    }
}
