import os
import sys
import tempfile
import unittest
import zipfile

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from atparser.convert import convert  # noqa: E402

NS = " ".join('xmlns:%s="urn:oasis:names:tc:opendocument:xmlns:%s:1.0"' % (a, b) for a, b in
              (("office", "office"), ("style", "style"), ("text", "text"), ("fo", "xsl-fo-compatible")))
TEXT = "The team met again and agreed that the figures needed a second check before release. " * 3


def style(name, size, bold, extra=""):
    return ('<style:style style:name="%s" style:family="paragraph"%s><style:text-properties fo:font-size="%dpt" fo:font-weight="%s"/>'
            '</style:style>' % (name, extra, size, "bold" if bold else "normal"))


def odt(path):
    heads = "".join(style("Heading_20_%d" % i, z, True, ' style:display-name="Heading %d" style:default-outline-level="%d"' % (i, i))
                    for i, z in ((1, 14), (2, 12)))
    styles = ('<office:document-styles %s><office:styles>%s%s%s%s</office:styles></office:document-styles>' %
              (NS, style("Standard", 11, False), style("Title", 26, False), style("Kicker", 26, True), heads))
    p = '<text:p text:style-name="%s">%s</text:p>'
    h = '<text:h text:style-name="Heading_20_%d" text:outline-level="%d">%s</text:h>'
    body = p % ("Kicker", "Finance Department") + p % ("Title", "Annual Inventory Review") + p % ("Standard", TEXT)
    for name, sub in (("Scope of counting", None), ("Findings by site", "Storage rooms"), ("Follow-up actions", None)):
        body += h % (1, 1, name) + p % ("Standard", TEXT)
        if sub:
            body += h % (2, 2, sub) + p % ("Standard", TEXT)
    content = '<office:document-content %s><office:body><office:text>%s</office:text></office:body></office:document-content>' % (NS, body)
    with zipfile.ZipFile(path, "w") as z:
        z.writestr("mimetype", "application/vnd.oasis.opendocument.text")
        z.writestr("content.xml", content)
        z.writestr("styles.xml", styles)


class TitleUnderALargerLine(unittest.TestCase):
    def test_title_stays_above_its_sections(self):
        with tempfile.TemporaryDirectory() as t:
            odt(os.path.join(t, "a.odt"))
            convert(os.path.join(t, "a.odt"), t, log=None)
            with open(os.path.join(t, "a.md"), encoding="utf-8") as f:
                lv = {x.lstrip("# "): len(x) - len(x.lstrip("#")) for x in f.read().split("\n") if x.startswith("#")}
        for name in ("Scope of counting", "Findings by site", "Follow-up actions"):
            self.assertLess(lv["Annual Inventory Review"], lv[name])


if __name__ == "__main__":
    unittest.main()
