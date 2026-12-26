#!/bin/sh
# Tests for operations/example-deployment that start nothing: what example.sh refuses, and what realm.py takes out of the
# development realm. The whole run (Podman, two builds) is the nightly gate, scripts/gates/example-deployment.sh.
set -eu
cd "$(dirname "$0")/.."
example=operations/example-deployment/example.sh
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
fails=0
check() { # name, expected exit code, text expected in the output, then the command
  name=$1 want=$2 text=$3
  shift 3
  code=0
  out=$("$@" 2>&1) || code=$?
  if [ "$code" -ne "$want" ] || ! printf '%s' "$out" | grep -q -- "$text"; then
    echo "FAIL: $name (exit $code, wanted $want; output: $out)"
    fails=$((fails + 1))
  else
    echo "ok: $name"
  fi
}
run() { env EHR_EXAMPLE_STATE="$tmp/state" "$@"; }

check "no command prints usage" 2 "add-user NAME ROLE" run sh "$example"
check "an unknown command prints usage" 2 "add-user NAME ROLE" run sh "$example" restart
check "a backup needs a file name" 2 "add-user NAME ROLE" run sh "$example" backup
for command in status check down destroy "backup x" "restore-check x" "add-user a nurse"; do
  # shellcheck disable=SC2086
  check "'$command' with nothing started touches nothing" 1 "there is no example" run sh "$example" $command
done
mkdir "$tmp/state"
echo keep >"$tmp/state/mine"
check "destroy does not delete a directory it did not make" 1 "there is no example" run sh "$example" destroy
[ "$(cat "$tmp/state/mine")" = keep ] || { echo "FAIL: a file that was not the example's is gone"; fails=$((fails + 1)); }

python3 operations/example-deployment/realm.py operations/keycloak/ehr-realm.json https://record.example.test:8443 >"$tmp/realm.json"
check "the realm takes no password without a browser, asks for a code, and returns only to the record" 0 "as it should be" \
  python3 - "$tmp/realm.json" operations/keycloak/ehr-realm.json <<'EOF'
import json
import sys

realm, development = (json.load(open(p, encoding="utf-8")) for p in sys.argv[1:])
assert [c["clientId"] for c in realm["clients"]] == ["ehr-api", "ehr-web"]
assert any(c.get("directAccessGrantsEnabled") for c in development["clients"]), "nothing to take out: look again"
web = realm["clients"][1]
assert web["redirectUris"] == ["https://record.example.test:8443/*"] and not web["directAccessGrantsEnabled"]
flows = {f["alias"]: f for f in realm["authenticationFlows"]}
top = flows[realm["browserFlow"]]
assert all(e.get("authenticator") == "auth-cookie" or e.get("flowAlias") == "password and code" for e in top["authenticationExecutions"])
steps = flows["password and code"]["authenticationExecutions"]
assert [(e["authenticator"], e["requirement"]) for e in steps] == [("auth-username-password-form", "REQUIRED"), ("auth-otp-form", "REQUIRED")]
assert realm["sslRequired"] == "all" and "127.0.0.1" not in json.dumps(realm) and "localhost" not in json.dumps(realm)
roles = lambda r: {x["name"] for x in r["roles"]["realm"] if not x["name"].startswith("org-")}
assert roles(realm) == roles(development) and "nurse" in roles(realm)
print("as it should be")
EOF

# The made-up keys and passwords cannot be committed by accident.
if git check-ignore -q .example-deployment/server/audit-key; then echo "ok: .example-deployment is ignored by git"; else
  echo "FAIL: .example-deployment is not ignored by git"
  fails=$((fails + 1))
fi
# Nothing but the edge has a published port, and no network but the edge's own reaches the outside.
check "the compose file publishes one port and opens one network" 0 "as it should be" python3 - <<'EOF'
import re

text = open("operations/example-deployment/compose.yaml", encoding="utf-8").read()
assert len(re.findall(r"^    ports:", text, re.M)) == 1
networks = text[text.index("\nnetworks:\n"):text.index("\nvolumes:\n")]
names = re.findall(r"^  ([a-z]+):", networks, re.M)
shut = re.findall(r"^  ([a-z]+): \{ internal: true \}|^  ([a-z]+):\n    internal: true", networks, re.M)
assert set(names) - {a or b for a, b in shut} == {"outside"}, (names, shut)
assert re.findall(r"^      outside:", text, re.M) == ["      outside:"]
assert "DB_ALLOW_INSECURE:" not in text
assert "EHR_ALLOW_UNKEYED_AUDIT" not in text
print("as it should be")
EOF

# compose.yaml is the other one: for this machine only (NV-3). It says so first, and nothing can publish it further.
cat >"$tmp/local.py" <<'EOF'
import re
import sys

text = open(sys.argv[1], encoding="utf-8").read()
assert text.startswith("# LOCAL STACK ONLY"), "the first line does not say that this is a local stack"
assert "operations/example-deployment" in text[: text.index("\nname:")], "the header does not name the example deployment"
ports = re.findall(r"^    ports:\n((?:      .*\n)+)", text, re.M)
published = [p for block in ports for p in re.findall(r"^      - (.+)$", block, re.M)]
assert published, "no published port was found: look again"
open_to_others = [p for p in published if not re.fullmatch(r'"127\.0\.0\.1:[0-9]+:[0-9]+"', p)]
assert not open_to_others, f"published beyond this machine: {open_to_others}"
print("as it should be")
EOF
check "compose.yaml says it is a local stack and listens on this machine only" 0 "as it should be" \
  python3 "$tmp/local.py" compose.yaml
# shellcheck disable=SC2016
sed 's/"127.0.0.1:1241:1241"/"${ANY_HOST:-127.0.0.1}:1241:1241"/' compose.yaml >"$tmp/open.yaml"
check "a port that a setting can open is found" 1 "published beyond this machine" python3 "$tmp/local.py" "$tmp/open.yaml"

[ "$fails" -eq 0 ] || exit 1
echo "example-deployment: all checks passed"
