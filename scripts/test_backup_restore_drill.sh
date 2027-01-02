#!/bin/sh
# Tests for scripts/backup-restore-drill.sh. The first part needs no PostgreSQL. The second runs the drill on a
# throwaway Postgres 19 where one is installed, and says so where it is not.

set -eu

SCRIPT="scripts/backup-restore-drill.sh"

# 1. Valid POSIX shell syntax.
sh -n "$SCRIPT"

# 2. --help succeeds and prints usage.
out="$(sh "$SCRIPT" --help)"
case "$out" in
  *"--source-url"*--target-url*) ;;
  *) echo "FAIL: --help missing expected options" >&2; exit 1 ;;
esac

# 3. Missing URLs fail with exit code 2.
if sh "$SCRIPT" >/dev/null 2>&1; then
  echo "FAIL: missing URLs should fail" >&2
  exit 1
fi

# 4. Identical source and target URLs are refused to prevent clobbering a live database.
if sh "$SCRIPT" \
  --source-url "postgres://user:pass@127.0.0.1:5432/ehr" \
  --target-url "postgres://user:pass@127.0.0.1:5432/ehr" \
  --dry-run >/dev/null 2>&1; then
  echo "FAIL: identical source and target URLs should be refused" >&2
  exit 1
fi

# 4b. A dump is never written over a file that is there: it keeps that file's mode, and a dump that fails destroys it.
old="$(mktemp)"
echo earlier >"$old"
code=0
sh "$SCRIPT" --source-url "postgres://a@127.0.0.1:1/a" --target-url "postgres://a@127.0.0.1:1/b" --keep-dump "$old" \
  --dry-run >/dev/null 2>&1 || code=$?
[ "$code" = 2 ] && [ "$(cat "$old")" = earlier ] || { echo "FAIL: --keep-dump on an existing file: exit $code" >&2; exit 1; }
rm -f "$old"

# 4c. The auditor's token reaches curl on its standard input, never in a command line a process list shows.
if grep -q 'curl .*VERIFY_TOKEN' "$SCRIPT"; then
  echo "FAIL: the token is on curl's command line" >&2
  exit 1
fi

# 5. Distinct URLs in --dry-run succeed and print the verification plan.
plan="$(sh "$SCRIPT" \
  --source-url "postgres://user:pass@127.0.0.1:5432/ehr" \
  --target-url "postgres://user:pass@127.0.0.1:5543/ehr_restore" \
  --service-binary "target/debug/electronic-health-record" \
  --dry-run)"
case "$plan" in
  *"pg_dump"*"pg_restore"*"trigger"*"/api/audit/verify"*) ;;
  *) echo "FAIL: --dry-run output missing planned steps: $plan" >&2; exit 1 ;;
esac

# 6. The runbook names what exists (AD-41): options the script takes, tables it counts, the answer the service gives.
runbook="operations/backup/README.md"
help="$(sh "$SCRIPT" --help)"
named="$(grep -oE -- '--(source|target|keep|service|verify|dry)[a-z-]*' "$runbook" | sort -u)"
[ -n "$named" ] || { echo "FAIL: the runbook names no option of the drill" >&2; exit 1; }
for option in $named; do
  printf '%s\n' "$help" | grep -q -- "$option " || { echo "FAIL: the runbook names $option, which the drill refuses" >&2; exit 1; }
done
counted="$(sed -n 's/^for tbl in \(.*\); do$/\1/p' "$SCRIPT")"
[ -n "$counted" ] || { echo "FAIL: the drill's list of tables was not found" >&2; exit 1; }
# shellcheck disable=SC2016 # the runbook's own backquotes
for tbl in $(grep '^2\. Row counts match' "$runbook" | grep -o '`[a-z_]*`' | tr -d '`') $counted; do
  case " $counted " in *" $tbl "*) ;; *) echo "FAIL: the runbook counts $tbl, which the drill does not" >&2; exit 1 ;; esac
  grep -q "^2\. Row counts match.*\`$tbl\`" "$runbook" || { echo "FAIL: the runbook leaves out $tbl" >&2; exit 1; }
done
answer="$(grep '^4\. .*/api/audit/verify' "$runbook" | grep -oE '"[a-z]+": true' | head -n 1)"
if [ -z "$answer" ] || ! grep -qF "$answer" electronic-health-record-service-with-rust/src/controllers/audit.rs; then
  echo "FAIL: the runbook waits for an answer the service does not give: ${answer:-none}" >&2
  exit 1
fi

# 7. On a real PostgreSQL.
# shellcheck disable=SC2034,SC2154,SC1091 # shared with scratch-db.sh
# shellcheck disable=SC2034,SC2154 # root and logs are read by scratch-db.sh, which sets why, pg_bin and admin_url
root="$(pwd)"
logs="$(mktemp -d)"
unset DB_URL
. scripts/scratch-db.sh
if ! scratch_server; then
  echo "skipped the database checks: $why"
  rm -rf "$logs"
  echo "ok: test_backup_restore_drill.sh (offline checks only)"
  exit 0
fi
trap 'stop_postgres; rm -rf "$logs"' EXIT
PATH="$pg_bin:$PATH"
server="${admin_url%/postgres}"
sql() { psql "$server/$1" -X -Atq -v ON_ERROR_STOP=1 -c "$2"; }
sql postgres "CREATE DATABASE source_db"
sql source_db "CREATE TABLE patient_versions (id serial PRIMARY KEY, body text);
  CREATE TABLE audit_events (id bigserial, what text) PARTITION BY RANGE (id);
  CREATE TABLE audit_events_1 PARTITION OF audit_events FOR VALUES FROM (MINVALUE) TO (MAXVALUE);
  CREATE SCHEMA audit_archive; CREATE TABLE audit_archive.old (n int);
  CREATE SEQUENCE audit_archive.\"Spare Id\" AS integer INCREMENT BY 3 START WITH 7 CACHE 4;
  CREATE FUNCTION no_change() RETURNS trigger LANGUAGE plpgsql AS 'BEGIN RAISE EXCEPTION ''append only''; END';
  CREATE TRIGGER audit_stays BEFORE UPDATE OR DELETE ON audit_events FOR EACH ROW EXECUTE FUNCTION no_change();
  INSERT INTO patient_versions (body) VALUES ('a'), ('b'); INSERT INTO audit_events (what) VALUES ('read');
  INSERT INTO audit_archive.old VALUES (1)"

drill() { # <target database> <damage>; sets out and code
  sql postgres "DROP DATABASE IF EXISTS $1"
  sql postgres "CREATE DATABASE $1"
  code=0
  out="$(DRILL_TEST_AFTER_RESTORE="$2" sh "$SCRIPT" --source-url "$server/source_db" --target-url "$server/$1" 2>&1)" ||
    code=$?
}
expect() { # <what> <exit> <words in the output>
  if [ "$code" != "$2" ]; then
    printf 'FAIL: %s: exit %s, expected %s\n%s\n' "$1" "$code" "$2" "$out" >&2
    exit 1
  fi
  case "$out" in
    *"$3"*) echo "ok: $1" ;;
    *) printf 'FAIL: %s: no "%s" in\n%s\n' "$1" "$3" "$out" >&2; exit 1 ;;
  esac
}

drill t1 ""
expect "a good restore passes" 0 "trigger and function: the same"
expect "and says what it did not show" 0 "NOT SHOWN"
expect "a partitioned table is counted" 0 "| \`audit_events\` | 1 | 1 | OK |"
drill t2 "UPDATE patient_versions SET body = 'x' WHERE id = 1"
expect "an altered row, the counts unchanged, fails" 1 "DIFFERENT"
drill t3 "DELETE FROM audit_archive.old"
expect "a row lost from an archive schema fails" 1 "DIFFERENT"
drill t4 "ALTER TABLE audit_events DISABLE TRIGGER audit_stays"
expect "a disabled trigger fails" 1 "DIFFERENT"
drill t5 "SELECT setval('patient_versions_id_seq', 1)"
expect "a sequence behind fails" 1 "DIFFERENT"
drill t6 "DELETE FROM patient_versions WHERE id = 2"
expect "a lost patient version is named" 1 "| 2 | 1 | FAIL |"

# The last value alone does not say which id the next insert will get.
drill t7 "ALTER SEQUENCE patient_versions_id_seq INCREMENT BY 2"
expect "a changed increment with the same last value fails" 1 "DIFFERENT"
drill t8 'ALTER SEQUENCE audit_archive."Spare Id" RESTART WITH 1'
expect "a changed restart value on an unused sequence fails" 1 "DIFFERENT"
drill t9 "SELECT setval('patient_versions_id_seq', 2, false)"
expect "reusing the last issued id fails" 1 "DIFFERENT"

# The service is started on the restored database alone: a deployment's own DB_URL_FILE beside it stops it starting.
printf '#!/bin/sh\nenv >"%s/service.env"\n' "$logs" >"$logs/stub-service"
chmod +x "$logs/stub-service"
# The pinned image has neither curl nor python3, and this case asks neither for anything real: only how the service is
# started. Stand-ins make it the same everywhere.
mkdir "$logs/bin"
printf '#!/bin/sh\necho 1\n' >"$logs/bin/python3"
printf '#!/bin/sh\nsleep 1\nexit 1\n' >"$logs/bin/curl"
chmod +x "$logs/bin/python3" "$logs/bin/curl"
sql postgres "DROP DATABASE IF EXISTS t10"
sql postgres "CREATE DATABASE t10"
PATH="$logs/bin:$PATH" DB_URL_FILE="$logs/db-url" sh "$SCRIPT" --source-url "$server/source_db" --target-url "$server/t10" \
  --service-binary "$logs/stub-service" >/dev/null 2>&1 || true
grep -q '^DB_URL=.*t10' "$logs/service.env" || { echo "FAIL: the service was not given the restored database" >&2; exit 1; }
if grep -q '^DB_URL_FILE=' "$logs/service.env"; then
  echo "FAIL: the service was started with DB_URL_FILE beside DB_URL" >&2
  exit 1
fi
echo "ok: the service gets the restored database alone"

# 7b. A source that holds no patient record is the wrong database, not a drill that passes.
sql postgres "CREATE DATABASE blank_db"
sql postgres "CREATE DATABASE t11"
code=0
out="$(sh "$SCRIPT" --source-url "$server/blank_db" --target-url "$server/t11" 2>&1)" || code=$?
expect "a source with no patient record fails" 1 "not a patient record"

# 8. A target with anything in it, the source under another spelling among them, is not written to.
code=0
out="$(sh "$SCRIPT" --source-url "$server/source_db" --target-url "$server/source_db?connect_timeout=5" 2>&1)" || code=$?
expect "a target that is not empty is refused" 2 "not empty"
[ "$(sql source_db 'SELECT count(*) FROM patient_versions')" = 2 ] || { echo "FAIL: the source changed" >&2; exit 1; }

echo "ok: test_backup_restore_drill.sh"
