#!/bin/sh
# Gate ui-session-redis (OS-8, AD-13): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
#
# The clinician UI's shared sessions on a real Redis: tests/unit/session-redis-live.test.ts, which the ordinary unit
# run leaves out because it has no Redis. A throwaway container with a password made for this run, removed on exit.
# Needs podman. EHR_UI_REDIS_PORT sets the loopback port (default 6393).
set -eu
cd "$(dirname "$0")/../.."
root="$(pwd)"
export EHR_REDIS_NAME="ehr-ui-session-redis-$$"
export EHR_REDIS_PORT="${EHR_UI_REDIS_PORT:-6393}"
EHR_REDIS_PASSWORD="$(od -An -N16 -tx1 /dev/urandom | tr -d ' \n')"
export EHR_REDIS_PASSWORD
clean_up() {
  podman rm -f "$EHR_REDIS_NAME" >/dev/null 2>&1 || true
}
trap clean_up EXIT
trap 'clean_up; exit 130' INT TERM
sh scripts/podman-redis.sh up
EHR_TEST_REDIS_URL="$(sh scripts/podman-redis.sh url)"
export EHR_TEST_REDIS_URL
cd "$root/electronic-health-record-ui-with-svelte"
pnpm exec vitest run session-redis-live
