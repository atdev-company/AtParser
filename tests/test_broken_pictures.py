"""Broken picture files cost only the picture."""
import io
from pathlib import Path
import struct
import sys
import tempfile
from types import ModuleType
import unittest
from unittest.mock import patch
import zlib

import numpy as np
from PIL import Image, ImageDraw

from atparser.convert import convert
from atparser.mopd import MOPD, core, pipeline, render, worker

INK = Image.new("L", (300, 120), 255)
ImageDraw.Draw(INK).text((30, 40), "HARBOUR 12", fill=0)
GREY = np.asarray(INK).astype(np.uint16)


def data(im, fmt="PNG", **how):
    out = io.BytesIO()
    im.save(out, fmt, **how)
    return out.getvalue()


def lettering(colour):
    im = Image.new("RGBA", INK.size, (0, 0, 0, 0))
    ImageDraw.Draw(im).text((30, 40), "HARBOUR 12", fill=colour)
    return im


def light(raw):
    im = render.picture(raw)
    grey = im and np.asarray(im.convert("L"))
    return im and (round(float((grey > 128).mean()), 1), int(grey.max()) - int(grey.min()) > 100)


NOTHING = b"\x89PNG\r\n\x1a\n" + b"\xff" * 90


class Reader(MOPD):
    batch_size = 4

    def __init__(self):
        self.sizes = []

    def read(self, images):
        self.sizes += [im.size for im in images]
        return [dict(raw=f"Reading {len(self.sizes) - len(images) + i + 1}", finish="stop", ntok=1, violations=[]) for i in range(len(images))]


class Unusual(unittest.TestCase):
    def test_grey_values_of_many_bits_do_not_become_white(self):
        for name, im, fmt in (("16 bits", Image.fromarray(GREY * 257), "PNG"), ("12 of 16 bits", Image.fromarray(GREY * 16), "PNG"), ("1 of 16 bits", Image.fromarray(GREY // 255), "PNG"),
                              ("32 bits", Image.fromarray(GREY.astype(np.int32) * 60000), "TIFF"), ("0 to 1", Image.fromarray(GREY.astype(np.float32) / 255), "TIFF"),
                              ("8 bits", INK, "PNG"), ("four colours", INK.convert("CMYK"), "JPEG"), ("two colours", INK.convert("1"), "PNG")):
            self.assertEqual(light(data(im, fmt)), (1.0, True), name)

    def test_ink_on_nothing_is_seen(self):
        self.assertEqual(light(data(lettering((0, 0, 0, 255)))), (1.0, True))
        self.assertEqual(light(data(lettering((255, 255, 255, 255)))), (0.0, True))
        self.assertEqual(light(data(Image.new("RGBA", (40, 40), (0, 0, 0, 0)))), (1.0, False))

    def test_a_dark_picture_stays_as_it_is(self):
        self.assertEqual(light(data(Image.fromarray(GREY * 0))), (0.0, False))
        raw = data(INK.convert("RGB"))
        self.assertEqual(render.picture(raw).tobytes(), INK.convert("RGB").tobytes())


class Broken(unittest.TestCase):
    def test_no_error_of_a_decoder_gets_out(self):
        whole = data(INK)
        for raw in (b"", None, b"hello", whole[:40], data(INK, "JPEG")[:200], NOTHING):
            self.assertIsNone(render.picture(raw))
        self.assertEqual(render.picture(whole[:len(whole) // 2]).size, INK.size)
        for error in (RuntimeError, struct.error, zlib.error, NotImplementedError, TypeError, MemoryError, Image.DecompressionBombError):
            with patch.object(render, "rgb", side_effect=error("x")):
                self.assertIsNone(render.picture(whole))

    def test_a_broken_container_costs_one_picture(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "a.md"
            path.write_text("![a](a.png)", encoding="utf-8")
            resolver = render.Resolver(path, "md")
            try:
                for error in (zlib.error, RuntimeError, NotImplementedError, struct.error):
                    with patch.object(resolver, "bytes_for", side_effect=error("x")):
                        self.assertIsNone(resolver('<figure data-src="a.png">', 1))
            finally:
                resolver.close()

    def test_the_other_pictures_are_read(self):
        page = "\n\n".join(["Before", *(f'<figure data-kind="image" data-src="{n}.png"></figure>' for n in "abc"), "After"])

        class Pictures:
            fmt, duplicates = "docx", set()

            def __call__(self, tag, n):
                return NOTHING if "b.png" in tag else data(INK)
        info = dict(readings=[], warnings=[])
        out = pipeline._pictures([page], Pictures(), Reader(), info)[0]
        self.assertEqual((out.count("Reading"), out.count("<figure")), (2, 3))
        self.assertIn('<figure data-kind="image" data-src="b.png"></figure>', out)
        self.assertTrue(out.startswith("Before") and out.rstrip().endswith("After"))
        self.assertEqual(info["warnings"], ["Unresolved picture 2 on page 1. Kept native content."])


class PictureFiles(unittest.TestCase):
    def tiff(self):
        pages = [Image.new("L", (900, 1200), 255) for _ in range(5)]
        for n, im in enumerate(pages, 1):
            for y in range(40, 1100, 40):
                ImageDraw.Draw(im).text((60, y), f"Page {n} line {y} of the harbour report", fill=0)
        return data(pages[0], "TIFF", save_all=True, append_images=pages[1:], compression="tiff_lzw")

    def read(self, raw, name="a.tif"):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / name
            path.write_bytes(raw)
            stats = dict(warnings=[])
            return [n for n, im in enumerate(render.pages(path, name[-3:], [""], None, stats), 1) if im is not None], stats["warnings"]

    def test_the_whole_pages_of_a_broken_file_are_read(self):
        raw = self.tiff()
        self.assertEqual(self.read(raw), ([1, 2, 3, 4, 5], []))
        self.assertEqual(self.read(raw[:len(raw) * 6 // 10]), ([1, 2, 3], ["The picture file is broken from page 4 on."]))
        hole = len(raw) // 2
        self.assertEqual(self.read(raw[:hole] + b"\0" * 3000 + raw[hole + 3000:]), ([1, 2, 4, 5], []))

    def test_the_document_holds_the_other_pages(self):
        raw = self.tiff()
        hole = len(raw) // 2
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "a.tif"
            path.write_bytes(raw[:hole] + b"\0" * 3000 + raw[hole + 3000:])
            for mode in ("image", "page_hybrid"):
                convert(path, Path(tmp) / mode, mode=mode, model=Reader(), log=lambda *a: None)
                out = next((Path(tmp) / mode).rglob("*.md")).read_text(encoding="utf-8")
                self.assertEqual([f"Reading {n}" in out for n in range(1, 6)], [True] * 4 + [False])

    def test_a_file_that_holds_nothing_says_so(self):
        for raw in (b"", b"II*\0" + b"\xff" * 60, NOTHING):
            for name in ("a.tif", "a.png"):
                with self.assertRaises(Exception):
                    self.read(raw, name)

    def test_ink_on_nothing(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "a.png"
            path.write_bytes(data(lettering((0, 0, 0, 255))))
            page, = render.pages(path, "png", [""], None, dict(warnings=[]))
            self.assertGreater(np.asarray(page.convert("L")).mean(), 200)


class Code(unittest.TestCase):
    CODE = "```python\nport = 80  # of the service\nprint('<b>')\n```"
    WORDS = "port = 80  # of the service\nprint('&lt;b>')"

    def test_a_block_of_code_becomes_lettering(self):
        self.assertEqual(core.unfenced(self.CODE), self.WORDS)
        self.assertEqual(core.unfenced("Two\n\nlines"), "Two\n\nlines")
        for out in (core.merge_figure('<figure data-src="a.png"></figure>', self.CODE), core._as_picture(self.CODE)):
            self.assertIn(f"<picture_text>{self.WORDS}</picture_text>", out)

    def test_a_picture_of_a_running_line(self):
        for name in ("page_header", "page_footer", "page_number", "footnote", "caption"):
            out = pipeline._read_into('<figure data-src="a.png"></figure>', f"<{name}>Press 12</{name}>", False)
            self.assertIn("\n<picture_text>Press 12</picture_text>\n", out)

    def test_code_beside_the_picture_of_a_page(self):
        native = 'The harbour service starts with this file:\n\n<figure data-kind="image" data-src="a.png"></figure>\n\nThen the crew looks at the gate.'
        page = native.replace(' data-kind="image" data-src="a.png">', ' data-type="other">\n<picture_text>Settings</picture_text>\n').replace("</figure>", "</figure>\n\n" + self.CODE)
        with patch.object(core, "_BODY_POLICY", "novel"):
            out = core.merge_page(native, page)
        self.assertIn(f"<picture_text>{self.WORDS}</picture_text>\n</figure>\n\nThen the crew", out)


class Order(unittest.TestCase):
    TOWN = '<figure data-src="a.png" data-type="map">\n<picture_text>Town hall</picture_text>\n<picture_description>A plan.</picture_description>\n</figure>'

    def test_added_words_go_before_the_description(self):
        out = pipeline._in_order("Intro\n\n" + core._into_figure(self.TOWN, ["Harbour street"]) + "\n\nLast line")
        self.assertEqual(out, "Intro\n\n" + self.TOWN.replace("</picture_text>", "</picture_text>\n<picture_text>Harbour street</picture_text>") + "\n\nLast line")

    def test_a_line_out_of_a_formula(self):
        self.assertEqual(pipeline._in_order(self.TOWN.replace("Town hall", "Town hall\n+ y = 1$$")), self.TOWN.replace("Town hall", "Town hall\n+ y = 1"))
        self.assertEqual(pipeline._in_order(self.TOWN.replace("Town hall", "Town hall 12$$3rd floor\n$$ ```\n\nOpen \\$\\$ daily$$")), self.TOWN.replace("Town hall", "Town hall 12 3rd floor\n\nOpen \\$\\$ daily"))
        for words in ("$$x\n+ y = 1$$", "$$x = 1$$ and $$y = 2$$", "Two of five: \\$\\$", "\\$\\$$x$"):
            page = self.TOWN.replace("Town hall", words)
            self.assertEqual(pipeline._in_order(page), page)

    def test_a_fence_in_a_picture_opens_no_code(self):
        for words, out in (("Town hall\n\nOpen daily\n```", "Town hall\n\nOpen daily"), ("```\nTown hall", "Town hall"), ("```python\nx = <b\n\ny = 2\n```\nTown hall", "x = &lt;b\n\ny = 2\nTown hall"),
                           ("~~~\nTown <script> hall\n~~~", "Town &lt;script> hall"), ("```Town hall\nOpen", "Town hall\nOpen"), ("```Town hall\nOpen\n```", "Town hall\nOpen"),
                           ("~~~Town hall\n~~~\n``` ~~~", "Town hall"), ("Type ``` to begin", "Type ``` to begin")):
            self.assertEqual(pipeline._in_order(self.TOWN.replace("Town hall", words) + "\n\nLast line"), self.TOWN.replace("Town hall", out) + "\n\nLast line", words)
        fence = self.TOWN.replace("</picture_text>", "</picture_text>\n<picture_text>```</picture_text>")
        self.assertEqual(pipeline._in_order(fence + "\n\nLast line"), self.TOWN + "\n\nLast line")
        page = "```python\nx = 1\n```\n\n" + self.TOWN
        self.assertEqual(pipeline._in_order(page), page)

    def test_a_footnote_without_its_table_is_a_line_of_text(self):
        table = "<table border=1><tr><td>1</td></tr></table>"
        for page in (f"{table}\n<footnote>* in tons</footnote>\n\nLast line", f"{table}\n<footnote>* in tons</footnote>\n<footnote>** in boxes</footnote>",
                     f"{table}\n<footnote>* in tons</footnote>\n\n```html\n<footnote>* in tons</footnote>\n```"):
            self.assertEqual(pipeline._in_order(page), page)
        self.assertEqual(pipeline._in_order(f"{table}\n\nA line\n\n<footnote>* in tons</footnote>"), f"{table}\n\nA line\n\n* in tons")

    def test_a_figure_in_order_stays_as_it_is(self):
        for page in (self.TOWN, self.TOWN.replace("\n</figure>", "\n<figcaption>Figure 1</figcaption>\n</figure>"), "```\n<figure>\n```", '<figure data-src="a.png">A plan</figure>',
                     self.TOWN.replace("\n<picture_text>Town", "\n<figcaption>Figure 1</figcaption>\n<picture_text>Town")):
            self.assertEqual(pipeline._in_order(page), page)


class Strips(unittest.TestCase):
    def test_a_strip_gets_paper(self):
        for size, wide in (((600, 2), (600, 3)), ((2, 600), (3, 600)), ((201, 1), (201, 2)), ((60000, 1), (60000, 300))):
            out = worker.sheet(Image.new("RGB", size, "black"))
            self.assertEqual(out.size, wide)
            self.assertLessEqual(max(out.size) / min(out.size), 200)
            self.assertEqual(int((np.asarray(out.convert("L")) == 0).sum()), size[0] * size[1])
        for size in ((200, 1), (1, 1), (1, 200), (3000, 15), (640, 480)):
            im = Image.new("RGB", size)
            self.assertIs(worker.sheet(im), im)

    def test_the_worker_hands_the_wide_picture_on(self):
        class Model(worker.CPUParser):
            def __init__(self):
                self.sizes = []

            def parse(self, images, penalty=1.0):
                self.sizes.append([im.size for im in images])
                return [("x", "length" if im.size == (600, 3) and penalty == 1.0 else "stop", 1) for im in images]
        std1 = ModuleType("atocr.std1")
        std1.validate_std1 = lambda text: []
        model = Model()
        with patch.dict(sys.modules, {"atocr": ModuleType("atocr"), "atocr.std1": std1}):
            out = worker.recognize(model, [Image.new("RGB", (600, 2)), Image.new("RGB", (64, 48))])
        self.assertEqual([r["finish"] for r in out], ["stop_rescued", "stop"])
        self.assertEqual(model.sizes, [[(600, 3), (64, 48)], [(600, 3)]])


if __name__ == "__main__":
    unittest.main()
