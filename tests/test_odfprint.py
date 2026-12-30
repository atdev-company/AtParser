"""Print preparation of ODT files."""
import io
import os
import re
import tempfile
import unittest
import zipfile
from pathlib import Path

from atparser.formats import odf
from atparser.mopd import odfprint, render

NS = ('xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" '
      'xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:meta="urn:oasis:names:tc:opendocument:xmlns:meta:1.0" '
      'xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"')
STYLES = ('<style:style style:name="Low" style:family="paragraph"><style:paragraph-properties fo:line-height="60%"/><style:text-properties style:text-line-through-style="solid"/></style:style>'
          '<style:style style:name="LowText" style:family="paragraph"><style:paragraph-properties fo:line-height="80%"/></style:style>'
          '<style:style style:name="Gone" style:family="text"><style:text-properties style:text-line-through-style="solid" style:text-line-through-type="single"/></style:style>')
BOX = '<draw:frame text:anchor-type="%s"><draw:text-box><text:p>in the box</text:p></draw:text-box></draw:frame>'
BODY = '<text:p text:style-name="Low">' + BOX % "as-char" + '</text:p><text:p text:style-name="LowText">text</text:p><text:p>' + BOX % "paragraph" + '</text:p>'


def odt(path, writer, body=BODY, styles=STYLES):
    with zipfile.ZipFile(path, "w") as z:
        z.writestr("mimetype", "application/vnd.oasis.opendocument.text")
        z.writestr("meta.xml", '<office:document-meta %s><office:meta><meta:generator>%s</meta:generator></office:meta></office:document-meta>' % (NS, writer))
        z.writestr("styles.xml", '<office:document-styles %s/>' % NS)
        z.writestr("content.xml", '<office:document-content %s><office:automatic-styles>%s</office:automatic-styles><office:body><office:text>%s</office:text></office:body></office:document-content>' % (NS, styles, body))
    return Path(path).read_bytes()


def content(path):
    with zipfile.ZipFile(path) as z:
        return z.read("content.xml").decode()


class TestHeavyFaces(unittest.TestCase):
    def test_off_by_default_and_heavy_faces_with_the_switch(self):
        blocks = lambda: [{"t": "p", "style": {"bold": False, "font": "HY\ud5e4\ub4dc\ub77c\uc778M"}}, {"t": "p", "style": {"bold": False, "font": "Batang"}}]  # noqa: E731
        old = os.environ.get("ATPARSER_HCONV")
        try:
            for switch, bold in (("", [False, False]), ("+odtheavy", [True, False])):
                os.environ["ATPARSER_HCONV"] = switch
                b = blocks()
                odf._weigh(b)
                self.assertEqual([x["style"]["bold"] for x in b], bold)
        finally:
            os.environ.pop("ATPARSER_HCONV", None)
            if old is not None:
                os.environ["ATPARSER_HCONV"] = old


class TestRepair(unittest.TestCase):
    def test_file_of_the_hangul_word_processor(self):
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "a.odt")
            odt(f, "Hwp/9.0")
            self.assertTrue(odfprint.repair(f))
            s = content(f)
            style = {m[1]: m[2] for m in re.finditer(r'<style:style style:name="(\w+)"(.*?)</style:style>', s)}
            self.assertIn('text-line-through-style="none"', style["Low"])
            self.assertIn('text-line-through-style="solid"', style["Gone"])
            self.assertIn('line-height="100%"', style["Low"])
            self.assertIn('line-height="80%"', style["LowText"])
            frames = re.findall(r"<draw:frame[^>]*>", s)
            self.assertEqual(["may-break-between-pages" in x for x in frames], [False, True])
            self.assertEqual(s.count("in the box"), 2)
            self.assertFalse(odfprint.repair(f))

    def test_picture_in_a_low_line(self):
        body = '<text:p text:style-name="Low"><draw:frame text:anchor-type="as-char"><draw:image/></draw:frame></text:p>'
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "a.odt")
            odt(f, "Hwp/9.0", body)
            self.assertTrue(odfprint.repair(f))
            self.assertIn('line-height="100%"', content(f))

    def test_box_in_the_line_above_an_anchored_box(self):
        box = '<draw:frame text:anchor-type="%s"%s><draw:text-box><text:p>%s</text:p></draw:text-box></draw:frame>'
        body = ('<text:p text:style-name="LowText"><text:span>' + box % ("paragraph", ' svg:y="1.5cm"', "part") + box % ("as-char", "", "bar") + 'words</text:span></text:p>'
                + '<text:p>' + box % ("paragraph", ' svg:y="0cm"', "beside") + box % ("as-char", "", "stays") + '</text:p>')
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "a.odt")
            odt(f, "Hwp/9.0", body)
            self.assertTrue(odfprint.repair(f))
            s = content(f)
            self.assertRegex(s, r'<text:p text:style-name="LowText"><draw:frame text:anchor-type="as-char"><draw:text-box><text:p>bar</text:p></draw:text-box></draw:frame></text:p><text:p text:style-name="LowText"><text:span><draw:frame')
            self.assertIn("words</text:span>", s)
            self.assertEqual(s.count("stays"), 1)
            self.assertNotRegex(s, r"<text:p><draw:frame text:anchor-type=\"as-char\"><draw:text-box><text:p>stays")
            self.assertFalse(odfprint.repair(f))

    def test_pictures_in_a_drawn_rectangle(self):
        pic = '<draw:rect text:anchor-type="%s" draw:style-name="gr1" svg:width="17cm" svg:height="1.2cm"><text:p>%s</text:p></draw:rect>'
        body = "<text:p>" + pic % ("as-char", '<draw:frame text:anchor-type="as-char"><draw:image/></draw:frame>') + pic % ("as-char", "letters") + pic % ("page", "<draw:frame><draw:image/></draw:frame>") + "</text:p>"
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "a.odt")
            odt(f, "Hwp/9.0", body, '<style:style style:name="gr1" style:family="graphic"/>')
            self.assertTrue(odfprint.repair(f))
            s = content(f)
            self.assertEqual(s.count("<draw:rect"), 2)
            self.assertRegex(s, r'<draw:frame text:anchor-type="as-char" draw:style-name="gr1" svg:width="17cm"><draw:text-box fo:min-height="1.2cm"><text:p><draw:frame')
            self.assertIn('style:parent-style-name="Frame"', s)
            self.assertFalse(odfprint.repair(f))

    def test_table_of_no_width(self):
        sty = lambda n, fam, pr: '<style:style style:name="%s" style:family="%s"><style:%s-properties %s/></style:style>' % (n, fam, fam, pr)  # noqa: E731
        styles = (sty("T1", "table", 'style:width="0in" fo:margin-left="-0.01in"') + sty("T2", "table", 'style:width="3in"') + sty("T3", "table", 'style:width="0in"') + sty("T4", "table", 'style:rel-width="100%" style:width="0in"')
                  + sty("C1", "table-column", 'style:column-width="1.5in"') + sty("C2", "table-column", 'style:column-width="2.54cm"') + sty("C0", "table-column", ""))
        table = lambda name, cols, cell="x": '<table:table table:style-name="%s">%s<table:table-row><table:table-cell><text:p>%s</text:p></table:table-cell></table:table-row></table:table>' % (  # noqa: E731
            name, "".join('<table:table-column table:style-name="%s"%s/>' % (c, ' table:number-columns-repeated="%d"' % n if n > 1 else "") for c, n in cols), cell)
        inner = '</text:p>' + table("T2", [("C1", 9)]) + '<text:p>'
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "a.odt")
            odt(f, "MicrosoftOffice/15.0 MicrosoftWord", table("T1", [("C1", 2), ("C2", 1)], inner) + table("T3", [("C0", 2)]) + table("T4", [("C1", 1)]), styles)
            self.assertTrue(odfprint.repair(f))
            w = dict(re.findall(r'style:name="(T\d)" style:family="table"><style:table-properties[^>]*?style:width="([^"]*)"', content(f)))
            self.assertEqual(w, {"T1": "288.00pt", "T2": "3in", "T3": "0in", "T4": "0in"})
            self.assertFalse(odfprint.repair(f))

    def test_indent_without_room(self):
        par = lambda n, pr, up="": '<style:style style:name="%s" style:family="paragraph"%s><style:paragraph-properties %s/></style:style>' % (n, ' style:parent-style-name="%s"' % up if up else "", pr)  # noqa: E731
        styles = (par("Head", 'fo:margin-left="7.09in"') + par("P1", 'fo:margin-right="0.79in"', "Head") + par("P2", 'fo:margin-left="0.5in"', "Head") + par("P3", 'fo:margin-left="4in"')
                  + '<style:page-layout style:name="PL"><style:page-layout-properties fo:page-width="8.27in" fo:margin-left="0.79in" fo:margin-right="0.79in"/></style:page-layout>')
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "a.odt")
            odt(f, "MicrosoftOffice/15.0 MicrosoftWord", "".join('<text:p text:style-name="P%d">text</text:p>' % n for n in (1, 2, 3)), styles)
            self.assertTrue(odfprint.repair(f))
            s = content(f)
            left = {n: re.findall(r'fo:margin-left="([^"]*)"', b) for n, b in re.findall(r'<style:style style:name="(\w+)"(.*?)</style:style>', s)}
            self.assertEqual(left, {"Head": ["7.09in"], "P1": ["0pt"], "P2": ["0.5in"], "P3": ["4in"]})
            self.assertIn('fo:margin-right="0.79in"', s)
            self.assertFalse(odfprint.repair(f))

    def test_other_writers_and_broken_files_stay(self):
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "a.odt")
            raw = odt(f, "LibreOffice/24.2$Linux")
            self.assertFalse(odfprint.repair(f))
            self.assertEqual(Path(f).read_bytes(), raw)
            for bad in (b"no archive", raw[:200]):
                Path(f).write_bytes(bad)
                self.assertFalse(odfprint.repair(f))
                self.assertEqual(Path(f).read_bytes(), bad)
            self.assertEqual(os.listdir(d), ["a.odt"])

    def test_only_the_copy_is_changed(self):
        with tempfile.TemporaryDirectory() as d:
            f, tool, work = os.path.join(d, "a.odt"), os.path.join(d, "printer"), Path(d) / "work"
            raw = odt(f, "Hancom Office")
            work.mkdir()
            Path(tool).write_text('#!/bin/sh\nfor a; do last=$a; done\ncp "$last" "%s/source.pdf"\n' % work)
            os.chmod(tool, 0o755)
            out = render.export(f, "odt", work, binary=tool)
            self.assertIn('line-height="100%"', content(io.BytesIO(out.read_bytes())))
            self.assertEqual(Path(f).read_bytes(), raw)


if __name__ == "__main__":
    unittest.main()
