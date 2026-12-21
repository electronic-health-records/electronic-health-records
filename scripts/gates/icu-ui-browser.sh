#!/bin/sh
# Gate icu-ui-browser (ICU-15): run by .github/workflows/ci.yml and scripts/ci-local.sh. The UI pages against the real service, with axe. Needs Rust, a browser and a free port (PW_PORT, default 4203).
set -eu
cd "$(dirname "$0")/../../modules/intensive-care-unit"
cd intensive-care-unit-ui-with-svelte
CI=true pnpm run test:e2e
