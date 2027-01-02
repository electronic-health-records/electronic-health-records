//! May this person be pregnant? Never worked out from age or recorded sex: neither is an input.

use crate::blank::says_nothing;
use serde::{Deserialize, Serialize};

/// What is known.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum What {
    /// A pregnancy was found, or the person said that they are pregnant.
    Pregnant,
    /// A pregnancy ended.
    Ended,
    /// A test was negative.
    NegativeTest,
    /// The person said that they are not pregnant.
    SaidNot,
    /// It cannot be.
    CannotBe {
        /// Why.
        reason: String,
    },
}

/// One piece of evidence.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Evidence {
    /// What.
    pub what: What,
    /// Who recorded it.
    pub by: String,
    /// When it was so, seconds since 1970-01-01T00:00:00Z.
    pub at_unix: i64,
}

/// How long evidence holds. The caller's, with its source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Holds {
    /// A negative test, in seconds.
    pub test_seconds: i64,
    /// What the person said, in seconds, or absent when that alone is not enough.
    pub said_seconds: Option<i64>,
    /// Where this comes from.
    pub source: String,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Pregnancy {
    /// A pregnancy is on record and nothing says that it ended or was not so.
    Pregnant,
    /// Not pregnant, by evidence that still holds.
    NotPregnant {
        /// Until this time, or absent when it does not run out.
        until_unix: Option<i64>,
    },
    /// Not known. To be treated as if they were, until somebody asks.
    MayBe {
        /// Why.
        reason: String,
    },
}

/// Until when one piece of evidence says that the person is not pregnant. The outer level is absent when it does not say so now.
fn not_until(e: &Evidence, holds: &Holds, now: i64) -> Option<Option<i64>> {
    let seconds = match &e.what {
        What::NegativeTest => holds.test_seconds,
        What::SaidNot => holds.said_seconds?,
        What::CannotBe { reason } if !reason.trim().is_empty() => return Some(None),
        _ => return None,
    };
    let until = e.at_unix.checked_add(seconds)?;
    (seconds > 0 && now <= until).then_some(Some(until))
}

/// Whether the person may be pregnant now. Pure.
#[must_use]
pub fn pregnancy(evidence: &[Evidence], holds: &Holds, now: i64) -> Pregnancy {
    let may_be = |reason: &str| Pregnancy::MayBe {
        reason: reason.to_string(),
    };
    if says_nothing(&holds.source) {
        return may_be("nobody says where the rule comes from");
    }
    if evidence
        .iter()
        .any(|e| e.at_unix > now || says_nothing(&e.by))
    {
        return may_be("something recorded is dated after now or does not say who recorded it");
    }
    let newest = |is: fn(&What) -> bool| {
        evidence
            .iter()
            .filter(|e| is(&e.what))
            .map(|e| e.at_unix)
            .max()
    };
    let pregnant = newest(|w| *w == What::Pregnant);
    let ended = newest(|w| *w == What::Ended);
    // A pregnancy recorded at the time of an end, or after it, is another one.
    let stands = pregnant.filter(|p| ended.is_none_or(|e| *p >= e));
    if let Some(since) = stands {
        let later_against = evidence
            .iter()
            .any(|e| e.at_unix >= since && !matches!(e.what, What::Pregnant | What::Ended));
        return if later_against {
            may_be("a pregnancy is on record, and something later says that there is none")
        } else {
            Pregnancy::Pregnant
        };
    }
    // Evidence from before the end of a pregnancy says nothing of now, a reason why it cannot be included: it was wrong.
    let says_not: Vec<Option<i64>> = evidence
        .iter()
        .filter(|e| ended.is_none_or(|end| e.at_unix > end))
        .filter_map(|e| not_until(e, holds, now))
        .collect();
    if says_not.contains(&None) {
        return Pregnancy::NotPregnant { until_unix: None };
    }
    match says_not.into_iter().flatten().max() {
        Some(until) => Pregnancy::NotPregnant {
            until_unix: Some(until),
        },
        None => may_be("nothing recorded says that they are not, or it no longer holds"),
    }
}
