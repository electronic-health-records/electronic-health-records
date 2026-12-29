#!/usr/bin/env python3
"""Print the release version only if the API, UI and (on a push) tag agree."""

import json
from pathlib import Path
import re
import sys
import tomllib


def crate_version(directory):
    with (Path(directory) / "Cargo.toml").open("rb") as manifest:
        return tomllib.load(manifest)["package"]["version"]


def main(event, ref, api_dir, matcher_dir, ui_dir):
    api = crate_version(api_dir)
    matcher = crate_version(matcher_dir)
    ui = json.loads((Path(ui_dir) / "package.json").read_text(encoding="utf-8"))["version"]
    if event not in ("push", "workflow_dispatch"):
        sys.exit(f"Unexpected release event {event}")
    tag = ref if event == "push" else f"v{api}"
    if not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+", tag):
        sys.exit("Release tag must be vX.Y.Z")
    version = tag[1:]
    if version != api:
        sys.exit(f"::error::tag {tag} does not match the API crate version {api}")
    if version != ui:
        sys.exit(f"::error::tag {tag} does not match the UI package version {ui}")
    print(f"::notice::matcher crate {matcher}, UI package {ui}", file=sys.stderr)
    print(version)


if __name__ == "__main__":
    main(*sys.argv[1:])
