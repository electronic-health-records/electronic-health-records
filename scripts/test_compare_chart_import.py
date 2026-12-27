"""The comparison must exercise both source trees and propagate either failure."""
import runpy
import sys
import unittest
from pathlib import Path
from unittest.mock import Mock, call, patch

main = runpy.run_path(str(Path(__file__).with_name("compare-chart-import.py")))["main"]


class ChartImport(unittest.TestCase):
    def test_both_revisions_must_pass(self):
        with patch.object(sys, "argv", ["compare", "old", "new"]):
            for before, after in [(True, True), (False, True), (True, False), (False, False)]:
                compare = Mock(side_effect=[before, after])
                with patch.dict(main.__globals__, {"compare": compare}):
                    self.assertEqual(main(), 0 if before and after else 1)
                    self.assertEqual(compare.call_args_list, [call("old"), call("new")])


if __name__ == "__main__":
    unittest.main()
