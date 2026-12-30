"""Placement of drawn regions."""
import random
import time
import unittest
from unittest import mock

from PIL import Image

from atparser.mopd import core, drawn, pipeline, regions


def rect(l, t, r, b):
    return [2, l, t, r, b, 1, 5]


def page(*objs, w=600, h=800):
    return {"w": w, "h": h, "objs": list(objs)}


class Regions(unittest.TestCase):
    def test_a_plot_with_very_many_points(self):
        r = random.Random(1)
        points = [(r.uniform(105, 490), r.uniform(205, 590)) for _ in range(40000)]
        start = time.monotonic()
        found = regions.page_regions(page(rect(100, 200, 500, 600), rect(120, 220, 140, 240), rect(400, 220, 440, 240), *(rect(x, y, x + 3, y + 3) for x, y in points)))
        self.assertLess(time.monotonic() - start, 20)
        self.assertEqual([tuple(map(round, b)) for b in found], [(92, 192, 508, 608)])

    def test_a_line_that_ends_far_outside_the_page(self):
        found = regions.page_regions(page(rect(60, 320, 140, 380), rect(200, 320, 280, 380), rect(140, 349, 200, 351), rect(-3e7, 500, 3e7, 501)))
        self.assertEqual(len(found), 1)

    def test_boxes_with_gaps_and_connectors_are_a_drawing(self):
        p = page(rect(50, 300, 500, 400), rect(60, 320, 140, 380), rect(200, 320, 280, 380), rect(340, 320, 420, 380),
                 rect(140, 349, 200, 351), rect(280, 349, 340, 351))
        self.assertEqual(len(regions.page_regions(p)), 1)

    def test_touching_cells_are_a_table(self):
        cells = [rect(50 + 100 * c, 100 + 30 * r, 150 + 100 * c, 130 + 30 * r) for c in range(3) for r in range(3)]
        self.assertEqual(regions.page_regions(page(*cells)), [])

    def test_one_box_is_a_border_not_a_drawing(self):
        self.assertEqual(regions.page_regions(page(rect(50, 300, 500, 400), rect(51, 301, 499, 399))), [])

    def test_rules_are_not_a_drawing(self):
        self.assertEqual(regions.page_regions(page(rect(50, 60, 550, 61), rect(50, 760, 550, 761))), [])

    def test_a_picture_is_a_known_slot(self):
        p = page([3, 50, 300, 500, 400, 0, 0], rect(60, 320, 140, 380), rect(200, 320, 280, 380))
        self.assertEqual(regions.page_regions(p), [])

    def test_long_rules_both_ways_are_table_borders(self):
        rules = [rect(50, 100 + 30 * i, 500, 102 + 30 * i) for i in range(5)] + [rect(50 + 90 * i, 100, 52 + 90 * i, 220) for i in range(6)]
        cells = [rect(60, 110, 100, 130), rect(200, 110, 240, 130)]
        self.assertEqual(regions.page_regions(page(*rules, *cells)), [])

    def test_a_drawing_repeated_on_many_pages_is_the_master(self):
        import tempfile
        boxes = [rect(50, 300, 140, 380), rect(200, 300, 290, 380), rect(150, 339, 200, 341)]
        pages = [page(*boxes) for _ in range(4)]
        with mock.patch.object(regions, "scan", return_value=pages), mock.patch.object(regions, "lines", return_value=[[]] * 4):
            self.assertEqual(regions.find("x.pdf"), [])

    def test_letters_drawn_as_outlines_are_no_shapes(self):
        glyphs = [[2, 50 + 12 * i, 100, 60 + 12 * i, 110, 0, 120] for i in range(10)]
        self.assertEqual(regions.page_regions(page(*glyphs)), [])


FIG = '<figure data-type="flow_chart">\n<picture_text>Apply\nCheck\nSend</picture_text>\n</figure>'


class Readings(unittest.TestCase):
    FIGURE = '<figure data-type="flow_chart">\n<picture_text>Order\nPack</picture_text>\n<picture_description>Two steps.</picture_description>\n</figure>'

    def test_a_damaged_reading_is_repaired_unless_it_was_made_to_end(self):
        regions = [({"page": 1, "box": [0, 0, 9, 9], "inside": [], "anchor": "Intro line", "spots": []}, Image.new("RGB", (9, 9)))]
        for raw, finish, there in ((self.FIGURE, "stop", True), (self.FIGURE[:-9], "stop", True), (self.FIGURE, "stop_rescued", True), (self.FIGURE[:-9], "stop_rescued", False)):
            answer = dict(raw=raw, finish=finish, ntok=1, violations=[] if raw.endswith("</figure>") else ["unclosed:<figure>"])
            reader = mock.Mock(batch_size=1, read=lambda images: [dict(answer) for _ in images])
            with mock.patch.object(drawn, "views", return_value=regions):
                page, = drawn.add("x", "pdf", ["Intro line\n\nEnd"], reader, dict(readings=[], warnings=[]), pipeline._predict, lambda t: t)
            self.assertEqual("Pack" in page, there)


class Place(unittest.TestCase):
    def setUp(self):
        switch = mock.patch.object(drawn, "_KEEP_NATIVE", "0")
        switch.start()
        self.addCleanup(switch.stop)

    def test_typed_figure_only(self):
        self.assertIsNone(drawn._typed_figure("Plain text"))
        self.assertIsNone(drawn._typed_figure('<figure data-type="table"><table><tr><td>a</td></tr></table></figure>'))
        self.assertEqual(drawn._typed_figure("Intro\n\n" + FIG), FIG)

    def test_parser_lines_inside_the_drawing_move_into_it(self):
        pages = ["# T\n\nIntro line\n\nApply\n\nCheck\n\nSend\n\nAfter text"]
        result, moved = drawn._place(pages, FIG, ["Apply", "Check", "Send"], None)
        self.assertEqual(moved, 3)
        self.assertEqual(result[0], "# T\n\nIntro line\n\n" + FIG + "\n\nAfter text")

    def test_a_line_the_figure_lacks_stays(self):
        pages = ["Intro line\n\nApply\n\nOther words"]
        result, moved = drawn._place(pages, FIG, ["Apply", "Other words"], None)
        self.assertEqual(moved, 1)
        self.assertIn("Other words", result[0])

    def test_a_drawing_without_text_goes_after_the_line_above(self):
        pages = ["Intro line here\n\nAfter text"]
        result, moved = drawn._place(pages, FIG, [], "Intro line here")
        self.assertEqual(result[0], "Intro line here\n\n" + FIG + "\n\nAfter text")

    def test_a_drawing_at_the_top_of_a_page_goes_over_the_line_below(self):
        lines = [[("Intro line here", 50, 700, 200, 712)], [("Apply", 60, 90, 100, 100), ("7", 300, 60, 306, 70), ("Figure 2. Steps of a request", 50, 260, 220, 272), ("After text", 50, 300, 120, 312)]]
        self.assertIsNone(regions.above(lines, 2, (50, 40, 400, 250), {"Apply", "7"}))
        below = regions.below(lines, 2, (50, 40, 400, 250), {"Apply", "7"})
        self.assertEqual(below, "Figure 2. Steps of a request")
        pages = ["Intro line here\n\nFigure 2. Steps of a request that is approved\n\nAfter text"]
        for native in ("0", "1"):
            with mock.patch.object(drawn, "_KEEP_NATIVE", native):
                for anchor in (None, "no.", "Not on the page"):
                    result = drawn._place(pages, FIG, [], anchor, (), below)[0][0]
                    self.assertTrue(result.startswith("Intro line here\n\n<figure") and result.endswith("</figure>\n\nFigure 2. Steps of a request that is approved\n\nAfter text"), result)

    def test_a_line_that_other_fonts_break_into_pieces(self):
        box = (50, 40, 400, 250)
        lines = [[("Another line above", 50, 2, 160, 12), ("过咨询次数问题每年都会出现", 60, 16, 220, 46), ("不", 50, 10, 60, 30), ("7", 300, 4, 306, 30), ("3", 50, 252, 56, 264), ("增えました。参加機関は全部で", 60, 256, 260, 268)]]
        self.assertEqual((regions.above(lines, 1, box, set()), regions.below(lines, 1, box, set())), ("过咨询次数问题每年都会出现", "增えました。参加機関は全部で"))
        pages = ["Intro\n\n不过咨询次数问题每年都会出现，需要应对。\n\n経路は3%增えました。参加機関は全部で9か所です。"]
        self.assertEqual(drawn._at(pages, "过咨询次数问题每年都会出现"), (0, 2))
        self.assertEqual(drawn._at(pages, "增えました。参加機関は全部で", True), (0, 2))
        self.assertIsNone(drawn._at(pages, "咨询次数"))

    def test_the_line_below_on_another_slide_is_another_line(self):
        pages = ["# Report\n\nVerdane Foods", "# Offices\n\nVerdane Foods opened two", "# Prices"]
        for sheet, found in ((None, (0, 1)), (1, (1, 1)), (2, None)):
            self.assertEqual(drawn._at(pages, "Verdane Foods", True, sheet), found)

    def test_no_place_no_figure(self):
        self.assertIsNone(drawn._place(["Some text"], FIG, [], "Not on the page"))


class Beside(unittest.TestCase):
    def test_a_figure_of_which_nothing_is_left_is_not_placed(self):
        chart = '<figure data-type="chart">\n<picture_text>Apply</picture_text>\n<table><tr><td>May</td><td>4</td></tr><tr><td>June</td></tr></table>%s\n</figure>'
        spots = [("Apply", 0, 0, 9, 9), ("May", 0, 10, 9, 19)]
        with mock.patch.object(drawn, "_KEEP_NATIVE", "1"):
            self.assertIsNone(drawn._place(["Intro line\n\nApply\n\nMay"], chart % "", ["Apply", "May"], "Intro line", spots))
            out = drawn._place(["Intro line\n\nApply\n\nMay"], chart % "\n<picture_description>A chart.</picture_description>", ["Apply", "May"], "Intro line", spots)
            self.assertIn("A chart.", out[0][0])

    def test_printed_cells_of_a_table_that_is_not_proven_stay_as_lettering(self):
        chart = ('<figure data-type="chart">\n<picture_text>Visitors</picture_text>\n<table border=1><tr><td>Month</td><td>Guess</td></tr><tr><td>May</td><td>412</td></tr>'
                 "<tr><td>June x</td><td>388</td></tr></table>\n</figure>")
        spots = [("Visitors", 0, 0, 9, 9), ("May", 0, 10, 9, 19), ("412", 0, 20, 9, 29), ("388", 20, 20, 29, 29), ("June", 20, 10, 29, 19)]
        with mock.patch.object(drawn, "_KEEP_NATIVE", "1"):
            out, _ = drawn._place(["Intro line here\n\nMay\n\nAfter text"], chart, [], "Intro line here", spots)
            self.assertIn("<picture_text>412\n388</picture_text>", out[0])
            self.assertNotIn("<table", out[0])

    def test_a_word_out_of_the_title_is_no_label(self):
        chart = ('<figure data-type="chart">\n<picture_text>Cases by department</picture_text>\n<table border=1><tr><td>Category</td><td>Cases</td></tr><tr><td>PR</td><td>86</td></tr>'
                 "</table>\n<picture_description>A chart.</picture_description>\n</figure>")
        title = [("Cases by department", 20, 0, 80, 9), ("Cases", 20, 0, 38, 9), ("by department", 40, 0, 80, 9)]
        with mock.patch.object(drawn, "_KEEP_NATIVE", "1"):
            out, _ = drawn._place(["Intro line here\n\nPR\n\n86"], chart, ["PR", "86"], "Intro line here", title)
            self.assertNotIn("Cases</picture_text>", out[0])
            out, _ = drawn._place(["Intro line here\n\nPR\n\n86"], chart, ["PR", "86"], "Intro line here", title + [("Cases", 84, 30, 99, 39)])
            self.assertIn("<picture_text>Cases</picture_text>", out[0])


class Absorb(unittest.TestCase):
    def test_loose_lines_of_a_page_table_go_into_the_table(self):
        native = "Intro\n\nName\n\nQty\n\nApple\n\n3\n\nPear\n\n4\n\nOutro"
        ocr = ("Intro\n\n<table><tr><td>Name</td><td>Qty</td></tr><tr><td>Apple</td><td>3</td></tr>"
               "<tr><td>Pear</td><td>4</td></tr></table>\n\nOutro")
        out = core.merge_page(native, ocr)
        self.assertEqual(out.count("Apple"), 1)
        self.assertIn("<table>", out)
        self.assertIn("Outro", out)

    def test_a_few_equal_lines_stay(self):
        native = "Name\n\nBody sentence of the page\n\nQty"
        ocr = "Body sentence of the page\n\n<table><tr><td>Name</td><td>Qty</td></tr></table>"
        self.assertIn("Name", core.merge_page(native, ocr).split("<table>")[0] + core.merge_page(native, ocr))


class Headings(unittest.TestCase):
    NATIVE = "# Title\n\nBody text of the page"

    def test_a_heading_only_the_page_reading_has_is_a_plain_line_when_styles_are_known(self):
        ocr = "# Title\n\nBody text of the page\n\n## Printed only"
        self.assertIn("\n\nPrinted only", core.merge_page(self.NATIVE, ocr, styled=True))
        self.assertNotIn("## Printed only", core.merge_page(self.NATIVE, ocr, styled=True))
        self.assertIn("## Printed only", core.merge_page(self.NATIVE, ocr))

    def test_native_headings_are_untouched(self):
        self.assertTrue(core.merge_page(self.NATIVE, self.NATIVE, styled=True).startswith("# Title"))


class LogicalPage(unittest.TestCase):
    NATIVE = 'Intro line of the mail\n\n<figure data-kind="image" data-src="cid:a"></figure>\n\nClosing line here'

    def merge(self, ocr, evidence):
        token = core._EVIDENCE.set(evidence)
        try:
            return core.merge_page(self.NATIVE, ocr)
        finally:
            core._EVIDENCE.reset(token)

    def test_words_beside_a_picture_are_kept(self):
        ocr = ('Intro line of the mail\\n\\n<figure data-type="natural_image">\\n<picture_description>note'
               '</picture_description>\\n</figure>\\n\\nTo do\\n\\nClosing line here').replace("\\n", "\n")
        self.assertIn("To do", self.merge(ocr, False))

    def test_words_beside_a_picture_go_into_it(self):
        figure = '<figure data-type="natural_image">\n<picture_description>note</picture_description>\n</figure>\n\n'
        for shown in ("", figure):
            out = self.merge("Intro line of the mail\n\n" + shown + "Hana Kim\n\n- Dark mode\n- Sound\n\nClosing line here", False)
            self.assertEqual(out.count("Hana Kim"), 1)
            outside = core._FIG.sub("", out)
            self.assertNotIn("Hana", outside)
            self.assertNotIn("Dark mode", outside)
            self.assertLess(out.index("Hana Kim"), out.index("Dark mode"))
            self.assertIn("Intro line of the mail", outside)
            self.assertTrue(out.endswith("Closing line here"))

    def test_words_the_picture_has_already_are_not_repeated(self):
        native = self.NATIVE.replace("></figure>", ">\n<picture_text>Hana Kim</picture_text>\n</figure>")
        token = core._EVIDENCE.set(False)
        try:
            out = core.merge_page(native, "Intro line of the mail\n\nHana Kim\n\nClosing line here")
        finally:
            core._EVIDENCE.reset(token)
        self.assertEqual(out, native)

    def test_a_table_beside_a_picture_goes_into_it_as_a_table(self):
        table = "<table><tr><td>Mon</td><td>12</td></tr><tr><td>Tue</td><td>15</td></tr></table>"
        out = self.merge("Intro line of the mail\n\n" + table + "\n\nClosing line here", False)
        self.assertIn(table, core._FIG.search(out)[0])
        self.assertNotIn("<table", core._FIG.sub("", out))

    def test_words_anywhere_else_are_not_added_by_a_page_drawn_by_us(self):
        native = "Intro line of the mail\n\nClosing line here"
        ocr = "Intro line of the mail\n\nA sentence only the page has\n\nClosing line here"
        for evidence, shown in ((False, False), (True, True)):
            token = core._EVIDENCE.set(evidence)
            try:
                self.assertEqual("only the page has" in core.merge_page(native, ocr), shown)
            finally:
                core._EVIDENCE.reset(token)


class OneExport(unittest.TestCase):
    def test_the_page_views_pdf_is_reused_and_no_second_export_is_made(self):
        from unittest.mock import patch
        from atparser.mopd import render
        with patch.object(render, "export", side_effect=AssertionError("second export")):
            self.assertEqual([str(p) for p in drawn._sources("x.docx", "docx", "/tmp", "/tmp/a.pdf")], ["/tmp/a.pdf"])
            with self.assertRaises(AssertionError):
                drawn._sources("x.docx", "docx", "/tmp", None)


class Unlocated(unittest.TestCase):
    PAGE = ('Text\n\n<figure data-kind="image" data-src="a.png" data-type="logo">\n<picture_text>Brand</picture_text>\n</figure>'
            '\n\n<figure data-type="chart">\n<picture_text>Invented</picture_text>\n</figure>')

    def test_a_page_only_figure_without_a_free_raster_goes(self):
        from unittest.mock import patch
        sheets = [{"w": 600, "h": 800, "objs": [[3, 50, 50, 250, 150, 0, 0]]}]
        with patch.object(regions, "scan", return_value=sheets):
            out = pipeline._unlocated([self.PAGE], "x.pdf", [self.PAGE])[0]
        self.assertIn("Brand", out)
        self.assertNotIn("Invented", out)

    def test_a_free_raster_gives_room_for_one(self):
        from unittest.mock import patch
        sheets = [{"w": 600, "h": 800, "objs": [[3, 50, 50, 250, 150, 0, 0], [3, 50, 300, 250, 400, 0, 0]]}]
        with patch.object(regions, "scan", return_value=sheets):
            out = pipeline._unlocated([self.PAGE], "x.pdf", [self.PAGE])[0]
        self.assertIn("Invented", out)

    def test_no_print_no_change(self):
        self.assertEqual(pipeline._unlocated([self.PAGE], None, [self.PAGE]), [self.PAGE])


class ParserTable(unittest.TestCase):
    NATIVE = ["Intro", "<table><tr><td>Name</td><td>Qty</td></tr><tr><td>Apple</td><td>3</td></tr></table>"]

    def test_a_printed_table_with_the_parsers_cells_is_not_added(self):
        printed = "<table><tr><td>Name</td></tr><tr><td>Qty</td></tr><tr><td>Apple</td></tr><tr><td>3</td></tr></table>"
        self.assertTrue(core._parser_has(printed, self.NATIVE))

    def test_other_cells_or_loose_lines_do_not_count(self):
        other = "<table><tr><td>Pear</td><td>Plum</td></tr><tr><td>Fig</td><td>Lime</td></tr></table>"
        self.assertFalse(core._parser_has(other, self.NATIVE))
        self.assertFalse(core._parser_has(self.NATIVE[1], ["Name", "Qty", "Apple", "3"]))


class OpenSlot(unittest.TestCase):
    SLOT = '<figure data-kind="image" data-src="html:image/1">Figure 1</figure>'

    def test_the_drawing_fills_the_empty_reference_beside_it(self):
        pages = ["Intro line here\n\n" + self.SLOT + "\n\nAfter"]
        result, _ = drawn._place(pages, FIG, [], "Intro line here")
        self.assertEqual(result[0].count("<figure"), 1)
        self.assertIn('data-src="html:image/1"', result[0])
        self.assertIn("Apply", result[0])

    def test_a_filled_reference_is_not_filled_again(self):
        slot = '<figure data-kind="image" data-src="x"><picture_text>Done</picture_text></figure>'
        result, _ = drawn._place(["Intro line here\n\n" + slot], FIG, [], "Intro line here")
        self.assertEqual(result[0].count("<figure"), 2)


class ShortLabels(unittest.TestCase):
    def test_a_value_the_figure_writes_beside_its_name_moves_too(self):
        figure = '<figure data-type="bar_chart">\n<picture_text>Title here\n- Apple 21\n- Pear 34</picture_text>\n</figure>'
        pages = ["Intro line here\n\nTitle here\n\n21\n\nApple\n\n34\n\nPear\n\nAfter"]
        with mock.patch.object(drawn, "_KEEP_NATIVE", "0"):
            result, moved = drawn._place(pages, figure, ["Title here", "21", "Apple", "34", "Pear"], None)
        self.assertEqual(moved, 5)
        self.assertEqual(result[0], "Intro line here\n\n" + figure + "\n\nAfter")
