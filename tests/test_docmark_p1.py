"""Context marks of documents."""
import email.message
import re
import sys
import tempfile
import unittest
from unittest import mock
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from atparser import docmark as D  # noqa: E402
from atparser.convert import convert  # noqa: E402
from atparser.mdapi import to_markdown  # noqa: E402

TEXT = "The bridge carries nine thousand vehicles a day and was last painted twelve years ago, so the city decided to repair it this year."
KO = "이 사업은 시민의 안전을 위하여 추진하며, 관계 기관이 함께 점검한 뒤 결과를 공개하기로 하였다."


def p(text, size=11, h=0, bold=False, li=False, **k):
    return dict({"t": "p", "text": text, "role": "heading" if h else "paragraph", "level": h or None, "style": {"size": size, "bold": bold}, "page": 1, "list": {"kind": "b"} if li else None}, **k)


def table(*rows, size=11):
    return {"t": "table", "page": 1, "rows": [[{"r": r, "c": c, "rs": 1, "cs": 1, "kids": [p(x, size) for x in (cell if isinstance(cell, tuple) else (cell,))]} for c, cell in enumerate(row)]
                                              for r, row in enumerate(rows)]}


def says(*blocks, fmt="docx", meta=None):
    parts = D.mark(list(blocks), fmt, meta)
    return parts[0][1] if parts else ""


class Block(unittest.TestCase):
    def test_report(self):
        self.assertEqual(says(p("City Works Department", 12), p("Harbour Bridge Repair", 26, 1), p("Progress report", 18), p("Published 12 May 2026"), p("Report no: CW-2026-041"), p("1. Budget", 14, 2), p(TEXT)),
                         "Harbour Bridge Repair · City Works Department · Progress report · 12 May 2026 · CW-2026-041")

    def test_press_release(self):
        head = table(("보 도 자 료", "http://www.example.go.kr"), ("배포일시", "2026. 10. 1.(목) 09:00", "담당부서", ("가람교통부", "나래도로과")),
                     ("담당과장", "홍길동 (044-000-0001)", "담당자", "홍길동 사무관"), size=12)
        self.assertEqual(says(head, p("해안 88호선 전 구간 개통", 20, 1), p("- 통행시간 절반으로 단축 -", 14, li=True), p("□ " + KO, 14, li=True), p(KO, 14), fmt="hwp"),
                         "해안 88호선 전 구간 개통 · 2026. 10. 1. · 가람교통부 나래도로과 · 통행시간 절반으로 단축")

    def test_department_below_the_text(self):
        foot = table(("담당 부서", "수자원국 하천계획과", "책임자", "과 장", "홍길동 (044-000-0001)"), ("", "", "담당자", "사무관", "홍길동"))
        s = says(p("보도자료", 20, bold=True), p("보도시점 2026. 10. 28.(수) 17:00 배포 2026. 10. 28.(수) 14:00", 10), p("하천 정비 계획 발표", 26, 1), p(KO, 14), p("추진 배경", 15, 2), p(KO, 14), foot, fmt="hwpx")
        self.assertEqual(s, "하천 정비 계획 발표 · 2026. 10. 28. · 수자원국 하천계획과")

    def test_never(self):
        for x in ("Contact: Ann Example, ann@example.org", "Tel. 020 0000 0002", "[insert date here]", "Dear Sir or Madam", "© Maple copyright 2026", "안내 02-0000-0003", "NOTE please read the guidance"):
            self.assertEqual(says(p("Harbour Bridge Repair", 26, 1), p(x), p("Budget", 14, 2), p(TEXT)), "Harbour Bridge Repair", x)

    def test_the_first_sentence_ends_the_title_block(self):
        for x in ("Counseling sessions rose by 18% compared with last year.", "The date and place are as follows.",
                  "\u8bfb\u8005\u6bd4\u4e0a\u5e74\u589e\u52a0\u4e8622%\u3002", "\u305f\u3060\u3057\u5728\u5eab\u7cbe\u5ea6\u306e\u554f\u984c\u306f\u6bce\u5e74\u7e70\u308a\u8fd4\u3055\u308c\u307e\u3059\u3002"):
            self.assertEqual(says(p("Harbour Bridge Repair", 26, 1), p(x), p("Kept short"), p("Budget", 14, 2), p(TEXT)), "Harbour Bridge Repair", x)

    def test_lines_that_only_look_like_sentences(self):
        for x, y in (("2026. 10. 12.", "2026. 10. 12."), ("12 May 2026.", "12 May 2026"), ("The Harbour Works and Bridge Company Ltd.", "The Harbour Works and Bridge Company Ltd."),
                     ("How do we keep our old rivers clean?", "How do we keep our old rivers clean?"), ("A guide for schools.", "A guide for schools.")):
            self.assertIn(y, says(p("Harbour Bridge Repair", 26, 1), p(x), p("Budget", 14, 2), p(TEXT)), x)

    def test_no_title_no_mark(self):
        for b in ([p(TEXT), p("Budget", 14, 1), p(TEXT), p("Dates", 14, 1), p(TEXT)],
                  [p("Contents", 14, 1), p("Budget 3"), p("Budget", 14, 1), p(TEXT)],
                  [p("1. Introduction", 14, 1), p(TEXT), p("2. Budget", 14, 1), p(TEXT)],
                  [p("Foreword", 14, 1), p(TEXT), p("Budget", 14, 1), p(TEXT)],
                  [p("Dated ________ 201[]", bold=True), p("(1) [INSERT NAME]", li=True), p("Scope", 11, 1), p(TEXT)],
                  [p("REVISED NOVEMBER 2026", 14, bold=True), p(TEXT), p("Scope", 12, 1), p(TEXT)]):
            self.assertEqual(says(*b), "", b[0]["text"])

    def test_which_line_is_the_title(self):
        self.assertEqual(says(p("관계기관 합동", 28, 1), p("동네책방 운영지원 신속 집행 방안", 25), p(KO, 14), fmt="hwp"), "동네책방 운영지원 신속 집행 방안 · 관계기관 합동")
        self.assertTrue(says(p("Inspection and Cleaning of Pond Installations", 26), p("ESTATE MANAGEMENT", 28), p("Version 2.1"), p(TEXT)).startswith("Inspection and Cleaning of Pond Installations · "))
        self.assertEqual(says(p("The Government's response to", 28, 1), p("the review of bus fare", 28, 2), p(TEXT)), "The Government's response to the review of bus fare")
        self.assertEqual(says(p("붙임1 개소식 개최 계획(안)", 20, 1), p(KO), fmt="hwp"), "개소식 개최 계획(안)")
        self.assertEqual(says(table(("Title", "Pier Cleaning Agreement"), ("Date", "3 May 2026")), p(TEXT), p("Scope", 14, 2), p(TEXT)), "Pier Cleaning Agreement · 3 May 2026")

    def test_table_head_is_no_field(self):
        s = says(p("Tender calendar", 20, 1), table(("Title", "Date", "Amount"), ("Bridge", "3 May 2026", "100")), p(TEXT))
        self.assertEqual(s, "Tender calendar")

    def test_budget(self):
        long = "An independent review of the harbour bridge and of the seven other crossings of the river between the old town and the airport, with proposals"
        s = says(p(long, 26, 1), p("City Works Department"), p("12 May 2026"), p(TEXT))
        self.assertTrue(s.endswith("…") and long.startswith(s[:-1]))
        self.assertLessEqual(D._tok(s), D.BUDGET + 1)


class Web(unittest.TestCase):
    PAGE = "<html><head><title>%s</title></head><body><main>%s<h2>Fees</h2><p>" + TEXT + "</p></main></body></html>"

    def md(self, name, text, **cfg):
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / name
            f.write_text(text, encoding="utf-8")
            convert(str(f), d + "/o", page_md=d + "/p.md", log=None, cfg=cfg or None)
            out = (Path(d) / "o" / (f.stem + ".md")).read_text(encoding="utf-8")
            self.assertEqual(out, to_markdown(str(f), cfg=cfg or None))
            self.assertEqual(out.count("<!-- document:"), Path(d, "p.md").read_text(encoding="utf-8").count("<!-- document:"))
            return out

    def test_site_name(self):
        self.assertIn("## Fees\n\n<!-- document: Hire a room · Millbrook Library -->\n\nThe bridge", self.md("a.html", self.PAGE % ("Hire a room | Millbrook Library", "<h1>Hire a room</h1><p>%s</p>" % TEXT)))
        self.assertIn("<!-- document: Hire a room -->", self.md("a.html", self.PAGE % ("Untitled document", "<h1>Hire a room</h1><p>%s</p>" % TEXT)))
        self.assertIn("<!-- document: Hire a room -->", self.md("a.html", self.PAGE % ("Old name of another page | Site", "<h1>Hire a room</h1><p>%s</p>" % TEXT)))

    def test_front_matter(self):
        md = self.md("a.md", "---\ntitle: Grant guidelines\nauthor: ann@example.org\ndate: 2027-01-28\norganization: Stonebridge Council\n---\n\n%s\n\n## Levels\n\n%s\n\n```\n# no heading\nx\n```\n" % (TEXT, TEXT))
        self.assertIn("## Levels\n\n<!-- document: Grant guidelines · 2027-01-28 · Stonebridge Council -->\n\n", md)
        self.assertEqual(md.count("<!-- document:"), 1)

    def test_readme(self):
        self.assertIn("## Use\n\n<!-- document: hdrs · Headers for Harbour -->\n\n", self.md("README.md", "# hdrs\nHeaders for Harbour\n\n## Use\n%s\n" % TEXT))

    def test_switch(self):
        src = "# Harbour Bridge Repair\n\nCity Works Department\n\n## Budget\n\n%s\n\n## Dates\n\n%s\n" % (TEXT, TEXT)
        on, off = self.md("a.md", src), self.md("a.md", src, context_marks="off")
        self.assertEqual(on.count("<!-- document: Harbour Bridge Repair · City Works Department -->"), 2)
        self.assertEqual(re.sub(r"<!-- document: .*? -->\n\n", "", on), off)
        self.assertEqual(self.md("a.md", src, context_marks="title").count("<!-- document: Harbour Bridge Repair -->"), 2)

    def test_mail(self):
        m = email.message.EmailMessage()
        m["Subject"], m["From"], m["To"], m["Date"] = "Papers for Monday", "Ann Example <ann@example.org>", "bo@example.org", "Fri, 14 Jan 2028 08:42:00 +0000"
        m.set_content("Hello Bo,\n\nplease find the papers attached.\n")
        m.add_attachment(("# Hire of rooms\n\nMillbrook Library\n\n## Fees\n\n%s\n" % TEXT).encode(), maintype="text", subtype="markdown", filename="rooms.md")
        m.add_attachment((TEXT + "\n").encode(), maintype="text", subtype="plain", filename="note.txt")
        md = self.md("a.eml", m.as_string())
        self.assertRegex(md, r"# Fees\n\n<!-- document: Hire of rooms · Millbrook Library -->\n")
        self.assertRegex(md, r"note\.txt\n\n<!-- document: Papers for Monday · 14 Jan 2028 -->\n")
        self.assertNotRegex(md, r"<!-- document: [^>]*(?:Ann|@)")

    def test_after_the_merge(self):
        from test_pipeline import Stub
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / "a.md"
            f.write_text("# Harbour Bridge Repair\n\nCity Works Department\n\n## Budget\n\n%s\n" % TEXT)
            for v, n in (("cover", 1), ("off", 0)):
                convert(str(f), d + "/o", log=None, mode="image", model=Stub(), cfg={"context_marks": v})
                self.assertEqual(Path(d, "o", "a.md").read_text().count("<!-- document: Harbour Bridge Repair · City Works Department -->"), n)


class Place(unittest.TestCase):
    M = "<!-- document: T -->"

    def put(self, md, heads=("T",), **k):
        out = D.put([(1, md)], [("", "T", list(heads))], **k)[0][1]
        self.assertEqual(re.sub(r"\n+", "\n", out.replace(self.M, "")), re.sub(r"\n+", "\n", md))
        return out

    def test_headings(self):
        self.assertEqual(self.put("# T\n\ncover\n\n## A\n\n### B\n\n%s\n\n## C" % TEXT), "# T\n\ncover\n\n## A\n\n### B\n\n%s\n\n%s\n\n## C" % (self.M, TEXT))
        self.assertEqual(self.put("# A\n\ntext", heads=()).count(self.M), 1)
        self.assertEqual(self.put("# T\n\n## A\n\n```\n# comment\n%s\n```\n" % TEXT).count(self.M), 1)
        self.assertEqual(self.put("# T\n\n## A\n\n%s\n\n# T\n\n%s" % (TEXT, TEXT)).count(self.M), 2)
        self.assertEqual(D.put([(1, "# T\n\n## A"), (2, TEXT)], [("", "T", ["T"])]), [(1, "# T\n\n## A\n\n" + self.M), (2, TEXT)])

    @mock.patch.object(D, "SHORT", 60)
    def test_section_of_one_line(self):
        title = "Harbour Bridge Repair: Progress Report"
        put = lambda md, text: D.put([(1, md)], [("", text, [title])])[0][1]  # noqa: E731
        md = "# %s\n\n## Contact\n\nCall 555 0100\n\n## Budget\n\n%s\n" % (title, TEXT)
        out = put(md, title + " \u00b7 City Works Department")
        self.assertIn("## Contact\n\n<!-- document: City Works Department -->\n\nCall", out)
        self.assertIn("## Budget\n\n<!-- document: %s \u00b7 City Works Department -->\n\nThe" % title, out)
        self.assertEqual(put(md, title).count("<!--"), 1)
        self.assertIn("## Contact\n\n<!-- document: %s -->\n\nCall" % title, put(md.replace("# " + title, title, 1), title))
        self.assertIn("## Contact\n\n<!-- document: %s -->\n\n" % title, put(md.replace("Call 555 0100", "<table><tr><td>%s</td></tr></table>" % TEXT), title))

    def test_long_section(self):
        para = "\n\n".join(TEXT for _ in range(40))
        self.assertGreater(self.put("# T\n\n" + para).count(self.M), 2)
        self.assertEqual(self.put("# T\n\n" + para, every=0).count(self.M), 0)
        self.assertEqual(self.put("# T\n\n" + "\n\n".join([TEXT] * 5)).count(self.M), 0)
        out = self.put("# T\n\n" + "\n".join("- " + TEXT + "\n  - sub item" for _ in range(40)))
        self.assertRegex(out, r"sub item\n<!-- document: T -->\n- The")
        self.assertNotRegex(out, r"-->\n+  - ")
        self.assertEqual(self.put("# T\n\n" + "\n".join("%d. %s" % (i, TEXT) for i in range(1, 40))).count(self.M), 0)
        code = "```\n" + "\n\n".join([TEXT] * 40) + "\n```"
        self.assertEqual(self.put("# T\n\n" + code + "\n\n" + TEXT).count(self.M), 1)
        rows = "<table>\n" + "\n".join("<tr><td>%s</td></tr>" % TEXT for _ in range(40)) + "\n</table>"
        self.assertNotRegex(self.put("# T\n\n%s\n\n%s\n\n%s" % (TEXT, rows, TEXT)), r"(?s)<table>.*-->.*</table>")

    def test_page_marks(self):
        md = "# T\n\n## A\n\n%s\n" % TEXT
        a, b = D.put_text(md, "<!-- page 1 -->\n# T\n\n## A\n\n<!-- page 2 -->\n%s\n" % TEXT, [("", "T", ["T"])])
        self.assertEqual(a, "# T\n\n## A\n\n%s\n\n%s\n" % (self.M, TEXT))
        self.assertEqual(b, "<!-- page 1 -->\n# T\n\n## A\n\n%s\n\n<!-- page 2 -->\n%s\n" % (self.M, TEXT))


if __name__ == "__main__":
    unittest.main()
