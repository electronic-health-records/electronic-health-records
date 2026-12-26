//! FH-12 through the real binary: `check` and `start` refuse production without a usable audit key, unless that is
//! accepted by name, and a command that writes no audit row does not ask for one.

use std::process::{Command, Output};

const BINARY: &str = env!("CARGO_BIN_EXE_electronic-health-record");
const KEY: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";

/// Run the binary in `app_env`, with a database on this machine that nothing answers for.
fn run(app_env: &str, command: &[&str], vars: &[(&str, &str)]) -> (Output, String) {
    let out = Command::new(BINARY)
        .args(command)
        .env_clear()
        .env("APP_ENV", app_env)
        .env("DB_URL", "postgres://ehr@127.0.0.1:1/ehr")
        .env("DB_CONNECT_TIMEOUT", "2000")
        .envs(vars.iter().copied())
        .output()
        .expect("the binary runs");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out, text)
}

#[test]
fn production_refuses_to_start_without_an_audit_key() {
    // `container-dev` is a name of this project's own: only development and test are not held to the rule.
    for app_env in ["production", "container-dev"] {
        for command in ["check", "start"] {
            let (out, text) = run(app_env, &[command], &[]);
            assert!(!out.status.success(), "{app_env} {command}: {text}");
            assert!(
                text.contains("EHR_ALLOW_UNKEYED_AUDIT"),
                "{app_env} {command}: {text}"
            );
        }
    }
    let (out, text) = run("production", &["check"], &[("EHR_INTEGRITY_MAC_KEY", KEY)]);
    assert!(out.status.success(), "{text}");
    assert!(!text.contains(KEY), "{text}");
    let (out, text) = run(
        "production",
        &["check"],
        &[("EHR_ALLOW_UNKEYED_AUDIT", "true")],
    );
    assert!(out.status.success(), "{text}");
    let (out, text) = run("development", &["check"], &[]);
    assert!(out.status.success(), "{text}");
}

#[test]
fn a_key_that_cannot_be_used_is_not_passed_over() {
    for (name, value) in [
        ("EHR_INTEGRITY_MAC_KEY", "abcd1234"),
        ("EHR_INTEGRITY_MAC_KEY_FILE", "/nowhere/audit-key"),
    ] {
        for command in ["check", "start"] {
            let vars = [(name, value), ("EHR_ALLOW_UNKEYED_AUDIT", "true")];
            let (out, text) = run("production", &[command], &vars);
            assert!(!out.status.success(), "{name} {command}: {text}");
            assert!(
                text.contains("refusing to start"),
                "{name} {command}: {text}"
            );
            assert!(!text.contains("abcd1234"), "{name} {command}: {text}");
        }
    }
}

#[test]
fn a_new_key_under_the_old_keys_name_is_refused() {
    let retired = format!("k1:{KEY}");
    let vars = [
        ("EHR_INTEGRITY_MAC_KEY", KEY),
        ("EHR_INTEGRITY_MAC_KEYS_RETIRED", retired.as_str()),
    ];
    for command in ["check", "start"] {
        let (out, text) = run("production", &[command], &vars);
        assert!(!out.status.success(), "{command}: {text}");
        assert!(
            text.contains("EHR_INTEGRITY_MAC_KEY_ID"),
            "{command}: {text}"
        );
        assert!(!text.contains(KEY), "{command}: {text}");
    }
    let named = [vars[0], vars[1], ("EHR_INTEGRITY_MAC_KEY_ID", "k2")];
    let (out, text) = run("production", &["check"], &named);
    assert!(out.status.success(), "{text}");
}

#[test]
fn a_database_command_needs_no_audit_key() {
    let (out, text) = run("production", &["db", "status"], &[]);
    // It fails for want of a database, and not for want of a key.
    assert!(!out.status.success(), "{text}");
    assert!(!text.contains("audit"), "{text}");
}
