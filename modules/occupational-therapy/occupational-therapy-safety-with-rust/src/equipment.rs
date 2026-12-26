//! Is what somebody needs at home there before they go? Ordered is not there, and there is not yet shown how to use.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// Where one thing stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Place {
    /// Nobody looked.
    NotChecked,
    /// It is not there, or is only ordered.
    NotThere,
    /// Somebody saw it there, fitted and working.
    There {
        /// Who.
        by: String,
        /// Whether whoever will use it was shown how. Absent when nobody knows.
        shown: Option<bool>,
    },
}

/// One thing that they need.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    /// What.
    pub name: String,
    /// Where it stands.
    pub place: Place,
}

/// What they need at home.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Needs {
    /// Nobody has worked it out.
    NotAsked,
    /// Somebody found that they need nothing.
    Nothing {
        /// Who.
        by: String,
    },
    /// These things.
    These(Vec<Item>),
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Home {
    /// Everything is there and they were shown how to use it. This does not say that they should go home.
    Ready,
    /// Something is not there, or they were not shown how to use it.
    NotReady {
        /// What is not there.
        not_there: Vec<String>,
        /// What nobody showed them how to use.
        not_shown: Vec<String>,
        /// What nobody knows about.
        not_known: Vec<String>,
    },
    /// Not known. Never read as ready.
    Unknown {
        /// What nobody knows about. Empty when nobody has worked out what they need.
        not_known: Vec<String>,
    },
}

/// Is it all there? Pure.
#[must_use]
pub fn home(needs: &Needs) -> Home {
    let items = match needs {
        Needs::Nothing { by } if !says_nothing(by) => return Home::Ready,
        Needs::These(items) if !items.is_empty() => items,
        _ => {
            return Home::Unknown {
                not_known: Vec::new(),
            };
        }
    };
    let (mut not_there, mut not_shown, mut not_known) = (Vec::new(), Vec::new(), Vec::new());
    for item in items {
        let name = item.name.clone();
        match &item.place {
            Place::NotThere => not_there.push(name),
            Place::There { by, shown } if !says_nothing(by) && !says_nothing(&name) => {
                match shown {
                    Some(true) => {}
                    Some(false) => not_shown.push(name),
                    None => not_known.push(name),
                }
            }
            Place::There { .. } | Place::NotChecked => not_known.push(name),
        }
    }
    if !not_there.is_empty() || !not_shown.is_empty() {
        Home::NotReady {
            not_there,
            not_shown,
            not_known,
        }
    } else if not_known.is_empty() {
        Home::Ready
    } else {
        Home::Unknown { not_known }
    }
}
