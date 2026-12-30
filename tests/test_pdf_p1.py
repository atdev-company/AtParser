"""PDF rules, native and Python paths."""
from unittest import mock
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RUN = ("import sys; sys.path.insert(0, sys.argv[1]); from atparser.convert import convert; "
       "convert(sys.argv[2], sys.argv[3], page_md=sys.argv[4], mode='parser', log=None)")


_HTML_TABLES = mock.patch.dict(os.environ, ATPARSER_TABLE_FORMAT="html")


def setUpModule():
    _HTML_TABLES.start()


def tearDownModule():
    _HTML_TABLES.stop()


def pdf(path, content, code, uni, marks=()):
    cmap = ("/CIDInit /ProcSet findresource begin 12 dict begin begincmap /CMapName /X def /CMapType 2 def 1 begincodespacerange <00> <FF> "
            "endcodespacerange 1 beginbfchar <%02X> <%04X> endbfchar endcmap end end" % (code, ord(uni))).encode()
    pages = [content] if isinstance(content, str) else content
    n = len(pages)
    m = 7 + 2 * n
    objs = [b"<< /Type /Catalog /Pages 2 0 R%s >>" % (b" /Outlines %d 0 R" % m if marks else b""),
            b"<< /Type /Pages /Kids [%s] /Count %d >>" % (b" ".join(b"%d 0 R" % (7 + 2 * i) for i in range(n)), n),
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
            b"<< /Type /Font /Subtype /Type1 /BaseFont /ZapfDingbats /ToUnicode 5 0 R >>",
            b"<< /Length %d >>\nstream\n" % len(cmap) + cmap + b"\nendstream",
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>"]
    for i, c in enumerate(pages):
        c = c.encode("cp1252")
        objs.append(b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents %d 0 R /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 6 0 R >> >> >>" % (8 + 2 * i))
        objs.append(b"<< /Length %d >>\nstream\n" % len(c) + c + b"\nendstream")
    if marks:
        no = lambda k: m + 1 + k     # noqa: E731
        top = [k for k, (v, _) in enumerate(marks) if v == 1]
        objs.append(b"<< /Type /Outlines /First %d 0 R /Last %d 0 R /Count %d >>" % (no(top[0]), no(top[-1]), len(top)))
        for k, (v, w) in enumerate(marks):
            up = max([j for j in top if j < k], default=-1) if v == 2 else -1
            sib = top if v == 1 else [j for j in range(up + 1, min([j for j in top if j > k], default=len(marks)))]
            kids = [j for j in range(k + 1, min([j for j in top if j > k], default=len(marks)))] if v == 1 else []
            i, d = sib.index(k), b"<< /Title (%s) /Parent %d 0 R /Dest [7 0 R /XYZ 0 700 0]" % (w.encode("cp1252"), no(up) if v == 2 else m)
            d += (b" /Prev %d 0 R" % no(sib[i - 1]) if i else b"") + (b" /Next %d 0 R" % no(sib[i + 1]) if i + 1 < len(sib) else b"")
            objs.append(d + (b" /First %d 0 R /Last %d 0 R /Count %d" % (no(kids[0]), no(kids[-1]), len(kids)) if kids else b"") + b" >>")
    out, at = b"%PDF-1.4\n", []
    for i, o in enumerate(objs, 1):
        at.append(len(out))
        out += b"%d 0 obj\n" % i + o + b"\nendobj\n"
    x = len(out)
    out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1) + b"".join(b"%010d 00000 n \n" % a for a in at)
    path.write_bytes(out + b"trailer << /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, x))


def page(font, ch):
    t = ["BT /F1 12 Tf 1 0 0 1 60 %d Tm (The review team reads every report and files it by the end of the week.) Tj ET" % (760 - 16 * i) for i in range(10)]
    t.append("BT /F1 12 Tf 1 0 0 1 60 590 Tm (Costs are listed here) Tj %s 7 Tf 5 Ts (%s) Tj /F1 12 Tf 0 Ts ( and in the annex of the plan.) Tj ET" % (font, ch))
    t.append("BT %s 5 Tf 1 0 0 1 60 80 Tm 3 Ts (%s) Tj /F1 8 Tf 0 Ts ( Prices of the year before, without tax.) Tj ET" % (font, ch))
    return "\n".join(t)


def read(content, native, code=0xCA, uni="\u278a", flags="", marks=()):
    with tempfile.TemporaryDirectory(prefix="p1pdf_test_") as d:
        src, dst = Path(d) / "a.pdf", Path(d) / "a.md"
        pdf(src, content, code, uni, marks)
        env = dict(os.environ, ATPARSER_HEADING_MODEL="off", ATPARSER_HEADING_MODEL_KO="off", ATPARSER_PDF_WORKERS="1")
        env.pop("ATPARSER_RS_OFF", None)
        env.pop("ATPARSER_HCONV", None)
        if flags:
            env["ATPARSER_HCONV"] = flags
        if not native:
            env["ATPARSER_RS_OFF"] = "pdf"
        r = subprocess.run([sys.executable, "-B", "-c", RUN, str(ROOT), str(src), d, str(dst)], env=env, capture_output=True, text=True)
        assert r.returncode == 0 and "Error" not in r.stderr and "panicked" not in r.stderr, r.stderr[-800:]
        return dst.read_text()


class Footnotes(unittest.TestCase):
    def test_raised_figure_is_a_footnote(self):
        for native in (True, False):
            with self.subTest(native=native):
                md = read(page("/F1", "1"), native)
                self.assertIn("listed here[^1] and in", md)
                self.assertIn("[^1]: Prices of the year before", md)

    def test_raised_digit_signs_are_text(self):
        for native in (True, False):
            for uni in "\u278a\u2776\u2460\u00b9":
                with self.subTest(native=native, uni=uni):
                    md = read(page("/F2", "\\312"), native, uni=uni)
                    self.assertIn("Prices of the year before", md)
                    self.assertIn("Costs are listed here", md)
                    self.assertNotIn("[^", md)


def text(x, y, t, size=11, font="F1"):
    return "BT /%s %s Tf 1 0 0 1 %s %s Tm (%s) Tj ET" % (font, size, x, y, t.replace("(", "\\(").replace(")", "\\)"))


class Rules(unittest.TestCase):
    def both(self, content, flags=""):
        for native in (True, False):
            with self.subTest(native=native):
                yield read(content, native, flags=flags)

    def test_second_column_with_hanging_markers(self):
        t = [text(50, 780 - 16 * i, "Left line %02d with some words that fill the column well" % i, 9.5) for i in range(20)]
        for i in range(20):
            if i % 4 == 0:
                t.append(text(318, 780 - 16 * i, "\u2022", 9.5))
            t.append(text(330, 780 - 16 * i, "Right line %02d with some words that fill the column" % i, 9.5))
        for md in self.both("\n".join(t)):
            at = [md.index("Left line %02d" % i) for i in range(20)] + [md.index("Right line %02d" % i) for i in range(20)]
            self.assertEqual(at, sorted(at))

    def test_small_star_line_is_a_note_on_the_item_above(self):
        t = [text(60, 780, "\u2022 First item of the list"), text(70, 760, "- a detail of the first item"), text(66, 742, "* a note on the detail", 8.5),
             text(70, 722, "- another detail of the first item"), text(60, 702, "\u2022 Second item of the list")]
        for md in self.both("\n".join(t)):
            self.assertIn("- First item of the list\n  - a detail of the first item\n    - a note on the detail\n"
                          "  - another detail of the first item\n- Second item of the list", md)

    def test_middle_dot_at_a_wrap_is_no_bullet(self):
        line = "The survey covers schools\u00b7libraries\u00b7parks\u00b7halls\u00b7baths\u00b7markets\u00b7stations\u00b7depots\u00b7garages"
        t = [text(60, 780, line), text(60, 766, "\u00b7workshops and all other places that the town keeps open for its people during"), text(60, 752, "the winter months.")]
        for md in self.both("\n".join(t)):
            self.assertIn("workshops and all other places", md)
            self.assertNotIn("- workshops", md)

    def test_numbered_labels_are_no_page_header(self):
        def body(k):
            return "\n".join(text(60, 740 - 16 * i, "Page %d holds line %d of a longer text about the plan." % (k, i)) for i in range(20))
        pages = [body(1)] + [text(60, 800, "Annex %d" % k, 10) + "\n" + body(k + 1) for k in (1, 2, 3)]
        for md in self.both(pages):
            for k in (1, 2, 3):
                self.assertIn("Annex %d" % k, md)

    def test_sentence_goes_on_below_a_short_line(self):
        t = [text(60, 780, "The survey was sent to every school in the district and most of them have answered it by now."),
             text(60, 766, "The answers show that the new timetable for buses and trains"), text(60, 752, "is liked by parents, and that the buses should leave ten minutes later than they do at present in winter."),
             text(60, 738, "Next year the survey will be repeated.")]
        for md in self.both("\n".join(t)):
            self.assertIn("the new timetable for buses and trains is liked by parents", md)

    def test_equation_number_stays_in_its_column(self):
        t = [text(50, 780 - 16 * i, "Left line %02d with some words that fill the column well" % i, 9.5) for i in range(20) if i != 9]
        t += [text(110, 636, "y = a x + b", 9.5), text(275, 636, "(3)", 9.5)]
        t += [text(318, 780 - 16 * i, "Right line %02d with some words that fill the column" % i, 9.5) for i in range(20)]
        for md in self.both("\n".join(t)):
            self.assertNotIn("(3) Right", md)
            self.assertLess(md.index("(3)"), md.index("Left line 10"))
            self.assertLess(md.index("Left line 19"), md.index("Right line 00"))

    def test_rules_part_panels_not_rows(self):
        rows = [("Aland", "First-choice", "Public only, all of the", "No"), ("Borland", "Total apps", "Public and private, in", "Yes"), ("Celand", "First-choice", "Public only, in person,", "No"),
                ("Dorland", "Total apps", "Private colleges that are", "Yes")]
        low = [("", "apps", "forty universities", ""), ("", "", "person, fixed panel", ""), ("", "apps", "fixed panel of courses", ""), ("", "", "open to all applicants", "")]
        xs, t, y = (60, 160, 240, 390), [], 760
        rule = lambda y: "0.8 w 56 %s m 440 %s l S" % (y, y)     # noqa: E731
        t += [rule(774)] + [text(x, y, h, 9) for x, h in zip(xs, ("Country", "Demand", "Coverage", "Domestic"))] + [rule(752)]
        y = 740
        for part in ("Panel A: audited countries of the north", "Panel B: audited countries of the south"):
            t.append(text(60, y, part, 9)); y -= 11
            for r, l in zip(rows, low):
                t += [text(x, y, v, 9) for x, v in zip(xs, r)] + [text(x, y - 10, v, 9) for x, v in zip(xs, l) if v]
                y -= 21
            t.append(rule(y + 5)); y -= 7
        for md in self.both("\n".join(t), "+pdfgrouprows"):
            self.assertEqual(md.count("<table"), 1, md)
            self.assertIn("First-choice apps", md)
            self.assertIn("Public only, all of the forty universities", md)
            self.assertEqual(md.count("<tr>"), 11, md)
            self.assertRegex(md, r'colspan="4">\s*Panel A: audited')
            self.assertRegex(md, r'colspan="4">\s*Panel B: audited')

    def test_refused_grid_is_read_alike(self):
        xs, t, y = (60, 200, 280, 360, 440), [], 760
        rule = lambda y: "0.8 w 56 %s m 490 %s l S" % (y, y)     # noqa: E731
        t += [rule(774)] + [text(x, y, h, 9) for x, h in zip(xs, ("Item", "North", "South", "East"))] + [rule(752)]
        y = 740
        for g in range(3):
            for k in range(5):
                t += [text(60, y, "Position %d%s of the plan and" % (g, "abcde"[k]), 9), text(60, y - 10, "its annex", 9), text(200, y, str(100 * g + 11 * k + 107), 9)]
                if k in (1, 3):
                    t.append(text(xs[k + 1 if k == 1 else 3], y, str(300 + 10 * g + k), 9))
                if k == 4:
                    t.append(text(440, y, "see note %d" % g, 9))
                y -= 21
            t.append(rule(y + 5)); y -= 7
        a, b = self.both("\n".join(t))
        self.assertEqual(a, b)
        self.assertIn("Position 0a of the plan and", a)
        self.assertNotIn("107 118", re.sub(r"\s+", " ", a))

    def test_contents_list_is_no_table(self):
        t = [text(60, 780, "Contents", 14)]
        for i, (h, p) in enumerate((("1 Introduction", 2), ("1.1 Aims of the plan", 3), ("1.2 Main results", 4), ("2 Methods", 5), ("2.1 Data", 6), ("2.2 Tests", 7))):
            t += [text(60, 750 - 14 * i, h if " . " in h or i in (0, 3) else h + " ." * 40), text(500, 750 - 14 * i, str(p))]
        for md in self.both("\n".join(t)):
            self.assertNotIn("<table", md)

    def test_bullets_in_a_frame_are_a_list(self):
        rule = lambda y: "0.8 w 56 %s m 520 %s l S" % (y, y)     # noqa: E731
        t = [rule(790), text(60, 775, "What you must keep"), rule(766), text(60, 750, "\u2022"), text(78, 750, "a signed copy of the agreement with the provider"),
             text(60, 734, "\u2022"), text(78, 734, "the date of birth of the apprentice"), text(60, 718, "\u2022"), text(78, 718, "all letters about the training plan"), rule(708)]
        for md in self.both("\n".join(t)):
            self.assertNotIn("<table", md)
            self.assertIn("- the date of birth of the apprentice", md)

    def test_margin_titles_and_markers(self):
        t, y = [], 780
        for k in range(8):
            t += [text(40, y, "Margin title %d of form" % k, 10), text(40, y - 13, "and its second line", 10)]
            for j, m in enumerate(("(i)", "(ii)", "(iii)")):
                t += [text(214, y - 26 * j, m, 10), text(238, y - 26 * j, "answer %d%s reaches over the wide column of the form" % (k, "abc"[j]), 10), text(238, y - 26 * j - 12, "and ends in a second line of the same width as here", 10)]
            y -= 84
        for md in self.both("\n".join(t)):
            for k in range(7):
                self.assertLess(md.index("Margin title %d" % k), md.index("answer %db" % k))
                self.assertLess(md.index("answer %dc" % k), md.index("Margin title %d" % (k + 1)))
                self.assertRegex(md, r"\(iii\) answer %dc" % k)

    def test_authors_side_by_side(self):
        t = [text(110, 790, "A Title Set Across Both Columns of It", 20)]
        for x, n in ((60, "Ann Miller"), (250, "Bo Larsen"), (440, "Cy Weber")):
            t += [text(x, 760, n, 9), text(x, 749, "Institute of " + n[-5:], 9), text(x, 738, n[:2].lower() + "@example.org", 9)]
        for i in range(24):
            t += [text(50, 700 - 13 * i, "Left line %02d with some words that fill the column well" % i, 9.5), text(318, 700 - 13 * i, "Right line %02d with some words that fill the column" % i, 9.5)]
        for md in self.both("\n".join(t)):
            at = [md.index(x) for x in ("Ann Miller", "an@example", "Bo Larsen", "bo@example", "Cy Weber", "cy@example", "Left line 00", "Left line 23", "Right line 00")]
            self.assertEqual(at, sorted(at))
            self.assertNotIn("<table", md)

    def test_two_marks_and_affiliations(self):
        sup = lambda x, y, w, n: "BT /F1 11 Tf 1 0 0 1 %s %s Tm (%s) Tj /F1 6.5 Tf 4 Ts (%s) Tj 0 Ts ET" % (x, y, w, n)     # noqa: E731
        note = lambda y, n, w: "BT /F1 5 Tf 1 0 0 1 60 %s Tm 3 Ts (%s) Tj /F1 8 Tf 0 Ts ( %s) Tj ET" % (y, n, w)     # noqa: E731
        t = [sup(60, 790, "Ann Miller", "1"), note(774, "1", "Institute of Forestry, University of the North")]
        t += [text(60, 740 - 15 * i, "The review team reads every report and files it by the end of the week.") for i in range(12)]
        t += [sup(60, 550, "Costs have been listed in both reports of the year", "4, 5"), note(90, "4", "First report, page 12."), note(78, "5", "Second report, page 30.")]
        for md in self.both("\n".join(t)):
            self.assertIn("[^4]", md)
            self.assertIn("[^5]: Second report", md)
            self.assertNotIn("[^1]", md)


WEEK = "The review team reads every report and files it by the end of the week"
LEFT, RIGHT = "Left line %02d with some words that fill the column well", "Right line %02d with some words that fill the column"


def running(y, n, x=60):
    return [text(x, y - 15 * i, WEEK + " %d." % i) for i in range(n)]


def lined(y, rows, xs, h=18):
    o = [text(x + 4, y - h * r - 13, c, 9.5) for r, row in enumerate(rows) for x, c in zip(xs, row) if c]
    o += ["0.8 w %s %s m %s %s l S" % (xs[0], y - h * r, xs[-1], y - h * r) for r in range(len(rows) + 1)]
    return o + ["0.8 w %s %s m %s %s l S" % (x, y, x, y - h * len(rows)) for x in xs]


def loose(y, xs, rows, step=11.5, gap=6.5):
    o = []
    for row in rows:
        n = max(len(c) for c in row)
        o += [text(x, y - step * j, w, 9.5) for x, c in zip(xs, row) for j, w in enumerate(c)]
        y -= step * n + gap
    return o, y


STOPS = [(("North",), ("Port company of", "the old town"), ("Hall and gate",)), (("Castle hill",), ("City council",), ("Hall, gate and", "waiting room")),
         (("Mill lane",), ("Port company of", "the old town"), ("Gate only",)), (("Airport",), ("Private owner",), ("Hall, gate and", "waiting room"))]


class DenseRules(unittest.TestCase):
    KEYS = ("pdftextgrid", "pdfradical", "pdfleader", "pdftitlenum", "pdfcoljoin", "pdfbanner", "pdfendhead", "pdfcarryfig", "pdfbandtab", "pdftitleroot",
            "pdfstamp", "pdfscripts", "pdfrange", "pdftocform")

    def pair(self, key, content, more="", **kw):
        self.assertIn(key, self.KEYS)
        on, py, off = (read(content, native, flags=sign + key + more, **kw) for native, sign in ((True, "+"), (False, "+"), (True, "-")))
        self.assertEqual(on, py)
        return on, off

    def test_all_on_by_default(self):
        run = "import sys; sys.path.insert(0, sys.argv[1]); from atparser import structure as s; print([k for k in sys.argv[2:] if not s.hconv({}, k)])"
        env = {k: v for k, v in os.environ.items() if k != "ATPARSER_HCONV"}
        r = subprocess.run([sys.executable, "-B", "-c", run, str(ROOT), *self.KEYS], env=env, capture_output=True, text=True)
        self.assertEqual(r.stdout.strip(), "[]", r.stderr[-400:])

    def test_table_without_rules_in_a_text_column(self):
        t = [text(50, 780 - 13 * i, LEFT % i, 9.5) for i in range(14)] + [text(318, 780 - 13 * i, RIGHT % i, 9.5) for i in range(40)]
        t += [text(x, 580, h, 9.5, "F3") for x, h in zip((50, 130, 215), ("Station", "Who keeps it", "What is open"))]
        cells, y = loose(562, (50, 130, 215), STOPS)
        t += cells + [text(50, y - 13 * (i - 14), LEFT % i, 9.5) for i in range(14, 30)]
        on, off = self.pair("pdftextgrid", "\n".join(t))
        self.assertNotIn("<table", off)
        self.assertEqual((on.count("<table"), on.count("<tr>")), (1, 5), on)
        self.assertRegex(on, r"<td>North</td>\s*<td>Port company of the old town</td>\s*<td>Hall and gate</td>")
        at = [on.index(x) for x in (LEFT % 13, "<table", LEFT % 14, RIGHT % 0, RIGHT % 39)]
        self.assertEqual(at, sorted(at))

    def test_label_on_the_middle_of_the_first_row(self):
        t, y = running(780, 5) + [text(60, 690, "Health", 9.5, "F3")], 672
        for a, b, v in (("Number of visits in the first", "half of the year", ("0.652", "0.001", "0.561", "100%")), ("Number of visits in the last", "half of the year", ("0.700", "0.002", "0.957", "99%")),
                        ("Number of calls to the desk in", "the winter", ("0.266", "0.003", "0.472", "98%")), ("Letters that were answered in", "the same week", ("0.283", "0.004", "0.449", "97%"))):
            t += [text(60, y, a, 9.5), text(60, y - 11.5, b, 9.5)] + [text(x, y - 5.8, w, 9.5) for x, w in zip((260, 330, 400, 470), v)]
            y -= 29
        on, off = self.pair("pdftextgrid", "\n".join(t + running(y - 20, 6)))
        for w in ("first half of the year", "last half of the year", "desk in the winter", "answered in the same week"):
            self.assertRegex(on, r"<t[dh]>[^<]*%s</t[dh]>" % w)
        self.assertEqual(sorted(re.findall(r"\w+", re.sub(r"<[^>]*>", " ", on))), sorted(re.findall(r"\w+", re.sub(r"<[^>]*>", " ", off))))

    def test_radical_signs_are_characters(self):
        t = running(760, 4) + ["BT /F1 12 Tf 1 0 0 1 60 600 Tm (The sign ) Tj /F2 12 Tf (\\312) Tj /F1 12 Tf ( stands for a colour.) Tj ET"]
        on, off = self.pair("pdfradical", "\n".join(t), uni="\u2ed8")
        self.assertIn("The sign \u9752 stands", on)
        self.assertIn("The sign \u2ed8 stands", off)

    def test_dot_leaders_are_short(self):
        t = [text(60, 780, "Contents", 14)] + [text(60, 750 - 14 * i, "%s %s %d" % (h, "." * 60, p)) for i, (h, p) in enumerate((("1 Introduction", 2), ("2 Methods", 5), ("3 Results", 9), ("4 Outlook", 12)))]
        on, off = self.pair("pdfleader", "\n".join(t))
        self.assertIn("2 Methods ... 5", on)
        self.assertNotIn("....", on)
        self.assertIn("2 Methods ......", off)

    def test_year_at_the_end_of_a_wrapped_title(self):
        t = [text(60, 780, "Report on the traffic of the town, spring", 20, "F3"), text(60, 756, "2028", 20, "F3")] + running(710, 12)
        on, off = self.pair("pdftitlenum", ["\n".join(t)] + ["\n".join(running(780, 12) + [text(300, 40, str(k), 10)]) for k in (2, 3)])
        self.assertIn("# Report on the traffic of the town, spring 2028\n", on)
        self.assertNotIn("2028", off)

    def test_sentence_over_two_columns(self):
        t = [text(50, 780 - 13 * i, LEFT % i + (" and" if i == 54 else ""), 9.5) for i in range(55)]
        t += [text(318, 780 - 13 * i, RIGHT % i if i else "goes on in the second column with words that fill it", 9.5) for i in range(30)]
        on, off = self.pair("pdfcoljoin", "\n".join(t))
        self.assertIn("fill the column well and goes on in the second column", on)
        self.assertNotIn("well and goes on", off)

    def test_bold_line_over_data_stays_in_the_table(self):
        xs = (56, 200, 300, 400)
        t = running(780, 8) + [text(60, 621, "Visitors by town and year", 9.5, "F3")] + lined(634, [("",)], (56, 400))
        t += lined(616, [("Town", "2027", "2028"), ("Aland", "412", "455"), ("Borland", "97", "103"), ("Celand", "655", "640")], xs) + running(500, 6)
        on, off = self.pair("pdfbanner", "\n".join(t))
        self.assertRegex(on, r'<th colspan="3">Visitors by town and year</th>')
        self.assertIn("# Visitors by town and year", off)

    def test_title_with_nothing_below_it(self):
        t, y = [], 780
        for h in ("Purpose of the plan", "Costs of the plan", "People of the plan"):
            t += [text(60, y, h, 14, "F3")] + running(y - 22, 6)
            y -= 124
        t += [text(330, y - 20, "Harbour Office of the Town", 14, "F3"), text(352, y - 42, "Dr. Ann Miller, head of the office")]
        on, off = self.pair("pdfendhead", "\n".join(t))
        self.assertIn("# Harbour Office of the Town", off)
        self.assertNotIn("# Harbour", on)
        self.assertIn("Harbour Office of the Town", on)
        self.assertEqual(on.count("# "), 3, on)

    def test_blank_figure_at_the_top_of_a_page(self):
        xs = (56, 200, 300, 400)
        a = [("Town", "2027", "2028")] + [("Town %02d" % i, str(400 + i), str(500 + i)) for i in range(38)]
        b = [("Town 38", "", "777"), ("Town 39", "801", "802"), ("Town 40", "803", "804"), ("Town 41", "805", "806")]
        on, off = self.pair("pdfcarryfig", ["\n".join(lined(785, a, xs)), "\n".join(lined(785, b, xs) + running(640, 6))])
        self.assertRegex(on, r"<td>Town 38</td>\s*<td></td>\s*<td>777</td>")
        self.assertRegex(off, r"<td>Town 38</td>\s*<td>437</td>")

    def test_filled_band_is_the_header(self):
        xs = (60, 204, 304)
        t = running(780, 8) + ["0.85 g 56 604 344 18 re f 0 g"] + [text(x, 609, h, 9.5) for x, h in zip(xs, ("Town", "Who keeps it", "What is open"))]
        t += loose(590, xs, STOPS[:3])[0] + running(470, 6)
        on, off = self.pair("pdfbandtab", "\n".join(t), more=",-pdftextgrid")
        self.assertNotIn("<table", off)
        self.assertRegex(on, r"<th>Town</th>\s*<th>Who keeps it</th>\s*<th>What is open</th>")
        self.assertRegex(on, r"<td>Castle hill</td>\s*<td>City council</td>\s*<td>Hall, gate and waiting room</td>")

    def test_title_above_the_bookmarks(self):
        t, y, marks = [text(60, 785, "Water plan of the northern towns", 22, "F3")], 745, []
        for h in ("Purpose of the plan", "Aims", "Costs of the plan", "Wells", "Pipes"):
            marks.append((1 if h.endswith("plan") else 2, h))
            t += [text(60, y, h, 14 if h.endswith("plan") else 12, "F3")] + running(y - 20, 4)
            y -= 92
        on, off = self.pair("pdftitleroot", "\n".join(t), marks=marks)
        self.assertEqual(re.findall(r"^#+", on, re.M), ["#", "##", "###", "##", "###", "###"])
        self.assertEqual(re.findall(r"^#+", off, re.M), ["#", "#", "##", "#", "##", "##"])

    def test_stamp_in_the_margin_comes_last(self):
        t = [text(60, 780 - 13 * i, LEFT % i, 9.5) for i in range(50)] + [text(318, 780 - 13 * i, RIGHT % i, 9.5) for i in range(50)]
        t.append("BT /F1 18 Tf 0 1 -1 0 34 300 Tm (Preprint 4711 of the town library, 9 May 2028) Tj ET")
        on, off = self.pair("pdfstamp", "\n".join(t))
        self.assertRegex(on.strip(), r"\n\nPreprint 4711 of the town library, 9 May 2028$")
        self.assertNotRegex(off.strip(), r"\n\nPreprint 4711 of the town library, 9 May 2028$")

    def test_raised_and_lowered_errors_stay_in_their_cell(self):
        t, y = running(780, 5) + [text(x, 690, h, 9.5, "F3") for x, h in zip((60, 160, 270, 380), ("Field", "Place", "Warmth", "Speed"))], 672
        t.append("56 704 420 0.8 re f 56 684 420 0.8 re f")
        for i, (a, b) in enumerate((("A", "North"), ("B", "West"), ("C", "Centre"), ("D", "South"), ("E", "East"))):
            t += [text(60, y, a, 9.5), text(160, y, b, 9.5), text(270, y, "8.%d2" % i, 9.5), text(380, y, "11%d" % i, 9.5)]
            t += [text(270 + 18.5, y + 4.2, "+0.2%d" % i, 6.5), text(270 + 18.5, y - 3, "-0.3%d" % i, 6.5), text(380 + 15.9, y + 4.2, "+1%d" % i, 6.5), text(380 + 15.9, y - 3, "-2%d" % i, 6.5)]
            y -= 16
        on, off = self.pair("pdfscripts", "\n".join(t + running(y - 20, 6)))
        self.assertEqual(on.count("<tr>"), 6, on)
        for i in range(5):
            self.assertRegex(on, r"<td>8\.%d2 \+0\.2%d -0\.3%d</td>\s*<td>11%d \+1%d -2%d</td>" % ((i,) * 6))
        self.assertNotIn("<td>8.02 +0.20 -0.30</td>", off)

    def test_range_is_one_entry(self):
        rows = (("Theft of a bicycle", "72", "54", "90"), ("Theft from a car", "404", "366", "442"), ("Damage to a fence", "12", "5", "19"), ("Damage to a door", "85", "68", "103"), ("Noise at night", "9", "3", "15"), ("Other cases", "97", "77", "116"))
        t, y = running(780, 5) + [text(60, 690, "Case", 9.5, "F3"), text(230, 690, "Number", 9.5, "F3"), text(330, 690, "Range", 9.5, "F3")], 672
        t.append("56 704 320 0.8 re f 56 684 320 0.8 re f")
        for a, n, p, q in rows:
            t += [text(60, y, a, 9.5), text(230, y, n, 9.5), text(330 + 5.3 * (3 - len(p)), y, p + " -", 9.5), text(364, y, q, 9.5)]
            y -= 14
        on, off = self.pair("pdfrange", "\n".join(t + running(y - 20, 6)))
        for a, n, p, q in rows:
            self.assertRegex(on, r"<td>%s</td>\s*<td>%s</td>\s*<td>%s - %s</td>" % (a, n, p, q))
        self.assertRegex(off, r"<td>54 -</td>\s*<td>90</td>")

    def test_contents_list_with_the_number_of_its_page(self):
        names = ["Aims of the plan", "Wells and pipes", "Who pays", "The first year", "Costs by town", "The second year", "What comes next", "Who to ask"] * 3 + ["Thanks"]
        t = [text(60, 790, "Contents", 16, "F3")]
        for i, h in enumerate(names):
            h += " and what the towns along the river think about it" if i % 9 == 4 else ""
            t += [text(60 + 12 * (i > 0), 760 - 22 * i, h, 11), text(506 - 6 * (i > 2), 760 - 22 * i, str(4 + 2 * i), 11)]
        t.append(text(290, 760 - 22 * len(names) + 6, "2", 11))
        on, off = self.pair("pdftocform", "\n".join(t))
        self.assertNotIn("<table", on)
        self.assertIn("<table", off)

    def test_labels_over_writing_lines_are_no_table(self):
        t, y = running(780, 4), 690
        for d in ("Monday", "Tuesday", "Friday"):
            t += ["0.5 w 56 %d 300 130 re S 0.85 g 56 %d 300 18 re f 0 g" % (y - 110, y - 55), text(60, y + 5, d, 9.5), text(60, y - 10, "What went wrong today, and what did you do about it?", 9.5)]
            t += [text(60, y - 50, "Checks at the start", 9.5), text(200, y - 50, "Checks at the end", 9.5), text(60, y - 67, "Name", 9.5), text(200, y - 67, "Signed", 9.5)]
            t += [text(60, y - 79, "_" * 18, 9.5), text(200, y - 79, "_" * 21, 9.5), text(60, y - 102, "All rules of the kitchen were kept and looked after by us", 9.5)]
            y -= 150
        on, off = self.pair("pdftocform", "\n".join(t))
        self.assertNotIn("<table", on)
        self.assertEqual(off.count("<table"), 3)
        self.assertEqual(sorted(re.findall(r"\w+", re.sub(r"<[^>]*>", " ", on))), sorted(re.findall(r"\w+", re.sub(r"<[^>]*>", " ", off))))


if __name__ == "__main__":
    unittest.main()
