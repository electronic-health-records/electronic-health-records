//! The score of a questionnaire the caller supplies, and the answers that need somebody now.
//!
//! A total is never made from blanks. An answer that needs somebody is raised by itself: a mild total does not hide it, and
//! an unfinished questionnaire does not either.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One question.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Question {
    /// Its key.
    pub key: String,
    /// The lowest answer.
    pub lowest: u32,
    /// The highest answer.
    pub highest: u32,
    /// True when a high answer counts low: the answer is turned round before it is added.
    pub reversed: bool,
    /// An answer at or above this needs somebody now, as it was given and before it is turned round.
    pub raise_from: Option<u32>,
}

/// A questionnaire.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Questionnaire {
    /// Its name.
    pub name: String,
    /// Its version, with its language when there are several.
    pub version: String,
    /// Where it comes from.
    pub source: String,
    /// Its questions.
    pub questions: Vec<Question>,
}

/// The total.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Total {
    /// Each question was answered.
    Is(u32),
    /// Some were not.
    Between {
        /// The lowest it can be.
        lowest: u32,
        /// The highest it can be.
        highest: u32,
        /// The questions with no usable answer.
        missing: Vec<String>,
    },
    /// There is none.
    Unknown {
        /// Why.
        reason: String,
    },
}

/// The answers that need somebody now.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Raised {
    /// Questions whose answer needs somebody.
    pub raised: Vec<String>,
    /// Marked questions with no usable answer. Never read as nothing to raise.
    pub not_known: Vec<String>,
}

impl Raised {
    /// True only when each marked question was answered, below its mark.
    #[must_use]
    pub const fn nothing_to_raise(&self) -> bool {
        self.raised.is_empty() && self.not_known.is_empty()
    }
}

fn problem(q: &Questionnaire) -> Option<&'static str> {
    if says_nothing(&q.source) {
        return Some("the questionnaire does not say where it comes from");
    }
    if q.questions.is_empty() {
        return Some("the questionnaire has no question");
    }
    let bad = q.questions.iter().any(|a| {
        a.key.trim().is_empty()
            || a.lowest >= a.highest
            || a.raise_from.is_some_and(|m| m < a.lowest || m > a.highest)
            || q.questions.iter().filter(|b| b.key == a.key).count() != 1
    });
    bad.then_some("a question has no key, a key used twice, or a scale or mark that cannot be used")
}

fn usable(question: &Question, answers: &BTreeMap<String, u32>) -> Option<u32> {
    answers
        .get(&question.key)
        .copied()
        .filter(|a| (question.lowest..=question.highest).contains(a))
}

fn points(question: &Question, answer: u32) -> Option<u32> {
    if question.reversed {
        question
            .highest
            .checked_sub(answer)?
            .checked_add(question.lowest)
    } else {
        Some(answer)
    }
}

/// The total. Pure.
#[must_use]
pub fn total(questionnaire: &Questionnaire, answers: &BTreeMap<String, u32>) -> Total {
    if let Some(why) = problem(questionnaire) {
        return Total::Unknown {
            reason: why.to_string(),
        };
    }
    let mut missing = Vec::new();
    let sum = questionnaire
        .questions
        .iter()
        .try_fold((0_u32, 0_u32), |(low, high), q| {
            let (least, most) = if let Some(answer) = usable(q, answers) {
                let p = points(q, answer)?;
                (p, p)
            } else {
                missing.push(q.key.clone());
                (q.lowest, q.highest)
            };
            Some((low.checked_add(least)?, high.checked_add(most)?))
        });
    match sum {
        None => Total::Unknown {
            reason: "the total is too large".to_string(),
        },
        Some((lowest, _)) if missing.is_empty() => Total::Is(lowest),
        Some((lowest, highest)) => Total::Between {
            lowest,
            highest,
            missing,
        },
    }
}

/// The answers that need somebody now. A questionnaire that cannot be used leaves each marked question not known, and one
/// with no question at all is itself not known. Pure.
#[must_use]
pub fn raised(questionnaire: &Questionnaire, answers: &BTreeMap<String, u32>) -> Raised {
    let mut out = Raised::default();
    if problem(questionnaire).is_some() {
        out.not_known.push("the questionnaire".to_string());
    }
    for q in &questionnaire.questions {
        if let Some(mark) = q.raise_from {
            match usable(q, answers) {
                Some(answer) if answer >= mark => out.raised.push(q.key.clone()),
                Some(_) => {}
                None => out.not_known.push(q.key.clone()),
            }
        }
    }
    out
}
