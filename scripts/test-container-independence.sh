#!/bin/sh
# Container independence test (PD-6):
#   1. Cache pinned inputs (debs, pnpm store / Cargo vendor).
#   2. Build with `--build-context offline=<cache> --network=none`.
#   3. Pack & sign an OCI archive with a throwaway OpenSSH key.
#   4. Verify the archive against the separately trusted public key (allowed_signers).
#   5. Load the verified archive into Podman and run scripts/smoke-image.sh without pulling.
#
#   sh scripts/test-container-independence.sh [--ui|--api|--all]
set -eu

target="${1:---ui}"
root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
loaded_tags=""
cleanup() {
  for t in $loaded_tags; do
    podman rmi -f "$t" >/dev/null 2>&1 || true
  done
  rm -rf "$work"
}
trap cleanup EXIT INT TERM

mkdir -p "$work/cache" "$work/keys"
principal="release@electronic-health-records.invalid"
ssh-keygen -q -t ed25519 -N "" -C "$principal" -f "$work/keys/signer"
printf '%s %s\n' "$principal" "$(cat "$work/keys/signer.pub")" >"$work/keys/allowed_signers"

run_one() {
  kind="$1"
  containerfile="$2"
  tag="localhost/ehr-independence-$kind:$$"
  archive_dir="$work/archive-$kind"
  loaded_tags="$loaded_tags $tag"

  sh "$root/scripts/cache-container-inputs.sh" "--$kind" "$work/cache"
  podman build --format oci --network=none \
    --build-context "offline=$work/cache" \
    -f "$root/$containerfile" \
    -t "$tag" "$root"
  sh "$root/scripts/oci-release-archive.sh" pack "$tag" "$archive_dir" "$work/keys/signer"
  sh "$root/scripts/oci-release-archive.sh" verify "$archive_dir" "$work/keys/allowed_signers" "$principal"
  podman rmi -f "$tag" >/dev/null
  podman load -i "$archive_dir/image.oci.tar" >/dev/null
  if [ "$kind" = "ui" ]; then
    sh "$root/scripts/smoke-image.sh" --ui "$tag"
  else
    sh "$root/scripts/smoke-image.sh" "$tag"
  fi
  echo "test-container-independence: $kind passed (offline build + signed OCI archive + load + smoke)"
}

case "$target" in
  --ui) run_one ui electronic-health-record-ui-with-svelte/Containerfile ;;
  --api) run_one api electronic-health-record-service-with-rust/Containerfile ;;
  --all)
    run_one ui electronic-health-record-ui-with-svelte/Containerfile
    run_one api electronic-health-record-service-with-rust/Containerfile
    ;;
  *) echo "usage: test-container-independence.sh [--ui|--api|--all]" >&2; exit 64 ;;
esac
