#!/bin/sh
# Gate rust-msrv (QA-8, LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
# Each crate builds with the oldest Rust its Cargo.toml's `rust-version` claims (1.99, which axa 0.31
# needs for the services; 1.98 for the libraries), overriding the pin in rust-toolchain.toml. Library, binary and test code, with the
# lockfile as committed. A toolchain that is not installed is installed (minimal profile).
set -eu
root="$(cd "$(dirname "$0")/../.." && pwd)"
for crate in electronic-health-record-matcher-with-rust modules/revenue-cycle-management-service/revenue-cycle-management \
  modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust \
  modules/clinical-decision-support/clinical-decision-support-news2-with-rust \
  modules/clinical-decision-support/clinical-decision-support-engine-with-rust \
  modules/clinical-decision-support/clinical-decision-support-service-with-rust \
  modules/patient-administration-system \
  modules/intensive-care-unit/intensive-care-unit-scores-with-rust \
  modules/intensive-care-unit/intensive-care-unit-service-with-rust \
  modules/laboratory/laboratory-results-with-rust \
  modules/pharmacy/pharmacy-safety-with-rust \
  modules/emergency-department/emergency-flow-with-rust \
  modules/operating-theatre/theatre-safety-with-rust \
  modules/maternity-neonatal/maternity-observations-with-rust \
  modules/paediatrics/paediatrics-safety-with-rust \
  modules/task-management/ward-tasks-with-rust \
  modules/patient-flow/patient-flow-with-rust \
  modules/vaccinations/vaccination-safety-with-rust \
  modules/nutrition/nutrition-safety-with-rust \
  modules/oncology/oncology-safety-with-rust \
  modules/histology/histology-tracking-with-rust \
  modules/pathology/pathology-reports-with-rust \
  modules/gerontology/gerontology-assessment-with-rust \
  modules/psychology/psychology-measures-with-rust \
  modules/radiology/radiology-safety-with-rust \
  modules/neurology/neurology-safety-with-rust \
  modules/virology/virology-results-with-rust \
  modules/haematology/haematology-safety-with-rust \
  modules/gynaecology/gynaecology-safety-with-rust \
  modules/urology/urology-safety-with-rust \
  modules/nephrology/nephrology-safety-with-rust \
  modules/physiology/physiology-measures-with-rust \
  modules/kinesiology/kinesiology-measures-with-rust \
  modules/immunology/immunology-safety-with-rust \
  modules/dermatology/dermatology-safety-with-rust \
  modules/ophthalmology/ophthalmology-safety-with-rust \
  modules/gastroenterology/gastroenterology-safety-with-rust \
  modules/cardiology/cardiology-safety-with-rust \
  modules/endocrinology/endocrinology-safety-with-rust \
  modules/otolaryngology/otolaryngology-safety-with-rust \
  modules/neonatology/neonatology-safety-with-rust \
  modules/rheumatology/rheumatology-safety-with-rust \
  modules/anaesthetics/anaesthetics-safety-with-rust \
  modules/obstetrics/obstetrics-safety-with-rust \
  modules/geriatrics/geriatrics-safety-with-rust \
  modules/physical-therapy/physical-therapy-safety-with-rust \
  modules/hormone-therapy/hormone-therapy-safety-with-rust \
  modules/occupational-therapy/occupational-therapy-safety-with-rust \
  modules/speech-therapy/speech-therapy-safety-with-rust \
  modules/respiratory-therapy/respiratory-therapy-safety-with-rust \
  modules/cognitive-behaviour-therapy/cognitive-behaviour-therapy-safety-with-rust \
  modules/chemotherapy/chemotherapy-safety-with-rust \
  modules/radiotherapy/radiotherapy-safety-with-rust \
  modules/immunotherapy/immunotherapy-safety-with-rust \
  modules/acupuncture/acupuncture-safety-with-rust \
  modules/care-pathway/care-pathway-matcher-with-rust \
  modules/care-pathway/care-pathway-service-with-rust \
  modules/care-pathway/entity-ref-with-rust \
  modules/care-pathway/integrity-mac-with-rust \
  modules/care-pathway/authentication-verifier-with-rust \
  electronic-health-record-service-with-rust; do
  version="$(sed -n 's/^rust-version *= *"\(.*\)"/\1/p' "$root/$crate/Cargo.toml")"
  if [ -z "$version" ]; then
    echo "rust-msrv: $crate/Cargo.toml has no rust-version" >&2
    exit 1
  fi
  if ! rustup run "$version" rustc --version >/dev/null 2>&1; then
    rustup toolchain install "$version" --profile minimal --no-self-update
  fi
  echo "rust-msrv: $crate on Rust $version"
  # Not `cargo +$version`: a cargo that is not rustup's (Homebrew's, say) does not know that form.
  (cd "$root/$crate" && rustup run "$version" cargo check --locked --workspace --all-targets)
done
