#!/bin/sh
# Gate icu-ui-lint (ICU-15): run by .github/workflows/ci.yml and scripts/ci-local.sh. The UI: formatting and lints.
set -eu
cd "$(dirname "$0")/../../modules/intensive-care-unit"
cd intensive-care-unit-ui-with-svelte
pnpm exec svelte-kit sync
pnpm run lint
