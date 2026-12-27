#!/usr/bin/env python3
"""Check a CycloneDX SBOM of a container image (NA-16).

    scripts/check-image-sbom.py [--arch amd64|arm64] image.cdx.json

With `--arch`, it also fails unless the system packages are that architecture's (or for every architecture), so that a
scanner that read another platform of the same image is caught (HO-15).

Fails (exit 1) unless the file is CycloneDX, names the operating system of the image, and lists at least one of its
system packages (a purl of type deb, rpm or apk). It prints what it found. It cannot tell whether a package is missing:
the scanner reads the image's package database, and a file copied in by hand is in no database.
"""
import json
import sys

SYSTEM = ("pkg:deb/", "pkg:rpm/", "pkg:apk/")


# What each platform's packages are called by the distributions, and what belongs to every platform.
ARCHES = {"amd64": {"amd64", "x86_64"}, "arm64": {"arm64", "aarch64"}}
EVERY_ARCH = {"all", "noarch"}


def arch_of(purl: str) -> str:
    """The `arch` qualifier of a package URL, or "" when it has none."""
    for pair in purl.partition("?")[2].split("&"):
        key, _, value = pair.partition("=")
        if key == "arch":
            return value
    return ""


def arch_problems(packages: list[dict], arch: str) -> list[str]:
    """What shows that these are not the packages of `arch`."""
    named = {arch_of(str(c.get("purl", ""))) for c in packages}
    found = []
    wrong = sorted(named - ARCHES[arch] - EVERY_ARCH)
    if wrong:
        found.append(f"packages that are not {arch}'s: arch {', '.join(w or '(none)' for w in wrong)}")
    if not named & ARCHES[arch]:
        found.append(f"no package built for {arch}")
    return found


def problems(sbom: dict, arch: str | None = None) -> tuple[list[str], str]:
    """What is wrong with the SBOM, and a line saying what is in it."""
    found = []
    if sbom.get("bomFormat") != "CycloneDX":
        found.append("not a CycloneDX document")
    components = sbom.get("components") or []
    systems = [c for c in components if c.get("type") == "operating-system"]
    packages = [c for c in components if str(c.get("purl", "")).startswith(SYSTEM)]
    if not systems:
        found.append("no operating-system component: the image's base was not recognised")
    if not packages:
        found.append("no system package (deb, rpm or apk)")
    if arch and packages:
        found += arch_problems(packages, arch)
    named = ", ".join(f"{c.get('name')} {c.get('version', '')}".strip() for c in systems) or "none"
    return found, f"{len(components)} components: operating system {named}, {len(packages)} system packages"


def main(argv: list[str]) -> int:
    """Check the file named, and say what it holds."""
    arch = None
    if argv[:1] == ["--arch"]:
        arch = argv[1] if len(argv) > 1 else ""
        argv = argv[2:]
    if len(argv) != 1 or (arch is not None and arch not in ARCHES):
        print("usage: check-image-sbom.py [--arch amd64|arm64] image.cdx.json", file=sys.stderr)
        return 2
    try:
        sbom = json.load(open(argv[0], encoding="utf-8"))
    except (OSError, ValueError) as e:
        print(f"{argv[0]}: cannot read: {e}")
        return 1
    found, summary = problems(sbom, arch)
    print(f"{argv[0]}: {summary}")
    for p in found:
        print(f"{argv[0]}: {p}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
