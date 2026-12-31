#!/usr/bin/env python3
"""Every SvelteKit UI is linted by ESLint, not by Prettier alone (audit of 31 December 2026, finding 33).

A UI whose `lint` only checks format passes unused variables, unreachable code and Svelte mistakes.
"""

import json
import pathlib
import subprocess
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent


def uis():
    listed = subprocess.run(
        ["git", "-C", str(ROOT), "ls-files", "-z", "--", "*ui-with-svelte/package.json"],
        capture_output=True,
        check=True,
    ).stdout.decode()
    return [ROOT / path for path in listed.split("\0") if path]


class UiLint(unittest.TestCase):
    def test_every_ui_runs_eslint(self):
        found = uis()
        self.assertGreaterEqual(len(found), 6, "the scan is broken")
        without = [
            str(manifest.parent.relative_to(ROOT))
            for manifest in found
            if "eslint ." not in json.loads(manifest.read_text(encoding="utf-8"))["scripts"].get("lint", "")
            or not (manifest.parent / "eslint.config.js").is_file()
        ]
        self.assertEqual(without, [], "lint does not run eslint over the project")


if __name__ == "__main__":
    unittest.main()
