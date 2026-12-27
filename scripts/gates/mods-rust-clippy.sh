#!/bin/sh
# Gate mods-rust-clippy: run by .github/workflows/ci.yml and scripts/ci-local.sh. The small pure-rule modules: clippy with warnings denied, in each module with its own toolchain file.
set -eu
cd "$(dirname "$0")/../../modules"
crates="$(cut -f1 ../scripts/rule-modules.tsv)"
for crate in $crates; do
  (cd "$crate" && cargo clippy --all-targets --locked -- -D warnings)
done
