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

/// The setting that holds the key.
const KEY: &str = "EHR_INTEGRITY_MAC_KEY";
/// The setting that names a file that holds the key.
const KEY_FILE: &str = "EHR_INTEGRITY_MAC_KEY_FILE";
/// The setting that names the key, for the rows it signs.
pub const KEY_ID: &str = "EHR_INTEGRITY_MAC_KEY_ID";
/// The setting that holds the keys used before, as `id:hex` with commas between.
pub const RETIRED: &str = "EHR_INTEGRITY_MAC_KEYS_RETIRED";

/// Refuse a production-like `environment` that has no usable audit key, and in every environment a key id or a former
/// key that could not be used as written. `setting` reads a setting by name. The message never holds a key.
///
/// # Errors
///
/// When there is no key in production and that is not accepted by name; when there is one that cannot be read or used;
/// or when a key id cannot be a name, a former key is not whole, or two keys have one name.
pub fn check(
    environment: &Environment,
    setting: impl Fn(&str) -> Option<String>,
) -> Result<(), String> {
    check_names(setting(KEY_ID).as_deref(), setting(RETIRED).as_deref())
        .map_err(|e| format!("refusing to start: {e}"))?;
    if !environment.is_production_like() {
        return Ok(());
    }
    let source =
        integrity_mac::resolve_root_key(setting(KEY).as_deref(), setting(KEY_FILE).as_deref());
    if let Some(error) = source.error {
        return Err(format!("refusing to start: {error}"));
    }
    match source.key {
        None if crate::db_tls::allows(setting(ALLOW_UNKEYED).as_deref()) => Ok(()),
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

/// FH-17: the names of the keys, now and before. `integrity_mac` passes over a former key that it cannot read, and uses
/// the default name for one it does not like. Either way sound rows would be reported as altered, or as not checkable.
///
/// # Errors
///
/// When the key id holds a character that cannot stand in one, or a former key is not `id:hex` of 32 bytes or more, or
/// two keys have one name.
fn check_names(id: Option<&str>, retired: Option<&str>) -> Result<(), String> {
    let id = id.map(str::trim).filter(|s| !s.is_empty());
    if id.is_some_and(|s| !plain(s)) {
        return Err(format!(
            "{KEY_ID} may hold letters, digits, - and _ only, since it is written into every row"
        ));
    }
    let mut names = std::collections::BTreeSet::from([id.unwrap_or(integrity_mac::DEFAULT_KEY_ID)]);
    let entries = retired.unwrap_or("").split(',').map(str::trim);
    for (entry, place) in entries.filter(|s| !s.is_empty()).zip(1_u32..) {
        // The place and not the text: an entry with its parts missing or swapped is a key.
        let usable = entry.split_once(':').filter(|(name, key)| {
            plain(name)
                && !matches!(
                    integrity_mac::assess_key_hex(key),
                    integrity_mac::Assessment::NotHex | integrity_mac::Assessment::TooShort { .. }
                )
        });
        let Some((name, _)) = usable else {
            return Err(format!(
                "{RETIRED}: entry {place} is not id:hex with at least 32 bytes of hex"
            ));
        };
        if !names.insert(name) {
            return Err(format!(
                "{RETIRED}: entry {place} has the name of another key. A new key needs a new name in {KEY_ID} (the \
                 first key is {} unless it was given one), or every row the old one signed would be reported as altered",
                integrity_mac::DEFAULT_KEY_ID
            ));
        }
    }
    Ok(())
}

/// Whether `name` may stand as a key's name in a stored digest.
fn plain(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";

    /// The check with these settings and no others.
    fn with(environment: &Environment, settings: &[(&str, &str)]) -> Result<(), String> {
        let settings = crate::runtime::Settings::from_pairs(settings);
        check(environment, settings.lookup())
    }

    fn production(allow: Option<&str>, inline: Option<&str>) -> Result<(), String> {
        let given: Vec<(&str, &str)> = [(ALLOW_UNKEYED, allow), (KEY, inline)]
            .into_iter()
            .filter_map(|(name, value)| Some((name, value?)))
            .collect();
        with(&Environment::Production, &given)
    }

    #[test]
    fn production_needs_a_key_or_an_explicit_yes() {
        assert_eq!(production(None, Some(GOOD)), Ok(()));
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
        assert!(with(&other, &[]).is_err());
        for relaxed in [Environment::Development, Environment::Test] {
            assert_eq!(with(&relaxed, &[]), Ok(()));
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
        let yes = (ALLOW_UNKEYED, "true");
        let on = Environment::Production;
        let good = named("good", &format!("{GOOD}\n"));
        assert_eq!(with(&on, &[(KEY_FILE, &good)]), Ok(()));
        // An empty file is a key that is not there, and somebody named the file.
        let empty = named("empty", "\n");
        assert!(with(&on, &[yes, (KEY_FILE, &empty)]).is_err());
        // A file that is missing is refused, although a good key is inline: the service would not use that one.
        let missing = dir.join("missing").to_string_lossy().into_owned();
        let refused = with(&on, &[yes, (KEY, GOOD), (KEY_FILE, &missing)]).unwrap_err();
        assert!(refused.contains("cannot read key file"), "{refused}");
        assert!(!refused.contains(GOOD), "{refused}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_changed_key_needs_a_name_of_its_own_and_a_former_key_must_be_whole() {
        // The former keys are judged in development too: a sound row reported as altered is wrong anywhere.
        for on in [Environment::Production, Environment::Development] {
            let named = |id: &str, retired: &str| {
                with(&on, &[(KEY, GOOD), (KEY_ID, id), (RETIRED, retired)])
            };
            let k1 = format!("k1:{GOOD}");
            assert_eq!(named("", ""), Ok(()));
            assert_eq!(named("k2", &k1), Ok(()));
            assert_eq!(named("2027-01", &format!(" {k1} , k0:{GOOD},")), Ok(()));
            // The name left out, or used twice.
            for (id, retired) in [
                ("", k1.clone()),
                ("k1", k1.clone()),
                ("k2", format!("{k1},{k1}")),
            ] {
                let refused = named(id, &retired).unwrap_err();
                assert!(refused.contains(KEY_ID), "{refused}");
                assert!(!refused.contains(GOOD), "{refused}");
            }
            for broken in [
                GOOD.to_string(),
                format!("{GOOD}:k1"),
                format!(":{GOOD}"),
                format!("k1:{}", GOOD.replacen('0', "x", 1)),
                "k1:abcd".to_string(),
                format!("k1 :{GOOD}"),
            ] {
                let refused = named("k2", &format!("k0:{GOOD},{broken}")).unwrap_err();
                assert!(refused.contains("entry 2"), "{broken}: {refused}");
                assert!(!refused.contains(GOOD), "{refused}");
            }
            for id in ["a:b", "a.b", "a b", "é"] {
                assert!(named(id, "").unwrap_err().contains(KEY_ID), "{id}");
            }
        }
    }
}
