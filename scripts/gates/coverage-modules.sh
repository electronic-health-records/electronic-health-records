#!/bin/sh
# Gate coverage-modules (AD-43): run by .github/workflows/ci.yml and scripts/ci-local.sh. Every module crate whose tests need
# no database: lines run by its unit and integration tests, with a floor for each just under the figure measured on
# 2026-12-23 (2026-12-24 for the eleven newest). A floor may rise; lowering one needs a written reason. A line that ran is not a line that was checked.
#
# Not here: patient administration and the care pathway service, most of whose tests need PostgreSQL.
# Under 99, and why: a program's `main` (the engine's demo and the three services) is run by no test; the care pathway's
# authentication verifier carries a test issuer that only the service's tests use.
#
# With Homebrew's Rust, which has no llvm-profdata, the tools come from rustup's pinned toolchain (rust-llvm-tools.sh), or
# set LLVM_COV and LLVM_PROFDATA to those of an LLVM as new as rustc's.
set -eu
modules="$(cd "$(dirname "$0")/../../modules" && pwd)"
. "$modules/../scripts/rust-llvm-tools.sh"
failed=""
while read -r floor crate; do
  echo "== $crate (floor $floor)"
  (cd "$modules/$crate" && cargo llvm-cov --locked --all-features --summary-only --fail-under-lines "$floor" \
    --ignore-filename-regex '(\.cargo/registry|/tests/|/benches/)' </dev/null) || failed="$failed $crate"
done <<'FLOORS'
99 anaesthetics/anaesthetics-safety-with-rust
92 care-pathway/authentication-verifier-with-rust
99 care-pathway/care-pathway-matcher-with-rust
99 care-pathway/entity-ref-with-rust
99 care-pathway/integrity-mac-with-rust
99 cardiology/cardiology-safety-with-rust
92 clinical-decision-support/clinical-decision-support-engine-with-rust
99 clinical-decision-support/clinical-decision-support-news2-with-rust
94 clinical-decision-support/clinical-decision-support-service-with-rust
99 dermatology/dermatology-safety-with-rust
99 emergency-department/emergency-flow-with-rust
99 endocrinology/endocrinology-safety-with-rust
99 gastroenterology/gastroenterology-safety-with-rust
99 geriatrics/geriatrics-safety-with-rust
99 physical-therapy/physical-therapy-safety-with-rust
99 hormone-therapy/hormone-therapy-safety-with-rust
99 occupational-therapy/occupational-therapy-safety-with-rust
99 speech-therapy/speech-therapy-safety-with-rust
99 respiratory-therapy/respiratory-therapy-safety-with-rust
99 cognitive-behaviour-therapy/cognitive-behaviour-therapy-safety-with-rust
99 chemotherapy/chemotherapy-safety-with-rust
99 radiotherapy/radiotherapy-safety-with-rust
99 immunotherapy/immunotherapy-safety-with-rust
99 acupuncture/acupuncture-safety-with-rust
99 gerontology/gerontology-assessment-with-rust
99 gynaecology/gynaecology-safety-with-rust
99 haematology/haematology-safety-with-rust
99 histology/histology-tracking-with-rust
99 immunology/immunology-safety-with-rust
99 intensive-care-unit/intensive-care-unit-scores-with-rust
80 intensive-care-unit/intensive-care-unit-service-with-rust
99 kinesiology/kinesiology-measures-with-rust
99 laboratory/laboratory-results-with-rust
92 maternity-neonatal/maternity-observations-with-rust
99 neonatology/neonatology-safety-with-rust
99 nephrology/nephrology-safety-with-rust
99 neurology/neurology-safety-with-rust
99 nutrition/nutrition-safety-with-rust
99 obstetrics/obstetrics-safety-with-rust
99 oncology/oncology-safety-with-rust
99 operating-theatre/theatre-safety-with-rust
99 ophthalmology/ophthalmology-safety-with-rust
99 otolaryngology/otolaryngology-safety-with-rust
99 paediatrics/paediatrics-safety-with-rust
99 pathology/pathology-reports-with-rust
99 patient-flow/patient-flow-with-rust
99 pharmacy/pharmacy-safety-with-rust
99 physiology/physiology-measures-with-rust
99 psychology/psychology-measures-with-rust
99 radiology/radiology-safety-with-rust
97 revenue-cycle-management-service/revenue-cycle-management
76 revenue-cycle-management-service/revenue-cycle-management-service-with-rust
99 rheumatology/rheumatology-safety-with-rust
99 task-management/ward-tasks-with-rust
99 urology/urology-safety-with-rust
99 vaccinations/vaccination-safety-with-rust
99 virology/virology-results-with-rust
FLOORS
if [ -n "$failed" ]; then
  echo "coverage-modules: a test failed or the lines run fell under the floor:$failed" >&2
  exit 1
fi
