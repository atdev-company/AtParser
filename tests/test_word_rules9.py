"""Rules for RTF and ODT files."""
import re
import time
import unittest

from atparser import declpeer, lookrank, tabstops, titleblock, titlekin
from atparser.convert import _odt_precmid
from atparser.formats.rtf import _FACE, _FACE_CODE
from atparser.structure import repeated_parts
from test_declared_formats import BODY, heads, odt, oh, op, rtf, run
from test_word_rules7 import TEXT, Base, para

LONG = BODY + " " + BODY


def rl(text="", bold=False, size=24, ul=False, it=False, al="", tx="", brk=False):
    code = "".join(r"\tx%d" % t if isinstance(t, int) else r"\tqc\tx%s" % t for t in tx)
    return r"\pard\plain%s%s%s\fs%d%s%s%s %s\par" % (r"\pagebb" if brk else "", al, code, size, r"\b" if bold else "", r"\ul" if ul else "", r"\i" if it else "", text.replace("\t", r"\tab ")) + "\n"


def rtf_md(*lines):
    return run(rtf(*lines), "rtf")


def rows(md):
    out = [[re.findall(r"<t[dh][^>]*>(.*?)</t[dh]>", r, re.S) for r in re.findall(r"<tr>(.*?)</tr>", t, re.S)] for t in re.findall(r"<table>(.*?)</table>", md, re.S)]
    for t in re.findall(r"(?:^\|.*\|[ \t]*(?:\n|$))+", md, re.M):
        out.append([[c.strip() for c in r.strip()[1:-1].split("|")] for r in t.splitlines() if not re.fullmatch(r"[|:\- ]+-[|:\- ]+", r.strip())])
    return out


class TabStops(unittest.TestCase):
    def line(self, *cells, gaps=None, stops=(), lead=0, size=9.0, face="helvetica"):
        return {"t": "p", "text": " ".join(cells), "cols": list(cells), "style": {"size": size},
                "tabs": {"gaps": gaps or [1] * (len(cells) - 1), "lead": lead, "stops": [(float(s), "l") for s in stops], "every": 36.0, "start": 0.0, "face": face}}

    def test_stated_stops(self):
        full = [self.line("Alpha", "12", "13", "14", stops=(100, 160, 220)), self.line("Beta", "5", "6", "7", stops=(100, 160, 220))]
        cols = tabstops.columns(full)
        self.assertEqual(cols, (100.0, 160.0, 220.0))
        self.assertEqual(tabstops.row(self.line("Gamma", "8", "9", stops=(100, 160)), cols), ["Gamma", "8", "9", ""])
        self.assertEqual(tabstops.row(self.line("Delta", "8", "9", stops=(160, 220)), cols), ["Delta", "", "8", "9"])
        self.assertIsNone(tabstops.row(self.line("Eps", "8", "9", stops=(130, 220)), cols))

    def test_regular_stops_depend_on_the_length_of_the_words(self):
        cols = tabstops.columns([self.line("November 2007", "6,127", "0", "6,127", gaps=[4, 1, 1])])
        self.assertEqual(cols, (180.0, 216.0, 252.0))
        self.assertEqual(tabstops.row(self.line("Village interim funding", "95", "95", gaps=[4, 1]), cols), ["Village interim funding", "", "95", "95"])

    def test_unsure_place(self):
        self.assertIsNone(tabstops.places(self.line("IBC/MPC", "135", "135", gaps=[4, 1], size=8.9, face="somewhat")))
        self.assertIsNone(tabstops.places({"t": "p", "text": "a b", "cols": ["a", "b"]}))

    def test_empty_first_cell(self):
        cols = tabstops.columns([self.line("Alpha", "12", "13", stops=(100, 160))])
        self.assertEqual(tabstops.row(self.line("2023", "2024", stops=(100, 160), lead=1), cols), ["", "2023", "2024"])


class TabbedTables(unittest.TestCase):
    TX = (3500, 5000, 6500, 8000)

    def test_rows_with_missing_cells(self):
        r = lambda t, tx=self.TX, **k: rl(t, tx=tx, **k)  # noqa: E731
        md = rtf_md(rl("Bulletin", True, 40), rl(), r("Name\tBase\tIn use\tPlaces\tPeople", bold=True), r("Alton\t120\t118\t130\t125"), r("Blyth House\t122\t0\t0", self.TX[:3]), r("Corby\t545\t498\t530\t491"),
                    r("Derby\t381\t381\t387\t368"), rl("Other places", True, 32), r("Ely Hall\t392\t392\t392\t378"), r("Total\t1,560\t1,389\t1,439\t**\t1,362", self.TX[:3] + (7000, 8000)), rl(LONG))
        self.assertEqual(rows(md), [[["Name", "Base", "In use", "Places", "People"], ["Alton", "120", "118", "130", "125"], ["Blyth House", "122", "0", "0", ""], ["Corby", "545", "498", "530", "491"],
                                     ["Derby", "381", "381", "387", "368"]], [["Ely Hall", "392", "392", "392", "378"], ["Total", "1,560", "1,389", "1,439 **", "1,362"]]])

    def test_names_of_the_columns(self):
        r = lambda t: rl(t, tx=(3500, 5000))  # noqa: E731
        md = rtf_md(rl(LONG), r("\t2023\t2024"), r("Rent\t120\t118"), r("Light\t45\t49"), r("Paper\t38\t38"), rl(LONG))
        self.assertEqual(rows(md), [[["", "2023", "2024"], ["Rent", "120", "118"], ["Light", "45", "49"], ["Paper", "38", "38"]]])

    def test_numbered_paragraphs(self):
        md = rtf_md(rl(LONG), rl("07.0203.\tElements. Maintenance has three elements:"), rl("a.\tNight allowance for a stay away from home."), rl("b.\tDay allowance for meals."), rl("5.\tMethod of payment."), rl(LONG))
        self.assertEqual(rows(md), [])

    def test_amount_is_no_title(self):
        md = rtf_md(rl("Fees of the harbour office", True, 40), rl(LONG), rl(), rl("Renewal of a boat berth\t\\'a3150", True), rl(), rl("Reductions for early mooring use", True), rl(LONG), rl("Other forms", True), rl(LONG))
        self.assertEqual([t for _, t in heads(md)], ["Fees of the harbour office", "Reductions for early mooring use", "Other forms"])


class TitleBlock(unittest.TestCase):
    def test_lines_of_one_title(self):
        md = rtf_md(rl("Harbour Office", size=28), rl(), rl("Report on the state of the", True, 40, al=r"\qc"), rl("eastern quays and bridges", True, 40, al=r"\qc"), rl(), rl("July 2012", True, 28, al=r"\qc"),
                    rl("Quays", True, 28, brk=True), rl(LONG), rl("Bridges", True, 28), rl(LONG))
        h = heads(md)
        self.assertIn((1, "Report on the state of the eastern quays and bridges"), h)
        self.assertNotIn("July 2012", [t for _, t in h])
        self.assertEqual([x for x in h if x[1] in ("Quays", "Bridges")], [(2, "Quays"), (2, "Bridges")])

    def test_lines_that_come_back(self):
        p = lambda t, size=16.0, gap=0: {"t": "p", "text": t, "gap": gap, "style": {"size": size, "bold": size > 11}, "pinfo": {}}  # noqa: E731
        front = [p("Rooms and halls"), p("keys and doors"), p(LONG, 11.0, 1)]
        self.assertEqual(titleblock.join(list(front), 11.0, False)[0]["text"], "Rooms and halls keys and doors")
        parts = front + [p("Rooms and halls", gap=1), p(LONG, 11.0), p("Keys and doors", gap=1), p(LONG, 11.0)]
        self.assertEqual(len(titleblock.join(list(parts), 11.0, False)), len(parts))

    def test_fields(self):
        bs = [{"t": "p", "text": t, "role": "heading", "level": 2} for t in ("Location: Bristol", "Location: Andover", "Location: Perth", "Part A: Rules", "Part A: Forms", "Part A: Plans", "Costs: a summary")]
        titleblock.fields(bs)
        self.assertEqual([b["role"] for b in bs], ["paragraph"] * 3 + ["heading"] * 4)


class FontTable(unittest.TestCase):
    def test_names(self):
        d = rb"{\rtf1{\fonttbl{\f0\froman\fcharset0\fprq2{\*\panose 02020603050405020304}Times New Roman;}" + b"\r\n" + rb"{\f3\fnil Arial Narrow;}}"
        self.assertEqual([(int(m.group(1)), _FACE_CODE.sub(b"", m.group(2)).strip()) for m in _FACE.finditer(d)], [(0, b"Times New Roman"), (3, b"Arial Narrow")])

    def test_groups_of_the_text_take_no_time(self):
        t = time.process_time()
        self.assertIsNone(_FACE.search(rb"{\f1" + rb"\insrsid42" * 24 + rb" words}"))
        self.assertLess(time.process_time() - t, 1)


class Looks(unittest.TestCase):
    def test_bold_underlined_italic(self):
        md = rtf_md(rl("Duties of the porter", True, 40), rl(), rl(LONG), *(x for a, b_, c in (("Morning", "Doors", "Keys"), ("Evening", "Lights", "Lamps"))
                                                                          for x in (rl(), rl(a, True), rl(LONG), rl(), rl(b_, ul=True), rl(LONG), rl(), rl(c, it=True), rl(LONG))))
        h = dict((t, n) for n, t in heads(md))
        self.assertEqual([h.get("Morning"), h.get("Evening"), h.get("Doors"), h.get("Lights")], [2, 2, 3, 3])

    def test_part_of_a_series_stands_over_all(self):
        head = lambda t, s=12.0, **k: {"text": t, "style": dict({"size": s, "bold": True}, **k)}  # noqa: E731
        one = [head("Tool 6: Counting visitors"), head("Aim"), head("Steps"), head("Costs")]
        self.assertEqual(lookrank.levels(one, 11.0, one), [1, 2, 2, 2])
        two = [head("Tool 6: Counting visitors"), head("Aim"), head("Tool 7: Counting cars"), head("Costs")]
        self.assertEqual(lookrank.levels(two, 11.0, two)[2], 1)

    def test_last_part_of_a_bold_passage(self):
        b = lambda t: rl(t, True)  # noqa: E731
        md = rtf_md(rl("Guide to the harbour", True, 40), rl(), rl(LONG), rl(), b("Harbour Office"), b("Quay Street 1"), b("Newholm"), rl(), b("Who may enter the quays"), rl(LONG), rl(), rl(LONG))
        h = [t for _, t in heads(md)]
        self.assertIn("Who may enter the quays", h)
        self.assertNotIn("Newholm", h)


class Declared(unittest.TestCase):
    ST = ('<style:style style:name="H1" style:family="paragraph" style:default-outline-level="1"><style:text-properties fo:font-weight="bold" fo:font-size="14pt"/></style:style>'
          '<style:style style:name="L1" style:family="paragraph"><style:text-properties fo:font-weight="bold" fo:font-size="14pt"/></style:style>')

    def test_look_of_the_numbered_titles(self):
        b = op(LONG)
        md = run(odt(op("8. Costs", "H1"), b, op("9. Security plan", "H1"), b, op("Monitoring", "L1"), b, op("10. Contacts", "H1"), b, op("11. Dates", "H1"), b, styles=self.ST), "odt")
        self.assertEqual(heads(md), [(1, "8. Costs"), (1, "9. Security plan"), (2, "Monitoring"), (1, "10. Contacts"), (1, "11. Dates")])

    def test_titles_that_every_part_repeats(self):
        norm = lambda t: t.lower()  # noqa: E731
        head = lambda t, lv: {"t": "p", "text": t, "level": lv, "style": {"size": 14.0, "bold": True}}  # noqa: E731
        hs = [head(t, lv) for part in ("Night allowance", "Day allowance", "Travel by car") for t, lv in ((part, 1), ("Aim", 2), ("Entitlement", 2), ("Claims", 2))]
        self.assertTrue({"aim", "entitlement", "claims"} <= {x.lower() for x in repeated_parts(hs, norm)})
        self.assertFalse(repeated_parts([head("Confidential", 2) for _ in range(6)], norm))


class TitleKin(unittest.TestCase):
    def line(self, text, size=12.0, bold=True, **k):
        return dict({"t": "p", "text": text, "style": {"size": size, "bold": bold}}, **k)

    def found(self, seq, *cands, body=11.0):
        cands = [b for b in seq if b.get("text") in cands]
        for b in cands:
            b["hinfo"] = {"src": "bold", "fam": None}
        have = {id(b) for b in cands}
        return [b["text"] for b in titlekin.add(cands, seq, body, False) if id(b) not in have]

    def test_long_title(self):
        far = "Schooling of children whose parents serve at stations abroad and of those who stay with relatives"
        text = lambda: self.line(LONG, 11.0, False)  # noqa: E731
        seq = [x for t in ("Travel", "Housing", far, "Meals") for x in (self.line(t, 16.0), text())]
        self.assertEqual(self.found(seq, "Travel", "Housing", "Meals"), [far])
        ko = "\uae30\uc628 " * 40
        seq = [x for t in ("Travel", "Housing", ko.strip(), "Meals") for x in (self.line(t, 16.0), text())]
        self.assertEqual(self.found(seq, "Travel", "Housing", "Meals"), [])
        seq = [x for t in ("Travel", "Housing", far, "Meals") for x in (self.line(t, 16.0), self.line(LONG, 16.0))]
        self.assertEqual(self.found(seq, "Travel", "Housing", "Meals"), [])

    def test_counted_series(self):
        text = lambda: self.line(LONG, 11.0, False)  # noqa: E731
        part = ["Part %s: filled in by %s" % x for x in (("1", "the tenant"), ("2", "the landlord"), ("3", "the council"))]
        self.assertEqual(self.found([x for t in part for x in (self.line(t), text())], part[0]), part[1:])
        self.assertEqual(self.found([x for t in ("SECTION I", "SECTION II", "SECTION III") for x in (self.line(t), text())], "SECTION III"), ["SECTION I", "SECTION II"])
        self.assertEqual(self.found([self.line(t) for t in part] + [text()], part[0]), [])
        self.assertEqual(self.found([x for t in (part[2], part[0], part[1]) for x in (self.line(t), text())], part[0]), [])
        tabs = ["Table %d: Costs of the year %d" % (n, 2000 + n) for n in (1, 2, 3)]
        self.assertEqual(self.found([x for t in tabs for x in (self.line(t), text())], tabs[0]), [])

    def test_counted_label(self):
        self.assertTrue(titlekin.count_label("Part C: Recommendations") and titlekin.count_label("Rhan A: Cyflwyniad"))
        self.assertFalse(titlekin.count_label("Date: 12 May") or titlekin.count_label("Name: Roe"))
        md = rtf_md(*(x for t in ("Part A: Introduction", "Part B: The case for change", "Part C: Recommendations") for x in (rl(), rl(t, True, 32), rl(LONG))))
        self.assertEqual([t for _, t in heads(md)], ["Part A: Introduction", "Part B: The case for change", "Part C: Recommendations"])

    def test_formula_is_no_title(self):
        self.assertFalse(declpeer.titleform("(X x Z) / Y"))
        self.assertTrue(declpeer.titleform("Schedule 9"))

    def test_title_over_two_pages(self):
        head = lambda t: self.line(t, role="heading", level=1, hinfo={"src": "bold"})  # noqa: E731
        hs = [head(t) for t in ("Section 6: Staff", "Section 7: Rooms", "Section 7: Rooms", "Section 8: Costs")]
        _odt_precmid(hs)
        self.assertEqual([b.get("role") == "heading" for b in hs], [True, True, False, True])

    def test_level_below_a_larger_title(self):
        head = lambda t, s, lv, **k: dict(self.line(t, s, level=lv, role="heading"), **k)  # noqa: E731
        hs = [head("Part A Model clauses", 16.0, 2, _authlv=2), head("SECTION I", 12.0, 5, _peer=True)] + [head("APPENDIX %d" % n, 12.0, 1, _authlv=1) for n in (1, 2, 3)]
        declpeer.levels(hs, 12.0)
        self.assertEqual(hs[1]["level"], 3)


class Hangul(Base):
    def test_two_kinds_of_angle_brackets(self):
        t = lambda s: para(s, 14, True)  # noqa: E731
        body = para("Spring check of all doors", 22, True, "center") + para(TEXT, 14) + t("< Doors that were checked >") + para(TEXT, 14) + t("\u3008Doors that were repaired\u3009") + para(TEXT, 14)
        h = [x for x in self.md(body).split("\n") if x.startswith("#")]
        self.assertEqual([x.split(" ")[0] for x in h if "Doors that" in x], ["##", "##"])

    def test_remark_behind_a_title(self):
        t = lambda s, z=15: para(s, z)  # noqa: E731
        body = para("\uacc4\ud68d \ubcf4\uace0", 22, True, "center") + t("\u25a1 \ucd94\uc9c4 \ubc30\uacbd") + t("\u3147 " + TEXT, 13) + t("\u25a1 \uc138\ubd80 \uc6b4\uc601(\uc548)  \u203b \uac04\uc0ac : \uad6d\uc7a5") + t("\u3147 " + TEXT, 13)
        h = [x for x in self.md(body).split("\n") if x.startswith("#")]
        self.assertEqual(len([x for x in h if "\u25a1" in x]), 2, h)

    def test_framed_line_in_a_list(self):
        body = para("Spring check of all doors", 22, True, "center") + para("- Two hundred doors were checked -", 14, False, "center") + para("- Work goes on in autumn -", 14, False, "center") + para(TEXT, 14)
        md = self.md(body)
        self.assertFalse([x for x in md.split("\n") if x.startswith("- ")], md[:300])


if __name__ == "__main__":
    unittest.main()
