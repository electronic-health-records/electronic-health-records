#!/bin/sh
# Gate coverage-service (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
set -eu
cd "$(dirname "$0")/../../electronic-health-record-service-with-rust"
. ../scripts/rust-llvm-tools.sh
# Database-free tests only (the service's and the domain crate's unit tests), measured by cargo-llvm-cov (LLVM
# source-based coverage). The floor sits just under the measured figure (58.85 percent, 32,794 of 55,724 lines, on
# 2026-12-23; 55.74 on 2026-11-29; 52.24 on 2026-10-30, 53.44 on CI on 2026-11-17). A floor may rise; lowering one needs a written reason.
# History: tarpaulin was used from 2026-11-17 with a floor of 36; it leaves test code out, llvm-cov counts the unit
# tests' own lines, so the floor went back to 50, and to 58 on 2026-12-23 (AD-43).
# cargo-llvm-cov keeps its own target directory (target/llvm-cov-target), so a coverage build does not throw away the
# ordinary one.
cargo llvm-cov --locked --workspace --lib --lcov --output-path lcov.info --fail-under-lines 58
