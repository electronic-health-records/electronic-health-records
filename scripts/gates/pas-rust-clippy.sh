#!/bin/sh
# Gate pas-rust-clippy (AC-15, AC-16): run by .github/workflows/ci.yml and scripts/ci-local.sh. It runs in the module, with the module's own toolchain files.
set -eu
cd "$(dirname "$0")/../../modules/patient-administration-system"
cargo clippy --workspace --all-targets --locked -- -D warnings
# The fuzz programs are built only at night: compile them here, so a changed function does not leave one behind.
# Not --locked: its lock file is not in git, on purpose (fuzz/.gitignore).
cd patient-administration-system-with-rust/fuzz && cargo check --bins --target-dir ../../target
