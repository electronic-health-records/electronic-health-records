"""Inventory and regeneration checks for AD-89."""
import runpy
import tempfile
import unittest
from pathlib import Path

rules = runpy.run_path(str(Path(__file__).with_name("rule-modules.py")))


class RuleModules(unittest.TestCase):
    def test_coverage_and_blank_variants(self):
        crates = rules["inventory"]()
        self.assertEqual(len(crates), 46)
        # 34 from 2027-01-02: nine more crates refuse a word for nothing as a source or a name.
        self.assertEqual(sum(v == "shared" for v in crates.values()), 34)
        self.assertEqual(sum(v == "original" for v in crates.values()), 5)
        self.assertEqual(rules["sync"](rules["shared_files"](crates), False), [])

    def test_drift_is_reported_and_only_written_on_request(self):
        with tempfile.TemporaryDirectory() as directory:
            target = Path(directory) / "copy"
            target.write_bytes(b"changed")
            files = [(target, b"source")]
            self.assertEqual(rules["sync"](files, False), [target])
            self.assertEqual(target.read_bytes(), b"changed")
            self.assertEqual(rules["sync"](files, True), [target])
            self.assertEqual(rules["sync"](files, False), [])


if __name__ == "__main__":
    unittest.main()
