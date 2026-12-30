"""Delimited files, names and title blocks."""
import csv
import os
import re
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

os.environ.setdefault("ATPARSER_HEADING_MODEL", "off")
os.environ.setdefault("ATPARSER_HEADING_MODEL_KO", "off")
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from atparser.convert import convert  # noqa: E402
from atparser.formats import csvgrid as G, sheetmark as M  # noqa: E402
from atparser.formats.html import decode, japanese  # noqa: E402
from atparser.mdapi import to_markdown  # noqa: E402

try:
    import openpyxl
except ImportError:
    openpyxl = None

HEAD = ["No", "Item", "Place", "Price"]
ROWS = [HEAD] + [[str(i), "Lamp %d" % i, "Hall %d" % (i % 3), "%d,500" % i] for i in range(1, 5)]
LONG = [HEAD] + [[str(i), "Lamp number %d" % i, "Hall %d" % (i % 3), "%d,500" % i] for i in range(1, 80)]


def plain(rows, **kw):
    with mock.patch.dict(os.environ, {"ATPARSER_HCONV": "-csvhead"}):
        return md(rows, **kw)


def md(rows, name="export_0012.csv", delim=",", enc="utf-8", cfg=None, raw=None):
    with tempfile.TemporaryDirectory() as d:
        p = Path(d) / name
        if raw is not None:
            p.write_bytes(raw)
        else:
            with open(p, "w", newline="", encoding=enc) as f:
                csv.writer(f, delimiter=delim).writerows(rows)
        return to_markdown(str(p), cfg=cfg).strip()


def pipe(rows):
    w = len(rows[0])
    line = lambda r: "| " + " | ".join(r) + " |"  # noqa: E731
    return "\n".join([line(rows[0]), "|" + "---|" * w, *map(line, rows[1:])]).replace("|  |", "| |")


class Csv(unittest.TestCase):
    def test_one_clean_table_keeps_its_grid(self):
        self.assertEqual(md(ROWS), pipe(ROWS))
        long = md(LONG)
        self.assertEqual((long.count("| Lamp number"), "document:" in long, "<caption>" in long), (79, False, False))

    def test_empty_fields_and_short_rows_are_no_new_table(self):
        rows = [HEAD, ["1", "", "Hall", ""], ["2", "Lamp"], ["", "", "", "7"]]
        self.assertTrue(G.plain(rows))
        self.assertIsNone(G.blocks([list(r) for r in rows]))

    def test_an_empty_line_between_records(self):
        rows = LONG[:12] + [[]] + LONG[12:24]
        self.assertEqual(md(rows), pipe(LONG[:24]))
        self.assertEqual(md([HEAD, [""] * 4, [""] * 4, [""] * 4, *ROWS[1:]]), pipe(ROWS))

    def test_an_empty_column_of_one_table_stays(self):
        rows = [r[:2] + [""] + r[2:] for r in ROWS]
        self.assertEqual(md(rows), pipe(rows))

    def test_title_unit_and_notes(self):
        rows = [["Harbour Museum lamp register"], ["(Unit: USD)"], [], *ROWS, [], ["The next count is on 4 May; ask Ben Lowe."]]
        want = "Harbour Museum lamp register\n\n(Unit: USD)\n\n" + pipe(ROWS) + "\n\nThe next count is on 4 May; ask Ben Lowe."
        self.assertEqual(md(rows), "# " + want)
        self.assertEqual(plain(rows), want)

    def test_long_table_carries_the_title_block(self):
        rows = [["Harbour Museum"], ["Lamp register"], ["Period: 2025"], [], *LONG]
        self.assertEqual(md(rows), "# Harbour Museum\n\n## Lamp register\n\nPeriod: 2025\n\n" + pipe(LONG))
        self.assertTrue(plain(rows).startswith("<table><caption>Harbour Museum Lamp register Period: 2025</caption>\n<tr><th>No</th>"))

    def test_blocks_and_tables_beside_each_other(self):
        got = md([["Lamps"], *ROWS, [], ["Chairs"], *ROWS])
        self.assertEqual(got, "# Lamps\n\n%s\n\n# Chairs\n\n%s" % (pipe(ROWS), pipe(ROWS)))
        two = [["Item", "Score", "Mean"], ["Light", "12", "3.5"], ["Sound", "19", "4.5"]]
        rows = [["Lamps", "", "", "", "", "Opinions", "", ""]] + [a + [""] + (two[i] if i < 3 else ["", "", ""]) for i, a in enumerate(ROWS)]
        self.assertEqual(md(rows), "# Lamps\n\n%s\n\n# Opinions\n\n%s" % (pipe(ROWS), pipe(two)))

    def test_delimiter_with_a_title_and_thousands_separators(self):
        for d in ";\t":
            got = md([["Harbour Museum, lamp register"], [], *LONG], delim=d)
            self.assertEqual(got, "# Harbour Museum, lamp register\n\n" + pipe(LONG))
        self.assertEqual(G.delimiter("a;b\n1,5;2,5\n3,5;4,5\n", ";"), ";")

    def test_keyed_lines_of_a_data_format_stay_one_table(self):
        rows = [["@Caption", "Lines"], ["@Date", "2025-07-04"], ["@Unit", "en"], ["", ""], ["2015", "17"], ["2016", "18"]]
        self.assertIsNone(G.blocks(rows))

    def test_switches(self):
        rows = [["Harbour Museum lamp register"], [], *ROWS]
        with mock.patch.dict(os.environ, {}):
            self.assertTrue(md(rows, cfg={"context_marks": "off"}).startswith("# Harbour Museum lamp register\n\n| No |"))
            self.assertTrue(plain(rows, cfg={"context_marks": "off"}).startswith("Harbour Museum lamp register\n\n| No |"))


class FileName(unittest.TestCase):
    def test_names_that_say_something(self):
        for a, b in (("sales_by_region_2025.csv", "sales by region 2025"), ("/x/HarborTrust_AssetRegister(1).csv", "Harbor Trust Asset Register"), ("시설대관_요금표_2025-06.csv", "시설대관 요금표 2025-06"),
                     ("lamp-price-list-20250318.tsv", "lamp price list 20250318")):
            self.assertEqual(M.file_name(a), b)

    def test_ids_and_names_of_tools(self):
        for a in ("export_0012.csv", "20250318_1142.csv", "data (3).csv", "0c7a1c3e5c7b.csv", "report1008.csv", "n1101010.csv", "csv_test_014.csv", "download-7052.csv", "two_col_992.csv", "table.csv", "lamp_price_00231.csv",
                  "결과_최종.csv", "Untitled.csv"):
            self.assertIsNone(M.file_name(a), a)

    def test_where_the_name_stands(self):
        t = "<!-- document: harbour lamp register 2025 -->"
        self.assertEqual(md(ROWS, "harbour_lamp_register_2025.csv"), t + "\n\n" + pipe(ROWS))
        self.assertTrue(md(LONG, "harbour_lamp_register_2025.csv").startswith("<table><caption>%s</caption>\n<tr><th>No</th>" % t))
        self.assertNotIn("document:", md([["Museum lamps and chairs"], [], *LONG], "harbour_lamp_register_2025.csv"))
        for off in ({"context_marks": "off"}, {"hc_csvfilename": False}):
            self.assertNotIn("document:", md(LONG, "harbour_lamp_register_2025.csv", cfg=off))


class TitleBlock(unittest.TestCase):
    @staticmethod
    def part(*lines, table=None):
        return [{"t": "p", "text": "Main", "sheet_name": True}] + [{"t": "p", "text": x, "row0": i} for i, x in enumerate(lines)] + ([table] if table else [])

    def facts(self, title, *lines, table=None):
        return M.facts(self.part(title, *lines, table=table), title)

    def test_what_belongs_to_it(self):
        t = "Harbour Museum stock count"
        self.assertEqual(self.facts(t, "Period: 2025", "Department: Collections", "Author: Ben Lowe"), ["Period: 2025", "Department: Collections"])
        self.assertEqual(self.facts(t, "Introduction", "This workbook holds the counts of all rooms of the museum since the year 2010."), [])
        self.assertEqual(self.facts(t, "Contact details", "Write to us when a number looks wrong or a room is missing.", "Department: Collections"), [])
        self.assertEqual(self.facts(t, "N Attridge", "100 Quay Street, Seaholm, ZZ1 2AB", "Published: 4 May 2025"), ["Published: 4 May 2025"])

    def test_label_value_table(self):
        row = lambda *c: [{"kids": [{"t": "p", "text": x}]} for x in c]  # noqa: E731
        t = "비품 보유 현황"
        self.assertEqual(self.facts(t, table={"t": "table", "rows": [row("담당부서", "총무팀"), row("담당자", "김가온"), row("기준일", "2025-03-14")]}), ["담당부서: 총무팀", "기준일: 2025-03-14"])

    @unittest.skipIf(openpyxl is None, "openpyxl")
    def test_in_a_workbook(self):
        with tempfile.TemporaryDirectory() as d:
            wb = openpyxl.Workbook()
            ws = wb.active
            ws.title = "Main"
            for r in (["Stock count"], ["Harbour Museum"], ["Period: 2025"], ["Department: Collections"], [], *LONG):
                ws.append(r)
            b, c = wb.create_sheet("People"), wb.create_sheet("Log")
            for r in ROWS:
                b.append(r)
            for r in [*LONG, [], ["Ask Ben Lowe."]]:
                c.append(r)
            p = os.path.join(d, "w.xlsx")
            wb.save(p)
            got, name = to_markdown(p), to_markdown(p, cfg={"context_marks": "title"})
            t = "<!-- document: Stock count \u00b7 Harbour Museum \u00b7 Period: 2025 \u00b7 Department: Collections -->"
            self.assertIn("# Main\n\n<table><caption>Stock count Harbour Museum Period: 2025 Department: Collections</caption>\n", got)
            self.assertIn("# People\n\n%s\n\n| No |" % t, got)
            self.assertIn("# Log\n\n<table><caption>%s</caption>\n<tr>" % t, got)
            self.assertIn("</table>\n\n%s\nAsk Ben Lowe." % t, got)
            self.assertEqual((got.count(t), name.count("<!-- document: Stock count -->")), (3, 3))
            a = [m for _, m in convert(p, d, mode="parser", log=None, cfg={"table_format": "html"})[1]]
            _, b, s = convert(p, d, mode="parser", log=None, cfg={"table_format": "html", "_context_later": True})
            self.assertNotIn("document:", "".join(m for _, m in b))
            self.assertEqual([x.strip("\n") for x in M.put([m for _, m in b], s["context_mark_sheets"])], [x.strip("\n") for x in a])


class ShiftJis(unittest.TestCase):
    def test_read_as_japanese(self):
        t = "年,売上高\n2015,百貨店とスーパー\n2016,コンビニエンスストア\n"
        self.assertEqual(decode(t.encode("cp932")), t)
        self.assertIn("コンビニエンスストア", md(None, raw=t.encode("cp932")))

    def test_others_are_not(self):
        for t, e in (("구분,금액\n가온특별시,가람구 총무팀\n", "cp949"), ("caf\u00e9,\u00e9t\u00e9 \u00e0 Paris\n", "cp1252"), ("\u5317\u4eac,\u4e0a\u6d77\u5e02\u516c\u53f8\n", "gbk"), ("\u53f0\u5317,\u516c\u53f8\u5831\u544a\n", "big5")):
            self.assertIsNone(japanese(t.encode(e)), e)


if __name__ == "__main__":
    unittest.main()
