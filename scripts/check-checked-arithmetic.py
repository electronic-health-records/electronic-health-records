#!/usr/bin/env python3
"""The review greps of spec/rust-checked-arithmetic (RCA-ENF-5, RCA-ENF-7), as a gate.

Production Rust only: `tests/`, `benches/`, `examples/` and each `#[cfg(test)]` item of a file (that item, not what
follows it) are skipped (RCA-EXC-5). Fails on:

- `saturating_*`, `wrapping_*`, `overflowing_*` (RCA-INT-4, RCA-INT-5);
- a checked result unwrapped: `checked_*(..).unwrap()`, `.expect`, `.unwrap_unchecked`, `.unwrap_or_default` (RCA-NONE-1);
- a parse or lookup whose error is discarded and replaced (RCA-ENF-7), unless the statement carries `RCA-IN-3: absent only`.

The list of `unwrap_or` fallbacks (RCA-NONE-3) is for review, not a failure: `--list-fallbacks` prints it.
Run from anywhere; exit 0 when clean.
"""

import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# `.claude` holds agent worktrees (other checkouts of this repository) and settings: never this tree's code.
SKIP_DIRS = {"target", "node_modules", ".git", ".claude", "tests", "benches", "examples", "fuzz", "locales"}

RULES = [
    ("RCA-INT-4/5", re.compile(r"\b(saturating|wrapping|overflowing)_\w+")),
    (
        "RCA-NONE-1",
        re.compile(r"checked_\w+\([^;{}]*?\)\s*\.(unwrap|expect|unwrap_unchecked|unwrap_or_default)\b", re.S),
    ),
    (
        "RCA-ENF-7",
        re.compile(r"\.parse(::<[^>]+>)?\(\)[^;{}]*?\.(ok\(\)|unwrap_or|unwrap_or_default|unwrap_or_else)\b", re.S),
    ),
    (
        "RCA-ENF-7",
        re.compile(
            r"(env::var|var_os|get|get_param|query)\([^;{}]*?\.ok\(\)[^;{}]*?\.(unwrap_or|unwrap_or_default|unwrap_or_else)\b",
            re.S,
        ),
    ),
]
FALLBACKS = re.compile(r"checked_\w+\([^;{}]*?\)\s*\.(unwrap_or|unwrap_or_else|map_or|map_or_else)\b", re.S)
MARKER = "RCA-IN-3: absent only"

# Known debt (QA-17): hits that exist today, as file -> a list of (rule, how many, why it is still there). A new hit anywhere fails;
# a count that goes down must be lowered here, so the list only shrinks.
SERVICE = "electronic-health-record-service-with-rust/"
KNOWN = {
    SERVICE + "src/authz.rs": [("RCA-ENF-7", 1, "an unreadable request-id header becomes empty, then a new id; to review")],
}


# The patient administration module runs this review with its own copy of the script and its own baseline of held hits
# (the pas-checked-arithmetic gate, AC-15): the same rules, a separate list of accepted lines.
OWN_CHECK = {os.path.join(ROOT, "modules", "patient-administration-system")}


# What is not code: comments, and string and character literals. A lifetime (`'a`) is not a character literal.
NOT_CODE = re.compile(
    r"""//[^\n]*"""
    r"""|/\*"""
    r"""|(?<!\w)[bc]?r(?P<hashes>\#*)".*?"(?P=hashes)"""
    r'''|(?<!\w)[bc]?"(?:\\.|[^"\\])*"'''
    r"""|(?<!\w)b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])'""",
    re.S,
)
TEST_ATTRIBUTE = re.compile(r"#\[cfg\(test\)\]")
# An item of these kinds ends with its body (or a `;`), so a comma or an `=` inside its header does not end it.
WITH_BODY = re.compile(r"\s*(pub(\s*\([^)]*\))?\s+)?((default|async|unsafe|const|extern(\s+\S+)?)\s+)*(fn|mod|impl|trait|struct|enum|union|macro_rules)\b")
# And these end at their `;`, whatever braces come first.
TO_SEMICOLON = re.compile(r"\s*(pub(\s*\([^)]*\))?\s+)?(use|static|type|let|const(?!\s+(unsafe\s+)?fn\b))\b")


def blank(part):
    return re.sub(r"[^\n]", " ", part)


def code_only(text):
    """The text with comments and literals blanked, position for position, so that brackets can be counted."""
    out, at = [], 0
    while True:
        m = NOT_CODE.search(text, at)
        if not m:
            return "".join(out) + text[at:]
        end = m.end()
        if m.group() == "/*":
            depth = 1
            for mark in re.finditer(r"/\*|\*/", text[end:]):
                depth += 1 if mark.group() == "/*" else -1
                if depth == 0:
                    end += mark.end()
                    break
            else:
                end = len(text)
        out += [text[at : m.start()], blank(text[m.start() : end])]
        at = end


def item_end(code, at):
    """Where the item, field or statement that starts at `at` ends; None when that cannot be told."""
    while True:  # further attributes
        m = re.compile(r"\s*#\[").match(code, at)
        if not m:
            break
        depth, at = 1, m.end()
        while depth and at < len(code):
            depth += {"[": 1, "]": -1}.get(code[at], 0)
            at += 1
    semicolon_only = bool(TO_SEMICOLON.match(code, at))
    with_body = bool(WITH_BODY.match(code, at))
    depth = 0
    for i in range(at, len(code)):
        c = code[i]
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth < 0:
                return i  # the last field or arm of the enclosing block
            if depth == 0 and c == "}" and not semicolon_only:
                return i + 1
        elif depth == 0 and (c == ";" or (c == "," and not (semicolon_only or with_body))):
            return i + 1
    return None


def without_tests(text):
    """The text with every `#[cfg(test)]` item blanked and every line kept, so that what follows one is still read."""
    code = code_only(text)
    if "#![cfg(test)]" in code:
        return blank(text)
    at = 0
    while True:
        m = TEST_ATTRIBUTE.search(code, at)
        if not m:
            return text
        end = item_end(code, m.end())
        if end is None:  # unbalanced: read it rather than cut it
            at = m.end()
            continue
        text = text[: m.start()] + blank(text[m.start() : end]) + text[end:]
        at = end


def production_sources():
    for base, dirs, files in os.walk(ROOT):
        dirs[:] = [d for d in dirs if d not in SKIP_DIRS and os.path.join(base, d) not in OWN_CHECK]
        for name in files:
            if name.endswith(".rs"):
                yield os.path.join(base, name)


def production_text(path):
    with open(path, encoding="utf-8") as f:
        return without_tests(f.read())


def lines_of(text, match):
    first = text.count("\n", 0, match.start()) + 1
    return first, text[match.start() : match.end()]


def main(argv):
    listing = "--list-fallbacks" in argv
    failures = []
    for path in sorted(production_sources()):
        text = production_text(path)
        rel = os.path.relpath(path, ROOT)
        if listing:
            for m in FALLBACKS.finditer(text):
                line, _ = lines_of(text, m)
                print(f"{rel}:{line}")
            continue
        for rule, pattern in RULES:
            for m in pattern.finditer(text):
                line, snippet = lines_of(text, m)
                statement_start = text.rfind(";", 0, m.start()) + 1
                statement_end = text.find(";", m.end())
                statement = text[statement_start : statement_end if statement_end >= 0 else len(text)]
                if rule == "RCA-ENF-7" and MARKER in statement:
                    continue
                failures.append(f"{rel}:{line}: {rule}: {' '.join(snippet.split())[:110]}")
    seen = {}
    fresh = []
    for f in failures:
        path, _, rest = f.partition(":")
        rule = rest.split(": ")[1]
        allowed = {r: c for r, c, _ in KNOWN.get(path, [])}
        seen[(path, rule)] = seen.get((path, rule), 0) + 1
        if seen[(path, rule)] <= allowed.get(rule, 0):
            continue
        fresh.append(f)
    for path, entries in KNOWN.items():
        for rule, count, _ in entries:
            if not listing and seen.get((path, rule), 0) < count:
                fresh.append(
                    f"{path}: fewer known hits than listed ({seen.get((path, rule), 0)} < {count}): lower KNOWN in this script"
                )
    failures = fresh
    for f in failures:
        print(f)
    if failures:
        print(f"{len(failures)} hit(s) against spec/rust-checked-arithmetic (see the rule IDs).", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
