#!/bin/sh
# Gate container-scan (PD-4): scan the API and UI container images built by container-api / container-ui.
# Optional argument: api | ui | all (default: all).
set -eu
root="$(cd "$(dirname "$0")/../.." && pwd)"
which="${1:-all}"
case "$which" in
  api)
    sh "$root/scripts/scan-container-image.sh" "${EHR_CONTAINER_API_IMAGE:-ehr-api:local}" electronic-health-record-service
    ;;
  ui)
    sh "$root/scripts/scan-container-image.sh" "${EHR_CONTAINER_UI_IMAGE:-ehr-ui:local}" electronic-health-record-ui
    ;;
  all)
    sh "$root/scripts/scan-container-image.sh" "${EHR_CONTAINER_API_IMAGE:-ehr-api:local}" electronic-health-record-service
    sh "$root/scripts/scan-container-image.sh" "${EHR_CONTAINER_UI_IMAGE:-ehr-ui:local}" electronic-health-record-ui
    ;;
  *)
    echo "usage: container-scan.sh [api|ui|all]" >&2
    exit 64
    ;;
esac
