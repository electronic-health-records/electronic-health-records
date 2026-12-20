#!/usr/bin/env python3
"""Rewrite the generated block of spec/14-implementation-status.md; with --check, fail if it is not current.

Counts come from the source text: no build, no network.
"""
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
STATUS = ROOT / "spec" / "14-implementation-status.md"
NEWS2 = ROOT / "clinical-decision-support-news2-with-rust"
ENGINE = ROOT / "clinical-decision-support-engine-with-rust"
SERVICE = ROOT / "clinical-decision-support-service-with-rust"
UI = ROOT / "clinical-decision-support-ui-with-svelte"


def count(pattern, *folders, suffix):
    files = (f for folder in folders for f in folder.rglob("*" + suffix))
    return sum(len(re.findall(pattern, f.read_text(encoding="utf-8"), re.M)) for f in files)


def version(path, pattern):
    return re.search(pattern, path.read_text(encoding="utf-8"), re.M).group(1)


def block():
    rust = r"^\s*#\[(?:tokio::)?test\]"
    script = r"^\s*test\("
    hazards = subprocess.run([sys.executable, "scripts/check-hazard-log.py", "--counts", "."], cwd=ROOT, check=True,
                             capture_output=True, text=True).stdout.split()
    tasks = (ROOT / "tasks.md").read_text(encoding="utf-8")
    done, left = len(re.findall(r"^- \[x\]", tasks, re.M)), len(re.findall(r"^- \[ \]", tasks, re.M))
    cargo = r'^version = "([^"]+)"'
    rows = [
        ("NEWS2 version", version(NEWS2 / "Cargo.toml", cargo)),
        ("Engine version", version(ENGINE / "Cargo.toml", cargo)),
        ("Service version", version(SERVICE / "Cargo.toml", cargo)),
        ("UI version", version(UI / "package.json", r'"version": "([^"]+)"')),
        ("NEWS2 tests", count(rust, NEWS2 / "src", NEWS2 / "tests", suffix=".rs")),
        ("Engine tests", count(rust, ENGINE / "src", ENGINE / "tests", suffix=".rs")),
        ("Service tests", count(rust, SERVICE / "src", SERVICE / "tests", suffix=".rs")),
        ("UI unit tests", count(script, UI / "tests" / "unit", suffix=".ts")),
        ("UI browser tests (each run in light and dark)", count(script, UI / "tests" / "e2e", suffix=".ts")),
        ("Hazards", "{} ({} open, {} accepted or closed, {} naming a test)".format(*hazards)),
        ("Tasks", f"{done} done, {left} open"),
    ]
    return "\n".join(["| Fact | Value |", "|---|---|", *(f"| {k} | {v} |" for k, v in rows)])


def main():
    old = STATUS.read_text(encoding="utf-8")
    start, end = "<!-- generated:start -->", "<!-- generated:end -->"
    head, rest = old.split(start)
    new = f"{head}{start}\n\n{block()}\n\n{end}{rest.split(end)[1]}"
    if sys.argv[1:] == ["--check"]:
        if new != old:
            print("the status is not current: run python3 scripts/generate-status.py", file=sys.stderr)
            return 1
        return 0
    STATUS.write_text(new, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
