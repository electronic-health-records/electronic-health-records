#!/bin/sh
# Gate cds-docs (LC-3): run by .github/workflows/ci.yml and scripts/ci-local.sh. Its one definition is the module's script.
set -eu
cd "$(dirname "$0")/../../modules/clinical-decision-support"
# The module has a toolchain pin of its own, for use alone; it must not drift from the repository's.
pin() { sed -n 's/^channel *= *"\(.*\)"/\1/p' "$1"; }
[ "$(pin rust-toolchain.toml)" = "$(pin ../../rust-toolchain.toml)" ] || {
  echo "cds-docs: rust-toolchain.toml here and at the repository root name different versions" >&2
  exit 1
}
exec sh scripts/gates/docs.sh
