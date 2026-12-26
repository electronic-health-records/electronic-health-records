//! FH-1: a setting whose name nothing reads stops the service, and the message says which name was probably meant.
//!
//! A misspelt value is refused where it is read. A misspelt **name** was read by nobody: `EHR_INTEGRITY_MAC_KY` left the
//! audit chain without its key, and `EHR_REQUIRE_PERMISION_BASIS` left a rule off, with nothing said. So every name in the
//! process environment that begins `EHR_` must be one the service reads, or one that belongs to something else in this
//! project (the clinician UI, the scripts, the tests), or one Kubernetes adds by itself.
//!
//! Not caught: a prefix that is itself misspelt (`ERH_`), a name of `axa`'s or `sqlx`'s (`DB_URL`, `APP_ENV`), and a name
//! that belongs to the UI or a script given to the service by mistake.
//!
//! Two tests below fail when the source reads a name that is not listed here, or lists one nobody reads.

/// Every `EHR_` name the service reads, in order. Those read inside `authentication-verifier` and `integrity-chain` code
/// from a prefix are here too.
pub const READ: &[&str] = &[
    "EHR_ALLOW_UNKEYED_AUDIT",
    "EHR_AUDIT_ARCHIVE_AFTER_MONTHS",
    "EHR_AUDIT_SERVER_ADDRESS",
    "EHR_BREAK_GLASS_REVIEW_HOURS",
    "EHR_CALCULATORS",
    "EHR_CURSOR_KEY",
    "EHR_DISCLOSURE_RULES_FILE",
    "EHR_EXPORT_HOURS",
    "EHR_EXPORT_KEY",
    "EHR_EXPORT_KEY_FILE",
    "EHR_FEED_REFUSALS_CRITICAL",
    "EHR_FEED_REFUSALS_WARNING",
    "EHR_FEED_SILENCE_MINUTES",
    "EHR_INTEGRITY_MAC_KEY",
    "EHR_INTEGRITY_MAC_KEYS_RETIRED",
    "EHR_INTEGRITY_MAC_KEY_FILE",
    "EHR_INTEGRITY_MAC_KEY_ID",
    "EHR_KEYCLOAK_AUDIENCES",
    "EHR_KEYCLOAK_REALM",
    "EHR_KEYCLOAK_REQUIRE_VERIFIED_EMAIL",
    "EHR_KEYCLOAK_ROLE_MAP",
    "EHR_KEYCLOAK_ROLE_MAP_FILE",
    "EHR_KEYCLOAK_URL",
    "EHR_METRICS",
    "EHR_MISSED_REASONS_FILE",
    "EHR_MLLP_AGENT",
    "EHR_MLLP_ALLOW_REMOTE",
    "EHR_MLLP_BIND",
    "EHR_MLLP_EVENTS",
    "EHR_MLLP_IDLE_SECONDS",
    "EHR_MLLP_KEPT_ANSWER",
    "EHR_MLLP_MAX_CONNECTIONS",
    "EHR_MLLP_PROCESSING_ID",
    "EHR_MLLP_SENDING_APPLICATIONS",
    "EHR_MLLP_TLS_CERT_FILE",
    "EHR_MLLP_TLS_CLIENT_CA_FILE",
    "EHR_MLLP_TLS_CLIENT_NAMES",
    "EHR_MLLP_TLS_KEY_FILE",
    "EHR_MLLP_VERSIONS",
    "EHR_OBSERVATION_LATE_DAYS",
    "EHR_OUTBOX_INTERVAL_SECS",
    "EHR_PACKS",
    "EHR_PACKS_DIR",
    "EHR_PACK_WINNER_PHONE_CALLING_CODE",
    "EHR_PASETO_KEYS",
    "EHR_PASETO_KEYS_URL",
    "EHR_PUBLIC_BASE_URL",
    "EHR_RATE_LIMIT_COMPARE_PER_MINUTE",
    "EHR_RATE_LIMIT_PER_MINUTE",
    "EHR_REFERRAL_TIMEOUTS",
    "EHR_REFUSAL_RULES_FILE",
    "EHR_REQUIRE_AUTH",
    "EHR_REQUIRE_PERMISSION_BASIS",
    "EHR_SECOND_FACTOR",
    "EHR_SITE_HOLIDAYS",
    "EHR_SITE_TIME_ZONE",
    "EHR_START_ON_NEWER_DATABASE",
    "EHR_TASK_REMINDER_MINUTES",
    "EHR_TASK_RULES_FILE",
    "EHR_TOKEN_AUDIENCE",
    "EHR_TOKEN_ISSUER",
];

/// Names that something else in this project reads, so that one shell or one `.env` can hold them beside the service's.
pub const ELSEWHERE: &[&str] = &[
    "EHR_ALLOW_INSECURE_COOKIE",
    "EHR_API",
    "EHR_API_URL",
    "EHR_AUDIT_TOKEN_COMMAND",
    "EHR_BLESS",
    "EHR_DB_RUNNER",
    "EHR_DB_SHARDS",
    "EHR_DEV_PG_PORT",
    "EHR_ENVIRONMENT",
    "EHR_FUZZ_BUILD",
    "EHR_FUZZ_TOOLCHAIN",
    "EHR_PQ_TLS_PORT",
    "EHR_PUBLIC_URL",
    "EHR_REDIS_NAME",
    "EHR_REDIS_PASSWORD",
    "EHR_REDIS_PORT",
    "EHR_REDIS_URL",
    "EHR_SMOKE_SCRIPT_TESTS",
    "EHR_STAGING",
    "EHR_TEST_REDIS_URL",
    "EHR_THEME_COOKIE",
    "EHR_TLS_CERT",
    "EHR_TLS_KEY",
    "EHR_TRUST_FORWARDED_PROTO",
    "EHR_UI_REDIS_PORT",
    "EHR_UNSAFE_CASES_BINARY",
];

/// Families of names that something else in this project reads. No setting of the service begins with one.
pub const ELSEWHERE_PREFIXES: &[&str] = &[
    "EHR_AUDIT_VERIFY_",
    "EHR_CHAOS_",
    "EHR_CI_",
    "EHR_E2E_",
    "EHR_EXAMPLE_",
    "EHR_LOAD_",
    "EHR_LOW_",
    "EHR_OIDC_",
    "EHR_PG_",
    "EHR_PREFLIGHT_",
    "EHR_PRE_PUSH_",
    "EHR_SANDBOX_",
    "EHR_SESSION_",
    "EHR_TRY_",
];

/// Whether `name` is one the service reads, or belongs to something else in this project.
#[must_use]
pub fn is_known(name: &str) -> bool {
    READ.contains(&name)
        || ELSEWHERE.contains(&name)
        || ELSEWHERE_PREFIXES.iter().any(|p| name.starts_with(p))
}

/// Refuse the environment when it holds an `EHR_` name that nothing reads.
///
/// # Errors
///
/// A message with every such name, and the closest name the service does read. It never holds a value: the value of a
/// misspelt key is a key.
pub fn check(environment: impl IntoIterator<Item = (String, String)>) -> Result<(), String> {
    let mut unknown: Vec<String> = environment
        .into_iter()
        .filter(|(name, value)| {
            name.starts_with("EHR_") && !is_known(name) && !from_kubernetes(name, value)
        })
        .map(|(name, _)| name)
        .collect();
    if unknown.is_empty() {
        return Ok(());
    }
    unknown.sort();
    let said: Vec<String> = unknown
        .iter()
        .map(|name| match closest(name) {
            Some(meant) => format!("{name} (did you mean {meant}?)"),
            None => name.clone(),
        })
        .collect();
    Err(format!(
        "nothing reads these settings, so they would be ignored: {}. Correct or remove them",
        said.join(", ")
    ))
}

/// The process environment, for [`check`]. A name or a value that is not UTF-8 is read with replacement characters.
#[must_use]
pub fn process_environment() -> Vec<(String, String)> {
    std::env::vars_os()
        .map(|(n, v)| {
            (
                n.to_string_lossy().into_owned(),
                v.to_string_lossy().into_owned(),
            )
        })
        .collect()
}

/// Whether Kubernetes added this by itself: for a Service named `ehr` or `ehr-…` it puts `EHR_SERVICE_HOST`,
/// `EHR_SERVICE_PORT`, `EHR_PORT` and `EHR_PORT_1241_TCP…` in every pod of the namespace.
fn from_kubernetes(name: &str, value: &str) -> bool {
    let address = value.starts_with("tcp://") || value.starts_with("udp://");
    if name.ends_with("_SERVICE_HOST") || name.ends_with("_PORT") && address {
        return true;
    }
    if let Some((_, rest)) = name.split_once("_SERVICE_PORT") {
        return (rest.is_empty() || rest.starts_with('_')) && value.parse::<u16>().is_ok();
    }
    // `…_PORT_<number>_<TCP or UDP>`, and that with `_PROTO`, `_PORT` or `_ADDR` after it.
    let mut left = name;
    while let Some((_, after)) = left.split_once("_PORT_") {
        let mut parts = after.split('_');
        if parts.next().is_some_and(|n| n.parse::<u16>().is_ok())
            && matches!(parts.next(), Some("TCP" | "UDP" | "SCTP"))
            && matches!(parts.next(), None | Some("PROTO" | "PORT" | "ADDR"))
            && parts.next().is_none()
        {
            return true;
        }
        left = after;
    }
    false
}

/// The name in [`READ`] nearest to `name`, when it is near enough to be what was meant: at most a third of the letters
/// after `EHR_` wrong.
fn closest(name: &str) -> Option<&'static str> {
    let letters = name.strip_prefix("EHR_")?.len();
    READ.iter()
        .filter_map(|known| Some((distance(name, known)?, *known)))
        .min()
        .filter(|(wrong, _)| wrong.checked_mul(3).is_some_and(|w| w <= letters))
        .map(|(_, known)| known)
}

/// How many letters must be put in, taken out or changed to make `a` into `b` (Levenshtein). `None` when the
/// count does not fit, and then no name is suggested.
fn distance(a: &str, b: &str) -> Option<usize> {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut left = i.checked_add(1)?;
        let mut next = Vec::with_capacity(row.len());
        next.push(left);
        for (above, y) in row.windows(2).zip(&b) {
            let [diagonal, up] = above else { continue };
            left = diagonal
                .checked_add(usize::from(x != *y))?
                .min(up.checked_add(1)?)
                .min(left.checked_add(1)?);
            next.push(left);
        }
        row = next;
    }
    row.last().copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::path::Path;

    fn one(name: &str, value: &str) -> Result<(), String> {
        check([(name.to_string(), value.to_string())])
    }

    #[test]
    fn a_misspelt_name_is_refused_with_the_one_meant_and_never_its_value() {
        for (wrong, meant) in [
            ("EHR_INTEGRITY_MAC_KY", "EHR_INTEGRITY_MAC_KEY"),
            ("EHR_INTEGRITY_MACKEY", "EHR_INTEGRITY_MAC_KEY"),
            (
                "EHR_REQUIRE_PERMISION_BASIS",
                "EHR_REQUIRE_PERMISSION_BASIS",
            ),
            ("EHR_SITE_TIMEZONE", "EHR_SITE_TIME_ZONE"),
            ("EHR_METRIC", "EHR_METRICS"),
        ] {
            let said = one(wrong, "s3cret-value").unwrap_err();
            assert!(
                said.contains(&format!("{wrong} (did you mean {meant}?)")),
                "{said}"
            );
            assert!(!said.contains("s3cret"), "{said}");
        }
        // Nothing near: named, with no guess.
        let said = one("EHR_XYZZY", "1").unwrap_err();
        assert!(
            said.contains("EHR_XYZZY") && !said.contains("did you mean"),
            "{said}"
        );
    }

    #[test]
    fn every_unknown_name_is_said_at_once() {
        let said = check(
            ["EHR_ZZ", "PATH", "EHR_AA", "EHR_METRICS"].map(|n| (n.to_string(), String::new())),
        )
        .unwrap_err();
        assert!(said.contains("EHR_AA, EHR_ZZ."), "{said}");
        assert!(
            !said.contains("PATH") && !said.contains("EHR_METRICS"),
            "{said}"
        );
    }

    #[test]
    fn known_names_and_other_programs_names_pass() {
        for name in READ.iter().chain(ELSEWHERE) {
            assert_eq!(one(name, "x"), Ok(()), "{name}");
        }
        for name in [
            "EHR_CI_ONLY",
            "EHR_SESSION_IDLE_SECONDS",
            "PATH",
            "DB_URL",
            "XEHR_A",
        ] {
            assert_eq!(one(name, "x"), Ok(()), "{name}");
        }
    }

    #[test]
    fn what_kubernetes_adds_for_a_service_named_ehr_passes_and_little_else_does() {
        for (name, value) in [
            ("EHR_SERVICE_HOST", "192.0.2.11"),
            ("EHR_SERVICE_PORT", "1241"),
            ("EHR_SERVICE_PORT_HTTP", "1241"),
            ("EHR_PORT", "tcp://192.0.2.11:1241"),
            ("EHR_PORT_1241_TCP", "tcp://192.0.2.11:1241"),
            ("EHR_PORT_1241_TCP_PROTO", "tcp"),
            ("EHR_PORT_1241_TCP_PORT", "1241"),
            ("EHR_PORT_1241_TCP_ADDR", "192.0.2.11"),
            ("EHR_RECORD_API_SERVICE_HOST", "192.0.2.11"),
            ("EHR_RECORD_API_PORT_1241_TCP", "tcp://192.0.2.11:1241"),
        ] {
            assert_eq!(one(name, value), Ok(()), "{name}");
        }
        for (name, value) in [
            ("EHR_PORT", "1241"),
            ("EHR_SERVICE_PORT", "yes"),
            ("EHR_PORT_NUMBER", "1241"),
            ("EHR_PORT_1241_HTTP", "1241"),
        ] {
            assert!(one(name, value).is_err(), "{name}");
        }
    }

    #[test]
    fn the_lists_are_sorted_and_do_not_overlap() {
        for list in [READ, ELSEWHERE, ELSEWHERE_PREFIXES] {
            assert!(list.is_sorted(), "{list:?}");
        }
        for name in READ {
            assert!(!ELSEWHERE.contains(name), "{name}");
            for prefix in ELSEWHERE_PREFIXES {
                assert!(
                    !name.starts_with(prefix),
                    "{name} would hide behind {prefix}"
                );
            }
        }
    }

    #[test]
    fn distance_counts_edits() {
        assert_eq!(distance("", "abc"), Some(3));
        assert_eq!(distance("abc", ""), Some(3));
        assert_eq!(distance("kitten", "sitting"), Some(3));
        assert_eq!(distance("same", "same"), Some(0));
    }

    /// Read by a library from the prefix `EHR`, so the whole name is nowhere in this source as a string.
    const BY_A_LIBRARY: &[&str] = &[
        "EHR_INTEGRITY_MAC_KEYS_RETIRED",
        "EHR_INTEGRITY_MAC_KEY_ID",
        "EHR_KEYCLOAK_REQUIRE_VERIFIED_EMAIL",
        "EHR_KEYCLOAK_ROLE_MAP",
        "EHR_KEYCLOAK_ROLE_MAP_FILE",
    ];

    /// The text of every file under `dir` with one of the endings `wanted`, but for this one.
    fn texts(dir: &Path, wanted: &[&str], out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
            let path = entry.unwrap().path();
            if path.is_dir() {
                texts(&path, wanted, out);
            } else if path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| wanted.contains(&e))
                && !path.ends_with("setting_names.rs")
            {
                out.push(std::fs::read_to_string(&path).unwrap());
            }
        }
    }

    /// Every whole `EHR_` name in `text`; `quoted` takes only those that are a string by themselves.
    fn names(text: &str, quoted: bool) -> BTreeSet<String> {
        text.match_indices("EHR_")
            .filter_map(|(at, _)| {
                let before = text[..at].chars().next_back();
                let name: String = text[at..]
                    .chars()
                    .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == '_')
                    .collect();
                let after = text[at..][name.len()..].chars().next();
                let whole = !before.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
                let is_string = before == Some('"') && after == Some('"');
                (whole && !name.ends_with('_') && (!quoted || is_string)).then_some(name)
            })
            .collect()
    }

    #[test]
    fn every_name_the_source_reads_is_listed_and_every_listed_name_is_read() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut source = Vec::new();
        texts(&root.join("src"), &["rs"], &mut source);
        texts(
            &root.join("electronic-health-record-domain/src"),
            &["rs"],
            &mut source,
        );
        let read: BTreeSet<String> = source.iter().flat_map(|t| names(t, true)).collect();
        assert!(read.len() > 40, "the scan saw only {} names", read.len());
        let unlisted: Vec<_> = read.iter().filter(|n| !is_known(n)).collect();
        assert!(
            unlisted.is_empty(),
            "read and not listed, so setting one would stop the service: add to setting_names::READ: {unlisted:?}"
        );
        let unread: Vec<_> = READ
            .iter()
            .filter(|n| !read.contains(**n) && !BY_A_LIBRARY.contains(n))
            .collect();
        assert!(
            unread.is_empty(),
            "listed and read by nobody, so setting one would do nothing: {unread:?}"
        );
    }

    #[test]
    fn the_names_of_the_ui_the_scripts_and_the_compose_files_do_not_stop_the_service() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut held = Vec::new();
        texts(&root.join("scripts"), &["sh", "py"], &mut held);
        for file in [
            "compose.yaml",
            "compose.dev.yaml",
            "operations/example-deployment/compose.yaml",
            "operations/example-deployment/example.sh",
            "electronic-health-record-ui-with-svelte/src/env.ts",
        ] {
            held.push(std::fs::read_to_string(root.join(file)).unwrap());
        }
        let strange: BTreeSet<String> = held
            .iter()
            .flat_map(|t| names(t, false))
            .filter(|n| !is_known(n))
            .collect();
        assert!(
            strange.is_empty(),
            "used beside the service and unknown to it: add to setting_names::ELSEWHERE: {strange:?}"
        );
    }
}
