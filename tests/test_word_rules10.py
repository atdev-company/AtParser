"""Page breaks, contents lists and word rules."""
import re
import unittest

from atparser import declpeer, lookrank, titlekin
from atparser.structure import CAPTION_RE, _REMARK_LINE, _TCL_HEAD, box_ends, contents_styled, drawing_ids, toc_table_lines
from test_declared_formats import BODY, heads, odt, oh, op, rp
from test_word_rules9 import LONG, rl, rows, rtf_md


def p(text, **k):
    return dict({"t": "p", "text": text, "style": {}}, **k)


def box(*texts):
    return {"t": "box", "kids": [p(t) for t in texts]}


class PageCut(unittest.TestCase):
    def test_titles_before_and_behind_the_break(self):
        md = rtf_md(rl("Guide to the harbour", True, 40), rl(LONG), r"\pard\plain\fs32\b Annex A: The quays\page Foreword\par" + "\n", rl(LONG))
        self.assertNotIn("quaysForeword", md)
        self.assertRegex(md, r"(?m)^(#+ )?Annex A: The quays$")
        self.assertRegex(md, r"(?m)^(#+ )?Foreword$")

    def test_column_break(self):
        md = rtf_md(rl("The north quay opens at six.", size=24), r"\pard\plain\fs24 Ships report to the office.\column Boats do not.\par" + "\n", rl(LONG))
        self.assertIn("Ships report to the office.\n", md)
        self.assertRegex(md, r"(?m)^Boats do not\.")

    def test_sentence_that_goes_on(self):
        md = rtf_md(rl(LONG), r"\pard\plain\fs24 The harbour office keeps a list of all ships and\page of the boats that stay for the night.\par" + "\n", rl(LONG))
        self.assertIn("all ships and of the boats", md)

    def test_break_at_the_end_or_the_beginning(self):
        md = rtf_md(rl(LONG), r"\pard\plain\fs24 The first page ends here.\page\par" + "\n", r"\pard\plain\fs24\page The second one begins.\par" + "\n", rl(LONG))
        self.assertRegex(md, r"(?m)^The first page ends here\.$")
        self.assertRegex(md, r"(?m)^The second one begins\.$")

    def test_inside_a_table(self):
        cell = r"\trowd\cellx3000\cellx6000\pard\intbl %s\cell %s\cell\row" + "\n"
        md = rtf_md(rl(LONG), cell % ("Quay", "Berths"), cell % (r"North\page side", "12"), cell % ("South", "9"), rl(LONG))
        self.assertEqual([len(r) for r in rows(md)[0]], [2, 2, 2])


class SmartTags(unittest.TestCase):
    def test_names_of_smart_tags_are_no_text(self):
        tag = r"{\*\xmlopen\xmlns1{\factoidname place}}{\*\xmlopen\xmlns1{\factoidname City}}%s{\*\xmlclose}{\*\xmlclose}"
        md = rtf_md(rl(LONG), r"\pard\plain\fs24 The office is in " + tag % "Leeds" + r".{\footnote\pard\plain\fs20 See the rules of " + tag % "Dover" + r" and Hull.}\par" + "\n",
                    r"\pard\plain\fs24 {\field{\*\fldinst HYPERLINK \\l quay}{\fldrslt " + tag % "London" + r" quay}}\par" + "\n", r"\pard {\shp{\*\shpinst{\shptxt\pard\plain\fs24 Boats to " + tag % "Calais" + r" leave at noon.\par}}}\par" + "\n", rl(LONG))
        self.assertNotRegex(md, r"place|City")
        for t in ("The office is in Leeds.", "See the rules of Dover and Hull.", "London quay", "Boats to Calais leave at noon."):
            self.assertIn(t, md)


class LetteredBelowPlain(unittest.TestCase):
    def test_level(self):
        head = lambda t: {"text": t, "style": {"size": 12.0, "bold": True}}  # noqa: E731
        hs = [head(t) for t in ("Harbour rules", "(a) Scope", "(b) Persons", "Night work", "(a) Lights", "(b) Noise")]
        lv = lookrank.levels(hs, 12.0, hs)
        self.assertEqual(lv[1], lv[0] + 1)
        self.assertEqual([lv[3], lv[4], lv[5]], [lv[0], lv[1], lv[1]])


class Contents(unittest.TestCase):
    def tabbed(self, *rs, kind="tabs"):
        return {"t": "table", "kind": kind, "ncols": len(rs[0]), "rows": [[{"r": r, "c": c, "kids": [p(x)] if x else []} for c, x in enumerate(row)] for r, row in enumerate(rs)]}

    def test_tabbed_contents_list(self):
        ok = self.tabbed(("", "Foreword", "ii"), ("Case 1", "The old lighthouse", "5"), ("", "and its keeper", ""), ("Case 2", "The signal mast", "12"), ("Case 3", "The ferry", "15"), ("Case 4", "The landing stage of the", ""))
        self.assertEqual([b["text"] for b in toc_table_lines(ok)],
                         ["Foreword ii", "Case 1 The old lighthouse 5", "and its keeper", "Case 2 The signal mast 12", "Case 3 The ferry 15", "Case 4 The landing stage of the"])
        self.assertTrue(all(b["toc_line"] for b in toc_table_lines(ok)))

    def test_other_tabbed_tables_stay(self):
        self.assertIsNone(toc_table_lines(self.tabbed(("1", "Rope", "12"), ("2", "Anchor", "3"), ("3", "Lamp", "20"), ("4", "Chain", "7"))))
        self.assertIsNone(toc_table_lines(self.tabbed(("Berth", "Ship", "Length"), ("1", "Anna", "12"), ("2", "Berta", "14"), ("3", "Clara", "18"))))

    def test_styled_lines_are_no_table(self):
        st = "".join('<style:style style:name="%s" style:family="paragraph"/>' % s for s in ("Contents_20_1", "Contents_20_2"))
        line = lambda a, n, s: '<text:p text:style-name="%s">%s<text:tab/>%s</text:p>' % (s, a, n)  # noqa: E731
        names = ["Opening hours", "Mooring", "Fees", "Safety on the quays"]
        md = run_odt(oh("Harbour rules", 1), op(BODY), op("Contents", "Strong"), *[line(t, i + 2, "Contents_20_%d" % (1 + i % 2)) for i, t in enumerate(names)],
                     *[x for t in names for x in (oh(t, 2), op(BODY))], styles=st)
        self.assertEqual(rows(md), [])
        self.assertEqual([t for _, t in heads(md)], ["Harbour rules", "Contents"] + names)

    def test_ordinary_text_in_a_contents_style(self):
        line = lambda t: p(t, pinfo={"style_name": "TOC 3"})  # noqa: E731
        self.assertEqual(len(contents_styled([line("Opening hours 2"), line("Mooring 3"), line("Annex"), line("Fees 7")])), 4)
        self.assertFalse(contents_styled([line("How long will the needs last"), line(LONG), line(LONG)]))

    def test_names_of_lists(self):
        for t in ("CONTENTS", "List of Tables and Figures", "Tables, Figures and Charts", "List of annexes", "\ubaa9\ucc28"):
            self.assertTrue(_TCL_HEAD.match(t), t)
        for t in ("Tables and chairs", "Figures for 2010", "Content of the course"):
            self.assertFalse(_TCL_HEAD.match(t), t)

    def test_contents_lines_are_no_list(self):
        names = ["1 Opening hours", "1.1 Winter", "2 Mooring", "3 Fees", "3.1 Boats"]
        md = rtf_md(rp("Harbour rules", 1), rl(LONG), rl("CONTENTS", True, al=r"\qc"), *[rl("%s\t%d" % (t.replace(" ", "\t", 1), i + 2)) for i, t in enumerate(names)],
                    *[x for t in names for x in (rp(t, 3 if "." not in t else 5), rl(LONG))])
        self.assertNotRegex(md, r"(?m)^- \d")
        self.assertIn("CONTENTS", [t for _, t in heads(md)])


def run_odt(*items, styles=""):
    from test_declared_formats import run
    return run(odt(*items, styles=styles), "odt")


class Drawings(unittest.TestCase):
    def test_chart_in_the_text(self):
        chart = [box("Visitors by month"), box("37"), box("May"), box("41"), box("June")]
        bl = [p("Report", _authlv=1), p(LONG), *chart, p(LONG)]
        self.assertEqual(drawing_ids(bl), {id(k) for b in chart for k in b["kids"]})
        self.assertEqual(box_ends(bl), {id(b["kids"][-1]) for b in chart})

    def test_no_drawings(self):
        self.assertFalse(drawing_ids([box("Harbour rules"), box("Port of Newholm"), p(LONG)]))
        self.assertFalse(drawing_ids([p(LONG, role="header"), box("Harbour rules"), box("Port of Newholm"), p(LONG)]))
        self.assertFalse(drawing_ids([p(LONG), box("Note"), p(LONG), box("Remark"), p(LONG)]))
        self.assertFalse(drawing_ids([p(LONG), box("Opening hours", LONG), box("Fees", LONG), p(LONG), p(LONG), p(LONG)]))
        self.assertFalse(drawing_ids([p(LONG), box(LONG), box("Fees"), box("3"), box(LONG, LONG)]))

    def test_cover_ends_at_the_second_declared_title(self):
        bl = [p("Report", _authlv=1), p("Aim", _authlv=2), p("See below."), box("Annex 1 Plan"), box("Annex 2 List"), p("End.")]
        self.assertEqual(len(drawing_ids(bl)), 2)
        self.assertFalse(drawing_ids(bl[:1] + bl[2:]))

    def test_shapes_of_an_rtf_file(self):
        shape = lambda t, bold=False, size=30: r"{\shp{\*\shpinst{\shptxt \pard\plain\fs%d%s %s\par}}}" % (size, r"\b" if bold else "", t) + "\n"  # noqa: E731
        md = rtf_md(rp("Harbour report", 1), rl(LONG), rp("Visitors", 3), rl(LONG), r"\pard " + shape("Visitors by month", True) + shape("37", True, 24) + shape("May", size=22) + shape("41", True, 24) + r"\par" + "\n",
                    rl(LONG), rp("Fees", 3), rl(LONG))
        self.assertEqual([t for _, t in heads(md)], ["Harbour report", "Visitors", "Fees"])
        self.assertIn("Visitors by month", md)


class RestOfALook(unittest.TestCase):
    PORTS = ["ALTONA", "BREST", "CORK", "DOVER", "ESBJERG", "FALMOUTH", "GENOA"]

    def fired(self, lines, found, **k):
        seq = [x for t in lines for x in (t if isinstance(t, tuple) else (t,)) for x in ([dict(x)] if isinstance(x, dict) else [p(x, style={"size": 10.0, "bold": True})] if x != LONG else [p(LONG, style={"size": 10.0})])]
        cands = [b for b in seq if b["text"] in found]
        return [b["text"] for b in titlekin.add(cands, seq, 10.0, False, False, False, True, **k) if b["text"] not in found]

    def test_missed_ones(self):
        lines = [x for t in self.PORTS + ["HULL"] for x in (t, "Port Office", LONG)]
        self.assertEqual(self.fired(lines, self.PORTS), ["HULL"])
        self.assertEqual(self.fired(lines, self.PORTS[:4]), [])

    def test_lines_that_are_none(self):
        ok = [x for t in self.PORTS for x in (t, LONG)]
        for more in (["Table 3 HULL", LONG], ["(EACH A PORT)", LONG], ["[NOTE: HULL IS CLOSED", LONG], ["HULL,", LONG], ["HULL", "KIEL", LONG], ["HULL 12", LONG], ["OFFICE: HULL", LONG], ["HULL"]):
            self.assertEqual(self.fired(ok + more, self.PORTS), [], more)
        self.assertEqual(self.fired(["HULL", LONG] + ok, self.PORTS), [])
        self.assertEqual(self.fired(ok + [p("HULL", style={"size": 10.0, "bold": True}, cols=["HULL", "KIEL"]), LONG], self.PORTS), [])

    def test_refused_before(self):
        seq = [p(t, style={"size": 10.0, "bold": t != LONG}) for x in self.PORTS + ["HULL"] for t in (x, LONG)]
        cands = [b for b in seq if b["text"] in self.PORTS]
        self.assertEqual(len(titlekin.add(cands, seq, 10.0, False, False, False, True, {id(seq[-2])})), len(cands))

    def test_questions(self):
        qs = ["Q: Who may enter the quays%s?" % x for x in ("", " at night", " by car", " in winter", " with a dog", " on foot")]
        self.assertEqual(self.fired([x for t in qs + ["Q: When does the office open?"] for x in (t, LONG)], qs), ["Q: When does the office open?"])


class DeclaredTitles(unittest.TestCase):
    def test_numbered_title_in_the_look_of_the_text(self):
        ps = lambda n, w: '<style:style style:name="%s" style:family="paragraph"><style:text-properties fo:font-weight="%s"/></style:style>' % (n, w)  # noqa: E731
        h = lambda t, lv, s: '<text:h text:style-name="%s" text:outline-level="%d">%s</text:h>' % (s, lv, t)  # noqa: E731
        body = [x for n, (t, s) in enumerate((("Mooring", "A"), ("Safety", "B"), ("Fees", "B"), ("Lights", "A"), ("Pilots", "B")), 1) for x in (h("%d %s" % (n, t), 1, s), h("%d.1 The master of a ship pays the fee before the ship leaves the quay." % n, 2, "B"), op(BODY))]
        md = run_odt(*body, styles=ps("A", "bold") + ps("B", "normal"))
        self.assertEqual([t for _, t in heads(md)], ["1 Mooring", "2 Safety", "3 Fees", "4 Lights", "5 Pilots"])

    def test_groups(self):
        b = lambda t, lv=1: p(t, outline=lv)  # noqa: E731
        ti = [b("1 Location"), p("text"), b("2 Staff"), p("text"), b("3 Email"), p("text")]
        cued = lambda x: bool(x["style"].get("bold"))  # noqa: E731
        find = lambda bl: [x["text"] for x in bl if id(x) in declpeer.numbered_titles([y for y in bl if y.get("outline")], bl, cued)]  # noqa: E731
        self.assertEqual(find(ti), ["1 Location", "2 Staff", "3 Email"])
        li = [b("1 Location"), b("2 Staff"), b("3 Email"), p("text")]
        self.assertEqual(find(li), ["3 Email"])
        cl = [b("3.1 The company shall not sell the quay."), p("text"), b("3.2 The company may let it."), p("text"), b("3.3 Costs"), p("text")]
        self.assertFalse(find(cl))
        mix = [x for n in range(1, 13) for x in (p("4.%d Rule" % n, outline=2, style={"bold": True}), p("text"))] + [x for t in ("5.1 The office must", "5.2 The master pays the fee.", "5.3 The port may close the quay.") for x in (b(t, 2), p("text"))]
        self.assertFalse(find(mix))
        mix = [x for t in ("5.1 The office must", "5.2 The master shall provide", "5.3 The port agrees to") for x in (b(t, 2), p("text"))] + [p("5.%d The port may close the quay." % n, _authlv=2) for n in range(4, 8)]
        self.assertFalse(find(mix))

    def test_plain_title_above_the_text(self):
        cued = lambda x: bool(x["style"].get("bold"))  # noqa: E731
        find = lambda *bl: [x["text"] for x in bl if id(x) in declpeer.standing_titles([y for y in bl if y.get("outline")], list(bl), cued)]  # noqa: E731
        b = lambda t, lv=2: p(t, outline=lv)  # noqa: E731
        self.assertEqual(find(b("Eligibility"), p(LONG)), ["Eligibility"])
        self.assertEqual(find(b("Ships", 1), b("Fees and charges"), p(LONG)), ["Ships", "Fees and charges"])
        self.assertEqual(find(b("Fees", 1), b(LONG)), ["Fees"])
        self.assertFalse(find(b("The master pays the fee"), b("The port may close the quay"), p("short")))
        self.assertFalse(find(b("Eligibility. A ship is"), p(LONG)))
        self.assertFalse(find(b("Fee: 20 pounds"), p(LONG)) + find(b("[Name of the ship]"), p(LONG)) + find(b("of the ship"), p(LONG)))

    def test_remarks_in_brackets(self):
        for t in ('(a "Closing Notice").', "(each a Quay (north));", "[Guidance: this section is optional. If it is used, the port will want to name the quays", "[Note \u2013 the numbers of the paragraphs may differ from those of the version printed in May"):
            self.assertTrue(_REMARK_LINE.match(t), t)
        for t in ("(a) Scope.", "(Draft) Harbour rules", "[Harbour rules]", "[Option 1: Quays]", "Harbour rules (north)."):
            self.assertFalse(_REMARK_LINE.match(t), t)


class Switches(unittest.TestCase):
    def test_every_name_once(self):
        import ast
        from pathlib import Path
        from atparser import structure
        tree = ast.parse(Path(structure.__file__).read_text(encoding="utf-8"))
        table = next(x.value for x in tree.body if isinstance(x, ast.Assign) and getattr(x.targets[0], "id", "") == "HCONV")
        names = [k.value for k in table.keys if isinstance(k, ast.Constant)]
        self.assertGreater(len(names), 100)
        self.assertEqual([k for k in set(names) if names.count(k) > 1], [])


class StylesOfTheFile(unittest.TestCase):
    STYLES = ('<style:style style:name="제목_20_1" style:display-name="제목 1" style:family="paragraph"><style:text-properties style:font-name="Body" style:font-name-asian="바탕"/></style:style>'
              '</office:styles><office:automatic-styles><style:style style:name="P7" style:family="paragraph" style:parent-style-name="제목_20_1"/>'
              '<style:style style:name="T1" style:family="text"><style:text-properties style:font-name="Head" style:font-name-asian="헤드라인"/></style:style></office:automatic-styles><office:styles>')

    def blocks(self, *items):
        import tempfile
        from atparser.formats import odf
        with tempfile.NamedTemporaryFile(suffix=".odt") as f:
            f.write(odt(*items, styles=self.STYLES))
            f.flush()
            return [b for b in odf.read(f.name)["blocks"] if b["t"] == "p"]

    def test_style_and_typeface(self):
        span = lambda t: '<text:span text:style-name="T1">%s</text:span>' % t  # noqa: E731
        a, b, c = self.blocks(op(span("북쪽 부두의 이용 안내"), "P7"), op(span("North quay") + ", open", "P7"), op("North quay is open for all ships " + span("today"), "P7"))
        self.assertEqual([x["pinfo"]["style_name"] for x in (a, b, c)], ["제목 1"] * 3)
        self.assertEqual([x["style"]["font"] for x in (a, b, c)], ["헤드라인", "Head", "Body"])


class HiddenNumbers(unittest.TestCase):
    STYLES = ('<text:list-style style:name="L"><text:list-level-style-number text:level="1" style:num-format=""/>'
              '<text:list-level-style-number text:level="2" style:num-format="1" style:num-suffix="." text:display-levels="2"/></text:list-style>'
              '<text:list-style style:name="M"><text:list-level-style-number text:level="1" style:num-format="1" style:num-suffix="."/></text:list-style>')

    def test_no_number_is_made_up(self):
        ls = lambda s, *t: '<text:list text:style-name="%s">%s</text:list>' % (s, "".join("<text:list-item>%s</text:list-item>" % x for x in t))  # noqa: E731
        md = run_odt(op(BODY), ls("L", op("In this schedule the words have these meanings.")), op(BODY), ls("L", ls("L", op("the quay"), op("the pier"))), op(BODY), ls("M", op("Ships"), op("Boats")), styles=self.STYLES)
        self.assertRegex(md, r"(?m)^In this schedule the words have these meanings\.$")
        self.assertRegex(md, r"(?m)^ *(?:- )?1\. the quay$")
        self.assertRegex(md, r"(?m)^ *(?:- )?2\. the pier$")
        self.assertRegex(md, r"(?m)^(?:- )?1\. Ships$")


class StartValues(unittest.TestCase):
    STYLES = ('<text:list-style style:name="L"><text:list-level-style-number text:level="1" style:num-format="1" text:start-value="3"/>'
              '<text:list-level-style-number text:level="2" style:num-format="1" text:display-levels="2"/>'
              '<text:list-level-style-number text:level="3" style:num-format="a" style:num-prefix="(" style:num-suffix=")"/></text:list-style>')

    def items(self, *lists):
        md = run_odt(op(BODY), op(BODY).join(lists), op(BODY), styles=self.STYLES)
        return [" ".join(x.lstrip(" -#").split()) for x in md.splitlines() if "quay" in x or "ship" in x]

    @staticmethod
    def ls(*items, go=True):
        out = []
        for x in items:
            n, x = x if isinstance(x, tuple) else (None, x)
            out.append("<text:list-item%s>%s</text:list-item>" % (' text:start-value="%s"' % n if n else "", x))
        return '<text:list text:style-name="L"%s>%s</text:list>' % (' text:continue-numbering="true"' if go else "", "".join(out))

    def test_level_above_without_an_item(self):
        ls = self.ls
        self.assertEqual(self.items(ls(ls(op("North quay is open all day"), op("South quay is closed"))), ls(op("Large ships use the lock")), ls(ls(op("Small ships use the gate")))),
                         ["3.1 North quay is open all day", "3.2 South quay is closed", "4 Large ships use the lock", "4.1 Small ships use the gate"])

    def test_items_that_hold_a_list(self):
        ls = self.ls
        got = self.items(ls((1, op("North quay is open all day")), go=False), ls(ls(op("South quay is closed"))), ls((1, ls((1, ls((1, op("the old quay")), op("the new quay"))))), go=False), ls(ls(op("Large ships use the lock"))))
        self.assertEqual(got, ["1 North quay is open all day", "1.1 South quay is closed", "(a) the old quay", "(b) the new quay", "1.2 Large ships use the lock"])

    def test_number_of_the_top_level_on_all_levels(self):
        ls = self.ls
        self.assertEqual(self.items(ls((7, ls((7, op("North quay is open all day")), op("South quay is closed"))), go=False)), ["7.1 North quay is open all day", "7.2 South quay is closed"])


class OutlineNumbers(unittest.TestCase):
    STYLES = "<text:outline-style style:name=\"O\">%s</text:outline-style>" % "".join(
        '<text:outline-level-style text:level="%d" style:num-format="1" text:display-levels="%d"/>' % (n, n) for n in (1, 2, 3))
    HEADS = ((1, "Mooring"), (2, "Quays"), (3, "North quay"), (3, "South quay"), (1, ""), (1, "Remarks"), (1, "Fees"), (2, "Ships"), (3, "Small ships"))

    def md(self, *toc):
        toc = "".join("<text:p>%s</text:p>" % t.replace("|", "<text:tab/>") for t in toc)
        body = "".join(oh(t, lv) + (op(BODY) if t else "") for lv, t in self.HEADS)
        return run_odt("<text:table-of-content><text:index-body>%s</text:index-body></text:table-of-content>" % toc, body, styles=self.STYLES)

    def test_numbers_of_the_contents_list(self):
        md = self.md("1|Mooring|2", "1.1|Quays|2", "Remarks|3", "2|Fees|3", "2.1|Ships|4")
        got = [t for _, t in heads(md)]
        self.assertEqual(got[-8:], ["1 Mooring", "1.1 Quays", "1.1.1 North quay", "1.1.2 South quay", "Remarks", "2 Fees", "2.1 Ships", "2.1.1 Small ships"])

    def test_none_where_the_list_shows_none(self):
        for toc in ((), ("Mooring|2", "Quays|2", "Remarks|3", "Fees|3", "Ships|4")):
            self.assertEqual([t for _, t in heads(self.md(*toc))][-8:], [t for _, t in self.HEADS if t])

    def test_clauses_are_no_titles(self):
        ps = [p("2.%d %s" % (n, t), _authlv=2, outline=2) for n, t in enumerate((LONG, LONG, "The roles are as follows:", LONG), 1)]
        self.assertEqual(len(declpeer.clauses(ps, ps)), 4)
        ps = [p("2.%d %s" % (n, t), _authlv=2, outline=2) for n, t in enumerate(("Fees", "Quays", "The roles are as follows:", "Ships"), 1)]
        self.assertFalse(declpeer.clauses(ps, ps))


class Lines(unittest.TestCase):
    def test_address_is_no_title(self):
        md = rtf_md(rl("Guide to the harbour", True, 40), rl(), rl(LONG), rl(), rl("Opening hours", True, 28), rl(LONG), rl(), rl("www.harbour.example", True, 28), rl(LONG), rl(), rl("Fees", True, 28), rl(LONG))
        h = [t for _, t in heads(md)]
        self.assertIn("Fees", h)
        self.assertFalse([t for t in h if "harbour.example" in t])

    def test_chinese_and_japanese_captions(self):
        for t in ("\u88681 \u501f\u9605", "\u56fe 2-1 \u6d41\u7a0b", "\u56f33 \u624b\u9806"):
            self.assertTrue(CAPTION_RE.match(t), t)
        for t in ("\u8868\u73b0\u5f62\u5f0f", "\u56fe\u4e66\u9986"):
            self.assertFalse(CAPTION_RE.match(t), t)


if __name__ == "__main__":
    unittest.main()
