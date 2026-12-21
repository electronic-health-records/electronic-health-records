#!/bin/sh
# Gate cpw-ui-lint: run by .github/workflows/ci.yml and scripts/ci-local.sh. Care pathway UI: formatting.
set -eu
cd "$(dirname "$0")/../../modules/care-pathway"
cd care-pathway-ui-with-svelte
pnpm exec svelte-kit sync
pnpm run lint
