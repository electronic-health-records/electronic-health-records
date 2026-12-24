//! What somebody can do now, against what they could do before.
//!
//! The scale is the caller's: its levels, from doing it alone to not at all. "No decline" is said only when each activity is
//! known both times.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// One activity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Activity {
    /// Its name.
    pub name: String,
    /// The level before, or absent when nobody knows.
    pub before: Option<String>,
    /// The level now, or absent when nobody looked.
    pub now: Option<String>,
}

/// The change in one activity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Change {
    /// The same level.
    Same,
    /// More help is needed than before.
    Worse {
        /// By how many levels.
        levels: usize,
    },
    /// Less help is needed than before.
    Better {
        /// By how many levels.
        levels: usize,
    },
    /// Not known. Never read as the same.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// Whether there is a decline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Decline {
    /// In at least one activity.
    Yes,
    /// In none, and each is known.
    No,
    /// None is known, and at least one activity is not known.
    NotKnown,
}

fn unknown(reason: &str) -> Change {
    Change::Unknown {
        reason: reason.to_string(),
    }
}

/// The change in one activity. The scale runs from the most independent level to the least. Pure.
#[must_use]
pub fn change(scale: &[String], activity: &Activity) -> Change {
    if scale
        .iter()
        .any(|l| scale.iter().filter(|m| *m == l).count() != 1)
    {
        return unknown("a level is on the scale twice");
    }
    let (Some(before), Some(now)) = (&activity.before, &activity.now) else {
        return unknown("the level before or now is not recorded");
    };
    let place = |level: &String| scale.iter().position(|l| l == level);
    let (Some(before), Some(now)) = (place(before), place(now)) else {
        return unknown("a level is not on the scale");
    };
    let levels = now.abs_diff(before);
    match now.cmp(&before) {
        Ordering::Equal => Change::Same,
        Ordering::Greater => Change::Worse { levels },
        Ordering::Less => Change::Better { levels },
    }
}

/// Whether anything has declined. Pure.
#[must_use]
pub fn decline(scale: &[String], activities: &[Activity]) -> Decline {
    let changes: Vec<Change> = activities.iter().map(|a| change(scale, a)).collect();
    if changes.iter().any(|c| matches!(c, Change::Worse { .. })) {
        Decline::Yes
    } else if changes.is_empty() || changes.iter().any(|c| matches!(c, Change::Unknown { .. })) {
        Decline::NotKnown
    } else {
        Decline::No
    }
}
