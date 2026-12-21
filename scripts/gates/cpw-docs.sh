#!/bin/sh
# Gate cpw-docs: run by .github/workflows/ci.yml and scripts/ci-local.sh. Care pathway: the hazard log, its shape, and that every test it names exists.
set -eu
cd "$(dirname "$0")/../../modules/care-pathway"
python3 scripts/check-hazard-log.py .
