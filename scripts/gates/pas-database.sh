#!/bin/sh
# Gate pas-database (AD-40, AC-16): run by .github/workflows/ci.yml and scripts/ci-local.sh. Patient administration: every
# test marked #[ignore], which needs PostgreSQL, one at a time, on a throwaway PostgreSQL 19, as the module's `just rust-db`.
# Needs podman. PAS_DB_PORT sets the loopback port (default 5573). Arguments are names of tests to run instead of all.
set -eu
root="$(cd "$(dirname "$0")/../.." && pwd)"
port="${PAS_DB_PORT:-5573}"
. "$root/scripts/throwaway-postgres.sh"
throwaway_postgres pas-database "$port" pas pas_dev_password pas
cd "$root/modules/patient-administration-system"
DATABASE_URL="postgres://pas:pas_dev_password@127.0.0.1:$port/pas"
DB_URL="$DATABASE_URL"
export DATABASE_URL DB_URL
cargo run --locked --quiet -p patient-administration-system-migrations --bin pas-migrate -- up
if command -v cargo-nextest >/dev/null 2>&1; then
  cargo nextest run --workspace --locked --profile db --run-ignored only "$@"
else
  cargo test --workspace --locked --no-fail-fast -- --ignored --test-threads=1 "$@"
fi
