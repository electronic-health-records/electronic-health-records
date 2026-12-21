#!/bin/sh
# Gate cpw-ui-check: run by .github/workflows/ci.yml and scripts/ci-local.sh. Care pathway UI: types.
set -eu
cd "$(dirname "$0")/../../modules/care-pathway"
cd care-pathway-ui-with-svelte
pnpm run check
