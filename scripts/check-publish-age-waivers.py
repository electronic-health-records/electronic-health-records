#!/usr/bin/env python3
"""Each waiver of the two-day publish age that leaves a trace is in the register (EH-28).

A `minimumReleaseAgeExclude` entry in a pnpm-workspace.yaml must be named in the register, and a changelog section that
uses an override spelling must have a register row with its date. A waiver that leaves neither is not seen.

usage: check-publish-age-waivers.py [ROOT]     exit 0 when all are listed, 1 otherwise
"""

import os
import re
import subprocess
import sys

REGISTER = "docs/security/publish-age-waivers.md"
SPELLINGS = re.compile(
    r"""PUBLISH_AGE=allow|min-publish-age="?0|minimum-release-age=0|\*\*(?:Cooldown|Approved) exception"""
    r"""|skip(?:s|ped|ping) (?:the )?(?:2-day |two-day )?(?:publish-age )?cooldown""", re.IGNORECASE)
DATE = re.compile(r"\d{4}-\d{2}-\d{2}")


def tracked(root):
    if os.path.exists(os.path.join(root, ".git")):
        out = subprocess.run(["git", "-C", root, "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
                             capture_output=True, check=True).stdout
        return [p for p in out.decode().split("\0") if p and os.path.isfile(os.path.join(root, p))]
    return [os.path.relpath(os.path.join(base, f), root) for base, _, files in os.walk(root) for f in files]


def lines(root, path):
    with open(os.path.join(root, path), encoding="utf-8") as handle:
        return handle.read().splitlines()


def excluded(text):
    """The entries of `minimumReleaseAgeExclude`, in the block or the inline form."""
    found, inside = [], False
    for line in text:
        if line.startswith("minimumReleaseAgeExclude:"):
            rest = line.split(":", 1)[1].split(" #")[0].strip()
            found += [p.strip().strip("\"'") for p in rest.strip("[]").split(",") if p.strip()]
            inside = not rest
        elif inside:
            item = re.match(r"""\s*-\s*(?:"([^"]+)"|'([^']+)'|([^\s#]+))""", line)
            if item:
                found.append(next(g for g in item.groups() if g))
            elif line.strip() and not line.lstrip().startswith("#"):
                inside = False
    return found


def check(root):
    register = lines(root, REGISTER)
    rows = [row for row in register if row.startswith("|")]
    dates = {cells[1].strip() for cells in (row.split("|") for row in rows) if DATE.fullmatch(cells[1].strip())}
    named = {name for row in rows for name in re.findall(r"`([^`]+)`", row)}
    problems, count = [], 0
    for path in tracked(root):
        name = os.path.basename(path)
        if "vendor/" in path or "node_modules/" in path:
            continue
        if name == "pnpm-workspace.yaml":
            for entry in excluded(lines(root, path)):
                count += 1
                if entry not in named:
                    problems.append(f"{path}: {entry} is exempt from the publish age and not in {REGISTER}")
        elif name.startswith("CHANGELOG") and name.endswith(".md"):
            date = None
            for number, line in enumerate(lines(root, path), 1):
                if line.startswith("## "):
                    found = DATE.search(line)
                    date = found.group(0) if found else None
                if date and SPELLINGS.search(line):
                    count += 1
                    if date not in dates:
                        problems.append(f"{path}:{number}: a waiver on {date} has no row in {REGISTER}")
    return problems, count


def main(argv):
    root = os.path.abspath(argv[1] if len(argv) > 1 else os.path.join(os.path.dirname(__file__), ".."))
    problems, count = check(root)
    for line in problems:
        print(f"publish age waivers: {line}", file=sys.stderr)
    if problems:
        return 1
    print(f"publish age waivers: {count} exemptions and changelog lines, all listed")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
