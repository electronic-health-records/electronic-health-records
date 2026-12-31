#!/usr/bin/env python3
"""compose.yaml hands a container only the names it lists, so a setting it leaves out is dropped without a word.

Every name the service or the clinician UI reads must reach its container from the shell that runs compose, or be listed
below with the reason it does not. A key with no value passes the name on only when it is set. Nothing else is passed to
either, and a service with no published port must be one that another is given the address of.

    python3 scripts/check-compose-settings.py [--self-test]
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SERVICE_NAMES = ROOT / "electronic-health-record-service-with-rust" / "src" / "setting_names.rs"
UI_NAMES = ROOT / "electronic-health-record-ui-with-svelte" / "src" / "env.ts"
# What the web framework reads for the service, which setting_names.rs does not list.
FRAMEWORK_NAMES = {"APP_ENV", "DB_ALLOW_INSECURE", "DB_URL", "PORT", "TRUSTED_PROXIES"}
# Names the compose file sets itself or leaves out on purpose, and why.
NOT_PASSED = {
    "api": {
        "EHR_ALLOW_UNKEYED_AUDIT": "on in this stack, which holds made-up data",
        "EHR_REQUIRE_AUTH": "always on in this stack",
    },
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


def service_names():
    listed = re.search(r"pub const READ: &\[&str\] = &\[(.*?)\n\];", SERVICE_NAMES.read_text(encoding="utf-8"), re.S)
    names = set(re.findall(r'"(EHR_[A-Z0-9_]+)"', listed[1] if listed else ""))
    if len(names) < 40:
        raise SystemExit(f"found {len(names)} service settings: the scan is broken")
    return names


def unread(text, ui_names, api_names):
    """Names handed to the service or the UI that neither reads."""
    api = mapping(text, "x-api-environment") | mapping(text, "services", "api", "environment")
    api.pop("<<", None)
    ui = mapping(text, "services", "ui", "environment")
    return [f"api: {n} is set and the service does not read it" for n in sorted(set(api) - api_names - FRAMEWORK_NAMES)] + [
        f"ui: {n} is set and the UI does not read it" for n in sorted(set(ui) - ui_names)
    ]


def unused_services(text):
    """A service with no published port is used only if another names it as a host, or waits for it to finish."""
    found = []
    names = list(mapping(text, "services"))
    values = list(mapping(text, "x-api-environment").values())
    for name in names:
        if "environment" in mapping(text, "services", name):
            values += mapping(text, "services", name)["environment"].split()  # an alias such as *api-environment
            values += mapping(text, "services", name, "environment").values()
    for name in names:
        if "ports" in mapping(text, "services", name):
            continue
        host = any(re.search(rf"[@/]{re.escape(name)}(?=[:/]|$)", value) for value in values)
        job = re.search(rf"\n +{re.escape(name)}:\n +condition: service_completed_successfully", text)
        if not host and not job:
            found.append(f"{name}: publishes no port, and no other service is given its address")
    return found


def read_names():
    ui = set(re.findall(r"^  ([A-Z][A-Z0-9_]+): \{ schema", UI_NAMES.read_text(encoding="utf-8"), re.M))
    if len(ui) < 8:
        raise SystemExit(f"found {len(ui)} UI settings: the scan is broken")
    return {"api": service_names(), "ui": ui}


def environments(text):
    api = mapping(text, "services", "api", "environment")
    if api.pop("<<", "") != "*api-environment":
        raise SystemExit("the api service no longer takes *api-environment")
    ui = mapping(text, "services", "ui", "environment")
    return {"api": mapping(text, "x-api-environment") | api, "ui": ui}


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


def _made_up(value):
    """The self-test's own setting names, written ~A so that no scan of this file reads one as a real setting."""
    if isinstance(value, str):
        return value.replace("~", "EHR_")
    if isinstance(value, dict):
        return {_made_up(k): _made_up(v) for k, v in value.items()}
    return type(value)(_made_up(v) for v in value)


def self_test():
    stack = """x-api-environment: &api-environment
  DB_URL: postgres://u@db:5432/x
  SMTP_HOST: localhost

services:
  db:
    image: x
  cache:
    image: docker.io/library/cache:8
  job:
    image: x
  api:
    environment:
      <<: *api-environment
    ports:
      - "1:1"
    depends_on:
      job:
        condition: service_completed_successfully
  ui:
    environment:
      ~B:
      ~OLD: x
    ports:
      - "2:2"
"""
    stack = _made_up(stack)
    assert unused_services(stack) == ["cache: publishes no port, and no other service is given its address"]
    assert unread(stack, _made_up({"~B"}), _made_up({"~A"})) == _made_up([
        "api: SMTP_HOST is set and the service does not read it",
        "ui: ~OLD is set and the UI does not read it",
    ])
    text = """x-api-environment: &api-environment
  ~A: ${~A:-}
  ~B:
  ~C: "fixed"

services:
  api:
    environment:
      <<: *api-environment
  ui:
    environment:
      ~B:
      # ~D:
"""
    text = _made_up(text)
    names = _made_up({"api": {"~A", "~B", "~C"}, "ui": {"~B", "~D"}})
    got = problems(text, names, {})
    assert got == _made_up([
        "api: ~C is read and compose.yaml does not pass it on",
        "ui: ~D is read and compose.yaml does not pass it on",
    ]), got
    assert problems(text, names, _made_up({"api": {"~C": "why"}, "ui": {"~D": "why"}})) == []
    stale = problems(text, names, _made_up({"api": {"~A": "why", "~C": "why", "~Z": "why"}, "ui": {"~D": "why"}}))
    assert len(stale) == 2, stale
    print("check-compose-settings: self-test passed")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    text = (ROOT / "compose.yaml").read_text(encoding="utf-8")
    names = read_names()
    found = problems(text, names, NOT_PASSED) + unread(text, names["ui"], names["api"]) + unused_services(text)
    for line in found:
        print(f"check-compose-settings: {line}", file=sys.stderr)
    if not found:
        print("compose settings ok")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
