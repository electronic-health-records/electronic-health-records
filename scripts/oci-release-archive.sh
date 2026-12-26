#!/bin/sh
# Pack or verify a portable, SSH-signed OCI release archive with provenance and SBOM (PD-4, PD-6).
# Uses OpenSSH ssh-keygen -Y sign/verify (namespace: ehr-oci-release) — no hosted signing service.
#
#   sh scripts/oci-release-archive.sh pack <image-ref> <out-dir> <signing-key> [sbom.cdx.json]
#   sh scripts/oci-release-archive.sh verify <out-dir> <allowed-signers> [signer-principal]
set -eu

cmd="${1:-}"
NAMESPACE="ehr-oci-release"

hash_file() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  else
    shasum -a 256 "$1" | awk '{print $1}'
  fi
}

case "$cmd" in
  pack)
    image="${2:?usage: oci-release-archive.sh pack <image-ref> <out-dir> <signing-key> [sbom.cdx.json]}"
    outdir="${3:?missing out-dir}"
    key="${4:?missing signing-key}"
    sbom="${5:-}"
    mkdir -p "$outdir"
    archive="$outdir/image.oci.tar"
    podman save --format oci-archive -o "$archive" "$image"
    archive_sha="$(hash_file "$archive")"
    revision="$(git rev-parse HEAD 2>/dev/null || echo unknown)"
    built_at="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
    sbom_sha=""
    if [ -n "$sbom" ] && [ -f "$sbom" ]; then
      cp "$sbom" "$outdir/image.cdx.json"
      sbom_sha="$(hash_file "$outdir/image.cdx.json")"
    fi
    python3 - "$outdir/provenance.json" "$image" "$archive_sha" "$revision" "$built_at" "$sbom_sha" <<'EOF'
import json, pathlib, sys
out, image, archive_sha, revision, built_at, sbom_sha = sys.argv[1:]
doc = {
    "predicateType": "https://slsa.dev/provenance/v1",
    "image": image,
    "archive": "image.oci.tar",
    "archive_sha256": archive_sha,
    "revision": revision,
    "built_at": built_at,
    "sbom": "image.cdx.json" if sbom_sha else None,
    "sbom_sha256": sbom_sha or None,
    "builder": "podman-oci-archive",
}
pathlib.Path(out).write_text(json.dumps(doc, indent=2, sort_keys=True) + "\n", encoding="utf-8")
EOF
    # Sign provenance.json (which binds archive_sha256 and sbom_sha256) with the independent SSH key.
    rm -f "$outdir/provenance.json.sig"
    ssh-keygen -q -Y sign -f "$key" -n "$NAMESPACE" "$outdir/provenance.json"
    echo "oci-release-archive: packed and signed $outdir (archive sha256: $archive_sha)"
    ;;

  verify)
    outdir="${2:?usage: oci-release-archive.sh verify <out-dir> <allowed-signers> [signer-principal]}"
    signers="${3:?missing allowed-signers}"
    principal="${4:-release@electronic-health-records.invalid}"
    [ -f "$outdir/provenance.json" ] || { echo "oci-release-archive: missing provenance.json" >&2; exit 1; }
    [ -f "$outdir/provenance.json.sig" ] || { echo "oci-release-archive: missing provenance.json.sig" >&2; exit 1; }
    [ -f "$outdir/image.oci.tar" ] || { echo "oci-release-archive: missing image.oci.tar" >&2; exit 1; }
    ssh-keygen -Y verify -f "$signers" -I "$principal" -n "$NAMESPACE" \
      -s "$outdir/provenance.json.sig" <"$outdir/provenance.json" >/dev/null
    python3 - "$outdir" <<'EOF'
import hashlib, json, pathlib, sys, tarfile

outdir = pathlib.Path(sys.argv[1])
prov = json.loads((outdir / "provenance.json").read_text(encoding="utf-8"))
archive = outdir / prov["archive"]
got_sha = hashlib.sha256(archive.read_bytes()).hexdigest()
if got_sha != prov["archive_sha256"]:
    sys.exit(f"oci-release-archive: archive sha256 mismatch: expected {prov['archive_sha256']}, got {got_sha}")

if prov.get("sbom"):
    sbom_path = outdir / prov["sbom"]
    sbom_sha = hashlib.sha256(sbom_path.read_bytes()).hexdigest()
    if sbom_sha != prov.get("sbom_sha256"):
        sys.exit("oci-release-archive: sbom sha256 mismatch")

# Verify every content-addressed blob inside the OCI archive matches its sha256 digest filename.
blobs_checked = 0
with tarfile.open(archive, "r:*") as tf:
    names = set(tf.getnames())
    if "oci-layout" not in names or "index.json" not in names:
        sys.exit("oci-release-archive: archive missing oci-layout or index.json")
    for member in tf.getmembers():
        if member.isfile() and member.name.startswith("blobs/sha256/"):
            expected = member.name.split("/")[-1]
            data = tf.extractfile(member).read()
            actual = hashlib.sha256(data).hexdigest()
            if actual != expected:
                sys.exit(f"oci-release-archive: blob digest mismatch for {member.name}: got {actual}")
            blobs_checked += 1
if blobs_checked == 0:
    sys.exit("oci-release-archive: archive contains zero blobs/sha256 entries")
print(f"oci-release-archive: verified signature, archive sha256, and {blobs_checked} OCI blobs")
EOF
    ;;

  *)
    echo "usage: oci-release-archive.sh pack|verify ..." >&2
    exit 64
    ;;
esac
