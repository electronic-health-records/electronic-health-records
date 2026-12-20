#!/bin/sh
# Gate cds-rust-clippy (LC-3): run by .github/workflows/ci.yml and scripts/ci-local.sh. Its one definition is the module's script.
set -eu
cd "$(dirname "$0")/../../modules/clinical-decision-support"
exec sh scripts/gates/rust-clippy.sh
