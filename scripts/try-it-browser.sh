#!/bin/sh
# The sign-in browser tests (tests/e2e-keycloak) against the stack scripts/try-it.sh started (NA-3): a real Keycloak,
# the real API and the synthetic sandbox. Run by the nightly CI job `try-it`, and by hand:
#
#   EHR_MLLP_BIND=127.0.0.1:2575 sh scripts/try-it.sh up
#   sh scripts/try-it-browser.sh
#   sh scripts/try-it.sh down
#
# The tests use the try-it UI (EHR_E2E_UI_URL) and start none of their own. It adds three development users to the try-it Keycloak with the try-it password: dev.norole (no role),
# dev.patient, dev.auditor, and uses dev.clinician and dev.admin as they are. The refused-message test runs only when
# the API was started with EHR_MLLP_BIND, at the port given there. NOT FOR CLINICAL USE: made-up users and patients.
#
# With no arguments the two tests of the idle limit run last, on a second UI of the same build whose limit is 124
# seconds; about 3 minutes. It takes the first free port of those that Keycloak lets sign in: 5173, 3000, 4310.
set -eu
here=$(cd "$(dirname "$0")/.." && pwd)
state=${EHR_TRY_STATE:-$here/.try-it}
[ -f "$state/env" ] || { echo "try-it-browser: no try-it stack: run 'sh scripts/try-it.sh up' first" >&2; exit 2; }
# shellcheck disable=SC1091
. "$state/env"
export POSTGRES_PASSWORD KEYCLOAK_ADMIN_PASSWORD DEV_USER_PASSWORD
cd "$here"
sh scripts/keycloak-dev-user.sh dev.norole >/dev/null
sh scripts/keycloak-dev-user.sh dev.patient patient >/dev/null
sh scripts/keycloak-dev-user.sh dev.auditor auditor >/dev/null
mllp=${EHR_MLLP_BIND:-}
cd "$here/electronic-health-record-ui-with-svelte"
api="http://127.0.0.1:${EHR_TRY_API_PORT:-1241}"
suite() { # the UI's address, then playwright's own arguments
  url=$1
  shift
  EHR_E2E_UI_URL="$url" \
    EHR_E2E_API_URL="$api" \
    EHR_E2E_PASSWORD="$DEV_USER_PASSWORD" \
    EHR_E2E_USERNAME=dev.clinician \
    EHR_E2E_ADMIN_USERNAME=dev.admin \
    EHR_E2E_NOROLE_USERNAME=dev.norole \
    EHR_E2E_PATIENT_USERNAME=dev.patient \
    EHR_E2E_AUDITOR_USERNAME=dev.auditor \
    EHR_E2E_MLLP_PORT="${mllp##*:}" \
    pnpm exec playwright test -c playwright.keycloak.config.ts "$@"
}
ui="http://127.0.0.1:${EHR_TRY_UI_PORT:-4310}"
if [ "$#" -gt 0 ]; then
  suite "$ui" "$@"
  exit 0
fi

# Asked before the first test, so that a taken port does not show only at the end. curl exits 7 when nobody listens.
idle_port=
for port in 5173 3000 4310; do
  code=0
  curl -s -o /dev/null --max-time 2 "http://127.0.0.1:$port/" 2>/dev/null || code=$?
  if [ "$code" -eq 7 ]; then
    idle_port=$port
    break
  fi
done
[ -n "$idle_port" ] || { echo "try-it-browser: the idle tests need one of the ports 5173, 3000 and 4310 free" >&2; exit 2; }

suite "$ui"

idle_url="http://127.0.0.1:$idle_port"
# Vite allows one preview a project unless told otherwise; two that only read one finished build do each other no harm.
EHR_ENVIRONMENT=local EHR_ALLOW_INSECURE_COOKIE=1 EHR_API_URL="$api" EHR_PUBLIC_URL="$idle_url" \
  EHR_OIDC_ISSUER=http://127.0.0.1:8081/realms/ehr EHR_OIDC_CLIENT_ID=ehr-web EHR_SESSION_IDLE_SECONDS=124 \
  node node_modules/vite/bin/vite.js preview --host 127.0.0.1 --port "$idle_port" --strictPort --bypass-lock >"$state/ui-idle.log" 2>&1 &
idle_ui=$!
trap 'kill "$idle_ui" 2>/dev/null || true' EXIT
trap 'exit 130' INT TERM
i=0
until curl -fsS -o /dev/null --max-time 3 "$idle_url/" 2>/dev/null; do
  i=$((i + 1))
  if [ "$i" -ge 60 ] || ! kill -0 "$idle_ui" 2>/dev/null; then
    echo "try-it-browser: the UI for the idle tests did not start on port $idle_port (see $state/ui-idle.log)" >&2
    exit 1
  fi
  sleep 1
done
EHR_E2E_IDLE_SECONDS=124 suite "$idle_url" --grep "idle"
