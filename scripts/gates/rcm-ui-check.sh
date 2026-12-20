#!/bin/sh
# Gate rcm-ui-check (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
set -eu
cd "$(dirname "$0")/../../modules/revenue-cycle-management-service/revenue-cycle-management-ui-with-svelte"
pnpm run check
pnpm run check:tests
