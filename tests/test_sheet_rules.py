"""Spreadsheet rules."""
import contextlib
import io
import os
import re
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

os.environ.setdefault("ATPARSER_HEADING_MODEL", "off")
os.environ.setdefault("ATPARSER_HEADING_MODEL_KO", "off")
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from atparser.convert import convert  # noqa: E402

try:
    import openpyxl
except ImportError:
    openpyxl = None


def run(path):
    with tempfile.TemporaryDirectory() as o, contextlib.redirect_stdout(io.StringIO()):
        with mock.patch.dict(os.environ, ATPARSER_HCONV=",".join(filter(None, (os.environ.get("ATPARSER_HCONV"), "-xlsxcaption,-odscaption")))):
            convert(str(path), o, cfg={"table_format": "html", "context_marks": "off"})
        return (Path(o) / (Path(path).stem + ".md")).read_text(encoding="utf8")


def book(fn):
    with tempfile.TemporaryDirectory() as d:
        wb = openpyxl.Workbook()
        fn(wb)
        p = os.path.join(d, "t.xlsx")
        wb.save(p)
        return run(p)


def _tables(md):
    return re.findall(r"<table>.*?</table>", md, re.S)


@unittest.skipIf(openpyxl is None, "openpyxl missing")
class TestXlsx(unittest.TestCase):
    def test_merged_last_row_is_a_note_line(self):
        def fn(wb):
            ws = wb.active
            ws.title = "Data"
            ws.append(["Name", "Qty", "Unit", "Sum"])
            ws.append(["Bolt", 3, 2, 6])
            ws.append(["Nut", 4, 2, 8])
            ws.append(["零件说明"])
            ws.merge_cells("A4:D4")
        md = book(fn)
        t = _tables(md)
        self.assertEqual(len(t), 1)
        self.assertNotIn("零件说明", t[0])
        self.assertIn("零件说明", md.split("</table>")[1])

    def test_last_row_with_a_number_stays_in_the_table(self):
        def fn(wb):
            ws = wb.active
            ws.append(["Name", "Qty", "Unit", "Sum"])
            ws.append(["Bolt", 3, 2, 6])
            ws.append(["Nut", 4, 2, 8])
            ws.append(["1,234.50"])
            ws.merge_cells("A4:D4")
        self.assertIn("1,234.50", _tables(book(fn))[0])

    def test_formula_without_cached_value_is_calculated(self):
        def fn(wb):
            ws = wb.active
            ws.append(["A", "B", "Prod"])
            ws.append([3, 4, "=A2*B2"])
            ws.append([5, 6, "=A3*B3"])
            ws.append(["Total", None, "=SUM(C2:C3)"])
        md = book(fn)
        self.assertIn("<td>12</td>", md)
        self.assertIn("<td>30</td>", md)
        self.assertIn("<td>42</td>", md)

    def test_formula_rule_off_keeps_the_empty_cells(self):
        def fn(wb):
            ws = wb.active
            ws.append(["A", "B", "Prod"])
            ws.append([3, 4, "=A2*B2"])
            ws.append([5, 6, "=A3*B3"])
        old = os.environ.get("ATPARSER_HCONV")
        os.environ["ATPARSER_HCONV"] = "-sheetcalc"
        try:
            md = book(fn)
        finally:
            if old is None:
                os.environ.pop("ATPARSER_HCONV")
            else:
                os.environ["ATPARSER_HCONV"] = old
        self.assertNotIn("<td>12</td>", md)

    def test_formula_evaluator(self):
        from atparser.formats.xlsx_calc import _Book, _Eval
        b = _Book({"S": {(1, 1): 2.0, (2, 1): 3.0, (3, 1): "x"}})
        ev = lambda f: _Eval(b, "S", f).run()  # noqa: E731
        self.assertEqual(ev("=SUM(A1:A2)*2"), 10.0)
        self.assertEqual(ev('=IF(A1>A2,"big","small")'), "small")
        self.assertEqual(ev("=ROUND(A1/A2*100,1)"), 66.7)
        self.assertEqual(ev('=A3&"-"&A1'), "x-2")
        with self.assertRaises(Exception):
            ev("=VLOOKUP(A1,A1:A2,1,0)")

    def test_title_and_subtitle_lines_are_paragraphs(self):
        def fn(wb):
            ws = wb.active
            ws["A1"] = "Quarterly sales report"
            ws["A2"] = "(Unit: USD)"
            ws.append(["Name", "Qty", "Price"])
            ws.append(["A", 1, 2.5])
            ws.append(["B", 3, 4.5])
        md = book(fn)
        t = _tables(md)
        self.assertEqual(len(t), 1)
        self.assertNotIn("Quarterly", t[0])
        self.assertNotIn("Unit", t[0])
        self.assertEqual(len(re.findall("<tr>", t[0])), 3)

    def test_unmarked_note_lines_under_a_table_are_paragraphs(self):
        def fn(wb):
            ws = wb.active
            ws.append(["Name", "Qty", "Price"])
            ws.append(["A", 1, 2.5])
            ws.append(["B", 3, 4.5])
            ws["A4"] = "Source: internal ledger"
            ws["A5"] = "Figures are provisional"
        md = book(fn)
        t = _tables(md)
        self.assertEqual(len(re.findall("<tr>", t[0])), 3)
        self.assertIn("Figures are provisional", md.split("</table>")[1])

    def test_ruled_table_with_unruled_note_lines(self):
        from openpyxl.styles import Border, Side

        def fn(wb):
            ws = wb.active
            thin = Side(style="thin")
            rows = [["Name", "Qty", "Price"], ["A", 1, 2.5], ["B", 3, 4.5], ["C", 5, 6.5]]
            for i, r in enumerate(rows, 1):
                for j, v in enumerate(r, 1):
                    ws.cell(i, j, v).border = Border(left=thin, right=thin, top=thin, bottom=thin)
            ws["A5"] = "Kg"
        t = _tables(book(fn))
        self.assertEqual(len(re.findall("<tr>", t[0])), 4)

    def test_group_label_column_and_empty_separator_column_are_one_table(self):
        def fn(wb):
            ws = wb.active
            ws["A1"], ws["B1"], ws["D1"], ws["E1"] = "Region", "Item", "Qty", "Sum"
            ws["A2"] = "North"
            ws.merge_cells("A2:A4")
            for i, (it, q, s_) in enumerate([("a", 1, 2), ("b", 3, 4), ("c", 5, 6)], 2):
                ws.cell(i, 2, it)
                ws.cell(i, 4, q)
                ws.cell(i, 5, s_)
        t = _tables(book(fn))
        self.assertEqual(len(t), 1)
        self.assertEqual(len(re.findall("<tr>", t[0])), 4)

    def test_parallel_tables_with_the_same_header_merges_stay_two(self):
        def fn(wb):
            ws = wb.active
            for c0 in (1, 5):
                ws.cell(1, c0, "Region")
                ws.merge_cells(start_row=1, start_column=c0, end_row=2, end_column=c0)
                ws.cell(1, c0 + 1, "2025")
                ws.merge_cells(start_row=1, start_column=c0 + 1, end_row=1, end_column=c0 + 2)
                ws.cell(2, c0 + 1, "H1")
                ws.cell(2, c0 + 2, "H2")
                for i, nm in enumerate(["N", "S"], 3):
                    ws.cell(i, c0, nm)
                    ws.cell(i, c0 + 1, i)
                    ws.cell(i, c0 + 2, i * 2)
        self.assertEqual(len(_tables(book(fn))), 2)

    def test_region_rules_off(self):
        def fn(wb):
            ws = wb.active
            ws.append(["Name", "Qty", "Price"])
            ws.append(["A", 1, 2.5])
            ws.append(["B", 3, 4.5])
            ws["A4"] = "Source: internal ledger"
            ws["A5"] = "Figures are provisional"
        old = os.environ.get("ATPARSER_HCONV")
        os.environ["ATPARSER_HCONV"] = "-sheetline"
        try:
            md = book(fn)
        finally:
            if old is None:
                os.environ.pop("ATPARSER_HCONV")
            else:
                os.environ["ATPARSER_HCONV"] = old
        self.assertIn("Figures are provisional", _tables(md)[0])


def _ods(content, name="t.ods"):
    d = tempfile.mkdtemp()
    p = os.path.join(d, name)
    ns = ('xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" '
          'xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" '
          'xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0"')
    doc = ('<?xml version="1.0" encoding="UTF-8"?><office:document-content %s office:version="1.2"><office:body><office:spreadsheet>%s'
           '</office:spreadsheet></office:body></office:document-content>' % (ns, content))
    with zipfile.ZipFile(p, "w") as z:
        z.writestr("mimetype", "application/vnd.oasis.opendocument.spreadsheet", compress_type=zipfile.ZIP_STORED)
        z.writestr("content.xml", doc)
        z.writestr("META-INF/manifest.xml", '<?xml version="1.0"?><manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0">'
                   '<manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.spreadsheet"/></manifest:manifest>')
    return p


def _row(*cells):
    return "<table:table-row>" + "".join('<table:table-cell office:value-type="string"><text:p>%s</text:p></table:table-cell>' % c for c in cells) + "</table:table-row>"


class TestOds(unittest.TestCase):
    def test_text_box_text_is_content(self):
        shape = ('<table:shapes><draw:custom-shape table:end-cell-address="Sheet1.F2" table:end-x="0.1in" table:end-y="0.05in" '
                 'svg:width="2in" svg:height="0.4in" svg:x="0in" svg:y="0in"><text:p>Floating remark about the table</text:p></draw:custom-shape></table:shapes>')
        tbl = ('<table:table table:name="Sheet1">' + shape + '<table:table-column table:number-columns-repeated="3"/>'
               + _row("Name", "Qty", "Sum") + _row("Bolt", "3", "6") + _row("Nut", "4", "8") + "</table:table>")
        md = run(_ods(tbl))
        self.assertIn("Floating remark about the table", md)

    def test_text_box_rule_off(self):
        shape = ('<table:shapes><draw:custom-shape table:end-cell-address="Sheet1.F2" svg:width="2in" svg:height="0.4in">'
                 '<text:p>Floating remark about the table</text:p></draw:custom-shape></table:shapes>')
        tbl = ('<table:table table:name="Sheet1">' + shape + '<table:table-column table:number-columns-repeated="3"/>'
               + _row("Name", "Qty", "Sum") + _row("Bolt", "3", "6") + _row("Nut", "4", "8") + "</table:table>")
        old = os.environ.get("ATPARSER_HCONV")
        os.environ["ATPARSER_HCONV"] = "-odsshapetext"
        try:
            md = run(_ods(tbl))
        finally:
            if old is None:
                os.environ.pop("ATPARSER_HCONV")
            else:
                os.environ["ATPARSER_HCONV"] = old
        self.assertNotIn("Floating remark", md)


class TestPost(unittest.TestCase):
    def cell(self, text, cs=1):
        return {"r": 0, "c": 0, "rs": 1, "cs": cs, "header": False, "kids": [{"t": "p", "text": text}] if text else []}

    def table(self, rows, ncols):
        return {"t": "table", "rows": rows, "ncols": ncols, "kind": "sheet", "page": 1}

    def test_post_pass_only_touches_sheet_tables_with_a_wide_last_row(self):
        from atparser.formats.xlsx import sheet_post
        full = [[self.cell("a"), self.cell("b"), self.cell("c")], [self.cell("1"), self.cell("2"), self.cell("3")]]
        t = self.table(full + [[self.cell("Remark under the table", 3)]], 3)
        out = sheet_post([t])
        self.assertEqual([b["t"] for b in out], ["table", "p"])
        self.assertEqual(len(out[0]["rows"]), 2)
        t2 = self.table(full + [[self.cell("x"), self.cell("y"), self.cell("z")]], 3)
        self.assertEqual([b["t"] for b in sheet_post([t2])], ["table"])
        t3 = dict(self.table(full + [[self.cell("Remark under the table", 3)]], 3), kind="html")
        self.assertEqual([b["t"] for b in sheet_post([t3])], ["table"])
