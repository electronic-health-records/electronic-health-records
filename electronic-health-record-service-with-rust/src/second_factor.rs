//! UR-6: the service can refuse a sign-in that had no second factor.
//!
//! The sign-in service asks for the second factor, not this one. But whoever can change the realm can stop it asking, and
//! nobody would see. So `EHR_SECOND_FACTOR` names what a token has to say about how the person signed in, and a caller whose
//! token does not say it is refused at the gate, in words, with an audit row ([`crate::authz`]).
//!
//! `amr=otp` asks for `otp` in the token's `amr` (RFC 8176: what the person did). `acr=2` asks for exactly that `acr` (the
//! level the realm says was reached). Several, with commas, are alternatives. `amr` is the better witness: it names the step
//! that ran, where a level is what somebody typed beside a step.
//!
//! A token that says nothing is refused: absent evidence is not a second factor. So is every PASETO, which cannot say it. An
//! integration token (TL-1) has no person behind it and is not asked.
//!
//! What this cannot do: a realm that is changed to say `otp` with no code asked for is believed.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::Value;

/// The setting's name.
pub const SETTING: &str = "EHR_SECOND_FACTOR";

/// The machine-readable reason in the answer.
pub const CODE: &str = "second_factor_required";

/// What a refused caller is told.
pub const REFUSED: &str = "this sign-in used no second factor: sign out, then sign in again with your code or security key";

/// In a request's extensions when its token does not say what [`SETTING`] asks for.
#[derive(Debug, Clone, Copy)]
pub struct Missing;

/// One thing that a token may say.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Said {
    Amr(String),
    Acr(String),
}

/// What a token has to say: any one of these.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule(Vec<Said>);

impl Rule {
    /// Read the setting. Unset or blank is no rule.
    ///
    /// # Errors
    ///
    /// An entry that is not `amr=…` or `acr=…`, or one that a password alone meets (`amr=pwd`, `acr=0`).
    pub fn parse(raw: Option<&str>) -> Result<Option<Self>, String> {
        let Some(raw) = raw.filter(|r| !r.trim().is_empty()) else {
            return Ok(None);
        };
        let mut said = Vec::new();
        for entry in raw.split(',') {
            let (claim, value) = entry
                .split_once('=')
                .map_or(("", ""), |(c, v)| (c.trim(), v.trim()));
            said.push(match (claim, value) {
                ("amr", "pwd") | ("acr", "0") => {
                    return Err(format!(
                        "{SETTING}: a password alone meets {claim}={value}, so it asks for no second factor"
                    ));
                }
                ("amr", v) if !v.is_empty() => Said::Amr(v.to_string()),
                ("acr", v) if !v.is_empty() => Said::Acr(v.to_string()),
                _ => {
                    return Err(format!(
                        "{SETTING} must be amr=<method> or acr=<level>, with commas between alternatives (for example amr=otp,amr=hwk)"
                    ));
                }
            });
        }
        Ok(Some(Self(said)))
    }

    /// Whether these claims say it. `amr` has to be a list and `acr` a string, as the standards have them.
    #[must_use]
    pub fn met_by(&self, claims: &Value) -> bool {
        self.0.iter().any(|said| match said {
            Said::Amr(method) => claims["amr"]
                .as_array()
                .is_some_and(|did| did.iter().any(|m| m == method)),
            Said::Acr(level) => claims["acr"] == *level,
        })
    }

    /// Whether this token says it. Call it only with a token whose signature has been checked: this reads what it says and
    /// verifies nothing. A PASETO is no JWT and does not say it.
    #[must_use]
    pub fn met_by_token(&self, verified: &str) -> bool {
        let mut parts = verified.split('.');
        let (Some(_), Some(payload), Some(_), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return false;
        };
        URL_SAFE_NO_PAD
            .decode(payload)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .is_some_and(|claims| self.met_by(&claims))
    }
}

/// Whether this service can start with `rule`.
///
/// # Errors
///
/// A rule with login off, or with no Keycloak: the first would check nobody, and the second would refuse every person.
pub fn check_startup(
    rule: Option<&Rule>,
    require_auth: bool,
    keycloak: bool,
) -> Result<(), String> {
    match rule {
        Some(_) if !require_auth => Err(format!(
            "{SETTING} is set and login is off, so it would check nobody; refusing to start"
        )),
        Some(_) if !keycloak => Err(format!(
            "{SETTING} is set and EHR_KEYCLOAK_URL is not: no other token says how a person signed in, so everybody would be refused; refusing to start"
        )),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rule(raw: &str) -> Rule {
        Rule::parse(Some(raw)).unwrap().unwrap()
    }

    #[test]
    fn a_setting_that_asks_for_nothing_is_refused() {
        assert_eq!(Rule::parse(None), Ok(None));
        assert_eq!(Rule::parse(Some("  ")), Ok(None));
        for bad in [
            "otp",
            "amr",
            "amr=",
            "=otp",
            "AMR=otp",
            "true",
            "amr=otp,",
            ",",
            "amr=otp;acr=2x,x",
        ] {
            let why = Rule::parse(Some(bad)).expect_err(bad);
            assert!(why.contains("amr=<method>"), "{bad}: {why}");
        }
        for weak in ["amr=pwd", "acr=0", "amr=otp, amr=pwd"] {
            let why = Rule::parse(Some(weak)).expect_err(weak);
            assert!(why.contains("password alone"), "{weak}: {why}");
        }
    }

    #[test]
    fn only_a_token_that_says_it_passes() {
        let otp = rule("amr=otp");
        assert!(otp.met_by(&json!({ "amr": ["pwd", "otp"] })));
        for no in [
            json!({}),
            json!({ "amr": null }),
            json!({ "amr": [] }),
            json!({ "amr": ["pwd"] }),
            json!({ "amr": ["OTP"] }),
            json!({ "amr": "otp" }),
            json!({ "amr": [["otp"]] }),
            json!({ "acr": "otp" }),
            json!(["otp"]),
        ] {
            assert!(!otp.met_by(&no), "{no}");
        }
        let level = rule("acr=2");
        assert!(level.met_by(&json!({ "acr": "2" })));
        for no in [
            json!({ "acr": 2 }),
            json!({ "acr": "1" }),
            json!({ "acr": "20" }),
            json!({}),
        ] {
            assert!(!level.met_by(&no), "{no}");
        }
        let either = rule("amr=otp, amr=hwk ,acr=gold");
        for yes in [json!({ "amr": ["hwk"] }), json!({ "acr": "gold" })] {
            assert!(either.met_by(&yes), "{yes}");
        }
    }

    #[test]
    fn a_token_that_cannot_be_read_does_not_pass() {
        let otp = rule("amr=otp");
        let part = |v: &str| URL_SAFE_NO_PAD.encode(v);
        let said = part(r#"{"amr":["otp"]}"#);
        assert!(otp.met_by_token(&format!("{}.{said}.sig", part("{}"))));
        for no in [
            String::new(),
            said.clone(),
            format!("a.{said}"),
            format!("a.{said}.b.c"),
            "a.!!.b".to_string(),
            format!("a.{}.b", part("not json")),
            format!("v4.public.{said}"),
            format!("v4.public.{said}.footer"),
        ] {
            assert!(!otp.met_by_token(&no), "{no}");
        }
    }

    #[test]
    fn a_rule_that_could_check_nobody_or_pass_nobody_stops_the_service() {
        let otp = rule("amr=otp");
        assert!(check_startup(None, false, false).is_ok());
        assert!(check_startup(Some(&otp), true, true).is_ok());
        assert!(
            check_startup(Some(&otp), false, true)
                .unwrap_err()
                .contains("login is off")
        );
        assert!(
            check_startup(Some(&otp), true, false)
                .unwrap_err()
                .contains("EHR_KEYCLOAK_URL")
        );
    }
}
