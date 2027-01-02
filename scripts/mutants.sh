#!/bin/sh
# Mutation testing (CQ-30): run cargo-mutants on one crate's examined files (its .cargo/mutants.toml), or only on the
# lines a branch changed.
#
#   sh scripts/mutants.sh matcher|service [--in-diff <base>] [-j N]
#   sh scripts/mutants.sh domain [--in-diff <base>] [-j N]    every file of the domain crate, with its own tests only
#   sh scripts/mutants.sh modules [<crate directory under modules/> ...]    the small rule libraries, all when none is named
#
# Not a CI gate: a full run takes hours on the service (PR-8 declined a scheduled run). Run it by hand before a
# release and after changing an examined file; `--in-diff main` tests only the mutants on lines changed since main,
# which is minutes. Each missed mutant is killed by a new test or listed, with its reason, in
# docs/maintainability/mutation-testing.md. Output goes to mutants.out/ in the crate (git-ignored). The small libraries
# take about eleven minutes together.
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"

small_libraries() {
  command -v cargo-mutants >/dev/null 2>&1 || { echo "mutants: cargo install cargo-mutants" >&2; exit 69; }
  command -v cargo-nextest >/dev/null 2>&1 || { echo "mutants: cargo install --locked cargo-nextest" >&2; exit 69; }
  # Every copy of a crate builds in a place of its own: a shared one lets a mutant meet another's build.
  unset CARGO_TARGET_DIR
  cd "$root/modules"
  # Not the services. Of the two modules copied from other repositories, only the care pathway matcher: patient
  # administration takes most of an hour (docs/maintainability/mutation-testing.md has its command).
  if [ $# -eq 0 ]; then
    for crate in */*-with-rust; do
      case "$crate" in
        care-pathway/* | patient-administration-system/* | *-service-with-rust) ;;
        *) set -- "$@" "$crate" ;;
      esac
    done
    set -- "$@" revenue-cycle-management-service/revenue-cycle-management care-pathway/care-pathway-matcher-with-rust
  fi
  copy="$(mktemp -d)"
  trap 'rm -rf "$copy"' EXIT
  trap 'exit 130' INT TERM
  missed=0
  for crate in "$@"; do
    crate="${crate#modules/}"
    [ -f "$crate/Cargo.toml" ] || { echo "mutants: no crate at modules/$crate" >&2; exit 64; }
    echo "== $crate"
    code=0
    case "$crate" in
      # Its tests read a file beside the crate, which cargo-mutants would leave behind: the whole module is copied.
      clinical-decision-support/*engine*)
        (cd clinical-decision-support && tar -cf - --exclude target --exclude node_modules --exclude mutants.out .) | (cd "$copy" && tar -xf -)
        cargo mutants --test-tool nextest --in-place --timeout 60 -d "$copy/${crate#*/}" -o "$crate" || code=$?
        ;;
      *) cargo mutants --test-tool nextest -j 4 --timeout 60 -d "$crate" || code=$? ;;
    esac
    # 2: a mutant was missed; 3: one ran out of time, which the tests did notice. Anything else is a failure to run.
    case "$code" in
      0 | 3) ;;
      2) missed=1 ;;
      *) exit "$code" ;;
    esac
  done
  [ "$missed" -eq 0 ] || echo "mutants: some were missed (mutants.out/missed.txt in each crate); docs/maintainability/mutation-testing.md lists the known ones"
}

only=""
case "${1:-}" in
  modules) shift; small_libraries "$@"; exit 0 ;;
  matcher) crate="$root/electronic-health-record-matcher-with-rust" ;;
  service) crate="$root/electronic-health-record-service-with-rust" ;;
  domain) crate="$root/electronic-health-record-service-with-rust"; only=electronic-health-record-domain ;;
  *) echo "usage: sh scripts/mutants.sh matcher|service|domain [--in-diff <base>] [-j N], or modules [<crate> ...]" >&2; exit 64 ;;
esac
shift
jobs=4
diff=""
while [ $# -gt 0 ]; do
  case "$1" in
    --in-diff) diff="$2"; shift 2 ;;
    -j) jobs="$2"; shift 2 ;;
    *) echo "mutants: unknown argument $1" >&2; exit 64 ;;
  esac
done
command -v cargo-mutants >/dev/null 2>&1 || { echo "mutants: cargo install cargo-mutants" >&2; exit 69; }
command -v cargo-nextest >/dev/null 2>&1 || { echo "mutants: cargo install --locked cargo-nextest" >&2; exit 69; }
cd "$crate"
# Every copy of the crate builds in a place of its own: a shared one lets a mutant meet another's build.
unset CARGO_TARGET_DIR
# Line tables only: each job builds its own copy of the crate, and full debug info is most of the disk it takes.
export CARGO_PROFILE_DEV_DEBUG=line-tables-only
# cargo-mutants builds a copy of the crate under $TMPDIR, where the service's path dependencies on its neighbours (the
# matcher and two modules) are not: a scratch $TMPDIR holds a link to each of the crate's neighbours.
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
trap 'exit 130' INT TERM
for entry in "$root"/*; do
  [ "$entry" = "$crate" ] || ln -s "$entry" "$scratch/"
done
export TMPDIR="$scratch"
if [ -n "$only" ]; then
  # Not the service's mutants.toml: it names the files with hazards, and runs library tests only.
  set -- --no-config --test-tool nextest -p "$only" --timeout 60
else
  # --workspace: the service's examined files include the domain crate's (electronic-health-record-domain).
  set -- --workspace
fi
if [ -n "$diff" ]; then
  patch="$scratch/changed.patch"
  # --relative: cargo-mutants matches paths from the crate, and finds nothing in paths from the repository's root.
  git diff --relative "$diff" -- . >"$patch"
  set -- "$@" --in-diff "$patch"
fi
cargo mutants -j "$jobs" "$@"
