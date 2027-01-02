#!/usr/bin/env python3
"""The "Which jobs run" step of .github/workflows/ci.yml, run as GitHub runs it (`bash -e`): it must fail, never
answer "nothing to run", when the diff or the classifier fails or a flag is missing."""

import os
import pathlib
import subprocess
import tempfile
import textwrap
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
FLAGS = ("rust", "service", "ui", "swift", "kotlin")
ALL_FIVE = "".join(f"printf '%s=false\\n' {flag}\n" for flag in FLAGS)


def step():
    lines = (ROOT / ".github" / "workflows" / "ci.yml").read_text(encoding="utf-8").splitlines()
    start = lines.index("      - id: which")
    start = lines.index("        run: |", start) + 1
    body = []
    for line in lines[start:]:
        if line.strip() and not line.startswith(" " * 10):
            break
        body.append(line)
    return textwrap.dedent("\n".join(body)) + "\n"


def run(classifier, git_diff="exit 0", event="push"):
    with tempfile.TemporaryDirectory() as tmp:
        tmp = pathlib.Path(tmp)
        (tmp / "bin").mkdir()
        (tmp / "scripts").mkdir()
        (tmp / "scripts" / "ci-changes.sh").write_text(classifier, encoding="utf-8")
        stubs = {
            "gh": "echo abc123",
            "git": f'case "$1" in cat-file) exit 0 ;; diff) {git_diff} ;; *) echo abc123 ;; esac',
        }
        for name, body in stubs.items():
            path = tmp / "bin" / name
            path.write_text(f"#!/bin/sh\n{body}\n", encoding="utf-8")
            path.chmod(0o755)
        output = tmp / "output"
        output.write_text("", encoding="utf-8")
        env = {
            "PATH": f"{tmp / 'bin'}{os.pathsep}{os.environ['PATH']}",
            "EVENT": event,
            "BASE": "",
            "BRANCH": "main",
            "GITHUB_OUTPUT": str(output),
        }
        done = subprocess.run(["bash", "-e", "-c", step()], cwd=tmp, env=env, capture_output=True, text=True)
        return done.returncode, output.read_text(encoding="utf-8").split()


class WhichJobs(unittest.TestCase):
    def test_five_flags_are_passed_on(self):
        code, out = run(ALL_FIVE)
        self.assertEqual((code, out), (0, [f"{flag}=false" for flag in FLAGS]))

    def test_with_no_base_commit_every_job_runs(self):
        code, out = run("exit 1", event="schedule")
        self.assertEqual((code, out), (0, [f"{flag}=true" for flag in FLAGS]))

    def test_a_failed_diff_fails_the_step(self):
        self.assertNotEqual(run(ALL_FIVE, git_diff="exit 128")[0], 0)

    def test_a_moved_file_is_seen_under_both_names(self):
        # With rename detection git names only where a file went, and the jobs that read it where it was are skipped.
        seen = 'case "$*" in *--no-renames*) printf "old\\nnew\\n" ;; *) echo new ;; esac'
        classifier = 'if grep -qx old; then v=true; else v=false; fi\n' + "".join(
            f'echo "{flag}=$v"\n' for flag in FLAGS
        )
        self.assertEqual(run(classifier, git_diff=seen), (0, [f"{flag}=true" for flag in FLAGS]))

    def test_no_change_list_follows_renames(self):
        for name in (".githooks/pre-push", "scripts/ci-local.sh", "scripts/check-clinical-impact.sh"):
            for line in (ROOT / name).read_text(encoding="utf-8").splitlines():
                if "diff " in line and "--name-only" in line:
                    self.assertIn("--no-renames", line, name)

    def test_a_failed_classifier_fails_the_step(self):
        self.assertNotEqual(run(ALL_FIVE + "exit 1\n")[0], 0)

    def test_a_missing_flag_fails_the_step(self):
        self.assertNotEqual(run(ALL_FIVE.replace("printf '%s=false\\n' ui\n", ""))[0], 0)
        self.assertNotEqual(run("exit 0\n")[0], 0)


if __name__ == "__main__":
    unittest.main()
