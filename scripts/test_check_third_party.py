#!/usr/bin/env python3
"""Tests of scripts/check-third-party.py (task UR-4). Run: python3 scripts/test_check_third_party.py"""
import importlib.util
import os
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("check_third_party", os.path.join(HERE, "check-third-party.py"))
tp = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tp)

HAZARDS = {"H-001"}


def row(part="serde", kind="crate", if_wrong="x", if_away="", hazards="H-001"):
    return [part, kind, "u", if_wrong, if_away, hazards, ""]


def faults(*rows, crate=("serde",), npm=()):
    return tp.check([tp.COLUMNS, *rows], {"crate": set(crate), "npm": set(npm)}, HAZARDS)


class CheckThirdParty(unittest.TestCase):
    def test_a_line_for_each_dependency_passes(self):
        self.assertEqual(faults(row(), row("PostgreSQL", "service", if_away="y")), [])

    def test_a_new_dependency_without_a_line_fails(self):
        self.assertEqual(faults(row(), crate=("serde", "new")), ["new: a direct crate dependency with no line"])

    def test_a_line_left_behind_fails(self):
        self.assertEqual(faults(row(), crate=()), ["serde: has a line, and is no longer a direct crate dependency"])

    def test_the_same_name_as_a_crate_and_a_package_are_two_parts(self):
        self.assertEqual(faults(row("redis"), row("redis", "npm"), crate=("redis",), npm=("redis",)), [])

    def test_empty_words_unknown_hazards_and_doubles_fail(self):
        said = faults(row(if_wrong=" "), row(hazards="H-999"), row("PostgreSQL", "service"), row("x", "tool", hazards=""))
        for expected in ["serde: if_wrong is empty", "serde: listed twice", "serde: H-999 is not in the hazard log",
                         "PostgreSQL: if_away is empty", "x: name the hazards, or write none"]:
            self.assertIn(expected, said)
        self.assertTrue(any(f.startswith("x: kind 'tool'") for f in said))

    def test_none_is_a_hazard_answer(self):
        self.assertEqual(faults(row(hazards="none")), [])

    def test_path_dependencies_are_our_own_and_shipped_dev_packages_count(self):
        with tempfile.TemporaryDirectory() as root:
            texts = {
                tp.CRATES[0]: '[workspace.dependencies]\nown = { path = "../own" }\nserde = "1"\n'
                              '[dependencies]\nown = { workspace = true }\nserde = { workspace = true }\naxum = "0.8"\n',
                tp.CRATES[1]: '[dependencies]\nother = { path = "x", version = "1" }\n',
                tp.CRATES[2]: '[target."cfg(unix)".dependencies]\nlibc = "1"\n',
                tp.PACKAGE: '{"dependencies": {"redis": "1"}, "devDependencies": {"svelte": "5", "eslint": "9"}}',
            }
            for name, text in texts.items():
                path = os.path.join(root, name)
                os.makedirs(os.path.dirname(path), exist_ok=True)
                with open(path, "w", encoding="utf-8") as f:
                    f.write(text)
            self.assertEqual(tp.crates(root), {"serde", "axum", "libc"})
            self.assertEqual(tp.packages(root), {"redis", "svelte"})


if __name__ == "__main__":
    unittest.main()
