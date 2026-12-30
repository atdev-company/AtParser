"""Declared headings across readers."""
import contextlib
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

BODY = "This sentence is ordinary body text of the paragraph and it ends with a full stop."


def run(data, ext, mode="w"):
    with tempfile.TemporaryDirectory() as d:
        f = os.path.join(d, "t." + ext)
        if isinstance(data, str):
            data = data.encode("utf8")
        with open(f, "wb") as fh:
            fh.write(data)
        out = os.path.join(d, "o")
        os.makedirs(out)
        with contextlib.redirect_stdout(io.StringIO()):
            convert(f, out)
        return (Path(out) / "t.md").read_text(encoding="utf8")


def heads(md):
    return [(len(m.group(1)), m.group(2).strip()) for m in re.finditer(r"^(#{1,6})\s+(.*)$", md, re.M)]


RTF_HEAD = (r"{\rtf1\ansi\deff0{\fonttbl{\f0 Arial;}}{\stylesheet{\s0 Normal;}"
            r"{\s1\outlinelevel0\b\fs36 heading 1;}{\s3\outlinelevel2\b\fs28 heading 3;}"
            r"{\s4\sbasedon3\b\fs28 Chapter Head;}"
            r"{\s5\outlinelevel3\b\fs26 Own Outline;}}")


def rp(text, style=None, bold=False, size=None, ol=None):
    c = (r"\s%d" % style if style else "") + (r"\outlinelevel%d" % ol if ol is not None else "") + (r"\b" if bold else "") + (r"\fs%d" % size if size else "")
    return r"\pard\plain%s %s\par" % (c, text) + "\n"


def rtf(*paras):
    return RTF_HEAD + "\n" + "".join(paras) + "}"


class TestRtf(unittest.TestCase):
    def test_levels_chain_and_decoys(self):
        md = run(rtf(rp("Main Title", 1), rp(BODY), rp("Remarks:", bold=True), rp(BODY),
                     rp("Deep section", 3), rp(BODY), rp("Chapter style", 4), rp(BODY),
                     rp("Direct outline", ol=4, bold=True, size=26), rp(BODY),
                     rp("Jane Roe, Director", bold=True, size=34)), "rtf")
        self.assertEqual(heads(md), [(1, "Main Title"), (3, "Deep section"), (3, "Chapter style"), (5, "Direct outline")])

    def test_no_declaration_keeps_the_guesses(self):
        md = run(rtf(rp("Quarterly Summary", bold=True, size=34), rp(BODY), rp(BODY), rp("Findings", bold=True, size=28), rp(BODY), rp(BODY)), "rtf")
        self.assertGreaterEqual(len(heads(md)), 1)

    def test_minor_declaration_keeps_the_guesses(self):
        secs = []
        for t in ("Background", "Method", "Results", "Discussion"):
            secs += [rp(t, bold=True, size=28), rp(BODY), rp(BODY)]
        md = run(rtf(rp("Main Title", 1), rp("Subtitle Line", 3), rp(BODY), *secs), "rtf")
        self.assertEqual({t for _, t in heads(md)}, {"Main Title", "Subtitle Line", "Background", "Method", "Results", "Discussion"})

    def test_major_declaration_still_wins(self):
        md = run(rtf(rp("Main Title", 1), rp(BODY), rp("Part A", 3), rp(BODY), rp("Part B", 3), rp(BODY), rp("Part C", 3), rp(BODY),
                     rp("Remarks:", bold=True, size=28), rp(BODY)), "rtf")
        self.assertEqual([t for _, t in heads(md)], ["Main Title", "Part A", "Part B", "Part C"])

    def test_declaration_on_running_text_declares_nothing(self):
        sent = lambda n: "Sentence number %d of the body, which goes on for a while and ends here." % n  # noqa: E731
        md = run(rtf(rp("Quarterly Summary", bold=True, size=34), rp(sent(1), 3), rp(sent(2), 3), rp(sent(3), 3), rp(BODY),
                     rp("Findings", bold=True, size=28), rp(BODY)), "rtf")
        self.assertIn("Quarterly Summary", [t for _, t in heads(md)])


ODT_NS = ('xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" '
          'xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"')


def odt(*items, styles=""):
    content = ('<?xml version="1.0" encoding="UTF-8"?><office:document-content %s office:version="1.2"><office:automatic-styles>'
               '<style:style style:name="Big" style:family="paragraph"><style:text-properties fo:font-weight="bold" fo:font-size="17pt"/></style:style>'
               '<style:style style:name="Strong" style:family="paragraph"><style:text-properties fo:font-weight="bold"/></style:style>'
               '</office:automatic-styles><office:body><office:text>%s</office:text></office:body></office:document-content>' % (ODT_NS, "".join(items)))
    stylesxml = ('<?xml version="1.0" encoding="UTF-8"?><office:document-styles %s office:version="1.2"><office:styles>'
                 '<style:style style:name="Standard" style:family="paragraph"/>'
                 '<style:style style:name="Chapter" style:family="paragraph" style:default-outline-level="3"><style:text-properties fo:font-weight="bold" fo:font-size="14pt"/></style:style>'
                 '%s</office:styles></office:document-styles>' % (ODT_NS, styles))
    b = io.BytesIO()
    with zipfile.ZipFile(b, "w") as z:
        z.writestr("mimetype", "application/vnd.oasis.opendocument.text")
        z.writestr("META-INF/manifest.xml", '<?xml version="1.0"?><manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0"/>')
        z.writestr("content.xml", content)
        z.writestr("styles.xml", stylesxml)
    return b.getvalue()


def oh(text, lv):
    return '<text:h text:outline-level="%d">%s</text:h>' % (lv, text)


def op(text, style=None):
    return '<text:p%s>%s</text:p>' % (' text:style-name="%s"' % style if style else "", text)


class TestOdt(unittest.TestCase):
    def test_levels_kept_and_look_ignored(self):
        md = run(odt(oh("Main Title", 1), op(BODY), op("Remarks:", "Strong"), op(BODY), oh("Deep section", 3), op(BODY),
                     op("Style outline", "Chapter"), op(BODY), op("Jane Roe, Director", "Big")), "odt")
        self.assertEqual(heads(md), [(1, "Main Title"), (3, "Deep section"), (3, "Style outline")])

    def test_skip_is_not_closed(self):
        md = run(odt(oh("Top", 1), op(BODY), oh("Deep", 5), op(BODY), oh("Deeper", 6), op(BODY)), "odt")
        self.assertEqual(heads(md), [(1, "Top"), (5, "Deep"), (6, "Deeper")])


HP_NS = ('xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph" xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section" '
         'xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head" xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core" '
         'xmlns:opf="http://www.idpf.org/2007/opf/"')


def hwpx(*paras):
    char = lambda i, h, b: '<hh:charPr id="%d" height="%d">%s</hh:charPr>' % (i, h, "<hh:bold/>" if b else "")  # noqa: E731
    parap = lambda i, t, lv: '<hh:paraPr id="%d"><hh:align horizontal="LEFT"/><hh:heading type="%s" idRef="0" level="%d"/></hh:paraPr>' % (i, t, lv)  # noqa: E731
    header = ('<?xml version="1.0" encoding="UTF-8"?><hh:head %s><hh:refList><hh:charProperties>%s%s%s</hh:charProperties>'
              '<hh:paraProperties>%s%s%s%s</hh:paraProperties><hh:styles>'
              '<hh:style id="0" type="PARA" name="바탕글" engName="Normal" paraPrIDRef="0" charPrIDRef="0"/>'
              '<hh:style id="1" type="PARA" name="개요 1" engName="Outline 1" paraPrIDRef="1" charPrIDRef="1"/>'
              '<hh:style id="3" type="PARA" name="개요 3" engName="Outline 3" paraPrIDRef="3" charPrIDRef="1"/>'
              '</hh:styles></hh:refList></hh:head>'
              % (HP_NS, char(0, 1000, False), char(1, 1400, True), char(2, 1700, True),
                 parap(0, "NONE", 0), parap(1, "OUTLINE", 0), parap(2, "OUTLINE", 1), parap(3, "OUTLINE", 2)))
    sec = '<?xml version="1.0" encoding="UTF-8"?><hs:sec %s>%s</hs:sec>' % (HP_NS, "".join(paras))
    hpf = ('<?xml version="1.0" encoding="UTF-8"?><opf:package %s><opf:manifest><opf:item id="header" href="Contents/header.xml" media-type="application/xml"/>'
           '<opf:item id="section0" href="Contents/section0.xml" media-type="application/xml"/></opf:manifest>'
           '<opf:spine><opf:itemref idref="header"/><opf:itemref idref="section0"/></opf:spine></opf:package>' % HP_NS)
    b = io.BytesIO()
    with zipfile.ZipFile(b, "w") as z:
        z.writestr("mimetype", "application/hwp+zip")
        z.writestr("Contents/content.hpf", hpf)
        z.writestr("Contents/header.xml", header)
        z.writestr("Contents/section0.xml", sec)
    return b.getvalue()


def hp(text, para=0, style=0, char=0):
    return ('<hp:p id="1" paraPrIDRef="%d" styleIDRef="%d"><hp:run charPrIDRef="%d"><hp:t>%s</hp:t></hp:run></hp:p>' % (para, style, char, text))


class TestHwpx(unittest.TestCase):
    def test_levels_styles_and_decoys(self):
        md = run(hwpx(hp("Main Title", 1, 1, 1), hp(BODY), hp("참고 사항:", char=1), hp(BODY),
                      hp("Deep section", 3, 3, 1), hp(BODY),
                      hp("Direct outline two", 2, 0, 1), hp(BODY),
                      hp("Jane Roe, Director", char=2)), "hwpx")
        self.assertEqual(heads(md), [(1, "Main Title"), (3, "Deep section"), (2, "Direct outline two")])

    def test_outline_on_ordinary_sentences_declares_nothing(self):
        sent = lambda n: "Sentence number %d of the body, which goes on for a while and ends here." % n  # noqa: E731
        md = run(hwpx(hp("Quarterly Summary", char=2), hp(sent(1), 1, 1, 1), hp(sent(2), 1, 1, 1), hp(sent(3), 1, 1, 1), hp(BODY),
                      hp("Findings", char=1), hp(BODY)), "hwpx")
        self.assertIn("Quarterly Summary", [t for _, t in heads(md)])


if __name__ == "__main__":
    unittest.main()
