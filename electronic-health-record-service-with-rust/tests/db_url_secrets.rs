//! ER-10: a password in `DB_URL`, in the authority or in the query part, is in nothing the real binary
//! prints: not from `check`, and not from a `start` or a `db status` that fails to connect or is refused.

use std::process::Command;

const BINARY: &str = env!("CARGO_BIN_EXE_electronic-health-record");
const AUTHORITY: &str = "authority-pw-7d1c";
const QUERY: &str = "query-pw-93ab";

/// What the binary printed for `command` with `url` as `DB_URL`, at the most talkative log level.
fn printed(command: &[&str], app_env: &str, url: &str) -> String {
    let out = Command::new(BINARY)
        .args(command)
        .env_clear()
        .env("APP_ENV", app_env)
        .env("DB_URL", url)
        // With no audit key a `start` in production is refused before the driver sees the address (FH-12).
        .env(
            "EHR_INTEGRITY_MAC_KEY",
            "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
        )
        .env("DB_CONNECT_TIMEOUT", "2000")
        .env("LOG_ENABLE", "true")
        .env("LOG_LEVEL", "trace")
        .env("RUST_BACKTRACE", "1")
        .output()
        .expect("the binary runs");
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn a_database_password_is_never_printed() {
    // Port 1 on this machine refuses at once. The other addresses are wrong in ways that reach the
    // parser's and the driver's error messages.
    let urls = [
        format!("postgres://ehr:{AUTHORITY}@127.0.0.1:1/ehr?password={QUERY}"),
        format!("postgres://ehr:{AUTHORITY}@127.0.0.1:1/ehr?password={QUERY}&sslmode=nonsense"),
        format!("postgres://ehr:{AUTHORITY}@127.0.0.1:notaport/ehr?password={QUERY}"),
        format!("postgres://ehr:{AUTHORITY}@db.invalid/ehr?password={QUERY}&sslmode=require"),
        format!("nonsense://ehr:{AUTHORITY}@127.0.0.1:1/ehr?password={QUERY}"),
    ];
    let commands: [&[&str]; 3] = [&["check"], &["start"], &["db", "status"]];
    for url in &urls {
        for command in commands {
            for app_env in ["development", "production"] {
                let text = printed(command, app_env, url);
                // `check` of a good address says little, but never nothing: an empty capture would pass vacuously.
                assert!(
                    !text.trim().is_empty(),
                    "{command:?} {app_env} printed nothing"
                );
                for secret in [AUTHORITY, QUERY] {
                    assert!(
                        !text.contains(secret),
                        "{command:?} {app_env} printed a password from {}: {}",
                        url.replace(AUTHORITY, "A").replace(QUERY, "Q"),
                        text.replace(AUTHORITY, "<<A>>").replace(QUERY, "<<Q>>")
                    );
                }
            }
        }
    }
}
