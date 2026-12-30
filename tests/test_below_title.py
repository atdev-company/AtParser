"""Lines below a title."""
import unittest
from PIL import Image, ImageDraw
from atparser.mopd import letters, pipeline

F = lambda text, typ="other": f'<figure data-type="{typ}">\n<picture_text>{text}</picture_text>\n</figure>'  # noqa: E731


def drawn(*tops, size=(600, 400)):
    im = Image.new("RGB", size, "white")
    for y in tops:
        for x in range(40, 340, 24):
            ImageDraw.Draw(im).rectangle((x, y, x + 3, y + 14), fill="black")
    return im


class Reader:
    batch_size = 4

    def __init__(self, *raw):
        self.raw, self.seen = list(raw), []

    def read(self, images):
        self.seen += images
        return [dict(raw=self.raw.pop(0), finish="stop", violations=[], ntok=9) for _ in images]


class BelowTheTitle(unittest.TestCase):
    def test_the_first_line_is_cut_off(self):
        rest = letters.below_first_line(drawn(20, 100, 200, 300))
        self.assertTrue(400 - 100 < rest.height < 400 - 34)

    def test_no_title_no_cut(self):
        self.assertIsNone(letters.below_first_line(drawn(300)))
        self.assertIsNone(letters.below_first_line(Image.new("RGB", (300, 200), "white")))

    def test_cards_become_lines_of_the_figure(self):
        rest = "<table border=1><tr><td>Elm<br>P-12</td><td>Oak<br>P-34</td></tr></table>"
        out = pipeline._joined(F("Preview"), rest)
        self.assertEqual(out, F("Preview\nElm\nP-12\nOak\nP-34"))

    def test_values_stay_a_table(self):
        rest = "<table border=1><tr><td>Elm</td><td>12</td><td>7</td></tr><tr><td>Oak</td><td>3</td><td>41</td></tr></table>"
        self.assertIn("<table border=1><tr><td>Elm</td><td>12</td>", pipeline._joined(F("Loads"), rest))

    def test_what_the_part_says_is_left_out(self):
        rest = '<figure data-type="map">\n<picture_text>Elm</picture_text>\n<picture_description>Elm has 100 inhabitants.</picture_description>\n</figure>'
        self.assertEqual(pipeline._joined(F("Places"), rest), F("Places\nElm", "map"))

    def test_only_a_richer_reading_counts(self):
        for raw, taken in ((F("Elm\nP-12\nOak\nP-34\nAsh\nP-56"), True), (F("Elm"), False), (F("Preview it"), False)):
            reader, info = Reader(raw), {"readings": [], "warnings": []}
            found = pipeline._below(reader, {7: ({"page": 1, "figure": 1}, F("Preview"), lambda: drawn(20, 100, 200))}, info)
            self.assertEqual((bool(found), len(reader.seen), info["readings"][0]["look"]), (taken and True, 1, 3))

    def test_the_caption_of_the_page_reading_counts_as_print(self):
        page = '<figure data-type="other">\n<figcaption>Preview</figcaption>\n<picture_text>Elm\nP-12</picture_text>\n</figure>'
        self.assertTrue(pipeline._page_covers(F("Preview"), page))


if __name__ == "__main__":
    unittest.main()
