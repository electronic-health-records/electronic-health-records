#!/bin/sh
# Cache pinned container build inputs (Debian 13 .debs, pnpm store, optional Cargo vendor) so builds
# can repeat with --network=none via `--build-context offline=<cache-dir>` (PD-6).
#
#   sh scripts/cache-container-inputs.sh [--ui|--api|--all] [cache-dir]
set -eu

target="${1:---ui}"
root="$(cd "$(dirname "$0")/.." && pwd)"
cache="${2:-$root/target/container-offline-cache}"
mkdir -p "$cache/debs"

ui_pkgs="base-files ca-certificates tzdata libc6 libgcc-s1 libstdc++6 libatomic1"
api_pkgs="base-files ca-certificates libc6 libgcc-s1"

cache_debs() {
  base_img="$1"
  shift
  podman run --rm -v "$cache/debs:/out:z" "$base_img" sh -eu -c "
    apt-get update -qq
    cd /out
    apt-get download -qq $*
  "
}

cache_ui() {
  node_img="$(sed -n 's/^FROM \(docker\.io\/library\/node:[^ ]*\) AS builder/\1/p' "$root/electronic-health-record-ui-with-svelte/Containerfile" | head -n 1)"
  cache_debs "$node_img" $ui_pkgs
  mkdir -p "$cache/pnpm-store" "$cache/pnpm-cache"
  pnpm_ver="$(sed -n 's/.*pnpm@\([0-9.]*\).*/\1/p' "$root/electronic-health-record-ui-with-svelte/Containerfile" | head -n 1)"
  # Pack pnpm tarball AND run pnpm fetch inside the pinned node image so arch-specific optional deps
  # and pnpm's offline metadata cache match the builder stage exactly.
  podman run --rm \
    -v "$cache:/out:z" \
    -v "$root/electronic-health-record-ui-with-svelte/package.json:/ui/package.json:ro,z" \
    -v "$root/electronic-health-record-ui-with-svelte/pnpm-lock.yaml:/ui/pnpm-lock.yaml:ro,z" \
    -v "$root/electronic-health-record-ui-with-svelte/pnpm-workspace.yaml:/ui/pnpm-workspace.yaml:ro,z" \
    -v "$root/electronic-health-record-ui-with-svelte/.npmrc:/ui/.npmrc:ro,z" \
    -w /ui "$node_img" sh -eu -c "
      cd /out && npm pack --silent 'pnpm@${pnpm_ver}' >/dev/null && mv 'pnpm-${pnpm_ver}.tgz' pnpm.tgz
      npm install --global --offline /out/pnpm.tgz >/dev/null
      cd /ui
      pnpm config set store-dir /out/pnpm-store
      pnpm config set cache-dir /out/pnpm-cache
      pnpm fetch --store-dir /out/pnpm-store --config.cache-dir=/out/pnpm-cache
    "
  echo "cache-container-inputs: cached UI .debs, pnpm@$pnpm_ver, pnpm store, and metadata cache in $cache"
}

cache_api() {
  rust_img="$(sed -n 's/^FROM \(docker\.io\/library\/rust:[^ ]*\) AS builder/\1/p' "$root/electronic-health-record-service-with-rust/Containerfile" | head -n 1)"
  cache_debs "$rust_img" $api_pkgs
  mkdir -p "$cache/vendor"
  (cd "$root/electronic-health-record-service-with-rust" && cargo vendor --locked "$cache/vendor" >/dev/null)
  echo "cache-container-inputs: cached API .debs and Cargo vendor in $cache"
}

case "$target" in
  --ui) cache_ui ;;
  --api) cache_api ;;
  --all) cache_ui; cache_api ;;
  *) echo "usage: cache-container-inputs.sh [--ui|--api|--all] [cache-dir]" >&2; exit 64 ;;
esac
