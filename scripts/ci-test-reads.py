#!/usr/bin/env python3
"""The tracked files that each project's code and tests name, for scripts/test_ci_changes.sh.

One line each: `<CI flag> <local project, or -> <path>`. The classifier must set that flag for a change to the path, and
name the local project too unless the path lies inside another project (the local run defers those censuses to CI).

It reads string literals, chains of `.join("..")` and the arguments of `join`/`resolve`, and takes the first place the
result exists: beside the source file, at its crate or package, at the project, and (for the record's own projects, or a
path with a directory in it) at the repository root. A path put together any other way is not seen.

    python3 scripts/ci-test-reads.py [ROOT]
"""

import pathlib
import posixpath
import re
import subprocess
import sys

RECORD = {
    "electronic-health-record-matcher-with-rust": ("rust", "matcher"),
    "electronic-health-record-service-with-rust": ("rust", "service"),
    "electronic-health-record-ui-with-svelte": ("ui", "ui"),
    "electronic-health-record-mobile-app-with-swift": ("swift", "swift"),
    "electronic-health-record-mobile-app-with-kotlin": ("kotlin", "kotlin"),
}
MODULES = {
    "revenue-cycle-management-service": "rcm",
    "clinical-decision-support": "cds",
    "patient-administration-system": "pas",
    "intensive-care-unit": "icu",
    "care-pathway": "cpw",
}
SOURCE = re.compile(r"\.(rs|ts|mjs|js|svelte|swift|kt)$")
MANIFESTS = ("Cargo.toml", "package.json", "Package.swift", "build.gradle.kts", "settings.gradle.kts")
STRING = re.compile(r'"([^"\n\\]{1,200})"|\'([^\'\n\\]{1,200})\'|`([^`\n\\$]{1,200})`')
JOINS = re.compile(r'(?:\.join\(\s*"[^"\n]*"\s*\)\s*)+')
ARGUMENTS = re.compile(r"\b(?:join|resolve)\(((?:[^()]|\([^()]*\))*)\)")
DOCUMENT = re.compile(r"\.(md|csv|feature|txt|hl7)$")
NAMED_AREA = re.compile(r"^(\.\./)*(spec|docs|agents|governance|locales|operations)(/|$)|^\.\./")


def literals(text):
    return [a or b or c for a, b, c in STRING.findall(text)]


def candidates(text):
    code = "\n".join(l for l in text.splitlines() if not l.lstrip().startswith(("//", "*", "/*")))
    found = set(literals(code))
    found.update("/".join(re.findall(r'"([^"]*)"', chain)) for chain in JOINS.findall(code))
    for arguments in ARGUMENTS.findall(code):
        parts = literals(arguments)
        if len(parts) > 1:
            found.add("/".join(parts))
    return {c for c in found if " " not in c and (DOCUMENT.search(c) or NAMED_AREA.search(c))}


def project(path):
    """(the project's directory, its CI flag, its local name), or None for what belongs to no project."""
    parts = path.split("/")
    if parts[0] in RECORD and len(parts) > 1:
        return (parts[0], *RECORD[parts[0]])
    if parts[0] == "modules" and len(parts) > 2:
        flag = "rust"
        if "-mobile-app-with-swift" in path:
            flag = "swift"
        if "-mobile-app-with-kotlin" in path:
            flag = "kotlin"
        return ("/".join(parts[:2]), flag, MODULES.get(parts[1], "mods"))
    return None


def reads(root):
    listed = subprocess.run(["git", "-C", str(root), "ls-files", "-z"], capture_output=True, check=True).stdout
    files = set(listed.decode().split("\0")) - {""}
    inside = {}
    for name in files:
        parent = posixpath.dirname(name)
        while parent:
            inside.setdefault(parent, []).append(name)
            parent = posixpath.dirname(parent)
    found = set()
    for source in sorted(files):
        owner = project(source)
        if not owner or not SOURCE.search(source) or not (root / source).is_file():
            continue
        top, flag, local = owner
        text = (root / source).read_text(encoding="utf-8", errors="replace")
        flags = [flag]
        if local == "service" and "#[ignore" in text:
            flags.append("service")
        crate = posixpath.dirname(source)
        while crate and not any(f"{crate}/{m}" in files for m in MANIFESTS):
            crate = posixpath.dirname(crate)
        named = set()
        for candidate in candidates(text):
            bases = [posixpath.dirname(source), crate, top]
            if top in RECORD or "/" in candidate:
                bases.append("")
            for base in bases:
                path = posixpath.normpath(posixpath.join(base, candidate))
                if path in files or path in inside:
                    named.add(path)
                    break
        for path in named:
            if path == top or any(other.startswith(path + "/") for other in named):
                continue  # the project itself, or a step on the way to a longer path
            targets = [path]
            if path in inside:  # a directory: the documents in it, not below it
                # A changelog or an agents' guide is not what a test goes to a directory for: it counts when named.
                targets = [
                    p for p in inside[path]
                    if posixpath.dirname(p) == path and DOCUMENT.search(p)
                    and posixpath.basename(p) not in ("CHANGELOG.md", "AGENTS.md")
                ]
            for target in targets:
                there = project(target)
                expected = local if there is None or there[0] == top else "-"
                found.update((f, expected, target) for f in flags)
    return sorted(found, key=lambda r: (r[2], r[0], r[1]))


def main(argv):
    root = pathlib.Path(argv[1] if len(argv) > 1 else __file__).resolve()
    if len(argv) < 2:
        root = root.parent.parent
    for line in reads(root):
        print(*line)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
