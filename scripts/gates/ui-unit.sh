#!/bin/sh
# Gate ui-unit (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
set -eu
cd "$(dirname "$0")/../../electronic-health-record-ui-with-svelte"
# With coverage, as the other UI gates have it, so that a fall under the floor stops a push and not only CI.
pnpm exec vitest run --coverage "$@"
