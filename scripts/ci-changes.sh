#!/bin/sh
# Which CI jobs or local projects a set of changed files needs (LC-7, LC-22). Reads paths, one per line, on stdin.
#
# Default (no flag): prints GitHub Actions outputs:
#   rust=true|false     matcher, API unit/census tests, MSRV, cargo deny, coverage
#   service=true|false  API Postgres tests, FHIR validator, API container image
#   ui=true|false       clinician UI, pnpm audit, UI container image, CodeQL (JS/TS)
#   swift=true|false    iOS app (MP-4)
#   kotlin=true|false   Android app (MP-4)
#
# With --local-projects: prints space-separated local ci-local.sh project names (`matcher rcm cds pas icu mods cpw service ui swift kotlin docs`)
# for the changed files, deferring cross-project census checks (e.g. UI -> Rust censuses) to GitHub CI.
# With --needs-script-docs: prints `true` or `false` (whether script/workflow/monitoring/tutorial tests were touched).
#
# A path it does not know sets everything, so a new kind of file runs everything until it is listed here. Documents set
# neither in CI, except the ones a project's tests read: those set that project. `scripts/test_ci_changes.sh` scans
# every project's code and tests for the files they name (scripts/ci-test-reads.py) and fails if a change to one would
# not run them. It reads literal paths, so a path put together some other way is not seen. The docs, secret-scan,
# toolchain and hazard-log jobs run on every push regardless, and the nightly run (`schedule` in ci.yml) runs everything.
set -eu
mode="ci"
case "${1:-}" in
  "") ;;
  --local-projects) mode="local" ;;
  --needs-script-docs) mode="script-docs" ;;
  *)
    echo "usage: sh scripts/ci-changes.sh [--local-projects | --needs-script-docs]" >&2
    exit 64
    ;;
esac

rust=false
service=false
ui=false
swift=false
kotlin=false

l_matcher=false
l_rcm=false
l_cds=false
l_pas=false
l_icu=false
l_mods=false
l_cpw=false
l_service=false
l_ui=false
l_swift=false
l_kotlin=false
l_docs=false
l_script_docs=false

while IFS= read -r path; do
  [ -n "$path" ] || continue
  case "$path" in
    # Documents that a project's tests read, so more than the docs job (scripts/test_ci_changes.sh finds them). They
    # come first, above the rules that send a document to the docs job alone.
    spec/features/* | operations/hl7/samples/README.md)
      rust=true
      service=true
      l_service=true
      l_docs=true ;;
    modules/patient-administration-system/LICENSE.md | \
    modules/patient-administration-system/SECURITY.md | \
    modules/patient-administration-system/spec/figures.md | \
    modules/patient-administration-system/spec/locales.md | \
    modules/patient-administration-system/governance/retention-schedule.md | \
    modules/patient-administration-system/governance/translation-review.md | \
    modules/patient-administration-system/operations/*.md)
      rust=true
      l_pas=true
      l_docs=true ;;
    modules/care-pathway/entity-ref-with-rust/README.md)
      rust=true
      l_cpw=true
      l_docs=true ;;
    # The READMEs of the published crates that the service's crate_pages test reads.
    modules/vaccinations/vaccination-safety-with-rust/README.md | modules/nutrition/nutrition-safety-with-rust/README.md)
      rust=true
      l_mods=true
      l_docs=true ;;
    # Known inputs of the docs job only (LC-20): a project's changelog, the generators of the generated documents and
    # the docs gates. Named here, above the project directories and the catch-all, so a handoff commit does not
    # compile every project. The docs job runs on every push. A test that came to read one of these would fail
    # scripts/test_ci_changes.sh until it is moved to a rule of its own.
    electronic-health-record-*/CHANGELOG.md | modules/*/CHANGELOG.md)
      l_docs=true ;;
    scripts/generate-*.sh | scripts/generate-*.py | scripts/*split[-_]changelog.py | scripts/gates/docs-*)
      l_docs=true
      l_script_docs=true ;;
    # The chart fixture is read by both the load driver and the clinician page test (AD-81).
    scripts/load/chart-open.json)
      rust=true
      service=true
      ui=true
      l_service=true
      l_ui=true
      l_docs=true
      l_script_docs=true ;;
    # Load harness (spec/performance-testing.md) and unsafe case pack (SM-4): service jobs in CI, no mobile runners (HO-1 / tasks.md).
    scripts/load/* | scripts/unsafe-cases/*)
      rust=true
      service=true
      l_service=true
      l_docs=true
      l_script_docs=true ;;
    # Toolchain pin covers every Rust project locally and all Rust jobs in CI.
    rust-toolchain.toml)
      rust=true
      service=true
      l_matcher=true
      l_rcm=true
      l_cds=true
      l_pas=true
      l_icu=true
      l_mods=true
      l_cpw=true
      l_service=true ;;
    # What a published image is checked against (PD-4): a new list or exception scans both images again.
    governance/known-exploited-cves.txt | governance/container-vuln-exceptions.csv)
      service=true
      ui=true
      l_docs=true ;;
    # Read by the service's tests, or built into the service.
    governance/personal-data-inventory.csv | governance/crypto-inventory.csv)
      rust=true
      service=true
      l_service=true
      l_docs=true ;;
    packs/* | ci/* | Cargo.lock)
      rust=true
      service=true
      l_service=true ;;
    # Read by the service's tests (standards::tests keeps the table of standard versions equal to src/standards.rs).
    spec/interoperability/index.md)
      rust=true
      service=true
      l_service=true
      l_docs=true ;;
    # Written from the service's code and compared with it by tests/conformance_page.rs (VC-3).
    spec/conformance.md)
      rust=true
      service=true
      l_service=true
      l_docs=true ;;
    # Read by the service's census of the data rules (tests/data_rules_census.rs, DX-4).
    spec/data-quality/rules.csv)
      rust=true
      l_service=true
      l_docs=true ;;
    # Read by the service's alert census (tests/alert_rules.rs: every alert has a runbook section) and docs-alert-rules.
    operations/monitoring/*)
      rust=true
      l_service=true
      l_docs=true
      l_script_docs=true ;;
    # Read by the character-set tests of the service and of patient administration (FH-13).
    operations/hl7/character-sets.csv)
      rust=true
      l_service=true
      l_pas=true
      l_docs=true ;;
    # Read by the service's licence census (tests/licence_files.rs).
    LICENSE.md | LICENSES/*)
      rust=true
      service=true
      l_service=true
      l_docs=true ;;
    # Read by the service's documentation census and the UI's security.txt test.
    SECURITY.md)
      rust=true
      service=true
      ui=true
      l_service=true
      l_ui=true
      l_docs=true ;;
    # Read by the UI's security.txt test (its review date).
    docs/security/policy.md)
      ui=true
      l_ui=true
      l_docs=true ;;
    # Read by the UI's tests.
    governance/production-readiness.md | governance/translation-review.md | operations/keycloak/*)
      ui=true
      l_ui=true
      l_docs=true ;;
    # Read by the UI's tests (adjustments.test.ts, decision-ability.test.ts, summary.test.ts, and the problem, relative-history
    # and API-schema tests).
    electronic-health-record-service-with-rust/electronic-health-record-domain/src/adjustments.rs | \
    electronic-health-record-service-with-rust/electronic-health-record-domain/src/decision_ability.rs | \
    electronic-health-record-service-with-rust/electronic-health-record-domain/src/problem.rs | \
    electronic-health-record-service-with-rust/electronic-health-record-domain/src/relative_history.rs | \
    electronic-health-record-service-with-rust/openapi.json | \
    electronic-health-record-service-with-rust/src/routes.rs)
      rust=true
      service=true
      ui=true
      l_service=true
      l_ui=true ;;
    # The matcher's library, which the service and its container image build by path since 2026-12-25 (MB-1): a change
    # reaches registration, the feeds and FHIR, so everything of the service runs.
    electronic-health-record-matcher-with-rust/src/* | electronic-health-record-matcher-with-rust/Cargo.toml)
      rust=true
      service=true
      l_matcher=true
      l_service=true ;;
    # The rest of the matcher (LC-22), its tests, fuzz targets and documents: matcher + API unit/census tests
    # (risk_field_census, grief_census, crate_pages, doc_census, advisory_expiry, licence_files) + msrv + deny + coverage,
    # skipping api-db, fhir-validator and the 15-minute container image build.
    electronic-health-record-matcher-with-rust/*.md | electronic-health-record-matcher-with-rust/*/*.md)
      rust=true
      l_matcher=true
      l_docs=true ;;
    electronic-health-record-matcher-with-rust/*)
      rust=true
      l_matcher=true ;;
    # Read by the clinician UI's audit-ignore expiry test (DEP-2) and docs-publish-age-waivers.
    modules/revenue-cycle-management-service/revenue-cycle-management-ui-with-svelte/pnpm-workspace.yaml)
      rust=true
      ui=true
      l_rcm=true
      l_ui=true
      l_docs=true ;;
    modules/clinical-decision-support/clinical-decision-support-ui-with-svelte/pnpm-workspace.yaml)
      rust=true
      ui=true
      l_cds=true
      l_ui=true
      l_docs=true ;;
    modules/patient-administration-system/patient-administration-system-ui-with-svelte/pnpm-workspace.yaml)
      rust=true
      ui=true
      l_pas=true
      l_ui=true
      l_docs=true ;;
    modules/intensive-care-unit/intensive-care-unit-ui-with-svelte/pnpm-workspace.yaml)
      rust=true
      ui=true
      l_icu=true
      l_ui=true
      l_docs=true ;;
    modules/care-pathway/care-pathway-ui-with-svelte/pnpm-workspace.yaml)
      rust=true
      ui=true
      l_cpw=true
      l_ui=true
      l_docs=true ;;
    # Revenue cycle management: a library, its service and its UI, which the record does not use. `rust` runs their jobs
    # and the service's censuses (crate_pages, licence_files, advisory_expiry, crypto_inventory).
    modules/revenue-cycle-management-service/*.md)
      rust=true
      l_rcm=true
      l_docs=true ;;
    modules/revenue-cycle-management-service/*)
      rust=true
      l_rcm=true ;;
    # Clinical decision support: two libraries, a service and a UI, which the record does not use. Its documents are
    # checked in the docs job (cds-docs); everything else in it sets `rust`, for its jobs and the service's censuses.
    modules/clinical-decision-support/*.md)
      l_cds=true
      l_docs=true ;;
    modules/clinical-decision-support/*)
      rust=true
      l_cds=true ;;
    # Patient administration: a Cargo workspace (service, domain, HL7 v2 codec, migrations, load harness, ops dashboard),
    # a UI and two mobile apps, which the record does not use. Its documents are read by the docs job and the link
    # check; everything else in it sets `rust`, for its jobs and the service's censuses. Its mobile apps have gates of
    # their own in the mobile jobs (EH-30).
    modules/patient-administration-system/*.md)
      l_pas=true
      l_docs=true ;;
    # Read by both apps' tests: the web app's message catalogues, and the iOS strings by the Android app's.
    modules/patient-administration-system/patient-administration-system-ui-with-svelte/src/lib/messages/* | \
    modules/patient-administration-system/patient-administration-system-mobile-app-with-swift/Sources/PASMobileCore/Resources/*)
      rust=true
      swift=true
      kotlin=true
      l_pas=true
      l_swift=true
      l_kotlin=true ;;
    modules/patient-administration-system/patient-administration-system-mobile-app-with-swift/*)
      rust=true
      swift=true
      l_pas=true
      l_swift=true ;;
    modules/patient-administration-system/patient-administration-system-mobile-app-with-kotlin/*)
      rust=true
      kotlin=true
      l_pas=true
      l_kotlin=true ;;
    modules/patient-administration-system/*)
      rust=true
      l_pas=true ;;
    # Intensive care unit: a pure Rust library and its documents, which the record does not use. Its documents are read by
    # the docs job and the link check; everything else in it sets `rust`, for its job and the service's censuses.
    modules/intensive-care-unit/*.md)
      l_icu=true
      l_docs=true ;;
    modules/intensive-care-unit/*)
      rust=true
      l_icu=true ;;
    # Forty-six small modules of pure rules (laboratory, pharmacy, emergency department, operating theatre, maternity and neonatal,
    # paediatrics, task management, patient flow, vaccinations, nutrition, oncology, histology, pathology, gerontology, psychology, radiology, neurology, virology, haematology, gynaecology, urology, nephrology, physiology, kinesiology, immunology, dermatology, ophthalmology, gastroenterology, cardiology, endocrinology, otolaryngology, neonatology, rheumatology, anaesthetics, obstetrics, geriatrics, physical therapy, hormone therapy, occupational therapy, speech therapy, respiratory therapy, cognitive behaviour therapy, chemotherapy, radiotherapy, immunotherapy, acupuncture), of which the record uses only the ones named below. As for the intensive care unit: documents to the docs job, the rest to `rust`.
    # The record's service uses the vaccinations and nutrition crates by path (RC-5, EM-3), so their code runs the service's jobs as well.
    modules/laboratory/*.md | \
    modules/pharmacy/*.md | \
    modules/emergency-department/*.md | \
    modules/operating-theatre/*.md | \
    modules/maternity-neonatal/*.md | \
    modules/paediatrics/*.md | \
    modules/task-management/*.md | \
    modules/patient-flow/*.md | \
    modules/vaccinations/*.md | \
    modules/nutrition/*.md | \
    modules/oncology/*.md | \
    modules/histology/*.md | \
    modules/pathology/*.md | \
    modules/gerontology/*.md | \
    modules/psychology/*.md | \
    modules/radiology/*.md | \
    modules/neurology/*.md | \
    modules/virology/*.md | \
    modules/haematology/*.md | \
    modules/gynaecology/*.md | \
    modules/nephrology/*.md | \
    modules/physiology/*.md | \
    modules/kinesiology/*.md | \
    modules/immunology/*.md | \
    modules/dermatology/*.md | \
    modules/ophthalmology/*.md | \
    modules/gastroenterology/*.md | \
    modules/cardiology/*.md | \
    modules/endocrinology/*.md | \
    modules/otolaryngology/*.md | \
    modules/neonatology/*.md | \
    modules/rheumatology/*.md | \
    modules/anaesthetics/*.md | \
    modules/obstetrics/*.md | \
    modules/geriatrics/*.md | \
    modules/physical-therapy/*.md | \
    modules/hormone-therapy/*.md | \
    modules/occupational-therapy/*.md | \
    modules/speech-therapy/*.md | \
    modules/respiratory-therapy/*.md | \
    modules/cognitive-behaviour-therapy/*.md | \
    modules/chemotherapy/*.md | \
    modules/radiotherapy/*.md | \
    modules/immunotherapy/*.md | \
    modules/acupuncture/*.md | \
    modules/urology/*.md)
      l_mods=true
      l_docs=true ;;
    modules/vaccinations/* | \
    modules/nutrition/*)
      rust=true
      service=true
      l_service=true
      l_mods=true ;;
    modules/decimal_difference.rs | \
    modules/laboratory/* | \
    modules/pharmacy/* | \
    modules/emergency-department/* | \
    modules/operating-theatre/* | \
    modules/maternity-neonatal/* | \
    modules/paediatrics/* | \
    modules/task-management/* | \
    modules/patient-flow/* | \
    modules/oncology/* | \
    modules/histology/* | \
    modules/pathology/* | \
    modules/gerontology/* | \
    modules/psychology/* | \
    modules/radiology/* | \
    modules/neurology/* | \
    modules/virology/* | \
    modules/haematology/* | \
    modules/gynaecology/* | \
    modules/nephrology/* | \
    modules/physiology/* | \
    modules/kinesiology/* | \
    modules/immunology/* | \
    modules/dermatology/* | \
    modules/ophthalmology/* | \
    modules/gastroenterology/* | \
    modules/cardiology/* | \
    modules/endocrinology/* | \
    modules/otolaryngology/* | \
    modules/neonatology/* | \
    modules/rheumatology/* | \
    modules/anaesthetics/* | \
    modules/obstetrics/* | \
    modules/geriatrics/* | \
    modules/physical-therapy/* | \
    modules/hormone-therapy/* | \
    modules/occupational-therapy/* | \
    modules/speech-therapy/* | \
    modules/respiratory-therapy/* | \
    modules/cognitive-behaviour-therapy/* | \
    modules/chemotherapy/* | \
    modules/radiotherapy/* | \
    modules/immunotherapy/* | \
    modules/acupuncture/* | \
    modules/urology/*)
      rust=true
      l_mods=true ;;
    # Care pathway: a registry of clinical pathways, with its own matcher, service, UI and three vendored libraries, which the record does
    # not use. Documents go to the docs job; the rest sets `rust`, for its jobs and the service's censuses.
    modules/care-pathway/*.md | \
    modules/care-pathway/spec/* | \
    modules/care-pathway/agents/*)
      l_cpw=true
      l_docs=true ;;
    modules/care-pathway/*)
      rust=true
      l_cpw=true ;;
    # Read by the matcher's tests (tests/main/tutorial.rs holds the first tutorial's files to what the page says).
    docs/tutorials/01-match-two-records/*)
      rust=true
      l_matcher=true
      l_docs=true
      l_script_docs=true ;;
    electronic-health-record-service-with-rust/*.md | electronic-health-record-service-with-rust/*/*.md)
      rust=true
      service=true
      l_service=true
      l_docs=true ;;
    electronic-health-record-service-with-rust/*)
      rust=true
      service=true
      l_service=true ;;
    # The service's census tests read the UI's source (risk_field_census, grief_census) and pnpm-lock.yaml
    # (crypto_inventory, PQ-1), so CI runs api + ui + container (skipping api-db and fhir-validator); locally run ui
    # and defer the Rust censuses to CI.
    electronic-health-record-ui-with-svelte/pnpm-lock.yaml | \
    electronic-health-record-ui-with-svelte/src/*)
      ui=true
      rust=true
      l_ui=true ;;
    electronic-health-record-ui-with-svelte/*.md | electronic-health-record-ui-with-svelte/*/*.md)
      ui=true
      l_ui=true
      l_docs=true ;;
    electronic-health-record-ui-with-svelte/*)
      ui=true
      l_ui=true ;;
    # The mobile apps (spec/mobile-apps): each app's own files and gates; the pinned Lily checkout is both apps'.
    electronic-health-record-mobile-app-with-swift/*.md | electronic-health-record-mobile-app-with-swift/*/*.md)
      swift=true
      l_swift=true
      l_docs=true ;;
    electronic-health-record-mobile-app-with-swift/*)
      swift=true
      l_swift=true ;;
    scripts/gates/mobile-swift-*)
      swift=true
      l_swift=true
      l_docs=true
      l_script_docs=true ;;
    electronic-health-record-mobile-app-with-kotlin/*.md | electronic-health-record-mobile-app-with-kotlin/*/*.md)
      kotlin=true
      l_kotlin=true
      l_docs=true ;;
    electronic-health-record-mobile-app-with-kotlin/*)
      kotlin=true
      l_kotlin=true ;;
    scripts/gates/mobile-kotlin-*)
      kotlin=true
      l_kotlin=true
      l_docs=true
      l_script_docs=true ;;
    scripts/fetch-lily.sh | scripts/check-mobile-coverage.py)
      swift=true
      kotlin=true
      l_swift=true
      l_kotlin=true
      l_docs=true
      l_script_docs=true ;;
    # Read by the UI's, the iOS app's and the Android app's tests: the three banners are held to one set of cases (CQ-65).
    spec/mobile-apps/fixtures/*)
      ui=true
      swift=true
      kotlin=true
      l_ui=true
      l_swift=true
      l_kotlin=true
      l_docs=true ;;
    docs/tutorials/*)
      l_docs=true
      l_script_docs=true ;;
    # Documents that no build or test reads: the docs job checks them.
    *.md | spec/* | agents/* | docs/* | locales/* | governance/* | llms.txt | llms.json | CITATION.cff | CODEOWNERS)
      l_docs=true ;;
    *)
      rust=true
      service=true
      ui=true
      swift=true
      kotlin=true
      l_matcher=true
      l_rcm=true
      l_cds=true
      l_pas=true
      l_icu=true
      l_mods=true
      l_cpw=true
      l_service=true
      l_ui=true
      l_swift=true
      l_kotlin=true
      l_docs=true
      l_script_docs=true ;;
  esac
done

case "$mode" in
  ci)
    echo "rust=$rust"
    echo "service=$service"
    echo "ui=$ui"
    echo "swift=$swift"
    echo "kotlin=$kotlin"
    ;;
  local)
    out=""
    [ "$l_matcher" = true ] && out="$out matcher"
    [ "$l_rcm" = true ] && out="$out rcm"
    [ "$l_cds" = true ] && out="$out cds"
    [ "$l_pas" = true ] && out="$out pas"
    [ "$l_icu" = true ] && out="$out icu"
    [ "$l_mods" = true ] && out="$out mods"
    [ "$l_cpw" = true ] && out="$out cpw"
    [ "$l_service" = true ] && out="$out service"
    [ "$l_ui" = true ] && out="$out ui"
    [ "$l_swift" = true ] && out="$out swift"
    [ "$l_kotlin" = true ] && out="$out kotlin"
    [ "$l_docs" = true ] && out="$out docs"
    printf '%s\n' "${out# }"
    ;;
  script-docs)
    echo "$l_script_docs"
    ;;
esac
