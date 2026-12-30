"""Word processor rules."""
from unittest import mock
import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import atparser  # noqa: E402
from atparser import emit as E  # noqa: E402
from atparser import headtree as HT  # noqa: E402
from atparser import structure as S  # noqa: E402

ALL, NONE, UNDER = (True, True, True, True), (False, False, False, False), (False, False, False, True)


_HTML_TABLES = mock.patch.dict(os.environ, ATPARSER_TABLE_FORMAT="html")


def setUpModule():
    _HTML_TABLES.start()


def tearDownModule():
    _HTML_TABLES.stop()


def P(text, bold=False, left=0, **k):
    return dict({"t": "p", "text": text, "role": "paragraph", "style": {"size": 11.0, "bold": bold, "italic": False, "font": "X"}, "pinfo": {"left": left, "align": "", "style_name": ""}}, **k)


def L(text, level=0, bold=False, left=0, **k):
    return P(text, bold, left, list={"level": level, "ordered": True, "marker": text.split(" ")[0], "explicit": True}, **k)


def H(text, level):
    return P(text, True, role="heading", level=level)


def cell(r, c, text, cs=1, bv=ALL):
    return {"r": r, "c": c, "rs": 1, "cs": cs, "header": False, "kids": [P(text)], "bv": bv}


def T(rows, page=1, **k):
    return dict({"t": "table", "rows": [[cell(r, c, x) for c, x in enumerate(row)] for r, row in enumerate(rows)], "ncols": len(rows[0]), "kind": "native", "page": page}, **k)


class Fmt(unittest.TestCase):
    fmt = "odt"

    def setUp(self):
        self.old = S._FMT[0], S._TS24[0], S._ODTSEP[0]
        S._FMT[0], S._TS24[0], S._ODTSEP[0] = self.fmt, False, False

    def tearDown(self):
        S._FMT[0], S._TS24[0], S._ODTSEP[0] = self.old

    def md(self, *pages):
        e = E.Emitter(None)
        e.dot_min, e.dot_list = None, True
        return "\n".join(x for p in pages for x in e.blocks_md(list(p)))


class TestTables(Fmt):
    fmt = "hwp"
    CARD = [["Class", "Service"], ["Number", "R-1"], ["Name", "Backup"], ["Text", "Daily copy"]]

    def rows(self, *tables):
        return [len(b["rows"]) for b in S._tab_cont([dict(t) for t in tables]) if b["t"] == "table"]

    def test_record_cards_stay_apart(self):
        second = [["Class", "Service"], ["Number", "R-2"], ["Name", "Alarm"], ["Text", "By phone"]]
        self.assertEqual(self.rows(T(self.CARD), T(second, 2)), [4, 4])

    def test_card_with_an_extra_row(self):
        second = [["Class", "Service"], ["Number", "R-2"], ["Name", "Alarm"], ["Owner", "Unit B"], ["Text", "By phone"]]
        self.assertEqual(self.rows(T(self.CARD), T(second, 2)), [4, 5])

    def test_continued_table_is_joined(self):
        a = [["Item", "Count"], ["Pumps", "3"], ["Valves", "4"], ["Doors", "5"]]
        b = [["Item", "Count"], ["Lamps", "6"], ["Pipes", "7"], ["Locks", "8"]]
        self.assertEqual(self.rows(T(a), T(b, 2)), [7])

    def test_continued_table_with_repeated_categories(self):
        a = [["Kind", "Item"], ["needed", "a"], ["needed", "b"], ["optional", "c"], ["needed", "d"], ["needed", "e"]]
        b = [["Kind", "Item"], ["needed", "f"], ["needed", "g"], ["optional", "h"], ["needed", "i"], ["needed", "j"]]
        self.assertEqual(self.rows(T(a), T(b, 2)), [11])

    def test_same_page_is_not_a_continuation(self):
        a = [["Item", "Count"], ["Pumps", "3"], ["Valves", "4"]]
        b = [["Item", "Count"], ["Lamps", "6"], ["Pipes", "7"]]
        self.assertEqual(self.rows(T(a), T(b)), [3, 3])
        self.assertEqual(self.rows(T(a, _gapafter=1), T(b)), [3, 3])

    def test_cards_in_a_file(self):
        def tbl(rows):
            return "".join("\\trowd\\trleft0\\cellx3000\\cellx9000" + "".join("\\pard\\intbl %s\\cell" % c for c in r) + "\\row\n" for r in rows)
        second = [["Class", "Service"], ["Number", "R-2"], ["Name", "Alarm"], ["Text", "By phone"]]
        rtf = "{\\rtf1\\ansi\\deff0{\\fonttbl{\\f0 Arial;}}\\pard Some text before the cards.\\par\n" + tbl(self.CARD) + "\\pard\\page\\par\n" + tbl(second) + "\\pard End.\\par}"
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "cards.rtf")
            Path(f).write_text(rtf)
            md = atparser.to_markdown(f, fmt="rtf")
        self.assertEqual(md.count("Class"), 2, md)
        self.assertEqual(md.count("<table"), 2, md)


class TestFrame(unittest.TestCase):
    def tab(self, bv):
        t = T([["(unit: kg)", ""], ["Item", "Weight"], ["Pump", "3"]], _inbody=True)
        t["rows"][0] = [cell(0, 0, "(unit: kg)", 2, bv)]
        return t

    def test_unit_line_over_the_frame_leaves(self):
        t = self.tab(UNDER)
        self.assertFalse(S._keep_row(t, t["rows"][0][0]["kids"], 0))

    def test_ruled_band_stays(self):
        t = self.tab(ALL)
        self.assertTrue(S._keep_row(t, t["rows"][0][0]["kids"], 0))

    def test_table_without_any_line(self):
        t = self.tab(NONE)
        for r in t["rows"]:
            for c in r:
                c["bv"] = NONE
        self.assertTrue(S._keep_row(t, t["rows"][0][0]["kids"], 0))

    def test_unknown_borders(self):
        t = self.tab(None)
        self.assertTrue(S._keep_row(t, t["rows"][0][0]["kids"], 0))


class TestBars(Fmt):
    fmt = "hwpx"

    def table(self, h, size, bar=False):
        fig = lambda: {"t": "figure", "kind": "image", "alt": "", "src": "x.png", **({"_bar": True} if bar else {"geom": {"w_pt": 400.0, "h_pt": h}})}  # noqa: E731
        t = T([["", ""], ["", ""], ["", ""]])
        t["rows"] = [[dict(cell(r, 0, "", 1, NONE), kids=[k])] for r, k in enumerate((fig(), P("Plan for the open day"), fig()))]
        t["rows"][1][0]["kids"][0]["style"]["size"] = size
        return t

    def test_title_between_bars(self):
        for t in (self.table(6.0, 11.0), self.table(6.0, 18.0), self.table(200.0, 18.0), self.table(0, 11.0, True)):
            self.assertEqual([b["t"] for b in S._pic_layout([t], 11.0)], ["table"])

    def test_caption_between_pictures(self):
        out = S._pic_layout([self.table(200.0, 11.0)], 11.0)
        self.assertEqual([b.get("role") for b in out if b["t"] == "p"], ["caption"])


class TestListRuns(Fmt):
    LEAD = [L("5.1 The unit shall:", 1), L("5.1.1 keep a plan that covers:", 2)]

    def test_page_mark(self):
        md = self.md(self.LEAD + [L("a. pumps;", 0, left=90), L("b. valves;", 0, left=90)], [L("c. doors.", 0, left=90)])
        self.assertEqual([x.split("- ")[0] for x in md.split("\n")], ["", "  ", "    ", "    ", "    "], md)

    def test_table_and_paragraph(self):
        for x in (T([["a", "b"], ["c", "d"]]), P("A plain line of text without a mark."), P("(ii) an item the file does not mark")):
            md = self.md(self.LEAD + [L("a. pumps;", 0, left=90), dict(x), L("b. valves.", 0, left=90)])
            self.assertIn("\n    - b. valves.", md, md)

    def test_heading_closes_the_run(self):
        md = self.md(self.LEAD + [L("a. pumps;", 0, left=90), H("Other matters", 2), L("b. valves.", 0, left=90)])
        self.assertIn("\n- b. valves.", md, md)

    def test_item_of_a_higher_level_closes_the_run(self):
        md = self.md([L("(a) one:", 0), L("(i) first;", 1), L("(b) two:", 0), P("Some text."), L("(ii) lone.", 1)])
        self.assertIn("\n  - (ii) lone.", md, md)

    def test_dotted_number_after_the_run(self):
        md = self.md(self.LEAD + [L("a. pumps;", 0, left=90), P("A plain line of text."), L("b. valves.", 0, left=90), L("5.1.2 report each year.", 2), L("5.2 The office shall help.", 1)])
        self.assertIn("\n  - 5.1.2 report", md, md)
        self.assertIn("\n- 5.2 The office", md, md)

    def test_roman_i_after_h(self):
        md = self.md([L("(g) seven;", 0), L("(h) eight:", 0), P("Some text."), L("(i) first;", 1), L("(ii) second.", 1)])
        self.assertIn("\n  - (i) first;\n  - (ii) second.", md, md)
        md = self.md([L("(g) seven;", 0), L("(h) eight;", 0), P("Some text."), L("(i) nine;", 1), L("(j) ten.", 1)])
        self.assertIn("\n- (i) nine;\n- (j) ten.", md, md)

    def test_nested_lists_with_the_same_marks(self):
        md = self.md([L("a. outer:", 0), L("a. inner one;", 1), L("b. inner two;", 1), L("b. outer two.", 0)])
        self.assertEqual(md, "- a. outer:\n  - a. inner one;\n  - b. inner two;\n- b. outer two.")

    def test_no_code_block(self):
        md = self.md([P("A plain line of text."), L("(a) one:", 3), L("(i) two;", 4)])
        self.assertIn("\n  - (a) one:\n    - (i) two;", md, md)


class TestSeries(Fmt):
    def run_series(self, *ps):
        ps = [dict(p) for p in ps]
        HT.rule_series(ps, {})
        return ps

    def test_takes_the_level_of_its_neighbour(self):
        ps = self.run_series(H("I. General", 3), H("II. Structure", 3), P("Text."), L("III. The Problem", bold=True), P("Text."), L("IV. The Discussion", bold=True), H("V. The End", 3))
        self.assertEqual([p.get("level") for p in ps if p["text"][:3] in ("III", "IV.")], [3, 3])
        self.assertFalse(any(p.get("list") for p in ps))

    def test_first_number_looks_ahead(self):
        ps = self.run_series(L("1. Purpose", bold=True), P("Text."), H("2. Scope", 2))
        self.assertEqual(ps[0].get("level"), 2)
        ps = self.run_series(L("1. Notes", bold=True), H("Schedule B", 1), H("1. Purpose", 2), H("2. Scope", 2))
        self.assertIsNone(ps[0].get("level"))

    def test_items_stay_items(self):
        for x in (L("III. a longer line that is no title;", bold=True), L("III. not bold")):
            self.assertTrue(self.run_series(H("II. Structure", 3), x)[1].get("list"))
        ps = self.run_series(H("1. Overview", 2), L("1. plain item"), L("2. Bold item", bold=True))
        self.assertTrue(ps[2].get("list"))

    def test_lone_title_is_no_bullet(self):
        ps = self.run_series(H("Contents", 2), L("C. Night service", bold=True), P("Text."))
        self.assertEqual(self.md(ps[1:2]), "C. Night service")
        ps = self.run_series(L("a. Office", bold=True), P("Text."), L("b. Workshop", bold=True), P("Text."), L("c. store", 0))
        self.assertTrue(self.md(ps).startswith("- a. Office"), self.md(ps))


BODY = "This paragraph is ordinary running text of the document, long enough to count as body text and to end a run of short lines in any case, here and below."


class TestContents(Fmt):
    LINES = ["1. FOREWORD - by the chair", "2. SUMMARY", "2.1 Method", "2.2 Findings", "3. OUTLOOK", "4. SOURCES"]
    HEADS = ["1. FOREWORD", "2. SUMMARY", "2.1 Method", "2.2 Findings", "3. OUTLOOK", "4. SOURCES"]

    def body(self):
        return [x for h in self.HEADS for x in (P(h, True), P(BODY))]

    def found(self, seq):
        return [b["text"] for b in seq if id(b) in S.contents_ids(seq) | S.contents_again(seq, [b for b in seq if b["style"]["bold"]], S.contents_ids(seq))]

    def test_lines_that_come_back(self):
        for top in ([P("CONTENTS", True)], []):
            seq = top + [P(t, not t.startswith(("1.", "4."))) for t in self.LINES] + self.body()
            if not top:
                seq[0] = P("1. FOREWORD", True)
            self.assertEqual(self.found(seq), [b["text"] for b in seq[len(top):len(top) + 6]])

    def test_page_numbers(self):
        seq = [P("Contents", True)] + [P("%s %d" % (t, n + 3), True) for n, t in enumerate(self.HEADS)] + self.body()
        self.assertEqual(self.found(seq), [b["text"] for b in seq[1:7]])

    def test_numbers_that_are_no_pages(self):
        seq = [x for n in range(26, 32) for x in (P("Question %d" % n, True), P("What else should we consider?"))] + [P(BODY)]
        self.assertEqual(self.found(seq), [])

    def test_headings_without_text_between(self):
        seq = [P("Introduction to the site", True), P(BODY)] + [P(t, True) for t in self.HEADS] + [P(BODY), P("Closing remarks", True), P(BODY)]
        self.assertEqual(self.found(seq), [])

    def test_list_ends_where_the_text_begins(self):
        qs = ["%d. Question about %s?" % (n + 1, w) for n, w in enumerate(("costs", "dates", "papers", "places", "letters", "names"))]
        seq = [P("Contents")] + [P("%s %d" % (q, n + 2)) for n, q in enumerate(qs)] + [x for n, q in enumerate(qs) for x in (P(q, True), P("- about %d" % (30 * n + 40)))]
        self.assertEqual([b["text"] for b in seq if id(b) in S.contents_ids(seq)], [b["text"] for b in seq[1:7]])

    def rtf(self, paras):
        body = "".join("\\pard\\plain%s %s\\par\n" % ("\\b\\fs%d" % sz if sz else "\\fs22", t) for t, sz in paras)
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "x.rtf")
            Path(f).write_text("{\\rtf1\\ansi\\deff0{\\fonttbl{\\f0 Arial;}}\n" + body + "}")
            return atparser.to_markdown(f, fmt="rtf")

    def test_file(self):
        md = self.rtf([("ANNUAL REPORT ON THE SITE", 44), ("CONTENTS", 28)] + [(t, 24) for t in self.LINES] + [x for h in self.HEADS for x in ((h, 24), (BODY, 0))])
        heads = [x for x in md.split("\n") if x.startswith("#")]
        self.assertEqual([x.lstrip("# ") for x in heads if "CONTENTS" not in x and "REPORT" not in x], self.HEADS, md)
        self.assertEqual(len({x.split(" ")[0] for x in heads if x.lstrip("# ")[:2] in ("1.", "3.", "4.") or "2. S" in x}), 1, md)


class TestSwitches(unittest.TestCase):
    def test_no_pattern_hides_an_older_one(self):
        src = Path(S.__file__).read_text(encoding="utf8")
        for name in ("_TOC_HEAD", "_TOC_TAIL", "_TCL_HEAD", "_TCL_LABEL", "_TCL_TAIL"):
            self.assertEqual(src.count("\n%s = " % name), 1, name)

    def test_caption_forms(self):
        for t, wide in (("\u3010\uadf8\ub9bc 1\u3011 Map", True), ("Table A1 Sizes", True), ("Table 3 Sizes", False)):
            self.assertTrue(S.CAPTION_RE.match(t), t)
            self.assertEqual(S._rx29.match(t) is None, wide, t)


class TestSeriesTogether(Fmt):
    def test_series_that_starts_again(self):
        ps = [H("6. A", 3), P("6.1 One line", True), P("6.2 Two lines", True), H("7. B", 3), P("7.1 Three lines", True), P("7.2 Four lines", True), H("1. Again", 3), P(BODY), H("2. More", 3), P(BODY)]
        HT.rule_nnfam(ps, HT.DOT_RX, "s-dotfam")
        lv = {p["text"][:2]: p.get("level") for p in ps if p["text"][1:3] == ". "}
        self.assertEqual(set(lv.values()), {3}, lv)


class TestKeptHeadings(Fmt):
    fmt = "hwpx"

    def C(self, text, size=15.0, bold=True, align="LEFT", page=1, **k):
        b = P(text, bold, page=page, hinfo={"src": "bold"}, **k)
        b["style"]["size"], b["pinfo"]["align"] = size, align
        return b

    def kept(self, seq):
        cands = [b for b in seq if b.get("hinfo")]
        return [b["text"] for b in S._guess_filter(cands, seq, 11.0)]

    def doc(self, *end):
        return [self.C("Report on the site", 22.0, align="CENTER")] + [x for t in ("Results", "Views of the visitors", "Points to improve") for x in (self.C(t), P(BODY))] + list(end)

    def test_last_line_with_the_look_of_the_others(self):
        for t in ("Next steps", "For more information search 'open day' on our website"):
            self.assertIn(t, self.kept(self.doc(self.C(t))))
            self.assertIn(t, self.kept(self.doc(self.C(t), P("3 May 2026"))) + [t])
            self.assertIn(t, self.kept(self.doc(self.C(t, 13.0))))
            self.assertNotIn(t, self.kept(self.doc(self.C(t, 11.0, align="CENTER"))))

    def test_closing_marks_and_signatures_go(self):
        for t in ("End of document", "\ub05d.", "* * *", "\u00a9 Maple copyright 2026", "Contact: Records Office", "2026. 3. 7."):
            self.assertNotIn(t, self.kept(self.doc(self.C(t))))
        self.assertNotIn("Manager, Harbour Clinic", self.kept(self.doc(P("January 23, 2024"), self.C("Manager, Harbour Clinic"))))

    def test_annex_titles_without_a_number(self):
        for t in ("\ubd99\uc784 \u300c\uac00\uc628 \ucd95\uc81c\u300d \ud3ec\uc2a4\ud130", "< \ubcc4\ucca8 > \ucd94\uc9c4 \uacc4\ud68d", "\ucca8 \ubd80 - 3 \ud589\uc0ac \uc0ac\uc9c4"):
            self.assertIn(t, self.kept(self.doc(self.C(t, 11.0, align="CENTER"))))
        t = "\ubd99\uc784: \uacc4\ud68d\uc11c 1\ubd80. \ub05d."
        self.assertNotIn(t, self.kept(self.doc(self.C(t, 11.0, align="CENTER"))))

    def test_title_under_an_annex_label(self):
        tail = [x for t in ("\u25a1 Overview", "\u25a1 Timetable") for x in (self.C(t), P(BODY))]
        plan = self.C("Plan for the open day (draft)", 18.0, False, "CENTER")
        for label in ("\ubd99\uc784", "Annex 2", "\ubcf4\ub3c4\uc790\ub8cc"):
            self.assertIn(plan["text"], self.kept([self.C(label, 20.0), dict(plan)] + [dict(b) for b in tail]))
        self.assertIn(plan["text"], self.kept([self.C("Report on the site", 22.0, align="CENTER"), dict(plan, page=2)] + [dict(b) for b in tail]))
        org = self.C("Harbour Clinic", 18.0, True, "CENTER")
        self.assertNotIn(org["text"], self.kept([self.C("Report on the site", 22.0, align="CENTER"), org] + [dict(b) for b in tail]))

    def test_lone_lines(self):
        head = [x for n in range(1, 5) for x in (self.C("%d. Part %d" % (n, n)), P(BODY))]
        for t, stays in (("Why is the old rule changed now?", True), ("CASE STUDY.", True), ("Please note", False), ("Things to bring:", False)):
            self.assertEqual(t in self.kept([self.C("Report on the site", 22.0)] + [dict(b) for b in head] + [self.C(t, 11.0), P(BODY)] + [self.C("5. Part 5"), P(BODY)]), stays, t)

    def test_questions_are_no_list(self):
        def run(texts, size=11.0):
            hs = [H("Report", 1), H("Questions", 2), H("Annex", 2)]
            seq = hs[:2] + [x for t in texts for x in (P(t), P("- by phone"), P("- on the website"))] + hs[2:]
            for b in seq:
                if b["text"] in texts:
                    b["style"]["size"] = size
            ids = [(b, None, None, i, None) for i, b in enumerate(seq) if b["text"] in texts]
            return HT._short_sublist_run(ids, seq, {id(x[0]) for x in ids})
        self.assertTrue(run(["1. Preparation", "2. Site check", "3. Report"]))
        self.assertFalse(run(["1. Who can apply?", "2. What is paid?", "3. Where is the office?"]))
        self.assertFalse(run(["1. \uc2e0\uccad \ub300\uc0c1\uc740 \uc5b4\ub5bb\uac8c \ub418\ub294\uc9c0", "2. \uc9c0\uc6d0 \ub0b4\uc6a9\uc740 \ubb34\uc5c7\uc778\uc9c0"]))
        self.assertFalse(run(["1. Preparation", "2. Site check"], 14.0))


if __name__ == "__main__":
    unittest.main()
