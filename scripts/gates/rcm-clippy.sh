#!/bin/sh
# Gate rcm-clippy (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
set -eu
cd "$(dirname "$0")/../../modules/revenue-cycle-management-service/revenue-cycle-management"
# The arithmetic and no-panic lints are in the crate root, so this one run checks them too (LC-26).
cargo clippy --all-targets --all-features --locked -- -D warnings
