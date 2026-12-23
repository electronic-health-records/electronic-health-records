#!/bin/sh
# Gate docs-crypto-providers (SE-12): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
# No manifest chooses ring for TLS, which would drop the post-quantum hybrid without an error.
set -eu
cd "$(dirname "$0")/../.."
python3 scripts/check-crypto-providers.py
