#!/bin/sh
# Gate mods-rust-clippy: run by .github/workflows/ci.yml and scripts/ci-local.sh. The small pure-rule modules: clippy with warnings denied, in each module with its own toolchain file.
set -eu
cd "$(dirname "$0")/../../modules"
for crate in laboratory/laboratory-results-with-rust pharmacy/pharmacy-safety-with-rust emergency-department/emergency-flow-with-rust operating-theatre/theatre-safety-with-rust maternity-neonatal/maternity-observations-with-rust paediatrics/paediatrics-safety-with-rust task-management/ward-tasks-with-rust patient-flow/patient-flow-with-rust vaccinations/vaccination-safety-with-rust nutrition/nutrition-safety-with-rust; do
  (cd "$crate" && cargo clippy --all-targets --locked -- -D warnings)
done
