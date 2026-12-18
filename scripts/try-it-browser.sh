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
EHR_E2E_UI_URL="http://127.0.0.1:${EHR_TRY_UI_PORT:-4310}" \
  EHR_E2E_API_URL="http://127.0.0.1:${EHR_TRY_API_PORT:-1241}" \
  EHR_E2E_PASSWORD="$DEV_USER_PASSWORD" \
  EHR_E2E_USERNAME=dev.clinician \
  EHR_E2E_ADMIN_USERNAME=dev.admin \
  EHR_E2E_NOROLE_USERNAME=dev.norole \
  EHR_E2E_PATIENT_USERNAME=dev.patient \
  EHR_E2E_AUDITOR_USERNAME=dev.auditor \
  EHR_E2E_MLLP_PORT="${mllp##*:}" \
  pnpm exec playwright test -c playwright.keycloak.config.ts "$@"
