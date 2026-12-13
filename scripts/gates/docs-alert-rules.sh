#!/bin/sh
# Gate docs-alert-rules (QI-53): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
# promtool checks the Prometheus alert rules and runs their unit tests on synthetic series (operations/monitoring/).
# Needs Podman. The image is pinned by its version tag, not by digest.
set -eu
cd "$(dirname "$0")/../../operations/monitoring"
image=docker.io/prom/prometheus:v3.16.0
podman run --rm -v "$PWD":/rules:ro -w /rules --entrypoint /bin/promtool "$image" check rules alerts.yml
podman run --rm -v "$PWD":/rules:ro -w /rules --entrypoint /bin/promtool "$image" test rules alerts.test.yml
