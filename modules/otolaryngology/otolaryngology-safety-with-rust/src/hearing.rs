//! Did an ear lose hearing since last time? No answer to the loudest sound is a loss, not a blank.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// An ear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ear {
    /// The patient's left.
    Left,
    /// The patient's right.
    Right,
}

/// What was found at one pitch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Found {
    /// The quietest sound that was heard, in decibels. A higher number is worse.
    Heard(i32),
    /// No answer, up to this many decibels.
    NoAnswerAt(i32),
    /// It was not tested.
    NotTested,
}

/// One pitch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    /// The pitch, in hertz.
    pub hertz: u32,
    /// What was found.
    pub found: Found,
}

/// One test of one ear.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Test {
    /// The ear, or absent when nobody wrote it.
    pub ear: Option<Ear>,
    /// How it was made, in the caller's words.
    pub way: String,
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// What was found.
    pub points: Vec<Point>,
}

/// The caller's rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    /// The document it comes from.
    pub source: String,
    /// The pitches to compare, in hertz.
    pub hertz: Vec<u32>,
    /// The least loss that counts at a pitch, in decibels. More than nothing.
    pub least_loss: i32,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hearing {
    /// Hearing was lost at these pitches.
    Lost {
        /// In hertz, in the order of the rule.
        hertz: Vec<u32>,
    },
    /// No loss that counts at any pitch of the rule.
    NoLoss,
    /// Not known. Never read as no loss.
    Unknown {
        /// Why.
        reason: String,
    },
}

fn same(a: &str, b: &str) -> bool {
    !says_nothing(a) && a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// What was found at a pitch, if it was tested once.
fn at(test: &Test, hertz: u32) -> Option<Found> {
    let mut found = test
        .points
        .iter()
        .filter(|p| p.hertz == hertz)
        .map(|p| p.found);
    let one = found.next()?;
    found.next().is_none().then_some(one)
}

/// Was hearing lost at one pitch? Absent when it is not known.
fn lost(before: Found, after: Found, least: i32) -> Option<bool> {
    let by = |was: i32, is: i32| is.checked_sub(was).map(|loss| loss >= least);
    match (before, after) {
        (Found::Heard(was), Found::Heard(is)) => by(was, is),
        // It is worse than the loudest sound tried, by nobody knows how much.
        (Found::Heard(was), Found::NoAnswerAt(is)) => by(was, is).filter(|lost| *lost),
        // It was worse than the loudest sound tried, and now a sound no louder than that is heard.
        (Found::NoAnswerAt(was), Found::Heard(is)) if is <= was => Some(false),
        _ => None,
    }
}

/// Compare a test with the one before it. Pure.
#[must_use]
pub fn compare(before: &Test, after: &Test, rule: &Rule) -> Hearing {
    let unknown = |reason: &str| Hearing::Unknown {
        reason: reason.to_string(),
    };
    if says_nothing(&rule.source) || rule.hertz.is_empty() || rule.least_loss <= 0_i32 {
        return unknown("the rule has no source, or makes no sense");
    }
    if before.ear.is_none() || before.ear != after.ear {
        return unknown("the tests are not both known to be of one ear");
    }
    if !same(&before.way, &after.way) || after.at_unix <= before.at_unix {
        return unknown("the tests were not made in the same way, one after the other");
    }
    let each: Vec<(u32, Option<bool>)> = rule
        .hertz
        .iter()
        .map(|hz| {
            let found = at(before, *hz).zip(at(after, *hz));
            (
                *hz,
                found.and_then(|(was, is)| lost(was, is, rule.least_loss)),
            )
        })
        .collect();
    let hertz: Vec<u32> = each
        .iter()
        .filter(|(_, lost)| *lost == Some(true))
        .map(|(hz, _)| *hz)
        .collect();
    if !hertz.is_empty() {
        Hearing::Lost { hertz }
    } else if each.iter().all(|(_, lost)| lost.is_some()) {
        Hearing::NoLoss
    } else {
        unknown("a pitch was not tested, was tested twice, or cannot be compared")
    }
}
