#!/usr/bin/env python3
"""A sentence that states a current version agrees with the manifest that holds it (EH-27).

A version belongs in one place, the manifest (`rust-toolchain.toml` for Rust). Where a document says it again as
the version now, this reads it and compares. Only wording that claims to be current is read, so history ("since
matcher 0.9.0") is left alone:

  the status line of the root AGENTS.md, ending "(crates.io)", and the minimum Rust beside it
  "Current version: vX", "(currently vX)" and "Detailed reference documentation for … **vX**": the nearest crate above
  "`name` is at vX": the crate of that name
  "service version X": the record's service
  an install snippet (`name = "X"`, `cargo add name@X`) of a crate here: it must accept the manifest's version
  "Rust X.Y.Z" in a guide, a README or a skill: the pinned toolchain

Changelogs, task lists, plans, audits, release notes and blog posts are history and are not read.

usage: check-versions.py [ROOT]     exit 0 when they agree, 1 otherwise
"""

import os
import re
import subprocess
import sys
import tomllib

SKIP_DIRS = {".git", "target", "node_modules", "vendor", ".build", ".svelte-kit"}
# The names the root status line uses for crates, where they are not the crate's own.
SHORT = {"Service": "electronic-health-record", "domain": "electronic-health-record-domain",
         "matcher": "electronic-health-record-matcher"}
X = r"(\d+\.\d+\.\d+)"
NEAREST = (re.compile(r"(?i)\bcurrent(?: shipped)? version:?\s*\*{0,2}v" + X),
           re.compile(r"(?i)\(currently \*{0,2}v" + X),
           re.compile(r"Detailed reference documentation for [^\n]*?\*\*v" + X + r"\*\*"))
SERVICE = re.compile(r"(?i)\bservice version \*{0,2}" + X)
NAMED = re.compile(r"`([a-z0-9-]+)` is at v" + X)
RUST = re.compile(r"\bRust\s+" + X)


def tracked(root):
    if os.path.exists(os.path.join(root, ".git")):
        out = subprocess.run(["git", "-C", root, "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
                             capture_output=True, check=True).stdout
        return [p for p in out.decode().split("\0") if p]
    found = []
    for base, dirs, files in os.walk(root):
        dirs[:] = [d for d in dirs if d not in SKIP_DIRS]
        found += [os.path.relpath(os.path.join(base, f), root) for f in files]
    return found


def read(root, path):
    with open(os.path.join(root, path), encoding="utf-8") as handle:
        return handle.read()


def manifests(root, files):
    """Each crate's version and minimum Rust, by directory, with what it takes from its workspace filled in."""
    loaded = {os.path.dirname(f) or ".": tomllib.loads(read(root, f))
              for f in files if os.path.basename(f) == "Cargo.toml" and os.path.isfile(os.path.join(root, f))}

    def value(directory, key):
        found = loaded[directory].get("package", {}).get(key)
        if not isinstance(found, dict):
            return found
        at = directory
        while True:
            shared = loaded.get(at, {}).get("workspace", {}).get("package", {}).get(key)
            if shared or at == ".":
                return shared
            at = os.path.dirname(at) or "."

    return {d: {"name": m["package"]["name"], "version": value(d, "version"), "rust": value(d, "rust-version")}
            for d, m in loaded.items() if "package" in m and os.path.basename(d) != "fuzz"}


def accepts(wanted, version):
    """Whether the requirement `wanted` (cargo's default, a caret) takes `version`."""
    low = [int(p) for p in wanted.split(".")]
    have = [int(p) for p in version.split("-")[0].split(".")]
    lead = next((i for i, p in enumerate(low) if p), len(low) - 1)
    return low + [0] * (3 - len(low)) <= have and have[:lead + 1] == low[:lead + 1]


def history(path):
    name = os.path.basename(path)
    return ("CHANGELOG" in name or name.startswith("tasks") or name == "plan.md" or "release" in name.lower()
            or "/audits/" in "/" + path or path.startswith("docs/blog/") or path.startswith("vendor/"))


def guide(path):
    """A file that tells somebody what to install now."""
    name, whole = os.path.basename(path), "/" + path
    return (name in ("AGENTS.md", "README.md", "SKILL.md") or "/AGENTS/" in whole or path.startswith("docs/compatibility/")
            or ("/skills/" in whole and "/locales/" in whole))


def check(root):
    files = tracked(root)
    crates = manifests(root, files)
    by_name = {c["name"]: c for c in crates.values()}
    toolchain = None
    if os.path.isfile(os.path.join(root, "rust-toolchain.toml")):
        toolchain = tomllib.loads(read(root, "rust-toolchain.toml"))["toolchain"]["channel"]
    names = "|".join(map(re.escape, sorted(by_name, key=len, reverse=True))) or "(?!)"
    snippets = (re.compile(r'^\s*(?:#\s*)?(%s)\s*=\s*(?:"|\{[^}]*\bversion\s*=\s*")\^?(\d+(?:\.\d+){0,2})"' % names),
                re.compile(r"cargo (?:add|install) (?:--[a-z-]+ )*(%s)(?:@| --version )(\d+(?:\.\d+){0,2})" % names))
    problems, count = [], 0

    def agree(where, what, said, held, good=None):
        nonlocal count
        count += 1
        if held is None:
            problems.append(f"{where}: says {what} {said}, and no manifest holds a version for it")
        elif not (said == held if good is None else good):
            problems.append(f"{where}: says {what} {said}, the manifest says {held}")

    for path in files:
        if not path.endswith((".md", ".txt")) or history(path) or not os.path.isfile(os.path.join(root, path)):
            continue
        lines = read(root, path).splitlines()
        above = os.path.dirname(path) or "."
        while above not in crates and above != ".":
            above = os.path.dirname(above) or "."
        near = crates.get(above, {})
        for number, line in enumerate(lines, 1):
            where = f"{path}:{number}"
            for pattern in NEAREST:
                for said in pattern.findall(line):
                    agree(where, near.get("name", "a version"), said, near.get("version"))
            for said in SERVICE.findall(line):
                name = SHORT["Service"]
                agree(where, name, said, by_name.get(name, {}).get("version"))
            for name, said in NAMED.findall(line):
                agree(where, name, said, by_name.get(name, {}).get("version"))
            for pattern in snippets:
                for name, said in pattern.findall(line):
                    held = by_name[name]["version"]
                    agree(where, name, said, held, held is not None and accepts(said, held))
            if toolchain and guide(path):
                for said in RUST.findall(line):
                    agree(where, "Rust", said, toolchain)

    if os.path.isfile(os.path.join(root, "AGENTS.md")):
        status = [(n, l) for n, l in enumerate(read(root, "AGENTS.md").splitlines(), 1) if "(crates.io)" in l]
        if not status:
            problems.append('AGENTS.md: no status line ending "(crates.io)" to check')
        for number, line in status:
            where = f"AGENTS.md:{number}"
            listed, rest = line.split("(crates.io)", 1)
            for part in listed.strip().split(", "):
                found = re.fullmatch(r"([A-Za-z0-9-]+) " + X, part.strip())
                if not found:
                    problems.append(f'{where}: "{part.strip()}" is not a name and a version')
                    continue
                name, said = found.groups()
                agree(where, name, said, by_name.get(SHORT.get(name, name), {}).get("version"))
            for pattern, name in ((r"(\d+\.\d+) for the services", SHORT["Service"]),
                                  (r"(\d+\.\d+) for the matcher", SHORT["matcher"])):
                for said in re.findall(pattern, rest):
                    agree(where, f"the minimum Rust of {name}", said, by_name.get(name, {}).get("rust"))
    return problems, count


def main(argv):
    root = os.path.abspath(argv[1] if len(argv) > 1 else os.path.join(os.path.dirname(__file__), ".."))
    problems, count = check(root)
    for line in problems:
        print(f"versions: {line}", file=sys.stderr)
    if problems:
        print(f"versions: {len(problems)} of {count} statements disagree", file=sys.stderr)
        return 1
    print(f"versions: {count} statements agree with their manifests")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
