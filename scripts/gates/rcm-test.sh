#!/bin/sh
# Gate rcm-test (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
set -eu
cd "$(dirname "$0")/../../modules/revenue-cycle-management-service/revenue-cycle-management"
# The README's example is a documentation test, so plain `cargo test` runs everything.
cargo test --locked --no-fail-fast
