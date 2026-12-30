"""Repairs of the PDF parser."""
import os
import subprocess
import sys
import tempfile
import unittest
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RUN = ("import sys; sys.path.insert(0, sys.argv[1]); from atparser.convert import convert; "
       "convert(sys.argv[2], sys.argv[3], page_md=sys.argv[4], mode='parser', log=None)")


def stream(head, data):
    data = zlib.compress(data)
    return b"<< %s /Filter /FlateDecode /Length %d >>\nstream\n" % (head, len(data)) + data + b"\nendstream"


def pdf(path, content, image=None, fields=(), font="Helvetica", cmap=None):
    objs = [None, b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>", None,
            b"<< /Type /Font /Subtype /Type1 /BaseFont /%s /Encoding /WinAnsiEncoding >>" % font.encode(), stream(b"", content.encode("cp1252"))]
    res = b"/Font << /F1 4 0 R >>"
    if image:
        w, h, rgb = image
        kind = b"/Type /XObject /Subtype /Image /Width %d /Height %d /BitsPerComponent 8" % (w, h)
        objs.append(stream(kind + b" /ColorSpace /DeviceGray", bytes((x * 3 + y) % 120 for y in range(h) for x in range(w))))
        objs.append(stream(kind + b" /ColorSpace /DeviceRGB /SMask %d 0 R" % len(objs), rgb))
        res += b" /XObject << /Im1 %d 0 R >>" % len(objs)
    if cmap is not None:
        rows = "\n".join("<%02X> <%s>" % (c, t.encode("utf-16-be").hex().upper()) for c, t in sorted(cmap.items()))
        objs.append(stream(b"", ("begincmap 1 begincodespacerange <00> <FF> endcodespacerange %d beginbfchar\n%s\nendbfchar endcmap" % (len(cmap), rows)).encode()))
        objs.append(b"<< /Type /FontDescriptor /FontName /AAAAAA+Joined /Flags 4 /FontBBox [0 -200 1000 800] /Ascent 800 /Descent -200 /ItalicAngle 0 /CapHeight 700 /StemV 80 >>")
        objs.append(b"<< /Type /Font /Subtype /TrueType /BaseFont /AAAAAA+Joined /FirstChar 0 /LastChar 255 /Widths [%s] /FontDescriptor %d 0 R /ToUnicode %d 0 R >>"
                    % (b" ".join([b"500"] * 256), len(objs), len(objs) - 1))
        res = res.replace(b"/F1 4 0 R", b"/F1 4 0 R /F2 %d 0 R" % len(objs))
    refs = []
    for f in fields:
        objs.append(b"<< /Type /Annot /Subtype /Widget " + f.encode("latin-1") + b" >>")
        refs.append(b"%d 0 R" % len(objs))
    objs[0] = b"<< /Type /Catalog /Pages 2 0 R %s>>" % (b"/AcroForm << /Fields [%s] /NeedAppearances true >> " % b" ".join(refs) if refs else b"")
    objs[2] = b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 5 0 R /Annots [%s] /Resources << %s >> >>" % (b" ".join(refs), res)
    out, at = b"%PDF-1.6\n", []
    for i, o in enumerate(objs, 1):
        at.append(len(out))
        out += b"%d 0 obj\n" % i + o + b"\nendobj\n"
    x = len(out)
    out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1) + b"".join(b"%010d 00000 n \n" % a for a in at)
    path.write_bytes(out + b"trailer << /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, x))


def text(x, y, t, size=11):
    return "BT /F1 %s Tf 1 0 0 1 %s %s Tm (%s) Tj ET" % (size, x, y, t.replace("(", "\\(").replace(")", "\\)"))


BODY = [text(60, 500 - 15 * i, "The review team reads every report and files it by the end of the week, line %d." % i) for i in range(12)]


class Case(unittest.TestCase):
    def both(self, content, flags="", **kw):
        out = []
        for native in (True, False):
            with self.subTest(native=native), tempfile.TemporaryDirectory(prefix="pdfrep_") as d:
                src, dst = Path(d) / "a.pdf", Path(d) / "a.md"
                pdf(src, content, **kw)
                env = dict(os.environ, ATPARSER_HEADING_MODEL="off", ATPARSER_HEADING_MODEL_KO="off", ATPARSER_PDF_WORKERS="1", ATPARSER_HCONV=flags)
                env.pop("ATPARSER_RS_OFF", None)
                if not native:
                    env["ATPARSER_RS"] = "0"
                r = subprocess.run([sys.executable, "-B", "-c", RUN, str(ROOT), str(src), d, str(dst)], env=env, capture_output=True, text=True)
                assert r.returncode == 0 and "Error" not in r.stderr and "panicked" not in r.stderr, r.stderr[-800:]
                out.append(dst.read_text())
        return out


ONE_COLOUR = (200, 60, b"\x00" * 36000)
PICTURE = (200, 60, bytes((x * 7 + y * 11 + c * 50) % 256 for y in range(60) for x in range(200) for c in range(3)))


class Shadows(Case):
    TITLE = "q 300 0 0 90 100 640 cm /Im1 Do Q\n%s\n" + text(60, 780, "Why the plan matters now", 24)
    SHAPE = "0.9 0.9 1 rg 100 643 298 88 re f 0 g"

    def page(self, shape):
        return "\n".join([self.TITLE % shape] + BODY)

    def test_shadow_behind_a_shape_is_no_picture(self):
        for md in self.both(self.page(self.SHAPE), image=ONE_COLOUR):
            self.assertNotIn("<figure", md)

    def test_one_colour_icon_without_a_shape_stays(self):
        for shape in ("", "0.9 0.9 1 rg 80 600 450 180 re f 0 g"):
            for md in self.both(self.page(shape), image=ONE_COLOUR):
                self.assertIn("<figure", md)

    def test_picture_on_a_shape_stays(self):
        for md in self.both(self.page(self.SHAPE), image=PICTURE):
            self.assertIn("<figure", md)

    def test_switch(self):
        for md in self.both(self.page(self.SHAPE), "-pdfshadow", image=ONE_COLOUR):
            self.assertIn("<figure", md)


def field(y, value="", kind="Tx", extra="", x=112):
    v = " /V (%s)" % value if value else ""
    return "/FT /%s /T (f%d) /Rect [%d %d %d %d] /F 4 /DA (/Helv 10 Tf 0 g)%s %s" % (kind, y, x, y - 3, x + 200, y + 11, v, extra)


class Forms(Case):
    LABELS = "\n".join([text(60, 700, "Applicant", 10), text(60, 670, "Company", 10), text(60, 640, "Agreed", 10)])

    def read(self, fields, content=None, flags=""):
        return self.both((content or self.LABELS) + "\n" + "\n".join(BODY), flags, fields=fields)

    def test_typed_values_stand_beside_their_labels(self):
        for md in self.read([field(700, "Philippa Dray"), field(670, "Bracken Supplies")]):
            self.assertRegex(md, r"Applicant[^A-Za-z]*(</td>\s*<t[dh]>)?\s*Philippa Dray")
            self.assertEqual(md.count("Bracken Supplies"), 1)

    def test_boxes(self):
        for md in self.read([field(700, kind="Btn", extra="/V /Yes /AS /Yes"), field(640, kind="Btn", extra="/V /Off /AS /Off")]):
            self.assertEqual((md.count("\u2611"), md.count("\u2610")), (1, 1))

    def test_value_that_the_page_prints_is_not_doubled(self):
        for md in self.read([field(700, "Philippa Dray")], self.LABELS + "\n" + text(114, 700, "Philippa Dray", 10)):
            self.assertEqual(md.count("Philippa Dray"), 1)

    def test_hidden_password_and_pushbutton_stay_out(self):
        hidden = field(700, "Secret one").replace("/F 4", "/F 2")
        for md in self.read([hidden, field(670, "Secret two", extra="/Ff 8192"), field(640, kind="Btn", extra="/Ff 65536")]):
            self.assertNotIn("Secret", md)
            self.assertNotIn("\u2610", md)

    def test_switch(self):
        for md in self.read([field(700, "Philippa Dray")], flags="-pdfforms"):
            self.assertNotIn("Philippa", md)


def joined(x, y, codes, actual=None, size=11):
    run = "BT /F2 %s Tf 1 0 0 1 %s %s Tm <%s> Tj ET" % (size, x, y, bytes(codes).hex())
    return run if actual is None else "/Span<</ActualText<FEFF%s>>> BDC %s EMC" % (actual.encode("utf-16-be").hex(), run)


class ActualText(Case):
    CMAP = {1: "Tha", 2: "e", 3: "p", 4: "r", 5: " ", 6: "3", 7: "8", 8: "0", 10: "x"}
    E, PAPER, AMOUNT = [1, 2], [3, 9, 3, 2, 4], [6, 9, 7, 8]

    def page(self, *runs):
        return "\n".join(list(runs) + BODY)

    def spans(self):
        return self.page(joined(60, 700, [1, 9], "Tha"), joined(90, 700, self.E, "The"), joined(130, 700, self.PAPER), joined(200, 700, self.AMOUNT))

    def test_spans_give_the_missing_letters_everywhere(self):
        for md in self.both(self.spans(), cmap=self.CMAP):
            self.assertRegex(md, r"Tha\s+The\s+paper\s+3a80")

    def test_learned_from_a_later_page_place(self):
        for md in self.both(self.page(joined(60, 700, self.PAPER), joined(130, 700, [1, 9], "Tha"), joined(160, 700, self.E, "The")), cmap=self.CMAP):
            self.assertRegex(md, r"paper\s+Tha\s+The")

    def test_a_long_span_and_a_mapped_letter_stay(self):
        line = joined(60, 700, [3, 2, 4, 3, 2, 4], "words")
        one = joined(130, 700, [10], "y")
        hyphen = joined(160, 700, [10], "\u00ad")
        for md in self.both(self.page(line, one, hyphen), cmap=self.CMAP):
            self.assertRegex(md, r"perper\s+x\s+x")
            self.assertNotIn("words", md)

    def test_switch(self):
        for md in self.both(self.spans(), "-pdfactualtext", cmap=self.CMAP):
            self.assertNotIn("paper", md)
            self.assertIn("Thae", md)


def glyphs(text, x, top, step=8):
    return [{"text": t, "x0": x + step * i, "x1": x + step * i + 5, "top": top, "bottom": top + 10, "size": 10, "upright": True, "fontname": "F"} for i, t in enumerate(text)]


class RowSplit(unittest.TestCase):
    def rows(self, right, on=True):
        sys.path.insert(0, str(ROOT))
        from atparser.formats.pdfparse import textlines
        textlines._ROWSPLIT[:] = [on]
        try:
            rows = textlines.build_rows(glyphs("abcdef", 0, 100) + glyphs("ghijkl", 4, 104.8) + right)
        finally:
            textlines._ROWSPLIT[:] = []
        return sorted("".join(c["text"] for c in r["chars"]) for r in rows)

    def test_figures_follow_the_lines_of_their_row(self):
        self.assertEqual(self.rows(glyphs("78", 200, 100, 6) + glyphs("68", 202, 104.8, 6)), ["68", "78", "abcdef", "ghijkl"])

    def test_a_label_between_the_two_lines_stays_one(self):
        self.assertIn("mid", self.rows(glyphs("mid", 200, 102.4)))

    def test_switch(self):
        self.assertIn("7688", self.rows(glyphs("78", 200, 100, 6) + glyphs("68", 202, 104.8, 6), on=False))


class FigureRows(unittest.TestCase):
    def setUp(self):
        sys.path.insert(0, str(ROOT))
        from atparser.formats.pdfparse import extract
        self.fig = extract._figure_line

    def test_a_line_of_figures(self):
        for t in ("Reeds 12 48 7.5", "1,204 36 0.4", "2024 (3.1) 17% -"):
            self.assertTrue(self.fig(t), t)

    def test_running_text_with_figures(self):
        for t in ("We read 12 reports in 2024 and filed 3 of them.", "In 2024 the team grew.", "12 48"):
            self.assertFalse(self.fig(t), t)

    def table(self):
        rules = "\n".join("60 %d m 300 %d l S" % (y, y) for y in (712, 694, 640))
        rows = [text(62, 698, "Site        Count        Share"), text(62, 678, "North        12        4.5"),
                text(62, 662, "1,204   7,331   8,002   9,117   4,410   2,208"), text(62, 646, "3,311   5,020   6,704   1,118   9,032   7,745")]
        return "\n".join([rules] + rows + BODY)

    def test_the_last_rows_stay_in_the_table(self):
        for native in ("1", "0"):
            with tempfile.TemporaryDirectory(prefix="pdfrep_") as d:
                src = Path(d) / "a.pdf"
                pdf(src, self.table())
                got = {}
                for flags in ("", "-pdffigrow"):
                    env = dict(os.environ, ATPARSER_HEADING_MODEL="off", ATPARSER_HEADING_MODEL_KO="off", ATPARSER_PDF_WORKERS="1", ATPARSER_HCONV=flags, ATPARSER_RS=native)
                    r = subprocess.run([sys.executable, "-B", "-c", RUN, str(ROOT), str(src), d, str(Path(d) / "a.md")], env=env, capture_output=True, text=True)
                    assert r.returncode == 0, r.stderr[-800:]
                    got[flags] = (Path(d) / "a.md").read_text()
                self.assertRegex(got[""], r"\| 3,311 \|")
                self.assertNotRegex(got["-pdffigrow"], r"\| 3,311 \|")


class FieldRows(Case):
    PAIRS = (("Subject", "CC 870"), ("Order", "QX-19"), ("Customer", "Pier 4"), ("Date", "3 May 2025"), ("Ship to", "30 days"))

    def head(self):
        out = [text(50, 770, "Work order", 22)]
        for i, (k, v) in enumerate(self.PAIRS):
            out += [text(250, 660 - 20 * i, k, 11), text(round(545 - 6.6 * len(v), 1), 660 - 20 * i, v, 11)]
        return out + [text(50, 520 - 14 * i, "the council reviews every request and writes back within ten days of it", 10) for i in range(4)]

    ROW = r"%s( +|</td>\s*<td>|</th>\s*<th>)%s\b"

    def test_label_and_value_lines_are_read_row_by_row(self):
        for md in self.both("\n".join(self.head()), font="Courier"):
            for k, v in self.PAIRS:
                self.assertRegex(md, self.ROW % (k, v))

    def test_two_columns_of_text_stay_columns(self):
        left = ["the council reviews every", "request and writes back to", "the applicant in ten days", "while the office keeps a", "record of each step", "taken by the staff"]
        right = ["a second column begins here", "with its own flow of words", "that runs down the page and", "has nothing to do with the", "column on the left side", "of this sheet"]
        t = [text(60, 700 - 14 * i, w, 10) for i, w in enumerate(left)] + [text(320, 700 - 14 * i, w, 10) for i, w in enumerate(right)]
        for md in self.both("\n".join(t)):
            self.assertLess(md.index("taken by the staff"), md.index("a second column"))

    def test_two_lists_flush_left_are_not_joined(self):
        t = [text(60, 700 - 20 * i, w, 10) for i, w in enumerate(("Apples", "Pears and plums", "Figs", "Quince"))]
        t += [text(300, 700 - 20 * i, w, 10) for i, w in enumerate(("Hammer", "Saw", "Spirit level", "Pliers"))]
        a = self.both("\n".join(t + BODY))
        self.assertEqual(a, self.both("\n".join(t + BODY), "-pdffieldrows"))

    def test_switch(self):
        for md in self.both("\n".join(self.head()), "-pdffieldrows", font="Courier"):
            self.assertNotRegex(md, self.ROW % self.PAIRS[0])


if __name__ == "__main__":
    unittest.main()
