#!/usr/bin/env python3
"""Every `deny.toml` refuses a crate from an unknown registry or a git repository (CQ-23).

cargo-deny's own default is to warn, and a warning in a green job is read by nobody, so a dependency taken from
somewhere other than crates.io would pass. A crate that must come from elsewhere is allowed by name, with
`allow-registry` or `allow-git`, where a reviewer sees it.

Not looked at: a Cargo workspace with no `deny.toml` at all, which `scripts/cargo-deny.sh` does not check either.

Usage: python3 scripts/check-deny-sources.py [root]     exit 0 when every file refuses both
"""

import os
import subprocess
import sys
import tomllib

KEYS = ("unknown-registry", "unknown-git")


def problems(root):
    listed = subprocess.run(
        ["git", "-C", root, "ls-files", "--cached", "--others", "--exclude-standard"],
        check=True, capture_output=True, text=True,
    ).stdout.splitlines()
    files = sorted(p for p in listed if os.path.basename(p) == "deny.toml" and os.path.isfile(os.path.join(root, p)))
    if not files:
        return ["no deny.toml was found: look again"]
    said = []
    for path in files:
        with open(os.path.join(root, path), "rb") as f:
            sources = tomllib.load(f).get("sources", {})
        said += [f'{path}: [sources] does not say {key} = "deny"' for key in KEYS if sources.get(key) != "deny"]
    return said


def main():
    root = sys.argv[1] if len(sys.argv) > 1 else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    said = problems(root)
    if said:
        print("\n".join(f"check-deny-sources: {p}" for p in said), file=sys.stderr)
        return 1
    print("deny sources ok: every deny.toml refuses unknown registries and git sources")
    return 0


if __name__ == "__main__":
    sys.exit(main())
