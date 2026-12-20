//! What became of a card (CDS Hooks 2.0 feedback), appended to a file, one JSON object a line.
//!
//! The free-text comment is not kept, because it may hold a patient's details; only that there was one.

use crate::refusal::Refusal;
use axum::http::StatusCode;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::io::Write as _;
use std::path::Path;
use uuid::Uuid;

/// The body of a feedback call.
#[derive(Debug, Clone, Deserialize)]
pub struct Feedback {
    feedback: Vec<Item>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Item {
    card: Uuid,
    outcome: Outcome,
    #[serde(default)]
    accepted_suggestions: Vec<Accepted>,
    override_reason: Option<OverrideReason>,
    outcome_timestamp: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Outcome {
    Accepted,
    Overridden,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Accepted {
    id: Uuid,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct OverrideReason {
    reason: Option<Reason>,
    user_comment: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Reason {
    system: String,
    code: String,
}

#[derive(Debug, Serialize)]
struct Line<'a> {
    received_at: Timestamp,
    service: &'a str,
    card: Uuid,
    outcome: Outcome,
    accepted_suggestions: &'a [Accepted],
    reason: Option<&'a Reason>,
    had_comment: bool,
    outcome_at: Timestamp,
}

/// Check the feedback and append it, all of it or, when any item is wrong, none.
///
/// # Errors
///
/// When an item is wrong, or the file cannot be written.
pub fn record(path: &Path, service: &str, body: &Feedback, now: Timestamp) -> Result<(), Refusal> {
    let mut lines = String::new();
    for item in &body.feedback {
        if item.outcome == Outcome::Accepted && item.accepted_suggestions.is_empty() {
            return Err(Refusal::bad_request(
                "acceptedSuggestions is required when the outcome is accepted",
            ));
        }
        let outcome_at: Timestamp = item
            .outcome_timestamp
            .parse()
            .ok()
            .filter(|_| item.outcome_timestamp.ends_with('Z'))
            .ok_or_else(|| {
                Refusal::bad_request("outcomeTimestamp must be a UTC time ending in Z")
            })?;
        let given = item.override_reason.as_ref();
        let line = Line {
            received_at: now,
            service,
            card: item.card,
            outcome: item.outcome,
            accepted_suggestions: &item.accepted_suggestions,
            reason: given.and_then(|r| r.reason.as_ref()),
            had_comment: given
                .and_then(|r| r.user_comment.as_ref())
                .is_some_and(|c| !c.trim().is_empty()),
            outcome_at,
        };
        let json = serde_json::to_string(&line).map_err(|e| not_stored(&e))?;
        lines.push_str(&json);
        lines.push('\n');
    }
    if lines.is_empty() {
        return Err(Refusal::bad_request("feedback must hold at least one item"));
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| not_stored(&e))?;
    file.write_all(lines.as_bytes())
        .and_then(|()| file.sync_data())
        .map_err(|e| not_stored(&e))
}

fn not_stored(error: &dyn std::error::Error) -> Refusal {
    tracing::error!(%error, "feedback not stored");
    Refusal {
        status: StatusCode::INTERNAL_SERVER_ERROR,
        detail: "the feedback was not stored".into(),
    }
}
