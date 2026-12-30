"""Pictures that fill shapes."""
import os
from unittest import mock
import io
import re
import tempfile
import unittest
import zipfile

from pptx import Presentation
from pptx.oxml import parse_xml
from pptx.oxml.ns import qn
from pptx.util import Inches

import atparser
from test_second_look_flow import png

NS = 'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"'


_HTML_TABLES = mock.patch.dict(os.environ, ATPARSER_TABLE_FORMAT="html")


def setUpModule():
    _HTML_TABLES.start()


def tearDownModule():
    _HTML_TABLES.stop()


def fill(slide, colour):
    _, rid = slide.part.get_or_add_image_part(io.BytesIO(png((300, 200), colour)))
    return f'<a:blipFill {NS}><a:blip r:embed="{rid}"/><a:stretch><a:fillRect/></a:stretch></a:blipFill>'


class Fills(unittest.TestCase):
    def markdown(self, build):
        deck = Presentation()
        slide = deck.slides.add_slide(deck.slide_layouts[5])
        slide.shapes.title.text = "Harbour"
        build(slide)
        with tempfile.TemporaryDirectory() as t:
            deck.save(t + "/a.pptx")
            return atparser.to_markdown(t + "/a.pptx")

    def shape(self, slide, colour="red", text=""):
        shape = slide.shapes.add_shape(1, Inches(1), Inches(2), Inches(4), Inches(2))
        shape.text_frame.text = text
        shape._element.spPr.find(qn("a:prstGeom")).addnext(parse_xml(fill(slide, colour)))
        shape._element.nvSpPr.cNvPr.set("descr", "Plan of the harbour")

    def test_shape(self):
        out = self.markdown(self.shape)
        self.assertEqual(out.count("<figure"), 1)
        self.assertIn('data-src="ppt/media/image1.png"', out)
        self.assertIn("Plan of the harbour", out)

    def test_the_text_of_the_shape_stays(self):
        out = self.markdown(lambda s: self.shape(s, text="Two ships a day"))
        self.assertIn("Two ships a day", out)
        self.assertEqual(out.count("<figure"), 1)

    def test_background_and_cell(self):
        def build(slide):
            slide._element.cSld.insert(0, parse_xml(f'<p:bg {NS}><p:bgPr>{fill(slide, "blue")}<a:effectLst/></p:bgPr></p:bg>'))
            table = slide.shapes.add_table(2, 2, Inches(1), Inches(3), Inches(6), Inches(2)).table
            for (r, c), text in {(0, 0): "Place", (0, 1): "Plan", (1, 0): "North"}.items():
                table.cell(r, c).text = text
            table.cell(1, 1)._tc.get_or_add_tcPr().insert(0, parse_xml(fill(slide, "green")))
        out = self.markdown(build)
        self.assertTrue(out.startswith("# Harbour"))
        self.assertEqual(out.count("<figure"), 2)

    def test_the_picture_of_a_formula_for_old_programs_is_no_content(self):
        def build(slide):
            self.shape(slide)
            shape = slide.shapes[-1]._element
            tree, place = shape.getparent(), parse_xml('<mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006"><mc:Choice Requires="a14"/><mc:Fallback/></mc:AlternateContent>')
            frame = slide.shapes.add_textbox(Inches(1), Inches(2), Inches(4), Inches(1))
            frame.text_frame.text = "Two ships a day"
            tree.append(place)
            place[0].append(frame._element)
            place[1].append(shape)
        out = self.markdown(build)
        self.assertIn("Two ships a day", out)
        self.assertNotIn("<figure", out)


class OdpFills(unittest.TestCase):
    HEAD = ('xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" '
            'xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" '
            'xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0" xmlns:xlink="http://www.w3.org/1999/xlink"')

    def markdown(self, *slides):
        styles = f'<office:document-styles {self.HEAD}><office:styles>' + "".join(
            f'<draw:fill-image draw:name="{n}" xlink:href="Pictures/{n}.png"/>' for n in ("sea", "land", "sky")) + (
            '<style:style style:name="map" style:family="graphic"><style:graphic-properties draw:fill="bitmap" draw:fill-image-name="land"/></style:style></office:styles></office:document-styles>')
        content = f'<office:document-content {self.HEAD}><office:automatic-styles>' + "".join((
            '<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="bitmap" draw:fill-image-name="sea"/></style:style>',
            '<style:style style:name="gr2" style:family="graphic" style:parent-style-name="map"><style:graphic-properties draw:stroke="none"/></style:style>',
            '<style:style style:name="gr3" style:family="graphic" style:parent-style-name="map"><style:graphic-properties draw:fill="none"/></style:style>',
            '<style:style style:name="P1" style:family="paragraph"><loext:graphic-properties draw:fill="bitmap" draw:fill-image-name="sea"/></style:style>',
            '<style:style style:name="ce1" style:family="table-cell"><loext:graphic-properties draw:fill="bitmap" draw:fill-image-name="land"/></style:style>',
            '<style:style style:name="dp1" style:family="drawing-page"><style:drawing-page-properties draw:fill="bitmap" draw:fill-image-name="sky"/></style:style>')) + (
            "</office:automatic-styles><office:body><office:presentation>" + "".join(slides) + "</office:presentation></office:body></office:document-content>")
        with tempfile.TemporaryDirectory() as t:
            with zipfile.ZipFile(t + "/a.odp", "w") as z:
                z.writestr("mimetype", "application/vnd.oasis.opendocument.presentation")
                z.writestr("content.xml", content)
                z.writestr("styles.xml", styles)
                for n, colour in (("sea", "blue"), ("land", "green"), ("sky", "red")):
                    z.writestr(f"Pictures/{n}.png", png((300, 200), colour))
            return atparser.to_markdown(t + "/a.odp")

    @staticmethod
    def slide(*shapes, style="dp0", title="Harbour"):
        return (f'<draw:page draw:name="{title}" draw:style-name="{style}"><draw:frame presentation:class="title" svg:x="1cm" svg:y="1cm" svg:width="20cm" svg:height="2cm"><draw:text-box>'
                f'<text:p text:style-name="P1">{title}</text:p></draw:text-box></draw:frame>{"".join(shapes)}</draw:page>')

    @staticmethod
    def shape(style, text=""):
        return f'<draw:custom-shape draw:style-name="{style}" svg:x="2cm" svg:y="5cm" svg:width="8cm" svg:height="5cm"><text:p text:style-name="P1">{text}</text:p></draw:custom-shape>'

    def sources(self, out):
        return re.findall(r'data-src="Pictures/(\w+)\.png"', out)

    def test_shape(self):
        out = self.markdown(self.slide(self.shape("gr1", "Two ships a day")))
        self.assertEqual(self.sources(out), ["sea"])
        self.assertIn("Two ships a day", out)

    def test_a_style_can_have_the_picture_from_its_parent(self):
        self.assertEqual(self.sources(self.markdown(self.slide(self.shape("gr2")))), ["land"])
        self.assertEqual(self.sources(self.markdown(self.slide(self.shape("gr3")))), [])

    def test_background_cell_and_group(self):
        table = ('<draw:frame svg:x="1cm" svg:y="12cm" svg:width="20cm" svg:height="4cm"><table:table><table:table-column/><table:table-column/><table:table-row><table:table-cell><text:p>Place</text:p>'
                 '</table:table-cell><table:table-cell><text:p>Plan</text:p></table:table-cell></table:table-row><table:table-row><table:table-cell><text:p>North</text:p></table:table-cell>'
                 '<table:table-cell table:style-name="ce1"/></table:table-row></table:table></draw:frame>')
        out = self.markdown(self.slide(table, "<draw:g>" + self.shape("gr1") + "</draw:g>", style="dp1"))
        self.assertTrue(out.startswith("# Harbour"))
        self.assertEqual(sorted(self.sources(out)), ["land", "sea", "sky"])
        self.assertIn("<td>North</td>", out)

    def test_a_background_of_every_slide_is_no_content(self):
        out = self.markdown(*(self.slide(self.shape("gr0", f"Text {n}"), style="dp1", title=f"Part {n}") for n in "ABCDE"))
        self.assertEqual(self.sources(out), [])
        self.assertIn("Text C", out)


if __name__ == "__main__":
    unittest.main()
