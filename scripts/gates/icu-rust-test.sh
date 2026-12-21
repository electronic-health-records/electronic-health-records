#!/bin/sh
# Gate icu-rust-test (ICU-15): run by .github/workflows/ci.yml and scripts/ci-local.sh. The library is pure, so every test runs here.
set -eu
cd "$(dirname "$0")/../../modules/intensive-care-unit"
(cd intensive-care-unit-scores-with-rust && cargo test --locked)
