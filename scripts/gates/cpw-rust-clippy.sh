#!/bin/sh
# Gate cpw-rust-clippy: run by .github/workflows/ci.yml and scripts/ci-local.sh. Care pathway: clippy with warnings denied, in every crate.
set -eu
cd "$(dirname "$0")/../../modules/care-pathway"
for crate in care-pathway-matcher-with-rust care-pathway-service-with-rust entity-ref-with-rust integrity-mac-with-rust authentication-verifier-with-rust; do
  (cd "$crate" && cargo clippy --all-targets --locked -- -D warnings)
done
# The fuzz programs are built only at night: compile them here, so a changed function does not leave one behind.
# Not --locked: their lock files are not in git, on purpose (fuzz/.gitignore).
for crate in care-pathway-matcher-with-rust care-pathway-service-with-rust; do
  (cd "$crate/fuzz" && cargo check --bins --target-dir ../target)
done
