# Containerization with Podman — this project

Implementation of [Containerization with Podman](index.md) (tasks `PD-1` to `PD-6`, building on `NV-3`, `NV-4` and `ER-8`).

**NOT FOR CLINICAL USE.** The images produced here are development and evaluation scaffolds. No image has been clinically validated or accredited.

## Summary

| Item | Requirement | What this project implements | Status |
| --- | --- | --- | --- |
| `PD-1` | Supply-chain independence | All base, builder, service, CI and helper images are fully qualified and pinned by SHA-256 digest with human-readable versions (`scripts/check-image-pins.py`, `scripts/check-containers.py`). `modules/care-pathway/ci/fluvio/Dockerfile` is renamed to `Containerfile`. `registry:2` is replaced with `ghcr.io/project-zot/zot-minimal:v2.1.15`, and `docker.io/prom/prometheus` with `quay.io/prometheus/prometheus:v3.16.0`. All images, tools, mirrors, vulnerability DBs, signing and IdP dependencies are catalogued in [governance/container-supply-chain.csv](../../governance/container-supply-chain.csv). | Done; Docker Hub and Google upstream dependencies remain flagged with rebuild/replacement paths |
| `PD-2` | Smallest practical runtime | API and UI images build onto `FROM scratch` via `scripts/build-minimal-rootfs.sh` (explicit Debian 13 package list, `base-files` first, minimal `/etc/{passwd,group,nsswitch.conf}`, Mozilla CA bundle, `/tmp` `1777`, stripped `/var/lib/dpkg/status` for Trivy OS scanning, no shells, no package managers, no setuid/setgid). API carries `/app/electronic-health-record`, `/app/packs` and `Cargo.lock`. UI carries `/usr/local/bin/node` only (no `npm`, `corepack`, or `tar`), built output and `pnpm-lock.yaml`. Shared Buildah + `mmdebstrap` base recipe lives in [operations/containers/](../../operations/containers/README.md). | Built and verified for UI; API runtime recipe ready |
| `PD-3` | Limit privileges | API runs as `USER 10001:10001`; UI and module images use explicit numeric non-root `USER <uid>:<gid>` and exec-form `ENTRYPOINT`/`CMD`/`HEALTHCHECK`. `electronic-health-record-ui-with-svelte/container-server.mjs` loads `EHR_*_FILE` secret mounts before importing `./build/handler.js`, allowing `operations/example-deployment/compose.yaml` to drop its `sh -ec` wrapper. Compose files add `pids_limit`, `mem_limit` and `cpus`, `read_only`, `cap_drop: [ALL]`, and `no-new-privileges`, while preserving `NV-3` literal `127.0.0.1` ports in `compose.yaml`. | Done |
| `PD-4` | Verify, scan and publish | `scripts/smoke-image.sh` enforces read-only rootfs, `cap-drop ALL`, `no-new-privileges`, resource limits, `/_health/ready` and graceful `SIGTERM` exit `0`, plus `--ui` mode. `scripts/scan-container-image.sh` runs Trivy using `ghcr.io/aquasecurity/trivy-db:2` / `trivy-java-db:1`, checks CycloneDX SBOM coverage (`scripts/check-image-sbom.py`), and enforces vulnerability policy (`scripts/check-image-vulns.py` + [governance/container-vuln-exceptions.csv](../../governance/container-vuln-exceptions.csv)). `scripts/oci-release-archive.sh` packs and verifies portable OCI release archives with SBOM, provenance JSON and `ssh-keygen -Y sign`/`verify` (`ehr-oci-release` namespace). | Scripts and unit tests done; weekly rescan workflow open |
| `PD-5` | Automated checks and CI gates | `scripts/check-containers.py` (with `--self-test`) enforces zero `Dockerfile`s, digest-pinned `FROM` lines, numeric non-root `USER`, exec-form commands, loopback dev/test compose ports and valid/unexpired supply-chain & exception CSVs. Wired as `docs-containers` and `container-scan` in `scripts/ci-local.sh` and `.github/workflows/ci.yml`. | Done |
| `PD-6` | Independence tests | `scripts/cache-container-inputs.sh` caches `.deb` packages and lock-pinned build inputs; `scripts/test-container-independence.sh` builds offline (`--build-context offline=... --network=none`), packs & signs an OCI archive with a throwaway SSH key, verifies against separately trusted `allowed_signers`, loads into Podman and runs `smoke-image.sh` without registry pulls. | UI verified locally (see below); clean-runner Docker/Google firewall test and full API offline build open |

## Runtime format and `HEALTHCHECK`

Release builds use `podman build --format oci`. Podman's OCI image format does not store Docker-style `HEALTHCHECK` instructions (compose files and Kubernetes probes declare their own health checks directly), so `Containerfile` `HEALTHCHECK` lines stay exec-form for tooling that reads them while compose and `scripts/smoke-image.sh` probe the service directly.

## Remaining external dependencies

Full inventory: [`governance/container-supply-chain.csv`](../../governance/container-supply-chain.csv).

- **Docker Hub (`docker.io`)**: `rust`, `debian`, `node`, `postgres`, `redis`, `caddy`, `ubuntu` and `infinyon/fluvio` are still pulled from `docker.io`. Replacing a mirror alone does not remove the dependency if rebuilding requires Docker Hub; each row lists a concrete rebuild/replacement path (Debian `mmdebstrap` + Buildah for base images, self-hosted `zot` registry, upstream release tarballs or distro packages).
- **Google (`dl.google.com`)**: Android Gradle/SDK downloads used by `mobile-kotlin-test` / `mobile-kotlin-build` (unrelated to the API/UI containers, flagged in the CSV for completeness).
- **GitHub (`ghcr.io`, Actions, Releases)**: CI, release attestation and `trivy-db` distribution. `scripts/oci-release-archive.sh` and `operations/release/by-hand.md` provide an independent SSH-signed portable OCI archive path that verifies with zero registry access.

## Vulnerability exceptions

Recorded in [`governance/container-vuln-exceptions.csv`](../../governance/container-vuln-exceptions.csv):

- `CV-01`: Debian 13 `libc6` `CVE-2026-146838` (`2.41-12+deb13u6`, HIGH, no upstream fix published yet; CP1255 `wcrtomb`/`wcsrtombs`). Expiry `2027-06-25`, owner `maintainer`.

## Verified locally (2026-12-26, `linux/arm64`)

- **UI `FROM scratch` build (`sh scripts/gates/container-ui.sh ehr-ui:local`)**: 430 MB image, 7 Debian 13.8 runtime packages (`base-files`, `ca-certificates`, `tzdata`, `libc6`, `libgcc-s1`, `libstdc++6`, `libatomic1`), `/usr/local/bin/node` `v26.15.1` only (no shells, `npm`, `corepack`, or `tar`), verified `chroot --userspec=1000:1000`.
- **UI scan (`EHR_CONTAINER_UI_IMAGE=ehr-ui:local sh scripts/gates/container-scan.sh ui`)**: CycloneDX SBOM reports 269 components (Debian 13.8, 7 system packages); Trivy vulnerability scan checked 2 targets, 268 packages, 32 vulnerabilities (0 fixable HIGH/CRITICAL, 1 unfixed HIGH excepted via `CV-01`).
- **UI smoke test (`sh scripts/smoke-image.sh --ui ehr-ui:local`)**: ready read-only with `cap-drop ALL`, `no-new-privileges`, `pids-limit 256`, `memory 512m`, `cpus 2`, UID `1000`, `EHR_SESSION_ENCRYPTION_KEY_FILE` secret mount, and `SIGTERM` exit `0`.
- **UI offline independence test (`sh scripts/test-container-independence.sh --ui`)**: cached Debian `.deb`s + `pnpm@11.21.0` tarball + pnpm store and metadata cache inside the pinned `node:26-slim` image, rebuilt with `--network=none --build-context offline=...`, packed and SSH-signed the OCI archive (`ehr-oci-release` namespace), verified signature, archive SHA-256 and all 7 OCI blobs against `allowed_signers`, deleted the local tag, loaded the archive back into Podman, and passed `smoke-image.sh --ui`.

## Not built / not verified

- Full offline API container build (`--all`) depends on pre-populating a complete Cargo vendor cache inside the Podman VM's ~16 GB free disk budget; `test-container-independence.sh` supports `--ui`, `--api`, and `--all`.
- Running on a clean VM with firewall rules blocking Docker and Google domains end to end has not been run yet.
- Multi-architecture (`linux/amd64` + `linux/arm64`) verification of every released image runs in `.github/workflows/release.yml`; local runs verify the host architecture only.
- Automated weekly rescan of already-published release images is recorded as follow-up in `tasks.md`.
- `operations/containers/base-images.sh` requires `buildah` and `mmdebstrap`, which are not installed on this macOS host and were not executed locally.
- Release provenance signing in `scripts/oci-release-archive.sh` uses OpenSSH `ssh-keygen -Y sign`/`verify` (independent keys); Sigstore/cosign and hardware-backed keys remain unconfigured.
