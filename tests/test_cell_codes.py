"""Codes in table cells of drawings."""
import unittest
from pathlib import Path
import sys
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from atparser.mopd import lettering

FIRST = '<figure data-type="chart">\n<picture_text>Preview\nHill Farm</picture_text>\n</figure>'


class CellCodes(unittest.TestCase):
    def more(self, table, native=""):
        return lettering.more(FIRST, f"Preview\n\n<table><tr>{''.join(f'<td>{c}</td>' for c in table)}</tr></table>", lettering.Body([native]))

    def test_code_is_added_once(self):
        out = self.more(["Hill Farm", "F-4931", "F-4931"])
        self.assertEqual(out.count("F-4931"), 1)

    def test_estimates_stay_out(self):
        for cell in ("40%", "2019", "12 km", "Office", "-120", "3-4"):
            self.assertEqual(self.more([cell]), FIRST, cell)

    def test_name_and_code_of_one_cell_are_apart(self):
        self.assertIn("대숲 F-5186", self.more(["대숲F-5186"]))
        self.assertIn("Field P-9530", self.more(["FieldP-9530"]))

    def test_known_code_is_not_repeated(self):
        first = FIRST.replace("Hill Farm", "Hill Farm F-4931")
        self.assertEqual(lettering.more(first, "<table><tr><td>F-4931</td></tr></table>", lettering.Body([""])), first)


if __name__ == "__main__":
    unittest.main()
