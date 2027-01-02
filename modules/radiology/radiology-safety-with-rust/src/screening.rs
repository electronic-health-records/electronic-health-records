//! What is against a scan, from the questions asked before it and the implants known. The questions are the caller's.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// An answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Answer {
    /// No.
    No,
    /// Yes.
    Yes,
    /// The person asked did not know.
    NotKnown,
}

/// The answers, and who asked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Asked {
    /// Who asked.
    pub by: String,
    /// When, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
    /// The answers, by question.
    pub answers: BTreeMap<String, Answer>,
}

/// How safe an implant is in this scan, as its maker says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImplantSafety {
    /// Safe.
    Safe,
    /// Safe under conditions.
    Conditional,
    /// Not safe.
    Unsafe,
    /// Nobody knows.
    NotKnown,
}

/// An implant.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Implant {
    /// What it is.
    pub name: String,
    /// How safe it is.
    pub safety: ImplantSafety,
}

/// What is against a scan.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Against {
    /// It must not go ahead.
    pub stops: Vec<String>,
    /// A person must decide first.
    pub needs_a_person: Vec<String>,
}

impl Against {
    /// True only when there is nothing against it.
    #[must_use]
    pub const fn is_nothing(&self) -> bool {
        self.stops.is_empty() && self.needs_a_person.is_empty()
    }
}

/// What is against a scan at a time. Implants are absent when nobody asked about them. Pure.
#[must_use]
pub fn against(
    questions: &[String],
    asked: Option<&Asked>,
    implants: Option<&[Implant]>,
    answers_hold_seconds: i64,
    now: i64,
) -> Against {
    let mut out = Against::default();
    if questions.is_empty() {
        out.needs_a_person
            .push("there is no list of questions".to_string());
    }
    let asked = asked.filter(|a| !says_nothing(&a.by));
    if let Some(asked) = asked {
        let age = now.checked_sub(asked.at_unix);
        if age.is_none_or(|age| age < 0 || age > answers_hold_seconds) {
            out.needs_a_person
                .push("the questions were asked too long ago, or after now".to_string());
        }
    }
    for question in questions {
        let why = match asked.and_then(|a| a.answers.get(question)) {
            Some(Answer::No) => continue,
            Some(Answer::Yes) => "yes",
            Some(Answer::NotKnown) => "not known",
            None => "not asked",
        };
        out.needs_a_person.push(format!("{question}: {why}"));
    }
    match implants {
        None => out
            .needs_a_person
            .push("nobody asked about implants".to_string()),
        Some(implants) => {
            for implant in implants {
                match implant.safety {
                    ImplantSafety::Safe => {}
                    ImplantSafety::Unsafe => out.stops.push(format!("{}: not safe", implant.name)),
                    ImplantSafety::Conditional => {
                        out.needs_a_person
                            .push(format!("{}: safe under conditions", implant.name));
                    }
                    ImplantSafety::NotKnown => {
                        out.needs_a_person
                            .push(format!("{}: safety not known", implant.name));
                    }
                }
            }
        }
    }
    out
}
