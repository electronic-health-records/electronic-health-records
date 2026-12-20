//! The National Early Warning Score (NEWS) 2, explained.
//!
//! Pure library: no IO, no clocks, no randomness.
//!
//! Bands, thresholds and risk names: Royal College of Physicians, National Early Warning Score (NEWS) 2, London:
//! RCP, 2017, charts 1 and 2. Population limits: the same report's recommendations 1 and 2.
//!
//! A parameter that is missing or impossible is not scored, and then there is no total: only a floor
//! (at_least) that the true total cannot be below.
//!
//! Not for clinical use. No clinician has reviewed this.

#![forbid(unsafe_code)]
#![deny(missing_docs)]
#![cfg_attr(
    not(test),
    deny(
        clippy::arithmetic_side_effects,
        clippy::integer_division,
        clippy::modulo_arithmetic,
        clippy::default_numeric_fallback,
        clippy::as_conversions,
        clippy::cast_lossless,
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        clippy::cast_precision_loss,
        clippy::cast_sign_loss,
        clippy::checked_conversions,
        clippy::lossy_float_literal,
        clippy::float_cmp,
        clippy::string_slice,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::allow_attributes,
        clippy::allow_attributes_without_reason
    )
)]

use serde::{Deserialize, Serialize};

/// Which oxygen saturation scale applies. Scale 2 is a clinician's decision and is never inferred here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Spo2Scale {
    /// The regular scale.
    #[serde(rename = "1")]
    One,
    /// For confirmed hypercapnic respiratory failure, under the direction of a qualified clinician.
    #[serde(rename = "2")]
    Two,
}

/// Level of consciousness (ACVPU).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Consciousness {
    /// Alert.
    Alert,
    /// New confusion.
    Confusion,
    /// Responds to voice.
    Voice,
    /// Responds to pain.
    Pain,
    /// Unresponsive.
    Unresponsive,
}

/// One set of observations. Every field is optional, because absence is meaningful.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Observations {
    /// Age in completed years. Without it the score is refused.
    pub age_years: Option<u16>,
    /// Whether the person is pregnant, if known.
    pub pregnant: Option<bool>,
    /// Breaths per minute.
    pub respiration_rate: Option<f64>,
    /// Oxygen saturation, percent.
    pub spo2: Option<f64>,
    /// Which saturation scale applies.
    pub spo2_scale: Option<Spo2Scale>,
    /// True on supplemental oxygen, false on air.
    pub supplemental_oxygen: Option<bool>,
    /// Systolic blood pressure, mmHg.
    pub systolic_bp: Option<f64>,
    /// Beats per minute.
    pub pulse: Option<f64>,
    /// Level of consciousness.
    pub consciousness: Option<Consciousness>,
    /// Degrees Celsius, to at most one decimal place, as on the chart.
    pub temperature: Option<f64>,
}

/// One row of the explanation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParameterScore {
    /// Parameter name.
    pub parameter: &'static str,
    /// 0 to 3, or absent when it could not be scored.
    pub score: Option<u8>,
    /// Why there is no score.
    pub note: Option<String>,
}

/// Clinical risk as chart 2 names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Risk {
    /// Aggregate 0 to 4 and no single 3.
    Low,
    /// Aggregate 0 to 4 with a 3 in one parameter (a red score).
    LowMedium,
    /// Aggregate 5 to 6.
    Medium,
    /// Aggregate 7 or more.
    High,
}

/// The explained result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct News2 {
    /// The aggregate score; absent unless every parameter was scored.
    pub total: Option<u8>,
    /// The sum of what could be scored: the true total is not below it. Absent when the score does not apply.
    pub at_least: Option<u8>,
    /// Clinical risk; absent when there is no total.
    pub risk: Option<Risk>,
    /// The risk is not below this, even where the total is unknown. Absent when the score does not apply.
    pub risk_at_least: Option<Risk>,
    /// The parameters that alone score 3.
    pub red: Vec<&'static str>,
    /// Every parameter, scored or with the reason it was not.
    pub parameters: Vec<ParameterScore>,
    /// Why the score does not apply to this person at all, if so.
    pub not_applicable: Option<String>,
    /// What the reader must know even when there is a score.
    pub cautions: Vec<String>,
}

/// Short name of the source, to show to the reader.
pub const SOURCE_LABEL: &str = "Royal College of Physicians, NEWS2 (2017)";

/// Full citation, as the Royal College of Physicians asks for it.
pub const SOURCE_CITATION: &str = "Reproduced from: Royal College of Physicians. National Early Warning Score (NEWS) 2: \
    Standardising the assessment of acute-illness severity in the NHS. Updated report of a working party. London: RCP, \
    2017.";

/// Address of the source.
pub const SOURCE_URL: &str = "https://www.rcp.ac.uk/resources/national-early-warning-score-news-2/";

/// Whom and what the score is not for. Show it wherever the score is shown.
pub const LIMITS: &str = "Not for people under 16 or who are pregnant. May be unreliable in spinal cord injury. Scale 2 \
    only on a qualified clinician's decision. An aid to clinical judgement, not a substitute for it.";

type Scored = Result<u8, String>;

/// A measurement inside its plausible range. The ranges are an engineer's guard against typing errors, not
/// clinical limits.
fn plausible(value: Option<f64>, low: f64, high: f64) -> Result<f64, String> {
    let v = value.ok_or_else(|| "not recorded".to_owned())?;
    if !v.is_finite() || v < low || v > high {
        return Err(format!(
            "{v} is outside {low} to {high}, so it was not used"
        ));
    }
    Ok(v)
}

/// The chart's bands are whole numbers; a value between two bands is refused, never rounded.
fn whole(value: Option<f64>, low: f64, high: f64) -> Result<f64, String> {
    let v = plausible(value, low, high)?;
    if (v - v.round()).abs() > 1e-9_f64 {
        return Err(format!(
            "{v} is not a whole number, and the chart has no band for it"
        ));
    }
    Ok(v.round())
}

fn respiration(v: f64) -> u8 {
    if v <= 8.0 {
        3
    } else if v <= 11.0 {
        1
    } else if v <= 20.0 {
        0
    } else if v <= 24.0 {
        2
    } else {
        3
    }
}

fn saturation_scale_1(v: f64) -> u8 {
    if v <= 91.0 {
        3
    } else if v <= 93.0 {
        2
    } else if v <= 95.0 {
        1
    } else {
        0
    }
}

fn saturation_scale_2(v: f64, oxygen: Option<bool>) -> Scored {
    if v <= 83.0_f64 {
        return Ok(3);
    }
    if v <= 85.0_f64 {
        return Ok(2);
    }
    if v <= 87.0_f64 {
        return Ok(1);
    }
    if v <= 92.0_f64 {
        return Ok(0);
    }
    match oxygen {
        None => Err("93 or more on scale 2 needs air or oxygen to be recorded".into()),
        Some(false) => Ok(0),
        Some(true) if v <= 94.0 => Ok(1),
        Some(true) if v <= 96.0 => Ok(2),
        Some(true) => Ok(3),
    }
}

fn systolic(v: f64) -> u8 {
    if v <= 90.0 {
        3
    } else if v <= 100.0 {
        2
    } else if v <= 110.0 {
        1
    } else if v <= 219.0 {
        0
    } else {
        3
    }
}

fn pulse(v: f64) -> u8 {
    if v <= 40.0 {
        3
    } else if v <= 50.0 {
        1
    } else if v <= 90.0 {
        0
    } else if v <= 110.0 {
        1
    } else if v <= 130.0 {
        2
    } else {
        3
    }
}

fn temperature(value: Option<f64>) -> Scored {
    let v = plausible(value, 20.0, 46.0)?;
    // In tenths of a degree, because the chart's bands are 0.1 apart.
    let tenths = (v * 10.0).round();
    if (v * 10.0 - tenths).abs() > 1e-6_f64 {
        return Err(format!(
            "{v} has more than one decimal place, and the chart has no band for it"
        ));
    }
    Ok(if tenths <= 350.0 {
        3
    } else if tenths <= 360.0 {
        1
    } else if tenths <= 380.0 {
        0
    } else if tenths <= 390.0 {
        1
    } else {
        2
    })
}

fn risk(total: u8, red: bool) -> Risk {
    match total {
        7.. => Risk::High,
        5 | 6 => Risk::Medium,
        _ if red => Risk::LowMedium,
        _ => Risk::Low,
    }
}

fn refused(reason: &str) -> News2 {
    News2 {
        total: None,
        at_least: None,
        risk: None,
        risk_at_least: None,
        red: Vec::new(),
        parameters: Vec::new(),
        not_applicable: Some(reason.to_owned()),
        cautions: Vec::new(),
    }
}

/// Score one set of observations.
#[must_use]
pub fn score(o: &Observations) -> News2 {
    match o.age_years {
        None => return refused("Age is not known, and NEWS2 must not be used under 16."),
        Some(age) if age < 16 => return refused("NEWS2 must not be used for people under 16."),
        Some(_) => {}
    }
    if o.pregnant == Some(true) {
        return refused("NEWS2 must not be used in pregnancy.");
    }
    let saturation = whole(o.spo2, 0.0, 100.0).and_then(|v| match o.spo2_scale {
        None => Err("which SpO2 scale applies is not recorded".into()),
        Some(Spo2Scale::One) => Ok(saturation_scale_1(v)),
        Some(Spo2Scale::Two) => saturation_scale_2(v, o.supplemental_oxygen),
    });
    let rows: [(&'static str, Scored); 7] = [
        (
            "respiration rate",
            whole(o.respiration_rate, 0.0, 120.0).map(respiration),
        ),
        ("oxygen saturation", saturation),
        (
            "air or oxygen",
            o.supplemental_oxygen
                .map(|on| if on { 2 } else { 0 })
                .ok_or_else(|| "not recorded".into()),
        ),
        (
            "systolic blood pressure",
            whole(o.systolic_bp, 0.0, 350.0).map(systolic),
        ),
        ("pulse", whole(o.pulse, 0.0, 400.0).map(pulse)),
        (
            "consciousness",
            o.consciousness
                .map(|c| if c == Consciousness::Alert { 0 } else { 3 })
                .ok_or_else(|| "not recorded".into()),
        ),
        ("temperature", temperature(o.temperature)),
    ];
    // At most 7 parameters of at most 3, so this cannot overflow; if it ever did there would be no total.
    let at_least = rows.iter().try_fold(0_u8, |sum, (_, s)| {
        sum.checked_add(*s.as_ref().unwrap_or(&0))
    });
    let complete = rows.iter().all(|(_, s)| s.is_ok());
    let red: Vec<&'static str> = rows
        .iter()
        .filter(|(_, s)| *s == Ok(3))
        .map(|(p, _)| *p)
        .collect();
    let total = at_least.filter(|_| complete);
    let mut cautions = Vec::new();
    if o.pregnant.is_none() {
        cautions
            .push("Pregnancy status is not recorded; NEWS2 must not be used in pregnancy.".into());
    }
    if o.spo2_scale == Some(Spo2Scale::Two) {
        cautions.push("SpO2 scale 2 was used: only for a qualified clinician's decision.".into());
    }
    News2 {
        total,
        at_least,
        risk: total.map(|t| risk(t, !red.is_empty())),
        risk_at_least: at_least.map(|t| risk(t, !red.is_empty())),
        red,
        parameters: rows
            .into_iter()
            .map(|(parameter, s)| match s {
                Ok(n) => ParameterScore {
                    parameter,
                    score: Some(n),
                    note: None,
                },
                Err(why) => ParameterScore {
                    parameter,
                    score: None,
                    note: Some(why),
                },
            })
            .collect(),
        not_applicable: None,
        cautions,
    }
}
