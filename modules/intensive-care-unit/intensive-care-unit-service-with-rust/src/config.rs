//! Settings, read from the environment once at start.

use std::net::SocketAddr;

/// The service's settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Where to listen: ICU_BIND, by default 127.0.0.1:1261.
    pub bind: SocketAddr,
    /// This site's Clinical Safety Officer: ICU_CLINICAL_SAFETY_OFFICER. Naming one accepts no hazard.
    pub clinical_safety_officer: Option<String>,
}

impl Config {
    /// Read the settings through a lookup, so tests do not touch the process environment.
    ///
    /// # Errors
    ///
    /// When the address is not an address, or is not on this machine: callers are not authenticated yet, so nothing
    /// outside may reach the service.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let bind = lookup("ICU_BIND").unwrap_or_else(|| "127.0.0.1:1261".into());
        let bind: SocketAddr = bind.parse().map_err(|_| {
            "ICU_BIND must be an address and a port, such as 127.0.0.1:1261".to_owned()
        })?;
        if !bind.ip().is_loopback() {
            return Err(
                "ICU_BIND must be a loopback address: the service does not authenticate its callers yet".into(),
            );
        }
        let clinical_safety_officer = lookup("ICU_CLINICAL_SAFETY_OFFICER")
            .map(|n| n.trim().to_owned())
            .filter(|n| !n.is_empty());
        if clinical_safety_officer
            .as_ref()
            .is_some_and(|n| n.chars().count() > 200 || n.chars().any(char::is_control))
        {
            return Err(
                "ICU_CLINICAL_SAFETY_OFFICER must be one line of at most 200 characters".into(),
            );
        }
        Ok(Self {
            bind,
            clinical_safety_officer,
        })
    }
}
