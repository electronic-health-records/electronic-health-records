//! How much blood has been lost? What was never measured is listed, and is never nothing.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// One loss.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Loss {
    /// What it was, in the caller's words, so that somebody can find it.
    pub what: String,
    /// Millilitres, or absent when nobody measured or estimated it.
    pub ml: Option<f64>,
    /// True when it was only estimated.
    pub estimated: bool,
}

/// A level of loss.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Level {
    /// Its name.
    pub name: String,
    /// It starts at this many millilitres.
    pub from_ml: f64,
}

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The levels, the lowest first.
    pub levels: Vec<Level>,
}

/// The level that the total has reached.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reached {
    /// This one. With a loss that was not measured it may be higher.
    Level(String),
    /// None of them, and every loss is known. This does not say that all is well.
    BelowEvery,
    /// Not known. Never read as below every level.
    Unknown,
}

/// The blood lost.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lost {
    /// The total of what is known, in millilitres.
    pub at_least_ml: f64,
    /// How much of it was only estimated.
    pub estimated_ml: f64,
    /// The losses with no usable amount.
    pub not_measured: Vec<String>,
    /// The level.
    pub reached: Reached,
}

fn usable(rule: &Rule) -> bool {
    let sound = |l: &Level| !says_nothing(&l.name) && l.from_ml.is_finite() && l.from_ml > 0.0_f64;
    !says_nothing(&rule.source)
        && !rule.levels.is_empty()
        && rule.levels.iter().all(sound)
        && rule
            .levels
            .iter()
            .zip(rule.levels.iter().skip(1))
            .all(|(low, high)| low.from_ml < high.from_ml)
}

/// Add up the losses, and say which level they reach. Pure.
#[must_use]
pub fn total(losses: &[Loss], rule: &Rule) -> Lost {
    let known = |l: &Loss| l.ml.filter(|ml| ml.is_finite() && *ml >= 0.0_f64);
    let add = |only_estimated: bool| {
        losses
            .iter()
            .filter(|l| l.estimated || !only_estimated)
            .filter_map(known)
            .fold(0.0_f64, |sum, ml| sum + ml)
    };
    let at_least_ml = add(false);
    let not_measured: Vec<String> = losses
        .iter()
        .filter(|l| known(l).is_none())
        .map(|l| l.what.clone())
        .collect();
    let level = rule.levels.iter().rev().find(|l| at_least_ml >= l.from_ml);
    let reached = match level {
        _ if !usable(rule) || losses.is_empty() => Reached::Unknown,
        Some(l) => Reached::Level(l.name.clone()),
        None if not_measured.is_empty() => Reached::BelowEvery,
        None => Reached::Unknown,
    };
    Lost {
        at_least_ml,
        estimated_ml: add(true),
        not_measured,
        reached,
    }
}
