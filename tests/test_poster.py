"""Posters versus text sheets."""
from io import BytesIO
import unittest
from unittest import mock

from PIL import Image, ImageDraw

from atparser.mopd import core, docpic, pipeline, poster

EVENT = ("# Harbour days\n\nThe harbour opens its gates to all visitors on the second weekend of June.\n\n12 and 13 June 2026, 10:00 to 18:00\n\n"
         '<figure data-type="natural_image">\n<picture_description>A red boat.</picture_description>\n</figure>\n\n- parade of the ships\n- concert on the lawn\n\n'
         "Entry is free, bring your friends and a warm coat for the evening.")
PROGRAMME = EVENT + ("\n\n## Programme\n\n<table><tr><td>10:00</td><td>Opening</td></tr><tr><td>11:00</td><td>Parade</td></tr><tr><td>14:00</td><td>Concert</td></tr></table>"
                     "\n\nHarbour office, pier 4\n\nTelephone 555 0142")
PARAGRAPH = "The harbour office tells all crews that the north pier stays closed until the works on the walkway are finished and the new lamps are mounted. "
LINES = "\n\n".join(("Harbour office, pier 4", "Please keep the walkway free for the crews of the ships.", "Bicycles stand at the gate and not at the railing.",
                     "The office opens at eight and closes at five on working days.", "Ask the guard for the key of the net loft."))
STROKES = (((0, 0, .2, 1), (0, 0, 1, .16), (0, .42, .8, .58), (0, .84, 1, 1)), ((0, 0, .2, 1), (.8, 0, 1, 1), (0, .42, 1, .58)), ((0, 0, .2, 1), (0, .84, 1, 1)),
           ((.4, 0, .6, 1), (0, 0, 1, .16)), ((0, 0, .2, 1), (.8, 0, 1, 1), (0, .84, 1, 1)))


def write(image, x, y, high, letters, ink):
    draw = ImageDraw.Draw(image)
    for i in range(letters):
        for a, b, c, d in STROKES[i % 5]:
            left, top = round(x + .7 * high * a), round(y + high * b)
            draw.rectangle((left, top, max(left, round(x + .7 * high * c) - 1), max(top, round(y + high * d) - 1)), fill=ink)
        x += high * (1.4 if i % 6 == 5 else .95)
    return image


def sheet(title=26, ground="white", ink="black", lines=30, size=(800, 1130)):
    image = ground.copy() if isinstance(ground, Image.Image) else Image.new("RGB", size, ground)
    for i in range(2):
        write(image, 60, 60 + i * 1.5 * title, title, min(24, int(680 / title)), ink)
    for i in range(lines):
        write(image, 60, 100 + 3 * title + i * 28, 14, 46, ink)
    return image


def gradient(top, foot, size=(800, 1130)):
    ramp = Image.linear_gradient("L").resize(size)
    return Image.composite(Image.new("RGB", size, foot), Image.new("RGB", size, top), ramp)


def panels():
    image = gradient((255, 214, 226), (206, 220, 255))
    ImageDraw.Draw(image).rounded_rectangle((40, 420, 760, 800), 20, fill="white")
    return image


def page():
    image = sheet(lines=14)
    picture = write(Image.new("RGB", (680, 420), (30, 120, 60)), 180, 80, 40, 8, "white")
    image.paste(write(picture, 220, 200, 20, 14, "white"), (60, 620))
    return image


class Measures(unittest.TestCase):
    def test_letters_of_every_size(self):
        for high in (12, 20, 45, 90, 200):
            for ground, ink in (("white", "black"), ((20, 30, 90), "white"), ((240, 200, 60), (120, 20, 30))):
                found = poster.lettering(write(Image.new("RGB", (1400, 700), ground), 40, 100, high, 6, ink))
                self.assertGreaterEqual(sum(abs(v * 1400 - high) <= .1 * high + 1 for v in found[:, 0]), 5, (high, ground, found[:, 0] * 1400))

    def test_a_few_shapes_are_no_lettering(self):
        image = Image.new("RGB", (800, 600), "white")
        draw = ImageDraw.Draw(image)
        draw.rectangle((100, 100, 180, 300), fill="black")
        draw.ellipse((400, 100, 560, 260), outline="black", width=12)
        self.assertEqual(poster.measure(image)[:2], (0., 0.))

    def test_the_bars_of_a_chart_are_no_letters(self):
        image = Image.new("RGB", (800, 600), "white")
        for i, high in enumerate((220, 310, 180, 260, 150)):
            ImageDraw.Draw(image).rectangle((100 + 125 * i, 500 - high, 140 + 125 * i, 500), fill=(30, 90, 160))
            write(image, 95 + 125 * i, 520, 16, 4, "black")
        self.assertFalse([v for v, _, down, _ in poster.lettering(image) if v * 800 > 100 and not 510 < down * 800 < 545])

    def test_a_picture_without_letters(self):
        self.assertEqual(poster.measure(Image.new("RGB", (400, 300), "white")), (0., 0., 1.))
        self.assertFalse(poster.designed(Image.new("RGB", (9, 9), "red")))

    def test_paper_has_one_ground(self):
        for ground in ("white", (244, 226, 190), (255, 224, 232), gradient("white", (170, 170, 170))):
            self.assertGreater(poster.paper(sheet(ground=ground)), .8)
        self.assertLess(poster.paper(sheet(ground=(20, 40, 110), ink="white")), .1)
        self.assertLess(poster.paper(panels()), poster.PAPER)

    def test_the_desk_around_a_photographed_sheet_does_not_count(self):
        desk = Image.new("RGB", (1200, 1600), (96, 66, 44))
        desk.paste(sheet(40, gradient((250, 246, 236), (176, 172, 164)), lines=12), (200, 230))
        self.assertLess(poster.paper(desk), .6)
        self.assertGreater(poster.measure(desk)[2], poster.PAPER)

    def test_the_print_itself_is_no_ground(self):
        image = sheet(70, lines=0)
        for i in range(8):
            write(image, 60, 280 + 96 * i, 48, 14, "black")
        self.assertGreater(poster.measure(image)[2], .95)

    def test_only_the_ground_around_the_print_counts(self):
        self.assertLess(poster.paper(page()), .75)
        self.assertGreater(poster.measure(page())[2], poster.PAPER)


class Picture(unittest.TestCase):
    def test_display_type_on_a_ground_of_its_own(self):
        self.assertTrue(poster.designed(sheet(60, (20, 40, 110), "white", 10)))
        self.assertTrue(poster.designed(sheet(60, panels(), lines=10)))

    def test_a_sheet_of_text_on_any_ground(self):
        self.assertFalse(poster.designed(sheet()))
        self.assertFalse(poster.designed(sheet(ground=(255, 224, 232))))
        self.assertFalse(poster.designed(sheet(ground=(20, 40, 110), ink="white")))

    def test_a_page_with_a_picture_is_no_poster(self):
        self.assertFalse(poster.designed(page()))

    def test_small_print_in_a_picture_does_not_make_the_text_display_type(self):
        image = Image.new("RGB", (800, 1130), "white")
        for i in range(5):
            write(image, 60, 80 + 40 * i, 20, 34, "black")
        for i in range(10):
            write(image, 60, 400 + 12 * i, 6, 100, "black")
        self.assertFalse(poster.designed(image))
        with mock.patch.multiple(poster, FINE=0, _SEEN={}):
            self.assertTrue(poster.designed(image))

    def test_a_page_with_an_empty_margin(self):
        design = sheet(38, panels(), lines=10)
        framed = Image.new("RGB", (1000, 1330), "white")
        framed.paste(design, (100, 100))
        self.assertLess(poster.measure(framed)[2], poster.PAPER)
        self.assertEqual([poster.designed(design), poster.designed(framed)], [True, False])
        green = Image.new("RGB", (1000, 1330), (232, 240, 212))
        green.paste(design, (100, 100))
        self.assertTrue(poster.designed(green))

    def test_a_coloured_head_is_no_poster(self):
        image = sheet(20)
        ImageDraw.Draw(image).rectangle((0, 0, 800, 200), fill=(20, 60, 150))
        write(image, 60, 80, 34, 14, "white")
        self.assertFalse(poster.designed(image))

    def test_on_plain_paper_a_title_must_be_huge(self):
        self.assertFalse(poster.designed(sheet(36, lines=10)))
        self.assertTrue(poster.designed(sheet(90, lines=10)))

    def test_a_stamp_and_bars_on_a_notice(self):
        image = sheet(16)
        draw = ImageDraw.Draw(image)
        draw.ellipse((300, 950, 460, 1110), outline="black", width=12)
        draw.rectangle((500, 950, 560, 1110), fill="black")
        draw.rectangle((600, 950, 660, 1110), fill="black")
        self.assertFalse(poster.designed(image))

    def test_the_size_of_the_file_does_not_matter(self):
        for picture in (sheet(60, (20, 40, 110), "white", 10), sheet(60, panels(), lines=10), sheet(), sheet(ground=(255, 224, 232))):
            answers = {poster.designed(picture.resize([round(v * k) for v in picture.size], Image.LANCZOS)) for k in (.5, .8, 1, 2)}
            self.assertEqual(len(answers), 1)

    def test_the_answer_is_remembered(self):
        image = sheet(61, (20, 40, 110), "white", 10)
        with mock.patch.object(poster, "lettering", side_effect=poster.lettering) as measured:
            self.assertEqual([poster.designed(image), poster.designed(image.copy())], [True, True])
            self.assertLessEqual(measured.call_count, 1)


class Decision(unittest.TestCase):
    loud, quiet = sheet(60, (20, 40, 110), "white", 10), sheet()

    @mock.patch.object(poster, "MODE", "figure")
    def test_the_picture_decides_in_both_modes(self):
        for reading in (EVENT, PROGRAMME):
            self.assertEqual(docpic.read_as(reading, self.loud), ("figure", "infographic"))
            self.assertIsNone(docpic.why(reading, self.loud))
            self.assertNotEqual((docpic.read_as(reading, self.quiet) or ("body",))[0], "figure")
        self.assertNotEqual((docpic.read_as(EVENT) or ("body",))[0], "figure", "no picture to look at")

    def test_what_the_reading_knows(self):
        table = "# Tides\n\n<table><tr><td>Station</td><td>High water</td></tr><tr><td>North pier</td><td>09:40 and 21:55</td></tr></table>\n\nSource: harbour office"
        receipt = "Harbour Cafe\n\nPier 4\n\n12/06/2026 14:20\n\nCoffee 3.50\n\nFish soup 12.00\n\nBread 2.50\n\nTotal 18.00\n\nCard 18.00"
        code = "for name in names:\n    print(name, names[name])\n    count += 1\nprint(count)"
        for reading in (table, "# News\n\n" + "\n\n".join([PARAGRAPH * 2] * 3), LINES, receipt, code):
            self.assertNotEqual((docpic.read_as(reading, self.loud) or ("body",))[0], "figure", reading[:30])

    def test_a_page_of_a_report_whatever_its_ground(self):
        chart = '<figure data-type="chart">\n<picture_text>2024 2025 2026</picture_text>\n<picture_description>Bars.</picture_description>\n</figure>'
        for more in (chart, "<page_number>12</page_number>"):
            parts = core.blocks(EVENT + "\n\n" + more)
            self.assertTrue(poster.is_poster(core.blocks(EVENT), None, self.loud))
            self.assertFalse(poster.is_poster(parts, None, self.loud), more)

    def test_only_what_would_become_markdown_is_asked(self):
        chart = '# Ships\n\n<figure data-type="chart">\n<picture_text>2024 2025 2026\n12 15 19</picture_text>\n<picture_description>Bars.</picture_description>\n</figure>'
        self.assertFalse(docpic.by_form(core.blocks(chart)))
        self.assertNotEqual(docpic.read_as(chart, self.loud), ("figure", "infographic"))

    def test_a_figure_that_a_rule_would_unpack_is_asked_too(self):
        reading = '<figure data-type="infographic">\n<picture_text>Harbour days\n1. Parade of the ships\n2. Concert on the lawn</picture_text>\n</figure>'
        parts = core.blocks(reading)
        self.assertEqual([poster.is_poster(parts, "wrapped", v) for v in (self.loud, self.quiet)], [True, False])
        self.assertEqual(docpic.page(reading, lambda: self.loud), reading, "one figure already")

    def test_the_picture_may_be_opened_late(self):
        self.assertEqual(docpic.read_as(EVENT, lambda: self.loud), ("figure", "infographic"))

    def test_one_switch_for_posters_that_are_mostly_text(self):
        self.assertFalse(poster.rich(core.blocks(EVENT)))
        self.assertFalse(poster.rich(core.blocks(PROGRAMME)), "too few words for a sheet")
        full = PROGRAMME + "\n\n## Rules\n\n" + "\n\n".join(f"{n}. {v}" for n, v in enumerate(LINES.split("\n\n") * 2, 1))
        self.assertTrue(poster.rich(core.blocks(full)))
        with mock.patch.object(poster, "MODE", "body"):
            self.assertEqual(docpic.read_as(EVENT, self.loud), ("figure", "infographic"))
            self.assertNotEqual((docpic.read_as(full, self.loud) or ("body",))[0], "figure")

    def test_the_rule_can_be_switched_off(self):
        with mock.patch.object(poster, "MODE", "0"):
            self.assertNotEqual((docpic.read_as(EVENT, self.loud) or ("body",))[0], "figure")


class ScannedPage(unittest.TestCase):
    SCAN = '<figure data-kind="image" data-src="page1.png" data-ocr="needed"></figure>'

    @mock.patch.object(poster, "MODE", "figure")
    def test_only_a_poster_becomes_a_figure(self):
        loud, quiet = lambda: Decision.loud, lambda: Decision.quiet
        short = "# Harbour days\n\n12 and 13 June 2026\n\nPier 4\n\nEntry is free"
        self.assertFalse(docpic.by_form(core.blocks(short)))
        for reading in (EVENT, PROGRAMME, short):
            self.assertEqual([core.kind(b) for b in core.blocks(docpic.page(reading, loud))], ["figure"])
            self.assertEqual(docpic.page(reading, quiet), reading)
        self.assertEqual(docpic.page(LINES, loud), LINES)
        with mock.patch.object(poster, "PAGES", "0"):
            self.assertEqual(docpic.page(EVENT, loud), EVENT)

    def test_with_a_margin_it_is_a_page_however_large_its_letters(self):
        for ground in ("white", (226, 222, 214)):
            framed = Image.new("RGB", (1000, 1330), ground)
            framed.paste(sheet(90, ground, lines=10), (100, 100))
            self.assertTrue(poster.margin(framed))
            self.assertTrue(poster.designed(framed))
            self.assertEqual(docpic.page(EVENT, lambda: framed), EVENT)
        for picture in (Decision.loud, sheet(60, panels(), lines=10), Image.new("RGB", (9, 9), "white")):
            self.assertFalse(poster.margin(picture))

    def resolver(self, image):
        def give(attrs, n):
            image.save(buf := BytesIO(), "PNG")
            return buf.getvalue()
        give.fmt, give.duplicates = "pdf", ()
        return give

    def test_picture_only(self):
        class Reader:
            batch_size = 4

            def read(self, images):
                return [dict(raw=EVENT, finish="stop", ntok=9, violations=[]) for _ in images]
        pages = {name: pipeline._pictures([self.SCAN], self.resolver(image), Reader(), {"warnings": [], "readings": []})[0]
                 for name, image in (("loud", Decision.loud), ("quiet", Decision.quiet))}
        self.assertEqual([core.kind(b) for b in core.blocks(pages["loud"])], ["figure"])
        self.assertIn("parade of the ships", pages["loud"])
        self.assertIn("A red boat.", pages["loud"])
        self.assertEqual(pages["quiet"], EVENT)

    def test_page_readings(self):
        native = ["The parser read this page.", self.SCAN, self.SCAN]
        pages = pipeline._scanned([EVENT, EVENT, ""], native, self.resolver(Decision.loud))
        self.assertEqual((pages[0], pages[2]), (EVENT, ""))
        self.assertEqual(pages[1], poster.figure(core.blocks(EVENT)))
        self.assertEqual(pipeline._scanned([EVENT], [self.SCAN], lambda attrs, n: b"no picture"), [EVENT])


class Writer(unittest.TestCase):
    @mock.patch.object(poster, "MODE", "figure")
    def test_every_word_stays_in_one_tag(self):
        reading = PROGRAMME + ('\n\n<figure data-type="infographic">\n<picture_text>Way to the pier</picture_text>\n<table><tr><td>Bus 4</td><td>every 10 minutes</td></tr></table>\n'
                               "<picture_description>A plan.</picture_description>\n</figure>")
        out = pipeline._read_into('<figure data-kind="image" data-src="a.png"></figure>', reading, False, docpic.read_as(reading, Decision.loud))
        self.assertEqual(len(core.blocks(out)), 1)
        self.assertIn('data-type="infographic"', out)
        places = [out.index(text) for text in ("Harbour days", "parade of the ships", "11:00", "Parade", "Telephone 555 0142", "Way to the pier", "Bus 4", "every 10 minutes")]
        self.assertEqual(places, sorted(places))
        self.assertIn("A red boat. A plan.", out)
        self.assertNotIn("# ", out)


if __name__ == "__main__":
    unittest.main()
