#!/bin/sh
# Tests for scripts/audit-verify-check.sh against a stub service that gives each answer in turn: the exit code, the
# log line, and that the token is not on curl's command line. The real service is tried by hand (the runbook says when).
set -eu
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
pid=
trap '[ -n "$pid" ] && kill "$pid" 2>/dev/null; rm -rf "$tmp"' EXIT
fails=0

cat >"$tmp/stub.py" <<'EOF'
import http.server, sys
answers = {"200": '{"intact":true,"rows":7}', "409": '{"intact":false,"first_broken_id":3}',
           "424": '{"intact":false,"tampering_found":false,"error":"key-not-held"}', "403": '{"status":403}',
           "page": '<html>Down for maintenance</html>'}
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        want = open(sys.argv[2]).read().strip()
        ok = self.path == "/api/audit/verify" and self.headers.get("authorization") == "Bearer t0ken"
        code = (200 if want == "page" else int(want)) if ok else 401
        body = answers.get(want, "{}").encode() if ok else b'{"status":401}'
        self.send_response(code); self.send_header("content-type", "application/json"); self.end_headers()
        self.wfile.write(body)
    def log_message(self, *a): pass
s = http.server.HTTPServer(("127.0.0.1", 0), H)
open(sys.argv[1], "w").write(str(s.server_port))
s.serve_forever()
EOF
python3 "$tmp/stub.py" "$tmp/port" "$tmp/want" &
pid=$!
i=0
while [ ! -s "$tmp/port" ] && [ $i -lt 50 ]; do sleep 0.1; i=$((i + 1)); done
port=$(cat "$tmp/port")

check() { # name, answer the stub gives, expected exit, text expected in the log line, token command
  echo "$2" >"$tmp/want"
  code=0
  out=$(EHR_API="http://127.0.0.1:$port" EHR_AUDIT_TOKEN_COMMAND="$5" EHR_AUDIT_VERIFY_LOG="$tmp/log" \
    sh scripts/audit-verify-check.sh 2>&1) || code=$?
  line=$(tail -n 1 "$tmp/log")
  if [ "$code" -ne "$3" ] || ! printf '%s' "$line" | grep -q -- "$4"; then
    echo "FAIL: $1 (exit $code, wanted $3; log: $line; output: $out)"
    fails=$((fails + 1))
  else
    echo "ok: $1"
  fi
}
check "an intact chain exits 0 and is logged" 200 0 ' 200 {"intact":true,"rows":7}' 'echo t0ken'
check "tampering exits 1 and is logged" 409 1 ' 409 {"intact":false,"first_broken_id":3}' 'echo t0ken'
check "a key not held exits 2, not 1" 424 2 ' 424 .*key-not-held' 'echo t0ken'
check "a refusal is no verdict" 403 3 ' 403 ' 'echo t0ken'
check "a 200 that does not say the chain is intact is no verdict" page 3 ' 200 <html>' 'echo t0ken'
check "a wrong token is no verdict" 200 3 ' 401 ' 'echo other'
check "a token command that fails is no verdict" 200 3 ' none .*no token' 'false'
# A clean answer that could not be written down is not a clean run: the saved head values are the checkpoints.
echo 200 >"$tmp/want"
code=0
EHR_API="http://127.0.0.1:$port" EHR_AUDIT_TOKEN_COMMAND='echo t0ken' EHR_AUDIT_VERIFY_LOG="$tmp/no/such/log" \
  sh scripts/audit-verify-check.sh >/dev/null 2>&1 || code=$?
if [ "$code" -eq 3 ]; then echo "ok: a result that cannot be recorded is not clean"; else
  echo "FAIL: a result that cannot be recorded exits $code, wanted 3"
  fails=$((fails + 1))
fi
echo 409 >"$tmp/want"
code=0
EHR_API="http://127.0.0.1:$port" EHR_AUDIT_TOKEN_COMMAND='echo t0ken' EHR_AUDIT_VERIFY_LOG="$tmp/no/such/log" \
  sh scripts/audit-verify-check.sh >/dev/null 2>&1 || code=$?
[ "$code" -eq 1 ] || { echo "FAIL: unrecorded tampering exits $code, wanted 1"; fails=$((fails + 1)); }
kill "$pid" 2>/dev/null; wait "$pid" 2>/dev/null || true; pid=
check "a service that cannot be reached is no verdict" 200 3 ' 000 ' 'echo t0ken'

# A setting that is missing is no verdict (3), never 1, which says tampering, or 2, which says a key is not held.
for missing in EHR_API EHR_AUDIT_TOKEN_COMMAND EHR_AUDIT_VERIFY_LOG; do
  code=0
  (
    export EHR_API=http://127.0.0.1:1 EHR_AUDIT_TOKEN_COMMAND='echo t0ken' EHR_AUDIT_VERIFY_LOG="$tmp/unused"
    unset "$missing"
    sh scripts/audit-verify-check.sh >/dev/null 2>&1
  ) || code=$?
  if [ "$code" -eq 3 ]; then echo "ok: no $missing is no verdict"; else
    echo "FAIL: no $missing exits $code, wanted 3"
    fails=$((fails + 1))
  fi
done

[ "$(wc -l <"$tmp/log")" -eq 8 ] || { echo "FAIL: one log line per run"; fails=$((fails + 1)); }
grep -q 't0ken' "$tmp/log" && { echo "FAIL: the token was written to the log"; fails=$((fails + 1)); }
# The token goes to curl as a config file on its standard input (-K -), never as an -H argument.
if grep -q -- 'curl.* -H' scripts/audit-verify-check.sh || ! grep -q -- 'curl -sS -K -' scripts/audit-verify-check.sh; then
  echo "FAIL: the token may be on curl's command line"
  fails=$((fails + 1))
fi

# The sample units in the runbook (AD-41): systemd ignores a key in the wrong section with only a warning, and with
# OnFailure= under [Service] nobody was told of tampering. Each key must be in the section that takes it.
units="$(awk '/^```ini$/ { on = 1; next } /^```$/ { on = 0 } on' operations/audit/verify-daily.md)"
misplaced="$(printf '%s\n' "$units" | awk '
  BEGIN { n = split("Unit.OnFailure Service.Type Service.Environment Service.LogsDirectory Service.ExecStart Timer.OnCalendar Timer.Persistent Install.WantedBy", k, " ")
          for (i = 1; i <= n; i++) known[k[i]] = 1 }
  /^# \/etc\// { section = "none" }
  /^\[/ { section = substr($0, 2, length($0) - 2) }
  /^[A-Za-z]+=/ { key = section "." substr($0, 1, index($0, "=") - 1); if (!(key in known)) print key }')"
if [ -n "$misplaced" ]; then
  echo "FAIL: a key in a section that does not take it, in the sample units: $misplaced"
  fails=$((fails + 1))
fi
for key in OnFailure ExecStart OnCalendar WantedBy; do
  if ! printf '%s\n' "$units" | grep -q "^$key="; then
    echo "FAIL: the sample units have no $key="
    fails=$((fails + 1))
  fi
done

[ "$fails" -eq 0 ] || { echo "$fails failed"; exit 1; }
echo "audit-verify-check: all passed"
