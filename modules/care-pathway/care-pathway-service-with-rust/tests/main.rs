//! One test program for the integration tests that can share a process: each file is a module here, so an edit relinks
//! one program, not sixteen. The files stay where they are. A file that sets the auth settings or the event transport,
//! installs a global subscriber, or counts process-wide or table-wide totals stays its own program; `Cargo.toml` lists
//! those and says why. A new file in `tests/` must be declared here or there (`autotests = false`), or it is never built
//! or run.
//!
//! Run one file's tests with `cargo test --test main <module>::`. The database tests (`--ignored`) share one database:
//! run them with `--test-threads=1`, as `scripts/gates/cpw-database.sh` does.

mod deduplicate_coverage;
mod import_timeout;
mod kept_on_write;
mod matching;
mod post_quantum_handshake;
mod post_quantum_http;
mod post_quantum_tls;
mod requests;
mod same_name_duplicates;
mod search_sync_db;
mod traceability;
mod wire_time;

/// With `autotests = false`, a file nobody declares is never built or run.
#[test]
fn every_test_file_is_declared() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |name: &str| std::fs::read_to_string(root.join(name)).unwrap_or_default();
    let manifest = read("Cargo.toml");
    let modules = read("tests/main.rs") + &read("tests/outbox.rs");
    let mut undeclared = Vec::new();
    for entry in std::fs::read_dir(root.join("tests")).expect("tests/ is readable") {
        let path = entry.expect("a directory entry").path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let stem = path.file_stem().expect("a file name").to_string_lossy();
        if !manifest.contains(&format!("tests/{stem}.rs"))
            && !modules.lines().any(|line| line == format!("mod {stem};"))
        {
            undeclared.push(stem.into_owned());
        }
    }
    assert!(
        undeclared.is_empty(),
        "declare in tests/main.rs or Cargo.toml: {undeclared:?}"
    );
}
