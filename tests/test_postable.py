"""Tables drawn with positioned boxes."""
import os
from unittest import mock
import re
import tempfile
import unittest
from pathlib import Path

from atparser.mdapi import to_markdown

BEFORE, BEHIND = "The first paragraph of the page says what the table shows.", "The last paragraph says who has counted."
ROWS = [["Dept.", "Q1", "Q2"], ["Sales", "48", "95"], ["Audit", "72", "31"], ["Legal", "16", "83"]]


_HTML_TABLES = mock.patch.dict(os.environ, ATPARSER_TABLE_FORMAT="html")


def setUpModule():
    _HTML_TABLES.start()


def tearDownModule():
    _HTML_TABLES.stop()


def cell(text, left, top, style="", tag="div"):
    return f'<{tag} style="position:absolute;left:{left};top:{top};{style}">{text}</{tag}>'


def grid(rows=ROWS, unit="px", step=(120, 34), style="", tag="div"):
    return "".join(cell(t, f"{8 + step[0] * c}{unit}", f"{7 + step[1] * r}{unit}", style, tag) for r, row in enumerate(rows) for c, t in enumerate(row) if t is not None)


def page(body):
    return f'<html><body><article><p>{BEFORE}</p><div style="position:relative;width:560px;height:200px">{body}</div><p>{BEHIND}</p></article></body></html>'


def markdown(body):
    with tempfile.TemporaryDirectory() as t:
        path = Path(t) / "p.html"
        path.write_text(page(body), encoding="utf-8")
        return to_markdown(str(path))


class Tables(unittest.TestCase):
    def rows(self, body):
        return [re.findall(r"<td[^>]*>(.*?)</td>", r, re.S) for r in re.findall(r"<tr>(.*?)</tr>", markdown(body), re.S)]

    def test_boxes_with_numbers_are_a_table(self):
        self.assertEqual(self.rows(grid()), ROWS)
        self.assertEqual(self.rows(grid(unit="pt", tag="span")), ROWS)

    def test_the_order_of_the_boxes_does_not_matter(self):
        parts = [cell(t, f"{8 + 120 * c}px", f"{7 + 34 * r}px") for c in range(3) for r, t in enumerate(row[c] for row in ROWS)]
        self.assertEqual(self.rows("".join(parts)), ROWS)

    def test_an_empty_place_stays_empty(self):
        rows = [list(r) for r in ROWS]
        rows[2][1] = None
        self.assertEqual(self.rows(grid(rows))[2], ["Audit", "", "31"])

    def test_words_only_need_lines_or_frames(self):
        words = [["Room", "Host"], ["Blue hall", "Ines"], ["Red hall", "Milo"], ["Garden", "Vera"]]
        self.assertEqual(self.rows(grid(words)), [])
        lines = "".join(cell("", "0px", f"{34 * r}px", "width:240px;height:1px;background:#444") for r in range(5))
        self.assertEqual(self.rows(lines + grid(words)), words)
        self.assertEqual(self.rows(grid(words, style="border:1px solid #444")), words)

    def test_columns_of_text_stay_paragraphs(self):
        text = [["The first column of a page tells", "while the second one goes on with", "and the third one ends in 2024"]] * 5
        self.assertEqual(self.rows(grid(text)), [])
        self.assertEqual(self.rows(grid([["The first column of the page", "the second column"]] * 6)), [])

    def test_a_row_of_tiles_stays_as_it_is(self):
        self.assertEqual(self.rows(grid([["12", "34", "56"], ["Visits", "Sales", "Returns"]])), [])

    def test_nothing_gets_lost(self):
        md = markdown(cell("Title of the sheet", "8px", "-30px") + grid() + cell("Source: own count", "8px", "150px"))
        for t in (BEFORE, "Title of the sheet", "Source: own count", BEHIND, *[t for r in ROWS for t in r]):
            self.assertIn(t, md)
        self.assertLess(md.index("Title of the sheet"), md.index("<table>"))
        self.assertLess(md.index("</table>"), md.index("Source: own count"))


if __name__ == "__main__":
    unittest.main()
