#!/usr/bin/env python3
"""Review greps from spec/rust-checked-arithmetic (RCA-ENF-5, RCA-ENF-7), over production code only.

* RCA-ENF-2: no `unwrap_or_default`. Any hit fails.
* RCA-ENF-5: no `saturating_*`, `wrapping_*` or `overflowing_*`, and no checked result that is unwrapped or
  defaulted. Any hit fails.
* RCA-ENF-7: a parse or lookup whose error is discarded and replaced. Each hit must carry
  `// RCA-IN-3: absent only` on its line or the line before, or be listed in `scripts/rca-input-baseline.txt`
  (a ratchet: the count per file may fall, never rise).

Production code is every `.rs` file outside a `tests` directory, less each `#[cfg(test)]` item (that item, not what
follows it).
Run from the repository root: `python3 scripts/check-checked-arithmetic.py`; `--write-baseline` rewrites the ratchet.
"""
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASELINE = ROOT / "scripts" / "rca-input-baseline.txt"
SKIP_DIRS = {"target", "node_modules", ".git", "tests"}

ENF5_WORD = re.compile(r"\b(saturating|wrapping|overflowing)_\w+")
ENF5_CHECKED = re.compile(
    r"checked_\w+\([^;]*?\)\s*\.(unwrap|expect|unwrap_unchecked|unwrap_or_default)\b", re.S
)
# RCA-ENF-2: `unwrap_or_default` is banned; a declared fallback is `unwrap_or(<value>)` with an RCA-DECL-1 comment.
ENF2 = re.compile(r"\.unwrap_or_default\b")
# Up to the end of the statement, and never past the end of an item (a brace at the start of a line).
WITHIN = r"(?:(?!\n\})[^;])*?"
ENF7 = [
    re.compile(r"\.parse(::<[^>]+>)?\(\)" + WITHIN + r"\.(ok\(\)|unwrap_or|unwrap_or_default|unwrap_or_else)\b", re.S),
    re.compile(r"(env::var|var_os|get|get_param|query)\(" + WITHIN + r"\.ok\(\)" + WITHIN + r"\.(unwrap_or|unwrap_or_default|unwrap_or_else)\b", re.S),
]
ANNOTATION = "RCA-IN-3: absent only"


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


def production_files():
    for path in sorted(ROOT.rglob("*.rs")):
        rel = path.relative_to(ROOT)
        if SKIP_DIRS & set(rel.parts):
            continue
        yield rel.as_posix(), without_tests(path.read_text())


def line_of(text, offset):
    return text.count("\n", 0, offset) + 1


def main():
    failures = []
    enf7 = Counter()
    for rel, text in production_files():
        lines = text.splitlines()
        for m in ENF5_WORD.finditer(text):
            failures.append(f"{rel}:{line_of(text, m.start())}: RCA-ENF-5: {m.group(0)}")
        for m in ENF2.finditer(text):
            failures.append(f"{rel}:{line_of(text, m.start())}: RCA-ENF-2: unwrap_or_default is banned; write the fallback")
        for m in ENF5_CHECKED.finditer(text):
            failures.append(f"{rel}:{line_of(text, m.start())}: RCA-ENF-5: a checked result is unwrapped or defaulted")
        seen = set()
        for pattern in ENF7:
            for m in pattern.finditer(text):
                n = line_of(text, m.start())
                if n in seen:
                    continue
                seen.add(n)
                nearby = " ".join(lines[max(0, n - 2) : n])
                if ANNOTATION not in nearby:
                    enf7[rel] += 1
    if "--write-baseline" in sys.argv:
        BASELINE.write_text("".join(f"{n} {rel}\n" for rel, n in sorted(enf7.items())))
        print(f"wrote {len(enf7)} files, {sum(enf7.values())} hits")
        return 0
    allowed = {}
    if BASELINE.exists():
        for row in BASELINE.read_text().splitlines():
            n, rel = row.split(" ", 1)
            allowed[rel] = int(n)
    for rel, n in sorted(enf7.items()):
        if n > allowed.get(rel, 0):
            failures.append(
                f"{rel}: RCA-ENF-7: {n} parse or lookup errors discarded and replaced "
                f"(baseline {allowed.get(rel, 0)}); separate absent from invalid (RCA-IN-3)"
            )
    for rel, n in allowed.items():
        if enf7.get(rel, 0) < n:
            failures.append(f"{rel}: RCA-ENF-7: fewer hits than the baseline ({enf7.get(rel, 0)} < {n}); lower it with --write-baseline")
    for f in failures:
        print(f)
    print(f"{len(failures)} problem(s); {sum(enf7.values())} ENF-7 hit(s) held by the baseline")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
