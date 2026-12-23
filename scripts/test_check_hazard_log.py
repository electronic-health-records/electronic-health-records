import contextlib
import csv
import glob
import importlib.util
import io
import os
import shutil
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("chk", os.path.join(HERE, "check-hazard-log.py"))
chk = importlib.util.module_from_spec(spec)
spec.loader.exec_module(chk)

ROOT = os.path.dirname(HERE)


def row(**over):
    base = dict(id="H-001", title="t", hazard="h", cause="c", effect="e", severity="3", likelihood="2",
                score="6", controls="x", evidence="AGENTS.md", residual="r", status="open",
                reviewed_by="", added="2026-10-21", closed_on="", closure_evidence="", closure_note="")
    base.update(over)
    return base


CLOSURE = dict(closed_on="2026-12-13", closure_evidence="scripts/test_check_hazard_log.py::test_a_good_row_passes",
              closure_note="the control's test fails when the control is removed")


class HazardLog(unittest.TestCase):
    def check(self, *rows):
        return chk.problems(list(rows), chk.COLUMNS, ROOT)

    def test_the_real_log_passes(self):
        self.assertEqual(chk.main(["x", ROOT]), 0)

    def test_every_modules_copy_is_this_one(self):
        # The patient administration module keeps its log in another form, with a check of its own.
        with open(os.path.join(HERE, "check-hazard-log.py"), encoding="utf-8") as f:
            ours = f.read()
        copies = [p for p in glob.glob(os.path.join(ROOT, "modules", "*", "scripts", "check-hazard-log.py"))
                  if "patient-administration-system" not in p]
        self.assertGreater(len(copies), 9)
        for path in copies:
            with open(path, encoding="utf-8") as f:
                self.assertTrue(f.read() == ours, f"{path} is not a copy of scripts/check-hazard-log.py")

    def test_the_counts_are_of_status_and_named_tests(self):
        rows = [row(), row(id="H-002", status="controlled-unreviewed", evidence="a.rs::t"),
                row(id="H-003", status="closed", reviewed_by="A"), row(id="H-004", evidence="b.md; a.rs::t; c.rs::u")]
        self.assertEqual(chk.counts(rows), (4, 2, 1, 2))

    def test_a_hazard_that_is_not_open_must_name_a_test(self):
        for status, who in (("controlled-unreviewed", ""), ("accepted", "A"), ("closed", "A")):
            bare = row(status=status, reviewed_by=who)
            self.assertTrue(any("named test" in p for p in self.check(bare)), status)
            named = row(status=status, reviewed_by=who,
                        evidence="scripts/test_check_hazard_log.py::test_a_good_row_passes",
                        **(CLOSURE if status == "closed" else {}))
            self.assertEqual(self.check(named), [], status)
        self.assertEqual(self.check(row()), [])

    def test_a_good_row_passes(self):
        self.assertEqual(self.check(row()), [])

    def test_a_wrong_score_is_caught(self):
        self.assertTrue(any("score must be" in p for p in self.check(row(score="7"))))

    def test_out_of_range_and_non_numbers_are_caught(self):
        self.assertTrue(self.check(row(severity="6", score="12")))
        self.assertTrue(self.check(row(severity="x")))

    def test_duplicate_ids_are_caught(self):
        self.assertTrue(any("duplicate" in p for p in self.check(row(), row())))

    def test_nobody_can_close_or_accept_without_a_named_reviewer(self):
        for status in ("accepted", "closed"):
            self.assertTrue(any("reviewed_by" in p for p in self.check(row(status=status))))
            named = "scripts/test_check_hazard_log.py::test_a_good_row_passes"
            closure = CLOSURE if status == "closed" else {}
            self.assertEqual(self.check(row(status=status, reviewed_by="A. Person", evidence=named, **closure)), [])

    def test_controlled_needs_controls_and_unknown_status_is_refused(self):
        self.assertTrue(self.check(row(status="controlled-unreviewed", controls="")))
        self.assertTrue(self.check(row(status="mitigated")))

    def test_missing_evidence_files_are_caught(self):
        self.assertTrue(any("does not exist" in p for p in self.check(row(evidence="AGENTS.md;nope/none.rs"))))

    def test_a_named_test_must_exist(self):
        here = "scripts/test_check_hazard_log.py"
        self.assertEqual(self.check(row(evidence=f"{here}::test_a_good_row_passes")), [])
        self.assertTrue(any("no test called" in p for p in self.check(row(evidence=f"{here}::test_renamed"))))
        self.assertTrue(any("does not exist" in p for p in self.check(row(evidence="nope.py::test_x"))))

    def test_the_report_lists_hazards_with_no_named_test(self):
        named = row(id="H-001", status="controlled-unreviewed", evidence="scripts/test_check_hazard_log.py::test_x")
        bare = row(id="H-002", status="controlled-unreviewed")
        still_open = row(id="H-003")
        self.assertEqual(chk.without_a_named_test([named, bare, still_open]), (["H-002"], ["H-003"]))

    def test_a_touched_hazard_is_one_whose_evidence_names_a_changed_file(self):
        rows = [row(evidence="a.rs; b/c.rs::t"), row(id="H-002", evidence="d/"), row(id="H-003", evidence="e.rs")]
        ids = lambda changed, base=(): [h[0] for h in chk.touched(list(base), rows, changed)]
        self.assertEqual(ids({"b/c.rs", "d/x.rs"}), ["H-001", "H-002"])
        self.assertEqual(ids({"b/c.rs.bak", "dd/x.rs", chk.LOG}), [])
        # A change that drops its own mention is still listed, from the base.
        self.assertEqual(ids({"gone.rs"}, [row(id="H-003", evidence="gone.rs")]), ["H-003"])
        self.assertIn("None.", chk.touched_report([]))
        self.assertIn("**H-001** (open) t: `a.rs`", chk.touched_report(chk.touched([], rows, {"a.rs"})))

    def test_a_revision_git_does_not_have_is_an_error_and_not_none(self):
        self.assertEqual(chk.main(["x", "--touched", "no-such-revision", ROOT]), 2)
        self.assertEqual(chk.main(["x", "--touched", "HEAD", ROOT]), 0)

    def test_closing_without_closure_evidence_is_refused(self):
        # AS-13: a reviewer is not enough; a closed hazard says when, on what evidence, and why.
        named = "scripts/test_check_hazard_log.py::test_a_good_row_passes"
        bare = row(status="closed", reviewed_by="A. Person", evidence=named)
        found = self.check(bare)
        for column in ("closed_on", "closure_evidence", "closure_note"):
            self.assertTrue(any(column in p for p in found), column)
        self.assertEqual(self.check(row(status="closed", reviewed_by="A. Person", evidence=named, **CLOSURE)), [])
        gone = dict(CLOSURE, closure_evidence="no/such/file.md")
        self.assertTrue(any("closure_evidence path" in p for p in
                            self.check(row(status="closed", reviewed_by="A. Person", evidence=named, **gone))))
        untested = dict(CLOSURE, closure_evidence="scripts/test_check_hazard_log.py::no_such_test")
        self.assertTrue(any("no test called" in p for p in
                            self.check(row(status="closed", reviewed_by="A. Person", evidence=named, **untested))))
        self.assertTrue(any("closed_on" in p for p in
                            self.check(row(status="closed", reviewed_by="A. Person", evidence=named,
                                           **dict(CLOSURE, closed_on="13/12/2026")))))

    def test_a_reopened_hazard_keeps_its_closure_record(self):
        self.assertEqual(self.check(row(**CLOSURE)), [])

    def test_wrong_columns_are_caught(self):
        self.assertTrue(chk.problems([], ["id"], ROOT))

    def test_added_must_be_a_real_iso_date(self):
        for bad in ("21/10/2026", "2026-13-01", "2026-02-30", "yesterday"):
            self.assertTrue(any("added" in p for p in self.check(row(added=bad))), bad)
        self.assertEqual(self.check(row(added="2024-02-29")), [])


class Transitions(unittest.TestCase):
    """CQ-21: only a named reviewer may accept or close a hazard, judged against the base revision."""

    def test_unchanged_and_ordinary_edits_pass(self):
        base = [row()]
        self.assertEqual(chk.transitions(base, [row(controls="more")], "anyone", set()), [])
        self.assertEqual(chk.transitions(base, [row(), row(id="H-002")], "anyone", set()), [])

    def test_accepting_or_closing_needs_an_allowed_author(self):
        for status in ("accepted", "closed"):
            head = [row(status=status, reviewed_by="A. Person")]
            self.assertTrue(chk.transitions([row()], head, "agent", set()), status)
            self.assertTrue(chk.transitions([row()], head, "agent", {"cso"}), status)
            self.assertEqual(chk.transitions([row()], head, "cso", {"cso"}), [], status)

    def test_a_new_hazard_cannot_arrive_accepted(self):
        head = [row(), row(id="H-002", status="closed", reviewed_by="A. Person")]
        self.assertTrue(chk.transitions([row()], head, "agent", set()))

    def test_changing_the_reviewer_needs_an_allowed_author(self):
        base = [row(status="accepted", reviewed_by="A. Person")]
        head = [row(status="accepted", reviewed_by="Someone Else")]
        self.assertTrue(chk.transitions(base, head, "agent", set()))

    def test_reopening_is_allowed_to_anyone(self):
        base = [row(status="closed", reviewed_by="A. Person")]
        self.assertEqual(chk.transitions(base, [row(status="open", reviewed_by="A. Person")], "agent", set()), [])

    def test_removing_a_hazard_is_refused(self):
        self.assertTrue(chk.transitions([row(), row(id="H-002")], [row()], "agent", {"agent"}))

    def test_closing_with_evidence_by_a_listed_reviewer_passes_and_by_anyone_else_fails(self):
        head = [row(status="closed", reviewed_by="A. Person", **CLOSURE)]
        self.assertEqual(chk.transitions([row()], head, "cso", {"cso"}), [])
        self.assertTrue(chk.transitions([row()], head, "agent", {"cso"}))

    def test_changing_a_closed_hazards_closure_needs_an_allowed_author(self):
        base = [row(status="closed", reviewed_by="A. Person", **CLOSURE)]
        head = [row(status="closed", reviewed_by="A. Person", **dict(CLOSURE, closure_note="changed"))]
        self.assertTrue(any("closure changed" in p for p in chk.transitions(base, head, "agent", set())))
        self.assertEqual(chk.transitions(base, head, "cso", {"cso"}), [])

    def test_changing_a_closed_hazards_evidence_needs_an_allowed_author(self):
        # AS-15: a closed hazard's evidence files are watched; anyone else must reopen it first.
        closed = row(status="closed", reviewed_by="A. Person", **CLOSURE)
        changed = {"scripts/test_check_hazard_log.py"}
        self.assertTrue(any("touches its evidence" in p
                            for p in chk.closed_evidence_changed([closed], changed, "agent", {"cso"})))
        self.assertEqual(chk.closed_evidence_changed([closed], changed, "cso", {"cso"}), [])
        self.assertEqual(chk.closed_evidence_changed([row(**CLOSURE)], changed, "agent", set()), [])
        self.assertEqual(chk.closed_evidence_changed([closed], {"README.md", chk.LOG}, "agent", set()), [])
        inside = row(status="closed", reviewed_by="A. Person", **dict(CLOSURE, closure_evidence="scripts/"))
        self.assertTrue(chk.closed_evidence_changed([inside], changed, "agent", set()))

    def test_deleting_a_closed_hazards_evidence_fails_the_check(self):
        # AS-15 acceptance: the docs job runs this check on every row, so a deleted file fails it.
        closed = row(status="closed", reviewed_by="A. Person",
                     **dict(CLOSURE, closure_evidence="scripts/deleted_since_closure.py"))
        self.assertTrue(any("closure_evidence path does not exist" in p for p in chk.problems([closed], chk.COLUMNS, ROOT)))

    def test_what_needs_a_signature(self):
        self.assertEqual(chk.sign_offs([row()], [row(controls="more")]), [])
        self.assertEqual(chk.sign_offs([row()], [row(status="closed", reviewed_by="A. Person", **CLOSURE)]), ["H-001"])
        self.assertEqual(chk.sign_offs([], [row(status="accepted", reviewed_by="A. Person")]), ["H-001"])
        self.assertEqual(chk.sign_offs([row(status="closed", reviewed_by="A")], [row(status="open", reviewed_by="A")]), [])

    def test_a_base_from_before_the_closure_columns_compares(self):
        old = {k: v for k, v in row().items() if k not in chk.CLOSURE}
        self.assertEqual(chk.transitions([old], [row()], "agent", set()), [])

    def test_the_allow_list_ignores_comments_and_blanks(self):
        self.assertEqual(chk.parse_reviewers("# the CSO\n\n  cso-login  \n"), {"cso-login"})



@unittest.skipUnless(shutil.which("git") and shutil.which("ssh-keygen"), "needs git and ssh-keygen")
class Signatures(unittest.TestCase):
    """AS-14: a sign-off commit carries an SSH signature by a listed key."""

    def setUp(self):
        self.dir = tempfile.mkdtemp()
        self.repo = os.path.join(self.dir, "repo")
        self.keys = {}
        for name in ("cso", "stranger"):
            path = os.path.join(self.dir, name)
            subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", name, "-f", path], check=True)
            with open(path + ".pub", encoding="utf-8") as f:
                self.keys[name] = (path, f.read().strip())
        os.makedirs(self.repo)
        self.git("init", "-q", "-b", "main")
        os.makedirs(os.path.join(self.repo, os.path.dirname(chk.LOG)))
        self.commit("base", None)
        self.base = self.git("rev-parse", "HEAD").strip()

    def tearDown(self):
        shutil.rmtree(self.dir)

    def git(self, *args):
        return subprocess.run(["git", "-C", self.repo, "-c", "user.name=t", "-c", "user.email=t@example.invalid",
                               "-c", "commit.gpgsign=false", *args],
                              check=True, capture_output=True, text=True).stdout

    def commit(self, text, key, path=chk.LOG):
        with open(os.path.join(self.repo, path), "w", encoding="utf-8") as f:
            f.write(text)
        self.git("add", path)
        sign = ["-c", "gpg.format=ssh", "-c", f"user.signingkey={self.keys[key][0]}"] if key else []
        self.git(*sign, "commit", "-q", *(["-S"] if key else []), "-m", "a change")

    def signers(self, *names):
        return "".join(f'{n} namespaces="git" {" ".join(self.keys[n][1].split()[:2])}\n' for n in names)

    def log_commit(self, key, reviewers="", signers="", root=".", **over):
        """Commit a log of one hazard, with the two lists beside it, below `root`."""
        folder = os.path.join(self.repo, root)
        for path, text in ((chk.REVIEWERS, reviewers), (chk.SIGNERS, signers)):
            os.makedirs(os.path.dirname(os.path.join(folder, path)), exist_ok=True)
            with open(os.path.join(folder, path), "w", encoding="utf-8") as f:
                f.write(text)
        with open(os.path.join(folder, "t.py"), "w", encoding="utf-8") as f:
            f.write("def test_it():\n    pass\n")
        out = io.StringIO()
        writer = csv.DictWriter(out, chk.COLUMNS, lineterminator="\n")
        writer.writeheader()
        writer.writerow(row(**{"evidence": "t.py::test_it", **over}))
        self.git("add", "-A")
        self.commit(out.getvalue(), key, os.path.join(root, chk.LOG))
        return self.git("rev-parse", "HEAD").strip()

    def judge(self, base, author="agent", root="."):
        """The exit code of the check, and what it said."""
        said = io.StringIO()
        with contextlib.redirect_stderr(said), contextlib.redirect_stdout(io.StringIO()):
            code = chk.main(["x", "--base", base, "--author", author, os.path.join(self.repo, root)])
        return code, said.getvalue()

    ACCEPTED = dict(status="accepted", reviewed_by="A. Person")

    def test_a_base_git_cannot_read_fails(self):
        # AD-12: this passed, so a forced push skipped the check.
        good = self.log_commit(None)
        self.assertEqual(self.judge(good), (0, ""))
        for gone in ("0" * 40, "1234567890" * 4, "no-such-branch", "", "--all"):
            code, said = self.judge(gone)
            self.assertEqual(code, 1, gone)
            self.assertIn("sign-offs are unchecked", said)

    def test_a_refused_sign_off_is_refused_on_the_next_push_too(self):
        # AD-12: compared with itself or a later commit, an unauthorised sign-off passed.
        good = self.log_commit(None)
        bad = self.log_commit(None, **self.ACCEPTED)
        later = self.log_commit(None, controls="more", **self.ACCEPTED)
        for base in (good, bad, later):
            code, said = self.judge(base)
            self.assertEqual(code, 1, base)
            self.assertIn(f"H-001 was signed off in commit {bad[:12]}", said)
        self.log_commit(None)
        self.assertEqual(self.judge(good), (0, ""), "undone, so it passes again")

    def test_a_reviewers_signed_sign_off_passes_and_stays_good(self):
        lists = dict(reviewers="cso-login\n", signers=self.signers("cso"))
        listed = self.log_commit(None, **lists)
        signed = self.log_commit("cso", **lists, **self.ACCEPTED)
        self.assertEqual(self.judge(listed, "cso-login"), (0, ""))
        self.assertEqual(self.judge(listed)[0], 1, "pushed by somebody else")
        self.log_commit(None, controls="more", **lists, **self.ACCEPTED)
        self.assertEqual(self.judge(signed), (0, ""), "a later edit that signs nothing off")

    def test_a_key_listed_in_the_commit_that_uses_it_does_not_count(self):
        self.log_commit(None)
        own = self.log_commit("stranger", reviewers="agent\n", signers=self.signers("stranger"), **self.ACCEPTED)
        self.assertIn("before it", self.judge(own)[1])

    def test_a_log_that_is_new_since_the_base_cannot_arrive_signed_off(self):
        before = self.log_commit(None)
        self.log_commit(None, root="modules/new", **self.ACCEPTED)
        code, said = self.judge(before, root="modules/new")
        self.assertEqual(code, 1)
        self.assertIn("H-001 set to accepted by agent", said)
        self.assertEqual(self.judge(before), (0, ""), "the log of the repository is not the module's")

    def signoff_base(self, *passed):
        return subprocess.run(["sh", os.path.join(HERE, "signoff-base.sh")], cwd=self.repo, check=True, text=True,
                              input="".join(f"{sha}\n" for sha in passed), capture_output=True).stdout.strip()

    def test_the_base_of_a_push_is_the_newest_that_passed_below_it(self):
        one, two = self.log_commit(None), self.log_commit(None, controls="two")
        self.git("checkout", "-q", "-b", "elsewhere", one)
        side = self.log_commit(None, controls="side")
        self.git("checkout", "-q", "main")
        self.assertEqual(self.signoff_base(side, one, self.base), one)
        self.assertEqual(self.signoff_base(two, one), two)
        self.assertEqual(self.signoff_base("0" * 40, side), self.base, "none below it: the first commit of all")
        self.assertEqual(self.signoff_base(), self.base)

    def test_a_commit_signed_by_a_listed_key_passes(self):
        self.commit("closed", "cso")
        self.assertEqual(chk.unsigned_commits(self.repo, self.base, self.signers("cso")), [])

    def test_an_unsigned_commit_fails(self):
        self.commit("closed", None)
        self.assertEqual(len(chk.unsigned_commits(self.repo, self.base, self.signers("cso"))), 1)

    def test_a_commit_signed_by_an_unlisted_key_fails(self):
        self.commit("closed", "stranger")
        self.assertEqual(len(chk.unsigned_commits(self.repo, self.base, self.signers("cso"))), 1)
        self.assertEqual(len(chk.unsigned_commits(self.repo, self.base, "")), 1)


if __name__ == "__main__":
    unittest.main()
