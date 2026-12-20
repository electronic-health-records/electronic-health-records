//! Where a piece of knowledge comes from, and how urgent its message is.

use serde::{Deserialize, Serialize};

/// Urgency of a message, in the three values CDS Hooks 2.0 allows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Indicator {
    /// Information only.
    Info,
    /// Worth attention.
    Warning,
    /// Worth attention before anything else.
    Critical,
}

/// The source of a rule. A reader must be able to check the basis of a message, so a rule without one is refused.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    /// Short name shown to the reader.
    pub label: String,
    /// Full citation.
    pub citation: String,
    /// Absolute https address of the source.
    pub url: String,
    /// What the rule does not cover. Never empty.
    pub limits: String,
    /// The clinician who reviewed the encoding; absent means nobody has.
    #[serde(default)]
    pub reviewed_by: Option<String>,
}
