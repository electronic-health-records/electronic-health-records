//! Were the warning signs asked about before treatment starts? One that nobody asked about is not a "no".

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The signs that have to be asked about.
    pub signs: Vec<String>,
    /// How long a "no" lasts, in seconds. More than nothing.
    pub no_lasts_seconds: i64,
}

/// What somebody answered about one sign.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    /// The sign.
    pub sign: String,
    /// Whether they have it. Absent when they could not say.
    pub has: Option<bool>,
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Warning {
    /// Somebody has to look before treatment starts.
    Stop {
        /// The signs that they have, in the rule's order.
        signs: Vec<String>,
        /// The signs that nobody knows about.
        not_known: Vec<String>,
    },
    /// Every sign was asked about, not long ago, and they have none. This does not say that treatment is right.
    NoneFound,
    /// Not known. Never read as none.
    Unknown {
        /// The signs that nobody knows about. Empty when the rule itself cannot be used.
        not_known: Vec<String>,
    },
}

fn norm(s: &str) -> String {
    s.trim().to_lowercase()
}

/// Look at the answers. A "yes" lasts until a later "no". Pure.
#[must_use]
pub fn warning(answers: &[Answer], rule: &Rule, now: i64) -> Warning {
    if says_nothing(&rule.source)
        || rule.no_lasts_seconds <= 0_i64
        || rule.signs.is_empty()
        || rule.signs.iter().any(|s| says_nothing(s))
    {
        return Warning::Unknown {
            not_known: Vec::new(),
        };
    }
    let mut signs = Vec::new();
    let mut not_known = Vec::new();
    for sign in &rule.signs {
        let about = || answers.iter().filter(|a| norm(&a.sign) == norm(sign));
        let said = || about().filter(|a| a.at_unix <= now);
        let last = |has: bool| {
            // A "yes" stamped later than now is a clock that runs ahead, and no less a "yes".
            about()
                .filter(|a| a.has == Some(has) && (has || a.at_unix <= now))
                .map(|a| a.at_unix)
                .max()
        };
        let (yes, no) = (last(true), last(false));
        // A later "could not say" leaves an earlier "no" behind.
        let could_not_say = said().filter(|a| a.has.is_none()).map(|a| a.at_unix).max();
        let fresh = no
            .filter(|at| could_not_say.is_none_or(|later| *at > later))
            .and_then(|at| now.checked_sub(at))
            .is_some_and(|age| age <= rule.no_lasts_seconds);
        // At the same moment, "yes" counts.
        if yes.is_some() && yes >= no {
            signs.push(sign.clone());
        } else if !fresh {
            not_known.push(sign.clone());
        }
    }
    if !signs.is_empty() {
        Warning::Stop { signs, not_known }
    } else if not_known.is_empty() {
        Warning::NoneFound
    } else {
        Warning::Unknown { not_known }
    }
}
