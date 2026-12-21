#!/bin/sh
# Gate icu-rust-test (ICU-15): run by .github/workflows/ci.yml and scripts/ci-local.sh. The library is pure and the service stateless, so every test runs here.
set -eu
cd "$(dirname "$0")/../../modules/intensive-care-unit"
for crate in intensive-care-unit-scores-with-rust intensive-care-unit-service-with-rust; do
  (cd "$crate" && cargo test --locked)
done
