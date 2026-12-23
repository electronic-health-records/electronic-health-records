#!/usr/bin/env python3
"""Move the entries of finished months out of CHANGELOG.md, into CHANGELOG-YYYY-MM.md beside it (AD-46).

    python3 scripts/split-changelog.py            # keep this month
    python3 scripts/split-changelog.py 2026-12    # keep that month and any later one

Entries are moved whole, in their order, and none is changed. The files stay in the root directory so that the links in
an entry still lead where they did. Run it when a month has ended; nothing fails when nobody does.
"""

import datetime
import os
import re
import sys

HEAD = re.compile(r"^## .*?(\d{4}-\d{2})-\d{2}", re.M)
NAMES = "January February March April May June July August September October November December".split()


def entries(text):
    """What stands before the first entry, then each entry with its month, or None for a heading with no date."""
    parts = re.split(r"(?m)^(?=## )", text)
    found = []
    for part in parts[1:]:
        date = HEAD.match(part)
        found.append((date.group(1) if date else None, part))
    return parts[0], found


def title(month):
    year, number = month.split("-")
    return (
        f"# Changelog, {NAMES[int(number) - 1]} {year}\n\n"
        "The entries of this month, newest first. The newest are in [CHANGELOG.md](CHANGELOG.md).\n\n"
    )


def split(text, keep, old=None):
    """CHANGELOG.md without the months before `keep`, and the text of each month's own file. `old` holds those there are."""
    old = old or {}
    intro, found = entries(text)
    undated = [part.splitlines()[0] for month, part in found if month is None]
    if undated:
        raise ValueError(f"no date in: {undated[0]}")
    ended = sorted({month for month, _ in found if month < keep}, reverse=True)
    files = {}
    for month in ended:
        moved = [part if part.endswith("\n\n") else part.rstrip("\n") + "\n\n" for m, part in found if m == month]
        before = old.get(month)
        rest = "".join(part for _, part in entries(before)[1]) if before else ""
        files[month] = (title(month) + "".join(moved) + rest).rstrip("\n") + "\n"
    stays = [part for month, part in found if month >= keep]
    return (intro + "".join(stays)).rstrip("\n") + "\n", files


def main(argv):
    keep = argv[1] if len(argv) > 1 else datetime.date.today().strftime("%Y-%m")
    if not re.fullmatch(r"\d{4}-\d{2}", keep):
        print("usage: split-changelog.py [YYYY-MM]", file=sys.stderr)
        return 2
    root = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")

    def path(month):
        return os.path.join(root, f"CHANGELOG-{month}.md" if month else "CHANGELOG.md")

    def read(name):
        with open(name, encoding="utf-8", newline="") as f:
            return f.read()

    text = read(path(None))
    months = {m for m, _ in entries(text)[1] if m and m < keep}
    kept, files = split(text, keep, {m: read(path(m)) for m in months if os.path.exists(path(m))})
    # The months' own files first: stopped half way, an entry is there twice and never lost.
    for month, content in files.items():
        with open(path(month), "w", encoding="utf-8", newline="") as f:
            f.write(content)
        print(f"wrote CHANGELOG-{month}.md")
    if files:
        with open(path(None), "w", encoding="utf-8", newline="") as f:
            f.write(kept)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
