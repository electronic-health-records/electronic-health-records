#!/bin/sh
# Gate docs-alert-rules (QI-53): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
# promtool checks the Prometheus alert rules and runs their unit tests on synthetic series (operations/monitoring/).
# Needs Podman. The image is pinned by digest; Dependabot does not see it here, so move the tag and the digest by hand.
set -eu
cd "$(dirname "$0")/../../operations/monitoring"
image=docker.io/prom/prometheus:v3.16.0@sha256:e04987641b57704f408e31f6373ba4138ecf27cb4a165d24aabb6c38fddd0f06
podman run --rm -v "$PWD":/rules:ro -w /rules --entrypoint /bin/promtool "$image" check rules alerts.yml
podman run --rm -v "$PWD":/rules:ro -w /rules --entrypoint /bin/promtool "$image" test rules alerts.test.yml
