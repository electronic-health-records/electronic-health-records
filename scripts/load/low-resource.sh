#!/bin/sh
# The low-resource target (QA-6, spec/performance-testing.md): the service's own image and its database together on one
# core and 2 GiB, measured close by and then over a 3G link.
#
#   sh scripts/load/low-resource.sh [run.mjs options]      default --profile low-resource
#
# EHR_LOW_IMAGE names an image already built; without it the service's Containerfile is built first, which needs a
# Podman VM with about 16 GB. EHR_LOW_CPUS (1) and EHR_LOW_MEMORY (2g) are the limits, for the pod as a whole: the
# service and PostgreSQL share them. The client runs outside the pod. EHR_LOW_LINKS (near 3g) chooses the runs; each starts
# with a new pod and a new database. Results go to target/load/low-resource-<link>.json.
#
# Exit status: 0 both passed, 1 a request failed or a process was killed for memory or a counter was unavailable, 3 the pod could not be brought up.
set -eu
root="$(cd "$(dirname "$0")/../.." && pwd)"
out="$root/target/load"
mkdir -p "$out"
image="${EHR_LOW_IMAGE:-}"
cpus="${EHR_LOW_CPUS:-1}"
memory="${EHR_LOW_MEMORY:-2g}"
pod="ehr-low-$$"
db_image="$(sh "$root/scripts/image.sh" postgres)"
link_pid=""

if [ -z "$image" ]; then
  image="localhost/electronic-health-record-service:low-resource"
  podman build -f "$root/electronic-health-record-service-with-rust/Containerfile" -t "$image" "$root" >"$out/low-resource-build.log" 2>&1 || {
    echo "low-resource: the image did not build: see $out/low-resource-build.log" >&2
    exit 3
  }
fi

clean_up() {
  [ -z "$link_pid" ] || kill "$link_pid" 2>/dev/null || true
  link_pid=""
  podman pod rm -f -t 2 "$pod" >/dev/null 2>&1 || true
}
trap clean_up EXIT
trap 'exit 130' INT TERM

fail() {
  echo "low-resource: $1" >&2
  podman logs --tail 20 "$pod-api" >&2 2>/dev/null || true
  exit 3
}

bring_up() { # sets port
  port="$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')"
  podman pod create --name "$pod" --cpus "$cpus" --memory "$memory" --memory-swap "$memory" -p "127.0.0.1:$port:1241" >/dev/null || fail "no pod"
  podman run -d --pod "$pod" --name "$pod-db" -e POSTGRES_USER=loco -e POSTGRES_PASSWORD=loco -e POSTGRES_DB=ehr_low_test \
    "$db_image" >/dev/null || fail "no database"
  tries=0
  # Over TCP: the server that sets the database up listens on its socket only, and is then stopped.
  until podman exec "$pod-db" pg_isready -q -h 127.0.0.1 -U loco -d ehr_low_test; do
    tries=$((tries + 1))
    [ "$tries" -le 120 ] || fail "the database did not start"
    sleep 0.5
  done
  podman exec -i "$pod-db" psql -q -v ON_ERROR_STOP=1 -U loco -d ehr_low_test <"$root/ci/postgres-init/00-extensions.sql" >/dev/null || fail "no extensions"
  set -- -e APP_ENV=container-dev -e PORT=1241 -e BINDING=0.0.0.0 -e DB_ALLOW_INSECURE=true -e EHR_ALLOW_UNKEYED_AUDIT=true -e LOG_LEVEL=warn \
    -e DB_MAX_CONNECTIONS="${EHR_LOAD_POOL:-20}" -e DB_MIN_CONNECTIONS=2 -e DB_URL=postgres://loco:loco@127.0.0.1:5432/ehr_low_test
  podman run --rm --pod "$pod" "$@" "$image" /app/electronic-health-record db migrate >"$out/low-resource-migrate.log" 2>&1 || fail "the migration failed: see $out/low-resource-migrate.log"
  podman run -d --pod "$pod" --name "$pod-api" "$@" "$image" >/dev/null || fail "no service"
  tries=0
  until curl -fsS "http://127.0.0.1:$port/_health/live" >/dev/null 2>&1; do
    tries=$((tries + 1))
    [ "$tries" -le 240 ] || fail "the service did not start"
    sleep 0.5
  done
}

# The most memory each container held, page cache included, and how often the kernel killed something in it.
# Uses a helper container sharing the target's cgroup namespace so shell-free FROM scratch images need no sh (PD-2).
memory_used() {
  result=0
  for c in db api; do
    raw="$out/low-resource-$link-$c.txt"
    if ! podman run --rm --cgroupns "container:$pod-$c" --entrypoint sh "$db_image" \
      -c 'cat /sys/fs/cgroup/memory.peak && sed -n "s/^oom_kill //p" /sys/fs/cgroup/memory.events' >"$raw" ||
      ! awk -v container="$c" -f "$root/scripts/load/memory.awk" "$raw"; then
      echo "low-resource: $c memory check failed, see $raw" >&2
      result=1
    fi
  done
  return "$result"
}

[ $# -gt 0 ] || set -- --profile low-resource
status=0
for link in ${EHR_LOW_LINKS:-near 3g}; do
  bring_up
  base="http://127.0.0.1:$port"
  case "$link" in
    near) what="no added delay" ;;
    3g)
      what="1600 kbit/s down, 768 up, 300 ms round trip"
      : >"$out/slow-link.log"
      node "$root/scripts/load/slow-link.mjs" --to "127.0.0.1:$port" --rtt-ms 300 --down-kbps 1600 --up-kbps 768 >"$out/slow-link.log" 2>&1 &
      link_pid=$!
      tries=0
      until grep -q '^listening ' "$out/slow-link.log"; do
        tries=$((tries + 1))
        [ "$tries" -le 50 ] || fail "the slow link did not start: see $out/slow-link.log"
        sleep 0.1
      done
      base="http://$(sed -n 's/^listening //p' "$out/slow-link.log")"
      ;;
    *) fail "unknown link $link: near or 3g" ;;
  esac
  echo "low-resource: $link ($what), $cpus CPU and $memory for the service and PostgreSQL together" >&2
  LOAD_NOTE="$image in a pod of $cpus CPU and $memory with PostgreSQL 19, container-dev (login off), pool ${EHR_LOAD_POOL:-20}, log warn; link $link: $what" \
    BASE="$base" node "$root/scripts/load/run.mjs" "$@" --out "$out/low-resource-$link.json" || status=1
  memory_used || status=1
  clean_up
done
exit "$status"
