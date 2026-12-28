#!/bin/sh
# HO-20. Exercise the service's cargo-mutants configuration on a tiny crate.
# An integration target that cannot compile detects a --lib missing from the build phase.
set -eu
cd "$(dirname "$0")/.."
probe="$(mktemp -d)"
trap 'rm -rf "$probe"' EXIT
trap 'exit 130' INT TERM
mkdir "$probe/.cargo" "$probe/src" "$probe/tests"
cp .cargo/mutants.toml "$probe/.cargo/"
cd "$probe"
unset CARGO_TARGET_DIR
cat > Cargo.toml <<'TOML'
[package]
name = "mutation-targets"
version = "0.0.0"
edition = "2024"
TOML
echo 'mod links;' > src/lib.rs
cat > src/links.rs <<'RS'
pub fn enabled() -> bool { true }
#[test]
fn check_enabled() { assert!(enabled()); }
RS
echo 'compile_error!("integration target was built");' > tests/integration.rs
cargo mutants --workspace --timeout 30
grep -q 'enabled' mutants.out/caught.txt
