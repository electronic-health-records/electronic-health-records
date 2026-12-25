#!/bin/sh
# Gate example-deployment (UR-7): the one definition, run nightly by .github/workflows/ci.yml and by
# scripts/ci-local.sh --full. Builds both images, starts the example deployment (operations/example-deployment) with a
# state directory, a project name and a port of its own, tries every claim its README makes (check.py), and deletes it.
# Needs Podman with a compose provider, openssl and python3. EHR_EXAMPLE_API_IMAGE and EHR_EXAMPLE_UI_IMAGE skip a build.
set -eu
root="$(cd "$(dirname "$0")/../.." && pwd)"
example="$root/operations/example-deployment/example.sh"
work=$(mktemp -d)
export EHR_EXAMPLE_STATE="$work/state" EHR_EXAMPLE_NAME="ehr-example-gate" EHR_EXAMPLE_PORT="${EHR_EXAMPLE_PORT:-8543}"
export EHR_EXAMPLE_APP_NET="${EHR_EXAMPLE_APP_NET:-10.89.242}"
finish() {
  code=$?
  trap - EXIT INT TERM
  if [ -f "$EHR_EXAMPLE_STATE/settings" ]; then
    [ "$code" -eq 0 ] || sh "$example" logs --tail 40 || true
    sh "$example" destroy || echo "gate example-deployment: the example did not come down cleanly" >&2
  fi
  rm -rf "$work"
  exit "$code"
}
trap finish EXIT INT TERM
sh "$example" up
sh "$example" check
# A second start keeps the data and the secrets: what was made is used again, and the claims still hold.
sh "$example" down
sh "$example" up
sh "$example" check
