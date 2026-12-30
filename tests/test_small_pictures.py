"""Small pictures."""
import io
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch

from pptx import Presentation
from pptx.util import Inches

import atparser
from atparser import figvlm
from atparser.convert import convert
from atparser.mopd.pipeline import _MINOR, _with_small_pictures, _without_ornaments
from test_declared_formats import hp, hwpx
from test_second_look_flow import Views, figure
from test_small_pdf_pictures import line

LOGO, ARROW = figure("Harbour Office", kind="logo"), '<figure data-type="icon">\n<picture_description>A blue arrow</picture_description>\n</figure>'


def png():
    out = io.BytesIO()
    line().save(out, "PNG")
    return out.getvalue()


def picture(width=160, height=16):
    size = f'width="{width * 100}" height="{height * 100}"'
    return (f'<hp:run charPrIDRef="0"><hp:pic id="1"><hp:curSz {size}/><hc:img binaryItemIDRef="image1"/><hp:sz {size}/>'
            '<hp:pos treatAsChar="1"/></hp:pic></hp:run>')


def paragraph(inner):
    return f'<hp:p id="1" paraPrIDRef="0" styleIDRef="0">{inner}</hp:p>'


def table(*cells):
    row = "".join(f'<hp:tc><hp:subList>{c}</hp:subList><hp:cellAddr colAddr="{i}" rowAddr="0"/><hp:cellSpan colSpan="1" rowSpan="1"/>'
                  '<hp:cellSz width="9000" height="2000"/></hp:tc>' for i, c in enumerate(cells))
    return paragraph(f'<hp:run charPrIDRef="0"><hp:tbl rowCnt="1" colCnt="{len(cells)}"><hp:sz width="30000" height="2000"/><hp:tr>{row}</hp:tr></hp:tbl></hp:run>')


def with_picture(data):
    out = io.BytesIO()
    with zipfile.ZipFile(io.BytesIO(data)) as old, zipfile.ZipFile(out, "w") as new:
        for name in old.namelist():
            raw = old.read(name)
            if name.endswith("content.hpf"):
                raw = raw.replace(b"<opf:manifest>", b'<opf:manifest><opf:item id="image1" href="BinData/image1.png" media-type="image/png" isEmbeded="1"/>')
            new.writestr(name, raw)
        new.writestr("BinData/image1.png", png())
    return out.getvalue()


def deck():
    file, out = Presentation(), io.BytesIO()
    slide = file.slides.add_slide(file.slide_layouts[5])
    slide.shapes.title.text = "Harbour"
    slide.shapes.add_picture(io.BytesIO(png()), Inches(1), Inches(3), Inches(1.6), Inches(.2))
    slide.shapes.add_textbox(Inches(1), Inches(5), Inches(4), Inches(1)).text_frame.text = "Two ships a day"
    file.save(out)
    return out.getvalue()


class Small(unittest.TestCase):
    def outputs(self, data, fmt, reading):
        with tempfile.TemporaryDirectory() as t:
            source = Path(t) / f"a.{fmt}"
            source.write_bytes(data)
            out = [atparser.to_markdown(str(source))]
            for mode in ("image", "page_hybrid"):
                convert(str(source), f"{t}/{mode}", mode=mode, model=Views(reading, reading, out[0]), log=None)
                out.append(Path(f"{t}/{mode}/a.md").read_text())
        return out

    def test_hwpx(self):
        data = with_picture(hwpx(hp("First paragraph."), paragraph(picture()), hp("Last paragraph.")))
        parser, *merged = self.outputs(data, "hwpx", LOGO)
        self.assertNotIn("<figure", parser)
        for out in merged:
            self.assertNotIn("data-minor", out)
            self.assertEqual(out.count("<figure"), 1)
            self.assertLess(out.index("First paragraph."), out.index("Harbour Office"))
            self.assertLess(out.index("Harbour Office"), out.index("Last paragraph."))
        parser, *merged = self.outputs(data, "hwpx", ARROW)
        self.assertEqual([parser.strip()] * 2, [m.strip() for m in merged])

    def test_hwpx_the_text_stays_as_without_pictures(self):
        data = with_picture(hwpx(table(paragraph(picture()), hp("Press release"), paragraph(picture())), hp("First paragraph.")))
        parser, *merged = self.outputs(data, "hwpx", LOGO)
        self.assertNotIn("<td", parser)
        for out in merged:
            self.assertNotIn("<td", out)
            self.assertEqual(out.count("Harbour Office"), 2)
            self.assertLess(out.index("Harbour Office"), out.index("Press release"))
            self.assertLess(out.index("Press release"), out.rindex("Harbour Office"))
            self.assertLess(out.rindex("Harbour Office"), out.index("First paragraph."))

    def test_one_reading_each(self):
        data = with_picture(hwpx(hp("First paragraph."), paragraph(picture()), hp("Last paragraph.")))
        with tempfile.TemporaryDirectory() as t:
            (source := Path(t) / "a.hwpx").write_bytes(data)
            model = Views(LOGO, figure("Harbour Office", "Harbor Ofice", kind="logo"), "First paragraph.\n\nLast paragraph.")
            convert(str(source), t, mode="page_hybrid", model=model, log=None)
            self.assertEqual([k for k in model.seen if k != "page"], ["first"])

    def test_a_failure_costs_only_the_small_pictures(self):
        data = with_picture(hwpx(hp("First paragraph."), paragraph(picture()), hp("Last paragraph.")))
        parser = sys.modules["atparser.convert"]._native

        def native(*a):
            if figvlm.small.get()["mark"]:
                raise IndexError("a picture in a place that the parser does not expect")
            return parser(*a)
        with tempfile.TemporaryDirectory() as t, patch.object(sys.modules["atparser.convert"], "_native", native):
            (source := Path(t) / "a.hwpx").write_bytes(data)
            _, _, stats = convert(str(source), t, mode="image", model=Views(LOGO, LOGO, ""), log=None)
            self.assertEqual(Path(f"{t}/a.md").read_text().split(), ["First", "paragraph.", "Last", "paragraph."])
            self.assertEqual(stats["mopd_warnings"], ["Small pictures left out: IndexError"])

    def test_pptx(self):
        for reading, figures in ((LOGO, 1), (ARROW, 0)):
            parser, *merged = self.outputs(deck(), "pptx", reading)
            self.assertNotIn("<figure", parser)
            for out in merged:
                self.assertEqual((out.count("<figure"), out.count("Harbour Office"), out.count("Two ships a day")), (figures, figures, 1))
                self.assertNotIn("data-minor", out)


class Places(unittest.TestCase):
    def test_places(self):
        a, b, c = (f'<figure data-kind="image" data-src="{n}"{_MINOR}></figure>' for n in "abc")
        for plain, marked, expected in (
                ("One\n\nTwo", f"One\n\n{a}\n\nTwo", f"One\n\n{a}\n\nTwo"),
                ("", a, a),
                ("One\n\nTwo", "One\n\nTwo", "One\n\nTwo"),
                ("One Two\n\nThree", f"One\n\n{a}\n\nTwo\n\nThree\n\n{b}", f"One Two\n\n{a}\n\nThree\n\n{b}"),
                ("One\n\nTwo", f"<table><tr><td>{a}</td><td>One</td><td>{b}</td></tr></table>\n\nTwo", f"{a}\n\nOne\n\n{b}\n\nTwo"),
                ("One Two\n\n<table><tr><td>x</td><td></td></tr></table>", f"One\n\n{c}\n\nTwo\n\n<table><tr><td>x</td><td>{a}</td></tr></table>",
                 f"One Two\n\n{c}\n\n<table><tr><td>x</td><td>{a}</td></tr></table>"),
                ("<table><tr><td>x</td></tr><tr><td>y</td></tr></table>", f"<table><tr><td>x</td></tr><tr><td>{a}</td></tr><tr><td>y</td></tr></table>",
                 f"<table><tr><td>x</td></tr><tr><td>y</td></tr></table>\n\n{a}")):
            with self.subTest(marked):
                self.assertEqual(_with_small_pictures([plain], [marked]), [expected])

    def test_without_words(self):
        tag = lambda inner: f'<figure data-kind="image"{_MINOR}>{inner}</figure>'
        note = "<picture_description>A blue arrow</picture_description>"
        seen = "<picture_text>Harbour Office</picture_text>"
        for page, expected in ((f"One\n\n{tag(seen + note)}\n\nTwo", f"One\n\n{tag(seen + note)}\n\nTwo".replace(_MINOR, "")),
                               (f"One\n\n{tag('arrow.png')}\n\nTwo", "One\n\nTwo"),
                               (f"One\n\n{tag('')}\n\nTwo", "One\n\nTwo"), (f"One\n\n{tag(note)}\n\n{tag('')}\n\nTwo", "One\n\nTwo"), (tag(""), ""),
                               (f"<table><tr><td>a {tag('')}</td></tr></table>", "<table><tr><td>a </td></tr></table>"),
                               (f"{tag('')}\n\nOne", "One"), (f"One\n\n{tag('')}", "One")):
            with self.subTest(page):
                self.assertEqual(_without_ornaments([page]), [expected])


if __name__ == "__main__":
    unittest.main()
