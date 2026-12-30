"""Small and running slide pictures."""
import io
import re
import tempfile
import unittest
from pathlib import Path

from PIL import Image
from pptx import Presentation
from pptx.util import Pt

from atparser import figvlm
from atparser.convert import _native


def picture(colour, size=(60, 40)):
    out = io.BytesIO()
    Image.new("RGB", size, colour).save(out, "PNG")
    return out.getvalue()


LOGO, PHOTO, DOT, BACK = picture("navy"), picture("green"), picture("red", (8, 8)), picture("gray", (96, 54))


def deck(*slides):
    p = Presentation()
    p.slide_width, p.slide_height = Pt(960), Pt(540)
    for n, pics in enumerate(slides, 1):
        s = p.slides.add_slide(p.slide_layouts[5])
        s.shapes.title.text = f"Slide number {n}"
        for data, *box in pics:
            s.shapes.add_picture(io.BytesIO(data), *map(Pt, box))
    out = io.BytesIO()
    p.save(out)
    return out.getvalue()


def shown(data, read=True):
    with tempfile.TemporaryDirectory() as t:
        path = Path(t) / "a.pptx"
        path.write_bytes(data)
        token = figvlm.media.set({} if read else None)
        try:
            _native(str(path), t, str(Path(t) / "marked"), "pptx", {}, None, None, False)
        finally:
            figvlm.media.reset(token)
        md, page, out = next(iter(Path(t).rglob("*.md"))).read_text(), 1, []
        for m in re.finditer(r"<!-- page (\d+) -->|media/(\w+)\.png", md):
            if m[1]:
                page = int(m[1])
            else:
                out.append((page, m[2]))
        return out


class SlidePictures(unittest.TestCase):
    def test_a_running_logo_stands_once(self):
        data = deck(*[[(LOGO, 800, 20, 120, 40)]] * 5)
        self.assertEqual(shown(data), [(1, "image1")])
        self.assertEqual(shown(data, read=False), [])

    def test_a_small_photo_is_no_bullet(self):
        data = deck([(PHOTO, 100, 400, 86, 57), (DOT, 100, 200, 9, 9)], [])
        self.assertEqual(shown(data), [(1, "image1")])
        self.assertEqual(shown(data, read=False), [])

    def test_a_background_stays_out(self):
        self.assertEqual(shown(deck(*[[(BACK, 0, 0, 960, 540)]] * 5)), [])


if __name__ == "__main__":
    unittest.main()
