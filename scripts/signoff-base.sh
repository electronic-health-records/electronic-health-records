#!/bin/sh
# The commit a push's hazard sign-offs are compared with (AD-12, the `hazard-signoff` job of ci.yml).
#
#   gh run list ... --event push --status success --json headSha -q '.[].headSha' | sh scripts/signoff-base.sh
#
# Reads the commits whose push passed CI, newest first, and prints the first that HEAD descends from (HEAD itself
# counts). Not the commit before the push: after a refused sign-off that is the refused commit, and a cancelled run
# checked nothing. With none, as in a new repository or after its history was rewritten, prints the first commit of
# all, where nobody is listed yet, so every sign-off since is refused and none is skipped.
set -eu
while IFS= read -r sha; do
  if git merge-base --is-ancestor "$sha" HEAD 2>/dev/null; then
    echo "$sha"
    exit 0
  fi
done
git rev-list --max-parents=0 HEAD | tail -1
