#!/usr/bin/env python3
"""Tests for check-doc-claims.py: a made-up tree, one disagreement at a time."""

import json
import os
import subprocess
import sys
import tempfile
import unittest

CHECK = os.path.join(os.path.dirname(os.path.abspath(__file__)), "check-doc-claims.py")
SERVICE = "electronic-health-record-service-with-rust"
SWIFT = "electronic-health-record-mobile-app-with-swift"


def openapi(*paths, public=("/_dependencies", "/_health/live", "/metrics")):
    body = {p: {"get": {}} for p in paths}
    body.update({p: {"get": {"x-ehr-public": True}} for p in public})
    return json.dumps({"paths": body})


def surface(*rows, sentence="All routes except the probes, `/_dependencies` and `/metrics` require a valid bearer token (built)."):
    table = "".join(f"| {name} | GET | {status} |\n" for name, status in rows)
    return f"## 9. API Surface\n\n| Path | Method | Status |\n|---|---|---|\n{table}\n{sentence}\n"


def diagram(*edges):
    return "# Record\n\n```mermaid\nflowchart LR\n" + "".join(f"  {e}\n" for e in edges) + "```\n"


TREE = {
    f"{SERVICE}/openapi.json": openapi("/api/patients", "/fhir/R4/Patient/$match", "/fhir/R5/Immunization"),
    "spec/09-api-surface.md": surface(("`/api/patients`", "built"),
                                      ("`/fhir/R4/Patient/$match`, `/fhir/R5/Immunization`", "built"),
                                      ("`_history`, `$export`", "planned (IO-)")),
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

    def test_a_planned_row_names_no_served_path(self):
        built = ("`/fhir/R4/Patient/$match`, `/fhir/R5/Immunization`", "built")
        for name in ("`/api/patients`", "`/api/patients`, `/{id}`", "`/fhir/R4/{Type}/$match`", "`Patient/$match`"):
            with self.subTest(name=name):
                files = {"spec/09-api-surface.md": surface(("`/api/patients`", "built"), built, (name, "planned"))}
                if name.startswith("`/api/patients`, "):
                    files[f"{SERVICE}/openapi.json"] = openapi("/api/patients/{id}", "/fhir/R4/Patient/$match",
                                                               "/fhir/R5/Immunization")
                self.assert_fails("is marked planned", files)

    def test_every_served_fhir_path_is_named(self):
        files = {"spec/09-api-surface.md": surface(("`/fhir/R4/Patient/$match`", "built"))}
        self.assert_fails("/fhir/R5/Immunization is served and no row names it", files)

    def test_each_public_path_is_named(self):
        rows = (("`/fhir/R4/Patient/$match`, `/fhir/R5/Immunization`", "built"),)
        files = {"spec/09-api-surface.md": surface(*rows, sentence="All routes except the three probes require a valid bearer token (built).")}
        self.assert_fails("/_dependencies needs no token", files)

    def test_the_counts_page_is_not_where_what_is_built_is_said(self):
        status = "spec/14-implementation-status.md"
        for page in ("> Not for use;\n> see [`spec/14`](spec/14-implementation-status.md) for exactly what is\n> built.\n",
                     "- [Status](spec/14-implementation-status.md) says exactly what is.\n",
                     "| What is built | `spec/14-implementation-status.md` |\n",
                     "Built for the routes listed in\n`spec/14-implementation-status.md`.\n"):
            with self.subTest(page=page):
                files = {status: "| Fact | Value |\n|---|---|\n", "guide.md": page}
                self.assert_fails("it lists no features", files)
        files[status] = "| Capability | Built |\n|---|---|\n"
        self.assertEqual(self.run_on(files=files).returncode, 0)
        counts = {status: "| Fact | Value |\n|---|---|\n",
                  "guide.md": "Counts are in [status](spec/14-implementation-status.md). What is built is in the specs.\n"}
        self.assertEqual(self.run_on(files=counts).returncode, 0)

    def test_a_denial_of_what_exists_fails_only_while_it_exists(self):
        files = {"guide.md": "A proposal, nothing stores a\nreferral yet.\n"}
        self.assertEqual(self.run_on(files=files).returncode, 0)
        files["spec/schema-map.md"] = "## referral_versions\n"
        self.assert_fails("nothing stores a referral", files)
        files["CHANGELOG.md"] = files.pop("guide.md")
        self.assertEqual(self.run_on(files=files).returncode, 0)

    def test_security_names_each_public_path(self):
        files = {"SECURITY.md": "Health probes and `/metrics` are the only unauthenticated\npaths.\n"}
        self.assert_fails("/_dependencies needs no token", files)
        files = {"SECURITY.md": "Health probes, `/_dependencies` and `/metrics` are the only unauthenticated paths.\n"}
        self.assertEqual(self.run_on(files=files).returncode, 0)

    def test_fhir_is_not_called_the_data_model_of_a_record_with_its_own_tables(self):
        files = {"guide.md": "A record, with FHIR R4 as both data model and API.\n",
                 "spec/schema-map.md": "## allergy_versions\n"}
        self.assert_fails("data model", files)


if __name__ == "__main__":
    unittest.main()
