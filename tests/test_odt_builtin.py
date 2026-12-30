"""Built-in styles of ODT files."""
import io
import os
import tempfile
import unittest
import zipfile

from atparser.formats.odf import OdfReader

NS = ('xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" '
      'xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0"')


def read(body, styles="", auto="", mime="text"):
    with tempfile.TemporaryDirectory() as d:
        f = os.path.join(d, "a.odt")
        with zipfile.ZipFile(f, "w") as z:
            z.writestr("mimetype", "application/vnd.oasis.opendocument." + mime)
            z.writestr("styles.xml", '<office:document-styles %s><office:styles>%s</office:styles></office:document-styles>' % (NS, styles))
            z.writestr("content.xml", '<office:document-content %s><office:automatic-styles>%s</office:automatic-styles><office:body><office:text>%s</office:text></office:body></office:document-content>' % (NS, auto, body))
        r = OdfReader(f)
        return r, [b for p in r.content.iter("{*}p") for b in r.para(p, _ctx())]


def _ctx():
    from atparser.formats.odf import Ctx
    return Ctx()


def p(style):
    return '<text:p text:style-name="%s">Plan for the harbour</text:p>' % style


class TestBuiltin(unittest.TestCase):
    def test_undefined_title_has_the_built_in_look_and_role(self):
        b = read(p("Title"))[1][0]
        self.assertEqual((b["style"]["size"], b["style"]["bold"], b.get("outline")), (28.0, True, 1))

    def test_automatic_style_over_an_undefined_subtitle(self):
        auto = '<style:style style:name="P1" style:family="paragraph" style:parent-style-name="Subtitle"/>'
        b = read(p("P1"), auto=auto)[1][0]
        self.assertEqual((b["style"]["size"], b["style"]["bold"], b.get("outline")), (18.0, False, None))

    def test_a_style_the_file_defines_keeps_its_look(self):
        st = '<style:style style:name="Title" style:family="paragraph"><style:text-properties fo:font-size="11pt"/></style:style>'
        b = read(p("Title"), styles=st)[1][0]
        self.assertEqual((b["style"]["size"], b["style"]["bold"]), (11.0, False))

    def test_other_names_stay_unknown(self):
        for name in ("Titel", "Heading_20_1", "MyTitle"):
            b = read(p(name))[1][0]
            self.assertEqual((b["style"]["size"], b.get("outline"), b.get("title_style")), (12.0, None, None), name)

    def test_not_in_presentations_or_sheets(self):
        for mime in ("presentation", "spreadsheet"):
            self.assertNotIn("Title", read("", mime=mime)[0].st.st)


if __name__ == "__main__":
    unittest.main()
