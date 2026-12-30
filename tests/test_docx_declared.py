"""Declared headings of DOCX files."""
import io
import os
import re
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

os.environ.setdefault("ATPARSER_HEADING_MODEL", "off")
os.environ.setdefault("ATPARSER_HEADING_MODEL_KO", "off")
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from atparser.convert import convert  # noqa: E402

W = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
CT = ('<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
      '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
      '<Default Extension="xml" ContentType="application/xml"/>'
      '<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>'
      '<Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>'
      '<Override PartName="/word/numbering.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml"/></Types>')
RELS = ('<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
        '<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>')
DRELS = ('<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
         '<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>'
         '<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering" Target="numbering.xml"/></Relationships>')


def _st(sid, name, based=None, ppr="", rpr=""):
    return ('<w:style w:type="paragraph" w:styleId="%s"><w:name w:val="%s"/>%s<w:pPr>%s</w:pPr><w:rPr>%s</w:rPr></w:style>'
            % (sid, name, '<w:basedOn w:val="%s"/>' % based if based else "", ppr, rpr))


STYLES = ('<?xml version="1.0" encoding="UTF-8"?><w:styles %s><w:docDefaults><w:rPrDefault><w:rPr><w:sz w:val="22"/></w:rPr></w:rPrDefault></w:docDefaults>' % W
          + '<w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/></w:style>'
          + "".join(_st("Heading%d" % n, "heading %d" % n, "Normal", '<w:outlineLvl w:val="%d"/>' % (n - 1), "<w:b/><w:sz w:val=\"%d\"/>" % (36 - 2 * n)) for n in range(1, 7))
          + _st("Sec", "Section Head", "Heading2")
          + _st("Out3", "Outline Three", "Normal", '<w:outlineLvl w:val="2"/>', "<w:b/>")
          + _st("LB", "List Bullet", "Normal", '<w:numPr><w:numId w:val="1"/></w:numPr>')
          + _st("LB2", "List Bullet 2", "Normal", '<w:numPr><w:numId w:val="2"/></w:numPr>')
          + '</w:styles>')
NUM = ('<?xml version="1.0" encoding="UTF-8"?><w:numbering %s>' % W
       + '<w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="bullet"/><w:lvlText w:val="-"/><w:pPr><w:ind w:left="360" w:hanging="360"/></w:pPr></w:lvl></w:abstractNum>'
       + '<w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="bullet"/><w:lvlText w:val="-"/><w:pPr><w:ind w:left="720" w:hanging="360"/></w:pPr></w:lvl></w:abstractNum>'
       + '<w:abstractNum w:abstractNumId="2"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/><w:lvlText w:val="%1."/><w:pPr><w:ind w:left="360" w:hanging="360"/></w:pPr></w:lvl>'
       + '<w:lvl w:ilvl="1"><w:start w:val="1"/><w:numFmt w:val="lowerLetter"/><w:lvlText w:val="%2)"/><w:pPr><w:ind w:left="720" w:hanging="360"/></w:pPr></w:lvl></w:abstractNum>'
       + '<w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num><w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num><w:num w:numId="3"><w:abstractNumId w:val="2"/></w:num>'
       + '</w:numbering>')


def p(text, style=None, ol=None, bold=False, size=None, jc=None, num=None):
    ppr = ""
    if style:
        ppr += '<w:pStyle w:val="%s"/>' % style
    if num:
        ppr += '<w:numPr><w:ilvl w:val="%d"/><w:numId w:val="%d"/></w:numPr>' % (num[1], num[0])
    if ol is not None:
        ppr += '<w:outlineLvl w:val="%d"/>' % ol
    if jc:
        ppr += '<w:jc w:val="%s"/>' % jc
    rpr = ("<w:b/>" if bold else "") + ('<w:sz w:val="%d"/>' % size if size else "")
    return "<w:p><w:pPr>%s</w:pPr><w:r><w:rPr>%s</w:rPr><w:t xml:space=\"preserve\">%s</w:t></w:r></w:p>" % (ppr, rpr, text)


def body(*paras):
    return "".join(paras)


BODY = "This sentence is ordinary body text of the paragraph and it ends with a full stop."


def md_of(xml_body, name="t"):
    doc = '<?xml version="1.0" encoding="UTF-8"?><w:document %s><w:body>%s</w:body></w:document>' % (W, xml_body)
    with tempfile.TemporaryDirectory() as d:
        f = os.path.join(d, name + ".docx")
        with zipfile.ZipFile(f, "w", zipfile.ZIP_DEFLATED) as z:
            z.writestr("[Content_Types].xml", CT)
            z.writestr("_rels/.rels", RELS)
            z.writestr("word/_rels/document.xml.rels", DRELS)
            z.writestr("word/document.xml", doc)
            z.writestr("word/styles.xml", STYLES)
            z.writestr("word/numbering.xml", NUM)
        out = os.path.join(d, "o")
        os.makedirs(out)
        import contextlib
        with contextlib.redirect_stdout(io.StringIO()):
            convert(f, out)
        return (Path(out) / (name + ".md")).read_text(encoding="utf8")


def heads(md):
    return [(len(m.group(1)), m.group(2).strip()) for m in re.finditer(r"^(#{1,6})\s+(.*)$", md, re.M)]


class TestDeclared(unittest.TestCase):
    def test_levels_kept_and_look_ignored(self):
        md = md_of(body(p("Main Title", "Heading1"), p(BODY),
                        p("Remarks:", bold=True), p(BODY),
                        p("Scope of work", "Heading3"), p(BODY),
                        p("Annex part", "Heading2"), p(BODY),
                        p("Jane Roe, Director", bold=True, size=34, jc="center")))
        self.assertEqual(heads(md), [(1, "Main Title"), (3, "Scope of work"), (2, "Annex part")])

    def test_custom_style_and_style_outline_and_paragraph_outline(self):
        md = md_of(body(p("Top", "Heading1"), p(BODY), p("Based on two", "Sec"), p(BODY),
                        p("Style outline three", "Out3"), p(BODY), p("Direct outline four", ol=3, bold=True), p(BODY)))
        self.assertEqual(heads(md), [(1, "Top"), (2, "Based on two"), (3, "Style outline three"), (4, "Direct outline four")])

    def test_deep_skip_is_not_renumbered(self):
        md = md_of(body(p("Top", "Heading1"), p(BODY), p("Deep", "Heading5"), p(BODY), p("Deeper", "Heading6"), p(BODY)))
        self.assertEqual(heads(md), [(1, "Top"), (5, "Deep"), (6, "Deeper")])

    def test_no_declared_headings_keeps_the_guesses(self):
        md = md_of(body(p("Quarterly Summary", bold=True, size=34), p(BODY), p(BODY),
                        p("Findings", bold=True, size=28), p(BODY), p(BODY)))
        self.assertGreaterEqual(len(heads(md)), 1)

    def test_title_merge_guess_does_not_touch_text(self):
        md = md_of(body(p("Main Title", "Heading1"), p("- End of notes -", bold=True, size=34, jc="center"),
                        p("EXAMPLE OFFICE", bold=True, size=34, jc="center"), p("Section", "Heading2"), p(BODY)))
        self.assertIn("EXAMPLE OFFICE", md)
        self.assertNotIn("End of notes - EXAMPLE OFFICE", md)


class TestContentControl(unittest.TestCase):
    def sdt(self, plc):
        return ('<w:sdt><w:sdtPr>%s</w:sdtPr><w:sdtContent>%s%s</w:sdtContent></w:sdt>' % (plc, p("Inside the control", "Heading2"), p("Control body text sits here.")))

    def test_showing_placeholder_off_keeps_content(self):
        for v in ('<w:showingPlcHdr w:val="0"/>', '<w:showingPlcHdr w:val="false"/>'):
            md = md_of(body(p("Top", "Heading1"), p(BODY), self.sdt(v), p("Next", "Heading2"), p(BODY)))
            self.assertEqual(heads(md), [(1, "Top"), (2, "Inside the control"), (2, "Next")], v)
            self.assertIn("Control body text sits here.", md)

    def test_placeholder_on_is_dropped(self):
        for v in ("<w:showingPlcHdr/>", '<w:showingPlcHdr w:val="1"/>'):
            md = md_of(body(p("Top", "Heading1"), p(BODY), self.sdt(v), p("Next", "Heading2"), p(BODY)))
            self.assertNotIn("Control body text", md, v)


class TestLists(unittest.TestCase):
    def test_lone_lettered_numbered_item_is_a_list_item(self):
        md = md_of(body(p("T", "Heading1"), p("First item here", num=(3, 0)), p("Sub item alone", num=(3, 1)), p("Second item here", num=(3, 0))))
        self.assertIn("  - a) Sub item alone", md)

    def test_list_style_named_with_a_depth(self):
        md = md_of(body(p("T", "Heading1"), p("Parent one", "LB"), p("Child one", "LB2"), p("Child two", "LB2"), p("Parent two", "LB")))
        self.assertIn("- Parent one\n  - Child one\n  - Child two\n- Parent two", md)


if __name__ == "__main__":
    unittest.main()
