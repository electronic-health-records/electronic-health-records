//! A share of deficits: how much of what was asked is a problem, and how much was never asked.
//!
//! The list of items is the caller's. A blank is not a zero: it is left out of the share, and widens the range.

use serde::{Deserialize, Serialize};

/// The share.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Share {
    /// The mean of the answers given.
    pub share: f64,
    /// What it would be if nothing unanswered were a deficit.
    pub lowest: f64,
    /// What it would be if everything unanswered were a deficit in full.
    pub highest: f64,
    /// How many items were answered.
    pub answered: u32,
    /// How many there are.
    pub items: u32,
}

/// The share of deficits, each from 0 (none) to 1 (in full), or absent when nobody asked. Pure.
///
/// # Errors
/// The reason when there is no share to give.
pub fn share(answers: &[Option<f64>], least_answered: u32) -> Result<Share, String> {
    let given: Vec<f64> = answers.iter().flatten().copied().collect();
    if given.iter().any(|v| !(0.0_f64..=1.0_f64).contains(v)) {
        return Err("an answer is not from 0 to 1".to_string());
    }
    let count = |n: usize| u32::try_from(n).or(Err("there are too many items".to_string()));
    let (answered, items) = (count(given.len())?, count(answers.len())?);
    if answered == 0 || answered < least_answered {
        return Err("too few items were answered".to_string());
    }
    let sum = given.iter().fold(0.0_f64, |sum, v| sum + v);
    let blank = f64::from(items) - f64::from(answered);
    Ok(Share {
        share: sum / f64::from(answered),
        lowest: sum / f64::from(items),
        highest: (sum + blank) / f64::from(items),
        answered,
        items,
    })
}
