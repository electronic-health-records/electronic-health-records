#!/bin/sh
# Gate pas-crypto (AC-15, AC-16): run by .github/workflows/ci.yml and scripts/ci-local.sh. It runs in the module, with the module's own toolchain files.
set -eu
cd "$(dirname "$0")/../../modules/patient-administration-service"
python3 scripts/check-crypto-inventory.py
