#!/bin/sh
# Gate mods-rust-test: run by .github/workflows/ci.yml and scripts/ci-local.sh. The small pure-rule modules: every test (the libraries are pure, so all of them run here).
set -eu
cd "$(dirname "$0")/../../modules"
crates="$(cut -f1 ../scripts/rule-modules.tsv)"
for crate in $crates; do
  (cd "$crate" && cargo test --locked)
done
