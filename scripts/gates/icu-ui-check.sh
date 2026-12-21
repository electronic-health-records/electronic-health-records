#!/bin/sh
# Gate icu-ui-check (ICU-15): run by .github/workflows/ci.yml and scripts/ci-local.sh. The UI: types, in the source and in the tests.
set -eu
cd "$(dirname "$0")/../../modules/intensive-care-unit"
cd intensive-care-unit-ui-with-svelte
pnpm run check
pnpm run check:tests
