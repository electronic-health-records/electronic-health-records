#!/bin/sh
# Checks for scripts/ci-changes.sh (LC-7, LC-22).
#
# 1. Fixed cases: documents skip the build jobs, changes to the matcher's tests skip service DB/FHIR/container jobs, each
#    project's files run its jobs, an unknown file runs everything, and --local-projects maps changed paths locally.
# 2. A census of what the tests read: every tracked file that a project's code or tests name, in every project
#    (scripts/ci-test-reads.py), must run that project's jobs when it changes (and `service=true` when the reading
#    test file has `#[ignore` DB/FHIR tests). A new test that reads a document fails here until ci-changes.sh lists it.
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
fails=0

classify() { printf '%s\n' "$@" | sh scripts/ci-changes.sh | paste -sd' ' -; }
local_projects() { printf '%s\n' "$@" | sh scripts/ci-changes.sh --local-projects; }
needs_script_docs() { printf '%s\n' "$@" | sh scripts/ci-changes.sh --needs-script-docs; }

check() { # what, expected, paths...
  what="$1"
  expected="$2"
  shift 2
  got="$(classify "$@")"
  if [ "$got" = "$expected" ]; then
    echo "ok: $what"
  else
    echo "FAIL: $what: expected '$expected', got '$got'" >&2
    fails=$((fails + 1))
  fi
}

check_local() { # what, expected, paths...
  what="$1"
  expected="$2"
  shift 2
  got="$(local_projects "$@")"
  if [ "$got" = "$expected" ]; then
    echo "ok: local: $what"
  else
    echo "FAIL: local: $what: expected '$expected', got '$got'" >&2
    fails=$((fails + 1))
  fi
}

check "nothing changed" "rust=false service=false ui=false swift=false kotlin=false"
check "documents only" "rust=false service=false ui=false swift=false kotlin=false" tasks.md plan.md spec/16-open-questions.md governance/hazard-log/x.md \
  locales/en-us/communications/github-discussions/general.txt llms.txt
check "a new list of known exploited vulnerabilities scans both images" "rust=false service=true ui=true swift=false kotlin=false" governance/known-exploited-cves.txt
check "a feature file, which the service runs (audit 10)" "rust=true service=true ui=false swift=false kotlin=false" spec/features/refused-disclosure.feature
check_local "a feature file" "service docs" spec/features/refused-disclosure.feature
check "the HL7 samples page, which the service's test reads" "rust=true service=true ui=false swift=false kotlin=false" operations/hl7/samples/README.md
check "a care pathway crate's README, which its test reads" "rust=true service=false ui=false swift=false kotlin=false" modules/care-pathway/entity-ref-with-rust/README.md
for doc in SECURITY.md LICENSE.md spec/figures.md spec/locales.md governance/retention-schedule.md governance/translation-review.md; do
  check "patient administration's $doc, which its tests read" "rust=true service=false ui=false swift=false kotlin=false" "modules/patient-administration-system/$doc"
done
check "a published crate's README, which the service's test reads" "rust=true service=false ui=false swift=false kotlin=false" modules/vaccinations/vaccination-safety-with-rust/README.md modules/nutrition/nutrition-safety-with-rust/README.md
check "the hazard log alone" "rust=false service=false ui=false swift=false kotlin=false" governance/clinical-safety/hazard-log.csv
check "the matcher's library runs the service, which builds it by path (MB-1)" "rust=true service=true ui=false swift=false kotlin=false" electronic-health-record-matcher-with-rust/src/lib.rs
check "the matcher's manifest too" "rust=true service=true ui=false swift=false kotlin=false" electronic-health-record-matcher-with-rust/Cargo.toml
check "the matcher's tests skip service DB/FHIR/container jobs" "rust=true service=false ui=false swift=false kotlin=false" electronic-health-record-matcher-with-rust/tests/main.rs electronic-health-record-matcher-with-rust/fuzz/fuzz_targets/compare.rs
check "tutorial 1 runs rust (matcher) without service DB/FHIR/container" "rust=true service=false ui=false swift=false kotlin=false" docs/tutorials/01-match-two-records/a.json
check "a service document" "rust=true service=true ui=false swift=false kotlin=false" electronic-health-record-service-with-rust/spec/index.md
check "the UI's tests" "rust=false service=false ui=true swift=false kotlin=false" electronic-health-record-ui-with-svelte/tests/e2e/smoke.spec.ts
check "the UI's source (read by the service's censuses, skips DB/FHIR)" "rust=true service=false ui=true swift=false kotlin=false" \
  electronic-health-record-ui-with-svelte/src/lib/strings.ts
check "the workflow itself" "rust=true service=true ui=true swift=true kotlin=true" .github/workflows/ci.yml
check "a script" "rust=true service=true ui=true swift=true kotlin=true" scripts/ci-local.sh
check "chart fixture runs service and UI jobs" "rust=true service=true ui=true swift=false kotlin=false" scripts/load/chart-open.json
check "load harness runs service jobs without mobile" "rust=true service=true ui=false swift=false kotlin=false" scripts/load/scenarios.mjs
check "the HL7 character sets run the Rust tests of both feeds" "rust=true service=false ui=false swift=false kotlin=false" operations/hl7/character-sets.csv
check_local "the HL7 character sets" "pas service docs" operations/hl7/character-sets.csv
check "alert rules run rust API census without DB/FHIR/container" "rust=true service=false ui=false swift=false kotlin=false" operations/monitoring/alerts.yml
check "an unknown file" "rust=true service=true ui=true swift=true kotlin=true" something-new.yaml
check "a document among code (service)" "rust=true service=true ui=false swift=false kotlin=false" README.md electronic-health-record-service-with-rust/src/app.rs
check "a document among code (matcher)" "rust=true service=true ui=false swift=false kotlin=false" README.md electronic-health-record-matcher-with-rust/src/lib.rs
check "the iOS app" "rust=false service=false ui=false swift=true kotlin=false" electronic-health-record-mobile-app-with-swift/Sources/EHRCore/Banner.swift
check "the Android app" "rust=false service=false ui=false swift=false kotlin=true" electronic-health-record-mobile-app-with-kotlin/app/build.gradle.kts
check "an iOS gate" "rust=false service=false ui=false swift=true kotlin=false" scripts/gates/mobile-swift-test.sh
check "an Android gate" "rust=false service=false ui=false swift=false kotlin=true" scripts/gates/mobile-kotlin-build.sh
pam=modules/patient-administration-system/patient-administration-system
check "the patient administration iOS app (EH-30)" "rust=true service=false ui=false swift=true kotlin=false" $pam-mobile-app-with-swift/Package.swift
check "its Android app" "rust=true service=false ui=false swift=false kotlin=true" $pam-mobile-app-with-kotlin/app/build.gradle.kts
check "its web words are read by both apps" "rust=true service=false ui=false swift=true kotlin=true" $pam-ui-with-svelte/src/lib/messages/en.json
check "its iOS words are read by the Android app" "rust=true service=false ui=false swift=true kotlin=true" \
  $pam-mobile-app-with-swift/Sources/PASMobileCore/Resources/en.lproj/Localizable.strings
check "the Lily pin is both apps'" "rust=false service=false ui=false swift=true kotlin=true" scripts/fetch-lily.sh
check "the mobile coverage check is both apps'" "rust=false service=false ui=false swift=true kotlin=true" scripts/check-mobile-coverage.py
check "the banner cases shared by the web UI and both apps" "rust=false service=false ui=true swift=true kotlin=true" spec/mobile-apps/fixtures/national-numbers.json
check "a handoff commit (31ea7cf04): changelogs, a generator and its output" "rust=false service=false ui=false swift=false kotlin=false" \
  CHANGELOG.md electronic-health-record-service-with-rust/CHANGELOG.md scripts/generate-status.sh spec/14-implementation-status.md tasks.md
check "a project's changelog" "rust=false service=false ui=false swift=false kotlin=false" electronic-health-record-ui-with-svelte/CHANGELOG.md \
  electronic-health-record-mobile-app-with-swift/CHANGELOG.md
check "a generator and a docs gate" "rust=false service=false ui=false swift=false kotlin=false" scripts/generate-llms.py scripts/generate-status.sh \
  scripts/gates/docs-links.sh
check "a gate that is not a docs gate still runs everything" "rust=true service=true ui=true swift=true kotlin=true" scripts/gates/service-test.sh
check "the mobile contract is a document" "rust=false service=false ui=false swift=false kotlin=false" spec/mobile-apps/index.md

check_local "nothing changed" ""
check_local "documents only" "docs" tasks.md spec/local-ci.md
check_local "per-project changelog is docs only" "docs" electronic-health-record-service-with-rust/CHANGELOG.md
check_local "matcher code" "matcher service" electronic-health-record-matcher-with-rust/src/lib.rs
check_local "matcher tests" "matcher" electronic-health-record-matcher-with-rust/tests/main.rs
check "revenue cycle management skips service DB/FHIR/container jobs" "rust=true service=false ui=false swift=false kotlin=false" modules/revenue-cycle-management-service/revenue-cycle-management/src/lib.rs
check "a module's changelog" "rust=false service=false ui=false swift=false kotlin=false" modules/revenue-cycle-management-service/revenue-cycle-management/CHANGELOG.md
check_local "revenue cycle management code" "rcm" modules/revenue-cycle-management-service/revenue-cycle-management/src/claim.rs
check "its service and UI do too" "rust=true service=false ui=false swift=false kotlin=false" modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust/src/api.rs modules/revenue-cycle-management-service/revenue-cycle-management-ui-with-svelte/src/app.css
check_local "its service and UI code" "rcm" modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust/Cargo.lock modules/revenue-cycle-management-service/revenue-cycle-management-ui-with-svelte/src/routes/+page.svelte
check_local "its UI's doc" "rcm docs" modules/revenue-cycle-management-service/revenue-cycle-management-ui-with-svelte/README.md
check_local "revenue cycle management doc" "rcm docs" modules/revenue-cycle-management-service/revenue-cycle-management/spec/index.md
check "clinical decision support skips service DB/FHIR/container jobs" "rust=true service=false ui=false swift=false kotlin=false" modules/clinical-decision-support/clinical-decision-support-news2-with-rust/src/lib.rs modules/clinical-decision-support/clinical-decision-support-ui-with-svelte/src/app.css modules/clinical-decision-support/knowledge/example-analyte.json
check "its documents need only the docs job" "rust=false service=false ui=false swift=false kotlin=false" modules/clinical-decision-support/spec/index.md
check_local "clinical decision support code and hazard log" "cds" modules/clinical-decision-support/clinical-decision-support-service-with-rust/Cargo.lock modules/clinical-decision-support/governance/clinical-safety/hazard-log.csv
check_local "clinical decision support doc" "cds docs" modules/clinical-decision-support/clinical-decision-support-engine-with-rust/README.md
check "patient administration skips service DB/FHIR/container jobs" "rust=true service=false ui=false swift=false kotlin=false" modules/patient-administration-system/patient-administration-system-with-rust/src/lib.rs modules/patient-administration-system/patient-administration-system-ui-with-svelte/src/app.css
check "its documents need only the docs job" "rust=false service=false ui=false swift=false kotlin=false" modules/patient-administration-system/spec/index.md
check_local "patient administration code and lockfile" "pas" modules/patient-administration-system/Cargo.lock modules/patient-administration-system/patient-administration-system-ui-with-svelte/src/routes/+page.svelte
check_local "patient administration doc" "pas docs" modules/patient-administration-system/README.md
check_local "intensive care unit code and lockfile" "icu" modules/intensive-care-unit/intensive-care-unit-scores-with-rust/Cargo.lock modules/intensive-care-unit/intensive-care-unit-scores-with-rust/src/sofa.rs
check_local "intensive care unit doc" "icu docs" modules/intensive-care-unit/README.md
check_local "laboratory code and lockfile" "mods" modules/laboratory/laboratory-results-with-rust/Cargo.lock modules/laboratory/laboratory-results-with-rust/src/delta.rs
check_local "paediatrics doc" "mods docs" modules/paediatrics/README.md
check "the vaccinations module runs the service jobs, because the service uses it" "rust=true service=true ui=false swift=false kotlin=false" modules/vaccinations/vaccination-safety-with-rust/src/schedule.rs
check_local "vaccinations code" "mods service" modules/vaccinations/vaccination-safety-with-rust/src/schedule.rs
check "the nutrition module runs the service jobs, because the service uses it" "rust=true service=true ui=false swift=false kotlin=false" modules/nutrition/nutrition-safety-with-rust/src/criteria.rs
check_local "nutrition code and doc" "mods service docs" modules/nutrition/nutrition-safety-with-rust/src/diet.rs modules/nutrition/spec/index.md
check "decimal changes run the Rust modules" "rust=true service=false ui=false swift=false kotlin=false" modules/decimal_difference.rs
check_local "shared decimal comparison" "mods" modules/decimal_difference.rs
check "the specialty modules run no service job, because the record does not use them" "rust=true service=false ui=false swift=false kotlin=false" modules/oncology/oncology-safety-with-rust/src/lib.rs modules/histology/histology-tracking-with-rust/src/lib.rs modules/pathology/pathology-reports-with-rust/src/lib.rs modules/gerontology/gerontology-assessment-with-rust/src/lib.rs modules/psychology/psychology-measures-with-rust/src/lib.rs modules/radiology/radiology-safety-with-rust/src/lib.rs modules/neurology/neurology-safety-with-rust/src/lib.rs modules/virology/virology-results-with-rust/src/lib.rs modules/haematology/haematology-safety-with-rust/src/lib.rs modules/gynaecology/gynaecology-safety-with-rust/src/lib.rs modules/urology/urology-safety-with-rust/src/lib.rs modules/nephrology/nephrology-safety-with-rust/src/lib.rs modules/physiology/physiology-measures-with-rust/src/lib.rs modules/kinesiology/kinesiology-measures-with-rust/src/lib.rs modules/immunology/immunology-safety-with-rust/src/lib.rs modules/dermatology/dermatology-safety-with-rust/src/lib.rs modules/ophthalmology/ophthalmology-safety-with-rust/src/lib.rs modules/gastroenterology/gastroenterology-safety-with-rust/src/lib.rs modules/cardiology/cardiology-safety-with-rust/src/lib.rs modules/endocrinology/endocrinology-safety-with-rust/src/lib.rs modules/otolaryngology/otolaryngology-safety-with-rust/src/lib.rs modules/neonatology/neonatology-safety-with-rust/src/lib.rs modules/rheumatology/rheumatology-safety-with-rust/src/lib.rs modules/anaesthetics/anaesthetics-safety-with-rust/src/lib.rs modules/obstetrics/obstetrics-safety-with-rust/src/lib.rs modules/geriatrics/geriatrics-safety-with-rust/src/lib.rs modules/physical-therapy/physical-therapy-safety-with-rust/src/lib.rs modules/hormone-therapy/hormone-therapy-safety-with-rust/src/lib.rs modules/occupational-therapy/occupational-therapy-safety-with-rust/src/lib.rs modules/speech-therapy/speech-therapy-safety-with-rust/src/lib.rs modules/respiratory-therapy/respiratory-therapy-safety-with-rust/src/lib.rs modules/cognitive-behaviour-therapy/cognitive-behaviour-therapy-safety-with-rust/src/lib.rs modules/chemotherapy/chemotherapy-safety-with-rust/src/lib.rs modules/radiotherapy/radiotherapy-safety-with-rust/src/lib.rs modules/immunotherapy/immunotherapy-safety-with-rust/src/lib.rs modules/acupuncture/acupuncture-safety-with-rust/src/lib.rs
check_local "specialty module code" "mods" modules/oncology/oncology-safety-with-rust/Cargo.lock modules/histology/histology-tracking-with-rust/Cargo.lock modules/pathology/pathology-reports-with-rust/Cargo.lock modules/gerontology/gerontology-assessment-with-rust/Cargo.lock modules/psychology/psychology-measures-with-rust/Cargo.lock modules/radiology/radiology-safety-with-rust/Cargo.lock modules/neurology/neurology-safety-with-rust/Cargo.lock modules/virology/virology-results-with-rust/Cargo.lock modules/haematology/haematology-safety-with-rust/Cargo.lock modules/gynaecology/gynaecology-safety-with-rust/Cargo.lock modules/urology/urology-safety-with-rust/Cargo.lock modules/nephrology/nephrology-safety-with-rust/Cargo.lock modules/physiology/physiology-measures-with-rust/Cargo.lock modules/kinesiology/kinesiology-measures-with-rust/Cargo.lock modules/immunology/immunology-safety-with-rust/Cargo.lock modules/dermatology/dermatology-safety-with-rust/Cargo.lock modules/ophthalmology/ophthalmology-safety-with-rust/Cargo.lock modules/gastroenterology/gastroenterology-safety-with-rust/Cargo.lock modules/cardiology/cardiology-safety-with-rust/Cargo.lock modules/endocrinology/endocrinology-safety-with-rust/Cargo.lock modules/otolaryngology/otolaryngology-safety-with-rust/Cargo.lock modules/neonatology/neonatology-safety-with-rust/Cargo.lock modules/rheumatology/rheumatology-safety-with-rust/Cargo.lock modules/anaesthetics/anaesthetics-safety-with-rust/Cargo.lock modules/obstetrics/obstetrics-safety-with-rust/Cargo.lock modules/geriatrics/geriatrics-safety-with-rust/Cargo.lock modules/physical-therapy/physical-therapy-safety-with-rust/Cargo.lock modules/hormone-therapy/hormone-therapy-safety-with-rust/Cargo.lock modules/occupational-therapy/occupational-therapy-safety-with-rust/Cargo.lock modules/speech-therapy/speech-therapy-safety-with-rust/Cargo.lock modules/respiratory-therapy/respiratory-therapy-safety-with-rust/Cargo.lock modules/cognitive-behaviour-therapy/cognitive-behaviour-therapy-safety-with-rust/Cargo.lock modules/chemotherapy/chemotherapy-safety-with-rust/Cargo.lock modules/radiotherapy/radiotherapy-safety-with-rust/Cargo.lock modules/immunotherapy/immunotherapy-safety-with-rust/Cargo.lock modules/acupuncture/acupuncture-safety-with-rust/Cargo.lock
check_local "specialty module docs" "mods docs" modules/oncology/README.md modules/histology/README.md modules/pathology/README.md modules/gerontology/README.md modules/psychology/README.md modules/radiology/README.md modules/neurology/README.md modules/virology/README.md modules/haematology/README.md modules/gynaecology/README.md modules/urology/README.md modules/nephrology/README.md modules/physiology/README.md modules/kinesiology/README.md modules/immunology/README.md modules/dermatology/README.md modules/ophthalmology/README.md modules/gastroenterology/README.md modules/cardiology/README.md modules/endocrinology/README.md modules/otolaryngology/README.md modules/neonatology/README.md modules/rheumatology/README.md modules/anaesthetics/README.md modules/obstetrics/README.md modules/geriatrics/README.md modules/physical-therapy/README.md modules/hormone-therapy/README.md modules/occupational-therapy/README.md modules/speech-therapy/README.md modules/respiratory-therapy/README.md modules/cognitive-behaviour-therapy/README.md modules/chemotherapy/README.md modules/radiotherapy/README.md modules/immunotherapy/README.md modules/acupuncture/README.md
check_local "care pathway code and lockfile" "cpw" modules/care-pathway/care-pathway-matcher-with-rust/Cargo.lock modules/care-pathway/care-pathway-service-with-rust/src/auth.rs
check_local "care pathway doc" "cpw docs" modules/care-pathway/README.md
check_local "matcher doc" "matcher docs" electronic-health-record-matcher-with-rust/README.md
check_local "UI source defers Rust census locally" "ui" electronic-health-record-ui-with-svelte/src/lib/strings.ts
check_local "service code" "service" electronic-health-record-service-with-rust/src/app.rs
check_local "SECURITY.md runs service, ui and docs" "service ui docs" SECURITY.md
check_local "rust-toolchain.toml runs every Rust project" "matcher rcm cds pas icu mods cpw service" rust-toolchain.toml
check_local "mobile banner fixture runs ui, swift, kotlin and docs" "ui swift kotlin docs" spec/mobile-apps/fixtures/national-numbers.json
check_local "unknown file runs all projects" "matcher rcm cds pas icu mods cpw service ui swift kotlin docs" .github/workflows/ci.yml

if [ "$(needs_script_docs scripts/generate-status.sh)" = "true" ] && [ "$(needs_script_docs tasks.md)" = "false" ]; then
  echo "ok: --needs-script-docs separates script harnesses from prose"
else
  echo "FAIL: --needs-script-docs" >&2
  fails=$((fails + 1))
fi
bad_rc=0
sh scripts/ci-changes.sh --bogus </dev/null >/dev/null 2>&1 || bad_rc=$?
if [ "$bad_rc" -eq 64 ]; then
  echo "ok: unknown flag exits 64"
else
  echo "FAIL: unknown flag exited $bad_rc, expected 64" >&2
  fails=$((fails + 1))
fi

# The census: what each project's code and tests name (scripts/ci-test-reads.py), in every project.
reads="$(python3 -B scripts/ci-test-reads.py)"
count=0
last=
ci=
local_names=
while read -r flag name path; do
  [ -n "$flag" ] || continue
  count=$((count + 1))
  if [ "$path" != "$last" ]; then
    last=$path
    ci=" $(classify "$path") "
    local_names=" $(local_projects "$path") "
  fi
  case "$ci" in
    *" $flag=true "*) ;;
    *)
      echo "FAIL: $path is read by the $flag tests, and a change to it would not run them (list it in scripts/ci-changes.sh)" >&2
      fails=$((fails + 1))
      ;;
  esac
  [ "$name" = - ] && continue
  case "$local_names" in
    *" $name "*) ;;
    *)
      echo "FAIL: $path is read by the $name tests, and a local run would not run them (list it in scripts/ci-changes.sh)" >&2
      fails=$((fails + 1))
      ;;
  esac
done <<EOF
$reads
EOF
# A scan that sees too little passes anything: it must find these, one for each way of naming a file.
for seen in spec/features/refused-disclosure.feature operations/hl7/samples/README.md \
  modules/patient-administration-system/spec/locales.md modules/patient-administration-system/SECURITY.md \
  modules/care-pathway/entity-ref-with-rust/README.md modules/vaccinations/vaccination-safety-with-rust/README.md; do
  case "$reads" in
    *" $seen"*) ;;
    *)
      echo "FAIL: the census does not see that $seen is read; the scan is broken" >&2
      fails=$((fails + 1))
      ;;
  esac
done
echo "census: $count reads checked"

if [ "$fails" -ne 0 ]; then
  echo "$fails check(s) failed" >&2
  exit 1
fi
echo "all ci-changes checks passed"
