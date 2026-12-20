#!/bin/sh
# Gate rust-doc: documentation, private items included. The one definition, run by scripts/ci-local.sh and .github/workflows/ci.yml.
set -eu
cd "$(dirname "$0")/../.."
for crate in clinical-decision-support-news2-with-rust clinical-decision-support-engine-with-rust clinical-decision-support-service-with-rust; do
  (cd "$crate" && RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --document-private-items)
done
