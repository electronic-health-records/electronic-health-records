#!/bin/sh
# Gate mods-docs: run by .github/workflows/ci.yml and scripts/ci-local.sh. The small pure-rule modules: each hazard log, its shape, and that every test it names exists.
set -eu
cd "$(dirname "$0")/../../modules"
for module in laboratory pharmacy emergency-department operating-theatre maternity-neonatal paediatrics task-management patient-flow vaccinations nutrition oncology histology pathology gerontology psychology radiology neurology virology haematology gynaecology urology nephrology physiology kinesiology immunology dermatology ophthalmology gastroenterology cardiology endocrinology otolaryngology neonatology rheumatology anaesthetics obstetrics geriatrics physical-therapy hormone-therapy occupational-therapy speech-therapy respiratory-therapy cognitive-behaviour-therapy chemotherapy radiotherapy immunotherapy acupuncture; do
  (cd "$module" && python3 scripts/check-hazard-log.py .)
done
