"""Small pictures of PDF pages."""
import tempfile
import unittest
from pathlib import Path

from PIL import Image, ImageDraw

import atparser
from atparser.convert import convert
from test_inner_figures import pdf
from test_second_look_flow import Views, figure

SEEN = "# Report\n\nFirst paragraph.\n\nLast paragraph."


def line(words="Moved to Tuesday"):
    im = Image.new("RGB", (640, 64), "white")
    ImageDraw.Draw(im).text((10, 8), words, fill="navy", font_size=44)
    return im


class Small(unittest.TestCase):
    def merged(self, mode, reading, size=(160, 16), page=SEEN):
        with tempfile.TemporaryDirectory() as t:
            source = Path(t) / "a.pdf"
            source.write_bytes(pdf(line(), size))
            self.assertNotIn("<figure", atparser.to_markdown(str(source)))
            _, _, stats = convert(str(source), t + "/out", mode=mode, model=Views(reading, reading, page), log=None)
            return (Path(t) / "out/a.md").read_text(), stats

    def test_words_are_kept_at_their_place(self):
        for mode in ("image", "page_hybrid"):
            for size in ((160, 16), (200, 11)):
                with self.subTest(mode, size=size):
                    out, _ = self.merged(mode, figure("Moved to Tuesday", kind="other"), size)
                    self.assertLess(out.index("First paragraph."), out.index("Moved to Tuesday"))
                    self.assertLess(out.index("Moved to Tuesday"), out.index("Last paragraph."))
                    self.assertNotIn("data-minor", out)

    def test_a_formula_goes_into_the_text(self):
        for mode in ("image", "page_hybrid"):
            out, _ = self.merged(mode, "$$E = m c^{2}$$")
            self.assertIn("$$E = m c^{2}$$", out)
            self.assertEqual(out.count("<figure"), 1)
            self.assertNotIn("data-minor", out)

    def test_an_ornament_stays_out(self):
        for mode in ("image", "page_hybrid"):
            for reading in ('<figure data-type="icon">\n<picture_description>A blue arrow</picture_description>\n</figure>', ""):
                with self.subTest(mode, reading=reading):
                    out, _ = self.merged(mode, reading)
                    self.assertNotIn("<figure", out)
                    self.assertIn("First paragraph.\n\nLast paragraph.", out)

    def test_an_ornament_asks_for_no_more_page_readings(self):
        reading = '<figure data-type="icon">\n<picture_description>A blue arrow</picture_description>\n</figure>'
        _, stats = self.merged("page_hybrid", reading)
        self.assertNotIn("tiles", str(stats))


if __name__ == "__main__":
    unittest.main()
