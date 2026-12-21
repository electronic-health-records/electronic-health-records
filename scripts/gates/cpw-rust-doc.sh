#!/bin/sh
# Gate cpw-rust-doc: run by .github/workflows/ci.yml and scripts/ci-local.sh. Care pathway: rustdoc with warnings denied, private items included, in every crate.
set -eu
cd "$(dirname "$0")/../../modules/care-pathway"
for crate in care-pathway-matcher-with-rust care-pathway-service-with-rust entity-ref-with-rust integrity-mac-with-rust authentication-verifier-with-rust; do
  (cd "$crate" && RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items --locked)
done
