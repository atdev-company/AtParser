"""Small Word files of common layouts."""
import contextlib
import io
import os
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

os.environ.setdefault("ATPARSER_HEADING_MODEL", "off")
os.environ.setdefault("ATPARSER_HEADING_MODEL_KO", "off")
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))

from atparser import lookrank as L  # noqa: E402
from atparser import structure as S  # noqa: E402
from atparser.convert import convert  # noqa: E402
from atparser.formats import doc_native as DN  # noqa: E402
from atparser.formats import docx as DX  # noqa: E402
from test_docx_declared import BODY, CT, DRELS, NUM, RELS, STYLES, W, heads, p  # noqa: E402

R = 'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"'
LONG = "The office checked all entrances of the building in spring and replaced the worn parts before the summer season began."
TEXT = p(LONG) + p(LONG)


_HTML_TABLES = mock.patch.dict(os.environ, ATPARSER_TABLE_FORMAT="html")


def setUpModule():
    _HTML_TABLES.start()


def tearDownModule():
    _HTML_TABLES.stop()


def tbl(*rows, line=True):
    b = '<w:tblBorders>%s</w:tblBorders>' % "".join('<w:%s w:val="single" w:sz="4"/>' % s for s in ("top", "left", "bottom", "right", "insideH", "insideV")) if line else ""
    n = max(len(r) for r in rows)
    return '<w:tbl><w:tblPr>%s</w:tblPr><w:tblGrid>%s</w:tblGrid>%s</w:tbl>' % (b, '<w:gridCol w:w="2000"/>' * n, "".join("<w:tr>%s</w:tr>" % "".join(
        "<w:tc><w:tcPr>%s</w:tcPr>%s</w:tc>" % ('<w:gridSpan w:val="%d"/>' % (n - len(r) + 1) if i == len(r) - 1 and len(r) < n else "", c if c.startswith("<w:") else p(c)) for i, c in enumerate(r)) + "" for r in rows))


def sect(*refs, last=False, title=False):
    x = "<w:sectPr>%s%s</w:sectPr>" % ("".join('<w:%sReference w:type="%s" r:id="%s"/>' % r for r in refs), "<w:titlePg/>" if title else "")
    return x if last else "<w:p><w:pPr>%s</w:pPr></w:p>" % x


def make(path, body, parts=None, styles="", num=NUM):
    rel = "".join('<Relationship Id="%s" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer" Target="footer%s.xml"/>' % (k, k[3:]) for k in parts or {})
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("[Content_Types].xml", CT)
        z.writestr("_rels/.rels", RELS)
        z.writestr("word/_rels/document.xml.rels", DRELS.replace("</Relationships>", rel + "</Relationships>"))
        z.writestr("word/document.xml", '<?xml version="1.0" encoding="UTF-8"?><w:document %s %s><w:body>%s</w:body></w:document>' % (W, R, body))
        z.writestr("word/styles.xml", STYLES.replace("</w:styles>", styles + "</w:styles>"))
        z.writestr("word/numbering.xml", num)
        for k, x in (parts or {}).items():
            z.writestr("word/footer%s.xml" % k[3:], '<?xml version="1.0" encoding="UTF-8"?><w:ftr %s>%s</w:ftr>' % (W, x))
    return path


AS_JOIN = mock.patch.dict("atparser.structure.HCONV", {"declshow": True, "lookhead": True, "drawlabel": True, "declvote": True,
                                                     "declpeer": False, "peervote": False, "lookkin": False, "drawtext": False, "addrline": False})


class FileCase:
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.old = os.environ.get("ATPARSER_HCONV")

    def tearDown(self):
        self.d.cleanup()
        os.environ.pop("ATPARSER_HCONV", None)
        if self.old is not None:
            os.environ["ATPARSER_HCONV"] = self.old

    def md(self, body, parts=None, off="", trace=False, **k):
        os.environ["ATPARSER_HCONV"] = off
        out = os.path.join(self.d.name, "o")
        os.makedirs(out, exist_ok=True)
        with contextlib.redirect_stdout(io.StringIO()):
            convert(make(os.path.join(self.d.name, "a.docx"), body, parts, **k), out, trace=trace)
        return (Path(out) / "a.md").read_text(encoding="utf8")


IMPRINT = [p("The office looks after %s in all buildings of the town and answers every question about them in writing." % x) for x in ("doors", "windows", "lights")]
FOOT = p("Guide to doors") + p("2")


class PageOfItsFooter(FileCase, unittest.TestCase):
    def parts(self, imprint):
        return {"rId11": FOOT, "rId12": imprint, "rId13": FOOT}

    def body(self, second=""):
        return p("Guide to doors", bold=True, size=40) + TEXT + sect(("footer", "default", "rId11")) + second + sect(("footer", "default", "rId12")) + p("Keys", bold=True, size=30) + TEXT + \
            sect(("footer", "default", "rId13"), last=True)

    def test_text_between_the_sections(self):
        for grid in ("".join(IMPRINT), tbl([IMPRINT[0]], ["".join(IMPRINT[1:]), ""], line=False)):
            for trace in (False, True):
                m = self.md(self.body(), self.parts(grid), trace=trace)
                self.assertTrue(0 < m.index("The office checked") < m.index("looks after doors") < m.index("looks after lights") < m.index("Keys"), m)
                self.assertNotIn("<td", m)
                self.assertNotIn("looks after", self.md(self.body(), self.parts(grid), off="-hfpage", trace=trace))

    def test_last_section(self):
        b = p("Guide to doors", bold=True, size=40) + TEXT + sect(("footer", "default", "rId11")) + p("Printed in May") + sect(("footer", "even", "rId12"), ("footer", "default", "rId13"), last=True)
        m = self.md(b, {"rId11": FOOT, "rId12": "".join(IMPRINT), "rId13": "".join(IMPRINT) + p("No. 7")})
        self.assertGreater(m.index("looks after doors"), m.index("Printed in May"))
        self.assertEqual(m.count("looks after doors"), 1)
        self.assertIn("No. 7", m)

    def test_running_footer_stays_out(self):
        self.assertNotIn("looks after", self.md(self.body(TEXT * 3), self.parts("".join(IMPRINT))))
        self.assertNotIn("looks after", self.md(self.body(), self.parts(IMPRINT[0])))
        b = p("Guide to doors", bold=True, size=40) + TEXT + sect(("footer", "default", "rId11")) + sect(("footer", "default", "rId12")) + p("Keys", bold=True, size=30) + TEXT * 4 + sect(last=True)
        self.assertNotIn("looks after", self.md(b, self.parts("".join(IMPRINT))))

    def test_doc(self):
        d = mock.Mock(hdd=[0] * 14, base={"hdd": 1000}, ccp={"text": 900}, sect_cps=[0, 1, 1300], text="x" * 1000 + (LONG[:98] + "\r") * 3)
        raw = b"\0" * 512 + b"\xec\xa5" + b"\0" * 0x52 + (4000).to_bytes(4, "little") + b"\0" * 8
        with mock.patch.object(DN.doc_ms, "parse", return_value=d) as f:
            self.assertFalse(DN._hf_page("x", raw))
            d.hdd = [0] * 10 + [297] * 4
            self.assertTrue(DN._hf_page("x", raw))
            d.sect_cps = [0, 800, 1300]
            self.assertFalse(DN._hf_page("x", raw))
            f.reset_mock()
            self.assertFalse(DN._hf_page("x", raw.replace((4000).to_bytes(4, "little"), (200).to_bytes(4, "little"))))
            f.assert_not_called()


class LayoutGrid(FileCase, unittest.TestCase):
    def test_no_lines(self):
        rows = [LONG, ""], ["Post box 7", ""], ["Tel. 123", ""]
        self.assertNotIn("<t", self.md(TEXT + tbl(*rows, line=False)))
        self.assertIn("<td>Post box 7</td>", self.md(TEXT + tbl(*rows)))
        self.assertIn("<td>Post box 7</td>", self.md(TEXT + tbl(*rows, line=False), off="-undrawn"))


class RuledList(FileCase, unittest.TestCase):
    HEAD, ROWS = p("Food items", bold=True), (["Cream of tomato soup"], ["Salad of the day"], ["Fish with rice"])

    def test_list(self):
        md = self.md(TEXT + tbl([self.HEAD], *self.ROWS))
        self.assertIn("<table", md)
        self.assertIn("<td>Fish with rice</td>", md)
        self.assertNotIn("<table", self.md(TEXT + tbl([self.HEAD], *self.ROWS), off="-ruledlist"))
        self.assertIn("<table", self.md(TEXT + tbl([self.HEAD], [""], [""], [""])))
        one = lambda *no: tbl([self.HEAD], *self.ROWS).replace("<w:tcPr>", "<w:tcPr><w:tcBorders>%s</w:tcBorders>" % "".join('<w:%s w:val="nil"/>' % x for x in no))  # noqa: E731
        self.assertIn("<table", self.md(TEXT + one("top").replace('<w:top w:val="nil"/>', '<w:top w:val="single"/>', 1)))
        self.assertNotIn("<table", self.md(TEXT + one("top", "bottom")))

    def test_no_list(self):
        self.assertNotIn("<table", self.md(TEXT + tbl([self.HEAD], *self.ROWS, line=False)))
        self.assertNotIn("<table", self.md(TEXT + tbl([self.HEAD], *self.ROWS[:2])))
        self.assertNotIn("<table", self.md(TEXT + tbl([self.HEAD], [LONG], [p("Your answer", bold=True)], [LONG])))
        self.assertNotIn("<table", self.md(TEXT + tbl([self.HEAD], *self.ROWS[:2], [TEXT])))
        self.assertNotIn("<table", self.md(TEXT + tbl([self.HEAD], [""], ["Checked."], [""])))


class BoxWithHeads(FileCase, unittest.TestCase):
    def box(self, fill="E0E0E0", line=True):
        t = tbl([p("Details of the applicant", bold=True)], [p("Name of the organisation:") + p("Name of the supervisor:")], line=line)
        return t.replace("<w:tcPr>", '<w:tcPr><w:shd w:val="clear" w:fill="%s"/>' % fill, 1)

    def test_table(self):
        md = self.md(TEXT + self.box(), off="+formbox")
        self.assertIn("<table", md)
        self.assertIn("Details of the applicant</td>", md)
        self.assertNotIn("<table", self.md(TEXT + self.box()))

    def test_no_table(self):
        self.assertNotIn("<table", self.md(TEXT + self.box(fill="FFFFFF"), off="+formbox"))
        self.assertNotIn("<table", self.md(TEXT + self.box(fill="1F3864"), off="+formbox"))
        self.assertNotIn("<table", self.md(TEXT + self.box(line=False), off="+formbox"))


class TitleInTwoParagraphs(unittest.TestCase):
    def par(self, text, size, name="Title Text", align="CENTER", runs=None):
        return {"t": "p", "text": text, "style": {"size": size, "bold": True, "font": "F"}, "pinfo": {"style_name": name, "align": align, "rsegs": runs or [(text, size, True)]}}

    def test_pair(self):
        a, b = self.par("Business Continuity Plan", 20, align=""), self.par("Templates and Checklists", 20)
        self.assertTrue(S._title_pair(a, b))
        self.assertFalse(S._title_pair(a, self.par("Templates", 16)))
        self.assertFalse(S._title_pair(self.par("The plan", 20, name="Subtitle"), self.par("Templates", 20, name="Subtitle")))
        self.assertFalse(S._title_pair(self.par("The plan:", 20), b))

    def test_run(self):
        a = self.par("National fund sales result", 23, name="x", runs=[("National fund ", 23, True), ("sales result", 22, True)])
        b = self.par("Remaining amounts", 22, name="x")
        self.assertTrue(S._title_run(a, b, 11))
        self.assertFalse(S._title_run(self.par("National fund sales result", 23, name="x"), b, 11))
        self.assertFalse(S._title_run(a, self.par("Remaining amounts", 22, name="x", align="LEFT"), 11))


class RowWithoutHeight(FileCase, unittest.TestCase):
    def test_rows(self):
        b = TEXT + tbl(["Name", ""], ["Phone", ""], ["", ""])
        i = b.rindex("<w:tr>")
        hidden = b[:i] + b[i:].replace("<w:tcPr></w:tcPr>", "<w:tcPr><w:hideMark/></w:tcPr>")
        self.assertEqual(self.md(b).count("<tr>"), 3)
        self.assertEqual(self.md(hidden).count("<tr>"), 2)
        self.assertEqual(self.md(hidden, trace=True).count("<tr>"), 2)
        self.assertEqual(self.md(hidden, off="-hiderow").count("<tr>"), 3)
        self.assertEqual(self.md(b[:i] + "<w:tr><w:trPr><w:trHeight w:val=\"300\"/></w:trPr>" + hidden[i + 6:]).count("<tr>"), 3)
        self.assertEqual(self.md(hidden[:i] + hidden[i:].replace("<w:hideMark/>", "", 1)).count("<tr>"), 3)


def h(t, size=22, bold=True, **k):
    return p(t, bold=bold, size=size, **k) + TEXT


@AS_JOIN
class Vote(FileCase, unittest.TestCase):
    def test_title_does_not_count(self):
        b = p("Rooms and keys of the town hall", size=52) + TEXT + p("Rooms", "Heading1") + TEXT + p("Keys", "Heading1") + TEXT + p("Main report of May", bold=True, size=26) + \
            p("Printed by the office", bold=True, size=26)
        self.assertEqual([t for _, t in heads(self.md(b))], ["Rooms and keys of the town hall", "Rooms", "Keys"])
        self.assertIn("Main report of May", [t for _, t in heads(self.md(b, off="-declvote"))])


@AS_JOIN
class ShownTitles(FileCase, unittest.TestCase):
    H1, H2, H3 = (lambda t: p(t, "Heading1") + TEXT), (lambda t: p(t, "Heading2") + TEXT), (lambda t: p(t, "Heading3") + TEXT)

    def md_heads(self, b, **k):
        return heads(self.md(b, **k))

    def test_look_of_a_declared_title(self):
        H1, H2 = ShownTitles.H1, ShownTitles.H2
        b = H1("Rooms") + H2("Halls") + p("Kitchens", bold=True, size=32) + TEXT + H2("Cellars") + H1("Keys")
        self.assertEqual(self.md_heads(b), [(1, "Rooms"), (2, "Halls"), (2, "Kitchens"), (2, "Cellars"), (1, "Keys")])
        self.assertNotIn((2, "Kitchens"), self.md_heads(b, off="-declshow"))

    def test_words_that_are_no_title(self):
        H1, H2 = ShownTitles.H1, ShownTitles.H2
        for t in ("Total cost: £149,800", "and their owners", "This is needed:", "www.example.org/keys", "keys@example.org", "ABC-XYZ-01-Door", "The hall is open.", "[Name of the hall]", "Cm8371 £6.25"):
            b = H1("Rooms") + H2("Halls") + p(t, bold=True, size=32) + TEXT + H2("Cellars") + H1("Keys")
            self.assertEqual(len(self.md_heads(b)), 4, t)
        self.assertTrue(L._title_words("Key 1: what opens the door?", True) and L._title_words("Report 5: keys of the town") and L._title_words("a) Keys") and L._title_words("(a) Keys (new)"))
        self.assertFalse(L._title_words("Proposed work: painting", True))

    def test_bold_lines_in_the_size_of_the_text(self):
        H1, H2 = ShownTitles.H1, ShownTitles.H2
        b = H1("Rooms") + H2("Halls") + h("Low halls") + h("High halls") + H1("Keys") + h("Old keys")
        self.assertEqual(self.md_heads(b), [(1, "Rooms"), (2, "Halls"), (3, "Low halls"), (3, "High halls"), (1, "Keys"), (3, "Old keys")])
        self.assertEqual(len(self.md_heads(H1("Rooms") + H2("Halls") + h("What to bring") + H1("Keys") + h("Remarks"))), 3)

    def test_labels(self):
        H1, H2 = ShownTitles.H1, ShownTitles.H2
        form = "".join(p(t, bold=True) + p("Enter it here") for t in ("First name", "Last name", "Date of birth"))
        self.assertEqual(len(self.md_heads(H1("Rooms") + H2("Halls") + form + H1("Keys") + H2("Locks"))), 4)
        drawing = "".join(p(t, bold=True, size=30) for t in ("Policy", "Practice", "Teaching", "Materials"))
        self.assertEqual(len(self.md_heads(H1("Rooms") + H2("Halls") + drawing + H1("Keys") + H2("Locks") + H2("Bolts"))), 5)
        cover = p("Rooms of the hall", bold=True, size=60) + p("May 2026", bold=True, size=48)
        self.assertNotIn("May 2026", [t for _, t in self.md_heads(cover + H1("Rooms") + H2("Halls") + H1("Keys"))])

    def test_larger_than_the_declared(self):
        H1, H2, H3 = ShownTitles.H1, ShownTitles.H2, ShownTitles.H3
        b = TEXT + H2("Rooms") + H3("Halls") + p("Control of the guide", size=52) + TEXT + H2("Keys") + H3("Locks")
        self.assertIn((2, "Control of the guide"), self.md_heads(b))
        self.assertIn((2, "Notes"), self.md_heads(H1("Rooms") + H3("Halls") + p("Notes", size=32) + TEXT + H1("Keys")))

    def test_titles_of_groups(self):
        art = "".join(p(t, bold=True) + p("%d. Rule %d" % (n, n), "Out1") + TEXT + p("%d. Rule %d" % (n + 1, n + 1), "Out1") + TEXT for n, t in ((1, "ROOMS"), (3, "KEYS"), (5, "LOCKS")))
        st = '<w:style w:type="paragraph" w:styleId="Out1"><w:name w:val="Level 1"/><w:pPr><w:outlineLvl w:val="0"/></w:pPr><w:rPr><w:b/></w:rPr></w:style>'
        got = self.md_heads(art, styles=st)
        self.assertEqual([n for n, _ in got], [1, 2, 2] * 3)
        self.assertEqual([n for n, _ in self.md_heads(art, styles=st, off="-declshow")], [1] * 6)

    def test_captions(self):
        H1, H2 = ShownTitles.H1, ShownTitles.H2
        cap = lambda t: "".join(p("%s %d. %s" % (t, n, x), bold=True) + p("(unit: km)") + tbl(["a", "b"], ["c", "d"]) for n, x in ((1, "Rooms"), (2, "Halls"), (3, "Keys")))  # noqa: E731
        self.assertEqual(len(self.md_heads(H1("Rooms") + H2("Halls") + cap("Exhibit") + H1("Keys") + H2("Locks"))), 4)
        titles = "".join(p("%s in detail" % x, bold=True) + tbl(["a", "b"], ["c", "d"]) for x in ("Rooms", "Halls", "Keys"))
        self.assertEqual(len(self.md_heads(H1("Rooms") + H2("Halls") + titles + H1("Keys") + H2("Locks"))), 7)

    def test_contents_on_top(self):
        H1, H2 = ShownTitles.H1, ShownTitles.H2
        self.assertIn((1, "Contents"), self.md_heads(p("Contents", bold=True, size=32) + p("Rooms and halls of the old house") + p("Keys and locks of the old house") + H1("Rooms") + H2("Halls") + H1("Keys")))


@AS_JOIN
class TitleBlock(FileCase, unittest.TestCase):
    SEC = "".join(p(t, "Heading1") + TEXT for t in ("Rooms", "Halls", "Keys"))

    def test_lines_of_one_title(self):
        t = p("Preventing", bold=True, size=72, jc="center") + p("damage in halls", bold=True, size=72, jc="center") + p("A guide", bold=True, size=72, jc="center")
        md = self.md(t + self.SEC)
        self.assertEqual(heads(md), [(1, "Preventing damage in halls A guide"), (2, "Rooms"), (2, "Halls"), (2, "Keys")])
        self.assertEqual(md.count("A guide"), md.count("Preventing"))
        self.assertEqual([t for _, t in heads(self.md(t + self.SEC, off="-titleblock"))], ["Rooms", "Halls", "Keys"])

    def test_title_of_the_contents_list(self):
        sec = "".join(h(t, 32) + h(t + " in detail", 24) for t in ("Rooms", "Halls", "Keys"))
        two = lambda t: p("RULES FOR THE BUILDING", bold=True, size=40) + p(t, bold=True, size=40) + TEXT + sec  # noqa: E731
        self.assertEqual(heads(self.md(two("OF THE TOWN OF NEWFIELD")))[0], (1, "RULES FOR THE BUILDING OF THE TOWN OF NEWFIELD"))
        self.assertEqual([t for _, t in heads(self.md(two("LIST OF CONTENTS")))][:2], ["RULES FOR THE BUILDING", "LIST OF CONTENTS"])
        self.assertEqual([t for _, t in heads(self.md(two("LIST OF CONTENTS"), off="-titletoc"))][0], "RULES FOR THE BUILDING LIST OF CONTENTS")

    def test_no_larger_than_the_sections(self):
        words = "Inspection of the halls in Newfield"
        line = lambda size, t=words: p(t, bold=True, size=size, jc="center")  # noqa: E731
        for size in (36, 38, 40):
            self.assertEqual(heads(self.md(line(size) + self.SEC))[0], (1, words), size)
        self.assertEqual(heads(self.md(line(30) + tbl(["Date", "May"], ["Office", "Halls"]) + self.SEC))[0], (1, words))
        self.assertEqual(len(heads(self.md(p("A line above it.") + line(36) + self.SEC))), 3)
        self.assertEqual(len(heads(self.md(line(30) + self.SEC))), 3)
        self.assertNotIn((1, words), heads(self.md(line(36) + self.SEC + line(36, "Lights of the halls") + TEXT)))

    def test_name_of_the_issuer(self):
        t = p("Newfield Hall Office", bold=True, size=36, jc="center")
        self.assertEqual(len(heads(self.md(t + self.SEC))), 4)
        self.assertEqual(len(heads(self.md(t + self.SEC + p("The Newfield Hall Office checked all entrances of the building in spring.")))), 3)
        one = p("Rules for the halls", "Heading1") + t + p("Rooms", "Heading2") + TEXT + p("Halls", "Heading2") + TEXT
        self.assertNotIn("Newfield Hall Office", [x for _, x in heads(self.md(one))])


class LevelsOfAll(FileCase, unittest.TestCase):
    def lv(self, b, **k):
        return "".join(str(n) for n, _ in heads(self.md(b, **k)))

    def test_equal_looks_have_one_level(self):
        b = p("Guide to the building", size=52, bold=True) + p("Rooms", size=32, bold=True) + TEXT + p("Keys", ol=3, size=24, bold=True) + TEXT + p("Doors", size=32, bold=True) + TEXT + h("Locks", 24) + \
            h("Lights", 32) + h("Lamps", 24) + h("Bulbs", 24)
        self.assertEqual(self.lv(b), "12323233")

    def test_first_of_several_sections(self):
        b = h("What are doors?", 40) + h("Who opens them?", 40) + h("What happens next?", 40)
        self.assertEqual(self.lv(b), "111")
        self.assertEqual(self.lv(b, off="-lookword"), "122")

    def test_title_of_the_same_size(self):
        rest = h("Doors") + h("Windows") + h("Lights")
        self.assertEqual(self.lv(h("Rules for the building", jc="center") + rest), "1222")
        self.assertEqual(self.lv(h("RULES FOR THE BUILDING") + rest), "1222")
        self.assertEqual(self.lv(h("Rules for the building").replace("<w:pPr></w:pPr>", '<w:pPr><w:ind w:firstLine="2600"/></w:pPr>', 1) + rest), "1222")
        self.assertEqual(self.lv(h("Rules for the building") + rest.replace("<w:b/>", '<w:b/><w:u w:val="single"/>')), "1222")
        self.assertEqual(self.lv(p("Rules for the building", bold=True) + rest), "1222")
        self.assertEqual(self.lv(h("Rules for the building") + h("Foreword") + rest), "12222")
        self.assertEqual(self.lv(h("Rules for the building") + rest), "1111")

    def test_annex_beside_the_title(self):
        heads_ = [{"t": "p", "role": "heading", "level": n, "text": t, "style": {"size": s, "bold": True}} for n, t, s in
                  ((1, "Guide", 20.0), (2, "Rooms", 14.0), (3, "Keys", 14.0), (2, "Doors", 14.0), (2, "Windows", 14.0), (2, "Lights", 14.0), (1, "Annex A", 14.0))]
        L.run_word(heads_, {}, 11.0)
        self.assertEqual([b["level"] for b in heads_], [1, 2, 2, 2, 2, 2, 2])

    def test_annex_under_a_larger_title(self):
        def lv(off=""):
            os.environ["ATPARSER_HCONV"] = off
            return L.levels([{"text": t, "style": {"size": z, "bold": True}} for t, z in (("Guide", 20.0), ("Rooms", 16.0), ("1 Halls", 11.0), ("1.1 Doors", 11.0), ("2 Lights", 11.0), ("Annex A", 11.0),
                            ("Forms", 11.0), ("Annex B", 11.0), ("Keys", 16.0))], 11.0, over=True)
        self.assertEqual(lv(), [1, 2, 3, 4, 3, 3, 4, 3, 2])
        self.assertNotEqual(lv("-annexlevel"), lv())

    def test_title_of_two_lines(self):
        def lv(*rows):
            b = [{"t": "p", "role": "heading", "level": n, "text": t, "style": {"size": z, "bold": True}} if n else {"t": "p", "text": t, "style": {"size": z}} for n, t, z in rows]
            L.run_word(b, {}, 11.0)
            return [x["level"] for x in b if x.get("level")]
        rest = ((2, "Rooms", 14.0), (0, LONG, 11.0), (3, "Keys", 12.0), (0, LONG, 11.0), (2, "Doors", 14.0), (0, LONG, 11.0))
        self.assertEqual(lv((1, "Report on the halls", 18.0), (1, "of the town of Newfield", 18.0), *rest), [1, 1, 2, 3, 2])
        self.assertEqual(lv((1, "Report on the halls", 18.0), (0, LONG, 11.0), (2, "Gardens", 18.0), *rest)[:3], [1, 2, 3])
        self.assertEqual(lv((1, "Guide", 18.0), (1, "Gardens", 18.0), *rest, *rest, (2, "Parks", 18.0), (0, LONG, 11.0))[:2], [1, 2])


class OverASeries(FileCase, unittest.TestCase):
    def test_no_masthead_label(self):
        b = p("Circular of the office, May.") + h("CHANGES") + "".join(h("%d. Changes to the rules for %s" % (n, x)) for n, x in ((1, "halls"), (2, "keys"), (3, "doors")))
        b = b.replace(TEXT, "", 1)
        self.assertEqual([t for _, t in heads(self.md(b))][0], "CHANGES")
        self.assertNotIn("CHANGES", [t for _, t in heads(self.md(b, off="-mastown"))])

    def test_section_with_a_table(self):
        t = tbl(["Name", ""], ["Hall", ""], ["Phone", ""])
        b = TEXT + p("About you", bold=True) + t + p("About the hall and its doors", bold=True) + t + p("Question", bold=True) + t
        self.assertEqual([x for _, x in heads(self.md(b))], ["About you", "About the hall and its doors", "Question"])
        self.assertEqual([x for _, x in heads(self.md(b, off="-mastown"))], ["About the hall and its doors", "Question"])

    def lv(self, *rows):
        b = []
        for t, z, own in rows:
            b += [{"t": "p", "role": "heading", "level": 1, "text": t, "style": {"size": z, "bold": True}}] + [{"t": "p", "text": LONG, "style": {"size": 11.0}}] * own
        L.run_word(b, {}, 11.0)
        return [x["level"] for x in b if x.get("level")]

    def test_levels(self):
        self.assertEqual(self.lv(("STATEMENT OF CHANGES", 11.0, 0), ("1. Halls", 11.0, 1), ("2. Keys", 11.0, 1), ("CONTACTS", 11.0, 1)), [1, 2, 2, 1])
        self.assertEqual(self.lv(("BACKGROUND", 11.0, 1), ("1. Halls", 11.0, 1), ("2. Keys", 11.0, 1), ("CONTACTS", 11.0, 1)), [1, 1, 1, 1])
        self.assertEqual(self.lv(("Rooms", 11.0, 1), ("Change history", 11.0, 0), ("1. Halls", 11.0, 1), ("Doors", 11.0, 1), ("Windows", 11.0, 1), ("Lights", 11.0, 1)), [1] * 6)
        os.environ["ATPARSER_HCONV"] = "-overseries"
        self.assertEqual(self.lv(("STATEMENT OF CHANGES", 11.0, 0), ("1. Halls", 11.0, 1), ("2. Keys", 11.0, 1), ("CONTACTS", 11.0, 1)), [1, 1, 1, 1])


@AS_JOIN
class NoTitleStartsSmall(FileCase, unittest.TestCase):
    def go(self, *rows):
        b = [{"t": "p", "text": t, "style": {"size": 11.0, "bold": w}, **({"role": "heading", "level": n} if n else {})} for n, t, w in rows]
        L.continued(b, 11.0)
        return [x["text"] for x in b if x.get("role") == "heading"]

    def test_address(self):
        text = (0, LONG, False)
        got = self.go((1, "Embassies", True), text, (2, "www.embassy.example/london", True), text, (2, "user11@example.com", True), text, (2, "Mail: user11@example.com", True), text)
        self.assertEqual(got, ["Embassies", "Mail: user11@example.com"])

    def test_second_line_of_a_title(self):
        text = (0, LONG, False)
        self.assertEqual(self.go((1, "Report of the Committee", True), (1, "on the Upkeep of Harbour Lamps", True), (1, "and Other Fittings", True), text, (1, "Rooms", True), text),
                         ["Report of the Committee on the Upkeep of Harbour Lamps and Other Fittings", "Rooms"])
        self.assertEqual(self.go((1, "Rooms", True), text, (1, "the Boat Inspection", True), text, (1, "Keys", True), text), ["Rooms", "Keys"])
        self.assertEqual(self.go((1, "Memorandum", True), (1, "of", True), (1, "The Hall Company", True), text), ["Memorandum", "The Hall Company"])

    def test_the_title_itself_may_start_small(self):
        text = (0, LONG, False)
        self.assertEqual(self.go((1, "smart halls and their keys", True), text, (2, "Rooms", True), text), ["smart halls and their keys", "Rooms"])
        b = [{"t": "p", "text": t, "style": {"size": z, "bold": True}, **({"role": "heading", "level": n} if n else {})}
             for n, t, z in ((0, LONG, 11.0), (1, "smart halls", 20.0), (0, LONG, 11.0), (2, "Rooms", 14.0), (0, LONG, 11.0), (2, "the last key", 14.0), (0, LONG, 11.0))]
        L.continued(b, 11.0)
        self.assertEqual([x["text"] for x in b if x.get("role") == "heading"], ["smart halls", "Rooms"])

    def test_titles_that_start_small(self):
        text = (0, LONG, False)
        rows = [r for t in ("a. Floors", "ii) The Fund", "eReminders", "iXBRL Test System", "Rooms", "Halls") for r in ((2, t, True), text)]
        self.assertEqual(len(self.go(*rows)), 6)
        rows = [r for t in ("about us", "our halls", "keys", "Rooms") for r in ((2, t, True), text)]
        self.assertEqual(len(self.go(*rows)), 4)

    def test_file(self):
        b = h("Rules for the halls") + h("the Boat Inspection") + h("Keys") + h("www.halls.example")
        self.assertEqual([t for _, t in heads(self.md(b))], ["Rules for the halls", "Keys"])
        self.assertEqual(len(heads(self.md(b, off="-smallstart"))), 4)


@AS_JOIN
class TheLookDecides(FileCase, unittest.TestCase):
    NAMES = ("Halls", "Keys", "Rooms", "Floors", "Stairs", "Doors")
    LONGER = "Compensation for the death or injury of a visitor when driving or travelling in a car of the hall company"

    def go(self, *rows, names=NAMES, size=12.0):
        p = lambda t, s=11.0, w=False, **k: {"t": "p", "text": t, "style": {"size": s, "bold": w}, **k}  # noqa: E731
        b = [x for n in names for x in (p(n, size, True, role="heading", level=3), p(LONG))]
        b += [p(*r[:3], **(r[3] if len(r) > 3 else {})) if isinstance(r, tuple) else r for r in rows]
        L.owned(b, 11.0)
        return [(x["text"], x["level"]) for x in b if x.get("role") == "heading" and x["text"] not in names]

    def test_long_and_repeated(self):
        text = (LONG, 11.0, False)
        for t in (self.LONGER, "Rules"):
            self.assertEqual(self.go((t, 12.0, True), text), [(t, 3)])

    def test_most_lines_of_the_look(self):
        text = (LONG, 11.0, False)
        self.assertEqual(self.go(("Rules", 12.0, True), text, names=self.NAMES[:4]), [])
        self.assertEqual(self.go(*[r for t in ("Rules", "Forms", "Tables") for r in ((t, 12.0, True), text)]), [])
        self.assertEqual(self.go(("Rules", 11.0, True), text), [])

    def test_what_is_no_title(self):
        text = (LONG, 11.0, False)
        for t in ("November 2011", "12 May 2011", "Table 3: Keys", "[Figure] The hall", "(draft)", "Keep the doors closed at night.", "and the floors", "The rooms:", "Sponsor: Anna Example", "\u2022 Rules"):
            self.assertEqual(self.go((t, 12.0, True), text), [], t)
        self.assertEqual(self.go(("Preliminary: extent", 14.0, True), text, size=14.0), [("Preliminary: extent", 3)])
        self.assertEqual(self.go(("Rules", 12.0, True, {"list": {"ordered": False, "level": 0}}), text), [])
        self.assertEqual(self.go(("The Hall Company", 12.0, True), ("Hall Street", 12.0, True), text), [])
        self.assertEqual(self.go(("Appointed 14 November 2002", 12.0, True), ("Halls", 12.0, True, {"role": "heading", "level": 3}), text), [])

    def test_file(self):
        b = "".join(h(n) + p(LONG) for n in self.NAMES) + h(self.LONGER) + p(LONG)
        self.assertIn(self.LONGER, [t for _, t in heads(self.md(b))])
        self.assertNotIn(self.LONGER, [t for _, t in heads(self.md(b, off="-lookhead"))])


class LargestLineIsTheTitle(FileCase, unittest.TestCase):
    TITLE = "Good practice for the care of the doors, keys and stairs of the halls and of all rooms beside them"

    def test_long_title_below_the_office(self):
        rest = h("Rooms") + h("Keys")
        b = p("Council of the Halls", bold=True, size=48) + p(self.TITLE, bold=True, size=56) + p("April 2008", bold=True, size=42) + rest
        self.assertIn((1, self.TITLE), heads(self.md(b)))
        self.assertNotIn(self.TITLE, [t for _, t in heads(self.md(b, off="-titlefar"))])
        b = p(LONG + " " + LONG) + p(self.TITLE, bold=True, size=56) + TEXT + rest
        self.assertNotIn(self.TITLE, [t for _, t in heads(self.md(b))])

    def test_plain_title_in_the_middle(self):
        b = tbl((p("Forms for changes of the licence", size=26, jc="center"),)) + p("") + tbl(("Name", "Form"), ("Address", "1V")) + TEXT
        self.assertEqual([t for _, t in heads(self.md(b))], ["Forms for changes of the licence"])
        self.assertEqual(heads(self.md(b, off="-titlefar")), [])
        self.assertEqual(heads(self.md(b.replace('<w:jc w:val="center"/>', ""))), [])


class TitleInTheMiddle(FileCase, unittest.TestCase):
    REST = h("BACKGROUND") + h("1. ROOMS AND HALLS") + h("2. KEYS AND DOORS") + h("3. PAYMENT")

    def mid(self, *lines):
        return "".join(p(t, bold=True, size=22, jc="center") for t in lines)

    def test_title_of_a_contract(self):
        b = p("Dated ____________ 2026", jc="center") + self.mid("(1) [INSERT NAME]", "(2) [INSERT NAME]", "MODEL", "HIRE AGREEMENT 4A") + TEXT + self.REST
        want = [(1, "MODEL HIRE AGREEMENT 4A"), (2, "BACKGROUND"), (2, "1. ROOMS AND HALLS"), (2, "2. KEYS AND DOORS"), (2, "3. PAYMENT")]
        self.assertEqual(heads(self.md(b)), want)
        self.assertNotIn("MODEL HIRE AGREEMENT 4A", [t for _, t in heads(self.md(b, off="-midtitle"))])
        b = self.mid("THE COUNCIL OF THE HALLS", "and", "[THE TENANT]", "HIRE AGREEMENT FOR THE HALLS") + TEXT + self.REST
        self.assertEqual(heads(self.md(b))[:2], [(1, "HIRE AGREEMENT FOR THE HALLS"), (2, "BACKGROUND")])
        b = self.mid("Rules of Association", "of", "[INSERT NAME] [Company or Society]") + TEXT + self.REST
        self.assertEqual(heads(self.md(b))[:2], [(1, "Rules of Association"), (2, "BACKGROUND")])

    def test_what_is_no_title(self):
        said = p("The Newfield Hall Office has checked all entrances of the building in spring and replaced the worn parts before the summer season.")
        for first in (self.mid("Newfield Hall Office") + said, self.mid("12 May 2026") + TEXT, self.mid("Confidential") + TEXT, p("HIRE AGREEMENT 4A", bold=True, size=22) + p("HIRE AGREEMENT 4A") + TEXT):
            self.assertNotIn("s-midtitle", [f[0] for f in self.fires(first + self.REST)])

    def fires(self, body):
        from atparser import trace as TR
        got, old = [], TR.fire
        import atparser.structure as S1
        S1.fire, keep = (lambda rule, text="", **k: got.append((rule, text))), S1.fire
        try:
            self.md(body)
        finally:
            S1.fire = keep
        self.assertIs(TR.fire, old)
        return got


def shape(*lines):
    return '<w:p><w:r><w:pict><v:shape xmlns:v="urn:schemas-microsoft-com:vml"><v:textbox><w:txbxContent>%s</w:txbxContent></v:textbox></v:shape></w:pict></w:r></w:p>' % "".join(lines)


@AS_JOIN
class LinesInADrawing(FileCase, unittest.TestCase):
    WORDS = ["Doors", "Rooms", "Halls", "Keys", "Locks"]

    def file(self, *between):
        sec = [p(t, "Heading1", bold=True, size=28) + TEXT for t in ("Purpose", "Results", "Outlook", "Contact")]
        return "".join(a + b for a, b in zip(sec, list(between) + [""] * 4))

    def titles(self, *between, off=""):
        return [t for _, t in heads(self.md(self.file(*between), off=off)) if t not in ("Purpose", "Results", "Outlook", "Contact")]

    def test_chart_and_stamp(self):
        chart = shape(p("Visitors by month", bold=True, size=28, jc="center")) + "".join(shape(p(str(n), bold=True)) + shape(p(w)) for n, w in zip((91, 83, 64, 41, 17), self.WORDS))
        stamp = shape(p("Approved", size=54, jc="center")) + shape(p("No. 2026-845", size=24)) + shape(p("27 January", size=24))
        steps = "".join(shape(p(w + " checked", bold=True, size=30)) for w in self.WORDS)
        self.assertEqual(self.titles(chart, stamp, steps), [])
        self.assertIn("Doors checked", self.titles(chart, stamp, steps, off="-drawlabel,-drawlabels,-drawhide"))

    def test_box_above_its_text(self):
        note = shape(p("Advisory note", bold=True, size=28), TEXT)
        self.assertEqual(self.titles(note, "", note), ["Advisory note"] * 2)
        last = shape(TEXT, p("Records", bold=True, size=28))
        self.assertEqual(self.titles(last, "", last), [])

    def test_alone_in_a_shape(self):
        self.assertEqual(self.titles("", shape(p("Document explainer", bold=True, size=44)) + TEXT), ["Document explainer"])
        logo = p("Evergreen Trust issued this notice.") + shape(p("Evergreen Trust", size=34, jc="center")) + TEXT
        self.assertEqual(self.titles("", logo), [])
        self.assertEqual(self.titles("", shape(p("Outlook", size=38, jc="center"))), [])
        self.assertEqual(self.titles("", "", "", shape(p("Training system", bold=True, size=44))), [])
        goods = tbl(*((w + " and all that belongs to them in the halls of the town", "%d.80" % n) for n, w in enumerate(self.WORDS * 16)))
        small = shape(p("Price list", bold=True, size=20)) + goods.replace("<w:r>", '<w:r><w:rPr><w:sz w:val="16"/></w:rPr>')
        self.assertEqual(self.titles("", small), [])

    def test_form_of_shapes(self):
        form = "".join(shape(p("Part %d: %s" % (n, w), bold=True, size=28)) + shape(p("Name of the office that asks for it")) + shape(p("Date and name of the head of the office")) for n, w in enumerate(self.WORDS[:3], 1))
        self.assertEqual(self.titles("", form), ["Part 1: Doors", "Part 2: Rooms", "Part 3: Halls"])

    def test_short_text_above_the_stamp(self):
        ko = "\uac01 \uacfc\uc81c\uc758 \ub2f4\ub2f9 \ubd80\uc11c\ub294 \ub9d0\uae4c\uc9c0 \uc138\ubd80 \uacc4\ud68d\uc744 \uc81c\ucd9c\ud558\uace0 \ud655\uc778\uc744 \ubc1b\ub294\ub2e4."
        b = p("\uc548\ub0b4", bold=True, size=28) + p(ko) + shape(p("\uc2b9\uc778 \uc644\ub8cc", size=54, jc="center")) + p(ko) + p("\uacb0\uacfc", bold=True, size=28) + p(ko)
        self.assertNotIn("\uc2b9\uc778 \uc644\ub8cc", [t for n, t in heads(self.md(b)) if n == 1])

    def test_rtf(self):
        par = lambda t, n=22, b="": "\\pard%s\\fs%d %s\\par\n" % (b, n, t)  # noqa: E731
        draw = "".join("{\\shp{\\*\\shpinst{\\sp{\\sn shapeType}{\\sv 202}}{\\shptxt %s}}}\n" % par(w + " checked", 30, "\\b") for w in self.WORDS)
        sec = lambda t: par(t, 28, "\\outlinelevel0\\b") + "\\b0" + par(LONG)  # noqa: E731
        f = os.path.join(self.d.name, "a.rtf")
        Path(f).write_text("{\\rtf1\\ansi{\\fonttbl{\\f0 Arial;}}\n" + sec("Purpose") + draw + sec("Results") + sec("Outlook") + "}")
        got = {}
        for off in ("", "-drawlabel,-drawlabels,-drawhide"):
            os.environ["ATPARSER_HCONV"] = off
            with contextlib.redirect_stdout(io.StringIO()):
                convert(f, os.path.join(self.d.name, "r"))
            got[off] = [t for _, t in heads((Path(self.d.name) / "r" / "a.md").read_text(encoding="utf8"))]
        self.assertEqual(got[""], ["Purpose", "Results", "Outlook"])
        self.assertIn("Doors checked", got["-drawlabel,-drawlabels,-drawhide"])


class CopiesInABox(FileCase, unittest.TestCase):
    def test_copies(self):
        box = lambda *t: shape(*(p(x, "Heading%d" % n) for n, x in t))  # noqa: E731
        rest = "".join(p(t, "Heading3") + TEXT for t in ("Rooms", "Halls", "Keys"))
        one, two = (1, "What is a hall?"), [(2, "Guide for the office"), (1, "Unit 1")]
        md = self.md(box(one, *two, *two, *two) + rest)
        self.assertEqual([t for _, t in heads(md)], ["What is a hall?", "Guide for the office", "Unit 1", "Rooms", "Halls", "Keys"])
        self.assertEqual(self.md(box(one, *two, *two, *two) + rest, off="-boxcopies").count("Unit 1"), 3)
        once = [(1, "Unit 1"), (2, "Guide for the office"), (1, "Unit 2"), (2, "Guide for the office")]
        self.assertEqual(self.md(box(*once) + rest).count("Guide for the office"), 2)


class PartsOfASection(FileCase, unittest.TestCase):
    def test_two_parts(self):
        head = p("The black beach", bold=True, size=40, jc="center")
        sec = lambda t: p(t, bold=True, size=28) + TEXT  # noqa: E731
        got = heads(self.md(head + sec("Name") + sec("History") + h("Old times") + h("New times") + sec("Nature") + sec("Traffic")))
        self.assertEqual(got, [(1, "The black beach"), (2, "Name"), (2, "History"), (3, "Old times"), (3, "New times"), (2, "Nature"), (2, "Traffic")])
        self.assertEqual(len(heads(self.md(head + sec("Name") + h("What to bring") + sec("History") + sec("Nature") + h("Remarks") + sec("Traffic")))), 5)


class Series(FileCase, unittest.TestCase):
    def test_list_parent_needs_its_own_series(self):
        body = p("(1) the owner of the hall, Main Street 5, Newfield; and", ol=None) + p("(2) the user of the hall, Mill Road 9, Newfield.")
        num = "".join(p("%d. %s" % (n, t), bold=True) + "".join(p("%d.%d %s" % (n, i, LONG)) for i in (1, 2, 3)) for n, t in ((1, "ROOMS"), (2, "KEYS"), (3, "LOCKS")))
        b = p("AGREEMENT", bold=True, size=32) + p("Between:") + body + num
        self.assertEqual([t for _, t in heads(self.md(b))], ["AGREEMENT", "1. ROOMS", "2. KEYS", "3. LOCKS"])

    def sib(self, *rows, body=11.0):
        b = [{"t": "p", "text": t, "style": {"size": z, "bold": w}, **({"role": "heading", "level": n} if n else {})} for n, t, z, w in rows]
        L.siblings(b, body)
        return [(x["level"], x["text"]) for x in b if x.get("role") == "heading"]

    def test_annex_titles(self):
        text = (0, LONG, 11.0, False)
        got = self.sib((1, "RULES", 16.0, True), text, (0, "SCHEDULE 1", 11.0, True), (0, "The price of the hall", 11.0, True), text, (2, "SCHEDULE 2", 11.0, True), (3, "Keys", 11.0, True), text,
                       (0, "[SCHEDULE 3", 11.0, True), (0, "The plan", 11.0, False), text)
        self.assertEqual(got, [(1, "RULES"), (2, "SCHEDULE 1"), (3, "The price of the hall"), (2, "SCHEDULE 2"), (3, "Keys"), (2, "[SCHEDULE 3")])

    def test_label_in_brackets(self):
        text = (0, LONG, 11.0, False)
        got = self.sib((1, "SCHEDULE 1", 11.0, True), (2, "Keys", 11.0, True), text, (0, "[SCHEDULE 2]", 11.0, True), (0, "[insert name]", 11.0, True), text)
        self.assertEqual(got, [(1, "SCHEDULE 1"), (2, "Keys"), (1, "[SCHEDULE 2]")])

    def test_numbered_titles(self):
        text = (0, LONG, 11.0, False)
        got = self.sib((1, "1. Rooms", 14.0, True), text, (2, "1.1 Halls", 11.0, True), text, (0, "1.2 Kitchens", 11.0, True), text, (2, "2.1 Doors", 11.0, True), text, (0, "2.2 The hall is open to all users.", 11.0, True), text)
        self.assertEqual([t for _, t in got], ["1. Rooms", "1.1 Halls", "1.2 Kitchens", "2.1 Doors"])
        plain = self.sib((1, "1. Rooms", 11.0, False), text, (0, "2. Keys", 11.0, False), text, (0, "3. Doors", 11.0, False), text)
        self.assertEqual(plain, [(1, "1. Rooms")])
        few = self.sib((1, "1. Rooms", 11.0, True), text, (0, "2. Keys", 11.0, True), text, (0, "3. Doors", 11.0, True), text)
        self.assertEqual(few, [(1, "1. Rooms")])

    def test_gap_in_the_series(self):
        text = (0, LONG, 11.0, False)
        rows = lambda t, bold=True: ((2, "1 - Rooms", 12.0, bold), text, (2, "2 \u2013 Halls", 12.0, bold), text, (0, t, 12.0, bold), text, (2, "4 - Keys", 12.0, bold), text)  # noqa: E731
        self.assertEqual(self.sib(*rows("3- Doors: nothing to report."))[2], (2, "3- Doors: nothing to report."))
        self.assertEqual(len(self.sib(*rows("5. The doors are closed."))), 3)
        self.assertEqual(len(self.sib(*rows("3"))), 3)
        self.assertEqual(len(self.sib(*rows("3. The doors are closed.", False))), 3)
        self.assertEqual(len(self.sib(*rows("3- Doors.")[:5])), 2)

    def test_contents_lines(self):
        text = (0, LONG, 11.0, False)
        got = self.sib((1, "RULES", 16.0, True), (0, "Schedule 1 The price", 11.0, True), (0, "Schedule 2 The plan", 11.0, True), text, (2, "Schedule 1 The price", 11.0, True), text, (2, "Schedule 2 The plan", 11.0, True), text)
        self.assertEqual([t for _, t in got], ["RULES", "Schedule 1 The price", "Schedule 2 The plan"])


if __name__ == "__main__":
    unittest.main()
