//! Rules as data, evaluated in three-valued logic: true, false or unknown.
//!
//! A rule fires only when its condition is true. Unknown is reported with its reasons, so that a rule that could not
//! be checked is never mistaken for a rule that did not apply.

use crate::source::{Indicator, Source};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Longest card summary: CDS Hooks 2.0 says fewer than 140 characters.
pub const SUMMARY_LIMIT: usize = 140;

/// A truth value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Truth {
    /// Holds.
    True,
    /// Does not hold.
    False,
    /// Cannot be told from the evidence given.
    Unknown,
}

/// What is known about one thing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Fact {
    /// A measurement.
    pub number: Option<f64>,
    /// Its unit (UCUM). Never converted.
    pub unit: Option<String>,
    /// A yes or no.
    pub flag: Option<bool>,
    /// How old the evidence is. The engine has no clock, so the caller says.
    pub age_minutes: Option<u32>,
}

/// Evidence by name.
pub type Facts = BTreeMap<String, Fact>;

/// How a measurement is compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operator {
    /// Less than.
    Below,
    /// Less than or equal.
    AtMost,
    /// Greater than or equal.
    AtLeast,
    /// Greater than.
    Above,
}

/// A condition over facts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Condition {
    /// Every part holds.
    All(Vec<Condition>),
    /// At least one part holds.
    Any(Vec<Condition>),
    /// The part does not hold.
    Not(Box<Condition>),
    /// A measurement against a limit.
    Compare {
        /// Name of the fact.
        fact: String,
        /// The comparison.
        operator: Operator,
        /// The limit.
        value: f64,
        /// The unit both sides must be in.
        unit: String,
        /// Evidence older than this, or of unknown age, is not used.
        max_age_minutes: u32,
    },
    /// A yes or no fact is yes.
    Flag {
        /// Name of the fact.
        fact: String,
    },
}

/// Whether a rule may be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Being written; never fires.
    Draft,
    /// In use.
    Active,
    /// Withdrawn; never fires.
    Retired,
}

/// A rule.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// Stable identifier in kebab case.
    pub id: String,
    /// Version of the content.
    pub version: String,
    /// Title for people.
    pub title: String,
    /// Whether it may fire.
    pub status: Status,
    /// How urgent its message is.
    pub indicator: Indicator,
    /// One sentence, shorter than [`SUMMARY_LIMIT`] characters.
    pub summary: String,
    /// More detail, in Markdown.
    pub detail: String,
    /// Where it comes from.
    pub source: Source,
    /// When it fires.
    pub when: Condition,
}

/// Why a rule is refused.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum RuleError {
    /// Not the expected JSON.
    #[error("the rule is not valid JSON for a rule: {0}")]
    Json(String),
    /// A field is wrong.
    #[error("{0}")]
    Invalid(&'static str),
}

/// One leaf of the explanation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Step {
    /// The fact looked at.
    pub fact: String,
    /// What it gave.
    pub truth: Truth,
    /// In words.
    pub note: String,
}

/// An explained evaluation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Evaluation {
    /// Whether the message should be shown: the rule is active and its condition is true.
    pub fires: bool,
    /// The condition's value.
    pub truth: Truth,
    /// Every leaf, including those that did not change the answer.
    pub steps: Vec<Step>,
}

impl Rule {
    /// Read and validate a rule.
    ///
    /// # Errors
    ///
    /// When the text is not a rule, or the rule is incomplete.
    pub fn from_json(text: &str) -> Result<Self, RuleError> {
        let rule: Self = serde_json::from_str(text).map_err(|e| RuleError::Json(e.to_string()))?;
        rule.validate()?;
        Ok(rule)
    }

    /// Check what the types cannot.
    ///
    /// # Errors
    ///
    /// When a required text is empty, the summary is too long, or a condition is empty or not finite.
    pub fn validate(&self) -> Result<(), RuleError> {
        let kebab = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        if self.id.is_empty() || !self.id.chars().all(kebab) {
            return Err(RuleError::Invalid("id must be kebab case"));
        }
        let texts = [&self.version, &self.title, &self.summary, &self.detail];
        if texts.iter().any(|t| t.trim().is_empty()) {
            return Err(RuleError::Invalid(
                "version, title, summary and detail must not be empty",
            ));
        }
        if self.summary.chars().count() >= SUMMARY_LIMIT {
            return Err(RuleError::Invalid(
                "summary must be shorter than 140 characters",
            ));
        }
        let s = &self.source;
        if [&s.label, &s.citation, &s.limits]
            .iter()
            .any(|t| t.trim().is_empty())
        {
            return Err(RuleError::Invalid(
                "a source needs a label, a citation and its limits",
            ));
        }
        if !s.url.starts_with("https://") {
            return Err(RuleError::Invalid("a source needs an https url"));
        }
        self.when.validate()
    }

    /// Evaluate the rule.
    #[must_use]
    pub fn evaluate(&self, facts: &Facts) -> Evaluation {
        let mut steps = Vec::new();
        let truth = self.when.evaluate(facts, &mut steps);
        Evaluation {
            fires: self.status == Status::Active && truth == Truth::True,
            truth,
            steps,
        }
    }
}

impl Condition {
    fn validate(&self) -> Result<(), RuleError> {
        match self {
            Self::All(parts) | Self::Any(parts) => {
                if parts.is_empty() {
                    return Err(RuleError::Invalid("all and any need at least one part"));
                }
                parts.iter().try_for_each(Self::validate)
            }
            Self::Not(part) => part.validate(),
            Self::Compare {
                fact, value, unit, ..
            } => {
                if fact.trim().is_empty() || unit.trim().is_empty() {
                    return Err(RuleError::Invalid("a comparison needs a fact and a unit"));
                }
                if value.is_finite() {
                    Ok(())
                } else {
                    Err(RuleError::Invalid("a limit must be finite"))
                }
            }
            Self::Flag { fact } if fact.trim().is_empty() => {
                Err(RuleError::Invalid("a flag needs a fact"))
            }
            Self::Flag { .. } => Ok(()),
        }
    }

    // Every part is evaluated, without stopping early, so the explanation is whole.
    fn evaluate(&self, facts: &Facts, steps: &mut Vec<Step>) -> Truth {
        match self {
            Self::All(parts) => join(parts, facts, steps, Truth::False, Truth::True),
            Self::Any(parts) => join(parts, facts, steps, Truth::True, Truth::False),
            Self::Not(part) => match part.evaluate(facts, steps) {
                Truth::True => Truth::False,
                Truth::False => Truth::True,
                Truth::Unknown => Truth::Unknown,
            },
            Self::Compare {
                fact,
                operator,
                value,
                unit,
                max_age_minutes,
            } => {
                let result = measurement(facts.get(fact), unit, *max_age_minutes).map(|n| {
                    let holds = match operator {
                        Operator::Below => n < *value,
                        Operator::AtMost => n <= *value,
                        Operator::AtLeast => n >= *value,
                        Operator::Above => n > *value,
                    };
                    (holds, format!("{n} {unit} against {value} {unit}"))
                });
                push(steps, fact, result)
            }
            Self::Flag { fact } => {
                let flag = facts.get(fact).and_then(|f| f.flag);
                push(
                    steps,
                    fact,
                    flag.map(|f| (f, f.to_string()))
                        .ok_or_else(|| "not recorded".to_owned()),
                )
            }
        }
    }
}

/// Kleene logic: one `decisive` part settles it; otherwise one unknown part leaves it unknown.
fn join(
    parts: &[Condition],
    facts: &Facts,
    steps: &mut Vec<Step>,
    decisive: Truth,
    otherwise: Truth,
) -> Truth {
    let values: Vec<Truth> = parts.iter().map(|p| p.evaluate(facts, steps)).collect();
    if values.contains(&decisive) {
        decisive
    } else if values.is_empty() || values.contains(&Truth::Unknown) {
        Truth::Unknown
    } else {
        otherwise
    }
}

fn measurement(fact: Option<&Fact>, unit: &str, max_age: u32) -> Result<f64, String> {
    let fact = fact.ok_or("not recorded")?;
    let n = fact
        .number
        .filter(|n| n.is_finite())
        .ok_or("no measurement recorded")?;
    match &fact.unit {
        None => return Err("no unit recorded".into()),
        Some(u) if u != unit => return Err(format!("recorded in {u}, and the rule needs {unit}")),
        Some(_) => {}
    }
    match fact.age_minutes {
        None => Err("no time recorded".into()),
        Some(age) if age > max_age => {
            Err(format!("{age} minutes old, and the rule allows {max_age}"))
        }
        Some(_) => Ok(n),
    }
}

fn push(steps: &mut Vec<Step>, fact: &str, result: Result<(bool, String), String>) -> Truth {
    let (truth, note) = match result {
        Ok((true, note)) => (Truth::True, note),
        Ok((false, note)) => (Truth::False, note),
        Err(note) => (Truth::Unknown, note),
    };
    steps.push(Step {
        fact: fact.to_owned(),
        truth,
        note,
    });
    truth
}
