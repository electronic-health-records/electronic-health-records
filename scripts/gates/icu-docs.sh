#!/bin/sh
# Gate icu-docs (ICU-15): run by .github/workflows/ci.yml and scripts/ci-local.sh. The hazard log: its shape, and that every test it names exists.
set -eu
cd "$(dirname "$0")/../../modules/intensive-care-unit"
python3 scripts/check-hazard-log.py .
