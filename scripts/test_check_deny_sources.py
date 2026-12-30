#!/usr/bin/env python3
"""Tests for check-deny-sources.py: python3 scripts/test_check_deny_sources.py"""

import importlib.util
import os
import subprocess
import tempfile
import unittest

here = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("check_deny_sources", os.path.join(here, "check-deny-sources.py"))
check = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check)

GOOD = '[sources]\nunknown-registry = "deny"\nunknown-git = "deny"\n'


class Sources(unittest.TestCase):
    def found(self, files):
        with tempfile.TemporaryDirectory() as root:
            subprocess.run(["git", "init", "-q", root], check=True)
            for path, text in files.items():
                os.makedirs(os.path.dirname(os.path.join(root, path)), exist_ok=True)
                with open(os.path.join(root, path), "w", encoding="utf-8") as f:
                    f.write(text)
            return check.problems(root)

    def test_both_denied_passes(self):
        self.assertEqual(self.found({"a/deny.toml": GOOD}), [])

    def test_a_warning_is_not_enough(self):
        said = self.found({"a/deny.toml": GOOD, "b/deny.toml": GOOD.replace('git = "deny"', 'git = "warn"')})
        self.assertEqual(said, ['b/deny.toml: [sources] does not say unknown-git = "deny"'])

    def test_saying_nothing_is_not_enough(self):
        self.assertEqual(len(self.found({"a/deny.toml": "[licenses]\nversion = 2\n"})), 2)

    def test_a_lock_file_with_no_policy_fails(self):
        said = self.found({"a/deny.toml": GOOD, "a/Cargo.lock": "", "a/fuzz/Cargo.lock": ""})
        self.assertEqual(said, ["a/fuzz/Cargo.lock: no deny.toml beside it"])

    def test_a_policy_beside_each_lock_file_passes(self):
        self.assertEqual(self.found({"a/deny.toml": GOOD, "a/Cargo.lock": ""}), [])

    def test_finding_no_file_fails(self):
        self.assertEqual(self.found({"a/other.toml": ""}), ["no deny.toml was found: look again"])


if __name__ == "__main__":
    unittest.main()
