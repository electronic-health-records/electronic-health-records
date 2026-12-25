//! Did "nothing found" come from a whole examination with a clear view?

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// How far the examination went.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reached {
    /// All that was to be seen.
    Whole,
    /// Part of it.
    PartWay {
        /// How far, in the caller's words.
        to: String,
    },
    /// Nobody wrote it.
    NotWritten,
}

/// How clear the view was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum View {
    /// Clear enough, by the caller's own measure.
    Clear,
    /// Not clear enough.
    Poor,
    /// Nobody wrote it.
    NotWritten,
}

/// One examination.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Examination {
    /// How far it went.
    pub reached: Reached,
    /// How clear the view was.
    pub view: View,
    /// What was found: an empty list when somebody wrote that nothing was, absent when nobody wrote anything.
    pub found: Option<Vec<String>>,
}

/// What kept an examination from being whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Missing {
    /// It stopped part way.
    StoppedPartWay,
    /// Nobody wrote how far it went.
    ReachNotWritten,
    /// The view was poor.
    PoorView,
    /// Nobody wrote how clear the view was.
    ViewNotWritten,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reading {
    /// Something was found.
    Found {
        /// What.
        what: Vec<String>,
        /// What kept the examination from being whole. There may be more to find.
        missing: Vec<Missing>,
    },
    /// Nothing was found, and the whole was seen clearly.
    NothingFound,
    /// Nothing was found in what was seen. Never read as nothing found.
    NothingInWhatWasSeen {
        /// What kept the examination from being whole.
        missing: Vec<Missing>,
    },
    /// Nobody wrote what was found.
    Unknown,
}

/// Read an examination. Pure.
#[must_use]
pub fn read(e: &Examination) -> Reading {
    let reach = match e.reached {
        Reached::Whole => None,
        Reached::PartWay { .. } => Some(Missing::StoppedPartWay),
        Reached::NotWritten => Some(Missing::ReachNotWritten),
    };
    let view = match e.view {
        View::Clear => None,
        View::Poor => Some(Missing::PoorView),
        View::NotWritten => Some(Missing::ViewNotWritten),
    };
    let missing: Vec<Missing> = reach.into_iter().chain(view).collect();
    match &e.found {
        None => Reading::Unknown,
        Some(what) if what.is_empty() => {
            if missing.is_empty() {
                Reading::NothingFound
            } else {
                Reading::NothingInWhatWasSeen { missing }
            }
        }
        // A list that holds only words for nothing does not say that nothing was found.
        Some(what) if what.iter().all(|w| says_nothing(w)) => Reading::Unknown,
        Some(what) => Reading::Found {
            what: what.clone(),
            missing,
        },
    }
}
