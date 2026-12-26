#!/usr/bin/env python3
"""Check containerization rules from spec/containerization-with-podman/index.md (PD-5).

    python3 scripts/check-containers.py
    python3 scripts/check-containers.py --self-test

Checks:
- Zero files named `Dockerfile` exist in git-tracked files (must be `Containerfile`).
- Every `FROM` line in every `Containerfile` is `scratch`, a prior stage alias, or digest-pinned (`@sha256:...`).
- Every final stage in every `Containerfile` sets an explicit numeric non-root `USER <uid>:<gid>` (uid > 0).
- Every `ENTRYPOINT`, `CMD`, and `HEALTHCHECK CMD` in every `Containerfile` uses JSON exec form (`[...]`).
- Compose files bind dev/test ports to `127.0.0.1:` (except example-deployment's configurable edge bind).
- `governance/container-supply-chain.csv` and `governance/container-vuln-exceptions.csv` exist, parse, and have no expired dates.
"""
import csv
import datetime
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DIGEST_REF = re.compile(r"^[a-z0-9.-]+/[a-z0-9._/-]+:[^@\s]+@sha256:[0-9a-f]{64}$")
NUMERIC_USER = re.compile(r"^([1-9][0-9]*):([0-9]+)$")


def check_containerfile(path: str, text: str) -> list[str]:
    problems = []
    stages = set()
    final_user = None
    for raw in text.splitlines():
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if line.upper().startswith("FROM "):
            parts = line.split()
            ref = parts[1]
            final_user = None
            if ref != "scratch" and ref not in stages and not DIGEST_REF.match(ref):
                problems.append(f"{path}: FROM '{ref}' is not scratch, a stage alias, or digest-pinned")
            if len(parts) >= 4 and parts[2].upper() == "AS":
                stages.add(parts[3])
        elif line.upper().startswith("USER "):
            final_user = line.split(None, 1)[1].strip()
        elif line.upper().startswith(("ENTRYPOINT ", "CMD ")):
            arg = line.split(None, 1)[1].strip()
            if not arg.startswith("["):
                problems.append(f"{path}: '{line[:60]}' must use exec form [...]")
        elif line.upper().startswith("HEALTHCHECK "):
            idx = line.upper().find("CMD ")
            if idx != -1:
                arg = line[idx + 4 :].strip()
                if not arg.startswith("["):
                    problems.append(f"{path}: HEALTHCHECK CMD must use exec form [...]")
    if final_user is None or not NUMERIC_USER.match(final_user):
        problems.append(f"{path}: final stage USER '{final_user}' must be explicit numeric non-root <uid>:<gid>")
    return problems


def check_compose_ports(path: str, text: str) -> list[str]:
    problems = []
    if path == "operations/example-deployment/compose.yaml":
        return problems
    in_ports = False
    ports_indent = 0
    for lineno, raw in enumerate(text.splitlines(), 1):
        stripped = raw.strip()
        if not stripped or stripped.startswith("#"):
            continue
        indent = len(raw) - len(raw.lstrip(" "))
        if stripped == "ports:":
            in_ports = True
            ports_indent = indent
            continue
        if in_ports:
            if indent <= ports_indent:
                in_ports = False
            elif stripped.startswith("- "):
                val = stripped[2:].strip().strip('"').strip("'")
                if not val.startswith("127.0.0.1:"):
                    problems.append(f"{path}:{lineno}: port '{val}' is not bound to 127.0.0.1:")
    return problems


def check_csvs(root: pathlib.Path, today: datetime.date) -> list[str]:
    problems = []
    sc = root / "governance" / "container-supply-chain.csv"
    if not sc.exists():
        problems.append("missing governance/container-supply-chain.csv")
    else:
        with sc.open(encoding="utf-8", newline="") as fh:
            rows = list(csv.DictReader(fh))
        if not rows:
            problems.append("governance/container-supply-chain.csv has no rows")
        for r in rows:
            if r.get("docker_or_google") == "yes" and not (r.get("replacement_or_rebuild_path") or "").strip():
                problems.append(f"container-supply-chain.csv row {r.get('id')}: missing replacement_or_rebuild_path")

    ex = root / "governance" / "container-vuln-exceptions.csv"
    if not ex.exists():
        problems.append("missing governance/container-vuln-exceptions.csv")
    else:
        with ex.open(encoding="utf-8", newline="") as fh:
            rows = list(csv.DictReader(fh))
        for r in rows:
            try:
                exp = datetime.date.fromisoformat((r.get("expiry") or "").strip())
            except ValueError:
                problems.append(f"container-vuln-exceptions.csv row {r.get('id')}: invalid expiry")
                continue
            if exp < today:
                problems.append(f"container-vuln-exceptions.csv row {r.get('id')}: expired on {exp}")
            for col in ("reason", "owner", "mitigation"):
                if not (r.get(col) or "").strip():
                    problems.append(f"container-vuln-exceptions.csv row {r.get('id')}: empty {col}")
    return problems


def self_test() -> int:
    good = "FROM scratch AS off\nFROM docker.io/library/debian:13-slim@sha256:" + "a" * 64 + "\nUSER 10001:10001\nCMD [\"/app/bin\"]\n"
    assert check_containerfile("good", good) == []
    bad_user = "FROM scratch\nUSER ehr\nCMD [\"/app/bin\"]\n"
    assert any("USER" in p for p in check_containerfile("bad", bad_user))
    bad_cmd = "FROM scratch\nUSER 1000:1000\nCMD /app/bin\n"
    assert any("exec form" in p for p in check_containerfile("bad", bad_cmd))
    bad_port = "services:\n  db:\n    ports:\n      - \"5432:5432\"\n"
    assert check_compose_ports("compose.test.yaml", bad_port)
    print("check-containers: self-test passed")
    return 0


def main(argv: list[str]) -> int:
    if argv == ["--self-test"]:
        return self_test()
    problems = []
    tracked = subprocess.run(["git", "ls-files"], cwd=ROOT, capture_output=True, text=True, check=True).stdout.splitlines()
    for path in tracked:
        name = pathlib.PurePosixPath(path).name
        if name == "Dockerfile" or name.startswith("Dockerfile."):
            problems.append(f"{path}: rename to Containerfile")
        elif name == "Containerfile" or name.startswith("Containerfile."):
            problems.extend(check_containerfile(path, (ROOT / path).read_text(encoding="utf-8")))
        elif re.fullmatch(r"compose(\.[a-z0-9-]+)?\.ya?ml", name):
            problems.extend(check_compose_ports(path, (ROOT / path).read_text(encoding="utf-8")))
    problems.extend(check_csvs(ROOT, datetime.date.today()))
    if problems:
        for p in problems:
            print(f"check-containers: {p}", file=sys.stderr)
        return 1
    print("containers ok: no Dockerfiles, digest-pinned FROM, numeric non-root USER, exec-form commands, loopback dev ports, valid supply-chain and exception CSVs")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
