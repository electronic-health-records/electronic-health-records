#!/bin/sh
# Gate mods-rust-fmt: run by .github/workflows/ci.yml and scripts/ci-local.sh. The small pure-rule modules (listed below): formatting.
set -eu
cd "$(dirname "$0")/../../modules"
python3 ../scripts/rule-modules.py
crates="$(cut -f1 ../scripts/rule-modules.tsv)"
for crate in $crates; do
  (cd "$crate" && cargo fmt --all --check)
done
