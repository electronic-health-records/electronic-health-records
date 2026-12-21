#!/bin/sh
# Gate pas-rust-doc (AC-16): run by .github/workflows/ci.yml and scripts/ci-local.sh. Private items are documented too, and a broken link or a missing public doc fails.
set -eu
cd "$(dirname "$0")/../../modules/patient-administration-service"
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items --workspace --locked
