#!/bin/sh
# Gate cpw-database (AD-40, CP-2): run by .github/workflows/ci.yml and scripts/ci-local.sh. Care pathway: every service test
# marked #[ignore], which needs PostgreSQL, one at a time, on a throwaway PostgreSQL 19. Needs podman. CPW_DB_PORT sets the
# loopback port (default 5572). Arguments are names of tests to run instead of all.
set -eu
root="$(cd "$(dirname "$0")/../.." && pwd)"
port="${CPW_DB_PORT:-5572}"
. "$root/scripts/throwaway-postgres.sh"
throwaway_postgres cpw-database "$port" postgres postgres care_pathway_service_test
cd "$root/modules/care-pathway"
# The extensions, by the script the module's own test database runs on its first start.
podman exec -i "$throwaway_container" sh -s <ci/postgres-init/10-extensions.sh
cd care-pathway-service-with-rust
DB_URL="postgres://postgres:postgres@127.0.0.1:$port/care_pathway_service_test" \
  cargo test --locked --no-fail-fast -- --ignored --test-threads=1 "$@"
