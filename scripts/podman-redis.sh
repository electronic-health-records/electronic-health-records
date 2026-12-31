#!/bin/sh
# Run Redis 7 under Podman, standalone (no compose). It is the API's cache; it holds nothing that cannot be rebuilt,
# so there is no volume.
#
#   EHR_REDIS_PASSWORD=... sh scripts/podman-redis.sh up
#   sh scripts/podman-redis.sh url                      print the EHR_REDIS_URL
#   sh scripts/podman-redis.sh down
#
# Settings (environment): EHR_REDIS_PASSWORD (required for `up`), EHR_REDIS_PORT (default 6379, bound to 127.0.0.1
# only), EHR_REDIS_NAME (default ehr-redis).
set -eu
name=${EHR_REDIS_NAME:-ehr-redis}
port=${EHR_REDIS_PORT:-6379}

case "${1:-}" in
  up)
    : "${EHR_REDIS_PASSWORD:?set EHR_REDIS_PASSWORD (any value for local use)}"
    image=$(sh "$(dirname "$0")/image.sh" redis "$(dirname "$0")/../electronic-health-record-service-with-rust/compose.test.yaml")
    podman run -d --name "$name" -e REDIS_PASS="$EHR_REDIS_PASSWORD" -p "127.0.0.1:$port:6379" \
      --health-cmd 'redis-cli -a "$REDIS_PASS" --no-auth-warning ping | grep -q PONG' --health-interval 2s --health-retries 30 \
      "$image" \
      redis-server --requirepass "$EHR_REDIS_PASSWORD" --save "" --appendonly no --maxmemory 128mb --maxmemory-policy allkeys-lru >/dev/null
    tries=0
    until [ "$(podman inspect -f '{{.State.Health.Status}}' "$name")" = healthy ]; do
      tries=$((tries + 1))
      if [ "$tries" -gt 60 ]; then
        podman logs "$name" >&2 || true
        echo "podman-redis: Redis was not ready within a minute" >&2
        exit 1
      fi
      sleep 1
    done
    echo "Redis 7 is up on 127.0.0.1:$port"
    ;;
  url) echo "redis://:${EHR_REDIS_PASSWORD:-<password>}@127.0.0.1:$port/0" ;;
  down) podman rm -f "$name" >/dev/null && echo "removed $name" ;;
  *) echo "usage: $0 up|url|down" >&2; exit 2 ;;
esac
