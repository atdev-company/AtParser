"""Second look at picture kind."""
import unittest
from unittest import mock

from PIL import Image, ImageDraw

from atparser.mopd import core, pipeline, pose, poster

CARD = ("# Harbour days\n\nThe harbour opens its gates to all visitors on the second weekend of June.\n\n"
        "Twelve ships show their cabins, engines and sails from the morning until the evening bell.\n\n"
        '<figure data-type="natural_image">\n<picture_description>A red boat.</picture_description>\n</figure>\n\n## Programme\n\n- 10:00 parade\n- 14:00 concert')
RECEIPT = "Harbour Cafe\n\nPier 4\n\n12/06/2026 14:20\n\nCoffee 3.50\n\nFish soup 12.00\n\nBread 2.50\n\nTotal 18.00\n\nCard 18.00"
NOTICE = ("# Rules for the pier\n\nPlease keep the walkway free for the crews of the ships at all times of the day.\n\n"
          "Bicycles stand at the gate and may not be tied to the railing of the pier.\n\nThe harbour office opens at eight and closes at five on working days.")
TABLE = "# Tides\n\n<table><tr><td>Station</td><td>High water</td></tr><tr><td>North pier</td><td>09:40 and 21:55</td></tr></table>"

PROGRAMME = ("# Forum on the future of the harbour\n\nDate: 12 June 2026, 10:00 to 16:30\n\nPlace: Harbour hall, second floor\n\n"
             '<figure data-type="logo">\n<picture_text>Harbour office</picture_text>\n</figure>\n\n## Programme\n\n'
             + "\n".join(f"- {h}:00 {t}" for h, t in zip(range(10, 23), (
                 "Opening by the harbour master", "Report on the new pier", "Questions of the guests", "Lunch in the net loft", "The fishing fleet",
                 "Sails and engines", "Coffee and cake", "Work in the docks", "The school of the crews", "Walk along the quay", "Votes and results",
                 "Closing words", "Music on the lawn"))))


def sheet(ground, ink="black", shade=0):
    im = Image.new("RGB", (600, 800), ground)
    draw = ImageDraw.Draw(im)
    for y in range(40, 760, 24):
        draw.rectangle((50, y, 540, y + 3), fill=ink)
    if shade:
        ramp = Image.linear_gradient("L").resize(im.size).point(lambda v: shade * v // 255)
        im = Image.composite(Image.new("RGB", im.size, "black"), im, ramp)
    return im


class Colour(unittest.TestCase):
    def test_paper_and_shade_have_no_colour(self):
        for ground in ("white", (236, 232, 224), (205, 205, 205), "black"):
            self.assertEqual(pose.coloured(sheet(ground)), 0., ground)
        self.assertEqual(pose.coloured(sheet("white", shade=90)), 0.)

    def test_a_coloured_ground_has(self):
        for ground in ((20, 60, 150), (255, 230, 120)):
            self.assertGreater(pose.coloured(sheet(ground)), .8, ground)


class Decision(unittest.TestCase):
    def ask(self, reading, ground, pages=(), ink="black"):
        return pose.is_picture(core.blocks(reading), sheet(ground, ink), list(pages))

    def test_the_look_speaks_against_a_document(self):
        self.assertTrue(self.ask(CARD, (20, 60, 150)))
        self.assertFalse(self.ask(CARD, "white"))

    def test_the_page_speaks_against_a_document(self):
        seen = ('Text around\n\n<figure data-type="infographic">\n<picture_text>Harbour days\nThe harbour opens its gates to all visitors '
                "on the second weekend of June.\nProgramme</picture_text>\n</figure>")
        self.assertTrue(self.ask(CARD, "white", [seen], (200, 30, 40)))
        self.assertFalse(self.ask(CARD, "white", [CARD], (200, 30, 40)))
        self.assertFalse(self.ask(CARD, "white", [seen]), "a form in black print")

    def test_coloured_paper_is_paper(self):
        for ground in ((255, 230, 120), (200, 230, 250)):
            self.assertFalse(self.ask(CARD, ground), ground)
        seen = '<figure data-type="infographic">\n<picture_text>' + core._TAG.sub("", CARD).replace("# ", "") + "</picture_text>\n</figure>"
        self.assertTrue(self.ask(CARD, (255, 230, 120), [seen]), "the page may still speak against it")

    def test_a_page_with_an_empty_margin_is_paper(self):
        im = sheet((20, 60, 150))
        self.assertTrue(pose.is_picture(core.blocks(CARD), im, []))
        framed = Image.new("RGB", (700, 900), "white")
        framed.paste(im, (50, 50))
        self.assertFalse(pose.is_picture(core.blocks(CARD), framed, []))

    def test_a_poster_that_is_to_be_unpacked_stays_in_the_body(self):
        with mock.patch.object(poster, "MODE", "body"):
            drawing = '\n\n<figure data-type="natural_image">\n<picture_description>A red boat.</picture_description>\n</figure>'
            self.assertFalse(self.ask(PROGRAMME + drawing, (20, 60, 150)), "two headings and the words of a sheet")
            self.assertTrue(self.ask(PROGRAMME.replace("## Programme", "Programme") + drawing, (20, 60, 150)), "one heading")
            self.assertTrue(self.ask(CARD, (20, 60, 150)), "two headings, but only a card")

    def test_tables_and_code_are_left_alone(self):
        self.assertFalse(self.ask(TABLE, (20, 60, 150)))
        self.assertFalse(self.ask("# a.py\n\n```\nfor name in names:\n    print(name, names[name])\n```", "black"))

    def test_what_docpic_knows_by_its_words_stays_a_document(self):
        self.assertEqual(pose.in_body(core.blocks(RECEIPT), sheet((120, 30, 30))), "receipt")
        self.assertFalse(self.ask(RECEIPT, (120, 30, 30)))

    def test_what_docpic_knows_by_its_print_stays_a_document(self):
        text = "Host quay\nHostName 10.0.4.7\nUser harbour\nIdentityFile ~/.ssh/quay.key\nHost lock\nHostName 10.0.4.9\nUser keeper"
        im = Image.new("RGB", (420, 200), (20, 60, 150))
        draw = ImageDraw.Draw(im)
        for row, line in enumerate(text.split("\n")):
            for column, letter in enumerate(line):
                if letter != " ":
                    draw.rectangle([20 + 11 * column + ord(letter) % 3, 20 + 22 * row, 28 + 11 * column - ord(letter) % 3, 31 + 22 * row], outline="white")
        self.assertEqual(pose.in_body(core.blocks(text), im), "typed")
        self.assertFalse(pose.is_picture(core.blocks(text), im, []))

    def test_a_written_sheet_on_paper_is_only_doubted_by_the_page(self):
        im = Image.new("RGB", (600, 800), "white")
        ImageDraw.Draw(im).rectangle((0, 0, 600, 200), fill=(20, 60, 150))
        self.assertGreater(pose.coloured(im), pose.COLOUR)
        self.assertLess(poster.measure(im)[2], poster.PAPER)
        parts = core.blocks(NOTICE)
        self.assertEqual(pose.in_body(parts, im), "written")
        self.assertFalse(pose.is_picture(parts, im, []))
        seen = '<figure data-type="infographic">\n<picture_text>' + NOTICE.replace("# ", "") + "</picture_text>\n</figure>"
        self.assertTrue(pose.is_picture(parts, im, [seen]))

    def test_a_dark_page_without_colour_is_a_photograph(self):
        self.assertTrue(self.ask(CARD, (20, 60, 150)))
        self.assertFalse(self.ask(CARD, (90, 88, 86)))

    def test_running_paragraphs_are_text_on_any_ground(self):
        line = "The harbour office answers every letter within a week and keeps a copy of the answer in the blue folder. "
        self.assertFalse(self.ask("# Letters\n\n" + line * 2 + "\n\n" + line * 3, (20, 60, 150)))

    def test_a_page_with_a_number_is_no_poster_on_any_ground(self):
        self.assertTrue(self.ask(CARD, (20, 60, 150)))
        self.assertFalse(self.ask(CARD + "\n\n<page_number>7</page_number>", (20, 60, 150)))

    @mock.patch.object(poster, "MODE", "figure")
    def test_a_sheet_of_nothing_but_text_is_no_poster_on_any_ground(self):
        blue = (20, 60, 150)
        self.assertFalse(self.ask(PROGRAMME, blue, ink="white"))
        self.assertTrue(self.ask(PROGRAMME + '\n\n<figure data-type="natural_image">\n<picture_description>A red boat.</picture_description>\n</figure>', blue),
                        "it would lose its drawing")
        self.assertTrue(self.ask(core._FIG.sub("", CARD), blue), "too few lines for a sheet")
        seen = '<figure data-type="infographic">\n<picture_text>' + core._TAG.sub("", PROGRAMME).replace("- ", "") + "</picture_text>\n</figure>"
        self.assertTrue(self.ask(PROGRAMME, blue, [seen]), "the page may still speak against it")
        with mock.patch.object(pose, "_TEXT", "0"):
            self.assertTrue(self.ask(PROGRAMME, blue))

    def test_written_lines_without_a_headline_are_a_page(self):
        few = NOTICE.split("\n\n", 1)[1]
        many = core.blocks(few + "\n\nThe crane on the west side works from Monday to Friday; nobody may stand below its arm.\n\n"
                           "Boats longer than twelve metres tell the harbour master the day before they arrive.")
        self.assertTrue(pose.nothing_but_text(many, "written"))
        self.assertFalse(pose.nothing_but_text(many, "form"))
        self.assertFalse(pose.nothing_but_text(core.blocks(few), "written"), "three lines: a card over a photo")
        self.assertFalse(pose.nothing_but_text(core.blocks(NOTICE), "written"), "a headline and three lines: a poster has them too")

    def test_a_reading_that_stays_a_figure_is_not_asked(self):
        self.assertFalse(self.ask("# Menu\n\nTea 3", (20, 60, 150)))
        self.assertFalse(self.ask('<figure data-type="logo"><picture_text>Harbour</picture_text></figure>', "black"))


class Figure(unittest.TestCase):
    def test_every_word_and_description_is_kept_without_markup(self):
        out = pose.figure(core.blocks(CARD + "\n\n" + TABLE))
        self.assertEqual(len(core.blocks(out)), 1)
        text = [line for c in core._CHILD.finditer(out) if c[1].lower() == "picture_text" for line in core._TAG.sub("", c[0]).splitlines()]
        self.assertEqual(text, ["Harbour days", "The harbour opens its gates to all visitors on the second weekend of June.",
                                "Twelve ships show their cabins, engines and sails from the morning until the evening bell.", "Programme", "10:00 parade", "14:00 concert", "Tides"])
        self.assertIn(TABLE.split("\n\n")[1], out)
        self.assertIn("<picture_description>A red boat.</picture_description>", out)

    def test_a_logo_does_not_name_the_picture(self):
        logo = '<figure data-type="logo"><picture_text>City</picture_text></figure>\n\n'
        self.assertIn('data-type="infographic"', pose.figure(core.blocks(logo + "# Harbour days")))


class OneReader:
    batch_size = 4

    def __init__(self, raw):
        self.raw = raw

    def read(self, images):
        return [dict(raw=self.raw, finish="stop", ntok=9, violations=[]) for _ in images]


class Pipeline(unittest.TestCase):
    NATIVE = 'Intro\n\n<figure data-kind="image" data-src="a.png"></figure>'

    def read(self, second):
        class Resolver:
            fmt, duplicates = "docx", ()

            def __call__(self, attrs, n):
                from io import BytesIO
                sheet((20, 60, 150)).save(buf := BytesIO(), "PNG")
                return buf.getvalue()
        info = {"warnings": [], "readings": []}
        reader = pose.second(OneReader(CARD), ["page"], [self.NATIVE]) if second else OneReader(CARD)
        return pipeline._pictures([self.NATIVE], Resolver(), reader, info)[0], info

    def test_a_card_stays_a_figure_in_the_full_merge_only(self):
        page, info = self.read(True)
        self.assertNotIn("# Harbour days", page)
        self.assertIn("Harbour days", page)
        self.assertTrue(page.endswith("</figure>"))
        self.assertEqual(info["readings"][0]["transcribed"], CARD)
        self.assertIn("# Harbour days", self.read(False)[0])

    def test_refused_markup_is_not_washed_out(self):
        bad = CARD + '\n\n<img src="x">'
        im = sheet((20, 60, 150))
        self.assertEqual(pose.second(OneReader(bad), ["page"], (), pipeline._UNSAFE).read([im])[0]["raw"], bad)
        self.assertNotEqual(pose.second(OneReader(CARD), ["page"], (), pipeline._UNSAFE).read([im])[0]["raw"], CARD)

    def test_switch_and_scanned_pages(self):
        reader = OneReader(CARD)
        self.assertIs(pose.second(reader, ["page"], ['<figure data-ocr="needed"></figure>']), reader)
        self.assertIs(pose.second(reader, ["", ""]), reader)
        with mock.patch.object(pose, "_ON", "0"):
            self.assertIs(pose.second(reader, ["page"]), reader)


if __name__ == "__main__":
    unittest.main()
