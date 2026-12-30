"""Arrows of flow charts."""
import math
import time
import unittest

from PIL import Image, ImageDraw, ImageFont

from atparser.mopd import links

FONT = ImageFont.load_default(size=18)


def chart(size, places, names, pairs, heads=True, title="", labels=()):
    image = Image.new("RGB", size, "white")
    draw = ImageDraw.Draw(image)
    half, high = 110, 28
    for a, b in pairs:
        (x, y), (u, v) = places[a], places[b]
        if abs(y - v) < 5:
            side = 1 if u > x else -1
            start, end = (x + side * half, y), (u - side * (half + 3), v)
        else:
            side = 1 if v > y else -1
            start, end = (x, y + side * high), (u, v - side * (high + 3))
        draw.line([start, end], fill="black", width=3)
        if heads:
            angle = math.atan2(end[1] - start[1], end[0] - start[0])
            draw.polygon([end] + [(end[0] - 15 * math.cos(angle + s), end[1] - 15 * math.sin(angle + s)) for s in (.45, -.45)], fill="black")
    for (x, y), name in zip(places, names):
        draw.rounded_rectangle([x - half, y - high, x + half, y + high], radius=10, outline="navy", width=3)
        draw.text((x, y), name, font=FONT, fill="black", anchor="mm")
    if title:
        draw.text((size[0] / 2, 30), title, font=ImageFont.load_default(size=26), fill="black", anchor="mm")
    for x, y, word in labels:
        draw.text((x, y), word, font=FONT, fill="black", anchor="mm")
    return image


def named(names, pairs):
    return sorted((names[a], names[b]) for a, b in pairs)


NAMES = ["Order", "Inspection of parts", "Pay", "Ship to the customer", "Archive records", "Close file"]
CHAIN = [(0, 1), (1, 2), (2, 3)]


class Arrows(unittest.TestCase):
    def check(self, image, steps, expected):
        self.assertEqual(sorted(links.arrows(image, steps)), expected)

    def test_chain_down(self):
        places = [(300, y) for y in (100, 210, 320, 430)]
        self.check(chart((600, 500), places, NAMES[:4], CHAIN), NAMES[:4], named(NAMES, CHAIN))

    def test_chain_against_the_eye(self):
        self.check(chart((600, 500), [(300, y) for y in (430, 320, 210, 100)], NAMES[:4], CHAIN), NAMES[:4], [])
        places = [(150, 100), (450, 100), (750, 100), (750, 250), (450, 250), (150, 250)]
        self.check(chart((900, 330), places, NAMES, [(i, i + 1) for i in range(5)]), NAMES, [])

    def test_name_at_a_wrong_place(self):
        places = [(300, y) for y in (100, 210, 320, 430)]
        self.check(chart((600, 500), places, NAMES[:4], CHAIN), [NAMES[i] for i in (0, 2, 1, 3)], [])

    def test_title(self):
        places = [(300, y) for y in (130, 240, 350, 460)]
        self.check(chart((600, 520), places, NAMES[:4], CHAIN, title="Handling of orders"), ["Handling of orders"] + NAMES[:4], named(NAMES, CHAIN))

    def test_folded_chain_with_names_of_one_width_is_unclear(self):
        names = ["Step A1", "Step A2", "Step A3", "Step A4"]
        image = chart((600, 330), [(150, 100), (450, 100), (450, 250), (150, 250)], names, CHAIN)
        self.check(image, names, [])

    def test_branch_with_title_and_labels(self):
        places = [(400, 110), (200, 290), (600, 290)]
        pairs = [(0, 1), (0, 2)]
        image = chart((800, 360), places, NAMES[:3], pairs, title="Handling of orders", labels=[(250, 185, "Yes"), (550, 185, "No")])
        self.check(image, ["Handling of orders", NAMES[0], "Yes", "No", NAMES[1], NAMES[2]], [])

    def test_join(self):
        places = [(150, 100), (550, 100), (350, 260), (350, 380)]
        pairs = [(0, 2), (1, 2), (2, 3)]
        self.check(chart((700, 450), places, NAMES[:4], pairs), NAMES[:4], [])

    def test_loop(self):
        places = [(150, 100), (500, 100), (500, 280), (150, 280)]
        pairs = CHAIN + [(3, 0)]
        self.check(chart((650, 360), places, NAMES[:4], pairs), [NAMES[i] for i in (0, 1, 3, 2)], [])

    def test_tree_without_heads(self):
        places = [(400, 100), (200, 260), (600, 260)]
        self.check(chart((800, 330), places, NAMES[:3], [(0, 1), (0, 2)], heads=False), NAMES[:3], [])

    def test_cards(self):
        places = [(150, 100), (450, 100), (150, 220), (450, 220)]
        self.check(chart((600, 300), places, NAMES[:4], []), NAMES[:4], [])

    def test_missing_line_and_missing_connector(self):
        places = [(300, y) for y in (100, 210, 320, 430)]
        self.check(chart((600, 500), places, NAMES[:4], CHAIN), NAMES[:3], [])
        self.check(chart((600, 500), places, NAMES[:4], CHAIN[:2]), NAMES[:4], [])

    def test_no_chart(self):
        self.check(Image.new("RGB", (5, 400), "white"), NAMES, [])
        self.check(Image.new("RGB", (800, 600), "black"), NAMES, [])
        self.check(chart((600, 200), [(300, 100)], NAMES[:1], []), NAMES[:1], [])

    def test_time(self):
        places = [(300, 80 + 100 * i) for i in range(6)]
        image = chart((600, 660), places, NAMES, [(i, i + 1) for i in range(5)])
        start = time.process_time()
        for _ in range(5):
            links.arrows(image, NAMES)
        self.assertLess((time.process_time() - start) / 5, .5)


if __name__ == "__main__":
    unittest.main()
