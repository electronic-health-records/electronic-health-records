//! What the service knows, with the source of each piece: a reader must be able to check the basis of a message.

use crate::services;
use clinical_decision_support_engine::rule::{Rule, RuleError};
use clinical_decision_support_engine::{Source, allergy, news2};
use serde::Serialize;

const EXAMPLE: &str = include_str!("../../knowledge/example-analyte.json");

/// One piece of knowledge.
#[derive(Debug, Clone, Serialize)]
pub struct Knowledge {
    /// Identifier.
    pub id: String,
    /// Title.
    pub title: String,
    /// Version of the encoding.
    pub version: String,
    /// The CDS Hooks service that uses it, if any.
    pub service: Option<&'static str>,
    /// Where it comes from and what it does not cover.
    pub source: Source,
}

/// The rules written as data.
///
/// # Errors
///
/// When a rule file is not valid: the service then does not start.
pub fn rules() -> Result<Vec<Rule>, RuleError> {
    Ok(vec![Rule::from_json(EXAMPLE)?])
}

/// Everything the service knows.
#[must_use]
pub fn all(rules: &[Rule]) -> Vec<Knowledge> {
    let version = env!("CARGO_PKG_VERSION").to_owned();
    let mut known = vec![
        Knowledge {
            id: "news2".into(),
            title: "National Early Warning Score (NEWS) 2".into(),
            version: version.clone(),
            service: Some(services::NEWS2),
            source: news2::source(),
        },
        Knowledge {
            id: "allergy-same-code".into(),
            title: "Order has the same code as a recorded allergy".into(),
            version,
            service: Some(services::ALLERGY),
            source: allergy::source(),
        },
    ];
    known.extend(rules.iter().map(|r| Knowledge {
        id: r.id.clone(),
        title: r.title.clone(),
        version: r.version.clone(),
        service: None,
        source: r.source.clone(),
    }));
    known
}
