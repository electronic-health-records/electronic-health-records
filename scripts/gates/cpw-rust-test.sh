#!/bin/sh
# Gate cpw-rust-test: run by .github/workflows/ci.yml and scripts/ci-local.sh. Care pathway: the matcher and the service tests that need no database (the service's database suites are ignored; CP-2).
set -eu
cd "$(dirname "$0")/../../modules/care-pathway"
for crate in care-pathway-matcher-with-rust care-pathway-service-with-rust; do
  (cd "$crate" && cargo test --locked)
done
