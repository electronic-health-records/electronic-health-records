#!/usr/bin/env python3
"""Tests of check-image-pins.py on small repositories made here."""

import importlib.util
import os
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
print("check-image-pins: all tests passed")
