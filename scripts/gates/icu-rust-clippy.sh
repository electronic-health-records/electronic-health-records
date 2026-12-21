#!/bin/sh
# Gate icu-rust-clippy (ICU-15): run by .github/workflows/ci.yml and scripts/ci-local.sh. It runs in the module, with the module's own toolchain file.
set -eu
cd "$(dirname "$0")/../../modules/intensive-care-unit"
(cd intensive-care-unit-scores-with-rust && cargo clippy --all-targets --locked -- -D warnings)
