#!/bin/sh
# Gate rust-clippy: lints, with the checked-arithmetic and no-panic lists in the crate roots. The one definition, run by scripts/ci-local.sh and .github/workflows/ci.yml.
set -eu
cd "$(dirname "$0")/../.."
for crate in clinical-decision-support-news2-with-rust clinical-decision-support-engine-with-rust clinical-decision-support-service-with-rust; do
  (cd "$crate" && cargo clippy --locked --all-targets -- -D warnings)
done
