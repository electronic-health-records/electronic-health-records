//! The questions asked before a dose. The questions, and what a "yes" means, are data the caller supplies with their source.
//!
//! A question nobody answered, or answered "not sure", is **unanswered**, never "no". An answer to a question that is not on the
//! list is not ignored: it is unexpected, and the result is Unknown. A reason to stop is shown whatever else is missing.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// An answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Answer {
    /// Yes.
    Yes,
    /// No.
    No,
    /// Asked, and the person is not sure.
    NotSure,
}

/// What a "yes" means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IfYes {
    /// Do not give the dose.
    Stop,
    /// Ask somebody who may decide.
    Caution,
}

/// One question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    /// Its name.
    pub id: String,
    /// What a "yes" means.
    pub if_yes: IfYes,
    /// Where this comes from.
    pub source: String,
}

/// The result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Finding {
    /// There is a reason not to give the dose.
    Stop,
    /// Something is unanswered, or there were no questions. Never read as clear.
    Unknown,
    /// Everything is answered, and somebody must decide.
    Caution,
    /// Everything is answered, and no question found a reason.
    NothingFound,
}

/// What the questions found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Screen {
    /// The result.
    pub result: Finding,
    /// Questions answered "yes" that mean stop.
    pub stop: Vec<String>,
    /// Questions answered "yes" that mean caution.
    pub caution: Vec<String>,
    /// Questions with no answer, or "not sure". One with no name is here too, blank.
    pub unanswered: Vec<String>,
    /// Answers to questions that are not on the list.
    pub unexpected: Vec<String>,
}

/// Look at the answers. Pure.
#[must_use]
pub fn screen(questions: &[Question], answers: &BTreeMap<String, Answer>) -> Screen {
    let mut stop = Vec::new();
    let mut caution = Vec::new();
    let mut unanswered = Vec::new();
    for question in questions {
        let id = question.id.clone();
        let answer = answers.get(&id).filter(|_| !id.trim().is_empty());
        match (answer, question.if_yes) {
            (Some(Answer::Yes), IfYes::Stop) => stop.push(id),
            (Some(Answer::Yes), IfYes::Caution) => caution.push(id),
            (Some(Answer::No), _) => {}
            (Some(Answer::NotSure) | None, _) => unanswered.push(id),
        }
    }
    let unexpected: Vec<String> = answers
        .keys()
        .filter(|k| !questions.iter().any(|q| q.id == **k))
        .cloned()
        .collect();
    let result = if !stop.is_empty() {
        Finding::Stop
    } else if questions.is_empty() || !unanswered.is_empty() || !unexpected.is_empty() {
        Finding::Unknown
    } else if !caution.is_empty() {
        Finding::Caution
    } else {
        Finding::NothingFound
    };
    Screen {
        result,
        stop,
        caution,
        unanswered,
        unexpected,
    }
}
