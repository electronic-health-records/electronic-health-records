#!/bin/sh
# Gate cpw-ui-browser (CP-7): run by .github/workflows/ci.yml and scripts/ci-local.sh. The care pathway UI pages in a browser, with the backend stubbed per test. Needs a browser and a free port (PW_PORT, default 4173).
set -eu
cd "$(dirname "$0")/../../modules/care-pathway"
cd care-pathway-ui-with-svelte
CI=true pnpm run test:e2e
