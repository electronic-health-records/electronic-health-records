//! The CDS Hooks 2.0 response.

use clinical_decision_support_engine::{Indicator, Source, rule::SUMMARY_LIMIT};
use serde::Serialize;
use uuid::Uuid;

/// Code system of this project's override reasons.
pub const OVERRIDE_SYSTEM: &str = "urn:clinical-decision-support:override-reason";

/// What a service answers.
#[derive(Debug, Clone, Serialize)]
pub struct Response {
    /// Zero or more cards.
    pub cards: Vec<Card>,
}

/// One message for the clinician.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    /// Names the card in feedback.
    pub uuid: Uuid,
    /// One sentence, under 140 characters.
    pub summary: String,
    /// Markdown.
    pub detail: String,
    /// Urgency.
    pub indicator: Indicator,
    /// Where the knowledge comes from.
    pub source: CardSource,
    /// Reasons a person may give for overriding the card.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub override_reasons: Vec<Reason>,
}

/// The source as CDS Hooks shows it.
#[derive(Debug, Clone, Serialize)]
pub struct CardSource {
    /// Short name.
    pub label: String,
    /// Where to read more.
    pub url: String,
}

/// An override reason.
#[derive(Debug, Clone, Serialize)]
pub struct Reason {
    /// Code.
    pub code: &'static str,
    /// Code system.
    pub system: &'static str,
    /// Words.
    pub display: &'static str,
}

const REASONS: [(&str, &str); 4] = [
    ("already-known", "Already known and acted on"),
    ("not-applicable", "Does not apply to this patient"),
    ("data-wrong", "The data it used is wrong or out of date"),
    ("benefit-outweighs-risk", "Benefit outweighs the risk"),
];

impl Card {
    /// Build a card. Its detail always ends with the limits of the source and the warning that this is not for
    /// clinical use. A card above information level can be overridden with a reason.
    #[must_use]
    pub fn new(indicator: Indicator, summary: &str, detail: &str, source: &Source) -> Self {
        let override_reasons = if indicator > Indicator::Info {
            REASONS
                .iter()
                .map(|&(code, display)| Reason {
                    code,
                    system: OVERRIDE_SYSTEM,
                    display,
                })
                .collect()
        } else {
            Vec::new()
        };
        Self {
            uuid: Uuid::new_v4(),
            summary: shorten(summary),
            detail: format!(
                "{detail}\n\n**Limits:** {}\n\n{}\n\n**Not for clinical use:** pre-release software, not reviewed by a \
                 clinician.",
                source.limits, source.citation
            ),
            indicator,
            source: CardSource {
                label: source.label.clone(),
                url: source.url.clone(),
            },
            override_reasons,
        }
    }
}

/// Characters kept of a summary that is cut: with the ellipsis it stays one under the limit, which is exclusive.
/// Worked out when compiling, so a limit too small for it does not build (RCA-EXC-1).
const SUMMARY_KEPT: usize = SUMMARY_LIMIT - 2;

/// Under the limit, and visibly cut when it had to be cut.
fn shorten(text: &str) -> String {
    if text.chars().count() < SUMMARY_LIMIT {
        return text.to_owned();
    }
    let mut short: String = text.chars().take(SUMMARY_KEPT).collect();
    short.push('…');
    short
}

/// Text from outside made safe to put in Markdown: one line, with every ASCII punctuation mark escaped.
#[must_use]
pub fn escape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_control() {
            out.push(' ');
            continue;
        }
        if c.is_ascii_punctuation() {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_summary_is_cut_below_the_limit_and_says_so() {
        let short = shorten(&"é".repeat(300));
        assert_eq!(short.chars().count(), 139);
        assert!(short.ends_with('…'));
    }

    #[test]
    fn outside_text_cannot_add_markdown_or_lines() {
        assert_eq!(escape("a\n[x](y)<b>"), r"a \[x\]\(y\)\<b\>");
    }
}
