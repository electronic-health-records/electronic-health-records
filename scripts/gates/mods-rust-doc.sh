#!/bin/sh
# Gate mods-rust-doc: run by .github/workflows/ci.yml and scripts/ci-local.sh. The small pure-rule modules: rustdoc with warnings denied, private items included.
set -eu
cd "$(dirname "$0")/../../modules"
crates="$(cut -f1 ../scripts/rule-modules.tsv)"
for crate in $crates; do
  (cd "$crate" && RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items --locked)
done
