#!/bin/sh
# Gate rcm-ui-browser (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
set -eu
cd "$(dirname "$0")/../../modules/revenue-cycle-management-service/revenue-cycle-management-ui-with-svelte"
# Builds and starts the real service beside the UI. PW_PORT chooses the UI's port; the service takes the next one.
CI=true pnpm exec playwright test
