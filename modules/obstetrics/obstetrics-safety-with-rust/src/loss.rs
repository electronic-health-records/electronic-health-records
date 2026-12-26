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

/// Why a numeric total is absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AmountError {
    /// No loss had a usable amount.
    NoUsableAmount,
    /// The total or subtotal cannot be represented as a finite number.
    OutOfRange,
}

/// The blood lost.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lost {
    /// The total of what is known, in millilitres, rounded once for display.
    /// Use `reached` for the level, which is determined before rounding.
    pub at_least_ml: Option<f64>,
    /// How much of it was only estimated.
    pub estimated_ml: Option<f64>,
    /// Present when either amount is unavailable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount_error: Option<AmountError>,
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

// The shortest fixed-point spelling of a finite f64 needs at most 309 integer digits
// or 324 fractional places. Even a u64 count of the largest values adds at most 20 digits.
const WHOLE: usize = 329;
const PLACES: usize = 324;

/// ASCII decimal digits, most significant first, so ordering compares exact totals.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Amount([u8; WHOLE + PLACES]);

impl Amount {
    fn zero() -> Self {
        Self([b'0'; WHOLE + PLACES])
    }

    /// Add a finite non-negative amount, aligned at the decimal point. Treat -0 as 0.
    fn add(&mut self, ml: f64) -> Option<()> {
        let text = ml.abs().to_string();
        let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
        let end = WHOLE.checked_add(fraction.len())?;
        let mut digits = whole.bytes().chain(fraction.bytes()).rev();
        let mut carry = 0_u8;
        for column in self.0.get_mut(..end)?.iter_mut().rev() {
            let next = digits.next();
            if next.is_none() && carry == 0 {
                break;
            }
            let digit = next.unwrap_or(b'0').checked_sub(b'0').filter(|d| *d <= 9)?;
            let sum = column.checked_add(digit)?.checked_add(carry)?;
            carry = u8::from(sum > b'9');
            *column = if carry == 0 {
                sum
            } else {
                sum.checked_sub(10)?
            };
        }
        (carry == 0 && digits.next().is_none()).then_some(())
    }

    /// Round once, after classifying the total.
    fn ml(&self) -> Option<f64> {
        let digits = std::str::from_utf8(&self.0).ok()?;
        let ml = format!("{digits}e-{PLACES}").parse::<f64>().ok()?;
        ml.is_finite().then_some(ml)
    }

    fn level(&self, rule: &Rule, complete: bool) -> Option<Reached> {
        for level in rule.levels.iter().rev() {
            let mut threshold = Self::zero();
            threshold.add(level.from_ml)?;
            if self >= &threshold {
                return Some(Reached::Level(level.name.clone()));
            }
        }
        Some(if complete {
            Reached::BelowEvery
        } else {
            Reached::Unknown
        })
    }
}

/// Add up the losses, and say which level they reach. Pure.
#[must_use]
pub fn total(losses: &[Loss], rule: &Rule) -> Lost {
    let mut known = Amount::zero();
    let mut estimated = Amount::zero();
    let mut not_measured = Vec::new();
    let mut valid = true;
    for loss in losses {
        let Some(ml) = loss.ml.filter(|v| v.is_finite() && *v >= 0.0_f64) else {
            not_measured.push(loss.what.clone());
            continue;
        };
        valid &= known.add(ml).is_some();
        if loss.estimated {
            valid &= estimated.add(ml).is_some();
        }
    }
    let empty = not_measured.len() == losses.len();
    let reached = if valid && !empty && usable(rule) {
        known
            .level(rule, not_measured.is_empty())
            .unwrap_or(Reached::Unknown)
    } else {
        Reached::Unknown
    };
    let (at_least_ml, estimated_ml) = if valid && !empty {
        (known.ml(), estimated.ml())
    } else {
        (None, None)
    };
    let amount_error = if empty {
        Some(AmountError::NoUsableAmount)
    } else if at_least_ml.is_none() || estimated_ml.is_none() {
        Some(AmountError::OutOfRange)
    } else {
        None
    };
    Lost {
        at_least_ml,
        estimated_ml,
        amount_error,
        not_measured,
        reached,
    }
}
