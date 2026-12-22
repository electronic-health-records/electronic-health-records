//! Settings read from the environment, with **absent** kept apart from **invalid** (spec/rust-checked-arithmetic,
//! RCA-IN-3).
//!
//! Every `CARE_PATHWAY_*` setting this service reads is declared (README, the settings tables) with a default for
//! when it is *absent*. For these settings a blank value (`VAR=""`) is declared to mean absent, as it always has. A
//! value that is supplied and wrong, whether not text or not the type the setting names, is an error that names the
//! setting, never a quiet default.

use std::fmt;
use std::str::FromStr;

/// A setting that is supplied and wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvError {
    /// The value is not valid UTF-8.
    NotUnicode {
        /// The variable's name.
        name: String,
    },
    /// The value does not parse as the type the setting names, or is outside the range it declares.
    Invalid {
        /// The variable's name.
        name: String,
        /// What the setting accepts, in words.
        expected: &'static str,
    },
}

impl fmt::Display for EnvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotUnicode { name } => write!(f, "{name} is not valid UTF-8"),
            Self::Invalid { name, expected } => write!(f, "{name} is invalid: expected {expected}"),
        }
    }
}

impl std::error::Error for EnvError {}

/// The text of `name`: `None` when unset or blank (absent), the value as set otherwise.
///
/// # Errors
///
/// [`EnvError::NotUnicode`] when the value is set and is not UTF-8.
pub fn text(name: &str) -> Result<Option<String>, EnvError> {
    match std::env::var(name) {
        Ok(value) if value.trim().is_empty() => Ok(None),
        Ok(value) => Ok(Some(value)),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(std::env::VarError::NotUnicode(_)) => Err(EnvError::NotUnicode {
            name: name.to_string(),
        }),
    }
}

/// Parse `raw` (already known to be supplied) as `T`, trimming whitespace.
///
/// # Errors
///
/// [`EnvError::Invalid`] naming `name` and `expected`.
pub fn parse_value<T: FromStr>(
    name: &str,
    raw: &str,
    expected: &'static str,
) -> Result<T, EnvError> {
    raw.trim().parse::<T>().map_err(|_| EnvError::Invalid {
        name: name.to_string(),
        expected,
    })
}

/// `name` parsed as `T`: `None` when absent, an error when supplied and invalid.
///
/// # Errors
///
/// [`EnvError::NotUnicode`] or [`EnvError::Invalid`].
pub fn parsed<T: FromStr>(name: &str, expected: &'static str) -> Result<Option<T>, EnvError> {
    match text(name)? {
        None => Ok(None),
        Some(raw) => parse_value(name, &raw, expected).map(Some),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_supplied_value_that_is_not_the_type_is_an_error_not_a_default() {
        assert_eq!(parse_value::<u64>("X", " 7 ", "a number"), Ok(7));
        assert_eq!(
            parse_value::<u64>("X", "oops", "a number"),
            Err(EnvError::Invalid {
                name: "X".to_string(),
                expected: "a number"
            })
        );
        assert!(parse_value::<u64>("X", "-1", "a number").is_err());
        assert!(parse_value::<u64>("X", "", "a number").is_err());
    }

    #[test]
    fn an_unset_variable_is_absent() {
        assert_eq!(text("CARE_PATHWAY_ENVCFG_TEST_NEVER_SET"), Ok(None));
        assert_eq!(
            parsed::<u64>("CARE_PATHWAY_ENVCFG_TEST_NEVER_SET", "a number"),
            Ok(None)
        );
    }

    #[test]
    fn the_message_names_the_setting() {
        let e = EnvError::Invalid {
            name: "CARE_PATHWAY_X".to_string(),
            expected: "a whole number",
        };
        assert_eq!(
            e.to_string(),
            "CARE_PATHWAY_X is invalid: expected a whole number"
        );
    }
}
