#!/bin/sh
# Gate coverage-matcher (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
set -eu
cd "$(dirname "$0")/../../electronic-health-record-matcher-with-rust"
. ../scripts/rust-llvm-tools.sh
# Measured by cargo-llvm-cov (LLVM source-based coverage). The floor sits under the figure measured with it (98.98
# percent of the lines of src/, 1,164 of 1,176, on 2026-12-25; 98.54, 1,144 of 1,161, on 2026-12-23; 98.98 on 2026-11-29; 97.65 on 2026-10-30; tarpaulin gave 97.52 on 2026-11-17). A floor may rise;
# lowering one needs a written reason. cargo-llvm-cov keeps its own target directory (target/llvm-cov-target), so a
# coverage build does not throw away the ordinary one.
cargo llvm-cov --locked --lcov --output-path lcov.info --fail-under-lines 98
