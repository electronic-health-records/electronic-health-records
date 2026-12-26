#!/usr/bin/env python3
"""Every container file names its base images by tag and digest, and Dependabot watches it (NV-4).

A tag can be moved to other contents by whoever holds it; a digest cannot. The tag stays beside the digest so that a reader
sees the version and Dependabot knows what to follow. A pinned image gets no security fix until somebody takes the update,
so a container file whose directory has no `docker` entry in .github/dependabot.yml fails too.

Usage: python3 scripts/check-image-pins.py [root]     exit 0 when every one is pinned and watched
"""

import os
import re
import subprocess
import sys

NAME = re.compile(r"dockerfile|containerfile", re.I)
FROM = re.compile(r"^\s*FROM\s+(?:--\S+\s+)*(\S+)(?:\s+AS\s+(\S+))?\s*$", re.I)
PINNED = re.compile(r"^\S+:[\w][\w.-]*@sha256:[0-9a-f]{64}$")


def container_files(root):
    listed = subprocess.run(
        ["git", "-C", root, "ls-files", "--cached", "--others", "--exclude-standard"],
        check=True, capture_output=True, text=True,
    ).stdout.splitlines()
    return sorted(p for p in listed if NAME.search(os.path.basename(p)) and os.path.isfile(os.path.join(root, p)))


def watched(root):
    """The directories of Dependabot's `docker` entries."""
    with open(os.path.join(root, ".github", "dependabot.yml"), encoding="utf-8") as f:
        entries = re.split(r"^  - (?=package-ecosystem:)", f.read(), flags=re.M)[1:]
    found = set()
    for entry in entries:
        if re.match(r"package-ecosystem:\s*[\"']?docker[\"']?\s*$", entry.splitlines()[0]):
            where = re.search(r"^    directory:\s*[\"']?(/[^\s\"']*)", entry, re.M)
            if where:
                found.add(where.group(1).strip("/"))
    return found


def problems(root):
    files, seen, said = container_files(root), watched(root), []
    if not files:
        said.append("no container file was found: look again")
    for path in files:
        stages, images = set(), 0
        with open(os.path.join(root, path), encoding="utf-8") as f:
            for number, line in enumerate(f, 1):
                if not re.match(r"\s*FROM\s", line, re.I):
                    continue
                match = FROM.match(line)
                if not match:
                    said.append(f"{path}:{number}: this FROM line could not be read: {line.strip()}")
                    continue
                image, stage = match.groups()
                images += 1
                if image.lower() not in stages and image != "scratch" and not PINNED.match(image):
                    said.append(f"{path}:{number}: {image} is not pinned as name:tag@sha256:<digest>")
                if stage:
                    stages.add(stage.lower())
        if not images:
            said.append(f"{path}: no FROM line")
        if os.path.dirname(path) not in seen:
            said.append(f"{path}: .github/dependabot.yml has no docker entry for /{os.path.dirname(path)}")
    return files, said


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    files, said = problems(root)
    for line in said:
        print(line)
    if said:
        print(f"{len(said)} problem(s) in the container files")
        return 1
    print(f"image pins: {len(files)} container files name every base image by digest, and Dependabot watches each")
    return 0


if __name__ == "__main__":
    sys.exit(main())
