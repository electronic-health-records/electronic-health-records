//! A renal limit on a daily dose, from rules the caller supplies with their source.
//!
//! An eGFR that is missing or not a usable number gives **Unknown**, never "no adjustment". With no rules for the medicine
//! the answer is Unknown too. When several rules apply the most restrictive (the smallest limit) wins.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// One rule: below this eGFR the daily dose is limited.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// The rule applies when the eGFR is strictly below this.
    pub egfr_below: f64,
    /// The largest daily dose, in milligrams.
    pub max_daily_mg: f64,
    /// Where this comes from.
    pub source: String,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Limit {
    /// Not known, and why.
    Unknown {
        /// Why.
        reason: String,
    },
    /// Rules exist and none applies at this eGFR.
    NoAdjustment,
    /// The largest daily dose, in milligrams.
    Max {
        /// The limit.
        max_daily_mg: f64,
    },
}

fn unknown(reason: &str) -> Limit {
    Limit::Unknown {
        reason: reason.to_string(),
    }
}

/// The limit at an eGFR. Pure.
#[must_use]
pub fn limit(egfr: Option<f64>, rules: &[Rule]) -> Limit {
    let Some(egfr) = egfr.filter(|e| e.is_finite() && *e > 0.0_f64) else {
        return unknown("the eGFR is missing or not a usable number");
    };
    if rules.is_empty() {
        return unknown("there is no renal rule for this medicine");
    }
    if rules.iter().any(|r| says_nothing(&r.source)) {
        return unknown("a renal rule has no source");
    }
    if rules.iter().any(|r| {
        !r.egfr_below.is_finite() || !r.max_daily_mg.is_finite() || r.max_daily_mg < 0.0_f64
    }) {
        return unknown("a renal rule is not a usable number");
    }
    rules
        .iter()
        .filter(|r| egfr < r.egfr_below)
        .map(|r| r.max_daily_mg)
        .reduce(f64::min)
        .map_or(Limit::NoAdjustment, |max_daily_mg| Limit::Max {
            max_daily_mg,
        })
}
