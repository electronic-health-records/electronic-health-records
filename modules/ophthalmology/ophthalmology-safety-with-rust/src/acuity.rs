//! Did sight get worse since last time? An eye that reads no letters has no number, and that is not "no change".

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// An eye.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Eye {
    /// The patient's left.
    Left,
    /// The patient's right.
    Right,
}

/// What helped the eye in the test.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Help {
    /// Nothing.
    None,
    /// The patient's own glasses or contact lenses.
    Glasses,
    /// A pinhole.
    Pinhole,
}

/// What was found.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Found {
    /// It read letters, to this line on the logMAR scale. A higher number is worse.
    LogMar(f64),
    /// It read no letters.
    NoLetters {
        /// What it could do, in the caller's words.
        what: String,
    },
    /// It could not be tested.
    CouldNotTest {
        /// Why.
        reason: String,
    },
}

/// One test of one eye.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Test {
    /// The eye, or absent when nobody wrote it.
    pub eye: Option<Eye>,
    /// What helped it, or absent when nobody wrote it.
    pub help: Option<Help>,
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
    /// The least loss that counts, in logMAR. More than nothing.
    pub least_loss: f64,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Sight {
    /// It is worse.
    Worse {
        /// By this much, or absent when it no longer reads letters.
        by: Option<f64>,
    },
    /// No loss that counts.
    NotWorse,
    /// Not known. Never read as no change.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// Compare a test with the one before it. Pure.
#[must_use]
pub fn compare(before: &Test, after: &Test, rule: &Rule) -> Sight {
    let unknown = |reason: &str| Sight::Unknown {
        reason: reason.to_string(),
    };
    if before.eye.is_none() || before.eye != after.eye {
        return unknown("the tests are not both known to be of one eye");
    }
    if before.help.is_none() || before.help != after.help {
        return unknown("the tests are not both known to be made with the same help");
    }
    if after.at_unix <= before.at_unix {
        return unknown("the second test is not after the first");
    }
    match (&before.found, &after.found) {
        (Found::CouldNotTest { .. }, _) | (_, Found::CouldNotTest { .. }) => {
            unknown("the eye could not be tested")
        }
        (Found::NoLetters { .. }, Found::NoLetters { .. }) => {
            unknown("neither test read letters, and what the eye could do is not compared")
        }
        (Found::LogMar(was), _) if !was.is_finite() => unknown("a number cannot be right"),
        (_, Found::LogMar(is)) if !is.is_finite() => unknown("a number cannot be right"),
        (Found::LogMar(_), Found::NoLetters { .. }) => Sight::Worse { by: None },
        (Found::NoLetters { .. }, Found::LogMar(_)) => Sight::NotWorse,
        (Found::LogMar(was), Found::LogMar(is)) => {
            let usable = rule.least_loss.is_finite() && rule.least_loss > 0.0_f64;
            if says_nothing(&rule.source) || !usable {
                unknown("the rule has no source, or makes no sense")
            } else if is - was >= rule.least_loss {
                Sight::Worse { by: Some(is - was) }
            } else {
                Sight::NotWorse
            }
        }
    }
}
