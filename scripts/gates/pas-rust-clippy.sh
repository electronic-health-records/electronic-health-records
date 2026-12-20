#!/bin/sh
# Gate pas-rust-clippy (AC-15, AC-16): run by .github/workflows/ci.yml and scripts/ci-local.sh. It runs in the module, with the module's own toolchain files.
set -eu
cd "$(dirname "$0")/../../modules/patient-administration-service"
cargo clippy --workspace --all-targets --locked -- -D warnings
