"""Boxes with round corners."""
import io
import unittest
from unittest import mock

import numpy as np
from PIL import Image, ImageDraw

from atparser.mopd import boxes, docpic, letters

BLUE, TINT, INK, WHITE, GREY = (28, 111, 176), (226, 238, 248), (25, 28, 33), (255, 255, 255), (232, 234, 238)
FIGURE = '<figure data-type="{}">\n<picture_text>{}</picture_text>\n<picture_description>A picture.</picture_description>\n</figure>'


def room(text):
    return sum(8 + ord(c) % 5 for c in text)


class Page:
    def __init__(self, wide=1000, high=600, ground=WHITE):
        self.image = Image.new("RGB", (wide, high), ground)
        self.d = ImageDraw.Draw(self.image)

    def write(self, x, y, text, colour=INK):
        for c in text:
            if c != " ":
                self.d.rectangle([x, y, x + 1, y + 15], fill=colour)
                for k in range(4):
                    if ord(c) >> k & 1:
                        self.d.rectangle([x, y + 4 * k + 1, x + 6, y + 4 * k + 2], fill=colour)
            x += room(c)

    def box(self, x, y, wide, high, fill=None, line=None, text="", centred=False, colour=INK, corner=12):
        self.d.rounded_rectangle([x, y, x + wide - 1, y + high - 1], min(corner, high // 2), fill=fill, outline=line, width=2 if line else 0)
        rows = text.split("\n") if text else []
        for i, row in enumerate(rows):
            self.write(x + (wide - room(row)) // 2 if centred else x + 16, y + (high - 24 * len(rows)) // 2 + 4 + 24 * i, row, colour)

    def signs(self, jpeg=0):
        im = self.image
        if jpeg:
            data = io.BytesIO()
            im.save(data, "JPEG", quality=jpeg)
            im = Image.open(data)
        return boxes.signs(im)


def said(p, right, y, text, fill=TINT, line=None, colour=INK, x=None, tail=False):
    rows = text.split("\n")
    wide, high = max(map(room, rows)) + 30, 24 * len(rows) + 18
    x = right - wide if x is None else x
    p.box(x, y, wide, high, fill, line, text, colour=colour)
    if tail:
        p.d.polygon([(x + wide - 12, y + 8), (x + wide + 9, y + 8), (x + wide - 12, y + 26)], fill=fill)
    return x


def chat(fills=(GREY, BLUE), line=None, stamp=False, tail=False, shift=0):
    p, mine = Page(), WHITE if fills[1] else INK
    said(p, 0, 60, "good morning is the hall free\non friday evening", fills[0], line, x=60 + shift)
    x = said(p, 700 + shift, 150, "yes from six o clock on\nthe key is at the desk", fills[1], line, mine, tail=tail)
    if stamp:
        p.write(x - 50, 185, "8 41")
    said(p, 0, 240, "thank you then we come at seven", fills[0], line, x=60 + shift)
    return p


def asked(entry=True, twice=False, ground=WHITE, pale=(150, 156, 165), rows=1):
    p = Page(ground=ground)
    said(p, 940, 60, "is the hall free on friday", BLUE, colour=WHITE)
    p.write(40, 150, "yes from six o clock on the key is at the desk of the office")
    if twice:
        said(p, 940, 250, "until when", BLUE, colour=WHITE)
        p.write(40, 340, "until ten please close the windows and the door")
    if entry:
        p.box(40, 440, 900, 20 + 40 * rows, None, (190, 196, 204), corner=16)
        p.write(56, 459, "write here", pale)
        if rows == 2:
            p.write(60, 505, "tools")
        p.d.ellipse([895, 412 + 40 * rows, 924, 441 + 40 * rows], fill=BLUE)
    return p


def cards(texts, ground=WHITE, fill=TINT, title="open house"):
    p = Page(ground=ground)
    p.write(40, 40, title)
    for i, t in enumerate(texts):
        p.box(40 + 310 * i, 120, 290, 200, fill, text=t)
    return p


def seek(words=(158, 165, 175), button=False, second=False, ground=(232, 237, 243)):
    p = Page(ground=ground)
    p.write(330, 60, "how can we help you today")
    for y in (130, 200) if second else (130,):
        p.box(100, y, 800, 50, WHITE, text="what are you looking for", colour=words)
        if button:
            p.box(790, y + 8, 100, 34, BLUE, text="search", centred=True, colour=WHITE)
        else:
            p.d.ellipse([858, y + 14, 874, y + 30], outline=(120, 130, 140), width=3)
    for i, text in enumerate(("the hall is open on fridays from six o clock on", "please close the door and leave the key at the desk")):
        p.write(110, 300 + 40 * i, text)
    return p


def scrolled(bars=((90, 260),), right=994, wide=10, colour=(193, 193, 193), ground=WHITE, ink=INK, track=None):
    p = Page(ground=ground)
    for i in range(12):
        p.write(60, 40 + 44 * i, "the hall is open on fridays and the key is at the desk of the house"[i:], ink)
    if track:
        p.d.rectangle([right - wide - 3, 0, 999, 599], fill=track)
    for top, foot in bars:
        p.d.rectangle([right - wide, top, right - 1, foot], fill=colour)
    return p


def form(fields=("mila harte", "", "5 july"), button=False, person=False):
    p = Page()
    p.write(220 if person else 60, 40, "library card")
    if person:
        p.d.ellipse([60, 14, 129, 83], fill=BLUE)
    for i, t in enumerate(fields):
        p.write(60, 120 + 110 * i, ("name", "address", "born on", "phone")[i])
        p.box(60, 145 + 110 * i, 700, 50, WHITE, (140, 150, 160), t)
    if button:
        p.box(60, 145 + 110 * len(fields), 180, 50, BLUE, text="send", centred=True, colour=WHITE)
    return p


def notice(names=("date", "place", "bring", "price"), fills=(BLUE,) * 4, button=False):
    p = Page()
    p.write(60, 40, "lantern walk")
    for i, (t, fill) in enumerate(zip(names, fills)):
        p.box(60, 110 + 80 * i, 130, 44, fill, text=t, centred=True, colour=WHITE)
        p.write(220, 124 + 80 * i, ("friday 13 november at five", "at the duck pond", "a lantern and a cup", "two coins for a child")[i])
    if button:
        p.box(820, 30, 120, 44, None, BLUE, "edit", True)
    return p


class Parts(unittest.TestCase):
    def test_runs_that_touch_are_one_part(self):
        ink = np.zeros((6, 12), bool)
        ink[0:5, 1] = ink[0:5, 5] = ink[4, 1:6] = True
        ink[2:4, 8:11] = True
        (top, foot, left, right, area), (part, row, start, end) = letters.parts(ink)
        self.assertEqual(sorted(zip(top.tolist(), foot.tolist(), left.tolist(), right.tolist(), area.tolist())), [(0, 5, 1, 6, 13), (2, 4, 8, 11, 6)])
        self.assertEqual((len(part), int((end - start).sum())), (11, int(ink.sum())))

    def test_corners_join_and_an_empty_mask_has_no_part(self):
        self.assertEqual(len(letters.parts(np.eye(4, dtype=bool))[0][0]), 1)
        self.assertEqual(len(letters.parts(np.zeros((5, 5), bool))[0][0]), 0)


class Finding(unittest.TestCase):
    def test_a_filled_box_a_frame_and_one_with_sharp_corners(self):
        p = Page()
        p.box(100, 80, 300, 90, TINT, text="closed on monday\nand friday")
        p.box(500, 80, 300, 60, None, BLUE, "left end")
        p.d.rectangle([100, 300, 400, 380], fill=TINT)
        found = boxes.find(p.image)[1]
        self.assertEqual(sorted(b[:4] for b in found), [(100, 80, 400, 170), (500, 80, 800, 140)])
        filled, frame = sorted(found)
        self.assertTrue(filled.filled and max(abs(a - b) for a, b in zip(filled.fill, TINT)) <= 2)
        self.assertFalse(frame.filled)
        self.assertEqual((len(filled.lines), len(frame.lines)), (2, 1))

    def test_large_and_small_pictures_and_noise(self):
        page = notice().image
        n = len(boxes.find(page)[1])
        self.assertEqual(n, 4)
        self.assertEqual(len(boxes.find(page.resize((2400, 1440), 3))[1]), n)
        self.assertEqual(len(boxes.find(page.resize((600, 360), 4))[1]), n)
        self.assertEqual(notice().signs(jpeg=60).get("labels"), 4)

    def test_circles_and_specks(self):
        p = Page()
        p.d.ellipse([500, 100, 559, 159], fill=BLUE)
        p.d.rectangle([100, 0, 399, 599], fill=TINT)
        self.assertEqual(boxes.find(p.image)[1], [])
        p = Page()
        p.box(100, 80, 300, 90, BLUE, text="closed on monday\nand friday", colour=WHITE)
        p.d.rectangle([108, 87, 116, 91], fill=WHITE)
        p.d.rectangle([150, 170, 153, 170], fill=BLUE)
        (box,) = boxes.find(p.image)[1]
        self.assertEqual((len(box.lines), box[:3]), (2, (100, 80, 400)))

    def test_the_parts_of_a_letter_are_one_line(self):
        p = Page()
        p.box(100, 80, 300, 90, TINT)
        for y in (92, 126):
            for x in range(120, 340, 20):
                p.d.rectangle([x, y, x + 12, y + 11], fill=INK)
                p.d.rectangle([x, y + 14, x + 12, y + 18], fill=INK)
        (box,) = boxes.find(p.image)[1]
        self.assertEqual([(top, foot) for top, foot, _ in box.lines], [(92, 111), (126, 145)])

    def test_empty_and_tiny_pictures(self):
        self.assertEqual(boxes.signs(Image.new("RGB", (300, 200), WHITE)), {})
        self.assertEqual(boxes.signs(Image.new("RGB", (3, 2), WHITE)), {})


class Programs(unittest.TestCase):
    def test_bubbles_of_two_people(self):
        for page in (chat(), chat(stamp=True), chat((None, None), BLUE), chat(tail=True), chat(shift=200)):
            self.assertEqual(page.signs().get("talk"), 2)
            self.assertEqual(page.signs(jpeg=70).get("talk"), 2)

    def test_several_bubbles_of_one_person(self):
        p = Page()
        for y, text in ((60, "the lift is stuck again"), (110, "it stands between the second\nand the third floor"), (184, "nobody is inside")):
            said(p, 0, y, text, x=80)
        self.assertEqual(p.signs().get("talk"), 2)
        p = Page()
        for i, text in enumerate(("date friday", "place at the duck pond", "bring a lantern")):
            said(p, 0, 60 + 60 * i, text, x=80)
        self.assertNotIn("talk", p.signs())

    def test_a_question_above_a_line_to_type_in(self):
        for page in (asked(), asked(rows=2)):
            self.assertEqual(page.signs().get("talk"), 1)
            page.write(200, 565, "this helper makes mistakes", (150, 156, 165))
            self.assertEqual(page.signs().get("talk"), 1)
        self.assertEqual(asked(twice=True).signs().get("talk"), 2)
        self.assertEqual(asked(False).signs(), {"right": 1, "boxes": 1})
        self.assertEqual(asked(False, True).signs(), {"right": 2, "boxes": 2})
        self.assertEqual(asked(pale=INK).signs(), {"right": 1, "boxes": 2})
        page = asked()
        for y in (515, 540, 565):
            page.write(40, y, "house rules and prices are printed on the back of this sheet")
        self.assertNotIn("talk", page.signs())

    def test_boxes_that_stand_like_bubbles(self):
        p = Page()
        for i, text in enumerate(("who pays for the sand", "do we clear the road as well", "what about snow at night")):
            said(p, 0, 40 + 130 * i, text, x=60)
            p.write(60, 100 + 130 * i, "the town fills the yellow box and the rest is paid from the money for the party")
        self.assertNotIn("talk", p.signs())
        p = Page()
        for i in range(4):
            p.box(60 + 420 * (i % 2), 60 + 110 * (i // 2), 390, 90, TINT, text="please bring a towel and shoes\nfor the hall")
        self.assertNotIn("talk", p.signs())
        p = Page()
        for i in range(2):
            p.box(60, 60 + 170 * i, 800, 50, TINT, text="who pays for the sand")
            p.box(110, 120 + 170 * i, 750, 80, None, GREY, "the town fills the yellow box\nevery friday")
        self.assertNotIn("talk", p.signs())

    def test_switches_one_below_the_other(self):
        def pills(at, knob, corner=17):
            p = Page()
            for i, on in enumerate((True, False, True)):
                p.write(160 if at < 100 else 60, 100 + 90 * i, "send me a message")
                p.box(at, 94 + 90 * i, 64, 34, BLUE if on else (190, 196, 204), corner=corner)
                x = at + (33 if on else 3)
                if knob:
                    p.d.ellipse([x, 97 + 90 * i, x + 27, 124 + 90 * i], fill=WHITE)
            return p.signs()
        for at, knob in ((860, True), (60, True), (860, False)):
            self.assertGreaterEqual(pills(at, knob).get("switches", 0), 2)
        self.assertEqual(pills(60, False), {"boxes": 3})
        self.assertEqual(pills(860, False, 5), {"boxes": 3})

    def test_tabs_and_buttons(self):
        p = Page(high=400)
        p.box(60, 60, 600, 50, GREY)
        p.box(64, 64, 196, 42, WHITE, text="day", centred=True)
        p.write(335, 77, "week")
        p.write(530, 77, "month")
        self.assertIn("tabs", p.signs())
        p = Page()
        p.write(60, 60, "delete three files")
        p.box(60, 160, 150, 48, BLUE, text="delete", centred=True, colour=WHITE)
        p.box(230, 160, 150, 48, None, BLUE, "keep", True)
        self.assertIn("buttons", p.signs())

    def test_a_line_to_search_in(self):
        for page in (seek(), seek(button=True)):
            for k in (0, 75):
                found = page.signs(k)
                self.assertEqual((found.get("search"), found.get("tabs")), (1, None))
        for page in (seek(INK), seek(INK, button=True)):
            found = page.signs()
            self.assertFalse(found.keys() & boxes.PROOF, found)
        self.assertNotIn("search", seek(second=True).signs())

    def test_a_scroll_bar(self):
        dark = dict(ground=(27, 28, 31), ink=(222, 224, 228))
        for page in (scrolled(), scrolled(right=999, wide=14, track=(241, 241, 241)), scrolled(colour=(107, 107, 107), **dark), scrolled(((470, 514),))):
            self.assertEqual(page.signs().get("scroll"), 1)
        for what, page in dict(none=scrolled(()), changes=scrolled(((60, 130), (300, 420))), away=scrolled(right=960), cut=scrolled(right=1000), stripe=scrolled(colour=BLUE), rule=scrolled(((0, 599),)),
                               letter=scrolled(colour=INK), light=scrolled(colour=(228, 228, 228)), thin=scrolled(wide=2), wide=scrolled(wide=60)).items():
            self.assertNotIn("scroll", page.signs(), what)

    def test_what_only_hints_at_a_program(self):
        self.assertEqual(set(cards(["closed on monday"] * 3).signs()), {"row", "boxes"})
        tasks = notice(("open", "done", "open", "late")).signs()
        self.assertEqual((tasks.get("states"), tasks.get("labels")), (4, None))
        self.assertEqual(notice(button=True).signs().get("end"), 1)
        for page in (chat(), asked(), notice(), form()):
            self.assertFalse(page.signs().keys() & {"end", "states"})


class Sheets(unittest.TestCase):
    def test_labels_with_words_beside_them(self):
        self.assertEqual(notice().signs().get("labels"), 4)
        self.assertNotIn("labels", notice(button=True).signs())
        self.assertNotIn("labels", notice(fills=(BLUE, (168, 67, 42), (36, 116, 74), BLUE)).signs())
        self.assertNotIn("labels", notice(("8 15", "9 30"), (BLUE,) * 2).signs())
        self.assertEqual(notice(("8 15", "8 45", "9 15", "9 45")).signs().get("labels"), 4)

    def test_lines_to_write_on(self):
        signs = form().signs()
        self.assertEqual((signs.get("form"), signs.get("blank")), (3, 1))
        self.assertNotIn("form", form(button=True).signs())
        self.assertNotIn("form", form(person=True).signs())
        self.assertNotIn("form", form(("mila harte", "")).signs())


def place(text, page):
    answer = docpic.read_as(text, page.image if page else None)
    return answer and answer[0]


HELLO = "Good morning, is the hall free on Friday evening?\n\nYes, from six o'clock on, the key is at the desk.\n\nThank you, then we come at seven with the choir."
HINTS = "Open house\nBring with you\nPlease bring a towel and shoes for the hall.\nOn the way\nThe tram stops in front of the main door every ten minutes.\nAfterwards\nThere is soup for everybody who helped in the garden."


class Reading(unittest.TestCase):
    def setUp(self):
        typed = mock.patch.object(docpic.Pixels, "typed", lambda self: False)
        typed.start()
        self.addCleanup(typed.stop)

    def test_a_chat_stays_a_picture_and_the_same_words_on_paper_do_not(self):
        for page in (chat(), asked()):
            self.assertEqual(docpic.read_as(HELLO, page.image), ("figure", "screenshot_from_computer"))
        self.assertEqual(place(HELLO, Page()), "body")
        self.assertEqual(place(HELLO, asked(False)), "body")
        notice = FIGURE.format("other", "House rules\n1. Please close the windows and the door.\n2. The key is at the desk.\n3. Put the chairs back.\nThank you for your help, the hall is open again on Friday.")
        self.assertEqual(place(notice, Page()), "body")
        self.assertIsNone(docpic.read_as(notice, chat().image))
        self.assertEqual(place("<table><tr><td>Hall</td><td>Friday</td></tr><tr><td>Key</td><td>Desk</td></tr></table>", chat()), "figure")

    def test_pages_of_a_program_that_read_like_a_sheet(self):
        self.assertEqual(place(HELLO, seek(INK)), "body")
        self.assertEqual(place(HELLO, scrolled(())), "body")
        table = "<table><tr><td>Hall</td><td>Friday</td></tr><tr><td>Key</td><td>Desk</td></tr></table>"
        for page in (seek(), scrolled()):
            self.assertEqual(docpic.read_as(HELLO, page.image), ("figure", "screenshot_from_computer"))
            self.assertEqual(place(table, page), "body")

    def test_names_with_the_time_before_their_words(self):
        talk = "Ada 8:40\n\nIs the hall free?\n\nImre Kos 8:42\n\nYes, from six.\n\nAda 8:43\n\nThank you!"
        self.assertEqual(docpic.read_as(talk), ("figure", "screenshot_from_computer"))
        self.assertTrue(docpic._talk(["민하루 오전 8:23 안녕하세요", "태세아 오전 8:25 네", "민하루 오전 8:26 고맙습니다"]))
        for sheet in ("Break 10:30\n\nWelcome 11:00\n\nBreak 15:00", "COFFEE 4.50\n\nCOFFEE 4.50\n\nTEA 3.20\n\nThank you", "Ada 8:40\n\nHall\n\nImre 8:50\n\nGarden\n\nUta 9:10\n\nKitchen",
                      "Mill Lane 9:00 - 12:00\n\nclosed\n\nMill Lane 9:00 - 12:00\n\nclosed\n\nMill Lane 9:00 - 12:00\n\nclosed"):
            self.assertFalse(docpic._talk(sheet.split("\n\n")), sheet)

    def test_cards_of_a_leaflet_and_cards_of_a_program(self):
        text = "# Open house\n\nBring with you\n\nPlease bring a towel and shoes for the hall.\n\nOn the way\n\nThe tram stops in front of the main door every ten minutes."
        few = "# Open house\n\nTowel\n\n12\n\nShoes\n\n48\n\nTram\n\n6"
        self.assertEqual(place(text, cards(["please bring\na towel"] * 3)), "body")
        self.assertEqual(place(text, cards(["please bring\na towel"] * 3, (20, 40, 70), (40, 70, 110))), "figure")
        self.assertEqual(docpic.read_as(few, cards(["towel\n12"] * 3).image), ("figure", None))

    def test_hints_the_model_took_for_an_infographic(self):
        sheet = cards(["please bring\na towel"] * 3).image
        letter = "# Open house\n\n" + "\n\n".join(f"{w} the hall is open to everybody who wants to see how we work, what we make and who we are." for w in ("On Monday", "On Tuesday", "On Friday", "On Sunday")) + "\n\n"
        reading = letter + FIGURE.format("infographic", HINTS)
        kind, blocks = docpic.read_as(reading, sheet)
        self.assertEqual((kind, blocks[0]), ("body", "# Open house"))
        self.assertNotIn("<figure", "".join(blocks))
        self.assertIn("Bring with you", "\n".join(blocks))
        self.assertIsNone(docpic.read_as(FIGURE.format("infographic", HINTS), sheet))
        self.assertIsNone(docpic.read_as(reading, Page().image))
        self.assertNotEqual((docpic.read_as(reading, chat().image) or ("figure",))[0], "body")
        self.assertNotEqual((docpic.read_as(reading, notice(("open", "done", "open", "late")).image) or ("figure",))[0], "body")
        self.assertIsNone(docpic.read_as(FIGURE.format("chart", HINTS), cards(["please bring\na towel"] * 3).image))
        numbers = "Our year\n4,318\nVisitors\n87\nNew members\n19\nBills\n38\nMinutes\nWe thank everybody who came to the hall this year."
        self.assertIsNone(docpic.read_as(FIGURE.format("infographic", numbers), cards(["4 318\nvisitors"] * 3).image))

    def test_an_announcement_with_labels(self):
        text = "Lantern walk\nDate Friday, 13 November at five\nPlace at the duck pond\nBring a lantern and a cup\nIn heavy rain we meet in the gym and sing there."
        kind, blocks = docpic.read_as(FIGURE.format("infographic", text), notice().image)
        self.assertEqual((kind, blocks[0]), ("body", "# Lantern walk"))
        self.assertIsNone(docpic.read_as(FIGURE.format("infographic", text), notice(button=True).image))

    def test_a_short_form(self):
        text = "# Library card\n\nName\n\nMila Harte\n\nAddress\n\nBorn on\n\n5 July"
        self.assertEqual(place(text, form()), "body")
        self.assertEqual(docpic.why(text, form().image), "boxes")
        self.assertEqual(place(text, form(button=True)), "figure")
        self.assertEqual(place(text, form(person=True)), "figure")

    def test_without_a_picture_or_the_rule(self):
        self.assertIsNone(docpic.read_as(FIGURE.format("infographic", HINTS)))
        with mock.patch.object(docpic, "ACTIVE", docpic.ACTIVE - {"boxes"}):
            self.assertEqual(place(HELLO, chat()), "body")
            self.assertIsNone(docpic.read_as(FIGURE.format("infographic", HINTS), cards(["please bring\na towel"] * 3).image))


if __name__ == "__main__":
    unittest.main()
