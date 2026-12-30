"""Enlarged reading of embedded pictures."""
import io
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import numpy as np
from PIL import Image, ImageDraw, ImageOps

from atparser.mopd import lettering, letters, marks, pipeline, render

NATIVE = "Intro line here\n\n" + '<figure data-kind="image" data-src="a.png"></figure>' + "\n\nLast line here"
SAYS = "<picture_description>A plan of the town.</picture_description>"


def print_(size=(300, 200), high=12, colour="white"):
    im = Image.new("RGB", size, colour)
    draw = ImageDraw.Draw(im)
    for y in range(8, size[1] - high - 2, high * 3):
        for x in range(10, size[0] - high, high * 3 // 2):
            draw.rectangle([x, y, x + max(2, high // 3), y + high - 1], fill="black")
    return im


def table(*lines, high=9, wide=100, size=None, side=0, ruled=()):
    im = Image.new("RGB", size or (20 + wide * max(map(len, lines)), 20 + 4 * high * len(lines)), "white")
    draw, step = ImageDraw.Draw(im), high * 4 // 3
    for n, line in enumerate(lines):
        for c, word in enumerate(line):
            for i in range(word or 0):
                x, y = round(12 + wide * c + side * (wide - 30 - word * step)) + i * step, 14 + 4 * high * n
                draw.rectangle([x, y, x + high // 3, y + high - 1], fill="black")
    for c in ruled:
        draw.line([5 + wide * c, 4, 5 + wide * c, im.height - 5], fill="black")
    return im


OPEN = (4, 5, 3), (6, 4, 4), (5, 3, 5), (3, 5, 4), (6, 4, 3)


def picture(size=(300, 200), colour="white"):
    out = io.BytesIO()
    print_(size, colour=colour).save(out, "PNG")
    return out.getvalue()


def figure(*lines, typ="map"):
    return f'<figure data-type="{typ}">\n<picture_text>' + "\n".join(lines) + f"</picture_text>\n{SAYS}\n</figure>"


class Resolver:
    fmt, duplicates = "docx", set()

    def __init__(self, *raws):
        self.raws, self.calls = list(raws) or [picture()], 0

    def __call__(self, attrs, page):
        self.calls += 1
        return self.raws[(self.calls - 1) % len(self.raws)]


class Reader:
    batch_size, faults, faults2, finish, finish2 = 4, (), (), "stop", "stop"

    def __init__(self, first, second=""):
        self.first, self.second, self.seen = first, second, []

    def read(self, images):
        self.seen += [im.size for im in images]
        return [dict(raw=self.second, finish=self.finish2, ntok=1, violations=list(self.faults2)) if im.size == (1273, 1800)
                else dict(raw=self.first, finish=self.finish, ntok=1, violations=list(self.faults)) for im in images]


def read(reader, resolver=None, page=NATIVE, twice=True):
    info = dict(readings=[], warnings=[])
    out = pipeline._pictures([page], resolver or Resolver(), render.Close(reader), info, every=True,
                             again=render.Close(reader, render.on_page) if twice else None)[0]
    return out, info


class Views(unittest.TestCase):
    def test_small_pictures_grow_up_to_four_times_and_to_the_length_of_a_page(self):
        self.assertEqual(render.enlarged(print_((300, 200))).size, (1200, 800))
        self.assertEqual(render.enlarged(print_((600, 1200))).size, (900, 1800))

    def test_pictures_without_letters_stay_as_they_are(self):
        self.assertEqual(letters.height(print_(high=12)), 12)
        self.assertAlmostEqual(letters.height(print_(high=31)), 31, delta=5)
        self.assertEqual(render.enlarged(print_(high=31)).size, (1200, 800))
        for im in (Image.new("RGB", (300, 200)), Image.new("RGB", (300, 200), "red")):
            self.assertEqual(letters.height(im), 0)
            self.assertIs(render.enlarged(im), im)
            with mock.patch.object(render, "_LETTERS", "0"):
                self.assertEqual(render.enlarged(im).size, (1200, 800))

    def test_letters_of_touching_and_broken_parts(self):
        im = Image.new("L", (400, 60), 255)
        draw = ImageDraw.Draw(im)
        for x in range(10, 380, 24):
            draw.rectangle([x, 20, x + 2, 34], fill=0)
            draw.rectangle([x + 9, 20, x + 11, 34], fill=0)
            draw.rectangle([x, 33, x + 11, 34], fill=0)
        self.assertEqual(letters.height(im), 15)
        (top, foot, left, right, _), _ = letters.parts(np.array([[1, 0, 1, 0, 0], [1, 0, 1, 0, 1], [1, 1, 1, 0, 0]], bool))
        high, wide = foot - top, right - left
        self.assertEqual(sorted(zip(high.tolist(), wide.tolist())), [(1, 1), (3, 3)])

    def test_letters_are_counted(self):
        self.assertEqual(letters.count(print_((300, 200), high=12)), 80)
        self.assertEqual(letters.count(Image.new("RGB", (300, 200), "white")), 0)

    def test_a_picture_as_long_as_a_page_stays(self):
        for size in ((1800, 900), (4000, 3000), (1750, 40)):
            self.assertEqual(render.enlarged(Image.new("RGB", size)).size, size)

    def test_off(self):
        with mock.patch.object(render, "_ENLARGE", "0"):
            self.assertEqual(render.enlarged(print_()).size, (300, 200))

    def test_the_second_look_is_the_picture_on_a_white_page(self):
        sheet = render.on_page(Image.new("RGB", (300, 200), "red"))
        self.assertEqual(sheet.size, (1273, 1800))
        self.assertEqual(sheet.getpixel((5, 5)), (255, 255, 255))
        self.assertEqual(sheet.getpixel((1273 // 2, 130)), (255, 0, 0))
        self.assertEqual(sheet.getpixel((1273 // 2, 120 + 600 + 5)), (255, 255, 255))

    def test_a_wide_picture_fits_on_the_page(self):
        sheet = render.on_page(Image.new("RGB", (5000, 100), "red"))
        self.assertEqual([sheet.getpixel((x, 125)) for x in (110, 130, 1140, 1165)], [(255,) * 3, (255, 0, 0), (255, 0, 0), (255,) * 3])

    def test_a_small_picture_file_is_enlarged_and_a_page_is_not(self):
        with tempfile.TemporaryDirectory() as tmp:
            for size, view, tiled in (((400, 500), (1440, 1800), None), ((1000, 1240), (1000, 1240), True), ((2480, 3508), (2480, 3508), True)):
                path = Path(tmp) / f"{size[0]}.png"
                path.write_bytes(picture(size))
                page, = render.pages(path, "png", [""], None, {})
                self.assertEqual((page.size, page.info.get("raster")), (view, tiled))


class Tables(unittest.TestCase):
    def test_print_in_three_columns(self):
        for high in (6, 9):
            self.assertEqual(letters.table_lines(table(*OPEN, high=high)), 5)
        for side in (.5, 1):
            self.assertEqual(letters.table_lines(table(*OPEN, side=side)), 5)
        self.assertFalse(letters.table_lines(table(*(line[:2] for line in OPEN))))
        self.assertFalse(letters.table_lines(table(*OPEN[:2])))
        self.assertFalse(letters.table_lines(print_()))
        self.assertFalse(letters.table_lines(Image.new("RGB", (200, 100), "white")))

    def test_wide_heads_and_names_between_the_rows_do_no_harm(self):
        rows = (None, 13, None, 4), (None, 5, 3, 3), (None, 4, 4, 5), (5, None, None, None), (None, 3, 5, 4), (None, 5, 4, 5), (None, 4, 3, 4)
        self.assertEqual(letters.table_lines(table(*rows)), 7)

    def test_labels_scattered_over_a_drawing_are_no_columns(self):
        self.assertFalse(letters.table_lines(self.scattered((10, 140), (60, 230, 330), (95, 190), (25, 270), (150, 310), (75, 215))))
        self.assertFalse(letters.table_lines(self.scattered((10, 90, 200, 330), (10, 130, 200, 290), (10, 60, 160, 330), (10, 105, 200, 330), (45, 120, 245, 370), (75, 170, 225, 300))))

    def scattered(self, *places):
        im, word = Image.new("RGB", (420, 260), "white"), table((3,)).crop((12, 14, 40, 23))
        for n, line in enumerate(places):
            for x in line:
                im.paste(word, (x, 14 + 40 * n))
        self.assertGreater(letters.height(im), 0)
        return im

    def test_an_open_table_is_seen_in_print_of_the_usual_size_with_a_margin(self):
        for high, times in ((9, 2), (6, 3)):
            im = table(*OPEN, high=high)
            view = render.enlarged(im)
            self.assertEqual(view.size, (times * im.width + 240, times * im.height + 240))
            self.assertEqual(view.getpixel((5, 5)), (255, 255, 255))
            self.assertAlmostEqual(letters.height(view), 18, delta=2)

    def test_print_larger_than_that_keeps_its_size(self):
        im = table(*OPEN, high=20, wide=220)
        self.assertEqual(render.enlarged(im).size, (im.width + 240, im.height + 240))

    def test_a_long_table_grows_no_further_than_other_pictures(self):
        self.assertEqual(render.enlarged(table(*OPEN, size=(1500, 200))).size, (1800 + 240, 240 + 240))
        im = table(*OPEN, size=(1800, 200))
        self.assertIs(render.enlarged(im), im)

    def test_a_table_with_rules_is_enlarged_like_every_picture(self):
        rows, two = table(*OPEN), table(*OPEN)
        for im, lines in ((rows, range(6)), (two, (0, 5))):
            for n in lines:
                ImageDraw.Draw(im).line([3, 5 + 36 * n, im.width - 4, 5 + 36 * n], fill="black")
        upright, striped, dark = table(*OPEN, ruled=(1, 2)), table(*OPEN), ImageOps.invert(table(*OPEN))
        for y in range(8, 170, 72):
            striped.paste((225, 235, 250), (0, y, striped.width, y + 34), striped.crop((0, y, striped.width, y + 34)).convert("L").point(lambda v: 255 * (v > 128)))
        for im in (upright, rows, striped):
            self.assertEqual(letters.table_lines(im), 5)
            self.assertFalse(render.open_table(im))
            self.assertEqual(render.enlarged(im).size, (4 * im.width, 4 * im.height))
        self.assertTrue(render.open_table(table(*OPEN)))
        self.assertTrue(render.open_table(two))
        self.assertTrue(render.open_table(dark))

    def test_the_rule_can_be_switched_off(self):
        im = table(*OPEN)
        with mock.patch.object(render, "_TABLES", "0"):
            self.assertEqual(render.enlarged(im).size, (4 * im.width, 4 * im.height))


class More(unittest.TestCase):
    body = lettering.Body(["The office answers within three days."])

    def test_new_lines_of_a_figure_and_of_plain_text(self):
        own = figure("Town hall", "Library")
        want = own.replace("Library</picture_text>", "Library</picture_text>\n<picture_text>Old mill\nHarbour</picture_text>")
        self.assertEqual(lettering.more(own, figure("Town hall", "Old mill", "Harbour"), self.body), want)
        self.assertEqual(lettering.more(own, "# Town hall\n\n- Old mill\n\nHarbour", self.body), want)

    def test_the_same_words_with_other_line_ends_are_not_new(self):
        own = figure("Opening hours", "Monday to Friday", "9 am to 5 pm")
        self.assertEqual(lettering.more(own, figure("Opening hours Monday to Friday 9 am to 5 pm"), self.body), own)

    def test_misreadings_and_the_text_of_the_document_are_not_new(self):
        own = figure("Marrow Bridge")
        self.assertEqual(lettering.more(own, figure("Marlow Bridge", "The office answers within three days."), self.body), own)

    def test_names_that_look_alike_are_different_places(self):
        own = figure("Yarrow", "Garrowly")
        out = lettering.more(own, figure("Yarrow", "Farrow", "Garrowby", "Arnsby", "Nairnby", "Arnsby"), self.body)
        self.assertEqual(out, own.replace("Garrowly</picture_text>", "Garrowly</picture_text>\n<picture_text>Farrow\nArnsby\nNairnby</picture_text>"))

    def test_a_cell_that_both_readings_have_is_no_source_of_a_misread_copy(self):
        table = "<table border=1><tr><td>Task</td><td>Date</td></tr><tr><td>Review form</td><td>2 May</td></tr></table>"
        own = f'<figure data-type="screenshot_from_computer">\n<picture_text>Tools</picture_text>\n{table}\n</figure>'
        out = lettering.more(own, f"{figure('Tools')}\n\n{table}\n\nDelete\n\nOK", self.body)
        self.assertEqual(out, own.replace("</table>", "</table>\n<picture_text>Delete\nOK</picture_text>"))
        self.assertNotIn("Delate", lettering.more(own.replace("Tools", "Tools\nDelete"), f"{figure('Tools')}\n\n{table}\n\nDelate", self.body))

    def test_a_line_explains_one_misread_copy(self):
        own = figure("Gate 11", "Harbour")
        self.assertIn("<picture_text>Gate 14</picture_text>", lettering.more(own, figure("Gate 1l", "Gate 14", "Harbour"), self.body))

    def test_estimated_numbers_of_a_chart_are_no_lettering(self):
        own = figure("Visitors", typ="chart")
        table = "<table border=1><tr><td>Spring</td><td>412</td></tr></table>"
        self.assertEqual(lettering.more(own, f'<figure data-type="chart">\n{table}\n</figure>', self.body), own)
        self.assertEqual(lettering.more(own, table, self.body), own)

    def test_only_a_figure_with_lettering_is_looked_at_again(self):
        self.assertTrue(lettering.unsure(figure("Town hall")))
        self.assertFalse(lettering.unsure(f'<figure data-type="natural_image">\n{SAYS}\n</figure>'))
        self.assertFalse(lettering.unsure(figure("Town hall") + "\n\nA page of text"))


class Pipeline(unittest.TestCase):
    def test_the_merge_adds_what_the_second_look_finds(self):
        reader = Reader(figure("Town hall"), figure("Town hall", "Harbour"))
        out, info = read(reader)
        self.assertIn("<picture_text>Town hall</picture_text>\n<picture_text>Harbour</picture_text>", out)
        self.assertEqual(reader.seen, [(1200, 800), (1273, 1800)])
        self.assertEqual([r.get("look") for r in info["readings"]], [None, 2])

    def test_picture_mode_reads_once(self):
        reader = Reader(figure("Town hall"), figure("Town hall", "Harbour"))
        out, _ = read(reader, twice=False)
        self.assertNotIn("Harbour", out)
        self.assertEqual(reader.seen, [(1200, 800)])

    def test_a_photo_without_lettering_is_read_once(self):
        reader = Reader(f'<figure data-type="natural_image">\n{SAYS}\n</figure>', figure("Made up"))
        self.assertNotIn("Made up", read(reader)[0])
        self.assertEqual(len(reader.seen), 1)

    def test_equal_pictures_get_one_second_look(self):
        page = NATIVE + '\n\n<figure data-kind="image" data-src="b.png"></figure>'
        reader = Reader(figure("Town hall"), figure("Town hall", "Harbour"))
        out, _ = read(reader, page=page)
        self.assertEqual(out.count("Harbour"), 2)
        self.assertEqual(reader.seen.count((1273, 1800)), 1)

    def test_the_second_look_stands_in_for_a_refused_reading(self):
        reader = Reader("<picture_text></picture_text>", figure("Town hall"))
        out, info = read(reader)
        self.assertIn("Town hall", out)
        self.assertEqual(len(info["warnings"]), 1)
        self.assertEqual(reader.seen, [(1200, 800), (1273, 1800)])

    def test_a_sound_second_look_goes_before_a_recovered_reading(self):
        wrong = Reader('<figure data-type="map"><picture_text>Lobbi', figure("Lobby", "Stairs"))
        wrong.faults = ["unclosed:<figure>"]
        out, info = read(wrong)
        self.assertIn("Lobby", out)
        self.assertNotIn("Lobbi", out)
        out, _ = read(wrong, twice=False)
        self.assertIn("<picture_text>Lobbi</picture_text>", out)

    def test_a_recovered_reading_stays_when_the_second_look_is_faulty_too(self):
        wrong = Reader('<figure data-type="map"><picture_text>Lobbi', "<picture_text>Lobby")
        wrong.faults = wrong.faults2 = ["unclosed:<picture_text>"]
        out, _ = read(wrong)
        self.assertIn("<picture_text>Lobbi</picture_text>", out)

    def test_a_reading_without_an_end_is_not_recovered(self):
        wrong = Reader('<figure data-type="chart"><picture_text>Sales 1 Sales 2')
        wrong.faults, wrong.finish = ["unclosed:<figure>"], "length"
        self.assertNotIn("Sales", read(wrong, twice=False)[0])

    def test_the_second_look_stands_in_for_a_reading_that_stops_after_the_title(self):
        table = "<table><tr><td>Birch Hill</td><td>41</td></tr><tr><td>Mill Lane</td><td>17</td></tr></table>"
        reader = Reader(figure("Town plan"), f'<figure data-type="map">\n<picture_text>Legend of districts</picture_text>\n{table}\n</figure>')
        out, info = read(reader)
        self.assertEqual(reader.seen, [(1200, 800), (1273, 1800)])
        for line in ("Town plan", "Legend of districts", "Birch Hill", "17"):
            self.assertEqual(out.count(line), 1, line)
        with mock.patch.object(pipeline, "_STUBS", "0"):
            self.assertNotIn("Birch Hill", read(Reader(reader.first, reader.second))[0])

    def test_a_short_reading_of_a_picture_with_few_letters_is_whole(self):
        few = Image.new("RGB", (300, 200), "white")
        few.paste(print_((120, 60)), (20, 20))
        self.assertLess(letters.count(few), pipeline.MANY)
        self.assertFalse(pipeline._stub(figure("Sale"), lambda: few))
        self.assertTrue(pipeline._stub(figure("Sale"), print_))
        self.assertFalse(pipeline._stub(figure("Sale now on all winter coats, boots and gloves"), print_))
        self.assertFalse(pipeline._stub(f'<figure data-type="natural_image">\n{SAYS}\n</figure>', print_))

    def test_a_second_look_that_says_little_more_only_adds(self):
        out, _ = read(Reader(figure("Town plan", "Station"), figure("Town plan", "Old mill")))
        self.assertLess(out.index("Station"), out.index("Old mill"))

    def test_picture_mode_reads_a_title_once(self):
        reader = Reader(figure("Town plan"), figure("Town plan", "Birch Hill", "Mill Lane", "Old Harbour"))
        out, _ = read(reader, twice=False)
        self.assertEqual(reader.seen, [(1200, 800)])
        self.assertNotIn("Birch Hill", out)

    def test_the_state_of_a_reading_is_kept_for_the_second_pass(self):
        wrong, memo, info = Reader('<figure data-type="map"><picture_text>Lobbi', figure("Lobby", "Stairs")), {}, dict(readings=[], warnings=[])
        wrong.faults = ["unclosed:<figure>"]
        again = render.Close(wrong, render.on_page)
        for every in (False, True):
            out = pipeline._pictures([NATIVE], Resolver(), render.Close(wrong), info, every=every, memo=memo, again=again)[0]
            self.assertIn("Lobby", out)
            self.assertNotIn("Lobbi", out)
        self.assertEqual(wrong.seen, [(1200, 800), (1273, 1800)])

    def test_both_refused_keeps_the_native_reference(self):
        out, _ = read(Reader("<picture_text></picture_text>", "<picture_text></picture_text>"))
        self.assertEqual(out, NATIVE)

    def test_a_repaired_reading_with_its_end_counts_like_a_sound_one(self):
        whole = figure("Lobby", "Stairs")
        out, _ = read(Reader(whole, figure("Lobbi", "Stairs", "Exit")))
        for broken in (whole[:-len("\n</figure>")], whole.replace("<picture_description>", ""), whole + "\n</figure>", whole.replace("</picture_text>", "")):
            wrong = Reader(broken, figure("Lobbi", "Stairs", "Exit"))
            wrong.faults = ["mis_nested:</figure>"]
            self.assertEqual(read(wrong)[0], out)
        self.assertIn("Exit", out)

    def test_a_second_look_is_repaired_as_well(self):
        reader = Reader(figure("Town hall"), figure("Town hall", "Harbour")[:-len("\n</figure>")])
        reader.faults2 = ["unclosed:<figure>"]
        self.assertIn("Harbour", read(reader)[0])
        reader = Reader("<picture_text></picture_text>", figure("Harbour")[:-len("\n</figure>")])
        reader.faults2 = ["unclosed:<figure>"]
        self.assertIn("Harbour", read(reader)[0])

    def test_a_second_look_that_was_made_to_end_has_to_be_sound(self):
        for first, finish in (("Pier Pier Pier Pier", "length"), (figure("Town hall"), "stop")):
            reader = Reader(first, figure("Town hall", "Harbour")[:-len("\n</figure>")])
            reader.finish, reader.finish2, reader.faults2 = finish, "stop_rescued", ["unclosed:<figure>"]
            self.assertNotIn("Harbour", read(reader)[0])
            reader.second, reader.faults2 = reader.second + "\n</figure>", ()
            self.assertIn("Harbour", read(reader)[0])


class GuessedType(unittest.TestCase):
    CELLS = "<table border=1><tr><td></td><td>Direct</td><td>Online</td></tr><tr><td>Legal</td><td>81</td><td>97</td></tr><tr><td>Admin</td><td>21</td><td>33</td></tr></table>"

    def of(self, raw, picture, page=NATIVE):
        reader = Reader(raw)
        reader.faults = ["picture_text_outside_figure"]
        return read(reader, Resolver(picture), page)[0]

    @staticmethod
    def heat():
        a = np.zeros((300, 300, 3), np.uint8)
        for y in range(5):
            for x in range(5):
                a[y * 60:y * 60 + 60, x * 60:x * 60 + 60] = 250 - 24 * (x + y), 40 + 24 * y, 30 + 30 * x
        out = io.BytesIO()
        Image.fromarray(a).save(out, "PNG")
        return out.getvalue()

    def test_the_picture_shows_what_it_is(self):
        out = self.of(self.CELLS + "\n<picture_text>Cases handled</picture_text>", self.heat())
        self.assertIn('data-type="heatmap"', out)
        self.assertIn(self.CELLS, out)
        self.assertIn("<picture_text>Cases handled</picture_text>", out)

    def test_the_page_saw_what_it_is(self):
        page = NATIVE.replace('data-src="a.png"></figure>', 'data-src="a.png" data-type="map">\n<picture_text>Lobby</picture_text>\n</figure>')
        out = self.of("<picture_text>Lobby\nStairs</picture_text>\n" + SAYS, picture(), page)
        self.assertIn('data-type="map"', out)
        self.assertIn("Stairs", out)

    def test_a_type_that_was_read_stays(self):
        page = NATIVE.replace('data-src="a.png"></figure>', 'data-src="a.png" data-type="map">\n<picture_text>Lobby</picture_text>\n</figure>')
        self.assertFalse(marks.type_guessed(figure("Lobby", typ="logo")[:-9], figure("Lobby", typ="logo")))
        with mock.patch.object(pipeline, "_seen_type", side_effect=AssertionError):
            self.of(figure("Lobby", "Stairs", typ="logo")[:-len("\n</figure>")], picture(), page)


class PictureFiles(unittest.TestCase):
    def looks(self, reader, image=None):
        info = dict(readings=[], warnings=[])
        with mock.patch.object(render, "pages", lambda *a: iter([image or print_((900, 600))])):
            out = pipeline._file_looks([reader.first], Path("a.png"), "png", [""], None, reader, info)
        return out[0], reader

    def test_lettering_of_the_second_look_is_added(self):
        out, reader = self.looks(Reader(figure("Town map"), figure("Town map", "Lake Road")))
        self.assertIn("Lake Road", out)
        self.assertEqual(reader.seen, [(1273, 1800)])

    def test_a_reading_that_stops_early_gives_way(self):
        names = [f"Harbour district number {n}" for n in range(9)]
        out, _ = self.looks(Reader(figure("Town map"), figure("Town map", *names)))
        self.assertTrue(all(n in out for n in names))

    def test_a_figure_with_text_under_it_does_not_give_way(self):
        first = figure("R1") + "\n\nX = S, NH"
        out, _ = self.looks(Reader(first, "$$ X = \\text{S}, \\text{NH}, \\text{CH}_2 and much more lettering of this kind $$"))
        self.assertEqual(out, first)

    def test_a_page_of_text_is_read_once(self):
        first = "# Notice\n\nThe hall is closed on Monday and on Tuesday, because the floor is renewed."
        out, reader = self.looks(Reader(first, "other"), picture_of_a_page())
        self.assertEqual((out, reader.seen), (first, []))

    def test_off(self):
        with mock.patch.object(pipeline, "_FILE_LOOKS", "0"):
            out, reader = self.looks(Reader(figure("Town map"), figure("Town map", "Lake Road")))
        self.assertEqual((reader.seen, "Lake Road" in out), ([], False))


def picture_of_a_page():
    return Image.new("RGB", (900, 600), "white")


if __name__ == "__main__":
    unittest.main()
