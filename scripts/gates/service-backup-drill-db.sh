#!/bin/sh
# Gate service-backup-drill-db (H-086): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
#
# The database cases of the backup and restore drill's test (an altered row, a lost row, a disabled trigger, a
# sequence behind). They need PostgreSQL 19's own tools, which the runner does not have: docs-backup-drill runs the
# test there and skips them. Here the same test runs inside the pinned PostgreSQL image, which has the tools, with the
# repository mounted read-only, and fails if the database cases did not run. Needs podman.
set -eu
cd "$(dirname "$0")/../.."
image="$(sh scripts/image.sh postgres)"
# A fixed port inside the container: the image has no python3 to find a free one, and nothing else listens there.
code=0
out="$(podman run --rm --user postgres -v "$PWD":/repo:ro -w /repo -e EHR_CI_PG_PORT=5499 "$image" \
  sh scripts/test_backup_restore_drill.sh 2>&1)" || code=$?
printf '%s\n' "$out"
[ "$code" -eq 0 ] || exit "$code"
case "$out" in
  *"skipped the database checks"*)
    echo "service-backup-drill-db: the database cases did not run" >&2
    exit 1
    ;;
esac
