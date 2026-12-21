#!/bin/sh
# Gate pas-ui-lint (AC-15, AC-16): run by .github/workflows/ci.yml and scripts/ci-local.sh. It runs in the module, with the module's own toolchain files.
set -eu
cd "$(dirname "$0")/../../modules/patient-administration-service"
cd patient-administration-system-ui-with-svelte
# The tsconfig extends one that `svelte-kit sync` writes; a fresh checkout has not run it.
pnpm exec svelte-kit sync
pnpm run lint
