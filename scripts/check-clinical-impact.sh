#!/bin/sh
# A change labelled `clinical-impact` must touch the hazard log (task AS-1).
#   sh scripts/check-clinical-impact.sh <base-ref>     e.g. origin/main
# It lists the files changed between the base and HEAD and fails unless the hazard log is among them.
# A change to the clinical decision support module alone is held to that module's own hazard log instead.
# The label is checked by the workflow; this script only answers "did the log change?".
set -eu
base=${1:?usage: check-clinical-impact.sh <base-ref>}
log=governance/clinical-safety/hazard-log.csv
module=modules/clinical-decision-support
changed=$(git diff --no-renames --name-only "$base"...HEAD)
if [ -n "$changed" ] && ! printf '%s\n' "$changed" | grep -qv "^$module/"; then
  log=$module/$log
fi
if printf '%s\n' "$changed" | grep -qx "$log"; then
  echo "ok: $log is part of this change"
else
  echo "A change labelled clinical-impact must update $log (add or revise the hazard it touches)." >&2
  exit 1
fi
