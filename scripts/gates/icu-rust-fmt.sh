#!/bin/sh
# Gate icu-rust-fmt (ICU-15): run by .github/workflows/ci.yml and scripts/ci-local.sh. It runs in the module, with the module's own toolchain file.
set -eu
cd "$(dirname "$0")/../../modules/intensive-care-unit"
(cd intensive-care-unit-scores-with-rust && cargo fmt --all -- --check)
