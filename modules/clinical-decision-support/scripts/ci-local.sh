#!/bin/sh
# Every gate, with a result for each. --fast leaves out the browser tests. Stops at nothing, so one run shows all failures.
set -u
cd "$(dirname "$0")/.."
gates="docs rust-fmt rust-clippy rust-test rust-doc ui-static ui-browser"
case "${1:-}" in
  "") ;;
  --fast) gates="${gates% ui-browser}" ;;
  *) echo "usage: sh scripts/ci-local.sh [--fast]" >&2; exit 64 ;;
esac
mkdir -p target/ci-local
failed=0
for gate in $gates; do
  if sh "scripts/gates/$gate.sh" >"target/ci-local/$gate.log" 2>&1; then
    echo "pass  $gate"
  else
    echo "FAIL  $gate (target/ci-local/$gate.log)"
    failed=1
  fi
done
exit "$failed"
