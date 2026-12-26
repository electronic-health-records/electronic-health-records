#!/bin/sh
# Checks for scripts/check-gates.py (LC-3): the real workflow passes, and a copy with an inline gate added, a call to
# a gate script that does not exist, or a listed step removed fails.
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
fails=0
wf="$root/.github/workflows/ci.yml"

expect() { # what, 0 or 1, workflow file
  if python3 "$root/scripts/check-gates.py" "$3" >"$work/out" 2>&1; then got=0; else got=1; fi
  if [ "$got" = "$2" ]; then
    echo "ok: $1"
  else
    echo "FAIL: $1: expected exit $2, got $got: $(cat "$work/out")" >&2
    fails=$((fails + 1))
  fi
}

expect "the workflow passes" 0 "$wf"
awk '{ print } $0 == "      - run: sh scripts/gates/matcher-fmt.sh" { print "      - run: cargo test --release" }' "$wf" >"$work/inline.yml"
grep -qx '      - run: cargo test --release' "$work/inline.yml" || { echo "FAIL: could not add an inline gate" >&2; fails=$((fails + 1)); }
expect "an inline gate fails" 1 "$work/inline.yml"
sed 's|scripts/gates/matcher-fmt.sh|scripts/gates/no-such-gate.sh|' "$wf" >"$work/missing.yml"
expect "a call to a missing gate script fails" 1 "$work/missing.yml"
# AD-46: a tag or a branch in place of a commit, or a commit with no version beside it.
sed 's|actions/checkout@[0-9a-f]*|actions/checkout@v7|' "$wf" >"$work/tag.yml"
expect "an action pinned to a tag fails" 1 "$work/tag.yml"
sed 's|\(actions/checkout@[0-9a-f]*\).*|\1|' "$wf" >"$work/bare.yml"
expect "a commit with no version beside it fails" 1 "$work/bare.yml"
grep -v 'pipx install podman-compose' "$wf" >"$work/stale.yml"
expect "a listed step that is gone fails (the list stays true)" 1 "$work/stale.yml"

# A completed migration is stopped. Start the UI alone only after checking the API in the same step.
awk '
  /run: [|]/ { healthy = 0 }
  /podman exec .*electronic-health-record health$/ { healthy = 1 }
  /podman compose --profile ui up / {
    if (!healthy || $0 !~ / --no-deps /) exit 1
    found = 1
  }
  END { if (!found) exit 1 }
' "$wf" || { echo "FAIL: start the UI with --no-deps after the API health check" >&2; exit 1; }

# --- ci-ok: the workflow's own command, run on sample results. Only `success` and `skipped` pass; GitHub answered
# `abandoned` for a job no runner took (2026-12-18), and the aggregate passed it.
ci_ok_command="$(python3 - "${CI_OK_WORKFLOW:-$(dirname "$0")/../.github/workflows/ci.yml}" "$(dirname "$0")/check-gates.py" <<'EOF'
import importlib.util
import sys

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("check_gates", sys.argv[2])
gates = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gates)
print("\n".join(c for job, c in gates.run_steps(open(sys.argv[1], encoding="utf-8").read()) if job == "ci-ok"))
EOF
)"
ci_ok() { # want (0 passes, 1 fails), the results JSON
  got=0
  NEEDS="$2" sh -ec "$ci_ok_command" >/dev/null 2>&1 || got=1
  if [ "$got" -eq "$1" ]; then
    echo "ok: ci-ok answers $1 for $2"
  else
    echo "FAIL: ci-ok answers $got, not $1, for $2" >&2
    fails=$((fails + 1))
  fi
}
ci_ok 0 '{"a":{"result":"success"},"b":{"result":"skipped"}}'
for result in failure cancelled abandoned a-word-github-adds-later; do
  ci_ok 1 '{"a":{"result":"success"},"b":{"result":"'"$result"'"}}'
done
ci_ok 1 '{"a":{"result":"success"},"b":{}}'
ci_ok 1 '{}'

if [ "$fails" -ne 0 ]; then
  echo "$fails check(s) failed" >&2
  exit 1
fi
echo "all check-gates checks passed"
