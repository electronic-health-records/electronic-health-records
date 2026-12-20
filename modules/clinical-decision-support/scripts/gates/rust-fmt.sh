#!/bin/sh
# Gate rust-fmt: formatting of the three crates. The one definition, run by scripts/ci-local.sh and .github/workflows/ci.yml.
set -eu
cd "$(dirname "$0")/../.."
for crate in clinical-decision-support-news2-with-rust clinical-decision-support-engine-with-rust clinical-decision-support-service-with-rust; do
  (cd "$crate" && cargo fmt --check)
done
