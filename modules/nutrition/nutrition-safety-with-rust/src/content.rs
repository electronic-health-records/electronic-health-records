//! Published clinical content, copied from the document named here and nowhere else.
//!
//! **No clinician has reviewed the copying.** The rules in the other modules hold no clinical figure; they take one from here, or
//! from the caller. No screening tool is here: MUST may be reproduced only with its owner's permission, the terms of the others
//! were not established, and the IDDSI texture scale allows no derivative work.

use crate::criteria::{Criteria, LowBmi};

/// The title of the document.
pub const GLIM_TITLE: &str = "GLIM criteria for the diagnosis of malnutrition: a consensus report from the global clinical nutrition community (2019)";

/// Where it was read.
pub const GLIM_URL: &str = "https://pmc.ncbi.nlm.nih.gov/articles/PMC6438340/";

/// The day it was read.
pub const GLIM_READ_ON: &str = "2026-12-24";

/// The acknowledgement that its licence asks for.
pub const GLIM_LICENCE: &str = "Cederholm T, Jensen GL, Correia MITD and others, for the GLIM Core Leadership Committee and Working Group. J Cachexia Sarcopenia Muscle 2019;10:207-217. Licensed under CC BY 4.0: https://creativecommons.org/licenses/by/4.0/. The figures are copied; the program that applies them is ours.";

/// What the report means by eating or absorbing less: table 3, word for word, with the two short forms that its notes explain.
pub const GLIM_REDUCED_INTAKE: &str = "≤50% of ER >1 week, or any reduction for >2 weeks, or any chronic GI condition that adversely impacts food assimilation or absorption. (GI = gastro-intestinal, ER = energy requirements)";

/// What it means by inflammation: table 3 and the last sentence of its note e, word for word.
pub const GLIM_INFLAMMATION: &str = "Acute disease/injury, or chronic disease-related. Note that transient inflammation of a mild degree does not meet the threshold for this etiologic criterion.";

/// What it means by reduced muscle mass: table 3 and part of its note a, word for word.
pub const GLIM_MUSCLE: &str = "Reduced by validated body composition measuring techniques. When not available or by regional preference, physical examination or standard anthropometric measures like mid-arm muscle or calf circumferences may be used.";

/// The GLIM criteria: tables 3 and 4 of the report.
///
/// Four readings of the text are ours. "Adults" is from 18 years. "Within past 6 months" is up to 183 days. Table 3 gives the
/// older figure for people **over** 70 and table 4 for those of 70 **or over**; this uses table 4. The report asks first for a
/// screening by a validated tool, and this does not do one.
#[must_use]
pub fn glim() -> Criteria {
    Criteria {
        from_age_years: 18,
        older_from_years: 70,
        recent_days: 183,
        loss_recent_percent: 5.0,
        loss_longer_percent: 10.0,
        severe_recent_percent: 10.0,
        severe_longer_percent: 20.0,
        low_bmi: LowBmi {
            younger: 20.0,
            older: 22.0,
        },
        low_bmi_asia: LowBmi {
            younger: 18.5,
            older: 20.0,
        },
        severe_bmi: LowBmi {
            younger: 18.5,
            older: 20.0,
        },
        source: format!("{GLIM_TITLE}, tables 3 and 4. {GLIM_URL}"),
    }
}
