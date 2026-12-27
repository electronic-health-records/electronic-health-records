#!/usr/bin/env python3
"""Check the table of third-party parts and what a patient would meet if one failed (task UR-4, DCB0129 2.5.1).

Usage: python3 scripts/check-third-party.py [repo-root]

It checks that the table keeps up with the code, not that any judgement in it is right. Every direct dependency of the
record (the service, its domain crate, the matcher, and the web screens' runtime dependencies with the three packages in
SHIPPED) has a line; a line for a package that is no longer used fails; the hazards named are in the hazard log. Parts
that no manifest names (services, platforms, published content) are kept by hand. Indirect dependencies, development
tools, the phone apps and the standalone modules are not covered.
"""
import csv
import json
import os
import sys
import tomllib

TABLE = "governance/clinical-safety/third-party-parts.csv"
HAZARDS = "governance/clinical-safety/hazard-log.csv"
COLUMNS = ["part", "kind", "used_for", "if_wrong", "if_away", "hazards", "judged_by"]
CRATES = ("electronic-health-record-service-with-rust/Cargo.toml",
          "electronic-health-record-service-with-rust/electronic-health-record-domain/Cargo.toml",
          "electronic-health-record-matcher-with-rust/Cargo.toml")
WORKSPACE = CRATES[0]
PACKAGE = "electronic-health-record-ui-with-svelte/package.json"
# Listed as development dependencies, but their code is in what a user runs.
SHIPPED = ("svelte", "@sveltejs/kit", "@sveltejs/adapter-node")
NOT_IN_A_MANIFEST = ("service", "platform", "content")


def toml(path):
    with open(path, "rb") as f:
        return tomllib.load(f)


def crates(root):
    """The third-party crates named by the manifests: a path dependency is this project's own."""
    shared = toml(os.path.join(root, WORKSPACE)).get("workspace", {}).get("dependencies", {})
    found = set()
    for manifest in CRATES:
        data = toml(os.path.join(root, manifest))
        tables = [data.get("dependencies", {})]
        tables += [t.get("dependencies", {}) for t in data.get("target", {}).values()]
        for table in tables:
            for name, spec in table.items():
                if isinstance(spec, dict) and spec.get("workspace"):
                    spec = shared.get(name, {})
                if not (isinstance(spec, dict) and "path" in spec):
                    found.add(name)
    return found


def packages(root):
    with open(os.path.join(root, PACKAGE), encoding="utf-8") as f:
        data = json.load(f)
    every = {**data.get("dependencies", {}), **data.get("devDependencies", {})}
    return set(data.get("dependencies", {})) | {name for name in SHIPPED if name in every}


def check(rows, used, known_hazards):
    """The faults, as sentences; none is a pass. `used` is {"crate": names, "npm": names}."""
    if not rows or rows[0] != COLUMNS:
        return ["the header must be: " + ",".join(COLUMNS)]
    faults = []
    listed = {kind: set() for kind in used}
    seen = set()
    for row in rows[1:]:
        if len(row) != len(COLUMNS):
            faults.append(f"{row[0]}: {len(row)} cells, not {len(COLUMNS)}")
            continue
        line = dict(zip(COLUMNS, row))
        part, kind = line["part"], line["kind"]
        if (part, kind) in seen:
            faults.append(f"{part}: listed twice")
        seen.add((part, kind))
        if kind in used:
            listed[kind].add(part)
        elif kind not in NOT_IN_A_MANIFEST:
            faults.append(f"{part}: kind {kind!r} is not one of {', '.join((*used, *NOT_IN_A_MANIFEST))}")
        needed = ["used_for", "if_wrong"] + (["if_away"] if kind in NOT_IN_A_MANIFEST else [])
        faults += [f"{part}: {column} is empty" for column in needed if not line[column].strip()]
        named = [h for h in line["hazards"].split(";") if h]
        if not named:
            faults.append(f"{part}: name the hazards, or write none")
        elif named != ["none"]:
            faults += [f"{part}: {h} is not in the hazard log" for h in named if h not in known_hazards]
    for kind, names in used.items():
        faults += [f"{name}: a direct {kind} dependency with no line" for name in sorted(names - listed[kind])]
        faults += [f"{name}: has a line, and is no longer a direct {kind} dependency"
                   for name in sorted(listed[kind] - names)]
    return faults


def read(path):
    with open(path, encoding="utf-8", newline="") as f:
        return [row for row in csv.reader(f, strict=True) if row]


def main(argv):
    root = argv[0] if argv else "."
    rows = read(os.path.join(root, TABLE))
    hazards = {row[0] for row in read(os.path.join(root, HAZARDS))[1:]}
    faults = check(rows, {"crate": crates(root), "npm": packages(root)}, hazards)
    for fault in faults:
        print(f"{TABLE}: {fault}", file=sys.stderr)
    if faults:
        return 1
    judged = sum(1 for row in rows[1:] if row[-1].strip())
    print(f"third-party parts: {len(rows) - 1} lines, {judged} judged by a named person")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
