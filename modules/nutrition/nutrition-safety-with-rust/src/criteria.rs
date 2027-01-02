//! Published criteria for malnutrition, held against what was recorded about one person.
//!
//! The criteria come in two kinds: what is seen (weight lost, a low body mass index, little muscle) and what causes it (eating
//! or absorbing less, inflammation). They are met when at least one of **each** kind is. What nobody looked at is Unknown, never
//! "not met": the criteria are "not met" only when every one of a kind was looked at and none was.
//!
//! This says what the criteria say. **It is not a diagnosis**: a clinician makes one.

use crate::blank::says_nothing;
use crate::exact::{decimal, ratio, shifted};
use crate::weight::Change;
use serde::{Deserialize, Serialize};

/// Which body mass index figures apply. The person who assesses says; it is never guessed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reference {
    /// The general figures.
    General,
    /// The figures given for Asia.
    Asia,
}

/// The figures for low body mass index, in kg/m².
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LowBmi {
    /// Low below this, for a younger person.
    pub younger: f64,
    /// Low below this, for an older person.
    pub older: f64,
}

/// The published figures.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Criteria {
    /// The youngest age in years that they are for.
    pub from_age_years: i64,
    /// The age in years from which the figures for an older person apply.
    pub older_from_years: i64,
    /// The most days that count as recent for weight loss.
    pub recent_days: i64,
    /// More than this percent lost recently meets the criterion.
    pub loss_recent_percent: f64,
    /// More than this percent lost over a longer time meets it.
    pub loss_longer_percent: f64,
    /// More than this percent lost recently is severe.
    pub severe_recent_percent: f64,
    /// More than this percent lost over a longer time is severe.
    pub severe_longer_percent: f64,
    /// Low body mass index.
    pub low_bmi: LowBmi,
    /// Low body mass index, by the figures given for Asia.
    pub low_bmi_asia: LowBmi,
    /// Severely low body mass index. The source gives no such figures for Asia.
    pub severe_bmi: LowBmi,
    /// Where this comes from.
    pub source: String,
}

/// Muscle, as somebody judged or measured it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Muscle {
    /// Nobody looked.
    NotAssessed,
    /// Not reduced.
    NotReduced,
    /// A mild to moderate deficit.
    MildToModerate,
    /// A severe deficit.
    Severe,
}

/// Looked at, or not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Seen {
    /// Nobody looked, or nobody could tell.
    NotAssessed,
    /// It is not there.
    No,
    /// It is there.
    Yes,
}

/// What was recorded about one person.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Findings {
    /// Whole years.
    pub age_years: Option<i64>,
    /// The change in weight, from [`crate::weight::change`].
    pub weight: Change,
    /// Body mass index, in kg/m².
    pub bmi: Option<f64>,
    /// Which body mass index figures apply.
    pub reference: Option<Reference>,
    /// Muscle.
    pub muscle: Muscle,
    /// Eating or absorbing less, as the source describes it.
    pub reduced_intake: Seen,
    /// Inflammation from a disease or an injury, as the source describes it.
    pub inflammation: Seen,
}

/// One criterion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Met {
    /// Cannot be told.
    Unknown,
    /// Looked at, and not met.
    No,
    /// Met.
    Yes,
    /// Met, and severe by the source's figures.
    Severe,
}

/// How severe, by the source's figures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    /// Moderate: everything that could make it severe was looked at.
    Moderate,
    /// At least moderate: something that could make it severe was not looked at, or has no figures.
    AtLeastModerate,
    /// Severe.
    Severe,
}

/// What the criteria say.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    /// Cannot be told, and what is missing. Never read as not met.
    Unknown {
        /// What is missing.
        missing: Vec<String>,
    },
    /// Every criterion of one kind was looked at, and none is met.
    NotMet,
    /// At least one of each kind is met.
    Met {
        /// How severe.
        stage: Stage,
    },
}

/// Each criterion, and what they say together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Result {
    /// Weight lost.
    pub weight_loss: Met,
    /// A low body mass index.
    pub low_bmi: Met,
    /// Little muscle.
    pub reduced_muscle: Met,
    /// Eating or absorbing less.
    pub reduced_intake: Met,
    /// Inflammation.
    pub inflammation: Met,
    /// Together.
    pub outcome: Outcome,
}

/// Body mass index from a weight and a height, or `None` when either is missing or is not a number above zero. Pure.
#[must_use]
pub fn bmi(kg: Option<f64>, height_cm: Option<f64>) -> Option<f64> {
    let (kg, kg_places) = decimal(kg?)?;
    let (cm, cm_places) = decimal(height_cm?)?;
    // kg / (cm / 100)^2, with each number's decimals moved to the other side.
    let above = shifted(kg, cm_places.checked_mul(2)?.checked_add(4)?)?;
    let below = shifted(cm.checked_mul(cm)?, kg_places)?;
    ratio(above, below).filter(|b| *b > 0.0_f64)
}

fn makes_sense(c: &Criteria) -> bool {
    let below = |severe: f64, low: f64| severe > 0.0_f64 && severe <= low && low.is_finite();
    let rising = |low: f64, severe: f64| low > 0.0_f64 && low <= severe && severe.is_finite();
    !says_nothing(&c.source)
        && c.from_age_years >= 0
        && c.older_from_years >= c.from_age_years
        && c.recent_days > 0
        && rising(c.loss_recent_percent, c.severe_recent_percent)
        && rising(c.loss_longer_percent, c.severe_longer_percent)
        && below(c.severe_bmi.younger, c.low_bmi.younger)
        && below(c.severe_bmi.older, c.low_bmi.older)
        && below(c.low_bmi_asia.younger, c.low_bmi_asia.younger)
        && below(c.low_bmi_asia.older, c.low_bmi_asia.older)
}

fn weight_loss(change: &Change, c: &Criteria) -> Met {
    let Change::Changed { percent, days, .. } = change else {
        return Met::Unknown;
    };
    let lost = -percent;
    let (low, severe) = if *days <= c.recent_days {
        (c.loss_recent_percent, c.severe_recent_percent)
    } else {
        (c.loss_longer_percent, c.severe_longer_percent)
    };
    if lost > severe {
        Met::Severe
    } else if lost > low {
        Met::Yes
    } else if lost.is_nan() {
        Met::Unknown
    } else {
        Met::No
    }
}

fn low_bmi(found: &Findings, age: i64, c: &Criteria) -> Met {
    let (Some(bmi), Some(reference)) = (
        found.bmi.filter(|b| b.is_finite() && *b > 0.0_f64),
        found.reference,
    ) else {
        return Met::Unknown;
    };
    let pick = |f: LowBmi| {
        if age >= c.older_from_years {
            f.older
        } else {
            f.younger
        }
    };
    let (low, severe) = match reference {
        Reference::General => (pick(c.low_bmi), Some(pick(c.severe_bmi))),
        Reference::Asia => (pick(c.low_bmi_asia), None),
    };
    if severe.is_some_and(|s| bmi < s) {
        Met::Severe
    } else if bmi < low {
        Met::Yes
    } else {
        Met::No
    }
}

fn seen(s: Seen) -> Met {
    match s {
        Seen::NotAssessed => Met::Unknown,
        Seen::No => Met::No,
        Seen::Yes => Met::Yes,
    }
}

fn any(kind: &[Met]) -> Met {
    if kind.iter().any(|m| matches!(m, Met::Yes | Met::Severe)) {
        Met::Yes
    } else if kind.contains(&Met::Unknown) {
        Met::Unknown
    } else {
        Met::No
    }
}

fn unknown(missing: Vec<String>) -> Result {
    Result {
        weight_loss: Met::Unknown,
        low_bmi: Met::Unknown,
        reduced_muscle: Met::Unknown,
        reduced_intake: Met::Unknown,
        inflammation: Met::Unknown,
        outcome: Outcome::Unknown { missing },
    }
}

/// Hold what was recorded against the criteria. Pure.
#[must_use]
pub fn assess(found: &Findings, criteria: &Criteria) -> Result {
    if !makes_sense(criteria) {
        return unknown(vec![
            "criteria that name a source and make sense".to_string(),
        ]);
    }
    let Some(age) = found.age_years else {
        return unknown(vec!["age".to_string()]);
    };
    if age < criteria.from_age_years {
        return unknown(vec![
            "criteria for this age: these are for adults".to_string(),
        ]);
    }
    let weight_loss = weight_loss(&found.weight, criteria);
    let low_bmi = low_bmi(found, age, criteria);
    let reduced_muscle = match found.muscle {
        Muscle::NotAssessed => Met::Unknown,
        Muscle::NotReduced => Met::No,
        Muscle::MildToModerate => Met::Yes,
        Muscle::Severe => Met::Severe,
    };
    let reduced_intake = seen(found.reduced_intake);
    let inflammation = seen(found.inflammation);

    let seen_kind = [weight_loss, low_bmi, reduced_muscle];
    let cause_kind = [reduced_intake, inflammation];
    let outcome = match (any(&seen_kind), any(&cause_kind)) {
        (Met::No, _) | (_, Met::No) => Outcome::NotMet,
        (Met::Unknown, _) | (_, Met::Unknown) => {
            let named = [
                ("weight-loss", weight_loss),
                ("low-bmi", low_bmi),
                ("reduced-muscle", reduced_muscle),
                ("reduced-intake", reduced_intake),
                ("inflammation", inflammation),
            ];
            Outcome::Unknown {
                missing: named
                    .iter()
                    .filter(|(_, met)| *met == Met::Unknown)
                    .map(|(name, _)| (*name).to_string())
                    .collect(),
            }
        }
        _ => {
            // By the figures for Asia a low index has no severe grade, so it could be severe and nobody can say.
            let ungraded = found.reference == Some(Reference::Asia) && low_bmi == Met::Yes;
            let stage = if seen_kind.contains(&Met::Severe) {
                Stage::Severe
            } else if ungraded || seen_kind.contains(&Met::Unknown) {
                Stage::AtLeastModerate
            } else {
                Stage::Moderate
            };
            Outcome::Met { stage }
        }
    };
    Result {
        weight_loss,
        low_bmi,
        reduced_muscle,
        reduced_intake,
        inflammation,
        outcome,
    }
}
