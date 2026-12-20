#!/bin/sh
# Gate rcm-doc (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
set -eu
cd "$(dirname "$0")/../../modules/revenue-cycle-management-service/revenue-cycle-management"
# Private items included: a broken link or an undocumented public item fails.
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items --locked
