"""Default table and caption settings."""
import re
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from atparser.convert import convert  # noqa: E402
from atparser.mdapi import to_markdown  # noqa: E402
import openpyxl  # noqa: E402


def book(d):
    wb = openpyxl.Workbook()
    for k, n in enumerate(("Plan", "Budget", "Stores")):
        ws = wb.active if not k else wb.create_sheet()
        ws.title = n
        ws.append(["Harbour Bridge Repair 2026" if not k else f"{n} by quarter"])
        ws.append([])
        ws.append(["Item", "Q1", "Q2"])
        for i in range(3 if k < 2 else 60):
            ws.append([f"{n} item {i}", i, i * 2])
    p = Path(d) / "b.xlsx"
    wb.save(p)
    return p


class Defaults(unittest.TestCase):
    def test_sheets(self):
        with tempfile.TemporaryDirectory() as d:
            p = book(d)
            convert(str(p), d, page_md=d + "/p.md", log=None)
            md = (Path(d) / "b.md").read_text()
            self.assertEqual(md, to_markdown(str(p)))
            self.assertIn("| Item | Q1 | Q2 |", md)
            self.assertEqual(md.count("<caption><!-- document: Harbour Bridge Repair 2026 -->Stores by quarter</caption>"), 1)
            self.assertEqual(md.count("<!-- document: Harbour Bridge Repair 2026 -->"), 2)
            self.assertRegex(md, r"# Budget\n\n<!-- document: Harbour Bridge Repair 2026 -->\n")
            off = to_markdown(str(p), cfg={"context_marks": "off"})
            self.assertEqual(re.sub(r"<!-- document: .*? -->(?:\n\n)?", "", md), off)
            self.assertNotIn("|", to_markdown(str(p), cfg={"table_format": "html"}))

    def test_marks_in_every_mode(self):
        from test_pipeline import Stub
        with tempfile.TemporaryDirectory() as d:
            p = book(d)
            for mode in ("image",):
                convert(str(p), d, page_md=d + "/p.md", log=None, mode=mode, model=Stub())
                self.assertRegex((Path(d) / "b.md").read_text(), r"# Budget\n\n<!-- document: Harbour Bridge Repair 2026 -->\n")

    def test_slides_have_the_short_form_too(self):
        from atparser.compactmd import chosen
        self.assertEqual([chosen("auto", f) for f in ("pptx", "ppt", "odp")], ["compact_tables"] * 3)
        self.assertEqual([chosen("auto", f) for f in ("docx", "hwp", "pdf", "xlsx", "eml")], ["compact_tables"] * 5)
        self.assertEqual(chosen("html", "pptx"), "html")

    def test_html_tables_with_short_picture_names(self):
        from atparser.convert import convert
        with tempfile.TemporaryDirectory() as d:
            p, out = Path(d) / "t.html", Path(d) / "x.md"
            p.write_text('<html><body><p>Text</p><img alt="dot" width="90" height="90" src="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=="></body></html>')
            for kind in ("html", "auto"):
                convert(str(p), d, page_md=str(out), mode="parser", log=None, cfg={"table_format": kind})
                self.assertNotIn("base64", out.read_text())

    def test_every_format_has_the_short_form(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "t.html"
            p.write_text("<html><body><h1>T</h1><table><tr><th>a</th><th>b</th></tr><tr><td>1</td><td>2</td></tr></table></body></html>")
            self.assertIn("| a | b |\n|---|---|\n| 1 | 2 |", to_markdown(str(p)))
            self.assertIn("<table>", to_markdown(str(p), cfg={"table_format": "html"}))


if __name__ == "__main__":
    unittest.main()
