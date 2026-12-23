#!/bin/sh
# Runs every fuzz target of one crate for a while (AD-40). CI's nightly `fuzz` job runs it for each fuzz crate.
#
#   sh scripts/fuzz.sh <crate directory, the parent of fuzz/> [seconds for each target, default 60]
#
# Needs cargo-fuzz and a nightly toolchain: EHR_FUZZ_TOOLCHAIN (default nightly). Built optimised, with the address
# sanitizer, debug assertions and overflow checks. EHR_FUZZ_BUILD=--dev builds without optimising, for a crate whose
# server would need more memory than a hosted runner has (QUAL-51 in the patient administration module).
# Every target runs, also after one has crashed; the input that crashed it is in fuzz/artifacts/<target>/.
set -eu
[ $# -ge 1 ] || { echo "usage: sh scripts/fuzz.sh <crate directory> [seconds]" >&2; exit 64; }
seconds="${2:-60}"
toolchain="${EHR_FUZZ_TOOLCHAIN:-nightly}"
build="${EHR_FUZZ_BUILD:--O}"
cd "$(dirname "$0")/../$1"
# The toolchain's own programs first on PATH: `cargo +nightly` works only where `cargo` is rustup's, and cargo-fuzz calls
# whichever `cargo` and `rustc` it finds.
bin="$(dirname "$(rustup which --toolchain "$toolchain" cargo)")"
export PATH="$bin:$PATH" RUSTUP_TOOLCHAIN="$toolchain"
unset RUSTC
# cargo-fuzz's ready-made Linux program is a musl one and would build for musl, where the sanitizer does not work.
host="$(rustc -vV | sed -n 's/^host: //p')"
targets="$(cargo fuzz list)"
[ -n "$targets" ] || { echo "fuzz: $1 lists no target" >&2; exit 1; }
cargo fuzz build --target "$host" "$build" -a
failed=""
for target in $targets; do
  echo "=== $1: $target, $seconds s"
  # New inputs go to the first directory; the seeds are only read.
  mkdir -p "fuzz/corpus/$target"
  set -- "$1" "fuzz/corpus/$target"
  [ ! -d "fuzz/seeds/$target" ] || set -- "$@" "fuzz/seeds/$target"
  crate="$1"
  shift
  cargo fuzz run --target "$host" "$build" -a "$target" "$@" -- "-max_total_time=$seconds" -max_len=8192 ||
    failed="$failed $target"
  set -- "$crate"
done
[ -z "$failed" ] || { echo "fuzz: $1 crashed in:$failed" >&2; exit 1; }
echo "fuzz ok: $1"
