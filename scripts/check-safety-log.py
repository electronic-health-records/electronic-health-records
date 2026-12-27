#!/usr/bin/env python3
"""Check the log of safety concerns (task UR-3): governance/clinical-safety/safety-concerns.csv.

Usage: python3 scripts/check-safety-log.py [repo-root]
       python3 scripts/check-safety-log.py --base <git-ref> [repo-root]

It checks the shape, not the judgement: the columns, ids SC-1, SC-2 and on with no gap, the parts each status needs, that
the hazards named are in the hazard log, and that no cell holds something shaped like an email address or a health number
(the log is public). It cannot recognise a person's name. With `--base` it also fails a change that removes a concern that
the log had at that revision. See governance/clinical-safety/safety-concerns.md.
"""
import csv
import datetime
import io
import os
import re
import subprocess
import sys

LOG = "governance/clinical-safety/safety-concerns.csv"
HAZARDS = "governance/clinical-safety/hazard-log.csv"
COLUMNS = ["id", "received", "reporter_role", "summary", "harm", "hazards", "assessment", "action", "status",
           "decided_by", "closed_on"]
HARMS = ("none", "near-miss", "harm", "unknown")
STATUSES = ("received", "triaged", "closed")
ALWAYS = ("received", "reporter_role", "summary", "harm", "status")
ASSESSED = ("hazards", "assessment", "decided_by")
CLOSED = ("action", "closed_on")
EMAIL = re.compile(r"[^\s@]+@[^\s@]+\.[^\s@]+")
# Ten digits, run together or in the 3-3-4 groups a health number is written in.
TEN_DIGITS = re.compile(r"(?<!\d)\d{3}([ -]?)\d{3}\1\d{4}(?!\d)")


def parse(text):
    """The rows as lists of cells, the header first."""
    return [row for row in csv.reader(io.StringIO(text), strict=True) if row]


def date(value):
    try:
        return datetime.date.fromisoformat(value) if len(value) == 10 else None
    except ValueError:
        return None


def looks_like_health_number(value):
    """Ten digits whose last is the Modulus 11 check digit of the first nine."""
    for match in TEN_DIGITS.finditer(value):
        digits = [int(c) for c in match.group(0) if c.isdigit()]
        check = 11 - sum(d * w for d, w in zip(digits[:9], range(10, 1, -1))) % 11
        if check % 11 == digits[9]:
            return True
    return False


def check(rows, known_hazards, today):
    """The faults, as sentences; none is a pass."""
    if not rows or rows[0] != COLUMNS:
        return ["the header must be: " + ",".join(COLUMNS)]
    faults = []
    for number, cells in enumerate(rows[1:], start=1):
        if len(cells) != len(COLUMNS):
            faults.append(f"row {number}: {len(cells)} cells, not {len(COLUMNS)}")
            continue
        row = {name: cell.strip() for name, cell in zip(COLUMNS, cells)}
        name = f"SC-{number}"

        def fault(words):
            faults.append(f"{name}: {words}")

        if row["id"] != name:
            fault("the id is not the next in order (no gap, no repeat)")
        for column in ALWAYS:
            if not row[column]:
                fault(f"{column} is empty")
        status = row["status"]
        if status and status not in STATUSES:
            fault("status is not one of " + ", ".join(STATUSES))
        if row["harm"] and row["harm"] not in HARMS:
            fault("harm is not one of " + ", ".join(HARMS))
        needed = (ASSESSED if status in ("triaged", "closed") else ()) + (CLOSED if status == "closed" else ())
        for column in needed:
            if not row[column]:
                fault(f"{column} is empty, and a {status} concern needs it")
        if status != "closed" and row["closed_on"]:
            fault("closed_on is set on a concern that is not closed")
        received = date(row["received"])
        if row["received"] and (received is None or received > today):
            fault("received is not a date that has come, as 2026-01-31")
        closed = date(row["closed_on"])
        if row["closed_on"] and (closed is None or closed > today or (received and closed < received)):
            fault("closed_on is not a date between received and today")
        if row["hazards"] and row["hazards"] != "none":
            for hazard in row["hazards"].split():
                if hazard not in known_hazards:
                    fault("hazards names one that is not in the hazard log")
                    break
        for column, value in row.items():
            if EMAIL.search(value):
                fault(f"{column} holds something shaped like an email address")
            if looks_like_health_number(value):
                fault(f"{column} holds something shaped like a health number")
    return faults


def removed(before, after):
    """The ids that were in the log and are not now."""
    now = {row[0] for row in after[1:] if row}
    return [row[0] for row in before[1:] if row and row[0] not in now]


def at_revision(root, ref):
    """The log's text at a revision; None if it had none. A revision git cannot read is a failure."""
    def git(*args):
        return subprocess.run(["git", "-C", root, *args], capture_output=True, text=True, check=False)

    if git("rev-parse", "--verify", "--quiet", ref + "^{commit}").returncode != 0:
        raise RuntimeError(f"git cannot read the base {ref}")
    if not git("ls-tree", "--name-only", ref, "--", LOG).stdout.strip():
        return None
    shown = git("show", f"{ref}:./{LOG}")
    if shown.returncode != 0:
        raise RuntimeError(f"git cannot read the log at {ref}")
    return shown.stdout


def read(path):
    with open(path, encoding="utf-8", newline="") as handle:
        return handle.read()


def main(argv):
    base = None
    if argv[:1] == ["--base"]:
        if len(argv) < 2:
            print("--base needs a git ref", file=sys.stderr)
            return 2
        base, argv = argv[1], argv[2:]
    root = argv[0] if argv else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    try:
        rows = parse(read(os.path.join(root, LOG)))
        known = {row[0] for row in parse(read(os.path.join(root, HAZARDS)))[1:]}
        faults = check(rows, known, datetime.date.today())
        if base is not None:
            before = at_revision(root, base)
            if before is not None:
                faults += [f"{gone}: removed since {base}; a concern is never removed" for gone in removed(parse(before), rows)]
    except (OSError, RuntimeError, csv.Error, UnicodeDecodeError) as error:
        print(f"safety log: {error}", file=sys.stderr)
        return 2
    for words in faults:
        print(f"safety log: {words}", file=sys.stderr)
    if not faults:
        print(f"safety log: {len(rows) - 1} concern(s), shape checked")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
