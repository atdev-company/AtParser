"""Title lines of delimited text files."""
import csv
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

os.environ.setdefault("ATPARSER_HEADING_MODEL", "off")
os.environ.setdefault("ATPARSER_HEADING_MODEL_KO", "off")
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from atparser.convert import convert  # noqa: E402
from atparser.formats import csvgrid as G  # noqa: E402
from atparser.mdapi import to_markdown  # noqa: E402

ROWS = "No,Tool,Fee\n1,Drill,4.50\n2,Ladder,6.00\n3,Saw,3.20\n"
PIPE = "| No | Tool | Fee |\n|---|---|---|\n| 1 | Drill | 4.50 |\n| 2 | Ladder | 6.00 |\n| 3 | Saw | 3.20 |"
LONG = "No,Tool,Fee\n" + "".join(f"{i},Tool with a long name {i},{i}.50\n" for i in range(1, 80))


def md(text, name="export_0012.csv", off="", pages=False):
    with tempfile.TemporaryDirectory() as d, mock.patch.dict(os.environ, {"ATPARSER_HCONV": off}):
        p = Path(d) / name
        p.write_bytes(text.encode("utf-8"))
        if not pages:
            return to_markdown(str(p)).strip()
        convert(str(p), d, page_md=os.path.join(d, "o.md"), mode="parser", log=None)
        return Path(d, "o.md").read_text(encoding="utf-8")


def title(t):
    return G._title({"text": t})


class Titles(unittest.TestCase):
    def test_title_line(self):
        self.assertEqual(md("Harbour tool library\n" + ROWS), "# Harbour tool library\n\n" + PIPE)
        self.assertEqual(md("동네 공구 대여 목록 2027년 8월\n" + ROWS), "# 동네 공구 대여 목록 2027년 8월\n\n" + PIPE)

    def test_long_table_stays_a_pipe_table(self):
        got = md("Harbour tool library\nUnit: EUR\n\n" + LONG)
        self.assertTrue(got.startswith("# Harbour tool library\n\nUnit: EUR\n\n| No | Tool | Fee |\n|---|---|---|\n"), got[:120])
        self.assertEqual((got.count("\n| "), "<" in got), (79 + 1, False))

    def test_name_of_the_file_and_titles_of_the_tables(self):
        got = md("Harbour lending shop 2027\n\nHand tools\n%s\nLadders and ropes\n%s" % (ROWS, ROWS))
        self.assertEqual(got, "# Harbour lending shop 2027\n\n## Hand tools\n\n%s\n\n## Ladders and ropes\n\n%s" % (PIPE, PIPE))
        self.assertEqual(md("Hand tools\n%s\nLadders and ropes\n%s" % (ROWS, ROWS)), "# Hand tools\n\n%s\n\n# Ladders and ropes\n\n%s" % (PIPE, PIPE))

    def test_other_lines_above_the_table_stay_lines(self):
        for t in ("Exported by: Mina Holt (2027-05-08 16:50)", "Search result: 40 rows", "Printed 08/01/2027", "This file holds every tool that can be lent."):
            self.assertEqual(md(t + "\n" + ROWS), t + "\n\n" + PIPE)

    def test_comment_lines(self):
        got = md("# Water level log 2027\n# Interval: 12 min\n# Device no.: SN-95173\n" + ROWS)
        self.assertEqual(got, "# Water level log 2027\n\n\\# Interval: 12 min\n\n\\# Device no.: SN-95173\n\n" + PIPE)
        self.assertEqual(md("# of tools by branch\n" + ROWS), "# # of tools by branch\n\n" + PIPE)

    def test_what_is_a_title(self):
        for t in ("Tool rental list", "Inventory", "Staff directory 2027", "Orders, March 2027", "Water log August 2027", "Daily sales report 2027-08-01", "Werkzeugliste 2027", "Lista de precios", "배송 내역 2027년 3월",
                  "2027년 8월 배송 내역", "회원 명부", "2027년 2분기 지점별 매출", "设备清单", "2027年5月出库明细", "備品の貸出一覧 2027年5月", "# Water log 2027",
                  "Table 3: Loans by branch", "<표 2> 지점별 대여 현황"):
            self.assertTrue(title(t), t)
        for t in ("Page 2 of 7", "Sheet 2", "58 rows", "총 58건", "검색 결과 58건", "共58条记录", "第2页", "2027-08-01", "Stand 01.08.2027", "Created on 1 August 2027", "조회 기간 2027.08.01 ~ 2027.08.31", "작성일자 2027-08-01", "2027년 8월", "2027년 8월 현재",
                  "2027年5月現在", "(단위: 천원)", "Unit: EUR", "EUR", "单位：元", "Confidential", "list_2027.csv", "https://example.org/x", "SN-95173", "id", "n/a", "출처: 별빛청", "본 자료는 매일 갱신됩니다.", "Table 3", "Branch: North"):
            self.assertFalse(title(t), t)

    def test_switch(self):
        self.assertEqual(md("Harbour tool library\n" + ROWS, off="-csvhead"), "Harbour tool library\n\n" + PIPE)
        self.assertTrue(md("Harbour tool library\n" + LONG, off="-csvhead").startswith("<table><caption>Harbour tool library</caption>\n<tr><th>No</th>"))


class PageMarker(unittest.TestCase):
    def test_empty_line_above_a_table(self):
        self.assertEqual(md(ROWS, pages=True), "<!-- page 1 -->\n\n" + PIPE + "\n")
        self.assertEqual(md("Search result: 40 rows\n" + ROWS, pages=True), "<!-- page 1 -->\nSearch result: 40 rows\n\n" + PIPE + "\n")
        self.assertEqual(md(ROWS, pages=True, off="-csvpagemark"), "<!-- page 1 -->\n" + PIPE + "\n")

    def test_it_follows_the_headings_that_open_the_file(self):
        self.assertEqual(md("Harbour tool library\n" + ROWS, pages=True), "# Harbour tool library\n\n<!-- page 1 -->\n\n" + PIPE + "\n")
        self.assertEqual(md("Harbour tool library\nUnit: EUR\n" + ROWS, pages=True), "# Harbour tool library\n\n<!-- page 1 -->\nUnit: EUR\n\n" + PIPE + "\n")
        self.assertEqual(md("Harbour tool library\n" + ROWS, pages=True, off="-csvpagemark"), "<!-- page 1 -->\n# Harbour tool library\n\n" + PIPE + "\n")

    def test_one_marker_whatever_the_file_holds(self):
        for t in ("", "\n", "Harbour tool library\n", "No,Tool\n", ROWS, "Harbour tool library\n\n" + ROWS):
            self.assertEqual(md(t, pages=True).count("<!-- page 1 -->"), 1, repr(t))


class Dialect(unittest.TestCase):
    WANT = [["No", "Tool", "Fee"], ["1", "Drill, small", "4.50"], ["2", 'Saw 15"', "6.00"], ["3", "Rope", "3.20"]]

    def grid(self, text, first=","):
        return [r for r in G.parse(text, G.delimiter(text, first)) if any(r)]

    def test_ways_of_quoting(self):
        for name, text in (("usual", 'No,Tool,Fee\n1,"Drill, small",4.50\n2,"Saw 15""",6.00\n3,Rope,3.20\n'),
                           ("space after the separator", 'No, Tool, Fee\n1, "Drill, small", 4.50\n2, "Saw 15""", 6.00\n3, Rope, 3.20\n'),
                           ("backslash", 'No,Tool,Fee\n1,"Drill, small",4.50\n2,"Saw 15\\"",6.00\n3,"Rope",3.20\n'),
                           ("whole lines", '"No,Tool,Fee"\r\n"1,""Drill, small"",4.50"\r\n"2,Saw 15"",6.00"\r\n"3,Rope,3.20"\r\n')):
            self.assertEqual(self.grid(text), self.WANT, name)
        self.assertEqual(self.grid("No,Tool,Fee\n1,'Drill, small',4.50\n2,'It''s new',6.00\n"), [["No", "Tool", "Fee"], ["1", "Drill, small", "4.50"], ["2", "It's new", "6.00"]])

    def test_signs_that_are_text(self):
        rows = [["No", "Tool", "Fee"], ["1", "'Drill'", "4.50"], ["2", "'90s saw", "C:\\new\\"], ["3", '15" rope', "it's"]]
        self.assertEqual(self.grid("\n".join(",".join(r) for r in rows)), rows)

    def test_a_quote_that_is_never_closed(self):
        for k in range(3):
            r = [["No", "Tool", "Fee"], ["1", "Drill", "4.50"], ["2", "Saw", "6.00"], ["3", "Rope", "3.20"], ["4", "Lamp", "7.10"]]
            r[2][k] = '"' + r[2][k]
            self.assertEqual(self.grid("\n".join(",".join(x) for x in r)), r)
        last = "No,Tool,Fee\n1,Drill,4.50\n2,\"Saw,6.00"
        self.assertEqual(self.grid(last), [["No", "Tool", "Fee"], ["1", "Drill", "4.50"], ["2", '"Saw', "6.00"]])

    def test_line_breaks_inside_a_field(self):
        text = 'No,Tool,Fee\n1,"Drill, small\nwith case, red\nand bits, five",4.50\n2,"Saw\r\nnew",6.00\n'
        self.assertEqual(self.grid(text), [["No", "Tool", "Fee"], ["1", "Drill, small\nwith case, red\nand bits, five", "4.50"], ["2", "Saw\r\nnew", "6.00"]])

    def test_separators(self):
        for d in ",;\t|^~":
            self.assertEqual(self.grid("\n".join(d.join(r) for r in [["No", "Tool", "Fee"], ["1", "Drill", "4.50"], ["2", "Saw", "6.00"]])), [["No", "Tool", "Fee"], ["1", "Drill", "4.50"], ["2", "Saw", "6.00"]], d)
        self.assertEqual(md("sep=;\r\nNo;Tool;Fee\r\n1;Drill;4,50\r\n2;Saw;6,00\r\n"), "| No | Tool | Fee |\n|---|---|---|\n| 1 | Drill | 4,50 |\n| 2 | Saw | 6,00 |")
        self.assertEqual(G.said_delimiter("sep of tools\n1,2\n"), (None, "sep of tools\n1,2\n"))

    def test_large_field_and_switch(self):
        self.assertEqual(len(self.grid('a,b\n1,"%s"\n' % ("x" * 200000))[1][1]), 200000)
        with mock.patch.dict(os.environ, {"ATPARSER_HCONV": "-csvdialect"}):
            text = 'No,Tool\n1,"Drill\n2,Saw\n'
            self.assertEqual(self.grid(text), [x for x in csv.reader(["No,Tool\n"])] + [["1", "Drill\n2,Saw"]])


if __name__ == "__main__":
    unittest.main()
