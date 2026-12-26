#!/bin/sh
# Start a built API or UI image under the intended runtime restrictions (CQ-57, PD-4) and verify
# startup, readiness, normal operation, and graceful SIGTERM shutdown.
#
#   sh scripts/smoke-image.sh <api-image> [--tls-verify=false]
#   sh scripts/smoke-image.sh --ui <ui-image> [--tls-verify=false]
set -eu

mode="api"
if [ "${1:-}" = "--ui" ]; then
  mode="ui"
  shift
fi
image="${1:?usage: smoke-image.sh [--ui] <image> [--tls-verify=false]}"
pull="${2:-}"
root="$(cd "$(dirname "$0")/.." && pwd)"
run="ehr-smoke-$$"
work=""
cleanup() {
  podman rm -f "$run-ui" "$run-api" "$run-db" >/dev/null 2>&1 || true
  podman network rm "$run" >/dev/null 2>&1 || true
  [ -z "$work" ] || rm -rf "$work"
}
trap cleanup EXIT INT TERM
fail() {
  echo "smoke-image: $1" >&2
  podman logs "$run-$mode" 2>&1 | tail -30 >&2 || true
  exit 1
}

# Read-only rootfs, /tmp writable only, all capabilities dropped, no-new-privileges, resource limits (PD-3, PD-4).
locked="--read-only --tmpfs /tmp:size=16m --cap-drop ALL --security-opt no-new-privileges --pids-limit 256 --memory 512m --cpus 2"

if [ "$mode" = "ui" ]; then
  work="$(mktemp -d)"
  printf 'smoke-session-key-0123456789abcdef\n' >"$work/session_key"
  chmod 0644 "$work/session_key"
  # shellcheck disable=SC2086 # $pull is one flag or nothing; $locked is several
  podman run -d --name "$run-ui" ${pull} $locked \
    -p 127.0.0.1::3000 \
    -e EHR_API_URL=http://127.0.0.1:1241 \
    -e EHR_SESSION_ENCRYPTION_KEY_FILE=/run/secrets/session_key \
    -v "$work/session_key:/run/secrets/session_key:ro,z" \
    "$image" >/dev/null
  address="$(podman port "$run-ui" 3000/tcp | head -n 1)"
  i=0
  until curl -fsS -o /dev/null "http://$address/en-001/accessibility" 2>/dev/null; do
    i=$((i + 1))
    [ "$i" -lt 60 ] || fail "the UI did not become ready"
    [ "$(podman inspect -f '{{.State.Status}}' "$run-ui")" != exited ] || fail "the UI stopped"
    sleep 1
  done
  # Confirm non-root UID 1000 via the image's own node binary (no shell or `id` in FROM scratch image).
  uid="$(podman exec "$run-ui" /usr/local/bin/node -e 'process.stdout.write(String(process.getuid()))')"
  [ "$uid" = "1000" ] || fail "the UI ran as UID $uid, not 1000"
  # Graceful SIGTERM shutdown must exit 0.
  podman stop -t 10 "$run-ui" >/dev/null || fail "stopping the UI failed"
  exit_code="$(podman inspect -f '{{.State.ExitCode}}' "$run-ui")"
  [ "$exit_code" = "0" ] || fail "UI exited with code $exit_code on SIGTERM, not 0"
  echo "smoke-image: $image (ui) is ready read-only as UID 1000, loads secret files, and exits 0 on SIGTERM"
  exit 0
fi

# A public key for tests, the one CI starts the stack with: it verifies tokens and cannot make one.
keys='{"keys":[{"kty":"OKP","crv":"Ed25519","use":"sig","kid":"sUcFiI9KaDkaCapZaN0l0Ww7unuzttFb81TY3KroWkc","x":"11l5O7wTooGagnx2rbb7qKSa7gB_SfLQmS2ZuCWtLEg"}]}'
db="postgres://ehr:smoke-only@$run-db:5432/electronic_health_record"
# Made for this run: production does not start without one (FH-12).
audit_key="$(openssl rand -hex 32)"

db_image="$(sh "$root/scripts/image.sh" postgres)"
podman network create "$run" >/dev/null
podman run -d --name "$run-db" --network "$run" -e POSTGRES_USER=ehr -e POSTGRES_PASSWORD=smoke-only \
  -e POSTGRES_DB=electronic_health_record -v "$root/ci/postgres-init:/docker-entrypoint-initdb.d:ro,z" \
  "$db_image" >/dev/null
i=0
# Over TCP: the server that runs the init scripts listens on the socket only.
until podman exec "$run-db" pg_isready -q -h 127.0.0.1 -U ehr -d electronic_health_record; do
  i=$((i + 1))
  [ "$i" -lt 60 ] || fail "the database did not become ready"
  sleep 1
done
# shellcheck disable=SC2086 # $pull is one flag or nothing; $locked is several
podman run --rm ${pull} $locked --network "$run" -e DB_URL="$db" -e DB_ALLOW_INSECURE=true -e EHR_PASETO_KEYS="$keys" \
  "$image" /app/electronic-health-record db migrate || fail "db migrate failed"
# shellcheck disable=SC2086 # $locked is several flags
podman run -d --name "$run-api" $locked --network "$run" -p 127.0.0.1::1241 -e DB_URL="$db" -e DB_ALLOW_INSECURE=true \
  -e EHR_PASETO_KEYS="$keys" -e EHR_INTEGRITY_MAC_KEY="$audit_key" -e EHR_REQUIRE_AUTH=true "$image" >/dev/null
address="$(podman port "$run-api" 1241/tcp | head -n 1)"
i=0
until curl -fsS -o /dev/null "http://$address/_health/live" 2>/dev/null; do
  i=$((i + 1))
  [ "$i" -lt 60 ] || fail "the API did not become live"
  [ "$(podman inspect -f '{{.State.Status}}' "$run-api")" != exited ] || fail "the API stopped"
  sleep 1
done
curl -fsS -o /dev/null "http://$address/_health/ready" || fail "/_health/ready failed"
# The image's own health check: no curl inside, the binary asks the server (CQ-27).
podman exec "$run-api" /app/electronic-health-record health >/dev/null || fail "the image's health command failed"
status="$(curl -s -o /dev/null -w '%{http_code}' -X POST "http://$address/api/patients/compare")"
[ "$status" = 401 ] || fail "a request with no token was answered $status, not 401"
podman stop -t 10 "$run-api" >/dev/null || fail "stopping the API failed"
exit_code="$(podman inspect -f '{{.State.ExitCode}}' "$run-api")"
[ "$exit_code" = "0" ] || fail "API exited with code $exit_code on SIGTERM, not 0"
echo "smoke-image: $image is live and ready read-only, passes its own health check, demands a token, and exits 0 on SIGTERM"
