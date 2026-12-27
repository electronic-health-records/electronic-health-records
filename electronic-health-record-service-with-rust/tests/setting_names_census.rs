//! FH-1: the real binary refuses a setting name that is not on the list. That the list is what the source reads, no more and
//! no less, is tested beside it, in `src/setting_names.rs`. Database-free.

use std::process::Command;

const BINARY: &str = env!("CARGO_BIN_EXE_electronic-health-record");

#[test]
fn the_binary_refuses_a_misspelt_name_and_says_which_was_meant() {
    let run = |command: &str, name: &str| {
        let out = Command::new(BINARY)
            .arg(command)
            .env_clear()
            .env("APP_ENV", "development")
            .env("DB_URL", "postgres://ehr:pw@127.0.0.1:1/ehr")
            .env(name, "0123456789abcdef-the-value")
            .output()
            .expect("the binary runs");
        let said = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        (out.status.success(), said)
    };
    for command in ["check", "start"] {
        let (ok, said) = run(command, "EHR_INTEGRITY_MAC_KY");
        assert!(!ok, "{command}: {said}");
        assert!(
            said.contains("EHR_INTEGRITY_MAC_KY (did you mean EHR_INTEGRITY_MAC_KEY?)"),
            "{command}: {said}"
        );
        assert!(!said.contains("the-value"), "{command}: {said}");
    }
    let (ok, said) = run("check", "EHR_INTEGRITY_MAC_KEY");
    assert!(ok, "{said}");
}

#[test]
fn help_and_offline_checks_describe_the_service_commands() {
    let run = |args: &[&str]| {
        Command::new(BINARY)
            .args(args)
            .env_clear()
            .env("APP_ENV", "development")
            .env("DB_URL", "postgres://ehr:pw@127.0.0.1:1/ehr")
            .env("EHR_TASK_REMINDER_MINUTES", "bogus")
            .output()
            .expect("binary runs")
    };
    for args in [&["--help"][..], &["check", "--help"]] {
        let help = run(args);
        assert!(help.status.success());
        let text = String::from_utf8_lossy(&help.stdout);
        assert!(text.contains("reminder"), "{text}");
        assert!(!text.contains("Run a named task"), "{text}");
    }
    for args in [&["task"][..], &["task", "missing"]] {
        let task = run(args);
        assert!(!task.status.success());
        assert!(String::from_utf8_lossy(&task.stderr).contains("registers no tasks"));
    }
    let check = run(&["check"]);
    assert!(!check.status.success());
    assert!(String::from_utf8_lossy(&check.stderr).contains("EHR_TASK_REMINDER_MINUTES"));
}
