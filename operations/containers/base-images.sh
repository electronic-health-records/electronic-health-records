#!/bin/sh
# Shared minimal Debian 13 (trixie) base image recipe built with mmdebstrap + Buildah (PD-2).
# Requires: mmdebstrap, buildah, and a signed Debian mirror (no Docker Hub required).
#
#   sh operations/containers/base-images.sh [debian-mirror] [output-tag]
#
# Security updates: maintainer owns rebuilding this base when Debian publishes security updates
# (see operations/containers/README.md).
set -eu

mirror="${1:-https://deb.debian.org/debian}"
tag="${2:-localhost/ehr-minimal-debian:13}"
suite="trixie"
packages="base-files,ca-certificates,libc6,libgcc-s1"

command -v mmdebstrap >/dev/null 2>&1 || { echo "base-images: mmdebstrap is required" >&2; exit 2; }
command -v buildah >/dev/null 2>&1 || { echo "base-images: buildah is required" >&2; exit 2; }

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

mmdebstrap --variant=extract --include="$packages" \
  --customize-hook='rm -rf "$1/usr/share/doc" "$1/usr/share/man" "$1/usr/share/info" "$1/usr/share/lintian"' \
  --customize-hook='rm -f "$1/bin/sh" "$1/bin/bash" "$1/bin/dash" "$1/usr/bin/apt" "$1/usr/bin/apt-get" "$1/usr/bin/dpkg"' \
  --customize-hook='chmod 1777 "$1/tmp"' \
  "$suite" "$work/rootfs.tar" "$mirror"

ctr="$(buildah from scratch)"
trap 'buildah rm "$ctr" >/dev/null 2>&1 || true; rm -rf "$work"' EXIT
buildah add "$ctr" "$work/rootfs.tar" /
buildah config --user 10001:10001 --label "org.opencontainers.image.title=ehr-minimal-debian" \
  --label "org.opencontainers.image.version=13" "$ctr"
buildah commit --format oci "$ctr" "$tag"
echo "base-images: built $tag from $mirror ($suite)"
