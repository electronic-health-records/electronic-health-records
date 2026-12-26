//! ER-2 through the real binary: `check`, which connects to nothing, and `start` refuse a production
//! database connection that does not verify the server's name, and print no password.

use std::process::{Command, Output};

const BINARY: &str = env!("CARGO_BIN_EXE_electronic-health-record");

fn run(command: &str, sslmode: &str) -> Output {
    Command::new(BINARY)
        .arg(command)
        .env_clear()
        .env("APP_ENV", "production")
        .env(
            "EHR_INTEGRITY_MAC_KEY",
            "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
        )
        .env(
            "DB_URL",
            format!("postgres://ehr:secret-pw@db.invalid/ehr?sslmode={sslmode}"),
        )
        .output()
        .expect("the binary runs")
}

fn said(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn production_refuses_a_connection_that_does_not_verify_the_server() {
    for command in ["check", "start"] {
        for sslmode in ["disable", "require", "verify-ca"] {
            let out = run(command, sslmode);
            let text = said(&out);
            assert!(!out.status.success(), "{command} {sslmode}: {text}");
            // `disable` is refused by `axa` first, in its own words.
            assert!(text.contains("verify-full"), "{command} {sslmode}: {text}");
            assert!(!text.contains("secret-pw"), "{command} {sslmode}: {text}");
        }
    }
    let out = run("check", "verify-full");
    let text = said(&out);
    assert!(out.status.success(), "{text}");
    assert!(!text.contains("secret-pw"), "{text}");
}
