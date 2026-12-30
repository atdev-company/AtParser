"""Pictures placed inside Word content."""
import io
import re
import tempfile
import unittest
import zipfile
from pathlib import Path

from atparser import figvlm
from atparser.convert import _native

NS = ('xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" '
      'xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
      'xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture" xmlns:wpg="http://schemas.microsoft.com/office/word/2010/wordprocessingGroup" '
      'xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape" xmlns:dgm="http://schemas.openxmlformats.org/drawingml/2006/diagram" '
      'xmlns:dsp="http://schemas.microsoft.com/office/drawing/2008/diagram"')
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"


def par(text="", run=""):
    return f"<w:p><w:r><w:t>{text}</w:t></w:r>{run}</w:p>"


def pic(rid, w=100, h=50):
    return f'<pic:pic><pic:nvPicPr><pic:cNvPr id="1" name="p"/></pic:nvPicPr><pic:blipFill><a:blip r:embed="{rid}"/></pic:blipFill><pic:spPr/></pic:pic>'


def drawing(body, uri="picture", w=100, h=50):
    return (f'<w:r><w:drawing><wp:inline><wp:extent cx="{w * 12700}" cy="{h * 12700}"/><wp:docPr id="1" name="d"/><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/{uri}">'
            f'{body}</a:graphicData></a:graphic></wp:inline></w:drawing></w:r>')


def box(text, n):
    return (f'<wps:wsp><wps:spPr><a:xfrm><a:off x="{n * 1000000}" y="0"/><a:ext cx="800000" cy="300000"/></a:xfrm></wps:spPr><wps:txbx><w:txbxContent>{par(text)}</w:txbxContent></wps:txbx></wps:wsp>')


def rels(pairs):
    return ('<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
            + "".join(f'<Relationship Id="{i}" Type="{REL}/{t}" Target="{f}"/>' for i, t, f in pairs) + "</Relationships>")


def markdown(body, parts=(), doc_rels=(), sect="", read=True):
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w") as z:
        z.writestr("[Content_Types].xml", '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"/>')
        z.writestr("_rels/.rels", rels([("r1", "officeDocument", "word/document.xml")]))
        z.writestr("word/_rels/document.xml.rels", rels([("p1", "image", "media/one.png"), ("p2", "image", "media/two.png"), *doc_rels]))
        for name, data in {"word/media/one.png": "1", "word/media/two.png": "22", "word/media/sign.png": "333", "word/media/rule.png": "4444", **dict(parts)}.items():
            z.writestr(name, data)
        z.writestr("word/document.xml", f"<w:document {NS}><w:body>{par('The first paragraph of the text.')}{body}{par('The last paragraph of the text.')}<w:sectPr>{sect}</w:sectPr></w:body></w:document>")
    with tempfile.TemporaryDirectory() as t:
        path = Path(t) / "a.docx"
        path.write_bytes(out.getvalue())
        token = figvlm.media.set({} if read else None)
        try:
            _native(str(path), t, str(Path(t) / "marked"), "docx", {}, None, None, False)
        finally:
            figvlm.media.reset(token)
        return next(iter(Path(t).rglob("*.md"))).read_text()


def shown(md):
    return re.findall(r"media/(\w+)\.|^(?!<)(\S.*)", md, re.M)


def names(md):
    return [a or b.strip() for a, b in shown(md)]


FIRST, LAST = "The first paragraph of the text.", "The last paragraph of the text."


class Headers(unittest.TestCase):
    def file(self, *heads, body="", own=(("s1", "image", "media/sign.png"), ("s2", "image", "media/rule.png")), title=False, read=True):
        parts, dr, sect = {}, [], ""
        for n, (kind, typ, content) in enumerate(heads):
            tag = {"header": "hdr", "footer": "ftr"}[kind]
            parts[f"word/{kind}{n}.xml"] = f"<w:{tag} {NS}>{content}</w:{tag}>"
            parts[f"word/_rels/{kind}{n}.xml.rels"] = rels(own)
            dr.append((f"h{n}", kind, f"{kind}{n}.xml"))
            sect += f'<w:{kind}Reference w:type="{typ}" r:id="h{n}"/>'
        return names(markdown(body, parts, dr, sect + ("<w:titlePg/>" if title else ""), read))

    def test_the_sign_of_the_office_is_shown_once(self):
        sign = par("Office of works", drawing(pic("s1")))
        self.assertEqual(self.file(("header", "default", sign)), ["sign", FIRST, LAST])
        self.assertEqual(self.file(("header", "first", sign), ("header", "default", sign), title=True), ["sign", FIRST, LAST])

    def test_a_footer_stands_behind_the_text(self):
        self.assertEqual(self.file(("footer", "default", par("", drawing(pic("s1"))))), [FIRST, LAST, "sign"])

    def test_not_the_one_that_the_text_shows(self):
        own = (("s1", "image", "media/one.png"),)
        self.assertEqual(self.file(("header", "default", par("", drawing(pic("s1")))), body=par("", drawing(pic("p1"))), own=own), [FIRST, "one", LAST])

    def test_rules_and_headers_that_are_not_printed_stay_out(self):
        self.assertEqual(self.file(("header", "default", par("", drawing(pic("s2"), w=400, h=5)))), [FIRST, LAST])
        self.assertEqual(self.file(("header", "first", par("", drawing(pic("s1"))))), [FIRST, LAST])
        self.assertEqual(self.file(("header", "even", par("", drawing(pic("s1"))))), [FIRST, LAST])

    def test_the_parser_alone_is_as_before(self):
        self.assertEqual(self.file(("header", "default", par("", drawing(pic("s1")))), read=False), [FIRST, LAST])


class Groups(unittest.TestCase):
    def test_all_pictures_of_a_group(self):
        body = par("", drawing(f"<wpg:wgp>{pic('p1')}{pic('p2')}</wpg:wgp>", "group"))
        self.assertEqual(names(markdown(body)), [FIRST, "one", "two", LAST])

    def test_a_picture_with_labels_on_it(self):
        body = par("", drawing(f"<wpg:wgp>{pic('p1')}{box('Inlet', 0)}{box('Filter', 1)}{box('Outlet', 2)}</wpg:wgp>", "group"))
        self.assertEqual(names(markdown(body)), [FIRST, "one", "Inlet", "Filter", "Outlet", LAST])
        self.assertEqual(names(markdown(body, read=False)), [FIRST, "Inlet", "Filter", "Outlet", LAST])


class SmartArt(unittest.TestCase):
    NODES = ("Application", "Review", "Decision")
    MODEL = (f'<dgm:dataModel {NS}><dgm:ptLst><dgm:pt modelId="0" type="doc"/>' + "".join(f'<dgm:pt modelId="{n}"><dgm:t><a:p><a:r><a:t>{t}</a:t></a:r></a:p></dgm:t></dgm:pt>' for n, t in enumerate(NODES, 1))
             + '<dgm:pt modelId="9" type="parTrans"><dgm:t><a:p><a:endParaRPr/></a:p></dgm:t></dgm:pt></dgm:ptLst>%s</dgm:dataModel>')
    EXT = '<dgm:extLst><a:ext><dsp:dataModelExt relId="d2"/></a:ext></dgm:extLst>'
    DRAWN = (f"<dsp:drawing {NS}><dsp:spTree><dsp:sp><dsp:spPr/></dsp:sp>" + "".join(
        f'<dsp:sp><dsp:spPr><a:xfrm><a:off x="{x}" y="0"/><a:ext cx="800" cy="300"/></a:xfrm></dsp:spPr><dsp:txBody><a:p><a:r><a:t>{t}</a:t></a:r></a:p></dsp:txBody></dsp:sp>'
        for t, x in zip(NODES[::-1], (2000, 1000, 0))) + "</dsp:spTree></dsp:drawing>")
    BODY = par("", drawing('<dgm:relIds r:dm="d1" r:lo="x" r:qs="x" r:cs="x"/>', "diagram"))
    RELS = (("d1", "diagramData", "diagrams/data1.xml"), ("d2", "diagramDrawing", "diagrams/drawing1.xml"))

    def test_the_labels_as_they_are_drawn(self):
        md = markdown(self.BODY, {"word/diagrams/data1.xml": self.MODEL % self.EXT, "word/diagrams/drawing1.xml": self.DRAWN}, self.RELS)
        self.assertEqual(names(md), [FIRST, *self.NODES, LAST])
        self.assertNotIn("# ", md)

    def test_the_nodes_of_the_model_without_a_drawing(self):
        self.assertEqual(names(markdown(self.BODY, {"word/diagrams/data1.xml": self.MODEL % ""}, self.RELS[:1])), [FIRST, *self.NODES, LAST])


if __name__ == "__main__":
    unittest.main()
