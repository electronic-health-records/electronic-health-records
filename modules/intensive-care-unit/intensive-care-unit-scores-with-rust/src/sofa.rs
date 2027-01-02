//! The Sequential Organ Failure Assessment (SOFA), original form.
//!
//! Source: the SOFA table as reproduced in Singer et al., "The Third International Consensus Definitions for Sepsis and
//! Septic Shock (Sepsis-3)", JAMA 2016, from Vincent et al., Intensive Care Med 1996. Checked on 2026-12-21 against the
//! Merck Manual's reproduction and two journal reproductions found by search; the primary papers were not read. The 2025
//! revision (SOFA-2) changes several thresholds (bilirubin among them) and is **not** implemented.
//!
//! SI units are used: bilirubin and creatinine in micromoles per litre, platelets in 10^9 per litre, pressures in mmHg,
//! catecholamines in micrograms per kilogram per minute. A caller holding mg/dL converts first; this library does not
//! guess a unit from a value.
//!
//! Bands begin at the first whole number of each published range (the SI columns list whole numbers), so a value such as
//! 204.5 micromoles per litre of bilirubin is in the band that starts at or below it.
//!
//! When an organ cannot be scored there is no total, only `at_least`, a floor the true total cannot be below.
//! The current calculation can give a total without urine output. This remains under clinical review (AD-25).

use serde::{Deserialize, Serialize};

/// Which scoring table this is.
pub const TABLE: &str = "SOFA original (Vincent 1996; Singer 2016, Sepsis-3)";

/// Catecholamine infusion rates in micrograms per kilogram per minute. A rate of 0.0 means known not to be running.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vasopressors {
    /// Dopamine.
    pub dopamine: f64,
    /// Dobutamine (any dose scores the same).
    pub dobutamine: f64,
    /// Epinephrine (adrenaline).
    pub epinephrine: f64,
    /// Norepinephrine (noradrenaline).
    pub norepinephrine: f64,
}

/// What the chart says about one patient. Every field may be absent.
/// Unknown fields are rejected so a misspelt measurement cannot silently disappear.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SofaInput {
    /// Arterial oxygen over inspired oxygen fraction (PaO2/FiO2), mmHg.
    pub pao2_fio2_mmhg: Option<f64>,
    /// Whether the patient is on respiratory support (mechanical ventilation, or as the table says). Needed to score 3 or 4.
    pub respiratory_support: Option<bool>,
    /// Platelets, 10^9 per litre.
    pub platelets_10e9_per_l: Option<f64>,
    /// Bilirubin, micromoles per litre.
    pub bilirubin_umol_per_l: Option<f64>,
    /// Mean arterial pressure, mmHg.
    pub mean_arterial_pressure_mmhg: Option<f64>,
    /// Catecholamines running. Absent means it is not known whether any is.
    pub vasopressors: Option<Vasopressors>,
    /// Glasgow Coma Scale total, 3 to 15.
    pub glasgow_coma_scale: Option<u8>,
    /// Creatinine, micromoles per litre.
    pub creatinine_umol_per_l: Option<f64>,
    /// Urine output, millilitres per day.
    pub urine_ml_per_day: Option<f64>,
}

/// One organ system's result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Organ {
    /// 0 to 4, or absent when an input is missing or impossible.
    pub score: Option<u8>,
    /// The score the true value cannot be below. Equal to `score` when there is one.
    pub at_least: u8,
    /// What decided it, or what is missing.
    pub note: String,
}

/// The six organ systems and the total.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sofa {
    /// PaO2/FiO2 and respiratory support.
    pub respiration: Organ,
    /// Platelets.
    pub coagulation: Organ,
    /// Bilirubin.
    pub liver: Organ,
    /// Mean arterial pressure and catecholamines.
    pub cardiovascular: Organ,
    /// Glasgow Coma Scale.
    pub central_nervous_system: Organ,
    /// Creatinine and urine output.
    pub renal: Organ,
    /// 0 to 24. Absent unless all six organ systems have a score.
    pub total: Option<u8>,
    /// The floor of the total: each organ's score, or its floor where it has none.
    pub at_least: u8,
}

fn organ(score: u8, note: &str) -> Organ {
    Organ {
        score: Some(score),
        at_least: score,
        note: note.to_string(),
    }
}

fn unknown(at_least: u8, note: &str) -> Organ {
    Organ {
        score: None,
        at_least,
        note: note.to_string(),
    }
}

/// A usable measurement: finite and not negative.
fn usable(x: f64) -> bool {
    x.is_finite() && x >= 0.0_f64
}

/// How many of `lower_bounds` (ascending) the value has reached.
fn bands_reached(value: f64, lower_bounds: &[f64]) -> u8 {
    // At most four bounds are passed, so the count cannot reach the maximum of a u8.
    lower_bounds.iter().fold(0_u8, |n, b| {
        if value >= *b {
            n.checked_add(1).unwrap_or(n)
        } else {
            n
        }
    })
}

fn respiration(ratio: Option<f64>, support: Option<bool>) -> Organ {
    let Some(r) = ratio else {
        return unknown(0, "PaO2/FiO2 is missing");
    };
    if !usable(r) || r <= 0.0_f64 {
        return unknown(0, "PaO2/FiO2 is impossible");
    }
    if r >= 400.0_f64 {
        return organ(0, "PaO2/FiO2 400 or more");
    }
    if r >= 300.0_f64 {
        return organ(1, "PaO2/FiO2 300 to below 400");
    }
    if r >= 200.0_f64 {
        return organ(2, "PaO2/FiO2 200 to below 300");
    }
    // Below 200: 3 and 4 need respiratory support; without it the table gives 2.
    let deep = r < 100.0_f64;
    match support {
        Some(true) => organ(
            if deep { 4 } else { 3 },
            "PaO2/FiO2 below 200 with respiratory support",
        ),
        Some(false) => organ(
            2,
            "PaO2/FiO2 below 200 without respiratory support scores 2",
        ),
        None => unknown(
            2,
            "PaO2/FiO2 is below 200 and it is not known whether there is respiratory support",
        ),
    }
}

fn coagulation(platelets: Option<f64>) -> Organ {
    let Some(p) = platelets else {
        return unknown(0, "platelets are missing");
    };
    if !usable(p) {
        return unknown(0, "platelets are impossible");
    }
    let score = if p < 20.0_f64 {
        4
    } else if p < 50.0_f64 {
        3
    } else if p < 100.0_f64 {
        2
    } else if p < 150.0_f64 {
        1
    } else {
        0
    };
    organ(score, "platelets")
}

fn liver(bilirubin: Option<f64>) -> Organ {
    let Some(b) = bilirubin else {
        return unknown(0, "bilirubin is missing");
    };
    if !usable(b) {
        return unknown(0, "bilirubin is impossible");
    }
    organ(
        bands_reached(b, &[20.0_f64, 33.0_f64, 102.0_f64, 205.0_f64]),
        "bilirubin",
    )
}

fn cardiovascular(map: Option<f64>, drugs: Option<Vasopressors>) -> Organ {
    // What the usable rates prove on their own, whatever else is missing or impossible.
    let floor = drugs
        .and_then(catecholamine_score)
        .map_or(0, |(score, _)| score);
    if let Some(m) = map
        && !usable(m)
    {
        return unknown(floor, "mean arterial pressure is impossible");
    }
    let Some(v) = drugs else {
        return match map {
            Some(m) if m < 70.0_f64 => unknown(
                1,
                "catecholamines are not known and the pressure is below 70",
            ),
            _ => unknown(0, "catecholamines are not known"),
        };
    };
    let rates = [v.dopamine, v.dobutamine, v.epinephrine, v.norepinephrine];
    if rates.iter().any(|r| !usable(*r)) {
        return unknown(floor, "a catecholamine rate is impossible");
    }
    if let Some((score, note)) = catecholamine_score(v) {
        return organ(score, note);
    }
    match map {
        Some(m) if m < 70.0_f64 => organ(1, "no catecholamine and mean arterial pressure below 70"),
        Some(_) => organ(0, "no catecholamine and mean arterial pressure 70 or more"),
        None => unknown(
            0,
            "no catecholamine, and the mean arterial pressure is missing",
        ),
    }
}

/// The score the catecholamines give, if any of them is running. A rate that is not a number proves nothing.
fn catecholamine_score(v: Vasopressors) -> Option<(u8, &'static str)> {
    let [dopamine, dobutamine, epinephrine, norepinephrine] =
        [v.dopamine, v.dobutamine, v.epinephrine, v.norepinephrine]
            .map(|r| if usable(r) { r } else { 0.0_f64 });
    if dopamine > 15.0_f64 || epinephrine > 0.1_f64 || norepinephrine > 0.1_f64 {
        return Some((
            4,
            "dopamine above 15, or epinephrine or norepinephrine above 0.1",
        ));
    }
    if dopamine > 5.0_f64 || epinephrine > 0.0_f64 || norepinephrine > 0.0_f64 {
        return Some((
            3,
            "dopamine above 5, or epinephrine or norepinephrine up to 0.1",
        ));
    }
    if dopamine > 0.0_f64 || dobutamine > 0.0_f64 {
        return Some((2, "dopamine up to 5, or any dobutamine"));
    }
    None
}

fn nervous_system(gcs: Option<u8>) -> Organ {
    let Some(g) = gcs else {
        return unknown(0, "Glasgow Coma Scale is missing");
    };
    match g {
        15 => organ(0, "Glasgow Coma Scale 15"),
        13..=14 => organ(1, "Glasgow Coma Scale 13 to 14"),
        10..=12 => organ(2, "Glasgow Coma Scale 10 to 12"),
        6..=9 => organ(3, "Glasgow Coma Scale 6 to 9"),
        3..=5 => organ(4, "Glasgow Coma Scale below 6"),
        _ => unknown(0, "Glasgow Coma Scale is impossible (3 to 15)"),
    }
}

fn creatinine_score(creatinine: f64) -> u8 {
    bands_reached(creatinine, &[110.0_f64, 171.0_f64, 300.0_f64, 441.0_f64])
}

fn renal(creatinine: Option<f64>, urine: Option<f64>) -> Organ {
    if let Some(u) = urine
        && !usable(u)
    {
        let proven = creatinine
            .filter(|c| usable(*c))
            .map_or(0, creatinine_score);
        return unknown(proven, "urine output is impossible");
    }
    // Urine output can only raise the score: below 500 a day gives 3, below 200 gives 4.
    let from_urine = match urine {
        Some(u) if u < 200.0_f64 => 4,
        Some(u) if u < 500.0_f64 => 3,
        _ => 0,
    };
    let Some(c) = creatinine else {
        return unknown(from_urine, "creatinine is missing");
    };
    if !usable(c) {
        return unknown(from_urine, "creatinine is impossible");
    }
    let decided_by = if urine.is_some() {
        "creatinine, and urine output where it raises the score"
    } else {
        "creatinine; urine output not recorded"
    };
    organ(creatinine_score(c).max(from_urine), decided_by)
}

/// Score one patient. Pure: the same input always gives the same answer.
#[must_use]
pub fn score(input: &SofaInput) -> Sofa {
    let respiration = respiration(input.pao2_fio2_mmhg, input.respiratory_support);
    let coagulation = coagulation(input.platelets_10e9_per_l);
    let liver = liver(input.bilirubin_umol_per_l);
    let cardiovascular = cardiovascular(input.mean_arterial_pressure_mmhg, input.vasopressors);
    let central_nervous_system = nervous_system(input.glasgow_coma_scale);
    let renal = renal(input.creatinine_umol_per_l, input.urine_ml_per_day);
    let organs = [
        &respiration,
        &coagulation,
        &liver,
        &cardiovascular,
        &central_nervous_system,
        &renal,
    ];
    let at_least = organs
        .iter()
        .try_fold(0_u8, |sum, o| sum.checked_add(o.at_least))
        .unwrap_or(u8::MAX);
    let total = organs
        .iter()
        .try_fold(0_u8, |sum, o| o.score.and_then(|s| sum.checked_add(s)));
    Sofa {
        respiration,
        coagulation,
        liver,
        cardiovascular,
        central_nervous_system,
        renal,
        total,
        at_least,
    }
}
