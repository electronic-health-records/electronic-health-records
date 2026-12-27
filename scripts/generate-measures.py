#!/usr/bin/env python3
"""The measures registry (SM-1, SM-2): spec/clinical-safety/measures.md, made from governance/clinical-safety/measures.csv.

Usage: python3 scripts/generate-measures.py [--check] [repo-root]

One row for each measure: what is counted, out of what, from where, who looks at it and how often, and the hazards it
serves. A source is `table:<name>`, and what is given today is `route:<path>` or `metric:<name>`; each must exist. It fails
on that, on a hazard that is not in the hazard log, on a measure given today (`computed`) that names no test in `moves`
(SM-5: `path::test_name`, a test that shows the figure move when the thing it counts happens; each must exist), on a measure with no numerator, denominator, owner, cadence or limits,
and, with `--check`, when the page is stale. It also writes, into
governance/clinical-safety/risk-criteria.md, the proposed risk matrix and how many hazards the log's ratings put in each
level (UR-2), and `--check` fails when that is stale. A hazard with no measure is listed, and is not a failure. A measure sets no
hazard's status, and there is no threshold here.
"""
import csv
import os
import re
import sys

DATA = os.path.join("governance", "clinical-safety", "measures.csv")
LOG = os.path.join("governance", "clinical-safety", "hazard-log.csv")
PAGE = os.path.join("spec", "clinical-safety", "measures.md")
# The proposed criteria for an acceptable risk (UR-2), whose matrix and counts are written here.
CRITERIA = os.path.join("governance", "clinical-safety", "risk-criteria.md")
BEGIN = "<!-- BEGIN risk-levels (scripts/generate-measures.py) -->"
END = "<!-- END risk-levels -->"
# The level for each likelihood (the key) and severity 1 to 5 (the place), as risk-criteria.md says where it is from.
MATRIX = {5: (3, 4, 4, 5, 5), 4: (2, 3, 3, 4, 5), 3: (2, 2, 3, 3, 4), 2: (1, 2, 2, 3, 4), 1: (1, 1, 2, 2, 3)}
LIKELIHOOD = {5: "Very high", 4: "High", 3: "Medium", 2: "Low", 1: "Very low"}
SEVERITY = ("Minor", "Significant", "Considerable", "Major", "Catastrophic")
SERVICE = "electronic-health-record-service-with-rust"
COLUMNS = ["id", "measure", "numerator", "denominator", "source", "computed", "owner", "cadence", "hazards", "limits",
           "moves"]
NEEDED = ["measure", "numerator", "denominator", "owner", "cadence", "limits"]


def split(cell):
    return [e.strip() for e in cell.split(";") if e.strip()]


def read(root, path):
    with open(os.path.join(root, path), newline="", encoding="utf-8") as f:
        return f.read()


def known(root):
    """What may be named: the tables of the schema map, the routes and the metrics."""
    return {
        "table": set(re.findall(r"^\| `(\w+)`", read(root, os.path.join("spec", "schema-map.md")), flags=re.M)),
        "route": set(re.findall(r'"(/api/[^"]+)"', read(root, os.path.join(SERVICE, "src", "routes.rs")))),
        "metric": set(re.findall(r'"(ehr_\w+)"', read(root, os.path.join(SERVICE, "src", "metrics.rs")))),
    }


def problems(rows, header, hazard_ids, names):
    if header != COLUMNS:
        return [f"columns must be exactly: {','.join(COLUMNS)}"]
    found, seen = [], set()
    for r in rows:
        i = r["id"]
        if not re.fullmatch(r"M-\d{2}", i) or i in seen:
            found.append(f"{i!r} is not an id, or is there twice")
        seen.add(i)
        found += [f"{i}: no {c}" for c in NEEDED if not (r[c] or "").strip()]
        found += [f"{i}: there is no hazard {h}" for h in split(r["hazards"]) if h not in hazard_ids]
        for column, kinds in (("source", {"table"}), ("computed", {"route", "metric"})):
            for entry in split(r[column]):
                kind, _, name = entry.partition(":")
                if kind not in kinds or name not in names[kind]:
                    found.append(f"{i}: {column} names {entry}, which is not there")
        if split(r["computed"]) and not split(r["moves"]):
            found.append(f"{i}: given today, so moves must name a test that shows it move")
        for entry in split(r["moves"]):
            path, _, test = entry.partition("::")
            if not test or test not in names["tests"].get(path, set()):
                found.append(f"{i}: moves names {entry}, which is not there")
    return found


def tests_in(root, rows):
    """The test functions in each file that `moves` names (`fn name` in Rust, `def name` in Python)."""
    out = {}
    for r in rows:
        for entry in split(r["moves"]):
            path = entry.partition("::")[0]
            try:
                text = read(root, path)
            except OSError:
                out[path] = set()
                continue
            out[path] = set(re.findall(r"\b(?:fn|def)\s+(\w+)", text))
    return out


def unmeasured(rows, hazards):
    served = {h for r in rows for h in split(r["hazards"])}
    return [(i, title) for i, title in hazards if i not in served]


def cell(text):
    return text.replace("|", "\\|")


def page(rows, hazards):
    missing = unmeasured(rows, hazards)
    given = [r["id"] for r in rows if r["computed"].strip()]
    out = [
        "# Safety measures",
        "",
        "Generated by `scripts/generate-measures.py` from `governance/clinical-safety/measures.csv` (SM-1, SM-2); do not edit."
        " Why, and what measuring cannot do: [measuring clinical safety](measurement.md).",
        "",
        "**A proposal. No Clinical Safety Officer has reviewed a measure or agreed a threshold, and there is none here. A"
        " measure sets no hazard's status.** The owners are roles and not people.",
        "",
        f"**{len(rows)} measures. {len(given)} have some figure that the service gives today ({', '.join(given)}), and none is"
        f" computed whole. {len(missing)} of {len(hazards)} hazards have no measure:** {', '.join(i for i, _ in missing)}.",
        "",
        "| Id | Measure | Counted | Out of | From | Given today | Seen moving | Owner | How often | Hazards | Limits |",
        "|---|---|---|---|---|---|---|---|---|---|---|",
    ]
    for r in rows:
        def names(column):
            return ", ".join(f"`{e.partition(':')[2]}`" for e in split(r[column])) or "nothing"
        out.append("| " + " | ".join([
            r["id"], cell(r["measure"]), cell(r["numerator"]), cell(r["denominator"]), names("source"), names("computed"),
            ", ".join(f"`{e.rpartition('/')[2]}`" for e in split(r["moves"])) or "nothing",
            cell(r["owner"]), cell(r["cadence"]), ", ".join(split(r["hazards"])) or "none", cell(r["limits"])]) + " |")
    out += ["", "## Hazards with no measure", "", "| Hazard | |", "|---|---|"]
    out += [f"| {i} | {cell(title)} |" for i, title in missing]
    return "\n".join(out) + "\n"


def levels(ratings):
    """How many of the (severity, likelihood) ratings fall in each level, from 5 down to 1."""
    found = [MATRIX[likelihood][severity - 1] for severity, likelihood in ratings]
    return [(level, found.count(level)) for level in (5, 4, 3, 2, 1)]


def risk_block(ratings):
    out = [BEGIN, "", "## The matrix", "",
           "| Likelihood \\ severity | " + " | ".join(f"{n} {name}" for n, name in enumerate(SEVERITY, start=1)) + " |",
           "|---|---|---|---|---|---|"]
    out += [f"| {n} {LIKELIHOOD[n]} | " + " | ".join(str(level) for level in MATRIX[n]) + " |" for n in (5, 4, 3, 2, 1)]
    out += ["", "## What the log's ratings give", "",
            "Counted from [the hazard log](hazard-log.csv). **A count, not a verdict.** The log rates each hazard **before**"
            " its controls are counted on, and gives what is left no rating, so these are levels of the risk without the"
            " controls. The criteria judge what is left, and nobody has rated that.",
            "", "| Level | Hazards |", "|---|---|"]
    out += [f"| {level} | {count} |" for level, count in levels(ratings)]
    worst = sum(1 for severity, _ in ratings if severity == 5)
    out += [f"| All | {len(ratings)} |", "",
            f"{worst} are rated severity 5, which by the meanings above takes the death or lasting harm of more than one"
            " patient.", "", END]
    return "\n".join(out)


def with_block(text, block):
    """The criteria page with its generated part replaced; a page that has lost a marker is a failure."""
    before, found, rest = text.partition(BEGIN)
    _, closed, after = rest.partition(END)
    if not found or not closed:
        raise ValueError(f"{CRITERIA} has lost a risk-levels marker")
    return before + block + after


def self_test():
    # The corners, and one death very unlikely: the matrix is not the product.
    assert levels([(1, 1), (5, 5), (4, 1), (1, 4)]) == [(5, 1), (4, 0), (3, 0), (2, 2), (1, 1)]
    assert with_block(f"a\n{BEGIN}\nold\n{END}\nz\n", f"{BEGIN}\nnew\n{END}") == f"a\n{BEGIN}\nnew\n{END}\nz\n"
    for broken in ("", BEGIN, END):
        try:
            with_block(broken, "")
        except ValueError:
            continue
        raise AssertionError(broken)
    names = {"table": {"t"}, "route": {"/api/x"}, "metric": {"ehr_y"}, "tests": {"a.rs": {"t1"}}}
    good = dict(zip(COLUMNS, ["M-01", "m", "n", "d", "table:t", "route:/api/x; metric:ehr_y", "o", "c", "H-001", "l",
                              "a.rs::t1"]))
    assert problems([good], COLUMNS, {"H-001"}, names) == []
    for column, value, words in (("source", "table:z", "which is not there"), ("source", "route:/api/x", "not there"),
                                 ("computed", "metric:z", "not there"), ("hazards", "H-9", "no hazard H-9"),
                                 ("limits", " ", "no limits"), ("id", "M-1", "not an id"),
                                 ("moves", "", "must name a test"), ("moves", "a.rs::gone", "not there"),
                                 ("moves", "b.rs::t1", "not there")):
        said = "\n".join(problems([{**good, column: value}], COLUMNS, {"H-001"}, names))
        assert words in said, (column, said)
    assert "twice" in "\n".join(problems([good, good], COLUMNS, {"H-001"}, names))
    assert unmeasured([good], [("H-001", "a"), ("H-002", "b")]) == [("H-002", "b")]


def main(argv):
    self_test()
    args = argv[1:]
    check = "--check" in args
    root = next((a for a in args if not a.startswith("--")), ".")
    reader = csv.DictReader(read(root, DATA).splitlines())
    rows = list(reader)
    log = list(csv.DictReader(read(root, LOG).splitlines()))
    hazards = [(h["id"], h["title"]) for h in log]
    names = known(root)
    names["tests"] = tests_in(root, rows) if reader.fieldnames == COLUMNS else {}
    found = problems(rows, reader.fieldnames, {i for i, _ in hazards}, names)
    for p in found:
        print(p, file=sys.stderr)
    if found:
        return 1
    ratings = [(int(h["severity"]), int(h["likelihood"])) for h in log]
    pages = {PAGE: page(rows, sorted(hazards)), CRITERIA: with_block(read(root, CRITERIA), risk_block(ratings))}
    for path, text in pages.items():
        if check:
            try:
                fresh = read(root, path) == text
            except OSError:
                fresh = False
            if not fresh:
                print(f"{path} is stale: run python3 scripts/generate-measures.py", file=sys.stderr)
                return 1
            print(f"{path} is up to date")
        else:
            with open(os.path.join(root, path), "w", encoding="utf-8") as f:
                f.write(text)
            print(f"wrote {path}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
