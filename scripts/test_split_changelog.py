#!/usr/bin/env python3
"""split-changelog.py moves whole entries of ended months, loses none and changes none."""

import importlib.util
import os
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("split_changelog", os.path.join(HERE, "split-changelog.py"))
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)

INTRO = "# Changelog\n\nWhat it is.\n\n"
DEC = "## 2026-12-02 - c\n\n- three\n\n"
NOV = "## 2026-11-30 - b\n\n- two, on 2026-12-25\n\n"
OCT = "## [0.1.0] - 2026-10-20\n\n### Added\n\n- one\n"


class Split(unittest.TestCase):
    def test_each_ended_month_has_its_own_file(self):
        kept, files = module.split(INTRO + DEC + NOV + OCT, "2026-12")
        self.assertEqual(kept, (INTRO + DEC).rstrip("\n") + "\n")
        self.assertEqual(sorted(files), ["2026-10", "2026-11"])
        self.assertTrue(files["2026-11"].startswith("# Changelog, November 2026\n"))
        self.assertTrue(files["2026-11"].endswith(NOV.rstrip("\n") + "\n"))
        self.assertTrue(files["2026-10"].endswith(OCT))

    def test_a_second_run_changes_nothing(self):
        kept, _ = module.split(INTRO + DEC + NOV + OCT, "2026-12")
        self.assertEqual(module.split(kept, "2026-12"), (kept, {}))

    def test_a_late_entry_joins_the_file_of_its_month(self):
        _, files = module.split(INTRO + NOV, "2026-12")
        late = "## 2026-11-29 - late\n\n- four\n\n"
        _, again = module.split(INTRO + DEC + late, "2026-12", files)
        self.assertEqual(again["2026-11"].count("\n## "), 2)
        self.assertEqual(again["2026-11"].count("# Changelog, "), 1)

    def test_an_entry_with_no_date_stops_it(self):
        with self.assertRaises(ValueError):
            module.split(INTRO + "## Unreleased\n\n- x\n", "2026-12")


if __name__ == "__main__":
    unittest.main()
