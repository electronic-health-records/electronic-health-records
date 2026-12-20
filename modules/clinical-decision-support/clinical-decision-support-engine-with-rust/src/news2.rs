//! The National Early Warning Score (NEWS) 2: the `clinical-decision-support-news2` crate, with its provenance as a
//! [`Source`].

use crate::source::Source;

pub use clinical_decision_support_news2::{
    Consciousness, News2, Observations, ParameterScore, Risk, Spo2Scale, score,
};

/// Provenance of the score.
#[must_use]
pub fn source() -> Source {
    use clinical_decision_support_news2::{LIMITS, SOURCE_CITATION, SOURCE_LABEL, SOURCE_URL};
    Source {
        label: SOURCE_LABEL.into(),
        citation: SOURCE_CITATION.into(),
        url: SOURCE_URL.into(),
        limits: LIMITS.into(),
        reviewed_by: None,
    }
}
