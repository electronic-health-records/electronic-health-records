//! FH-12: in production the audit trail is keyed, or the service does not start.
//!
//! Without a key the chain is a plain SHA-256. It shows an accident, but whoever can write to the database can change
//! a row and compute every digest after it again, and nothing shows. Until 2026-12-26 that was a warning in a log.
//!
//! The exemption is `EHR_ALLOW_UNKEYED_AUDIT`, set by name, as `DB_ALLOW_INSECURE` is for the database connection. It
//! covers having no key. It does not cover a key that is there and cannot be used: somebody meant that one to work.

use axa::Environment;

/// The setting that says, by name, that an audit trail without a key is accepted.
pub const ALLOW_UNKEYED: &str = "EHR_ALLOW_UNKEYED_AUDIT";

const NO_KEY: &str = "refusing to start: production needs a key for the audit trail, or whoever can write to the \
     database can change it unseen. Set EHR_INTEGRITY_MAC_KEY_FILE (a file) or EHR_INTEGRITY_MAC_KEY to 32 bytes of hex \
     (openssl rand -hex 32), or set EHR_ALLOW_UNKEYED_AUDIT=true to accept that risk. A database that already holds \
     audit rows written without a key needs the second: under a key those rows no longer verify";

/// Refuse a production-like `environment` that has no usable audit key. The message never holds the key.
///
/// # Errors
///
/// When there is no key and `allow_unkeyed` is not a yes, or when there is one that cannot be read or used.
pub fn check(
    environment: &Environment,
    allow_unkeyed: Option<&str>,
    inline: Option<&str>,
    path: Option<&str>,
) -> Result<(), String> {
    if !environment.is_production_like() {
        return Ok(());
    }
    let source = integrity_mac::resolve_root_key(inline, path);
    if let Some(error) = source.error {
        return Err(format!("refusing to start: {error}"));
    }
    match source.key {
        None if crate::db_tls::allows(allow_unkeyed) => Ok(()),
        None => Err(NO_KEY.to_string()),
        Some(key) => {
            let verdict = integrity_mac::assess_key_hex(key.trim());
            if verdict.is_usable() {
                Ok(())
            } else {
                Err(format!(
                    "refusing to start: the audit key: {}",
                    verdict.describe()
                ))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";

    fn production(allow: Option<&str>, inline: Option<&str>) -> Result<(), String> {
        check(&Environment::Production, allow, inline, None)
    }

    #[test]
    fn production_needs_a_key_or_an_explicit_yes() {
        assert_eq!(production(None, Some(KEY)), Ok(()));
        // A blank setting is what `compose` passes for one that is not set.
        for none in [None, Some(""), Some("  ")] {
            let refused = production(None, none).unwrap_err();
            for name in ["EHR_INTEGRITY_MAC_KEY", ALLOW_UNKEYED] {
                assert!(refused.contains(name), "{refused}");
            }
            for yes in ["true", "1", " YES ", "on"] {
                assert_eq!(production(Some(yes), none), Ok(()));
            }
            for no in ["false", "0", "", "tru"] {
                assert!(production(Some(no), none).is_err(), "{no}");
            }
        }
        // An unknown environment name is held to production rules.
        let other = Environment::Other("prod".into());
        assert!(check(&other, None, None, None).is_err());
        for relaxed in [Environment::Development, Environment::Test] {
            assert_eq!(check(&relaxed, None, None, None), Ok(()));
        }
    }

    #[test]
    fn a_key_that_cannot_be_used_is_refused_even_with_the_exemption() {
        let same = "ab".repeat(32);
        for bad in ["abcd", "not hex at all", same.as_str()] {
            let refused = production(Some("true"), Some(bad)).unwrap_err();
            assert!(refused.contains("NOT USABLE"), "{refused}");
            assert!(!refused.contains(bad), "{refused}");
        }
    }

    #[test]
    fn a_key_file_is_read_and_never_passed_over() {
        let dir = std::env::temp_dir().join(format!("ehr-audit-key-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let named = |name: &str, holds: &str| {
            let path = dir.join(name);
            std::fs::write(&path, holds).unwrap();
            path.to_string_lossy().into_owned()
        };
        let yes = Some("true");
        let on = Environment::Production;
        let good = named("good", &format!("{KEY}\n"));
        assert_eq!(check(&on, None, None, Some(&good)), Ok(()));
        // An empty file is a key that is not there, and somebody named the file.
        let empty = named("empty", "\n");
        assert!(check(&on, yes, None, Some(&empty)).is_err());
        // A file that is missing is refused, although a good key is inline: the service would not use that one.
        let missing = dir.join("missing").to_string_lossy().into_owned();
        let refused = check(&on, yes, Some(KEY), Some(&missing)).unwrap_err();
        assert!(refused.contains("cannot read key file"), "{refused}");
        assert!(!refused.contains(KEY), "{refused}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
