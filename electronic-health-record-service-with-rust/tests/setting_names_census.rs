//! FH-1: the list of setting names is what the source reads, no more and no less, and the real binary refuses a name that is
//! not on it. Database-free.

use electronic_health_record::setting_names::{READ, is_known};
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

const BINARY: &str = env!("CARGO_BIN_EXE_electronic-health-record");

/// Read by a library from the prefix `EHR`, so the whole name is nowhere in this source as a string.
const BY_A_LIBRARY: &[&str] = &[
    "EHR_INTEGRITY_MAC_KEYS_RETIRED",
    "EHR_INTEGRITY_MAC_KEY_ID",
    "EHR_KEYCLOAK_REQUIRE_VERIFIED_EMAIL",
    "EHR_KEYCLOAK_ROLE_MAP",
    "EHR_KEYCLOAK_ROLE_MAP_FILE",
];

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
            let after = text[at + name.len()..].chars().next();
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
