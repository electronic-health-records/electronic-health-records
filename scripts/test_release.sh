#!/bin/sh
# Checks for the release steps (CQ-57), with no registry and no GitHub: what stops a release, which tags it gets, what
# is copied where, and that release.yml gives the image a name in one job only, after the others.
set -eu
root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
fails=0
check() { # <what> <expected> <got>
  if [ "$2" != "$3" ]; then
    printf 'FAIL %s: expected [%s], got [%s]\n' "$1" "$2" "$3"
    fails=$((fails + 1))
  fi
}

# --- require-ci-ok.sh, with a gh that answers from a file
mkdir -p "$work/bin"
# shellcheck disable=SC2016 # the stubs expand these when they run
printf '#!/bin/sh\n[ -n "${GH_FAILS:-}" ] && exit 1\ncat "$GH_ANSWER"\n' >"$work/bin/gh"
# shellcheck disable=SC2016
printf '#!/bin/sh\necho "$*" >>"$SKOPEO_LOG"\n' >"$work/bin/skopeo"
chmod +x "$work/bin/gh" "$work/bin/skopeo"
one() { # <status> <conclusion> <started> [app] [name]
  c="\"$2\""
  [ "$2" = null ] && c=null
  printf '{"name":"%s","status":"%s","conclusion":%s,"started_at":"%s","app":{"slug":"%s"}}' \
    "${5:-ci-ok}" "$1" "$c" "$3" "${4:-github-actions}"
}
ci() { # <expected exit> <what> <check runs>
  printf '{"check_runs":[%s]}' "$3" >"$work/answer.json"
  code=0
  env PATH="$work/bin:$PATH" GH_REPO=o/r GH_ANSWER="$work/answer.json" sh "$root/scripts/require-ci-ok.sh" abc \
    >/dev/null 2>&1 || code=$?
  check "$2" "$1" "$code"
}
old=2026-01-01T00:00:00Z
new=2026-01-02T00:00:00Z
ci 0 "ci passed" "$(one completed success $old)"
ci 1 "no ci run" ""
ci 1 "ci failed" "$(one completed failure $old)"
ci 1 "ci cancelled" "$(one completed cancelled $old)"
ci 1 "ci skipped" "$(one completed skipped $old)"
ci 1 "ci still running" "$(one in_progress null $old)"
ci 1 "a newer failure" "$(one completed success $old),$(one completed failure $new)"
ci 0 "a newer success" "$(one completed success $new),$(one completed failure $old)"
ci 1 "another app's ci-ok" "$(one completed success $old other-app)"
ci 1 "another check" "$(one completed success $old github-actions lint)"
code=0
env PATH="$work/bin:$PATH" GH_REPO=o/r GH_FAILS=1 GH_ANSWER=/dev/null sh "$root/scripts/require-ci-ok.sh" abc \
  >/dev/null 2>&1 || code=$?
[ "$code" != 0 ] || check "gh fails" "not 0" "$code"

# --- release-versions.py (SF-5). An unrelated version may come first in either manifest.
mkdir -p "$work/api" "$work/matcher" "$work/ui"
printf '[package]\nversion = "0.14.0"\n' >"$work/matcher/Cargo.toml"
versions() { # <event> <ref> <api> <ui> <expected version or empty for refusal>
  printf '[workspace.package]\nversion = "1.2.3"\n[package]\nversion = "%s"\n' "$3" >"$work/api/Cargo.toml"
  printf '{\n  "config": {\n    "version": "1.2.3"\n  },\n  "version": "%s"\n}\n' "$4" >"$work/ui/package.json"
  code=0
  got=$(python3 "$root/scripts/release-versions.py" "$1" "$2" "$work/api" "$work/matcher" "$work/ui" 2>"$work/notice") || code=$?
  expected=0
  if [ -z "$5" ]; then expected=1; fi
  check "$1 $2 with API $3 and UI $4 exit" "$expected" "$code"
  check "$1 $2 with API $3 and UI $4 version" "$5" "$got"
}
versions push v1.2.4 1.2.4 1.2.4 1.2.4
check "matcher version is reported separately" 1 "$(grep -c 'matcher crate 0.14.0' "$work/notice")"
versions push v1.2.3 1.2.4 1.2.3 ""
versions push v1.2.3 1.2.3 1.2.4 ""
versions push v1.2.2 1.2.4 1.2.4 ""
versions push 1.2.4 1.2.4 1.2.4 ""
versions workflow_dispatch main 1.2.4 1.2.4 1.2.4
versions workflow_dispatch main 1.2.4 1.2.3 ""

# --- release-tags.sh, in a repository with its own tags
repo="$work/repo"
git init -q "$repo"
git -C "$repo" -c user.name=t -c user.email=t@example.invalid -c commit.gpgsign=false commit -q --allow-empty -m one
for t in v0.1.0 v0.1.2 v0.1.10 v0.2.0 v0.1.99-rc1; do
  git -C "$repo" -c tag.gpgsign=false -c tag.forceSignAnnotated=false tag "$t"
done
tags() { (cd "$repo" && sh "$root/scripts/release-tags.sh" "$1" abc 2>/dev/null | tr '\n' ' '); }
check "highest patch of its series" "0.1.10 sha-abc 0.1 " "$(tags 0.1.10)"
check "an older patch leaves 0.1 where it is" "0.1.3 sha-abc " "$(tags 0.1.3)"
check "a newer patch moves it" "0.1.11 sha-abc 0.1 " "$(tags 0.1.11)"
check "another series" "0.2.0 sha-abc 0.2 " "$(tags 0.2.0)"
for bad in 1.2 v1.2.3 1.2.3-rc1 1..3 1.2.3.4; do
  check "not a version: $bad" "" "$(tags "$bad")"
done

# --- release-publish.sh, with a skopeo that writes down what it was asked
d="sha256:0000000000000000000000000000000000000000000000000000000000000000"
publish() {
  : >"$work/skopeo.log"
  env SKOPEO="$work/bin/skopeo" SKOPEO_LOG="$work/skopeo.log" sh "$root/scripts/release-publish.sh" "$@" 2>/dev/null
}
publish digest 127.0.0.1:5000/ehr "$d" ghcr.io/o/r
check "by digest, to a digest, no tag" \
  "copy --all --preserve-digests --src-tls-verify=false --dest-tls-verify=true docker://127.0.0.1:5000/ehr@$d docker://ghcr.io/o/r@$d" \
  "$(cat "$work/skopeo.log")"
publish tag ghcr.io/o/r "$d" 0.1.0 0.1
check "each tag from the digest" \
  "docker://ghcr.io/o/r@$d docker://ghcr.io/o/r:0.1.0|docker://ghcr.io/o/r@$d docker://ghcr.io/o/r:0.1|" \
  "$(sed 's/.* \(docker:[^ ]* docker:[^ ]*\)$/\1/' "$work/skopeo.log" | tr '\n' '|')"
# CQ-66: two patches of one series promoted in the wrong order. 0.1.11 is tagged in git and promoted first; 0.1.10,
# which began earlier, is promoted after it, and `0.1` stays on the newer digest.
newer="sha256:1111111111111111111111111111111111111111111111111111111111111111"
git -C "$repo" -c tag.gpgsign=false -c tag.forceSignAnnotated=false tag v0.1.11
promote() { (cd "$repo" && publish promote ghcr.io/o/r "$@" | tr '\n' ' '); }
: >"$work/all.log"
check "the newer patch gets the series" "0.1.11 sha-new 0.1 " "$(promote "$newer" 0.1.11 new)"
cat "$work/skopeo.log" >>"$work/all.log"
check "the older one, promoted later, does not" "0.1.10 sha-old " "$(promote "$d" 0.1.10 old)"
cat "$work/skopeo.log" >>"$work/all.log"
check "0.1 was given once, to the newer digest" "docker://ghcr.io/o/r@$newer docker://ghcr.io/o/r:0.1" \
  "$(sed -n 's/.* \(docker:[^ ]* docker:[^ ]*:0\.1\)$/\1/p' "$work/all.log")"
code=0
(cd "$repo" && publish promote ghcr.io/o/r "$d" 1.2 abc) >/dev/null || code=$?
check "promote refuses what is not a version" 2 "$code"
check "and copies nothing" "" "$(cat "$work/skopeo.log")"
git -C "$repo" tag -d v0.1.11 >/dev/null
code=0
publish tag ghcr.io/o/r latest 0.1.0 || code=$?
check "not a digest" 2 "$code"
check "nothing copied" "" "$(cat "$work/skopeo.log")"

# --- release.yml: the order
yml="$root/.github/workflows/release.yml"
job() { awk -v j="  $1:" '$0 == j { on = 1; next } on && /^  [a-z]/ { exit } on' "$yml"; }
has() { job "$1" | grep -q -- "$2" && echo yes || echo no; }
check "verify checks package versions" yes "$(has verify 'python3 scripts/release-versions.py')"
check "verify requires ci-ok" yes "$(has verify 'sh scripts/require-ci-ok.sh')"
check "image starts it" yes "$(has image 'sh scripts/smoke-image.sh')"
# Each platform is built and started on a machine of its own, and the image is joined from those.
check "a machine for amd64" yes "$(has platform 'platform: amd64, runner: ubuntu-latest')"
check "a machine for arm64" yes "$(has platform 'platform: arm64, runner: ubuntu-.*-arm')"
check "each is built and started there" yes "$(has platform 'sh scripts/release-platform.sh build')"
# shellcheck disable=SC2016 # the script's own words
check "build starts it by its digest" 1 "$(grep -c 'smoke-image.sh" "$staging@$digest"' "$root/scripts/release-platform.sh")"
check "image waits for both" yes "$(has image 'needs: \[verify, platform, sbom\]')"
check "image joins them" yes "$(has image 'release-platform.sh join')"
check "nothing is emulated" 0 "$(grep -c 'qemu' "$yml" || true)"
for bad in "build s390x 1.2.3 abc $work/x" "build amd64" "join 1.2.3" "publish" ""; do
  code=0
  # shellcheck disable=SC2086 # several arguments
  env PODMAN=false SKOPEO=false sh "$root/scripts/release-platform.sh" $bad >/dev/null 2>&1 || code=$?
  check "refused: release-platform.sh $bad" 2 "$code"
done
# A rehearsal publishes nothing: every step that logs in, publishes or attests, and both last jobs, need a pushed tag.
guard="if: github.event_name == 'push'"
for step in 'name: Log in to GHCR' 'name: Publish by digest' 'attest-build-provenance@'; do
  check "needs a tag: $step" yes \
    "$(job image | grep -A1 -- "$step" | grep -qF -- "$guard" && echo yes || echo no)"
done
check "promote needs a tag" yes "$(job promote | grep -qF -- "$guard" && echo yes || echo no)"
check "release needs a tag" yes "$(job release | grep -qF -- "$guard" && echo yes || echo no)"
# check-image-platforms.py: the joined image holds what was started, and nothing else.
for p in amd64 arm64; do
  mkdir -p "$work/kept-$p"
  echo "$p" >"$work/kept-$p/platform"
  echo "sha256:$p" >"$work/kept-$p/digest"
done
joined() { # <expected exit> <what> <manifests>
  code=0
  printf '{"manifests":[%s]}' "$3" |
    python3 "$root/scripts/check-image-platforms.py" "$work/kept-amd64" "$work/kept-arm64" >/dev/null 2>&1 || code=$?
  check "$2" "$1" "$code"
}
m() { printf '{"digest":"sha256:%s","platform":{"os":"linux","architecture":"%s"}}' "$1" "$2"; }
joined 0 "both images that were started" "$(m arm64 arm64),$(m amd64 amd64)"
joined 1 "one is missing" "$(m amd64 amd64)"
joined 1 "one is another image" "$(m amd64 amd64),$(m other arm64)"
joined 1 "one is under the wrong platform" "$(m amd64 arm64),$(m arm64 amd64)"
joined 1 "one more than was started" "$(m amd64 amd64),$(m arm64 arm64),$(m other s390x)"
joined 1 "none" ""
check "image publishes by digest" yes "$(has image 'release-publish.sh digest')"
check "image attests" yes "$(has image 'attest-build-provenance')"
# The components are listed (NA-16): both Rust crates and the UI, each checked against its lock file, and none may be missing.
check "sbom lists the crates" yes "$(has sbom 'cargo cyclonedx --format json')"
# shellcheck disable=SC2016 # the workflow's own words
check "sbom checks the crates" yes "$(has sbom 'check-sbom.py "sbom/\$crate.cdx.json" "\$crate/Cargo.lock"')"
check "sbom lists the UI" yes "$(has sbom 'pnpm sbom --sbom-format cyclonedx')"
check "sbom checks the UI" yes "$(has sbom 'check-sbom.py.*pnpm-lock.yaml')"
check "sbom needs its files" yes "$(has sbom 'if-no-files-found: error')"
check "the release attaches them" yes "$(has release 'sbom/\*.cdx.json')"
# And the image's own layers, read from the image by its digest before it is public, checked, and attached.
# Each platform is listed, and checked, on its own (HO-15).
check "image reads each platform" yes "$(has image 'for arch in amd64 arm64; do')"
# shellcheck disable=SC2016 # the workflow's own words
check "image lists its layers" yes "$(has image 'trivy image --insecure --platform "linux/$arch" --format cyclonedx')"
# shellcheck disable=SC2016 # the workflow's own words
check "image scans each" yes "$(has image 'trivy image --insecure --platform "linux/$arch" --scanners vuln')"
# shellcheck disable=SC2016 # the workflow's own words
check "image checks the architecture" yes "$(has image 'check-image-sbom.py --arch "$arch"')"
# shellcheck disable=SC2016 # the workflow's own text, matched as written
check "image reads it by digest" yes "$(has image '"127.0.0.1:5000/ehr@$DIGEST"')"
check "trivy is pinned" yes "$(has image 'sha256sum -c -')"
# shellcheck disable=SC2016 # Match the literal workflow variable.
check "image checks it" yes "$(has image 'check-image-vulns.py "$report"')"
check "image keeps it" yes "$(has image 'name: image-sbom')"
check "the release attaches it" yes "$(has release 'name: image-sbom')"
# check-image-sbom.py: a real shape passes; no system package, or no operating system, fails.
printf '{"bomFormat":"CycloneDX","components":[{"type":"operating-system","name":"debian","version":"13"},{"type":"library","name":"libc6","purl":"pkg:deb/debian/libc6@2.41"}]}' >"$work/img.json"
code=0; python3 "$root/scripts/check-image-sbom.py" "$work/img.json" >/dev/null || code=$?
check "an image SBOM with its packages passes" 0 "$code"
printf '{"bomFormat":"CycloneDX","components":[{"type":"operating-system","name":"debian","version":"13"}]}' >"$work/img.json"
code=0; python3 "$root/scripts/check-image-sbom.py" "$work/img.json" >/dev/null || code=$?
check "an image SBOM with no package fails" 1 "$code"
printf '{"bomFormat":"CycloneDX","components":[{"type":"library","name":"libc6","purl":"pkg:deb/debian/libc6@2.41"}]}' >"$work/img.json"
code=0; python3 "$root/scripts/check-image-sbom.py" "$work/img.json" >/dev/null || code=$?
check "an image SBOM with no operating system fails" 1 "$code"
arches() { # <expected exit> <what> <--arch value> <arch of libc6, as a purl qualifier>
  printf '{"bomFormat":"CycloneDX","components":[{"type":"operating-system","name":"debian","version":"13"},{"type":"library","name":"ca-certificates","purl":"pkg:deb/debian/ca-certificates@1?arch=all"},{"type":"library","name":"libc6","purl":"pkg:deb/debian/libc6@2.41%s"}]}' "$4" >"$work/img.json"
  code=0; python3 "$root/scripts/check-image-sbom.py" --arch "$3" "$work/img.json" >/dev/null 2>&1 || code=$?
  check "$2" "$1" "$code"
}
arches 0 "the platform's own packages pass" arm64 '?arch=arm64&distro=debian-13'
arches 1 "another platform's packages fail" arm64 '?arch=amd64&distro=debian-13'
arches 1 "a package with no architecture fails" amd64 ''
arches 1 "only packages for every platform fail" amd64 '?arch=all'
arches 2 "an unknown platform is refused" s390x '?arch=s390x'
# Every check comes first, the FHIR validator's among them (AD-42).
check "promote waits" yes "$(has promote 'needs: \[verify, image, sbom, conformance, codeql-rust\]')"
# A push does not analyse Rust, so the release does, before the image gets a tag (AD-46).
check "codeql-rust analyses" yes "$(has codeql-rust 'github/codeql-action/analyze@')"
check "release waits" yes "$(has release 'needs: \[verify, image, sbom, promote, conformance\]')"
# Conformance evidence (OM-14): the validator runs for the release, the report is attached, and the notes say so.
check "conformance validates" yes "$(has conformance 'sh scripts/gates/fhir-validator.sh')"
check "conformance keeps the reports" yes "$(has conformance 'FHIR_VALIDATOR_REPORT_DIR')"
check "release attaches the report" yes "$(has release 'cdx.json conformance/conformance-report.md')"
check "release notes name it" yes "$(has release 'release-conformance-note.sh')"
check "one place tags" 1 "$(grep -c 'release-publish.sh \(tag\|promote\)' "$yml")"
check "and it is promote" yes "$(has promote 'release-publish.sh promote')"
# CQ-66: one promotion at a time for a series, and the tags are worked out then, from every tag as it stands then.
# shellcheck disable=SC2016 # the workflow's own words
check "promote takes turns by series" yes "$(has promote 'group: release-promote-${{ needs.verify.outputs.series }}')"
check "and none is cancelled" yes "$(has promote 'cancel-in-progress: false')"
check "promote fetches the tags" yes "$(has promote 'fetch-tags: true')"
check "verify hands on no tags" 0 "$(grep -c 'outputs.tags' "$yml" || true)"
# Every push by podman is in release-platform.sh, into the runner's own registry.
check "no podman push here" 0 "$(grep -c 'podman.* push' "$yml" || true)"
# shellcheck disable=SC2016 # the script's own words
check "two pushes there" 2 "$(grep -c '$podman .*push' "$root/scripts/release-platform.sh")"
check "staging is this machine" 1 "$(grep -c '^staging="127.0.0.1:5000/ehr"$' "$root/scripts/release-platform.sh")"
# shellcheck disable=SC2016 # the script's own words
check "and both go to it" 2 \
  "$(sed -e ':a' -e '/\\$/{N; s/\\\n//; ba' -e '}' "$root/scripts/release-platform.sh" | grep '$podman .*push' | grep -c '"docker://$staging:')"
check "nothing else copies" 0 "$(grep -c 'skopeo copy' "$yml" || true)"

# --- conformance-report.sh and release-conformance-note.sh
mkdir -p "$work/kept" "$work/none"
printf 'result: pass\nfiles: a.json b.json\n\nSuccess: 0 errors\n' >"$work/kept/r4-base.txt"
code=0
sh "$root/scripts/conformance-report.sh" "$work/kept" 9.9.9 >"$work/report.md" || code=$?
check "report passes" 0 "$code"
check "report row" "| r4-base | pass | 2 |" "$(grep '^| r4-base' "$work/report.md")"
check "report names what is not run" 1 "$(grep -c 'Inferno' "$work/report.md")"
printf 'result: fail\nfiles: c.json\n\nError @ x\n' >"$work/kept/r5-base.txt"
code=0
sh "$root/scripts/conformance-report.sh" "$work/kept" 9.9.9 >/dev/null || code=$?
check "a failed check fails the report" 1 "$code"
code=0
sh "$root/scripts/conformance-report.sh" "$work/none" 9.9.9 >"$work/empty.md" || code=$?
check "no output fails the report" 1 "$code"
check "and says so" 1 "$(grep -c 'not evidence of conformance' "$work/empty.md")"
check "note with a report" 1 "$(sh "$root/scripts/release-conformance-note.sh" "$work/report.md" | grep -c 'attached as .report.md.')"
check "note with none" 1 "$(sh "$root/scripts/release-conformance-note.sh" "$work/missing.md" | grep -c 'no conformance report is attached')"

# --- check-image-vulns.py and oci-release-archive.sh (PD-4, PD-6)
check "vuln policy self-test" 0 "$(python3 "$root/scripts/check-image-vulns.py" --self-test >/dev/null && echo 0 || echo 1)"
oci_dir="$work/oci"
mkdir -p "$oci_dir/src/blobs/sha256" "$oci_dir/keys"
printf '{"imageLayoutVersion":"1.0.0"}' >"$oci_dir/src/oci-layout"
printf '{"schemaVersion":2,"manifests":[]}' >"$oci_dir/src/index.json"
printf 'synthetic-layer-data' >"$oci_dir/src/layer.bin"
layer_sha="$(python3 -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$oci_dir/src/layer.bin")"
mv "$oci_dir/src/layer.bin" "$oci_dir/src/blobs/sha256/$layer_sha"
tar -cf "$oci_dir/image.oci.tar" -C "$oci_dir/src" oci-layout index.json "blobs/sha256/$layer_sha"
archive_sha="$(python3 -c 'import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' "$oci_dir/image.oci.tar")"
printf '{"predicateType":"https://slsa.dev/provenance/v1","archive":"image.oci.tar","archive_sha256":"%s","revision":"abc"}\n' "$archive_sha" >"$oci_dir/provenance.json"
ssh-keygen -q -t ed25519 -N "" -C "release@electronic-health-records.invalid" -f "$oci_dir/keys/signer"
printf 'release@electronic-health-records.invalid %s\n' "$(cat "$oci_dir/keys/signer.pub")" >"$oci_dir/keys/allowed_signers"
ssh-keygen -q -Y sign -f "$oci_dir/keys/signer" -n ehr-oci-release "$oci_dir/provenance.json"
code=0; sh "$root/scripts/oci-release-archive.sh" verify "$oci_dir" "$oci_dir/keys/allowed_signers" >/dev/null 2>&1 || code=$?
check "signed OCI archive verifies" 0 "$code"
printf 'x' >>"$oci_dir/image.oci.tar"
code=0; sh "$root/scripts/oci-release-archive.sh" verify "$oci_dir" "$oci_dir/keys/allowed_signers" >/dev/null 2>&1 || code=$?
check "tampered OCI archive is refused" 1 "$code"

[ "$fails" -eq 0 ] || { echo "$fails release check(s) failed"; exit 1; }
echo "release checks passed"
