//! How much of a local anaesthetic has somebody had, from everyone who gave it? Two safe doses can add up to one that is not.

use crate::blank::says_nothing;
use crate::decimal_sum::Sum;
use serde::{Deserialize, Serialize};

/// The caller's rule for one medicine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The medicine.
    pub medicine: String,
    /// The most, in milligrams for each kilogram of body weight.
    pub most_mg_per_kg: f64,
    /// The most for anybody, whatever they weigh, in milligrams.
    pub most_mg: f64,
    /// How long a dose counts, in seconds. More than nothing.
    pub counts_for_seconds: i64,
}

/// One dose, whoever gave it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Given {
    /// The medicine.
    pub medicine: String,
    /// Milligrams, or absent when nobody knows.
    pub mg: Option<f64>,
    /// When, seconds since 1970-01-01T00:00:00Z, or absent when nobody knows. It then counts.
    pub at_unix: Option<i64>,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Total {
    /// With the next dose it is more than the most.
    Over {
        /// By at least this many milligrams.
        by_mg: f64,
    },
    /// It is not. This does not say that the dose is safe.
    NotOver {
        /// What is then left, in milligrams.
        left_mg: f64,
    },
    /// Not known. Never read as not over.
    Unknown {
        /// Why.
        reason: String,
    },
}

fn amount(x: f64) -> bool {
    x.is_finite() && x > 0.0_f64
}

/// Two amounts multiplied as their decimals are written: 70.1 by 3 is 210.3, not 210.29999999999998.
fn product(a: f64, b: f64) -> f64 {
    let parts = |v: f64| {
        let text = v.to_string();
        let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
        let digits: u128 = format!("{whole}{fraction}").parse().ok()?;
        Some((digits, fraction.len()))
    };
    let exact = || {
        let ((x, p), (y, q)) = (parts(a)?, parts(b)?);
        let text = format!("{}e-{}", x.checked_mul(y)?, p.checked_add(q)?);
        text.parse::<f64>().ok()
    };
    // Numbers too long to multiply so are multiplied as they are.
    exact().unwrap_or(a * b)
}

/// Does the next dose go over the most? `given` is every local anaesthetic that the person had, from everyone, or absent
/// when nobody made the list. Pure.
#[must_use]
pub fn check(
    given: Option<&[Given]>,
    next_mg: f64,
    weight_kg: Option<f64>,
    rule: &Rule,
    now: i64,
) -> Total {
    let unknown = |reason: &str| Total::Unknown {
        reason: reason.to_string(),
    };
    if says_nothing(&rule.source)
        || says_nothing(&rule.medicine)
        || !amount(rule.most_mg_per_kg)
        || !amount(rule.most_mg)
        || rule.counts_for_seconds <= 0_i64
    {
        return unknown("the rule has no source, or makes no sense");
    }
    if !amount(next_mg) {
        return unknown("the next dose is not a usable amount");
    }
    // A dose stops counting only when its time is known and long enough ago.
    let counts = |g: &&Given| {
        g.at_unix
            .and_then(|at| at.checked_add(rule.counts_for_seconds))
            .is_none_or(|end| end > now)
    };
    let counted: Vec<&Given> = given.unwrap_or(&[]).iter().filter(counts).collect();
    let is_this =
        |g: &Given| g.medicine.trim().to_lowercase() == rule.medicine.trim().to_lowercase();
    let known = |g: &Given| g.mg.filter(|mg| mg.is_finite() && *mg >= 0.0_f64);
    let doses = counted
        .iter()
        .filter(|g| is_this(g))
        .filter_map(|g| known(g));
    // Added and compared as the decimals are written, and rounded once for the answer.
    let Some(exact) = Sum::of(doses.chain([next_mg])) else {
        return unknown("the doses cannot be added");
    };
    let so_far = exact.value().unwrap_or(f64::INFINITY);
    let weight = weight_kg.filter(|kg| amount(*kg));
    let most = weight.map_or(rule.most_mg, |kg| {
        product(kg, rule.most_mg_per_kg).min(rule.most_mg)
    });
    let Some(allowed) = Sum::of([most]) else {
        return unknown("the most cannot be worked out");
    };
    if exact > allowed {
        return Total::Over {
            by_mg: so_far - most,
        };
    }
    if given.is_none() {
        unknown("nobody listed what was already given")
    } else if weight.is_none() {
        unknown("there is no usable weight")
    } else if !counted.iter().all(|g| is_this(g)) {
        unknown("another medicine was given as well, or one with no name")
    } else if counted.iter().any(|g| known(g).is_none()) {
        unknown("a dose has no usable amount")
    } else {
        Total::NotOver {
            left_mg: most - so_far,
        }
    }
}
