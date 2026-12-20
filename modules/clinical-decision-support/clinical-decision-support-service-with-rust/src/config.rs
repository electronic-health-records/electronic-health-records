//! Settings, read from the environment once at start.

use std::net::SocketAddr;
use std::path::PathBuf;

/// The service's settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Where to listen: CDS_BIND, by default 127.0.0.1:1251.
    pub bind: SocketAddr,
    /// Where feedback is appended, one JSON object a line: CDS_FEEDBACK_FILE. Unset, feedback is refused.
    pub feedback_file: Option<PathBuf>,
    /// This site's Clinical Safety Officer: CDS_CLINICAL_SAFETY_OFFICER. Naming one accepts no hazard.
    pub clinical_safety_officer: Option<String>,
}

impl Config {
    /// Read the settings through a lookup, so tests do not touch the process environment.
    ///
    /// # Errors
    ///
    /// When the address is not an address, or is not on this machine: callers are not authenticated yet (SE-1), so
    /// nothing outside may reach the service.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let bind = lookup("CDS_BIND").unwrap_or_else(|| "127.0.0.1:1251".into());
        let bind: SocketAddr = bind.parse().map_err(|_| {
            "CDS_BIND must be an address and a port, such as 127.0.0.1:1251".to_owned()
        })?;
        if !bind.ip().is_loopback() {
            return Err("CDS_BIND must be a loopback address: the service does not authenticate its callers yet \
                (tasks.md, SE-1)"
                .into());
        }
        let feedback_file = lookup("CDS_FEEDBACK_FILE")
            .filter(|p| !p.trim().is_empty())
            .map(PathBuf::from);
        let clinical_safety_officer = lookup("CDS_CLINICAL_SAFETY_OFFICER")
            .map(|n| n.trim().to_owned())
            .filter(|n| !n.is_empty());
        if clinical_safety_officer
            .as_ref()
            .is_some_and(|n| n.chars().count() > 200 || n.chars().any(char::is_control))
        {
            return Err(
                "CDS_CLINICAL_SAFETY_OFFICER must be one line of at most 200 characters".into(),
            );
        }
        Ok(Self {
            bind,
            feedback_file,
            clinical_safety_officer,
        })
    }
}
