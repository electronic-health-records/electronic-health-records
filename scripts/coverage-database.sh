#!/bin/sh
# Lines run by a service's unit tests and its database tests together (AD-43), with a floor just under the first figures,
# measured in CI on 2026-12-23 (96.21, 94.35 and 92.86). A floor may rise; lowering one needs a written reason. The nightly
# CI job `coverage-db` runs it for each service. With names of tests it only measures.
#
#   sh scripts/coverage-database.sh service|pas|cpw [names of database tests to run instead of all]
#
# It builds with coverage into a target directory of its own, runs the unit tests, then the service's own database gate as
# it is, and reports on both. `service` needs DB_URL, as its gate does; the other two start a PostgreSQL in Podman.
# With Homebrew's Rust, set LLVM_COV and LLVM_PROFDATA (scripts/gates/coverage-modules.sh says how).
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
case "${1:-}" in
  service) dir=electronic-health-record-service-with-rust gate=service-database floor=95 ;;
  pas) dir=modules/patient-administration-system gate=pas-database floor=93 ;;
  cpw) dir=modules/care-pathway/care-pathway-service-with-rust gate=cpw-database floor=92 ;;
  *) echo "usage: sh scripts/coverage-database.sh service|pas|cpw [test name...]" >&2; exit 64 ;;
esac
shift
[ $# -eq 0 ] || floor=0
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
awk -F: -v what="$dir" -v floor="$floor" '/^LF:/ { t += $2 } /^LH:/ { h += $2 }
  END { if (!t) exit 1; printf "coverage-database: %s: %d of %d lines, %.2f percent (floor %d)\n", what, h, t, 100 * h / t, floor; exit (100 * h / t < floor) }' \
  "$CARGO_TARGET_DIR/lcov.info" || { echo "coverage-database: under the floor, or nothing was measured" >&2; [ "$status" -ne 0 ] || status=1; }
exit "$status"
