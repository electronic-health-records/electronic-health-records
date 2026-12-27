#!/usr/bin/env python3
"""Tests of scripts/check-safety-log.py (UR-3)."""
import datetime
import importlib.util
import os
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SPEC = importlib.util.spec_from_file_location("check_safety_log", os.path.join(HERE, "check-safety-log.py"))
log = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(log)

TODAY = datetime.date(2026, 6, 1)
HAZARDS = {"H-001", "H-002"}


def row(**changes):
    values = {"id": "SC-1", "received": "2026-05-01", "reporter_role": "nurse", "summary": "A made-up concern",
              "harm": "unknown", "hazards": "", "assessment": "", "action": "", "status": "received",
              "decided_by": "", "closed_on": ""}
    values.update(changes)
    return [values[name] for name in log.COLUMNS]


def closed(**changes):
    values = {"hazards": "H-001 H-002", "assessment": "Found", "action": "Fixed", "status": "closed",
              "decided_by": "A Person", "closed_on": "2026-05-02"}
    values.update(changes)
    return row(**values)


def faults(*rows):
    return log.check([log.COLUMNS, *rows], HAZARDS, TODAY)


class Shape(unittest.TestCase):
    def test_an_empty_log_and_a_good_row_of_each_status_pass(self):
        self.assertEqual(faults(), [])
        self.assertEqual(faults(row()), [])
        self.assertEqual(faults(row(status="triaged", hazards="none", assessment="Why", decided_by="A Person")), [])
        self.assertEqual(faults(closed()), [])

    def test_the_header_is_fixed(self):
        self.assertTrue(log.check([["id"]], HAZARDS, TODAY))
        self.assertTrue(log.check([], HAZARDS, TODAY))

    def test_each_status_needs_its_parts(self):
        for column in ("received", "reporter_role", "summary", "harm", "status"):
            self.assertTrue(faults(row(**{column: ""})), column)
        for column in ("hazards", "assessment", "action", "decided_by", "closed_on"):
            self.assertTrue(faults(closed(**{column: ""})), column)
        for column in ("hazards", "assessment", "decided_by"):
            values = {"status": "triaged", "hazards": "none", "assessment": "Why", "decided_by": "A Person", column: ""}
            self.assertTrue(faults(row(**values)), column)

    def test_bad_values_fail(self):
        for bad in (row(status="done"), row(harm="some"), row(received="1 May"), row(received="2026-06-02"),
                    row(closed_on="2026-05-02"), closed(closed_on="2026-04-30"), closed(closed_on="2026-06-02"),
                    closed(hazards="H-999"), closed(hazards="H-001, H-002"), row()[:-1]):
            self.assertTrue(faults(bad), bad)

    def test_ids_run_in_order_with_no_gap(self):
        self.assertEqual(faults(row(), row(id="SC-2")), [])
        self.assertTrue(faults(row(), row(id="SC-3")))
        self.assertTrue(faults(row(), row()))
        self.assertTrue(faults(row(id="SC-2")))

    def test_an_address_or_a_health_number_is_refused_and_not_repeated(self):
        # 943 476 5919 is the number NHS England gives as an example; it passes the check digit.
        for bad in ("write to a.person@example.org", "record 9434765919", "record 943 476 5919", "943-476-5919"):
            found = faults(row(summary=bad))
            self.assertTrue(found, bad)
            self.assertNotIn("9434765919", " ".join(found))
            self.assertNotIn("example.org", " ".join(found))
        # A wrong check digit and a longer run are some other number.
        self.assertEqual(faults(row(summary="run 9434765918 of 94347659190")), [])


class Removal(unittest.TestCase):
    def test_a_removed_concern_is_named(self):
        before = [log.COLUMNS, row(), row(id="SC-2")]
        self.assertEqual(log.removed(before, [log.COLUMNS, row()]), ["SC-2"])
        self.assertEqual(log.removed(before, before), [])

    def test_against_a_revision(self):
        with tempfile.TemporaryDirectory() as root:
            def git(*args):
                subprocess.run(["git", "-C", root, *args], check=True, capture_output=True)

            os.makedirs(os.path.join(root, os.path.dirname(log.LOG)))

            def put(path, *rows):
                with open(os.path.join(root, path), "w", encoding="utf-8") as handle:
                    handle.write("".join(",".join(cells) + "\n" for cells in rows))

            def commit():
                git("add", "-A")
                git("-c", "user.name=t", "-c", "user.email=t", "-c", "commit.gpgsign=false", "commit", "-qm", "c",
                    "--allow-empty")

            git("init", "-q")
            put(log.HAZARDS, ["id"], ["H-001"])
            commit()
            git("tag", "before-the-log")
            put(log.LOG, log.COLUMNS, row())
            commit()
            self.assertEqual(log.main(["--base", "HEAD", root]), 0)
            self.assertEqual(log.main(["--base", "before-the-log", root]), 0)
            self.assertEqual(log.main(["--base", "no-such-ref", root]), 2)
            put(log.LOG, log.COLUMNS)
            self.assertEqual(log.main([root]), 0)
            self.assertEqual(log.main(["--base", "HEAD", root]), 1)


if __name__ == "__main__":
    unittest.main()
