#!/usr/bin/env python3
"""Tests for check-versions.py (EH-27): a made-up tree, one disagreement at a time."""

import os
import subprocess
import sys
import tempfile
import unittest

CHECK = os.path.join(os.path.dirname(os.path.abspath(__file__)), "check-versions.py")

TREE = {
    "rust-toolchain.toml": '[toolchain]\nchannel = "1.100.1"\n',
    "AGENTS.md": "Service 0.5.0, matcher 0.14.0 (crates.io). Rust 1.100.1 (minimum supported 1.99 for the services, "
                 "which need it, and 1.98 for the matcher).\n",
    "service/Cargo.toml": '[package]\nname = "electronic-health-record"\nversion = "0.5.0"\nrust-version = "1.99"\n',
    "matcher/Cargo.toml": '[package]\nname = "electronic-health-record-matcher"\nversion = "0.14.0"\n'
                          'rust-version = "1.98"\n',
    "work/Cargo.toml": '[workspace]\nmembers = ["part"]\n[workspace.package]\nversion = "0.56.0"\n',
    "work/part/Cargo.toml": '[package]\nname = "part"\nversion.workspace = true\n',
}


class CheckVersions(unittest.TestCase):
    def run_check(self, **documents):
        with tempfile.TemporaryDirectory() as root:
            tree = dict(TREE)
            tree.update({name.replace("__", "/").replace("_md", ".md"): text for name, text in documents.items()})
            for name, text in tree.items():
                path = os.path.join(root, name)
                os.makedirs(os.path.dirname(path), exist_ok=True)
                with open(path, "w", encoding="utf-8") as handle:
                    handle.write(text)
            return subprocess.run([sys.executable, CHECK, root], capture_output=True, text=True)

    def fails(self, expected, **documents):
        done = self.run_check(**documents)
        self.assertEqual(done.returncode, 1, done.stdout + done.stderr)
        self.assertIn(expected, done.stderr)

    def passes(self, **documents):
        done = self.run_check(**documents)
        self.assertEqual(done.returncode, 0, done.stderr)
        return done.stdout

    def test_a_tree_that_agrees_passes_and_counts_what_it_read(self):
        self.assertIn("5 statements agree", self.passes())

    def test_the_status_line_names_each_stale_version(self):
        stale = TREE["AGENTS.md"].replace("matcher 0.14.0", "matcher 0.13.0").replace("1.99 for", "1.97 for")
        done = self.run_check(AGENTS_md=stale)
        self.assertIn("says matcher 0.13.0, the manifest says 0.14.0", done.stderr)
        self.assertIn("minimum Rust of electronic-health-record 1.97, the manifest says 1.99", done.stderr)

    def test_a_name_on_the_status_line_with_no_manifest_fails(self):
        self.fails("no manifest holds a version",
                   AGENTS_md=TREE["AGENTS.md"].replace("matcher 0.14.0", "gateway 0.14.0"))

    def test_a_status_line_that_is_gone_fails(self):
        self.fails("no status line", AGENTS_md="Nothing here.\n")

    def test_a_current_version_is_read_against_the_crate_above_it(self):
        self.passes(work__part__AGENTS_md="**Current version: v0.56.0**\n")
        self.fails("work/part/docs/x.md:1: says part 0.51.0",
                   work__part__docs__x_md="per-release changelog (currently **v0.51.0**)\n")
        self.fails("says part 0.51.0",
                   work__part__AGENTS__index_md="Detailed reference documentation for Part (**v0.51.0**).\n")

    def test_a_current_version_with_no_crate_above_it_fails(self):
        self.fails("no manifest holds a version", docs__x_md="Current version: v1.0.0\n")

    def test_a_named_crate_and_the_service_are_read_anywhere(self):
        self.fails("says part 0.1.0", docs__x_md="The sibling `part` is at v0.1.0.\n")
        self.fails("says electronic-health-record 0.4.0", docs__plan2_md="This covers service version 0.4.0.\n")

    def test_an_install_snippet_must_accept_the_version(self):
        self.passes(docs__x_md='electronic-health-record-matcher = "0.14"\n')
        self.fails("says electronic-health-record-matcher 0.13",
                   docs__x_md='electronic-health-record-matcher = { version = "0.13", features = [] }\n')
        self.fails("says part 0.55.0", docs__x_md="cargo add part@0.55.0\n")
        # A caret on a zero version does not reach the next minor.
        self.fails("says part 0", docs__x_md='part = "0.5"\n')

    def test_a_guide_states_the_pinned_rust(self):
        self.fails("says Rust 1.99.1", work__part__README_md="Needs Rust 1.99.1.\n")

    def test_history_is_left_alone(self):
        old = "Current version: v0.1.0. Rust 1.0.0.\n"
        self.passes(work__part__CHANGELOG_md=old, work__part__tasks_md=old, work__part__plan_md=old)
        self.passes(docs__x_md="Since matcher 0.9.0 they give review; built with Rust 1.99.1.\n")


if __name__ == "__main__":
    unittest.main()
