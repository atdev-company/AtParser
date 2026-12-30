"""Text boxes of drawings."""
import json
import os
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from atparser import drawlabels as D  # noqa: E402
from atparser.mdapi import to_markdown  # noqa: E402

TEXT = "The office checked all entrances of the building in spring and replaced the worn parts before the summer season began for visitors."
STEPS = ["Request received", "Papers checked", "Letter sent"]
TITLE = "Handling of a request"
W = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
NS = ('xmlns:w="%s" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
      'xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape" xmlns:wpg="http://schemas.microsoft.com/office/word/2010/wordprocessingGroup"' % W)


def wp(text, size=11, bold=False):
    return '<w:p><w:r><w:rPr>%s<w:sz w:val="%d"/></w:rPr><w:t>%s</w:t></w:r></w:p>' % ("<w:b/>" if bold else "", 2 * size, text)


def shape(text, x, y, w=2000000, h=300000, size=14):
    return ('<wps:wsp><wps:cNvPr id="1" name="s"><a:extLst><a:ext uri="{x}"/></a:extLst></wps:cNvPr><wps:spPr><a:xfrm><a:off x="%d" y="%d"/><a:ext cx="%d" cy="%d"/></a:xfrm></wps:spPr>'
            '<wps:txbx><w:txbxContent>%s</w:txbxContent></wps:txbx></wps:wsp>' % (x, y, w, h, wp(text, size, True)))


def group(*shapes):
    return ('<w:p><w:r><w:drawing><wp:inline><wp:extent cx="4000000" cy="4000000"/><wp:docPr id="1" name="g"/><a:graphic><a:graphicData uri="u"><wpg:wgp>%s</wpg:wgp></a:graphicData>'
            '</a:graphic></wp:inline></w:drawing></w:r></w:p>' % "".join(shapes))


def anchored(text, y):
    return ('<w:r><w:drawing><wp:anchor><wp:positionH relativeFrom="column"><wp:posOffset>0</wp:posOffset></wp:positionH><wp:positionV relativeFrom="paragraph"><wp:posOffset>%d</wp:posOffset>'
            '</wp:positionV><wp:extent cx="2000000" cy="300000"/><wp:docPr id="1" name="b"/><a:graphic><a:graphicData uri="u"><wps:wsp><wps:txbx><w:txbxContent>%s</w:txbxContent></wps:txbx></wps:wsp>'
            '</a:graphicData></a:graphic></wp:anchor></w:drawing></w:r>' % (y, wp(text, 14, True)))


def docx(path, body):
    ct = ('<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
          '<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>')
    rel = ('<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/'
           'officeDocument" Target="word/document.xml"/></Relationships>')
    with zipfile.ZipFile(path, "w") as z:
        z.writestr("[Content_Types].xml", ct)
        z.writestr("_rels/.rels", rel)
        z.writestr("word/document.xml", "<w:document %s><w:body>%s</w:body></w:document>" % (NS, body))


class Files(unittest.TestCase):
    def md(self, name, write):
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, name)
            write(f)
            return [x for x in to_markdown(f, cfg={"context_marks": "off"}).split("\n") if x]

    def drawing(self, md):
        i = [k for k, x in enumerate(md) if x == TEXT]
        return md[i[0] + 1:i[1]]

    def word(self, *drawing):
        return self.md("a.docx", lambda f: docx(f, wp("Office guide", 20, True) + wp("Requests", 16, True) + wp(TEXT) + "".join(drawing) + wp(TEXT) + wp("Opening hours", 16, True) + wp(TEXT)))

    def test_group_with_the_title_last(self):
        md = self.word(group(*[shape(t, 100000, 1000000 * (k + 1)) for k, t in enumerate(STEPS)], shape(TITLE, 0, 0, 3000000)))
        self.assertEqual(self.drawing(md), [TITLE] + STEPS)
        self.assertEqual([x for x in md if x[0] == "#"], ["# Office guide", "## Requests", "## Opening hours"])

    def test_boxes_backwards(self):
        md = self.word("<w:p>" + "".join(anchored(t, 1000000 * k) for k, t in reversed(list(enumerate(STEPS)))) + "</w:p>")
        self.assertEqual(self.drawing(md), STEPS)

    def test_the_labels_do_not_decide_on_the_lines_around(self):
        md = self.word(group(shape("Sales by branch", 0, 0, 3000000, size=18), *[shape(t, 100000, 1000000 * (k + 1)) for k, t in enumerate(STEPS)]))
        self.assertEqual([x for x in md if x[0] == "#"], ["# Office guide", "## Requests", "## Opening hours"])
        self.assertEqual(self.drawing(md), ["Sales by branch"] + STEPS)

    def test_a_pair_of_boxes_is_no_drawing(self):
        md = self.word("<w:p>" + anchored("Fees", 1000000) + anchored("Dates", 0) + "</w:p>")
        self.assertEqual([x.lstrip("# ") for x in self.drawing(md)], ["Fees", "Dates"])

    def test_group_of_an_old_word_file(self):
        import struct
        from atparser.formats import doc_escher
        rec = lambda kind, body, ver=0: struct.pack("<HHI", ver, kind, len(body)) + body  # noqa: E731
        sh = rec(0xF004, rec(0xF00A, struct.pack("<II", 1027, 0)) + rec(0xF00F, struct.pack("<4i", 10, 20, 110, 60)), 15)
        self.assertEqual(doc_escher.parse_shape(sh, 0, len(sh))["at"], (10, 20, 110, 60))
        md = self.word("<w:p>" + "".join(anchored(t, 0).replace("<wp:anchor>", '<wp:anchor at="7 0 %d 500 %d">' % (y, y + 80)) for t, y in [(t, 100 * k + 100) for k, t in enumerate(STEPS)] + [(TITLE, 0)])
                       + "</w:p>")
        self.assertEqual(self.drawing(md), [TITLE] + STEPS)

    def test_rtf(self):
        shp = lambda t, y: "{\\shp{\\*\\shpinst\\shpleft0\\shptop%d\\shpright3000\\shpbottom%d\\shpbxmargin\\shpbypara{\\shptxt{\\pard\\fs28\\b %s\\par}}}}" % (y, y + 400, t)  # noqa: E731
        body = "\\pard\\fs40\\b Office guide\\b0\\par\\pard\\fs22 %s\\par\\pard %s\\par\\pard\\fs22 %s\\par" % (TEXT, "".join(shp(t, 1000 * k + 1000) for k, t in enumerate(STEPS)) + shp(TITLE, 0), TEXT)
        md = self.md("a.rtf", lambda f: Path(f).write_text("{\\rtf1\\ansi{\\fonttbl{\\f0 Arial;}}" + body + "}"))
        self.assertEqual(self.drawing(md), [TITLE] + STEPS)

    def test_odt(self):
        from test_word_rules7 import odt, para
        s = lambda t, y: '<draw:custom-shape svg:x="1cm" svg:y="%dcm" svg:width="5cm" svg:height="0.8cm">%s</draw:custom-shape>' % (y, para(t, 14, True))  # noqa: E731
        g = '<text:p><draw:g text:anchor-type="as-char">%s</draw:g></text:p>' % "".join([s(t, 2 * k + 2) for k, t in enumerate(STEPS)] + [s(TITLE, 0)])
        g = g.replace("<draw:g ", '<draw:g xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" ')
        md = self.md("a.odt", lambda f: odt(f, para("Office guide", 20, True) + para(TEXT) + g + para(TEXT), "LibreOffice/24.2"))
        self.assertEqual(self.drawing(md), [TITLE] + STEPS)


def box(text, at=None, h=0):
    p = {"t": "p", "text": text, "role": "heading" if h else "paragraph", **({"level": h} if h else {})}
    return {"t": "box", "kids": [p], "shape": "textbox", **({"at": (("a",), *at)} if at else {})}


def head(text, h=1):
    return {"t": "p", "text": text, "role": "heading", "level": h}


class Blocks(unittest.TestCase):
    def texts(self, blocks):
        return [b["kids"][0]["text"] if b.get("kids") else b.get("text") for b in blocks]

    def heads(self, blocks):
        D.labels(blocks)
        return [b["text"] for b in D._heads(blocks)]

    def test_what_is_a_drawing(self):
        four = lambda: [box("A", h=2), box("B", h=3), box("C", h=3), box("D", h=3)]  # noqa: E731
        self.assertEqual(self.heads([head("T")] + four()), ["T"])
        self.assertEqual(self.heads(four()), ["A"])
        self.assertEqual(self.heads([head("T")] + four()[:2]), ["T", "A", "B"])
        long = box("A", h=2)
        long["kids"].append({"t": "p", "text": TEXT, "role": "paragraph"})
        self.assertEqual(self.heads([head("T"), long, box("B", h=2), long, box("C", h=2)]).count("B"), 1)
        table = [dict(b, **{"from": "table1x1"}) for b in four()]
        self.assertEqual(len(self.heads([head("T")] + table)), 5)
        cell = {"t": "table", "rows": [[{"kids": four()}]]}
        D.labels([head("T"), cell])
        self.assertFalse(any(b["kids"][0]["role"] == "heading" for b in cell["rows"][0][0]["kids"]))

    def test_hidden_and_shown_again(self):
        inner = {"t": "table", "rows": [[{"kids": [box("x"), box("y"), box("z")]}]]}
        blocks = [head("T"), box("A"), {"t": "p", "text": ""}, box("B"), box("C"), head("U"), inner, box("D"), box("E"), box("F")]
        want = json.dumps(blocks)
        kept = D.hide(blocks)
        self.assertEqual([b["t"] for b in blocks], ["p", "figure", "p", "table", "figure"])
        self.assertEqual([b["t"] for b in inner["rows"][0][0]["kids"]], ["figure"])
        blocks = [dict(b) for b in blocks]
        D.show(blocks, kept)
        self.assertEqual(json.dumps(blocks), want)

    def test_nothing_hidden_gets_lost(self):
        blocks = [head("T"), box("A"), box("B"), box("C"), head("U"), box("D"), box("E"), box("F")]
        kept = D.hide(blocks)
        blocks = [b for b in blocks if b["t"] != "figure"]
        D.show(blocks, kept)
        self.assertEqual(self.texts(blocks), list("TUABCDEF"))

    def test_what_stays(self):
        for blocks in ([box("A"), box("B"), box("C"), head("T")],
                       [head("T"), box("A"), box("B")],
                       [head("T"), box("A"), box("B"), box("C"), {"t": "box", "kids": [head("D"), {"t": "p", "text": TEXT}]}]):
            want = json.dumps(blocks)
            D.hide(blocks)
            self.assertEqual(json.dumps(blocks), want)

    def test_lines_set_aside(self):
        blocks = [dict(head("imprint"), aside="head"), head("T"), dict(head("terms"), aside="tail"), dict(head("address"), aside="tail")]
        kept = D.hide(blocks)
        self.assertEqual(self.texts(blocks), ["T"])
        D.show(blocks, kept)
        self.assertEqual(self.texts(blocks), ["imprint", "T", "terms", "address"])

    def test_order(self):
        def order(*at):
            b = [box(str(k), a) for k, a in enumerate(at)]
            D.order(b)
            return "".join(self.texts(b))
        self.assertEqual(order((0, 0, 9, 2), (0, 5, 9, 2), (0, 10, 9, 2)), "012")
        self.assertEqual(order((0, 10, 9, 2), (0, 5, 9, 2), (0, 0, 9, 2)), "210")
        self.assertEqual(order((20, 0, 9, 2), (10, 0, 9, 2), (0, 0, 9, 2)), "210")
        self.assertEqual(order((0, 5, 9, 2), (0, 10, 9, 2), (0, 0, 9, 2)), "201")
        self.assertEqual(order((0, 0, 30, 2), (0, 9, 5, 2), (0, 20, 5, 2), (10, 5, 5, 2), (10, 20, 5, 2), (20, 7, 5, 2), (20, 20, 5, 2)), "0123456")
        b = [box("0", (0, 5, 9, 2)), box("1"), box("2", (0, 0, 9, 2))]
        D.order(b)
        self.assertEqual(self.texts(b), ["0", "1", "2"])
        b = [box("0", (0, 5, 9, 2)), box("1", (0, 3, 9, 2)), dict(box("2"), at=(("b",), 0, 0, 9, 2))]
        D.order(b)
        self.assertEqual(self.texts(b), ["0", "1", "2"])


if __name__ == "__main__":
    unittest.main()
