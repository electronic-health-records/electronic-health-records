#!/bin/sh
# Gate cpw-rust-fmt: run by .github/workflows/ci.yml and scripts/ci-local.sh. Care pathway: formatting, in the matcher, the service and the three vendored libraries.
set -eu
cd "$(dirname "$0")/../../modules/care-pathway"
for crate in care-pathway-matcher-with-rust care-pathway-service-with-rust entity-ref-with-rust integrity-mac-with-rust authentication-verifier-with-rust; do
  (cd "$crate" && cargo fmt --all --check)
done
