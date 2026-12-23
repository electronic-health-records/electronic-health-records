#!/bin/sh
# Gate icu-ui-unit (ICU-15): run by .github/workflows/ci.yml and scripts/ci-local.sh. The UI: unit tests.
set -eu
cd "$(dirname "$0")/../../modules/intensive-care-unit"
cd intensive-care-unit-ui-with-svelte
pnpm test --coverage
