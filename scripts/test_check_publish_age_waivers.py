#!/usr/bin/env python3
"""Tests for check-publish-age-waivers.py (EH-28)."""

import os
import subprocess
import sys
import tempfile
import unittest

CHECK = os.path.join(os.path.dirname(os.path.abspath(__file__)), "check-publish-age-waivers.py")
WORKSPACE = "ui/pnpm-workspace.yaml"
REGISTER = "| Date | What |\n|---|---|\n| 2026-01-02 | `left-pad@1.0.0`, `@own/*` |\n"


class Waivers(unittest.TestCase):
    def run_check(self, files):
        with tempfile.TemporaryDirectory() as root:
            tree = {"docs/security/publish-age-waivers.md": REGISTER}
            tree.update(files)
            for name, text in tree.items():
                path = os.path.join(root, name)
                os.makedirs(os.path.dirname(path), exist_ok=True)
                with open(path, "w", encoding="utf-8") as handle:
                    handle.write(text)
            return subprocess.run([sys.executable, CHECK, root], capture_output=True, text=True)

    def passes(self, files):
        done = self.run_check(files)
        self.assertEqual(done.returncode, 0, done.stderr)
        return done.stdout

    def fails(self, expected, files):
        done = self.run_check(files)
        self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
        self.assertIn(expected, done.stderr)

    def test_listed_exemptions_pass(self):
        text = "a: 1\nminimumReleaseAgeExclude:\n  # why\n  - \"@own/*\"\n  - 'left-pad@1.0.0'\nb:\n  - not-one\n"
        self.assertIn("2 exemptions", self.passes({WORKSPACE: text}))

    def test_an_unlisted_exemption_fails_in_either_form(self):
        self.fails("right-pad@2.0.0 is exempt", {WORKSPACE: "minimumReleaseAgeExclude:\n- right-pad@2.0.0\n"})
        self.fails("right-pad is exempt", {WORKSPACE: 'minimumReleaseAgeExclude: ["right-pad"]\n'})

    def test_each_override_spelling_needs_a_row_for_its_date(self):
        for said in ("CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow", 'registry.global-min-publish-age="0 seconds"',
                     "--config.minimum-release-age=0", "**Cooldown exception:** x", "**Approved exception:** x",
                     "the refresh skipped the cooldown", "publication skips the 2-day cooldown"):
            with self.subTest(said=said):
                self.fails("a waiver on 2026-03-04", {"CHANGELOG.md": f"## 2026-03-04 - x\n- {said}\n"})
                self.passes({"CHANGELOG.md": f"## [1.0.0] - 2026-01-02\n- {said}\n"})

    def test_waiting_out_the_age_is_not_a_waiver(self):
        self.passes({"CHANGELOG.md": "## 2026-03-04 - x\n- all past the two-day cooldown, with no exception to it\n"})


if __name__ == "__main__":
    unittest.main()
