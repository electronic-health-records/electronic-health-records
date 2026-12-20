#!/bin/sh
# Gate ui-browser: the pages against the real service, with axe. The one definition, run by scripts/ci-local.sh and .github/workflows/ci.yml.
set -eu
cd "$(dirname "$0")/../.."
cd clinical-decision-support-ui-with-svelte
CI=true pnpm run test:e2e
