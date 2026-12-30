"""Typed slide dates."""
import os
import tempfile
import unittest
import zipfile

from atparser.formats.pptx import PptxReader

P = 'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main"'
REL = '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">%s</Relationships>'
RT = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/"


def shape(ph, text):
    return ('<p:sp><p:nvSpPr><p:cNvPr id="2" name="s"/><p:cNvSpPr/><p:nvPr><p:ph type="%s"/></p:nvPr></p:nvSpPr><p:spPr/>'
            '<p:txBody><a:bodyPr/><a:p>%s</a:p></p:txBody></p:sp>') % (ph, text)


def typed(t):
    return "<a:r><a:t>%s</a:t></a:r>" % t


FIELD = '<a:fld id="{0}" type="datetime1"><a:t>3 May 2030</a:t></a:fld>'


def texts(*dates):
    with tempfile.TemporaryDirectory() as d:
        f = os.path.join(d, "a.pptx")
        with zipfile.ZipFile(f, "w") as z:
            n = range(1, len(dates) + 1)
            z.writestr("[Content_Types].xml", '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"/>')
            z.writestr("_rels/.rels", REL % ('<Relationship Id="r1" Type="%sofficeDocument" Target="ppt/presentation.xml"/>' % RT))
            z.writestr("ppt/presentation.xml", '<p:presentation %s><p:sldIdLst>%s</p:sldIdLst><p:sldSz cx="9144000" cy="6858000"/></p:presentation>'
                       % (P, "".join('<p:sldId id="%d" r:id="r%d"/>' % (255 + i, i) for i in n)))
            z.writestr("ppt/_rels/presentation.xml.rels", REL % "".join('<Relationship Id="r%d" Type="%sslide" Target="slides/slide%d.xml"/>' % (i, RT, i) for i in n))
            for i, date in zip(n, dates):
                z.writestr("ppt/slides/slide%d.xml" % i, '<p:sld %s><p:cSld><p:spTree>%s%s</p:spTree></p:cSld></p:sld>'
                           % (P, shape("title", typed("Harbour plan %d" % i)), shape("dt", date) if date else ""))
        return [b.get("text") for b in PptxReader(f)._read()]


class TestTypedDate(unittest.TestCase):
    def test_typed_date_on_one_slide_is_its_text(self):
        t = texts(typed("12 April 2031"), "")
        self.assertEqual(t[:2], ["Harbour plan 1", "12 April 2031"])

    def test_date_on_every_slide_is_a_footer(self):
        self.assertNotIn("12 April 2031", texts(typed("12 April 2031"), typed("12 April 2031")))

    def test_date_field_stays_out(self):
        self.assertNotIn("3 May 2030", texts(FIELD, ""))


if __name__ == "__main__":
    unittest.main()
