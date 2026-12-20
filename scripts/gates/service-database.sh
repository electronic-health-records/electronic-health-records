#!/bin/sh
# Gate service-database (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
#
# EHR_DB_SHARDS=<n> (LC-24, spec/tests/optimizations TO-DB-3) splits the tests over n databases on the server DB_URL
# names and runs the n parts at once; inside a part, still one test at a time. Part 1 uses DB_URL's own database; the
# others get a new, empty one, dropped at the end. The gate lists the tests first and fails unless as many ran.
set -eu
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root/electronic-health-record-service-with-rust"
# Every ignored (database-gated) test wherever it lives, every binary even after a failure; DB_URL names the
# database. The FHIR validator tests are `#[ignore]` too, but need java and the jar: the fhir-validator gate runs them.
# EHR_CHAOS_SEED pins the hostile-input sweep (PA-12) so a red run repeats.
export EHR_CHAOS_SEED="${EHR_CHAOS_SEED:-20261028}"
shards="${EHR_DB_SHARDS:-1}"
case "$shards" in
  [1-9]) ;;
  *) echo "service-database: EHR_DB_SHARDS must be 1 to 9, not '$shards'" >&2; exit 64 ;;
esac
# `cargo test`, one test at a time (they share one database). cargo-nextest is opt-in with EHR_DB_RUNNER=nextest: it
# runs each test in its own process, so a test that sets a process-wide setting cannot reach another, but measured
# here it took 109 s for these 214 tests against 50 s, because every test pays for a new process and a new app boot
# (spec/local-ci.md). The `database` profile in .config/nextest.toml keeps nextest to one test at a time.
if [ "${EHR_DB_RUNNER:-cargo}" = nextest ] && command -v cargo-nextest >/dev/null 2>&1; then
  exec cargo nextest run --profile database --workspace --locked --no-fail-fast --run-ignored only -E 'not test(fhir_validator_)'
fi
if [ "$shards" -gt 1 ] && ! command -v psql >/dev/null 2>&1; then
  echo "service-database: no psql to make the other databases, so one part, not $shards" >&2
  shards=1
fi
if [ "$shards" -eq 1 ]; then
  exec cargo test --workspace --locked --no-fail-fast -- --ignored --test-threads=1 --skip fhir_validator_
fi

: "${DB_URL:?DB_URL must name the database}"
work="$(mktemp -d)"
made=""
pids=""
clean_up() {
  for pid in $pids; do kill "$pid" 2>/dev/null || true; done
  for name in $made; do
    psql -X -q -v ON_ERROR_STOP=1 -d "$DB_URL" -c "DROP DATABASE IF EXISTS \"$name\" WITH (FORCE)" >/dev/null 2>&1 ||
      echo "service-database: could not drop the database $name" >&2
  done
  rm -rf "$work"
}
trap clean_up EXIT
trap 'exit 130' INT TERM

# Builds everything once; the parts below then find nothing to build.
cargo test --workspace --locked -- --ignored --list --skip fhir_validator_ >"$work/list"
sed -n 's/: test$//p' "$work/list" >"$work/names"
total="$(wc -l <"$work/names" | tr -d ' ')"
[ "$total" -gt 0 ] || { echo "service-database: no database tests were listed" >&2; exit 1; }
# Dealt out in turn. A name two programs share goes to one part, which runs both, and counts as two.
awk -v n="$shards" -v out="$work/part" '
  !($0 in part) { part[$0] = (next_part++ % n) + 1; print > (out "." part[$0]) }
  { expected[part[$0]]++ }
  END { for (i = 1; i <= n; i++) print expected[i] + 0 > (out "." i ".expected") }
' "$work/names"

query=""
case "$DB_URL" in *\?*) query="?${DB_URL#*\?}" ;; esac
base="${DB_URL%%\?*}"
own="${base##*/}"
i=1
while [ "$i" -le "$shards" ]; do
  url="$DB_URL"
  if [ "$i" -gt 1 ]; then
    # The chaos test writes only to a database named like *_test.
    name="ehr_shard_$(date -u +%Y%m%d%H%M%S)_$$_${i}_test"
    psql -X -q -v ON_ERROR_STOP=1 -d "$DB_URL" -c "CREATE DATABASE \"$name\""
    made="$made $name"
    url="${base%/*}/$name$query"
    psql -X -q -v ON_ERROR_STOP=1 -d "$url" -f "$root/ci/postgres-init/00-extensions.sql" >/dev/null
  fi
  [ -s "$work/part.$i" ] || { i=$((i + 1)); continue; }
  (
    set --
    while IFS= read -r test; do set -- "$@" "$test"; done <"$work/part.$i"
    DB_URL="$url" exec cargo test --workspace --locked --no-fail-fast -- --ignored --test-threads=1 --exact "$@"
  ) >"$work/log.$i" 2>&1 &
  pids="$pids $!"
  echo "$!" >"$work/pid.$i"
  i=$((i + 1))
done

failed=0
ran_all=0
i=1
while [ "$i" -le "$shards" ]; do
  if [ -f "$work/pid.$i" ]; then
    status=0
    wait "$(cat "$work/pid.$i")" || status=$?
    expected="$(cat "$work/part.$i.expected")"
    ran="$(awk '/^test result:/ { for (f = 2; f <= NF; f++) if ($f ~ /^(passed|failed);$/) n += $(f - 1) } END { print n + 0 }' "$work/log.$i")"
    ran_all=$((ran_all + ran))
    echo "=== part $i of $shards: $ran of $expected tests ran, exit $status"
    cat "$work/log.$i"
    if [ "$status" -ne 0 ]; then
      failed=1
    elif [ "$ran" -ne "$expected" ]; then
      echo "service-database: part $i ran $ran tests, not the $expected listed" >&2
      failed=1
    fi
  fi
  i=$((i + 1))
done
pids=""
echo "service-database: $ran_all of $total tests ran in $shards parts ($own and $((shards - 1)) more databases)"
exit "$failed"
