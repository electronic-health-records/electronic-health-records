#!/usr/bin/env python3
"""Every image is named by tag and digest where it is chosen, and Dependabot watches the place (NV-4, ER-8).

That is each `FROM` of a container file and each `image:` of a compose file; a script takes its image from a compose file
(scripts/image.sh), or names it with a digest.

A tag can be moved to other contents by whoever holds it; a digest cannot. The tag stays beside the digest so that a reader
sees the version and Dependabot knows what to follow. A pinned image gets no security fix until somebody takes the update,
so a container file whose directory has no `docker` entry in .github/dependabot.yml fails too, and a compose file whose
directory has no `docker-compose` entry.

Not looked at: images in GitHub workflows (GitHub starts a job's database before the repository is checked out, and
Dependabot does not move them), images built here (localhost/…, …:local, ${…}), and commands in documents.

Usage: python3 scripts/check-image-pins.py [root]     exit 0 when every one is pinned and watched
"""

import os
import re
import subprocess
import sys

NAME = re.compile(r"dockerfile|containerfile", re.I)
FROM = re.compile(r"^\s*FROM\s+(?:--\S+\s+)*(\S+)(?:\s+AS\s+(\S+))?\s*$", re.I)
COMPOSE = re.compile(r"^(docker-)?compose[\w.-]*\.ya?ml$", re.I)
IMAGE = re.compile(r"^\s*(?:-\s+)?image:\s*[\"']?([^\s\"'#]+)")
BUILT_HERE = re.compile(r"^(localhost/|\$\{)|:local$")
IN_SCRIPT = re.compile(r"(?:docker\.io|quay\.io|ghcr\.io|mcr\.microsoft\.com)/[\w./-]+(?::[\w.-]+)?(?:@sha256:[0-9a-f]+)?")
PINNED = re.compile(r"^\S+:[\w][\w.-]*@sha256:[0-9a-f]{64}$")


def tracked(root, wanted):
    listed = subprocess.run(
        ["git", "-C", root, "ls-files", "--cached", "--others", "--exclude-standard"],
        check=True, capture_output=True, text=True,
    ).stdout.splitlines()
    return sorted(p for p in listed if wanted(os.path.basename(p)) and os.path.isfile(os.path.join(root, p)))


def watched(root, kind):
    """The directories of Dependabot's entries of one kind."""
    with open(os.path.join(root, ".github", "dependabot.yml"), encoding="utf-8") as f:
        entries = re.split(r"^  - (?=package-ecosystem:)", f.read(), flags=re.M)[1:]
    found = set()
    for entry in entries:
        if re.match(rf"package-ecosystem:\s*[\"']?{kind}[\"']?\s*$", entry.splitlines()[0]):
            where = re.search(r"^    directory:\s*[\"']?(/[^\s\"']*)", entry, re.M)
            if where:
                found.add(where.group(1).strip("/"))
    return found


def problems(root):
    files, seen, said = tracked(root, NAME.search), watched(root, "docker"), []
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


def compose_problems(root):
    files, seen, said, others = tracked(root, COMPOSE.match), watched(root, "docker-compose"), [], 0
    for path in files:
        with open(os.path.join(root, path), encoding="utf-8") as f:
            images = [(n, m.group(1)) for n, m in ((n, IMAGE.match(line)) for n, line in enumerate(f, 1)) if m]
        images = [(n, image) for n, image in images if not BUILT_HERE.search(image)]
        others += len(images)
        said += [f"{path}:{n}: {image} is not pinned as name:tag@sha256:<digest>" for n, image in images if not PINNED.match(image)]
        if images and os.path.dirname(path) not in seen:
            said.append(f"{path}: .github/dependabot.yml has no docker-compose entry for /{os.path.dirname(path)}")
    if not others:
        said.append("no compose file names an image: look again")
    return files, said


def script_problems(root):
    files, said = tracked(root, lambda n: n.endswith(".sh") and not n.startswith("test_")), []
    for path in files:
        with open(os.path.join(root, path), encoding="utf-8") as f:
            for number, line in enumerate(f, 1):
                if line.lstrip().startswith("#"):
                    continue
                said += [
                    f"{path}:{number}: {image} has no digest: take it from a compose file with scripts/image.sh"
                    for image in IN_SCRIPT.findall(line) if not PINNED.match(image)
                ]
    return files, said


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    containers, said = problems(root)
    composes, more = compose_problems(root)
    said += more + script_problems(root)[1]
    for line in said:
        print(line)
    if said:
        print(f"{len(said)} problem(s) with images")
        return 1
    print(f"image pins: {len(containers)} container files and {len(composes)} compose files name every image by digest")
    return 0


if __name__ == "__main__":
    sys.exit(main())
