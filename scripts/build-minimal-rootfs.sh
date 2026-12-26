#!/bin/sh
# Assemble a minimal Debian 13 (trixie) runtime rootfs for FROM scratch images (PD-2).
#
#   scripts/build-minimal-rootfs.sh <dest> <pkg1> [pkg2 ...]
#
# Uses signed Debian packages from /offline-cache/debs/*.deb when present (for network-disabled
# builds), otherwise downloads them via apt-get download. Extracts base-files first so merged-usr
# symlinks (/lib -> usr/lib, /lib64 -> usr/lib64, etc.) exist before library packages unpack.
# Writes minimal /etc/{passwd,group,nsswitch.conf}, Mozilla CA bundle, /tmp (1777), and a stripped
# /var/lib/dpkg/status so Trivy can inspect OS packages. Leaves out shells, package managers, docs,
# and setuid/setgid bits.
set -eu

dest="${1:?usage: build-minimal-rootfs.sh <dest> <pkg1> [pkg2 ...]}"
shift
[ "$#" -ge 1 ] || { echo "build-minimal-rootfs: specify at least one package" >&2; exit 2; }

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
debs="$work/debs"
mkdir -p "$debs" "$dest"

if [ -d /offline-cache/debs ] && [ -n "$(find /offline-cache/debs -maxdepth 1 -name '*.deb' -print -quit)" ]; then
  echo "build-minimal-rootfs: using cached .deb packages from /offline-cache/debs"
  for pkg in "$@"; do
    match="$(find /offline-cache/debs -maxdepth 1 -name "${pkg}_*.deb" | sort | head -n 1)"
    if [ -z "$match" ]; then
      echo "build-minimal-rootfs: missing offline package for '$pkg' in /offline-cache/debs" >&2
      exit 1
    fi
    cp "$match" "$debs/"
  done
else
  apt-get update -qq
  (cd "$debs" && apt-get download -qq "$@")
fi

# Extract base-files first so merged-usr symlinks are established before other packages unpack.
base_deb="$(find "$debs" -maxdepth 1 -name 'base-files_*.deb' | head -n 1 || true)"
if [ -n "$base_deb" ]; then
  dpkg-deb -x "$base_deb" "$dest"
fi
for deb in "$debs"/*.deb; do
  [ "$deb" = "$base_deb" ] && continue
  dpkg-deb -x "$deb" "$dest"
done

# Ensure merged-usr symlinks exist even if base-files package layout differs across architectures.
for d in lib lib64 bin sbin; do
  if [ -d "$dest/usr/$d" ] && [ ! -e "$dest/$d" ]; then
    ln -s "usr/$d" "$dest/$d"
  fi
done

# Minimal identity and NSS configuration (no login shells).
mkdir -p "$dest/etc" "$dest/tmp" "$dest/var/lib/dpkg" "$dest/etc/ssl/certs"
chmod 1777 "$dest/tmp"
cat >"$dest/etc/passwd" <<'EOF'
root:x:0:0:root:/nonexistent:/sbin/nologin
ehr:x:1000:1000:ehr-ui:/app:/sbin/nologin
ehrsvc:x:10001:10001:ehr-service:/app:/sbin/nologin
nobody:x:65534:65534:nobody:/nonexistent:/sbin/nologin
EOF
cat >"$dest/etc/group" <<'EOF'
root:x:0:
ehr:x:1000:
ehrsvc:x:10001:
nogroup:x:65534:
EOF
cat >"$dest/etc/nsswitch.conf" <<'EOF'
passwd: files
group: files
hosts: files dns
EOF

# Concatenate Mozilla CA roots into /etc/ssl/certs/ca-certificates.crt if ca-certificates was included.
if [ -d "$dest/usr/share/ca-certificates/mozilla" ]; then
  find "$dest/usr/share/ca-certificates/mozilla" -name '*.crt' | sort | xargs cat >"$dest/etc/ssl/certs/ca-certificates.crt"
  ln -sf /etc/ssl/certs/ca-certificates.crt "$dest/etc/ssl/cert.pem"
fi

# Stripped dpkg status file (with /etc/os-release from base-files) for Trivy OS package scanning.
: >"$dest/var/lib/dpkg/status"
for deb in "$debs"/*.deb; do
  dpkg-deb -f "$deb" Package Status Priority Section Architecture Version Source Depends Pre-Depends >>"$dest/var/lib/dpkg/status"
  printf 'Status: install ok installed\n\n' >>"$dest/var/lib/dpkg/status"
done
# Deduplicate any duplicate Status lines inserted above by keeping only the last installed status.
python3 - "$dest/var/lib/dpkg/status" <<'EOF' 2>/dev/null || true
import pathlib, sys
p = pathlib.Path(sys.argv[1])
stanzas = []
for raw in p.read_text(encoding="utf-8").strip().split("\n\n"):
    lines = [l for l in raw.splitlines() if not l.startswith("Status: ")]
    lines.insert(1, "Status: install ok installed")
    stanzas.append("\n".join(lines))
p.write_text("\n\n".join(stanzas) + "\n", encoding="utf-8")
EOF
# If python3 is absent in the builder image, normalize Status lines via awk.
if grep -c '^Status:' "$dest/var/lib/dpkg/status" | grep -qv "^$(grep -c '^Package:' "$dest/var/lib/dpkg/status")$"; then
  awk '/^Status:/{if(seen)next;seen=1;print "Status: install ok installed";next}/^$/{seen=0}{print}' "$dest/var/lib/dpkg/status" >"$work/status"
  mv "$work/status" "$dest/var/lib/dpkg/status"
fi

# Drop docs, manuals, info pages, lintian overrides, shells, and package managers.
rm -rf "$dest/usr/share/doc" "$dest/usr/share/man" "$dest/usr/share/info" "$dest/usr/share/lintian" \
       "$dest/var/cache" "$dest/var/lib/apt" "$dest/etc/apt"
for forbidden in bin/sh bin/bash bin/dash usr/bin/sh usr/bin/bash usr/bin/dash \
                 usr/bin/apt usr/bin/apt-get usr/bin/apt-cache usr/bin/dpkg usr/bin/dpkg-deb \
                 sbin/apk usr/bin/apk; do
  rm -f "$dest/$forbidden"
done

# Strip all setuid and setgid bits.
find "$dest" -type f -perm /6000 -exec chmod a-s {} + 2>/dev/null || true

# Verify no shell or package manager remains in the rootfs.
for forbidden in bin/sh bin/bash bin/dash usr/bin/sh usr/bin/bash usr/bin/dash \
                 usr/bin/apt usr/bin/apt-get usr/bin/dpkg usr/bin/dpkg-deb; do
  if [ -e "$dest/$forbidden" ]; then
    echo "build-minimal-rootfs: forbidden binary present: $forbidden" >&2
    exit 1
  fi
done
echo "build-minimal-rootfs: assembled $dest with $(grep -c '^Package:' "$dest/var/lib/dpkg/status") packages"
