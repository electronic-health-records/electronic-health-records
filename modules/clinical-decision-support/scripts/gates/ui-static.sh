#!/bin/sh
# Gate ui-static: formatting, lints, types and unit tests of the UI. The one definition, run by scripts/ci-local.sh and .github/workflows/ci.yml.
set -eu
cd "$(dirname "$0")/../.."
cd clinical-decision-support-ui-with-svelte
pnpm run lint
pnpm run check
pnpm run check:tests
pnpm test --coverage
