"""Body text versus figure text of pictures."""
import unittest
from unittest import mock

import numpy as np
from PIL import Image, ImageDraw

from atparser.mopd import core, docpic, letters, pipeline

TABLE = "<table border=1><tr><td>Item</td><td>May</td></tr><tr><td>Rice</td><td>120</td></tr><tr><td>Barley</td><td>86</td></tr></table>"
FIGURE = '<figure data-type="{}">\n<picture_text>{}</picture_text>\n<picture_description>A picture.</picture_description>\n</figure>'
CODE = "1 def area(w, h):\n2     if w < 0:\n3         return None\n4\n5     return w * h"
HOSTS = "Host quay\nHostName 10.0.4.7\nUser harbour\nIdentityFile ~/.ssh/quay.key\nHost lock\nHostName 10.0.4.9\nUser keeper"
RECEIPT = "Corner Shop\n\n12 High Street\n\n2026-03-04 11:20\n\nMilk 1.20\n\nBread 2.35\n\nTotal 3.55\n\nCash 5.00\n\nChange 1.45"
LETTER = ("Dear members of the garden club,\n\nthe annual meeting takes place in the small hall on the second floor of the town library.\n\n"
          "Please send your wishes for the agenda to the office until the end of this month.")


def paper(size=(600, 400), colour=(255, 255, 255)):
    im = Image.new("RGB", size, colour)
    d = ImageDraw.Draw(im)
    for y in range(20, size[1] - 20, 26):
        x = 20
        while x < size[0] - 60:
            wide = 4 + (x * x // 7 + y) % 6
            d.line([x, y, x + wide, y + 11], fill=(20, 20, 20))
            d.line([x + wide, y, x, y + 11], fill=(20, 20, 20))
            x += wide + 7
    return im


def cells(colours, size=60):
    a = np.zeros((size * len(colours), size * len(colours[0]), 3), np.uint8)
    for y, row in enumerate(colours):
        for x, c in enumerate(row):
            a[y * size:(y + 1) * size, x * size:(x + 1) * size] = c
    return Image.fromarray(a)


def printed(text, own=(), title="", ground=(255, 255, 255), size=(560, 300)):
    im = Image.new("RGB", size, ground)
    d, y = ImageDraw.Draw(im), 20
    ink = (20, 20, 20) if sum(ground) > 380 else (235, 235, 235)
    for n, c in enumerate(title):
        d.rectangle([20 + 26 * n, y, 40 + 26 * n, y + 32], outline=ink, width=2)
    y += 60 if title else 0
    for n, line in enumerate(text.split("\n")):
        x = 20
        for c in line:
            wide = 3 + ord(c) * 7 % 6
            if c != " ":
                left = x if n in own else x + (11 - wide) // 2
                d.rectangle([left, y + 3 * (ord(c) % 3 > 0), left + wide, y + 11], outline=ink)
            x += wide + 3 if n in own else 11
        y += 22
    return im


HEAT = cells([[(250 - 24 * (x + y), 40 + 24 * y, 30 + 30 * x) for x in range(5)] for y in range(5)])


def place(text, image=None):
    answer = docpic.read_as(text, image)
    return answer and answer[0]


class Documents(unittest.TestCase):
    def test_a_lone_table_formula_or_receipt(self):
        self.assertEqual(place(TABLE, paper()), "body")
        self.assertEqual(place("$$\nE = m c^2\n$$", paper()), "body")
        self.assertEqual(place(RECEIPT, paper()), "body")

    def test_a_letter_on_paper_and_a_photographed_page(self):
        self.assertEqual(place(LETTER, paper()), "body")
        y, x = np.mgrid[0:400, 0:600]
        shade = Image.fromarray(np.stack([150 + 60 * np.sin((x + y) / 90)] * 3, -1).astype(np.uint8))
        self.assertEqual(place(LETTER + "\n\n" + LETTER, shade), "body")

    def test_code_loses_the_numbers_at_the_margin_and_gets_a_fence(self):
        kind, blocks = docpic.read_as(CODE)
        self.assertEqual((kind, blocks), ("body", ["```\ndef area(w, h):\n    if w < 0:\n        return None\n\n    return w * h\n```"]))
        self.assertEqual(docpic.read_as(FIGURE.format("other", CODE))[0], "body")

    def test_code_keeps_numbers_that_do_not_count(self):
        text = "x = 10\ny = 20\nprint(x + y)\nreturn x"
        self.assertEqual(docpic.code_of(text), text.split("\n"))

    def test_a_picture_file_that_shows_code(self):
        self.assertTrue(docpic.file(CODE).startswith("```\ndef area"))
        self.assertEqual(docpic.file(LETTER), LETTER)
        self.assertEqual(docpic.file(TABLE), TABLE)

    def test_the_file_name_beside_the_code_stays_a_line(self):
        plain = "\n\n".join(CODE.split("\n"))
        self.assertEqual(docpic.read_as(FIGURE.format("logo", "area.py") + "\n\n" + CODE)[1][0], "area.py")
        self.assertEqual(docpic.read_as("Copy\n\n" + FIGURE.format("other", CODE))[1][0], "Copy")
        self.assertEqual(place(plain), "body")

    @mock.patch.object(docpic, "ACTIVE", docpic.ACTIVE | {"listed"})
    def test_a_table_told_row_by_row_is_a_table_again(self):
        listed = "Visits\n- North May 12, June 30, Total 42\n- South May 7, June 9, Total 16\n- Old West May 1, June 2, Total 3"
        kind, blocks = docpic.read_as(FIGURE.format("other", listed))
        self.assertEqual((kind, blocks[0]), ("body", "Visits"))
        self.assertIn("<tr><td></td><td>May</td><td>June</td><td>Total</td></tr><tr><td>North</td><td>12</td><td>30</td><td>42</td></tr>", blocks[1])
        self.assertIn("<td>Old West</td><td>1</td>", blocks[1])
        self.assertIsNone(docpic.read_as(FIGURE.format("other", listed.replace("South May", "South April"))))
        for typ in ("infographic", "chart", "flow_chart", "map", "natural_image"):
            self.assertIsNone(docpic.read_as(FIGURE.format(typ, listed), paper()))

    def test_a_listing_with_few_signs_stands_in_columns(self):
        fenced = "```\n" + HOSTS + "\n```"
        self.assertEqual(docpic.read_as(HOSTS, printed(HOSTS)), ("body", [fenced]))
        self.assertEqual(docpic.why(HOSTS, printed(HOSTS)), "typed")
        self.assertEqual(docpic.read_as(FIGURE.format("other", HOSTS), printed(HOSTS, ground=(30, 34, 42))), ("body", [fenced]))
        self.assertEqual(docpic.read_as(FIGURE.format("logo", "config") + "\n\n" + HOSTS, printed(HOSTS)), ("body", ["config", fenced]))
        self.assertEqual(place(HOSTS, printed(HOSTS).rotate(1, fillcolor=(255, 255, 255))), "body")
        self.assertNotEqual(place(HOSTS, printed(HOSTS, own=range(9))), "body")
        short = "Host quay\nPort = 2222\nUser harbour\nHost lock\nUser keeper"
        self.assertEqual(place(short, printed(short)), "body")
        self.assertNotEqual(place(short.replace(" =", ""), printed(short.replace(" =", ""))), "body")

    def test_a_query_whose_lines_the_model_joined_stays_as_it_was_read(self):
        query = "select region, count(*) as orders\nfrom orders\nwhere shipped is null\ngroup by region\norder by orders"
        joined = query.replace("\n", " ")
        self.assertEqual(docpic._decide(joined, printed(query)), ("body", [joined], "typed"))
        plain = query.replace(", count(*) as orders", "")
        self.assertNotEqual(docpic.why(plain.replace("\n", " "), printed(plain)), "typed")

    def test_a_sentence_above_or_below_a_listing_stays_a_line(self):
        fenced, above, below = "```\n" + HOSTS + "\n```", "In the file config you will find", "Extract from the file config, shortened"
        self.assertEqual(docpic.read_as(above + "\n\n" + HOSTS, printed(above + "\n" + HOSTS, own=[0])), ("body", [above, fenced]))
        self.assertEqual(docpic.read_as(HOSTS + "\n\n" + below, printed(HOSTS + "\n" + below, own=[7])), ("body", [fenced, below]))
        window = printed("harbour config\n" + HOSTS, own=[0])
        self.assertEqual(letters.columns(window)[1:], (7, 1, 0))
        named = FIGURE.format("logo", "harbour config") + "\n\n" + HOSTS
        self.assertEqual(docpic.read_as(named, window), ("body", ["harbour config", fenced]))

    def test_the_words_beside_a_formula(self):
        formula = "$$\nF = \\frac{1}{2} \\rho v^2 c A\n$$"
        for text in ("## Drag of a ship\n\n" + formula + "\n\nThe drag grows with the square of the speed.", "From this follows\n\n" + formula + "\n\nwhere\n\nv: speed of the ship"):
            self.assertEqual(docpic.why(text, paper()), "formula")
        self.assertNotEqual(place(FIGURE.format("natural_image", "A\nB") + "\n\n## Drag of a ship\n\n" + formula, paper()), "body")

    def test_running_text_is_no_code(self):
        self.assertIsNone(docpic.code_of(LETTER))
        self.assertIsNone(docpic.code_of("1. Open the lid\n2. Fill in water\n3. Close the lid"))

    def test_definitions_beside_a_drawing_are_no_code(self):
        structure = FIGURE.format("natural_image", "R¹\nN\nR²")
        for lines in ("R¹ = H, CH₃\n\nR² = Cl\n\nX = O, S, NH", "a = 5\n\nb = 7\n\nc = 9", "U = 230 V\n\nR1 = 4.7 kΩ\n\nI = ?"):
            self.assertEqual(docpic.read_as(structure + "\n\n" + lines, paper()), ("figure", None))
        code = "width = 5\n\nheight = 7\n\narea = width * height\n\nprint(area)"
        self.assertEqual(place(FIGURE.format("logo", "area.py") + "\n\n" + code, paper()), "body")

    def test_symbols_with_raised_digits_quantities_and_unknowns_are_no_statements(self):
        for line in ("R¹ = H", "x₂ = 5", "a = 5 cm", "g = 9.81 m/s²", "α = 20°", "c = ?", "R3 = 4.7 kΩ", "A = Main gate"):
            self.assertIsNone(docpic._STATEMENT.match(line), line)
        for line in ("x = 5", "R1 = 5", "a, b = 1, 2", "x = 0xFF", "w = 1e5", "t = 5 * b", "margin = 10px;", 'name = "5 cm"', "rate = 0.5  # half"):
            self.assertIsNotNone(docpic._STATEMENT.match(line), line)

    def test_a_table_with_the_logo_of_its_office(self):
        self.assertEqual(place(FIGURE.format("logo", "ACME") + "\n\n" + TABLE, paper()), "body")


class Pictures(unittest.TestCase):
    def test_a_program_window(self):
        window = "File  Edit  View  Help\n\n" + TABLE + "\n\nSave\n\nCancel"
        self.assertEqual(docpic.read_as(window, paper())[0], "figure")
        self.assertEqual(docpic.read_as("https://example.org/orders\n\n# Orders\n\nSearch\n\nLog out\n\n" + TABLE, paper()), ("figure", "screenshot_from_computer"))

    def test_a_notice_the_model_wrapped_as_a_picture(self):
        words = "Pool inspection\nThe pool stays closed while the staff inspect the pumps and the filters.\nTime and place\n▪ Date: 23 November\n▪ Place: main hall\nPlease bring\n▪ a towel\n▪ indoor shoes"
        kind, blocks = docpic.read_as(FIGURE.format("other", words), paper())
        self.assertEqual((kind, blocks[0], blocks[2]), ("body", "# Pool inspection", "## Time and place"))
        self.assertEqual(blocks[-1], "- a towel\n- indoor shoes")
        self.assertIsNone(docpic.read_as(FIGURE.format("other", words)))
        tiles = paper()
        ImageDraw.Draw(tiles).rectangle([200, 120, 400, 260], fill=(20, 60, 140))
        self.assertIsNone(docpic.read_as(FIGURE.format("other", words), tiles))
        for typ in ("infographic", "chart", "flow_chart", "map", "natural_image"):
            self.assertIsNone(docpic.read_as(FIGURE.format(typ, words), paper()))
        self.assertEqual(docpic.why(FIGURE.format("other", words), paper()), "wrapped")

    def test_the_rule_behind_a_body(self):
        for text, rule in ((CODE, "code"), (RECEIPT, "receipt"), (LETTER, "written"), ("<table><tr><td>Region</td><td>Total</td></tr><tr><td>North</td><td>12</td></tr></table>", "table"),
                           ("$$a = b + c$$", "formula"), (FIGURE.format("chart", "Sales"), None)):
            self.assertEqual(docpic.why(text, paper()), rule)
            self.assertEqual((docpic.read_as(text, paper()) or ("",))[0] == "body", rule is not None)

    def test_a_drawing_with_its_title_block_and_notes(self):
        block = "<table><tr><td>DWG NO.</td><td>A-1</td></tr><tr><td>SCALE</td><td>1:5</td></tr><tr><td>MATERIAL</td><td>Steel</td></tr><tr><td>DRAWN</td><td>Lee</td></tr></table>"
        self.assertEqual(place(block, paper()), "figure")
        parts = "<table><tr><td>No</td><td>Part</td></tr><tr><td>1</td><td>Bolt</td></tr><tr><td>2</td><td>Nut</td></tr></table>"
        notes = "1. All dimensions are given in millimetres.\n\n2. Remove burrs."
        views = FIGURE.format("natural_image", "\n".join(("120", "80", "Ø16", "35", "SIDE VIEW", "SECTION A-A", "FRONT VIEW", "4 HOLES M8 DEEP 16", "WELD ALL ROUND a5", "BEND LINE UP 90 R2", "GRIND FLUSH")))
        self.assertEqual(place(f"{views}\n\n{notes}\n\n{parts}", paper()), "figure")

    def test_buttons_and_lists_to_tap_through(self):
        self.assertEqual(place("## Delete 3 files?\n\nThey can be restored for a month.\n\n" + FIGURE.format("other", "Cancel\nDelete"), paper()), "figure")
        phone = "<table><tr><td>Battery</td><td>&gt;</td></tr><tr><td>Sound</td><td>On &gt;</td></tr><tr><td>Screen</td><td>&gt;</td></tr></table>"
        self.assertEqual(place(phone, paper()), "figure")

    def test_a_shell_is_a_window(self):
        self.assertEqual(place("user@host:~$ ls\n\na.txt b.txt\n\nuser@host:~$ pwd"), "figure")

    def test_typewriter_print_that_is_no_listing(self):
        poster = "bring one, take one\nevery first Sunday\nHarbour library\nno fee"
        self.assertNotEqual(place("# BOOK SWAP\n\n" + poster, printed(poster, title="BOOK SWAP")), "body")
        month = "May\n1 2 3 4 5 6 7\n8 9 10 11 12 13 14\n15 16 17 18 19 20 21\n22 23 24 25 26 27 28\n29 30 31"
        drawing = "+-------+    +-------+\n| gauge |--->| store |\n+-------+    +-------+\n    |            |\n    v            v\n  daily        weekly"
        chinese = "\u6e2f\u53e3\u5f00\u653e\u65f6\u95f4\n\u661f\u671f\u4e00\u81f3\u661f\u671f\u4e94\n\u8bf7\u4ece\u5317\u95e8\u8fdb\u5165\n\u505c\u8f66\u573a\u5728\u5bf9\u9762"
        plate = "HARBOUR WORKS TYPE B20\nSERIAL NO 991856\n110 V 50 HZ 8 A\nPOWER 19.0 KW\nYEAR 2008 IP 44"
        display = "Harbour gate 2\nCard not known\nPlease ring\nTel. 898 and wait"
        for text in (month, drawing, chinese, plate, display, "sqlite> select name from boats;\nNordwind\nSeerose\nAlbatros", "$\ndocker ps\nCONTAINER ID and IMAGE and NAMES\n7c1f2a90be44 tides:1.4 tides\n19bd03e5aa17 postgres:16 db", "[keeper@lock ~]$ uptime\n 14:02:11 up 41 days\nload average 0.21\n2 users"):
            self.assertNotEqual(docpic.why(text, printed(text)), "typed", text)
            self.assertNotEqual(docpic.why(FIGURE.format("other", text), printed(text)), "typed", text)
        label = "Rinse the net in\nfresh water and dry\nit in the shade, then\nhang it up"
        self.assertNotEqual(docpic.why(label.replace("\n", " "), printed(label)), "typed")
        for typ in ("chart", "flow_chart", "map"):
            self.assertIsNone(docpic.read_as(FIGURE.format(typ, HOSTS), printed(HOSTS)))

    def test_a_heat_map_keeps_its_table_inside_the_figure(self):
        self.assertEqual(docpic.read_as(TABLE.replace("Rice", "3").replace("Barley", "4"), HEAT), ("figure", "heatmap"))
        out = docpic.figure("# Visits\n\n" + TABLE, "heatmap", pipeline._poster)
        self.assertIn(TABLE, out)
        self.assertIn("<picture_text>Visits</picture_text>", out)

    def test_the_data_of_a_second_chart_stay_when_a_reading_becomes_one_figure(self):
        chart = '<figure data-type="chart">\n' + TABLE + "\n<picture_description>Two bars.</picture_description>\n</figure>"
        out = core.merge_figure('<figure data-src="a.png"></figure>', pipeline._poster([FIGURE.format("logo", "Corner Shop"), "OK Save Cancel", chart]))
        self.assertEqual(out.count("<figure"), 1)
        for part in ('data-type="logo"', "<picture_text>Corner Shop\nOK Save Cancel</picture_text>\n" + TABLE + "\n<picture_description>A picture."):
            self.assertIn(part, out)
        self.assertIn(TABLE, pipeline._poster([FIGURE.format("logo", "Corner Shop"), chart]))

    def test_a_table_with_a_coloured_head_is_no_heat_map(self):
        head = paper()
        ImageDraw.Draw(head).rectangle([0, 0, 600, 60], fill=(30, 60, 160))
        self.assertEqual(place(TABLE, head), "body")

    def test_tiles_with_a_price_each(self):
        tiles = "<table>" + "".join(f"<tr><td>Oak chair {i}<br>12{i}.00</td><td>Pine table {i}<br>23{i}.00</td></tr>" for i in range(4)) + "</table>"
        self.assertEqual(place(tiles, paper()), "figure")

    def test_the_days_of_a_calendar(self):
        def month(day, first=("Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"), week=False):
            rows = [("Wk",) * week + first] + [(str(9 + r),) * week + tuple(day(7 * r + c - 2) if 1 <= 7 * r + c - 2 <= 30 else "" for c in range(7)) for r in range(5)]
            return "<table border=1>" + "".join("<tr>" + "".join(f"<td>{c}</td>" for c in r) + "</tr>" for r in rows) + "</table>"
        plain = month(str)
        self.assertEqual(docpic.read_as(plain, paper()), ("figure", None))
        self.assertEqual(place("# April\n\n" + month(lambda d: f"{d} Choir" if d % 7 == 3 else str(d)), paper()), "figure")
        self.assertEqual(place(month(str, week=True), paper()), "figure")
        window = plain.replace("<table border=1>", '<table border=1><tr><td colspan="2">Today</td><td colspan="5">April 2027</td><td>Month</td></tr>').replace("</td></tr>", "</td><td></td></tr>")
        self.assertEqual(place(window, paper()), "figure")
        self.assertEqual(place(month(lambda d: f"{d}일"), paper()), "figure")
        self.assertEqual(place(month(lambda d: f"{d} Choir at eight"), paper()), "body")
        self.assertEqual(place(month(lambda d: str(3 * d)), paper()), "body")
        numbered = "<table border=1>" + "".join(f"<tr><td>{n}</td><td>Rice</td></tr>" for n in range(1, 31)) + "</table>"
        self.assertEqual(place(numbered, paper()), "body")

    def test_the_details_beside_a_bar_code(self):
        code, two = FIGURE.format("bar_code", "4006381333931"), "<table border=1><tr><td>Batch</td><td>B2207</td></tr><tr><td>Size</td><td>M</td></tr></table>"
        self.assertEqual(docpic.read_as(code + "\n\n" + two, paper()), ("figure", None))
        self.assertEqual(docpic.read_as("Oat drink\n\n" + code + "\n\n" + two, paper()), ("figure", None))
        longer = TABLE.replace("</table>", "<tr><td>Oats</td><td>31</td></tr><tr><td>Malt</td><td>9</td></tr></table>")
        self.assertNotEqual(place(longer + "\n\n" + code, paper()), "figure")
        with mock.patch.object(docpic, "ACTIVE", frozenset({"label"})):
            self.assertEqual(place(code + "\n\nBatch B2207", paper()), "figure")
            self.assertIsNone(place(code + "\n\nPlease bring this sheet with you when you collect your parcel at the counter.", paper()))
            self.assertIsNone(place(FIGURE.format("map", "Harbour") + "\n\n" + two, paper()))

    def test_names_below_lines_to_sign_on(self):
        reading = "<table border=1><tr><td>J. Novak</td><td>C. Vesper</td></tr><tr><td>Tenant</td><td>Landlord</td></tr></table>"

        def sheet(*lines, dots=False):
            im = Image.new("RGB", (600, 180), "white")
            d = ImageDraw.Draw(im)
            for x in (40, 340):
                for i in range(9):
                    d.line([x + 14 * i, 60, x + 14 * i + 7, 80], fill=(20, 20, 20), width=2)
            for x, y, u, v in lines:
                for a in range(x, u, 4) if dots else ():
                    d.point([a, y], fill="black"), d.point([a + 1, y], fill="black")
                if not dots:
                    d.line([x, y, u, v], fill="black")
            return im
        beside = (30, 100, 270, 100), (330, 100, 570, 100)
        self.assertEqual(docpic.read_as(reading, sheet(*beside)), ("figure", "signature"))
        self.assertEqual(docpic.read_as(reading, sheet(*beside, dots=True)), ("figure", "signature"))
        self.assertEqual(place(reading, sheet()), "body")
        self.assertEqual(place(reading, sheet((30, 50, 570, 50), *beside)), "body")
        self.assertEqual(place(reading, sheet(*beside, (300, 40, 300, 160))), "body")
        self.assertEqual(place(reading), "body")

    def test_a_drawing_with_its_title_block(self):
        drawing = FIGURE.format("other", "120\n45\nR8\n2x M6\n30") + "\n\n" + TABLE
        self.assertEqual(place(drawing, paper()), "figure")

    def test_a_label_written_as_formula_is_no_formula(self):
        self.assertEqual(place(r"$$\text{R}^{1} \quad \text{R}^{4} \tag{1a}$$"), "figure")

    def test_a_few_loose_lines_are_no_sheet(self):
        self.assertEqual(place("# Spring fair\n\n12 May\n\nTown hall\n\nFree entry", paper(colour=(250, 220, 40))), "figure")

    def test_a_chart_is_left_to_the_model(self):
        self.assertIsNone(docpic.read_as(FIGURE.format("bar_chart", "May 12\nJune 30")))


class Columns(unittest.TestCase):
    def test_all_letters_on_one_grid(self):
        for picture in (printed(HOSTS), printed(HOSTS, ground=(30, 34, 42)), printed(HOSTS).resize((1680, 900), 0), printed(HOSTS).rotate(1, fillcolor=(255, 255, 255))):
            fit, *lines = letters.columns(picture)
            self.assertGreater(fit, .85)
            self.assertEqual(lines, [7, 0, 0])
        self.assertLess(letters.columns(printed(HOSTS, own=range(9)))[0], .6)

    def test_a_line_in_another_type_at_the_top_or_the_foot(self):
        self.assertEqual(letters.columns(printed("In the file config you will find\n" + HOSTS, own=[0]))[1:], (7, 1, 0))
        self.assertEqual(letters.columns(printed(HOSTS + "\nExtract from the file config, shortened", own=[7]))[1:], (7, 0, 1))
        self.assertLess(letters.columns(printed(HOSTS, own=[1, 3, 5]))[0], .75)

    def test_too_little_print_or_a_title_tell_nothing(self):
        for picture in (printed("Port 22\nUser me"), printed(HOSTS.replace("\n", " ")[:45]), Image.new("RGB", (300, 200), "white"), printed(HOSTS, title="CONFIG")):
            self.assertEqual(letters.columns(picture)[0], 0)


class Reader:
    batch_size = 4

    def __init__(self, text):
        self.text = text

    def read(self, images):
        return [dict(raw=self.text, finish="stop", ntok=1, violations=[]) for _ in images]


def convert(text, image, every=False, page='Before\n\n<figure data-kind="image" data-src="a.png"></figure>\n\nAfter'):
    class Resolver:
        fmt, duplicates = "docx", set()

        def __call__(self, tag, n):
            return b"x"
    with mock.patch.object(pipeline.render, "rgb", return_value=image):
        return pipeline._pictures([page], Resolver(), Reader(text), dict(readings=[], warnings=[]), every=every)[0]


class InTheDocument(unittest.TestCase):
    def test_a_table_picture_becomes_a_table_after_its_figure(self):
        out = core.blocks(convert(TABLE, paper()))
        self.assertEqual([core.kind(b) for b in out], ["text", "figure", "table", "text"])
        self.assertNotIn("<table", out[1])

    def test_the_page_does_not_overrule_a_document(self):
        seen = 'Before\n\n<figure data-kind="image" data-src="a.png" data-type="infographic">\n<picture_text>Item May\nRice 120</picture_text>\n</figure>\n\nAfter'
        self.assertIn(TABLE, core.blocks(convert(TABLE, paper(), True, seen)))

    def test_a_window_stays_in_its_figure(self):
        window = "File  Edit  View  Help\n\n" + TABLE + "\n\nSave\n\nCancel"
        for every in (False, True):
            out = core.blocks(convert(window, paper(), every))
            self.assertEqual([core.kind(b) for b in out], ["text", "figure", "text"])
            self.assertIn("Barley", out[1])

    def test_switch(self):
        with mock.patch.object(docpic, "ACTIVE", frozenset()):
            self.assertIsNone(docpic.read_as(TABLE, paper()))
            self.assertEqual(len(core.blocks(convert(TABLE, paper()))), 3)
        with mock.patch.object(docpic, "ACTIVE", frozenset({"formula"})):
            self.assertIsNone(docpic.read_as(CODE))


if __name__ == "__main__":
    unittest.main()
