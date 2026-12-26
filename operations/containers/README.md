# Shared minimal container base images

This directory holds the version-controlled recipe for rebuilding the minimal Debian 13 (`trixie`) runtime base directly from signed Debian packages with `mmdebstrap` and `buildah`, without pulling from Docker Hub (`spec/containerization-with-podman/index.md`, `PD-2`).

## Packages

- API runtime base: `base-files`, `ca-certificates`, `libc6`, `libgcc-s1`
- UI runtime base (assembled during the UI build by `scripts/build-minimal-rootfs.sh`): adds `tzdata`, `libstdc++6`, `libatomic1`

Neither base includes shells, package managers, docs, or setuid/setgid binaries.

## Rebuild

On a Linux host with `mmdebstrap` and `buildah`:

```sh
sh operations/containers/base-images.sh https://deb.debian.org/debian localhost/ehr-minimal-debian:13
```

You can swap `https://deb.debian.org/debian` for any GPG-signed Debian snapshot mirror (`https://snapshot.debian.org/archive/debian/...`).

## Verification

1. Scan the resulting image with `sh scripts/scan-container-image.sh localhost/ehr-minimal-debian:13`.
2. Confirm no shell or package manager is present and that `USER` is numeric non-root (`10001:10001`).

## Security updates and ownership

The maintainer owns rebuilding and re-scanning this base whenever Debian publishes a security update to `libc6`, `ca-certificates`, `libgcc-s1`, `libstdc++6`, `libatomic1`, or `tzdata`.

## Not verified

`mmdebstrap` and `buildah` are not installed on the macOS development host where this recipe was written, so `base-images.sh` has not been executed end to end yet.
