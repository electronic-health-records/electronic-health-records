#!/bin/sh
# Gate pas-rust-test (AC-15, AC-16): run by .github/workflows/ci.yml and scripts/ci-local.sh. It runs in the module, with the module's own toolchain files.
set -eu
cd "$(dirname "$0")/../../modules/patient-administration-system"
# The tests that need no database (the others are marked #[ignore]), then the doctests, which nextest does not run.
if command -v cargo-nextest >/dev/null 2>&1; then
  cargo nextest run --workspace --locked
else
  # One at a time: some tests set the process's environment (the time zone), and side by side they break each other.
  cargo test --workspace --locked --lib --bins --tests -- --test-threads=1
fi
cargo test --workspace --locked --doc
