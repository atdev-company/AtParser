"""Rules for ODT files without heading styles."""
import io
import os
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import atparser  # noqa: E402
from atparser import structure as S  # noqa: E402

NS = " ".join('xmlns:%s="urn:oasis:names:tc:opendocument:xmlns:%s:1.0"' % (a, b) for a, b in (
    ("office", "office"), ("style", "style"), ("text", "text"), ("table", "table"), ("draw", "drawing"), ("meta", "meta"), ("fo", "xsl-fo-compatible")))
TEXT = "The office checked all entrances of the building in spring and replaced the worn parts before the summer season began for visitors."


def para(t, size=11, bold=False, al="start", h=0):
    tag = 'text:h text:outline-level="%d"' % h if h else "text:p"
    return '<%s text:style-name="P_%s"><text:span text:style-name="T%d%s">%s</text:span></%s>' % (tag, al, size, "b" if bold else "", t.replace("<", "&lt;"), tag.split()[0])


def box(*rows):
    return '<text:p text:style-name="P_start"><draw:frame text:anchor-type="as-char"><draw:text-box><table:table><table:table-column/>%s</table:table></draw:text-box></draw:frame></text:p>' % "".join(
        "<table:table-row><table:table-cell>%s</table:table-cell></table:table-row>" % r for r in rows)


def odt(path, body, generator):
    sty = "".join('<style:style style:name="T%d%s" style:family="text"><style:text-properties fo:font-size="%dpt" fo:font-weight="%s"/></style:style>' % (s, "b" if b else "", s, "bold" if b else "normal")
                  for s in range(8, 33) for b in (0, 1)) + "".join(
        '<style:style style:name="P_%s" style:family="paragraph"><style:paragraph-properties fo:text-align="%s"/></style:style>' % (a, a) for a in ("start", "center"))
    with zipfile.ZipFile(path, "w") as z:
        z.writestr("mimetype", "application/vnd.oasis.opendocument.text", zipfile.ZIP_STORED)
        z.writestr("META-INF/manifest.xml", '<?xml version="1.0"?><manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0"><manifest:file-entry manifest:full-path="/" '
                   'manifest:media-type="application/vnd.oasis.opendocument.text"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/></manifest:manifest>')
        z.writestr("meta.xml", '<?xml version="1.0"?><office:document-meta %s><office:meta><meta:generator>%s</meta:generator></office:meta></office:document-meta>' % (NS, generator))
        z.writestr("content.xml", '<?xml version="1.0"?><office:document-content %s><office:automatic-styles>%s</office:automatic-styles><office:body><office:text>%s</office:text></office:body>'
                   '</office:document-content>' % (NS, sty, body))
    return path


class Base(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.TemporaryDirectory()
        self.old = os.environ.get("ATPARSER_HCONV")

    def tearDown(self):
        self.d.cleanup()
        os.environ.pop("ATPARSER_HCONV", None)
        if self.old is not None:
            os.environ["ATPARSER_HCONV"] = self.old

    def md(self, body, generator="hwp/hangul/11, 0, 0, 1", off=""):
        os.environ["ATPARSER_HCONV"] = off
        return atparser.to_markdown(odt(os.path.join(self.d.name, "a.odt"), body, generator))


RELEASE = box(para("Spring check of all doors finished...", 22, True, "center") + para("first results of the survey", 22, False, "center"),
              para("- Two hundred doors in twelve buildings were checked", 14, False, "center") + para("Forty of them repaired at once -", 14, False, "center")
              + para("- Work goes on in autumn -", 14, False, "center")) + "".join(para(TEXT, 14) for _ in range(3)) + \
    para("< Results by building >", 14, True, "center") + para("○ main hall: 40 doors", 14) + para("○ library: 25 doors", 14) + para(TEXT, 14) + para("- End of document -", 14, False, "center")


class Odt(Base):
    def test_written_by_hangul(self):
        m = self.md(RELEASE)
        self.assertIn("# Spring check of all doors finished... first results of the survey\n", m)
        self.assertIn("## < Results by building >", m)
        self.assertIn("\\- Two hundred doors in twelve buildings were checked Forty of them repaired at once -\n\n\\- Work goes on in autumn -", m)
        self.assertNotIn("- End of document -\n- ", m)
        self.assertNotIn("\n- End of document", m)

    def test_switches(self):
        self.assertNotIn("\n# ", "\n" + self.md(RELEASE, off="-writerfam,-odtlooks"))
        self.assertIn("\n# ", "\n" + self.md(RELEASE, off="-writerfam"))
        self.assertIn("at once -\n- Work goes on in autumn -", self.md(RELEASE, off="+dashitem"))
        self.assertIn("checked\n\nForty of them", self.md(RELEASE, off="-dashwrap"))
        self.assertNotIn("finished... first", self.md(RELEASE, off="-titleell"))

    def test_word_processor_without_heading_styles(self):
        body = para("Guide for new wardens", 20, True) + para(TEXT) + para("Duties in the evening", 14, True) + para(TEXT) + para("Keys and doors", 14, True) + para(TEXT)
        m = self.md(body, "MicrosoftOffice/15.0 MicrosoftWord")
        self.assertIn("# Guide for new wardens", m)
        self.assertIn("## Duties in the evening", m)
        self.assertIn("## Keys and doors", m)
        self.assertNotIn("#", self.md(body, "MicrosoftOffice/15.0 MicrosoftWord", off="-odtlooks"))

    def test_unstyled_title_above_styled_sections(self):
        body = para("Guide for new wardens", 24, False) + para(TEXT) + "".join(para(t, 14, True, h=1) + para(TEXT) for t in ("Duties in the evening", "Keys and doors", "Reports"))
        self.assertIn("# Guide for new wardens", self.md(body, "LibreOffice/7.0"))

    def test_plain_text_gets_no_heading(self):
        self.assertNotIn("#", self.md("".join(para(TEXT, 12) for _ in range(5)) + para("With kind regards", 12)))


class Lines(unittest.TestCase):
    def p(self, text, size=14.0, bold=False, **k):
        return dict({"t": "p", "text": text, "role": "paragraph", "style": {"size": size, "bold": bold}, "pinfo": {"left": 0, "align": "CENTER", "style_name": ""}}, **k)

    def test_dash_wrap(self):
        j = lambda *x: [b["text"] for b in S._join_dash_wrap([self.p(t) if isinstance(t, str) else t for t in x])]  # noqa: E731
        self.assertEqual(j("- one half of it", "and the other -", "text"), ["- one half of it and the other -", "text"])
        self.assertEqual(j("- one half of it", self.p("(from 10 May) -", 12.0)), ["- one half of it (from 10 May) -"])
        for x in (("- a whole line -", "another one -"), ("- an item", "- a second item -"), ("- a sentence ends here.", "and this goes on -"), ("no dash", "but one here -"), ("- an item", "2. a number -"),
                  ("- an item", self.p("a title -", 22.0))):
            self.assertEqual(len(j(*x)), 2, x)

    def test_dash_items_stand_under_a_heading(self):
        def run(*b):
            b = list(b)
            S._dash_items(b)
            return [bool(x.get("_dashitem")) for x in b]
        h = self.p("A title", 20.0, role="heading", level=1)
        self.assertEqual(run(dict(h), self.p("- first -"), self.p("- open line"), self.p("- second -"), self.p(TEXT), self.p("- closing mark -")), [False, True, False, True, False, False])
        self.assertEqual(run(self.p("- before any title -"), dict(h), self.p("\u2014 End \u2014")), [False, False, False])

    def test_rows_of_figures(self):
        for t in ("Total 78,989 75,957 86,788 ** 84,235", "Sub total 392 392 392 378", "Cost \u00a340 \u00a352 (3) 12.5%", "Average 1 2 - 4"):
            self.assertTrue(S._NUMROW.match(t), t)
        for t in ("Results 2024", "Phase 2 2025 plan", "Opening 12. 3. 2026.", "Room 1 2", "2024 2025 2026", "Section 4 5 6 and annexes"):
            self.assertFalse(S._NUMROW.match(t), t)

    def test_title_above_declared_headings(self):
        def c(text, size, lvl=None, **k):
            return dict(self.p(text, size), **({"_authlv": lvl} if lvl else {}), **k)
        summary, title, find = c("Summary", 16.0, 1), c("Reading for all", 26.0), c("Findings", 16.0, 1)
        t = S._undeclared_title
        self.assertIs(t([summary, title, find], [summary, title, self.p(TEXT, 12.0), find], 12.0), title)
        self.assertIsNone(t([summary, title, find], [summary, self.p(TEXT * 2, 12.0), title, find], 12.0))
        self.assertIsNone(t([summary, title, dict(title), find], [summary, title, find], 12.0))
        self.assertIsNone(t([summary, dict(title, style={"size": 17.0}), find], [summary, find], 12.0))
        self.assertIsNone(t([dict(summary, is_title=True), title, find], [summary, title, find], 12.0))


class Buttons(Base):
    def test_text(self):
        from atparser.formats.docx import button_text
        self.assertEqual(button_text(" MACROBUTTON  NoMacro [click and type the name] "), "[click and type the name]")
        self.assertEqual(button_text(' MACROBUTTON  AcceptAll "[your name]" '), "[your name]")
        self.assertEqual(button_text(" HYPERLINK \"x\" "), "")

    def test_doc_is_read_natively(self):
        from atparser.formats import doc_native as D
        f = os.path.join(self.d.name, "x.doc")
        for data, want in ((b"\xd0\xcf .. MACROBUTTON x [name] ..", True), (b"\xd0\xcf .. " + "MACROBUTTON x".encode("utf-16-le"), True), (b"\xd0\xcf text", False)):
            with open(f, "wb") as fh:
                fh.write(data)
            self.assertIs(D.has_button(f), want)
        os.environ["ATPARSER_HCONV"] = "-fldbutton"
        with open(f, "wb") as fh:
            fh.write(b"MACROBUTTON")
        self.assertFalse(D.has_button(f))
        self.assertFalse(D.has_button(os.path.join(self.d.name, "none.doc")))
        self.assertTrue(callable(D.read_py) and callable(D.read))

    def test_files(self):
        W = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
        r = lambda x: "<w:r>%s</w:r>" % x  # noqa: E731
        body = "<w:p>%s</w:p>" % (r("<w:t xml:space=\"preserve\">Name: </w:t>") + r('<w:fldChar w:fldCharType="begin"/>') + r("<w:instrText> MACROBUTTON NoMacro [type the name] </w:instrText>")
                                  + r('<w:fldChar w:fldCharType="end"/>') + r("<w:t xml:space=\"preserve\"> (block letters)</w:t>"))
        f = os.path.join(self.d.name, "a.docx")
        with zipfile.ZipFile(f, "w") as z:
            z.writestr("[Content_Types].xml", '<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-'
                       'package.relationships+xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>')
            z.writestr("_rels/.rels", '<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/'
                       'officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>')
            z.writestr("word/document.xml", '<?xml version="1.0"?><w:document %s><w:body>%s</w:body></w:document>' % (W, body))
        self.assertIn("Name: [type the name] (block letters)", atparser.to_markdown(f))
        g = os.path.join(self.d.name, "a.rtf")
        with open(g, "w") as fh:
            fh.write(r"{\rtf1\ansi Name: {\field{\*\fldinst MACROBUTTON NoMacro [type the name]}{\fldrslt }} (block letters)\par}")
        self.assertIn("[type the name]", atparser.to_markdown(g))
        os.environ["ATPARSER_HCONV"] = "-fldbutton"
        self.assertNotIn("[type the name]", atparser.to_markdown(f) + atparser.to_markdown(g))


if __name__ == "__main__":
    unittest.main()
