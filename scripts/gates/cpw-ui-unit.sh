#!/bin/sh
# Gate cpw-ui-unit: run by .github/workflows/ci.yml and scripts/ci-local.sh. Care pathway UI: unit tests.
set -eu
cd "$(dirname "$0")/../../modules/care-pathway"
cd care-pathway-ui-with-svelte
pnpm test --coverage
