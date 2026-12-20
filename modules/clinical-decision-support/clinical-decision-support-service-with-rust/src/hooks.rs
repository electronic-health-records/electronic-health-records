//! The CDS Hooks 2.0 request and discovery document.

use crate::refusal::Refusal;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use uuid::Uuid;

/// One entry of the discovery document.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceInfo {
    /// The hook it answers.
    pub hook: &'static str,
    /// Name for people.
    pub title: &'static str,
    /// What it does.
    pub description: &'static str,
    /// The last segment of its address.
    pub id: &'static str,
    /// FHIR queries the client runs first.
    pub prefetch: BTreeMap<&'static str, String>,
    /// What the client must know.
    pub usage_requirements: &'static str,
}

/// A hook call. The FHIR server and its access token, if a client sends them, are not read: this service works from
/// prefetch only and never calls out.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    /// The hook.
    pub hook: String,
    /// Unique to this call.
    pub hook_instance: Uuid,
    /// Hook-specific context.
    pub context: Map<String, Value>,
    /// Results of the prefetch queries.
    #[serde(default)]
    pub prefetch: Map<String, Value>,
}

impl Request {
    /// A text field the hook requires in its context.
    ///
    /// # Errors
    ///
    /// When it is missing or empty.
    pub fn context_text(&self, name: &str) -> Result<&str, Refusal> {
        self.context
            .get(name)
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| Refusal::bad_request(format!("context.{name} is required")))
    }

    /// A prefetch result. A null means the client looked and found nothing.
    ///
    /// # Errors
    ///
    /// When the key is absent, which means the client could not supply it.
    pub fn prefetched(&self, name: &str) -> Result<&Value, Refusal> {
        self.prefetch
            .get(name)
            .ok_or_else(|| Refusal::missing_data(format!("prefetch.{name} was not supplied")))
    }
}
