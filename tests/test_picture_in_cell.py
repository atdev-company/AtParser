"""Document pictures inside table cells."""
import os
from unittest import mock
import re
import unittest

from atparser.mopd import core
from test_second_look_flow import Views, figure, png, run

SHEET = ("# Opening hours\n\nThe office is open on all working days from nine to five.\n\n- Monday to Friday\n- not on holidays\n\n"
         "<table border=1><tr><td>Mon</td><td>9-17</td></tr><tr><td>Sat</td><td>closed</td></tr></table>\n\nPlease ring the bell at the side entrance.")
TEXT = "# Report\n\n| Place | Plan |\n|---|---|\n| North | ![](a.png) |\n| South | none |\n\nLast paragraph.\n"


_HTML_TABLES = mock.patch.dict(os.environ, ATPARSER_TABLE_FORMAT="html")


def setUpModule():
    _HTML_TABLES.start()


def tearDownModule():
    _HTML_TABLES.stop()


class Cell(unittest.TestCase):
    def test_the_lines_of_a_sheet(self):
        for mode in ("image", "page_hybrid"):
            out, _ = run(TEXT, {"a.png": png()}, Views(SHEET, SHEET, "# Report\n\nLast paragraph."), mode)
            table = next(b for b in core.blocks(out) if core.kind(b) == "table")
            self.assertNotIn("\n\n", table)
            self.assertNotRegex(table, r"#\s*Opening")
            self.assertIn("Opening hours<br>The office is open on all working days from nine to five.<br>- Monday to Friday<br>- not on holidays", table)
            for words in ("<td>9-17</td>", "side entrance", "<td>South</td>", 'data-src="a.png"'):
                self.assertIn(words, table)
            self.assertEqual([b for b in core.blocks(out) if core.kind(b) == "heading"], ["# Report"])
            self.assertEqual(len(re.findall(r"<table\b", table)), 2)

    def test_a_figure_stays_as_it_is(self):
        out, _ = run(TEXT, {"a.png": png()}, Views(figure("Gate 1", "Gate 2"), "", ""), "image")
        self.assertIn("<picture_text>Gate 1\nGate 2</picture_text>\n</figure></td>", out)

    def test_outside_of_a_table_it_is_markdown(self):
        out, _ = run(TEXT + "\n![](a.png)\n", {"a.png": png()}, Views(SHEET, SHEET, "# Report\n\nLast paragraph."), "image")
        self.assertIn("\n# Opening hours\n", out)
        self.assertIn("\n- Monday to Friday\n- not on holidays\n", out)

    def test_source_code(self):
        code = "import os\nfrom sys import path\nfor name in os.listdir('.'):\n    if name < 'm':\n        print(name)\n"
        out, _ = run(TEXT, {"a.png": png()}, Views(code, code, ""), "image")
        table = next(b for b in core.blocks(out) if core.kind(b) == "table")
        self.assertNotIn("```", table)
        self.assertIn("import os<br>from sys import path<br>", table)
        self.assertIn("&lt; 'm'", table)


if __name__ == "__main__":
    unittest.main()
