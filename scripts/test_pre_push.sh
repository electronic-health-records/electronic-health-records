#!/bin/sh
# Checks for the pre-push hook (LC-5) and ci-local.sh's EHR_CI_ONLY. The hook's choice of projects is tested in a
# throwaway repository with EHR_PRE_PUSH_DRY_RUN=1. Cache tests log each invocation of a fake gate runner.
# The real run (a badly formatted Rust file stopped before the push) is in spec/local-ci.md, done by hand.
set -eu
# It runs inside the hook too (as the docs-hooks gate), where git and the hook have set these.
unset EHR_CI_ALLOW_SKIP EHR_CI_KEEP_CACHE FAKE_FAIL
unset EHR_CI_ONLY EHR_PRE_PUSH_DRY_RUN EHR_PRE_PUSH_MODE EHR_PRE_PUSH_STAMP EHR_PRE_PUSH_NO_CACHE EHR_PRE_PUSH_RUNNER EHR_SMOKE_SCRIPT_TESTS 2>/dev/null || true
# Every variable that names a repository, so that `git config` below cannot reach the real one. This test's name and
# unsigned commits were found in the real settings on 2026-11-25; how they got there was not reproduced.
# shellcheck disable=SC2046 # Each Git variable name is a separate argument.
unset $(git rev-parse --local-env-vars) 2>/dev/null || true
root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
fails=0

check() { # what, expected, actual
  if [ "$2" = "$3" ]; then
    echo "ok: $1"
  else
    echo "FAIL: $1: expected '$2', got '$3'" >&2
    fails=$((fails + 1))
  fi
}

repo="$work/repo"
git init -q -b main "$repo"
cd "$repo"
# Nothing below may reach another repository's settings.
[ "$(git rev-parse --absolute-git-dir)" = "$(pwd -P)/.git" ] || { echo "not in the throwaway repository" >&2; exit 1; }
git config user.email test@example.invalid
git config user.name test
git config commit.gpgsign false
mkdir -p .githooks scripts
cp "$root/.githooks/pre-push" .githooks/pre-push
cp "$root/scripts/ci-changes.sh" scripts/ci-changes.sh
cp "$root/scripts/pre-push-fingerprint.py" scripts/pre-push-fingerprint.py

commit() { # path, message
  mkdir -p "$(dirname "$1")"
  echo "$2" >>"$1"
  git add "$1"
  git commit -q -m "$2"
  git rev-parse HEAD
}

echo .private-identifiers.local >.gitignore
printf '\000base' >fixture.bin
git add .gitignore fixture.bin .githooks/pre-push scripts/ci-changes.sh scripts/pre-push-fingerprint.py
base="$(commit README.md base)"
git update-ref refs/remotes/origin/main "$base"
docs="$(commit tasks.md docs)"
matcher="$(commit electronic-health-record-matcher-with-rust/src/lib.rs matcher)"
ui="$(commit electronic-health-record-ui-with-svelte/src/app.ts ui)"
service="$(commit electronic-health-record-service-with-rust/src/app.rs service)"
toolchain="$(commit rust-toolchain.toml toolchain)"
swift="$(commit electronic-health-record-mobile-app-with-swift/Package.swift swift)"
kotlin="$(commit electronic-health-record-mobile-app-with-kotlin/app/build.gradle.kts kotlin)"
lily="$(commit scripts/fetch-lily.sh lily)"
cpw="$(commit modules/care-pathway/entity-ref-with-rust/src/lib.rs cpw)"
mods="$(commit modules/laboratory/src/lib.rs mods)"
svc_changelog="$(commit electronic-health-record-service-with-rust/CHANGELOG.md svc-changelog)"
sec_md="$(commit SECURITY.md sec-md)"
zero=0000000000000000000000000000000000000000

projects() { # stdin lines for the hook
  EHR_PRE_PUSH_DRY_RUN=1 sh .githooks/pre-push origin https://example.invalid/repo.git
}

check "documents only" "docs" "$(echo "refs/heads/main $docs refs/heads/main $base" | projects)"
check "service changelog alone is docs only" "docs" "$(echo "refs/heads/main $svc_changelog refs/heads/main $mods" | projects)"
check "SECURITY.md selects service, ui and docs" "service ui docs" "$(echo "refs/heads/main $sec_md refs/heads/main $svc_changelog" | projects)"
check "matcher" "matcher service docs" "$(echo "refs/heads/main $matcher refs/heads/main $docs" | projects)"
check "matcher and ui" "matcher service ui docs" "$(echo "refs/heads/main $ui refs/heads/main $docs" | projects)"
check "service" "service docs" "$(echo "refs/heads/main $service refs/heads/main $ui" | projects)"
check "the toolchain pin is every Rust project's" "matcher rcm cds pas icu mods cpw service docs" \
  "$(echo "refs/heads/main $toolchain refs/heads/main $service" | projects)"
check "a new branch is compared with origin/main" "matcher rcm cds pas icu mods cpw service ui docs" \
  "$(echo "refs/heads/topic $toolchain refs/heads/topic $zero" | projects)"
check "the iOS app" "swift docs" "$(echo "refs/heads/main $swift refs/heads/main $toolchain" | projects)"
check "the Android app" "kotlin docs" "$(echo "refs/heads/main $kotlin refs/heads/main $swift" | projects)"
check "the Lily pin is both apps'" "swift kotlin docs" "$(echo "refs/heads/main $lily refs/heads/main $kotlin" | projects)"
check "a deleted branch checks nothing" "" "$(echo "(delete) $zero refs/heads/topic $service" | projects)"
check "nothing new checks nothing" "" "$(echo "refs/heads/main $service refs/heads/main $service" | projects)"
check "an unknown remote commit checks everything" "matcher rcm cds pas icu mods cpw service ui swift kotlin docs" \
  "$(echo "refs/heads/main $service refs/heads/main 1111111111111111111111111111111111111111" | projects)"
check "care pathway" "cpw docs" "$(echo "refs/heads/main $cpw refs/heads/main $lily" | projects)"
check "the small modules" "mods docs" "$(echo "refs/heads/main $mods refs/heads/main $cpw" | projects)"
check "two refs at once" "matcher service docs" \
  "$(printf '%s\n' "refs/heads/a $matcher refs/heads/a $docs" "refs/heads/b $service refs/heads/b $ui" | projects)"

# Mirror deduplication and delta execution tests (LC-23).
runs_log="$work/runs.log"
fake_runner="$work/fake_runner.sh"
cat >"$fake_runner" <<EOF
#!/bin/sh
printf '%s|%s\n' "\$1" "\${EHR_CI_ONLY:-}" >>"$runs_log"
[ "\${FAKE_FAIL:-0}" = "0" ]
EOF
chmod +x "$fake_runner"
stamp_file="$work/pre-push.stamp"

run_hook() { # remote_name remote_url base_sha local_sha [setting]
  printf 'refs/heads/main %s refs/heads/main %s\n' "$4" "$3" |
    env "${5:-FAKE_FAIL=0}" EHR_PRE_PUSH_RUNNER="sh $fake_runner" EHR_PRE_PUSH_STAMP="$stamp_file" \
    sh .githooks/pre-push "$1" "$2" >/dev/null 2>&1
}

# 1. Three consecutive pushes of the same commit (3 pushurls on origin): runner executes once.
: >"$runs_log"
rm -f "$stamp_file"
for url in https://github.invalid/r.git https://gitlab.invalid/r.git https://codefloe.invalid/r.git; do
  run_hook origin "$url" "$docs" "$matcher"
done
check "multi-mirror push runs gates only once" "1" "$(wc -l <"$runs_log" | tr -d ' ')"
check "default mode is --smoke with matcher docs" "--smoke|matcher service docs" "$(sed -n '1p' "$runs_log")"

# 2. A mirror at an older base commit requiring ui too runs only the missing delta (`ui`).
run_hook origin https://codefloe.invalid/r.git "$matcher" "$ui"
check "older-mirror push runs only missing delta" "2" "$(wc -l <"$runs_log" | tr -d ' ')"
check "delta run checks only ui" "--smoke|ui" "$(sed -n '2p' "$runs_log")"

# Check the calls made by this push alone. An empty expectation means a cache hit.
check_push() { # description, expected calls, optional setting and exit status
  : >"$runs_log"
  rc=0
  run_hook origin https://github.invalid/r.git "$docs" "$matcher" "${3:-}" || rc=$?
  check "$1" "${4:-0}|$2" "$rc|$(cat "$runs_log")"
}

smoke="--smoke|matcher service docs"
rm -f "$stamp_file"
check_push "failed runner exits 1" "$smoke" FAKE_FAIL=1 1
check "failed run writes no stamp" "no" "$([ -e "$stamp_file" ] && echo yes || echo no)"
check_push "retry after failure runs again" "$smoke"

rc=0
run_hook origin https://codefloe.invalid/r.git "$matcher" "$ui" FAKE_FAIL=1 || rc=$?
check "failed extra project blocks the push" "1" "$rc"
check_push "failed extra project invalidates the earlier pass" "$smoke"

echo "// change" >>README.md
check_push "dirty working tree invalidates stamp" "$smoke"
git checkout -- README.md
check_push "restoring the working tree invalidates stamp" "$smoke"
check_push "fast mode invalidates a smoke stamp" "--fast|matcher service docs" EHR_PRE_PUSH_MODE=fast
check_push "off skips runner" "" EHR_PRE_PUSH_MODE=off
check_push "smoke mode invalidates a fast stamp" "$smoke"
check_push "explicit bypass forces another run" "$smoke" EHR_PRE_PUSH_NO_CACHE=1
check_push "allowing skips reruns gates" "$smoke" EHR_CI_ALLOW_SKIP=1
check_push "strict checks cannot reuse a pass that allowed skips" "$smoke"
check_push "changing compiler cache policy reruns gates" "$smoke" EHR_CI_KEEP_CACHE=1
check_push "restoring compiler cache policy reruns gates" "$smoke"
check_push "enabling script tests reruns gates" "$smoke" EHR_SMOKE_SCRIPT_TESTS=1
check_push "restoring default script selection reruns gates" "$smoke"

# Same path, status and size, different bytes. Include a newline in an untracked path.
printf '\000edit' >fixture.bin
check_push "binary edit reruns gates" "$smoke"
printf '\000next' >fixture.bin
check_push "second binary edit reruns gates" "$smoke"
git config status.showUntrackedFiles no
untracked="new file
with newline"
echo first >"$untracked"
check_push "untracked file counts even when hidden by Git config" "$smoke"
check_push "unchanged untracked file permits reuse" ""
echo other >"$untracked"
check_push "second edit to an untracked file reruns gates" "$smoke"
chmod +x "$untracked"
check_push "untracked executable bit counts" "$smoke"
ln -s missing link
check_push "dangling symlink counts" "$smoke"
check_push "unchanged dangling symlink permits reuse" ""
ln -sf elsewhere link
check_push "retargeting a symlink reruns gates" "$smoke"
echo first >.private-identifiers.local
check_push "ignored local identifier rules count" "$smoke"
echo other >.private-identifiers.local
check_push "changed local identifier rules rerun gates" "$smoke"
check_push "unchanged inputs still permit reuse" ""

# A failed read must never yield a reusable partial fingerprint.
cp "$stamp_file" "$work/saved"
mkdir "$work/bin"
cat >"$work/bin/git" <<'EOF'
#!/bin/sh
if [ "$1" = status ] && [ "$2" = --porcelain=v1 ]; then
  printf ' M README.md\0'
  exit 1
fi
exec "$REAL_GIT" "$@"
EOF
chmod +x "$work/bin/git"
REAL_GIT="$(command -v git)"
export REAL_GIT
check_push "partial Git status forces a fresh run" "$smoke" "PATH=$work/bin:$PATH"
check "partial Git status writes no stamp" "unchanged" "$(cmp -s "$work/saved" "$stamp_file" && echo unchanged)"

mv .private-identifiers.local "$work/local-rules"
mkdir .private-identifiers.local
check_push "unhashable rules force a fresh run" "$smoke"
check_push "a partial fingerprint cannot be reused" "$smoke"

cd "$root"
check "EHR_CI_ONLY narrows --list" "matcher-fmt matcher-clippy matcher-clippy-arithmetic matcher-test matcher-doc service-checked-arithmetic matcher-bench coverage-matcher" \
  "$(EHR_CI_ONLY=matcher sh scripts/ci-local.sh --list | paste -sd' ' -)"
check "EHR_CI_ONLY unset lists every project's gates" "matcher-fmt rcm-fmt service-fmt ui-lint mobile-swift-test mobile-kotlin-test docs-links" \
  "$(sh scripts/ci-local.sh --list | grep -E '^(matcher-fmt|rcm-fmt|service-fmt|ui-lint|mobile-swift-test|mobile-kotlin-test|docs-links)$' | paste -sd' ' -)"
check "EHR_CI_ONLY narrows --list to the iOS apps" "mobile-swift-test mobile-swift-pas-test mobile-swift-build mobile-swift-pas-build" \
  "$(EHR_CI_ONLY=swift sh scripts/ci-local.sh --list | paste -sd' ' -)"
check "EHR_CI_ONLY narrows --list to the Android apps" "mobile-kotlin-test mobile-kotlin-pas-test mobile-kotlin-build mobile-kotlin-pas-build" \
  "$(EHR_CI_ONLY=kotlin sh scripts/ci-local.sh --list | paste -sd' ' -)"
status=0
EHR_CI_ONLY=bogus sh scripts/ci-local.sh --fast >/dev/null 2>&1 || status=$?
check "an unknown project is refused" "64" "$status"

if [ "$fails" -ne 0 ]; then
  echo "$fails check(s) failed" >&2
  exit 1
fi
echo "all pre-push checks passed"
