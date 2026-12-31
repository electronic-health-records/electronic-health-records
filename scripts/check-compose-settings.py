#!/usr/bin/env python3
"""compose.yaml hands a container only the names it lists, so a setting it leaves out is dropped without a word.

Every name the clinician UI reads must reach its container from the shell that runs compose, or be listed
below with the reason it does not. A key with no value passes the name on only when it is set.

    python3 scripts/check-compose-settings.py [--self-test]
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
UI_NAMES = ROOT / "electronic-health-record-ui-with-svelte" / "src" / "env.ts"
# Names the compose file sets itself or leaves out on purpose, and why.
NOT_PASSED = {
    "ui": {"EHR_API_URL": "the stack's own API"},
}


def mapping(text, *path):
    """The names and raw values directly under a key path, in the indented mappings compose.yaml uses."""
    lines = [line for line in text.splitlines() if line.strip() and not line.lstrip().startswith("#")]
    at, indent = 0, -2
    for key in path:
        indent += 2
        head = re.compile(rf" {{{indent}}}{re.escape(key)}:( +&\S+)?")
        at = next((i for i in range(at, len(lines)) if head.fullmatch(lines[i])), None)
        if at is None:
            raise SystemExit(f"compose.yaml has no {'.'.join(path)}")
        at += 1
    found = {}
    for line in lines[at:]:
        if len(line) - len(line.lstrip()) <= indent:
            break
        entry = re.fullmatch(rf" {{{indent + 2}}}([A-Za-z0-9_<]+):(.*)", line)
        if entry:
            found[entry[1]] = entry[2].strip()
    return found


def read_names():
    ui = set(re.findall(r"^  ([A-Z][A-Z0-9_]+): \{ schema", UI_NAMES.read_text(encoding="utf-8"), re.M))
    if len(ui) < 8:
        raise SystemExit(f"found {len(ui)} UI settings: the scan is broken")
    return {"ui": ui}


def environments(text):
    ui = mapping(text, "services", "ui", "environment")
    return {"ui": ui}


def problems(text, names, not_passed):
    found = []
    for service, environment in environments(text).items():
        allowed = not_passed.get(service, {})
        for name in sorted(names[service]):
            value = environment.get(name)
            passed = value is not None and (value == "" or "${" + name in value)
            if not passed and name not in allowed:
                found.append(f"{service}: {name} is read and compose.yaml does not pass it on")
            if passed and name in allowed:
                found.append(f"{service}: {name} is passed on and also listed as not passed: drop the listing")
        found += [f"{service}: {name} is listed and nothing reads it" for name in sorted(set(allowed) - names[service])]
    return found


def self_test():
    text = """x-api-environment: &api-environment
  EHR_A: ${EHR_A:-}
  EHR_B:
  EHR_C: "fixed"

services:
  api:
    environment:
      <<: *api-environment
  ui:
    environment:
      EHR_B:
      # EHR_D:
"""
    names = {"ui": {"EHR_B", "EHR_D"}}
    got = problems(text, names, {})
    assert got == ["ui: EHR_D is read and compose.yaml does not pass it on"], got
    assert problems(text, names, {"ui": {"EHR_D": "why"}}) == []
    stale = problems(text, names, {"ui": {"EHR_B": "why", "EHR_D": "why", "EHR_Z": "why"}})
    assert len(stale) == 2, stale
    print("check-compose-settings: self-test passed")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    found = problems((ROOT / "compose.yaml").read_text(encoding="utf-8"), read_names(), NOT_PASSED)
    for line in found:
        print(f"check-compose-settings: {line}", file=sys.stderr)
    if not found:
        print("compose settings ok")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
