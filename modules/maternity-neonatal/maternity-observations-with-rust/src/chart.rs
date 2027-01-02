//! A banded early-warning chart: each parameter has bands, each band a score, and the chart says when the total or a single
//! score triggers a response.
//!
//! **The chart is data.** This crate ships no clinical chart: not a modified obstetric early-warning score, not a neonatal
//! one. A site loads one with its source and the name of whoever reviewed it. A chart is validated before it is used: bands
//! that overlap, leave a gap or run backwards make the whole chart unusable, because a value in a gap would silently score
//! nothing.
//!
//! A missing observation scores nothing, so the total is absent and only a floor is given. The trigger is Yes when the floor
//! already triggers, No only when the total is known and does not, and Unknown otherwise: a missing value never makes a
//! chart quiet.

use crate::blank::says_nothing;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// A band: from `min` (inclusive) up to `max` (exclusive). An absent limit is open on that side.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Band {
    /// Inclusive lower limit.
    pub min: Option<f64>,
    /// Exclusive upper limit.
    pub max: Option<f64>,
    /// The score in this band.
    pub score: u8,
}

/// One parameter of the chart.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Parameter {
    /// Its name.
    pub name: String,
    /// Its unit. An observation in another unit is not scored.
    pub unit: String,
    /// Its bands.
    pub bands: Vec<Band>,
}

/// A chart.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Chart {
    /// Its name.
    pub name: String,
    /// Where it comes from.
    pub source: String,
    /// Who reviewed it, or absent when nobody did.
    pub reviewed_by: Option<String>,
    /// Its parameters.
    pub parameters: Vec<Parameter>,
    /// The total at or above which a response is triggered.
    pub trigger_total: u8,
    /// A single score at or above which a response is triggered.
    pub trigger_single: u8,
}

/// One observation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Observation {
    /// The parameter's name.
    pub name: String,
    /// The value, or absent when not recorded.
    pub value: Option<f64>,
    /// Its unit.
    pub unit: String,
}

/// One parameter's result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParameterScore {
    /// Its name.
    pub name: String,
    /// Its score, or absent, with the reason.
    pub score: Option<u8>,
    /// What decided it, or what is missing.
    pub note: String,
}

/// Whether a response is triggered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trigger {
    /// It is.
    Yes,
    /// It is not: the total is known and below.
    No,
    /// It cannot be said.
    Unknown,
}

/// The scored chart.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scored {
    /// The name of the chart that was used.
    pub chart_name: String,
    /// Where that chart comes from.
    pub chart_source: String,
    /// Who reviewed that chart, or absent when nobody did.
    pub reviewed_by: Option<String>,
    /// Problems with the chart itself. When there are any nothing was scored.
    pub chart_problems: Vec<String>,
    /// Chart parameters in chart order, then unrecognised observation names in name order.
    pub parameters: Vec<ParameterScore>,
    /// The total, only when every parameter has a score and every name matches.
    pub total: Option<u32>,
    /// The total or the floor: the sum of the scores there are.
    pub at_least: u32,
    /// Whether a response is triggered.
    pub trigger: Trigger,
}

fn finite(v: Option<f64>) -> bool {
    v.is_none_or(f64::is_finite)
}

/// The problems with a chart: empty parameters or bands, limits that are not numbers, bands that run backwards, overlap or
/// leave a gap. An empty answer means the chart is usable.
#[must_use]
pub fn validate(chart: &Chart) -> Vec<String> {
    let mut problems = Vec::new();
    if says_nothing(&chart.source) {
        problems.push("the chart has no source".to_string());
    }
    if chart.parameters.is_empty() {
        problems.push("the chart has no parameters".to_string());
    }
    let mut names = BTreeSet::new();
    for p in &chart.parameters {
        if p.name.trim().is_empty() {
            problems.push("a parameter has no name".to_string());
        } else if !names.insert(&p.name) {
            problems.push(format!("{}: repeated parameter name", p.name));
        }
        if p.bands.is_empty() {
            problems.push(format!("{}: no bands", p.name));
            continue;
        }
        if p.bands.iter().any(|b| !finite(b.min) || !finite(b.max)) {
            problems.push(format!("{}: a limit is not a number", p.name));
            continue;
        }
        let mut bands: Vec<&Band> = p.bands.iter().collect();
        bands.sort_by(|a, b| {
            a.min
                .unwrap_or(f64::NEG_INFINITY)
                .total_cmp(&b.min.unwrap_or(f64::NEG_INFINITY))
        });
        if bands.first().is_some_and(|b| b.min.is_some()) {
            problems.push(format!("{}: nothing below the lowest band", p.name));
        }
        if bands.last().is_some_and(|b| b.max.is_some()) {
            problems.push(format!("{}: nothing above the highest band", p.name));
        }
        for b in &bands {
            if matches!((b.min, b.max), (Some(lo), Some(hi)) if lo >= hi) {
                problems.push(format!("{}: a band runs backwards or is empty", p.name));
            }
        }
        for pair in bands.windows(2) {
            if let [a, b] = pair {
                match (a.max, b.min) {
                    (Some(hi), Some(lo)) if hi < lo => {
                        problems.push(format!("{}: a gap between bands", p.name));
                    }
                    (Some(hi), Some(lo)) if hi > lo => {
                        problems.push(format!("{}: bands overlap", p.name));
                    }
                    (None, _) | (_, None) => problems.push(format!("{}: bands overlap", p.name)),
                    _ => {}
                }
            }
        }
    }
    problems
}

fn band_score(parameter: &Parameter, value: f64) -> Option<u8> {
    parameter
        .bands
        .iter()
        .find(|b| b.min.is_none_or(|lo| value >= lo) && b.max.is_none_or(|hi| value < hi))
        .map(|b| b.score)
}

/// Score observations against a chart. Pure.
#[must_use]
pub fn score(chart: &Chart, observations: &[Observation]) -> Scored {
    let chart_problems = validate(chart);
    if !chart_problems.is_empty() {
        return Scored {
            chart_name: chart.name.clone(),
            chart_source: chart.source.clone(),
            reviewed_by: chart.reviewed_by.clone(),
            chart_problems,
            parameters: Vec::new(),
            total: None,
            at_least: 0,
            trigger: Trigger::Unknown,
        };
    }
    // A repeated name has no unambiguous reading. Keep the name so an unmatched
    // observation is still reported even when it occurs more than once.
    let mut by_name = BTreeMap::new();
    for observation in observations {
        by_name
            .entry(observation.name.as_str())
            .and_modify(|reading| *reading = None)
            .or_insert(Some(observation));
    }
    let mut parameters: Vec<ParameterScore> = chart
        .parameters
        .iter()
        .map(|p| {
            let (score, note) = match by_name.remove(p.name.as_str()) {
                None => (None, "not recorded".to_string()),
                Some(None) => (None, "recorded more than once: none was chosen".to_string()),
                Some(Some(o)) => match o.value {
                    None => (None, "no value".to_string()),
                    Some(v) if !v.is_finite() => (None, "the value is not a number".to_string()),
                    Some(_) if o.unit.trim() != p.unit.trim() => {
                        (None, "the unit differs: nothing was converted".to_string())
                    }
                    Some(v) => match band_score(p, v) {
                        Some(s) => (Some(s), "scored".to_string()),
                        None => (None, "outside every band".to_string()),
                    },
                },
            };
            ParameterScore {
                name: p.name.clone(),
                score,
                note,
            }
        })
        .collect();
    parameters.extend(by_name.into_keys().map(|name| ParameterScore {
        name: name.to_string(),
        score: None,
        note: "name absent from the chart".to_string(),
    }));
    let Some(at_least) = parameters
        .iter()
        .filter_map(|p| p.score)
        .try_fold(0_u32, |n, s| n.checked_add(u32::from(s)))
    else {
        return Scored {
            chart_name: chart.name.clone(),
            chart_source: chart.source.clone(),
            reviewed_by: chart.reviewed_by.clone(),
            chart_problems: vec!["the scores are too large to add".to_string()],
            parameters,
            total: None,
            at_least: 0,
            trigger: Trigger::Unknown,
        };
    };
    let complete = parameters.iter().all(|p| p.score.is_some());
    let total = complete.then_some(at_least);
    let single = parameters
        .iter()
        .filter_map(|p| p.score)
        .any(|s| s >= chart.trigger_single);
    let trigger = if at_least >= u32::from(chart.trigger_total) || single {
        Trigger::Yes
    } else if complete {
        Trigger::No
    } else {
        Trigger::Unknown
    };
    Scored {
        chart_name: chart.name.clone(),
        chart_source: chart.source.clone(),
        reviewed_by: chart.reviewed_by.clone(),
        chart_problems,
        parameters,
        total,
        at_least,
        trigger,
    }
}
