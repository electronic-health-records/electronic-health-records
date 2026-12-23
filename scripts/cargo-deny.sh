#!/bin/sh
# Advisories, licences, bans and sources of every Rust crate or workspace here that has a `deny.toml` (AD-46), one
# after the other: `sh scripts/cargo-deny.sh [directory...]`. One crate's fault does not hide the others'. Run by
# .github/workflows/ci.yml and release.yml; it needs cargo-deny and the network, for the advisory database.
set -eu
cd "$(dirname "$0")/.."
if [ "$#" -eq 0 ]; then
  # shellcheck disable=SC2046 # one word for each directory; none has a space
  set -- $(git ls-files 'deny.toml' '*/deny.toml' | sed 's|/deny.toml$||')
fi
[ "$#" -gt 0 ] || { echo "cargo-deny: no deny.toml found" >&2; exit 1; }
failed=""
for crate in "$@"; do
  echo "== $crate"
  cargo deny --manifest-path "$crate/Cargo.toml" --all-features check || failed="$failed $crate"
done
if [ -n "$failed" ]; then
  echo "cargo-deny: failed:$failed" >&2
  exit 1
fi
echo "cargo-deny: $# crates or workspaces pass"
