//! What did a trial of swallowing show? No sign seen in too few tries, or in somebody drowsy, is not "safe".

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The least number of tries that were watched. More than nothing.
    pub least_tries: u32,
}

/// Somebody swallowing once.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Try {
    /// The signs of trouble that were seen, such as a cough. Absent when nobody watched. Empty when somebody watched and saw none.
    pub signs: Option<Vec<String>>,
}

/// One trial with one food or drink.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trial {
    /// Who watched.
    pub by: String,
    /// Whether the person was awake and sitting up enough. Absent when nobody wrote it.
    pub fit_to_try: Option<bool>,
    /// The tries.
    pub tries: Vec<Try>,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Swallow {
    /// Somebody saw signs of trouble.
    Trouble {
        /// Which, each once.
        signs: Vec<String>,
    },
    /// Enough tries were watched and nobody saw a sign. **Food or drink can go the wrong way without a sign.**
    NoSignSeen,
    /// Not known. Never read as no sign.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// What did it show? Pure.
#[must_use]
pub fn trial(trial: Option<&Trial>, rule: &Rule) -> Swallow {
    let unknown = |reason: &str| Swallow::Unknown {
        reason: reason.to_string(),
    };
    let Some(trial) = trial else {
        return unknown("nobody has tried");
    };
    let mut signs: Vec<String> = Vec::new();
    for sign in trial
        .tries
        .iter()
        .filter_map(|t| t.signs.as_ref())
        .flatten()
    {
        if !signs.contains(sign) {
            signs.push(sign.clone());
        }
    }
    // Trouble is told whatever else is wrong with the trial.
    if !signs.is_empty() {
        return Swallow::Trouble { signs };
    }
    if says_nothing(&rule.source) || rule.least_tries == 0_u32 {
        return unknown("the rule has no source, or makes no sense");
    }
    if says_nothing(&trial.by) {
        return unknown("nobody says that they watched");
    }
    if trial.fit_to_try != Some(true) {
        return unknown("they were not awake and sitting up, or nobody wrote it");
    }
    let watched = trial.tries.iter().filter(|t| t.signs.is_some()).count();
    if u32::try_from(watched).is_ok_and(|n| n < rule.least_tries) {
        return unknown("too few tries were watched");
    }
    Swallow::NoSignSeen
}
