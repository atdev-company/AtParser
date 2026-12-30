"""Mock-up decorations."""
import unittest

from PIL import Image, ImageDraw

from atparser.mopd import docpic, mocks


def window(buttons=True, fields=4):
    im = Image.new("RGB", (1000, 600), (238, 242, 246))
    d = ImageDraw.Draw(im)
    d.rectangle((0, 0, 1000, 50), fill=(20, 24, 48))
    if buttons:
        for x, c in ((24, (255, 95, 86)), (54, (255, 189, 46)), (84, (39, 201, 63))):
            d.ellipse((x - 8, 17, x + 8, 33), fill=c)
    for i in range(fields):
        d.rounded_rectangle((600, 90 + 80 * i, 940, 140 + 80 * i), 10, fill="white", outline=(130, 130, 160), width=2)
    return im


def previews(strips=True):
    im = Image.new("RGB", (900, 500), (246, 248, 252))
    d = ImageDraw.Draw(im)
    for x in (30, 320, 610):
        d.rectangle((x, 60, x + 260, 300), fill="white")
        for i, w in enumerate((220, 180, 205, 160, 210) if strips else ()):
            d.rectangle((x + 15, 150 + 28 * i, x + 15 + w, 159 + 28 * i), fill=(222, 224, 232))
    return im


TABLE = "Title\n\n<table border=1><tr><td>General</td><td>06:55</td></tr><tr><td>Logs</td><td>24 items</td></tr><tr><td>Alerts</td><td>17 days</td></tr></table>"


class Mocks(unittest.TestCase):
    def test_window_buttons(self):
        self.assertTrue(mocks.window_buttons(window()))
        self.assertFalse(mocks.window_buttons(window(buttons=False)))

    def test_hinted_lines(self):
        self.assertGreaterEqual(mocks.hinted_lines(previews()), docpic.HINTED)
        self.assertEqual(mocks.hinted_lines(previews(strips=False)), 0)

    def test_table_read_from_a_window_or_from_previews_stays_a_figure(self):
        self.assertEqual(docpic.read_as(TABLE, window())[0], "figure")
        self.assertEqual(docpic.read_as(TABLE, previews())[0], "figure")

    def test_plan(self):
        cell = "<td>{}<br>{}</td>"
        rooms = "<table><tr>" + cell.format("North Quay", "C-630") + cell.format("Toll House", "B-128") + "</tr><tr>" + cell.format("Beech Drive", "B-524") + cell.format("Orchard Way", "F-317") + "</tr></table>"
        self.assertTrue(docpic._plan([rooms]))
        self.assertFalse(docpic._plan([rooms.replace("C-630", "1,200")]))
        self.assertFalse(docpic._plan([TABLE.split("\n\n")[1]]))


if __name__ == "__main__":
    unittest.main()
