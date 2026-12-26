#!/bin/sh
# Scan a container image with Trivy using non-Google GHCR databases, verify CycloneDX SBOM coverage,
# and enforce vulnerability policy via governance/container-vuln-exceptions.csv (PD-4).
#
#   sh scripts/scan-container-image.sh <image-ref> <image-scope-name> [output-dir]
set -eu

image="${1:?usage: scan-container-image.sh <image-ref> <image-scope-name> [output-dir]}"
scope="${2:?usage: scan-container-image.sh <image-ref> <image-scope-name> [output-dir]}"
root="$(cd "$(dirname "$0")/.." && pwd)"
outdir="${3:-$root/target/container-scan/$scope}"
mkdir -p "$outdir"

command -v trivy >/dev/null 2>&1 || { echo "scan-container-image: trivy is required" >&2; exit 2; }

# Default to non-Google GHCR repositories from governance/container-supply-chain.csv (spec/containerization-with-podman/index.md).
csv_ref() {
  python3 - "$root/governance/container-supply-chain.csv" "$1" <<'EOF'
import csv, sys
with open(sys.argv[1], encoding="utf-8", newline="") as fh:
    for row in csv.DictReader(fh):
        if row.get("id") == sys.argv[2]:
            print(row["reference"])
            sys.exit(0)
sys.exit(f"missing {sys.argv[2]} in {sys.argv[1]}")
EOF
}
export TRIVY_DB_REPOSITORY="${TRIVY_DB_REPOSITORY:-$(csv_ref DB-01)}"
export TRIVY_JAVA_DB_REPOSITORY="${TRIVY_JAVA_DB_REPOSITORY:-$(csv_ref DB-02)}"

sbom="$outdir/$scope.cdx.json"
report="$outdir/$scope.trivy.json"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

# Export to oci-dir so Trivy works cleanly with rootless Podman images without a Docker socket.
ocidir="$work/image-oci"
podman save --format oci-dir -o "$ocidir" "$image"

trivy image --input "$ocidir" --format cyclonedx --output "$sbom"
python3 "$root/scripts/check-image-sbom.py" "$sbom"

trivy image --input "$ocidir" --scanners vuln --list-all-pkgs --format json --output "$report"
python3 "$root/scripts/check-image-vulns.py" "$report" --image-name "$scope"

echo "scan-container-image: $image ($scope) passed SBOM and vulnerability checks ($outdir)"
