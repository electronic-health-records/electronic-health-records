#!/usr/bin/env python3
"""check-gate-coverage.py on a tree made for it: what is run passes, what is left out is named, and an exception
that is stale or half-written fails."""

import os
import subprocess
import sys
import tempfile
import unittest

CHECK = os.path.join(os.path.dirname(os.path.abspath(__file__)), "check-gate-coverage.py")

CRATE = '[package]\nname = "{}"\nversion = "0.1.0"\n'
GATES = {
    "rust-fmt": "cargo fmt --all --check",
    "rust-clippy": "cargo clippy --workspace --all-targets",
    "rust-test": "for crate in . ; do (cd $crate && cargo test --workspace); done",
}


def tree(extra=None, gates=None):
    """A workspace of two packages, one outside it, a fuzz crate and a web package, with all but the outsider run."""
    files = {
        "ws/Cargo.toml": CRATE.format("top") + '[workspace]\nmembers = ["member"]\n',
        "ws/member/Cargo.toml": CRATE.format("member"),
        "ws/fuzz/Cargo.toml": CRATE.format("fz") + "[workspace]\n",
        "web/package.json": "{}",
        "scripts/gates/ui-check.sh": 'cd "$(dirname "$0")/../../web"\npnpm run lint\npnpm run check\npnpm exec vitest run',
        "scripts/gates/fuzz-build.sh": 'cd "$(dirname "$0")/../../ws/fuzz"\ncargo check --bins',
    }
    for name, body in {**GATES, **(gates or {})}.items():
        files[f"scripts/gates/{name}.sh"] = f'set -eu\ncd "$(dirname "$0")/../../ws"\n{body}'
    names = [p.rsplit("/", 1)[1][:-3] for p in files if p.startswith("scripts/gates/")]
    files[".github/workflows/ci.yml"] = "".join(f"      - run: sh scripts/gates/{n}.sh\n" for n in names)
    files.update(extra or {})
    return files


def check(files):
    with tempfile.TemporaryDirectory() as root:
        for path, text in files.items():
            os.makedirs(os.path.join(root, os.path.dirname(path)), exist_ok=True)
            with open(os.path.join(root, path), "w", encoding="utf-8") as handle:
                handle.write(text + "\n")
        done = subprocess.run([sys.executable, CHECK, root], capture_output=True, text=True)
    return done.returncode, done.stdout + done.stderr


class GateCoverage(unittest.TestCase):
    def test_everything_run_passes(self):
        code, said = check(tree())
        self.assertEqual(code, 0, said)

    def test_a_crate_nobody_runs_is_named_with_what_it_lacks(self):
        code, said = check(tree({"other/Cargo.toml": CRATE.format("other") + 'rust-version = "1.99"\n'}))
        self.assertEqual(code, 1, said)
        for what in ("fmt", "lint", "test", "msrv"):
            self.assertIn(f"other: no gate that CI calls does `{what}`", said)

    def test_a_member_is_not_tested_by_the_root_package_alone(self):
        code, said = check(tree(gates={"rust-test": "cargo test"}))
        self.assertEqual(code, 1, said)
        self.assertIn("ws/member: no gate that CI calls does `test`", said)

    def test_a_narrowed_run_is_not_the_tests(self):
        code, said = check(tree(gates={"rust-test": "cargo test --workspace --lib"}))
        self.assertEqual(code, 1, said)
        self.assertIn("ws: no gate that CI calls does `test`", said)

    def test_lint_without_the_test_targets_is_not_enough(self):
        code, said = check(tree(gates={"rust-clippy": "cargo clippy --workspace"}))
        self.assertEqual(code, 1, said)
        self.assertIn("ws: no gate that CI calls does `lint`", said)

    def test_a_gate_ci_does_not_call_covers_nothing(self):
        files = tree()
        files[".github/workflows/ci.yml"] = files[".github/workflows/ci.yml"].replace(
            "      - run: sh scripts/gates/rust-fmt.sh", "      # sh scripts/gates/rust-fmt.sh")
        code, said = check(files)
        self.assertEqual(code, 1, said)
        self.assertIn("ws: no gate that CI calls does `fmt`", said)

    def test_a_test_target_behind_a_feature_needs_the_feature(self):
        manifest = CRATE.format("top") + '[workspace]\nmembers = ["member"]\n[features]\nextra = []\n' \
            '[[test]]\nname = "gated"\nrequired-features = ["extra"]\n'
        code, said = check(tree({"ws/Cargo.toml": manifest}))
        self.assertEqual(code, 1, said)
        self.assertIn("ws: no gate that CI calls does `test:gated`", said)
        code, said = check(tree({"ws/Cargo.toml": manifest},
                                gates={"rust-test": "cargo test --workspace --all-features"}))
        self.assertEqual(code, 0, said)

    def test_an_app_needs_its_gate(self):
        code, said = check(tree({"app/Package.swift": "// swift", "droid/settings.gradle.kts": "// gradle"}))
        self.assertEqual(code, 1, said)
        self.assertIn("app: no gate that CI calls does `test`", said)
        self.assertIn("droid: no gate that CI calls does `build`", said)

    def test_an_exception_holds_and_a_stale_one_fails(self):
        left_out = {"app/Package.swift": "// swift"}
        code, said = check(tree({**left_out, "scripts/gate-coverage-exceptions.tsv": "app\ttest\tnot built yet"}))
        self.assertEqual(code, 0, said)
        for line, say in (("ws\ttest\tr", "a gate does run it"), ("gone\ttest\tr", "no such thing"),
                          ("app\ttest", "separated by tabs")):
            code, said = check(tree({"scripts/gate-coverage-exceptions.tsv": line}))
            self.assertEqual(code, 1, said)
            self.assertIn(say, said)

    def test_a_gate_that_cannot_be_read_is_not_passed_over(self):
        code, said = check(tree(gates={"rust-test": "cargo test --workspace\nexit 3"}))
        self.assertEqual(code, 2, said)
        self.assertIn("could not read a gate: rust-test", said)


if __name__ == "__main__":
    unittest.main()
