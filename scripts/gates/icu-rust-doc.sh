#!/bin/sh
# Gate icu-rust-doc (ICU-15): run by .github/workflows/ci.yml and scripts/ci-local.sh. Private items are documented too, and a broken link or a missing public doc fails.
set -eu
cd "$(dirname "$0")/../../modules/intensive-care-unit"
(cd intensive-care-unit-scores-with-rust && RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items --locked)
