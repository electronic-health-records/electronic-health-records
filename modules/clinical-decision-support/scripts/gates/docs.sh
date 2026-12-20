#!/bin/sh
# Gate docs: links, the hazard log and the generated status. The one definition, run by scripts/ci-local.sh and .github/workflows/ci.yml.
set -eu
cd "$(dirname "$0")/../.."
python3 scripts/check-links.py .
python3 scripts/check-hazard-log.py .
python3 scripts/generate-status.py --check
