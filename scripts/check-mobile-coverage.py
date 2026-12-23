#!/usr/bin/env python3
"""The share of lines that a mobile app's tests run, with a floor (AD-43).

    check-mobile-coverage.py swift 97 <codecov.json> <directory of the sources>
    check-mobile-coverage.py jacoco 95 <report.xml>

Reads what `swift test --enable-code-coverage` or JaCoCo wrote, prints a line for each file with a gap, and fails under
the floor, or when the report names no source at all.
"""

import json
import re
import sys


def swift(path, sources):
    with open(path, encoding="utf-8") as f:
        files = json.load(f)["data"][0]["files"]
    sources = sources.rstrip("/") + "/"
    for f in files:
        if f["filename"].startswith(sources):
            lines = f["summary"]["lines"]
            yield f["filename"][len(sources):], lines["covered"], lines["count"]


def jacoco(path):
    with open(path, encoding="utf-8") as f:
        text = f.read()
    for name, body in re.findall(r'<sourcefile name="([^"]+)">(.*?)</sourcefile>', text, re.S):
        ran = [int(ci) > 0 for ci in re.findall(r'<line nr="\d+" mi="\d+" ci="(\d+)"', body)]
        yield name, sum(ran), len(ran)


def main():
    kind, floor, *rest = sys.argv[1:]
    files = list({"swift": swift, "jacoco": jacoco}[kind](*rest))
    covered, count = sum(f[1] for f in files), sum(f[2] for f in files)
    if not count:
        sys.exit(f"no source file in {rest[0]}: nothing was measured")
    for name, ran, lines in files:
        if ran < lines:
            print(f"  {name}: {ran} of {lines} lines")
    share = 100 * covered / count
    print(f"coverage: {share:.1f}% of {count} lines in {len(files)} files (floor {floor}%)")
    if share < float(floor):
        sys.exit("under the floor")


if __name__ == "__main__":
    main()
