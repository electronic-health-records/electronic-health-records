#!/usr/bin/env python3
"""Tests for check-doc-claims.py: a made-up tree, one disagreement at a time."""

import os
import subprocess
import sys
import tempfile
import unittest

CHECK = os.path.join(os.path.dirname(os.path.abspath(__file__)), "check-doc-claims.py")
SERVICE = "electronic-health-record-service-with-rust"
SWIFT = "electronic-health-record-mobile-app-with-swift"


def diagram(*edges):
    return "# Record\n\n```mermaid\nflowchart LR\n" + "".join(f"  {e}\n" for e in edges) + "```\n"


TREE = {
    "README.md": diagram("apps -.-> api", "db -. nothing enqueues yet .-> outbox", "ui -- signs in --> idp"),
    f"{SERVICE}/src/outbox.rs": "//! Nothing calls [`enqueue`] yet.\npub async fn enqueue() {}\n",
    f"{SWIFT}/Sources/View.swift": "struct View {}\n",
    f"{SWIFT}/Tests/ViewTests.swift": "let s = URLSession.shared\n",
}


class Claims(unittest.TestCase):
    def run_on(self, **changes):
        tree = dict(TREE)
        tree.update(changes.get("files", {}))
        with tempfile.TemporaryDirectory() as root:
            for path, text in tree.items():
                full = os.path.join(root, path)
                os.makedirs(os.path.dirname(full), exist_ok=True)
                with open(full, "w", encoding="utf-8") as handle:
                    handle.write(text)
            return subprocess.run([sys.executable, CHECK, root], capture_output=True, text=True)

    def assert_fails(self, words, files):
        result = self.run_on(files=files)
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn(words, result.stderr)

    def test_a_tree_that_agrees_passes(self):
        result = self.run_on()
        self.assertEqual(result.returncode, 0, result.stderr)

    def test_a_solid_line_from_the_apps_needs_an_http_client(self):
        files = {"README.md": diagram("apps --> api")}
        self.assert_fails("neither app has an HTTP client", files)
        files[f"{SWIFT}/Sources/Client.swift"] = "let s = URLSession.shared\n"
        self.assertEqual(self.run_on(files=files).returncode, 0)

    def test_a_solid_line_into_the_outbox_needs_a_caller(self):
        files = {"README.md": diagram("db --> outbox")}
        self.assert_fails("nothing in the service calls outbox::enqueue", files)
        files[f"{SERVICE}/src/writes.rs"] = "crate::outbox::enqueue(&mut tx, event).await?;\n"
        self.assertEqual(self.run_on(files=files).returncode, 0)

    def test_a_readme_with_no_diagram_is_not_a_pass(self):
        self.assert_fails("no mermaid diagram", {"README.md": "# Record\n"})


if __name__ == "__main__":
    unittest.main()
