"""A table row with fewer cells than the others stays that way: no empty value is made up for it."""
import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from atparser import compactmd, to_markdown  # noqa: E402

TABLE = "<table>\n<tr><td>Oak</td><td>Ash</td><td>Elm</td></tr>\n<tr><td>1</td><td>2</td></tr>\n<tr><td>3</td></tr>\n</table>"
WANT = "| Oak | Ash | Elm |\n|---|---|---|\n| 1 | 2 |\n| 3 |"


class ShortRows(unittest.TestCase):
    def test_compact(self):
        self.assertEqual(compactmd.compact(TABLE), WANT)

    def test_the_same_table_comes_back(self):
        self.assertEqual(compactmd.to_html(WANT).replace("th>", "td>"), TABLE)

    def test_an_empty_cell_of_the_source_stays(self):
        self.assertIn("| 1 | |", compactmd.compact("<table>\n<tr><td>a</td><td>b</td></tr>\n<tr><td>1</td><td></td></tr>\n</table>"))

    def test_first_row_gives_the_width(self):
        self.assertEqual(compactmd.compact("<table>\n<tr><td>a</td></tr>\n<tr><td>1</td><td>2</td></tr>\n</table>"), "| a | |\n|---|---|\n| 1 | 2 |")

    def test_documents(self):
        with tempfile.TemporaryDirectory() as d:
            for name, text in (("a.md", "Trees\n\n%s\n\nEnd\n" % TABLE), ("a.html", "<html><body><p>Trees</p>%s<p>End</p></body></html>" % TABLE)):
                p = os.path.join(d, name)
                with open(p, "w") as f:
                    f.write(text)
                self.assertIn(WANT, to_markdown(p))


if __name__ == "__main__":
    unittest.main()
