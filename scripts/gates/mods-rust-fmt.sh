#!/bin/sh
# Gate mods-rust-fmt: run by .github/workflows/ci.yml and scripts/ci-local.sh. The six pure-rule modules (laboratory, pharmacy, emergency department, operating theatre, maternity and neonatal, paediatrics): formatting.
set -eu
cd "$(dirname "$0")/../../modules"
for crate in laboratory/laboratory-results-with-rust pharmacy/pharmacy-safety-with-rust emergency-department/emergency-flow-with-rust operating-theatre/theatre-safety-with-rust maternity-neonatal/maternity-observations-with-rust paediatrics/paediatrics-safety-with-rust; do
  (cd "$crate" && cargo fmt --all --check)
done
