#!/bin/sh
# Gate rcm-service-doc (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
set -eu
cd "$(dirname "$0")/../../modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust"
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items --locked
