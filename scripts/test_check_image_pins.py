#!/usr/bin/env python3
"""Tests of check-image-pins.py on small repositories made here."""

import glob
import importlib.util
import os
import re
import subprocess
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("pins", os.path.join(HERE, "check-image-pins.py"))
pins = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pins)

D = "@sha256:" + "a" * 64
WATCH = 'version: 2\nupdates:\n  - package-ecosystem: docker\n    directory: /app\n    schedule:\n      interval: weekly\n'


def said(text, watch=WATCH, name="Containerfile"):
    with tempfile.TemporaryDirectory() as root:
        subprocess.run(["git", "init", "-q", root], check=True)
        for path, body in {f"app/{name}": text, ".github/dependabot.yml": watch}.items():
            os.makedirs(os.path.dirname(os.path.join(root, path)), exist_ok=True)
            with open(os.path.join(root, path), "w", encoding="utf-8") as f:
                f.write(body)
        return pins.problems(root)[1]


good = f"FROM docker.io/library/rust:1-slim{D} AS builder\nFROM --platform=linux/amd64 debian:13{D}\nFROM builder\nFROM scratch\n"
assert said(good) == [], said(good)
for bad in ("rust:1-slim", f"rust{D}", "rust:1-slim@sha256:abc", "rust"):
    for name in ("Containerfile", "Dockerfile", "Containerfile.test"):
        found = said(f"FROM {bad}\n", name=name)
        assert len(found) == 1 and "is not pinned" in found[0], (bad, name, found)
# A stage is one only after the line that names it.
assert "is not pinned" in said(f"FROM late\nFROM rust:1{D} AS late\n")[0]
assert "could not be read" in said(f"FROM rust:1{D} AS a b\n")[0]
assert "no FROM line" in said("RUN true\n")[0]
# Watched by nobody, by another directory's entry, or by an entry of another kind.
for watch in ("version: 2\nupdates:\n", WATCH.replace("/app", "/apps"), WATCH.replace("docker", "docker-compose")):
    found = said(good, watch)
    assert len(found) == 1 and "no docker entry for /app" in found[0], (watch, found)


def tree(files, look):
    with tempfile.TemporaryDirectory() as root:
        subprocess.run(["git", "init", "-q", root], check=True)
        for path, body in files.items():
            os.makedirs(os.path.dirname(os.path.join(root, path)), exist_ok=True)
            with open(os.path.join(root, path), "w", encoding="utf-8") as f:
                f.write(body)
        return look(root)[1]


WATCH_COMPOSE = WATCH.replace("docker", "docker-compose")
stack = f"x-db: &db\n  image: docker.io/library/postgres:19{D}\nservices:\n  a:\n    image: ours:local\n  b:\n    image: localhost/x:1\n  c:\n    image: ${{X:-y}}\n"
for name in ("compose.yaml", "compose.test.yml", "docker-compose.yml"):
    composed = lambda text, watch=WATCH_COMPOSE: tree({f"app/{name}": text, ".github/dependabot.yml": watch}, pins.compose_problems)
    assert composed(stack) == [], composed(stack)
    assert "no docker-compose entry for /app" in composed(stack, WATCH)[0]
    found = composed(stack.replace(D, ""))
    assert len(found) == 1 and f"app/{name}:2: docker.io/library/postgres:19 is not pinned" in found[0], found
assert "look again" in composed("services:\n  a:\n    image: ours:local\n")[0]

scripted = lambda text, name="run.sh": tree({f"app/{name}": text, ".github/dependabot.yml": WATCH}, pins.script_problems)
assert scripted(f"# docker.io/library/a:1\npodman run docker.io/library/a:1{D} x\n") == []
assert "a:1 has no digest" in scripted("podman run \"${I:-docker.io/library/a:1}\"\n")[0]
assert scripted("echo quay.io/a/b\n") and not scripted("echo quay.io/a/b\n", "test_run.sh")

# scripts/image.sh: the one image of a name, with its digest; none or two different ones is an error.
image = lambda text, name="postgres": tree(
    {"compose.yaml": text},
    lambda root: (0, subprocess.run(["sh", os.path.join(HERE, "image.sh"), name, os.path.join(root, "compose.yaml")], capture_output=True, text=True)),
)
two = f"    image: docker.io/library/postgres:19{D}\n    image: docker.io/library/redis:7{D}\n"
assert image(two + two).stdout == f"docker.io/library/postgres:19{D}\n"
for wrong in (image(two, "caddy"), image(two + f"    image: docker.io/library/postgres:18{D}\n")):
    assert wrong.returncode == 1 and wrong.stdout == "" and "image.sh" in wrong.stderr, wrong
# Every script that takes its image from the compose files finds one. Removing an unused service from compose.yaml
# once left podman-redis.sh with no image, which only the hosted run of the live Redis tests showed.
ROOT = os.path.dirname(HERE)
CALL = re.compile(r'image\.sh"? ([a-z]+)(?: "([^"\n]*(?:\$\([^)]*\))?[^"\n]*compose[^"\n]*)")?\)')
asked = []
for script in sorted(glob.glob(os.path.join(HERE, "**", "*.sh"), recursive=True)):
    with open(script, encoding="utf-8") as handle:
        for name, given in CALL.findall(handle.read()):
            if given.startswith("$here/"):
                continue  # a deployment's own file, beside its script
            relative = given.replace('$(dirname "$0")/../', "").replace("$root/", "")
            asked.append((os.path.relpath(script, ROOT), name, relative or "compose.yaml"))
assert any(name == "redis" for _, name, _ in asked) and len(asked) > 5, asked
for script, name, compose in asked:
    got = subprocess.run(["sh", os.path.join(HERE, "image.sh"), name, os.path.join(ROOT, compose)], capture_output=True, text=True)
    assert got.returncode == 0, f"{script} takes {name} from {compose}: {got.stderr}"
print("check-image-pins: all tests passed")
