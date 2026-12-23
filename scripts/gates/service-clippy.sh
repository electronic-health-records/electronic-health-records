#!/bin/sh
# Gate service-clippy (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
set -eu
cd "$(dirname "$0")/../../electronic-health-record-service-with-rust"
cargo clippy --workspace --all-targets --all-features -- -D warnings
# The fuzz programs are built only at night: compile them here, so a changed function does not leave one behind.
cd fuzz && cargo check --bins --locked --target-dir ../target
