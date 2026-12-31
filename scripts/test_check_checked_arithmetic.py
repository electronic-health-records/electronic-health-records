#!/usr/bin/env python3
"""Tests for both copies of check-checked-arithmetic.py: only the test item is cut, never what follows it."""

import importlib.util
import pathlib
import unittest

ROOT = pathlib.Path(__file__).resolve().parent.parent
COPIES = (
    ROOT / "scripts" / "check-checked-arithmetic.py",
    ROOT / "modules" / "patient-administration-system" / "scripts" / "check-checked-arithmetic.py",
)


def load(path, name):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


GATES = [load(path, f"gate{n}") for n, path in enumerate(COPIES)]
BANNED = "fn prod(a: u8) -> u8 { a.saturating_add(1) }\n"


class ProductionText(unittest.TestCase):
    def check(self, source, keeps=(), cuts=()):
        for gate, path in zip(GATES, COPIES):
            with self.subTest(copy=path.relative_to(ROOT).as_posix()):
                text = gate.without_tests(source)
                for part in keeps:
                    self.assertIn(part, text)
                for part in cuts:
                    self.assertNotIn(part, text)
                self.assertEqual(text.count("\n"), source.count("\n"), "line numbers moved")

    def test_code_after_an_early_test_item_is_still_read(self):
        source = "#[cfg(test)]\nfn helper() -> u8 { 0 }\n" + BANNED
        self.check(source, keeps=["saturating_add"], cuts=["helper"])

    def test_each_kind_of_test_item_is_cut_and_nothing_more(self):
        items = [
            "#[cfg(test)]\nmod tests {\n    fn t() { let _ = 1u8.wrapping_add(1); }\n}\n",
            "#[cfg(test)]\nmod hidden_tests;\n",
            "#[cfg(test)]\nuse crate::hidden::{a, b};\n",
            "#[cfg(test)]\n#[allow(dead_code)]\npub(crate) fn hidden(x: [u8; 4]) -> [u8; 4] { x }\n",
            "#[cfg(test)]\nconst HIDDEN: [u8; 2] = [0; 2];\n",
            "#[cfg(test)]\nimpl Hidden for [u8; 2] {\n    fn hidden() {}\n}\n",
            "struct S {\n    #[cfg(test)]\n    hidden: u8,\n}\n",
        ]
        for item in items:
            with self.subTest(item=item):
                self.check(item + BANNED, keeps=["saturating_add"], cuts=["hidden", "wrapping_add"])

    def test_braces_in_strings_chars_and_comments_do_not_end_or_extend_the_item(self):
        source = (
            "#[cfg(test)]\nmod tests {\n"
            '    const A: &str = "}";\n'
            '    const B: &str = r#"{ "#;\n'
            "    const C: char = '{';\n"
            "    // }\n"
            "    /* { /* nested */ */\n"
            "    fn hidden<'a>(x: &'a str) -> &'a str { x }\n"
            "}\n"
        ) + BANNED
        self.check(source, keeps=["saturating_add"], cuts=["hidden", "nested"])

    def test_the_words_in_a_comment_or_a_string_are_not_an_attribute(self):
        source = '// #[cfg(test)]\nconst S: &str = "#[cfg(test)]";\n' + BANNED
        self.check(source, keeps=["saturating_add"])

    def test_a_test_only_file_is_cut_whole(self):
        self.check("#![cfg(test)]\n" + BANNED, cuts=["saturating_add"])


if __name__ == "__main__":
    unittest.main()
