"""Picture data handed to the model."""
import io
from pathlib import Path
import sys
import tempfile
import types
import unittest
from unittest.mock import patch

import numpy as np
from PIL import Image, ImageDraw

from atparser.convert import convert
from atparser.mopd import flow_render, render, worker
from test_second_look_flow import Views, figure, png, run


def letters(mode, ink, ground, size=(400, 200)):
    im = Image.new(mode, size, ground)
    draw = ImageDraw.Draw(im)
    for y in range(20, size[1] - 20, 40):
        for x in range(20, size[0] - 20, 30):
            draw.rectangle([x, y, x + 8, y + 16], fill=ink)
    return im


def stored(im, kind="PNG", **options):
    out = io.BytesIO()
    im.save(out, kind, **options)
    return out.getvalue()


def of_file(raw, fmt="png"):
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / f"a.{fmt}"
        path.write_bytes(raw)
        return next(render.pages(path, fmt, [""], None, dict(warnings=[])))


def contrast(im, box=None):
    low, high = (im.crop(box) if box else im).convert("L").getextrema()
    return high - low


class ClearParts(unittest.TestCase):
    def views(self, im, kind="PNG", fmt="png", **options):
        raw = stored(im, kind, **options)
        return render.rgb(raw), of_file(raw, fmt)

    def test_dark_letters_stand_on_white(self):
        for mode, ink, ground in (("RGBA", (0, 0, 0, 255), (0, 0, 0, 0)), ("LA", (0, 255), (0, 0))):
            for im in self.views(letters(mode, ink, ground)):
                self.assertEqual(im.getpixel((2, 2)), (255, 255, 255))
                self.assertEqual(contrast(im), 255)

    def test_a_clear_colour_of_a_palette(self):
        im = letters("P", 1, 0)
        im.putpalette([0, 0, 0, 20, 20, 20] + [0] * 762)
        for fmt, kind in (("png", "PNG"), ("gif", "GIF")):
            for view in self.views(im, kind, fmt, transparency=0):
                self.assertGreater(contrast(view), 200)

    def test_light_letters_stand_on_a_darker_ground(self):
        for ink in ((255, 255, 255, 255), (255, 250, 230, 255)):
            for im in self.views(letters("RGBA", ink, (255, 255, 255, 0))):
                self.assertGreater(contrast(im), 100)

    def test_light_and_dark_letters_are_both_seen(self):
        im = letters("RGBA", (255, 255, 255, 255), (0, 0, 0, 0))
        im.paste(letters("RGBA", (0, 0, 0, 255), (0, 0, 0, 0), (200, 200)), (200, 0))
        for view in self.views(im):
            self.assertGreater(contrast(view, (0, 0, 190, 200)), 100)
            self.assertGreater(contrast(view, (210, 0, 400, 200)), 100)

    def test_a_light_part_inside_a_dark_outline_changes_nothing(self):
        im = Image.new("RGBA", (400, 200), (0, 0, 0, 0))
        ImageDraw.Draw(im).rectangle([20, 20, 380, 180], fill=(255, 255, 255, 255), outline=(0, 0, 0, 255), width=3)
        for view in self.views(im):
            self.assertEqual(view.getpixel((2, 2)), (255, 255, 255))

    def test_a_sheet_with_soft_edges_stands_on_white(self):
        im = letters("RGBA", (0, 0, 0, 255), (250, 250, 251, 255))
        ImageDraw.Draw(im).rectangle([0, 0, 399, 199], outline=(120, 120, 120, 60), width=2)
        for view in self.views(im):
            self.assertGreater(min(view.getpixel((0, 0))), 200)


class Depth(unittest.TestCase):
    def test_sixteen_bits(self):
        for ink, ground in ((20000, 65535), (300, 4095), (0, 65535)):
            values = np.full((200, 400), ground, "uint16")
            values[40:60, 40:200] = ink
            for kind, fmt in (("PNG", "png"), ("TIFF", "tif")):
                raw = stored(Image.fromarray(values), kind)
                for view in (render.rgb(raw), of_file(raw, fmt)):
                    ink_seen, ground_seen = view.convert("L").getextrema()
                    self.assertEqual(ground_seen, 255)
                    self.assertAlmostEqual(ink_seen, 255 * ink / ground, delta=8)

    def test_fractions(self):
        values = np.ones((200, 400), "float32")
        values[40:60, 40:200] = .1
        self.assertGreater(contrast(render.rgb(stored(Image.fromarray(values), "TIFF"))), 200)

    def test_an_even_picture_stays_what_it_is(self):
        self.assertEqual(render.rgb(stored(Image.fromarray(np.zeros((20, 20), "uint16")))).getextrema(), ((0, 0),) * 3)


class CutOff(unittest.TestCase):
    def test_the_part_that_is_there_is_read(self):
        im = letters("RGB", (0, 0, 0), (255, 255, 255), (800, 800))
        im.paste(Image.effect_noise((800, 300), 60).convert("RGB"), (0, 500))
        for kind, fmt in (("PNG", "png"), ("JPEG", "jpg")):
            raw = stored(im, kind)
            for cut in (raw[:len(raw) * 6 // 10], raw[:-2]):
                for view in (render.rgb(cut), of_file(cut, fmt)):
                    self.assertGreater(contrast(view.resize((800, 800)), (0, 0, 800, 100)), 200)

    def test_the_setting_of_the_caller_stays(self):
        from PIL import ImageFile
        raw = stored(letters("RGB", (0, 0, 0), (255, 255, 255)))
        render.rgb(raw[:-30])
        self.assertFalse(ImageFile.LOAD_TRUNCATED_IMAGES)
        with self.assertRaises(OSError):
            Image.open(io.BytesIO(raw[:-200])).load()


class Sizes(unittest.TestCase):
    def test_a_very_large_picture_is_read_smaller(self):
        raw = stored(Image.new("L", (10000, 8000), 255), compress_level=1)
        im = render.rgb(raw)
        self.assertLessEqual(im.width * im.height, 64_000_000)
        self.assertAlmostEqual(im.width / im.height, 1.25, places=2)

    def test_a_line_is_no_picture_to_read(self):
        for size in ((900, 1), (1, 700), (1, 1), (1000, 4)):
            for mode in ("image", "page_hybrid"):
                model = Views(figure("Invented words"), figure("Invented words"), "# Report\n\nFirst paragraph.\n\nLast paragraph.")
                out, record = run("# Report\n\nFirst paragraph.\n\n![source](a.png)\n\nLast paragraph.\n", {"a.png": png(size)}, model, mode)
                self.assertNotIn("Invented", out)
                self.assertEqual(model.seen.count("first"), 0)
                self.assertIn("a.png", out)

    def test_a_small_picture_is_read(self):
        model = Views(figure("Tiny"), "", "")
        out, _ = run("Text\n\n![source](a.png)\n", {"a.png": png((60, 14))}, model, "image")
        self.assertIn("Tiny", out)


class Refused(unittest.TestCase):
    def test_a_picture_the_model_cannot_take_does_not_cost_the_others(self):
        class Model:
            def parse(self, images, sampling=None):
                if any(max(im.size) >= 200 * min(im.size) for im in images):
                    raise ValueError("absolute aspect ratio must be smaller than 200")
                return [(f"{im.width} wide", "stop", 3) for im in images]
        images = [Image.new("RGB", size) for size in ((30, 30), (600, 1), (40, 30))]
        std1 = types.ModuleType("atocr.std1")
        std1.validate_std1 = lambda text: []
        with patch.dict(sys.modules, {"atocr": types.ModuleType("atocr"), "atocr.std1": std1}):
            rows = worker.recognize(Model(), images)
        self.assertEqual([r["raw"] for r in rows], ["30 wide", "", "40 wide"])
        self.assertNotIn(rows[1]["finish"], ("stop", "stop_rescued"))
        self.assertIn("ratio", rows[1]["violations"][0])

    def test_such_a_file_keeps_what_the_parser_says(self):
        model = Views(dict(raw="", finish="refused", ntok=0, violations=["ratio"]), "", dict(raw="", finish="refused", ntok=0, violations=["ratio"]))
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "a.png").write_bytes(png((1000, 4)))
            for mode in ("image", "page_hybrid"):
                _, _, stats = convert(str(Path(tmp) / "a.png"), tmp + "/out", mode=mode, model=model, log=None)
                self.assertEqual(stats["accepted"], 0)
                self.assertIn("<figure", (Path(tmp) / "out/a.md").read_text())


class DrawnPages(unittest.TestCase):
    def test_the_drawn_page_shows_the_same_picture(self):
        tag = '<figure data-kind="image" data-src="a.png"></figure>'
        for im in (letters("RGBA", (255, 255, 255, 255), (255, 255, 255, 0)), letters("RGBA", (0, 0, 0, 255), (0, 0, 0, 0))):
            page, = flow_render.render("", "html", [tag], lambda *a: stored(im))
            self.assertGreater(contrast(page), 100)


if __name__ == "__main__":
    unittest.main()
