"""Symbols of Hangul fonts."""
import tempfile
import unittest
from pathlib import Path

from atparser import emit, hncsym, ladder, structure

BOX1, BOX2, DARK1, DARK2 = "\U000f02b1", "\U000f02b2", "\U000f02ce", "\U000f02cf"


class Table(unittest.TestCase):
    def test_numbers_in_shapes(self):
        self.assertEqual(hncsym.text(f"{BOX1} {BOX2} {DARK1} {DARK2} \U000f0289"), "① ② ❶ ❷ ①")

    def test_two_halves_are_one_number(self):
        self.assertEqual(hncsym.text("\U000f02ba\U000f02c3"), "⑩")
        self.assertEqual(hncsym.text("\U000f0289\U000f0298"), "⑯")
        self.assertEqual(hncsym.text("\U000f02d7\U000f02e1"), "⓫")
        self.assertEqual(hncsym.text("\U000f02bb\U000f02c3"), "⑳")
        self.assertEqual(hncsym.text("\U000f02c0\U000f02c5"), "(72)")

    def test_brackets_bullets_and_wingdings(self):
        self.assertEqual(hncsym.text("\U000f0854제6차 계획\U000f0855"), "《제6차 계획》")
        self.assertEqual(hncsym.text("\uf0fc 확인 \uf0e0 다음 \uf081첫째 \uf08d둘째"), "✓ 확인 → 다음 ①첫째 ❷둘째")

    def test_unknown_and_normal_text_stay(self):
        for t in ("\U000f007e 추진", "보통 글자 ① ■ 가", "\ue0bc", ""):
            self.assertEqual(hncsym.text(t), t)

    def test_every_string_of_the_blocks(self):
        b = [{"t": "p", "text": f"{BOX1} 가", "page": 1, "runs": (f"{BOX2}", None)}, {"t": "table", "rows": [[{"kids": [{"text": "\uf0a7 나"}]}]]}]
        self.assertEqual(hncsym.clean(b), [{"t": "p", "text": "① 가", "page": 1, "runs": ("②", None)}, {"t": "table", "rows": [[{"kids": [{"text": "▪ 나"}]}]]}])
        self.assertEqual(b[0]["text"], f"{BOX1} 가")


class Numbering(unittest.TestCase):
    def test_each_shape_is_one_enumerator(self):
        c = [ladder.item_class(f"{x} 가") for x in (BOX1, BOX2, DARK1, DARK2, "\U000f02ba\U000f02c4")]
        self.assertEqual(c, [("pua:box", 1), ("pua:box", 2), ("pua:dark box", 1), ("pua:dark box", 2), ("pua:box", 11)])

    def test_other_glyphs_keep_their_own_class(self):
        self.assertEqual(ladder.item_class("\U000f007e 가")[0], "g:\U000f007e")


class Output(unittest.TestCase):
    def md(self, fmt, text):
        old = structure._FMT[0]
        structure._FMT[0] = fmt
        try:
            with tempfile.TemporaryDirectory() as d:
                emit.write_outputs([{"t": "p", "text": text, "page": 1}], d, "x", {}, page_size=None)
                return (Path(d) / "x.md").read_text(encoding="utf-8")
        finally:
            structure._FMT[0] = old

    def test_hangul_documents(self):
        for fmt in ("hwp", "hwpx"):
            self.assertIn("❶ 개요 《책》 ✓", self.md(fmt, f"{DARK1} 개요 \U000f0854책\U000f0855 \uf0fc"))

    def test_other_formats_as_before(self):
        self.assertIn("① 개요 \uf0fc", self.md("docx", f"{BOX1} 개요 \uf0fc"))


if __name__ == "__main__":
    unittest.main()
