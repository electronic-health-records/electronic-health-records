#!/usr/bin/env python3
"""What the documents claim about what is built is compared with the tree (audit of 31 December 2026).

  the README diagram: a solid line means built. A solid line from the phone apps needs an HTTP client in them, and a
  solid line into the outbox needs a caller of `outbox::enqueue` in the service

  spec/09-api-surface.md against the service's openapi.json: a row marked "planned" names no served path, every served
  FHIR path is named in a row, and each public path (the health probes aside) is named where the page says which paths
  need no token

It reads only what is named above; it does not prove that any other sentence is true.

usage: check-doc-claims.py [ROOT]     exit 0 when they agree, 1 otherwise
"""

import json
import os
import re
import sys

APPS = ("electronic-health-record-mobile-app-with-swift", "electronic-health-record-mobile-app-with-kotlin")
SERVICE = "electronic-health-record-service-with-rust"
HTTP_CLIENT = re.compile(r"URLSession|URLConnection|OkHttp|HttpClient|Retrofit|io\.ktor\.client")
ENQUEUE_CALL = re.compile(r"\boutbox::enqueue\s*\(|\buse\s[^;]*\boutbox::[^;]*\benqueue\b")
# `a --> b` and `a -- words --> b` are solid; `a -.-> b` and `a -. words .-> b` are dashed.
SOLID = re.compile(r"^\s*(\w+)\s*(?:--[^->.][^>]*?)?-->\s*(?:\|[^|]*\|\s*)?(\w+)")


def read(root, path):
    with open(os.path.join(root, path), encoding="utf-8") as handle:
        return handle.read()


def sources(root, top, suffixes):
    """The source files under a directory, tests and build output aside."""
    for base, dirs, files in os.walk(os.path.join(root, top)):
        dirs[:] = [d for d in dirs if d not in ("test", "tests", "Tests", "androidTest", "build", "target", ".build")]
        for name in files:
            if name.endswith(suffixes):
                with open(os.path.join(base, name), encoding="utf-8") as handle:
                    yield handle.read()


def code_of(text):
    """The text without the lines that are only a comment."""
    return "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("//"))


def diagram(root):
    blocks = re.findall(r"^```mermaid\n(.*?)^```", read(root, "README.md"), flags=re.M | re.S)
    if not blocks:
        return ["README.md: no mermaid diagram to check"]
    solid = [m.groups() for block in blocks for m in (SOLID.match(line) for line in block.splitlines()) if m]
    found = []
    if any(source == "apps" for source, _ in solid):
        if not any(HTTP_CLIENT.search(code_of(t)) for app in APPS for t in sources(root, app, (".swift", ".kt"))):
            found.append("README.md: a solid line leaves the phone apps, and neither app has an HTTP client")
    if any(target == "outbox" for _, target in solid):
        calls = sources(root, os.path.join(SERVICE, "src"), (".rs",))
        if not any(ENQUEUE_CALL.search(code_of(t)) for t in calls):
            found.append("README.md: a solid line feeds the outbox, and nothing in the service calls outbox::enqueue")
    return found


def served(root):
    """The paths of openapi.json, and those of them that need no token."""
    paths = json.loads(read(root, os.path.join(SERVICE, "openapi.json")))["paths"]
    public = [p for p, ops in paths.items() if any(o.get("x-ehr-public") for o in ops.values())]
    return sorted(paths), sorted(public)


def rows(page):
    """Each table row of a path: the paths and names in its first cell, and its last cell (the status)."""
    for line in page.splitlines():
        if not line.startswith("| `"):
            continue
        cells = line.strip().strip("|").split(" | ")
        names, previous = [], ""
        for name in re.findall(r"`([^`]+)`", cells[0]):
            name = name.split("?")[0]
            if name.startswith("/{"):  # `/{id}` goes on from the path before it
                name = previous + name
            if name.startswith(("/api/", "/fhir/", "/_", "/.", "/metrics")):
                previous = name
            names.append(name)
        yield names, cells[-1]


def is_served(name, paths):
    """True when a name of a row is a served path: in full, or (`_history`, `Patient/$match`) as its end."""
    if name.startswith("/"):
        pattern = "/".join("[^/]+" if part.startswith("{") else re.escape(part) for part in name.split("/"))
        return any(re.fullmatch(pattern, p) for p in paths)
    return any(p.endswith("/" + name) for p in paths)


def public_named(sentence, public):
    """The public paths, the health probes aside, that a sentence does not name."""
    return [p for p in public if not p.startswith("/_health/") and f"`{p}`" not in sentence]


def api_surface(root):
    page_path = "spec/09-api-surface.md"
    page = read(root, page_path)
    paths, public = served(root)
    table = list(rows(page))
    if not table:
        return [f"{page_path}: no table of paths to check"]
    found = []
    for names, status in table:
        if status.lower().startswith("planned"):
            found += [f"{page_path}: `{n}` is marked planned, and openapi.json serves it"
                      for n in names if is_served(n, paths)]
    named = {n for names, _ in table for n in names}
    found += [f"{page_path}: {p} is served and no row names it"
              for p in paths if p.startswith("/fhir/") and p not in named]
    sentences = [line for line in page.splitlines() if "require a valid bearer token" in line]
    if not sentences:
        found.append(f"{page_path}: nothing says which paths need no token")
    for line in sentences:
        sentence = line.split("(built)")[0]
        found += [f"{page_path}: {p} needs no token, and the sentence that says which do not leaves it out"
                  for p in public_named(sentence, public)]
    return found


CHECKS = (diagram, api_surface)


def main(argv):
    root = argv[1] if len(argv) > 1 else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    found = [problem for check in CHECKS for problem in check(root)]
    for problem in found:
        print(problem, file=sys.stderr)
    if found:
        return 1
    print("check-doc-claims: the claims that are checked agree with the tree")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
