#!/bin/sh
# Gate rcm-service-fmt (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
set -eu
cd "$(dirname "$0")/../../modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust"
cargo fmt --check
