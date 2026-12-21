//! The Confusion Assessment Method for the ICU (CAM-ICU), with the Richmond Agitation-Sedation Scale (RASS).
//!
//! Sources: Ely et al., Crit Care Med 2001;29(7):1370-9 (the method); Sessler et al., Am J Respir Crit Care Med 2002
//! (RASS); the CAM-ICU training manual's worksheet (feature 3 is a RASS other than 0). Checked on 2026-12-21 against
//! search summaries of those documents and the manual; the papers and the copyrighted worksheet were not read in full.
//!
//! The screen is positive when feature 1 (acute change or a fluctuating course) and feature 2 (inattention) are present
//! and either feature 3 (an altered level of consciousness: a RASS other than 0) or feature 4 (disorganised thinking) is.
//! A patient who cannot be roused to voice (RASS -4 or -5) **cannot be assessed**: that is not a negative screen.
//!
//! An answer not given is `None`. It is never read as "absent", and a screen is negative only when what is known is
//! enough to make it so.

use serde::{Deserialize, Serialize};

/// What was recorded at the bedside. Every answer may be absent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CamIcuInput {
    /// RASS, -5 (unarousable) to +4 (combative).
    pub rass: Option<i8>,
    /// Feature 1: acute onset of a change in mental status, or a fluctuating course.
    pub acute_change_or_fluctuation: Option<bool>,
    /// Feature 2: inattention.
    pub inattention: Option<bool>,
    /// Feature 4: disorganised thinking.
    pub disorganised_thinking: Option<bool>,
}

/// The screen's outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CamIcu {
    /// Delirium screen positive.
    Positive,
    /// Delirium screen negative: what is known rules it out.
    Negative,
    /// RASS -4 or -5: the patient cannot be roused to voice. Try again later; this is not a negative.
    Unassessable,
    /// Not enough is recorded to say. Lists what would be needed.
    Incomplete {
        /// The answers that are missing and could change the result.
        missing: Vec<String>,
    },
    /// A RASS outside -5 to +4.
    Invalid,
}

const FEATURE_1: &str = "feature 1 (acute change or fluctuation)";
const FEATURE_2: &str = "feature 2 (inattention)";
const FEATURE_4: &str = "feature 4 (disorganised thinking)";

/// Screen one patient. Pure: the same input always gives the same answer.
#[must_use]
pub fn screen(input: &CamIcuInput) -> CamIcu {
    let Some(rass) = input.rass else {
        return CamIcu::Incomplete {
            missing: vec!["RASS".to_string()],
        };
    };
    if !(-5..=4).contains(&rass) {
        return CamIcu::Invalid;
    }
    if rass <= -4 {
        return CamIcu::Unassessable;
    }
    let f1 = input.acute_change_or_fluctuation;
    let f2 = input.inattention;
    let f3 = Some(rass != 0);
    let f4 = input.disorganised_thinking;
    // Any required feature known to be absent ends it.
    if f1 == Some(false) || f2 == Some(false) {
        return CamIcu::Negative;
    }
    if f1 == Some(true) && f2 == Some(true) && (f3 == Some(true) || f4 == Some(true)) {
        return CamIcu::Positive;
    }
    if f1 == Some(true) && f2 == Some(true) && f3 == Some(false) && f4 == Some(false) {
        return CamIcu::Negative;
    }
    let mut missing = Vec::new();
    if f1.is_none() {
        missing.push(FEATURE_1.to_string());
    }
    if f2.is_none() {
        missing.push(FEATURE_2.to_string());
    }
    // Feature 4 only matters when feature 3 is absent (RASS 0).
    if f4.is_none() && f3 == Some(false) {
        missing.push(FEATURE_4.to_string());
    }
    CamIcu::Incomplete { missing }
}
