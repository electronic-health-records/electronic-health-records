//! The SCCM ICU Liberation bundle (the "ABCDEF bundle"), as one day's record.
//!
//! The six elements: A, assess, prevent and manage pain; B, both spontaneous awakening and spontaneous breathing trials;
//! C, choice of analgesia and sedation; D, delirium: assess, prevent and manage; E, early mobility and exercise; F, family
//! engagement and empowerment. Element names as the Society of Critical Care Medicine lists them (checked on
//! 2026-12-21 against search summaries of the SCCM pages; the pages themselves were not read in full).
//!
//! An element nobody recorded is **unrecorded**, never done. An element not done, or not applicable, needs a reason.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// What was recorded for one element on one day.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    /// Done.
    Done,
    /// Not done, and why.
    NotDone {
        /// The reason; never empty.
        reason: String,
    },
    /// Does not apply to this patient today, and why.
    NotApplicable {
        /// The reason; never empty.
        reason: String,
    },
}

impl Status {
    /// A "not done" with its reason. Refused when the reason is blank.
    ///
    /// # Errors
    /// A blank reason.
    pub fn not_done(reason: &str) -> Result<Self, BlankReason> {
        let reason = reason.trim();
        if says_nothing(reason) {
            Err(BlankReason)
        } else {
            Ok(Self::NotDone {
                reason: reason.to_string(),
            })
        }
    }

    /// A "not applicable" with its reason. Refused when the reason is blank.
    ///
    /// # Errors
    /// A blank reason.
    pub fn not_applicable(reason: &str) -> Result<Self, BlankReason> {
        let reason = reason.trim();
        if says_nothing(reason) {
            Err(BlankReason)
        } else {
            Ok(Self::NotApplicable {
                reason: reason.to_string(),
            })
        }
    }
}

/// A reason was empty or only spaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlankReason;

/// One patient's day. A field left `None` was not recorded.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Day {
    /// A: pain.
    pub a_pain: Option<Status>,
    /// B: awakening and breathing trials, both.
    pub b_awakening_and_breathing: Option<Status>,
    /// C: choice of analgesia and sedation.
    pub c_sedation_choice: Option<Status>,
    /// D: delirium.
    pub d_delirium: Option<Status>,
    /// E: early mobility.
    pub e_mobility: Option<Status>,
    /// F: family.
    pub f_family: Option<Status>,
}

/// Counts for a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Summary {
    /// Elements done.
    pub done: u8,
    /// Elements not done, with a reason.
    pub not_done: u8,
    /// Elements that do not apply, with a reason.
    pub not_applicable: u8,
    /// Elements nobody recorded.
    pub unrecorded: u8,
    /// True only when every element is done or not applicable with a reason: none not done and none unrecorded.
    pub complete: bool,
}

/// Count a day's record. Pure.
#[must_use]
pub fn summarise(day: &Day) -> Summary {
    let all = [
        &day.a_pain,
        &day.b_awakening_and_breathing,
        &day.c_sedation_choice,
        &day.d_delirium,
        &day.e_mobility,
        &day.f_family,
    ];
    // A status can arrive through serde with a blank reason, past the constructors. A blank reason is no reason, so
    // that element counts as unrecorded: it is never done and never applicable (H-004).
    let blank = |s: &Option<Status>| match s {
        Some(Status::NotDone { reason } | Status::NotApplicable { reason }) => says_nothing(reason),
        _ => false,
    };
    let all = all.map(|s| if blank(s) { &None } else { s });
    let count = |wanted: fn(&Option<Status>) -> bool| -> u8 {
        all.iter().fold(0_u8, |n, s| {
            if wanted(s) {
                n.checked_add(1).unwrap_or(n)
            } else {
                n
            }
        })
    };
    let done = count(|s| matches!(s, Some(Status::Done)));
    let not_done = count(|s| matches!(s, Some(Status::NotDone { .. })));
    let not_applicable = count(|s| matches!(s, Some(Status::NotApplicable { .. })));
    let unrecorded = count(Option::is_none);
    Summary {
        done,
        not_done,
        not_applicable,
        unrecorded,
        complete: not_done == 0 && unrecorded == 0,
    }
}
