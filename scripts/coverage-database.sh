#!/bin/sh
# Lines run by a service's unit tests and its database tests together (AD-43). A measurement and not a gate: it has no
# floor until a few nights have said what the figure is. The nightly CI job `coverage-db` runs it for each service.
#
#   sh scripts/coverage-database.sh service|pas|cpw [names of database tests to run instead of all]
#
# It builds with coverage into a target directory of its own, runs the unit tests, then the service's own database gate as
# it is, and reports on both. `service` needs DB_URL, as its gate does; the other two start a PostgreSQL in Podman.
# With Homebrew's Rust, set LLVM_COV and LLVM_PROFDATA (scripts/gates/coverage-modules.sh says how).
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
case "${1:-}" in
  service) dir=electronic-health-record-service-with-rust gate=service-database ;;
  pas) dir=modules/patient-administration-system gate=pas-database ;;
  cpw) dir=modules/care-pathway/care-pathway-service-with-rust gate=cpw-database ;;
  *) echo "usage: sh scripts/coverage-database.sh service|pas|cpw [test name...]" >&2; exit 64 ;;
esac
shift
cd "$root/$dir"
export CARGO_TARGET_DIR="$root/$dir/target/coverage-database" CARGO_PROFILE_DEV_DEBUG=0
environment="$(cargo llvm-cov show-env --sh)"
eval "$environment"
cargo llvm-cov clean --workspace
cargo test --workspace --lib --locked
# A database test that fails fails this too, but the report is still made.
status=0
sh "$root/scripts/gates/$gate.sh" "$@" || status=$?
cargo llvm-cov report --ignore-filename-regex '(\.cargo/registry|/tests/|/benches/)' --lcov --output-path "$CARGO_TARGET_DIR/lcov.info"
awk -F: -v what="$dir" '/^LF:/ { t += $2 } /^LH:/ { h += $2 } END { if (!t) exit 1; printf "coverage-database: %s: %d of %d lines, %.2f percent\n", what, h, t, 100 * h / t }' \
  "$CARGO_TARGET_DIR/lcov.info"
exit "$status"
