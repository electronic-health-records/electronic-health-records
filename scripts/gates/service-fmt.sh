#!/bin/sh
# Gate service-fmt (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
set -eu
cd "$(dirname "$0")/../../electronic-health-record-service-with-rust"
cargo fmt --all --check
