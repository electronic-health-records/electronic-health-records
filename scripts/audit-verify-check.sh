#!/bin/sh
# A scheduled check of the audit trail's hash chain (QA-3): runbook operations/audit/verify-daily.md.
#
#   EHR_API=https://ehr.example EHR_AUDIT_TOKEN_COMMAND='…prints a bearer token…' \
#     EHR_AUDIT_VERIFY_LOG=/var/log/ehr/audit-verify.log sh scripts/audit-verify-check.sh
#
# Asks GET /api/audit/verify once, appends one line to the log (UTC time, HTTP status, the answer's body, which holds
# row counts, ids of audit rows and digests, never patient data), and exits by what it found, so the scheduler that
# runs it can alert on anything but 0:
#   0  the chain is intact (200, with "intact": true in the answer)
#   1  tampering found: a row was altered, removed or added (409); an incident, see the runbook
#   2  rows could not be checked because the service does not hold their key (424); a key problem, not tampering
#   3  no verdict: the service could not be reached, refused (401, 403, 5xx) or answered something else; the chain
#      was not checked; also a setting that is missing, or an intact answer that could not be written to the log
# The token is passed to curl on its standard input, so it is in no command line a process list shows.
set -u
# Not ${VAR:?}: its exit status is 1 in some shells and 2 in others, which here mean tampering and a key not held.
unset_setting() {
  echo "audit-verify-check: no verdict: set $1, $2" >&2
  exit 3
}
api=${EHR_API:-}
token_command=${EHR_AUDIT_TOKEN_COMMAND:-}
log=${EHR_AUDIT_VERIFY_LOG:-}
[ -n "$api" ] || unset_setting EHR_API "the base address of the service"
[ -n "$token_command" ] || unset_setting EHR_AUDIT_TOKEN_COMMAND "a command that prints a bearer token with the auditor role"
[ -n "$log" ] || unset_setting EHR_AUDIT_VERIFY_LOG "the file the result is appended to"
recorded=yes

now=$(date -u +%Y-%m-%dT%H:%M:%SZ)
record() { # status, body
  printf '%s %s %s\n' "$now" "$1" "$(printf '%s' "$2" | tr -d '\r\n')" >>"$log" ||
    { echo "audit-verify-check: could not append to $log" >&2; recorded=no; }
}

if ! token=$(sh -c "$token_command") || [ -z "$token" ]; then
  record none '{"error":"no token: the token command failed or printed nothing"}'
  echo "audit-verify-check: no verdict: the token command failed or printed nothing" >&2
  exit 3
fi

body_file=$(mktemp)
trap 'rm -f "$body_file"' EXIT
status=$(printf 'header = "authorization: Bearer %s"\n' "$token" |
  curl -sS -K - -o "$body_file" -w '%{http_code}' --max-time "${EHR_AUDIT_VERIFY_TIMEOUT:-600}" "$api/api/audit/verify") ||
  status=000
body=$(head -c 4000 "$body_file")

record "$status" "$body"
case $status in
  200)
    # Only the service's own words count: a proxy or a maintenance page can answer 200 to anything.
    if grep -q '"intact": *true' "$body_file"; then
      [ "$recorded" = yes ] && exit 0
      echo "audit-verify-check: the chain is intact, but the result was not recorded" >&2
      exit 3
    fi
    echo "audit-verify-check: no verdict: 200, but the answer does not say the chain is intact: $body" >&2
    exit 3
    ;;
  409)
    echo "audit-verify-check: TAMPERING FOUND in the audit trail (409): $body" >&2
    exit 1
    ;;
  424)
    echo "audit-verify-check: rows not checked, a key is not held (424); not evidence of tampering: $body" >&2
    exit 2
    ;;
  *)
    echo "audit-verify-check: no verdict (HTTP $status); the chain was not checked: $body" >&2
    exit 3
    ;;
esac
