"""The full merge keeps what picture mode gives."""
import unittest
from unittest import mock

from atparser.mopd import core, drawn, evidence, furniture, office, pipeline

NOTICE = ("# Seat booking: notice\n\nStaff reply by text message on the following day and set aside every form that still needs a signature.\n\n"
          "## What to bring\n\n- your membership card\n- a pen\n\nLinden Sports Hall")
SEEN = ('<figure data-kind="image" data-src="a.png" data-type="infographic">\n<picture_text>Seat booking: notice\nStaff reply by text message on '
        'the following day and set aside every form that still needs a signature.\nWhat to bring\nyour membership card\na pen\nLinden Sports Hall</picture_text>\n</figure>')


class Reader:
    batch_size = 4

    def __init__(self, text):
        self.text = text

    def read(self, images):
        return [dict(raw=self.text, finish="stop", ntok=1, violations=[]) for _ in images]


def read_all(own, page):
    from PIL import Image

    class Resolver:
        fmt, duplicates = "docx", set()

        def __call__(self, tag, n):
            return b"x"
    with mock.patch.object(pipeline.render, "rgb", return_value=Image.new("RGB", (8, 8))):
        return pipeline._pictures([page], Resolver(), Reader(own), dict(readings=[], warnings=[]), every=True)[0]


class WrittenDocument(unittest.TestCase):
    def test_what_counts_as_a_written_document(self):
        yes = lambda text: core.written_document(core.blocks(text))
        self.assertTrue(yes(NOTICE))
        self.assertTrue(yes("# Rules\n\n## Do\n\n- come early\n\n## Do not\n\n- shout"))
        self.assertFalse(yes("# Spring fair\n\n- 12 May\n- Town hall\n\nFree entry"))
        self.assertFalse(yes("Sales 120\n\nCosts 80"))
        self.assertFalse(yes("# Title only\n\nShort line"))

    def test_the_transcription_keeps_its_headings_whatever_the_page_called_it(self):
        out = read_all(NOTICE, "Intro line\n\n" + SEEN + "\n\nAfter")
        for line in ("# Seat booking: notice", "## What to bring", "- your membership card"):
            self.assertIn(line, out.splitlines())
        self.assertNotIn("<picture_text>", out)

    def test_a_poster_stays_the_figure_the_page_saw(self):
        poster = "# Spring fair\n\n" + "\n\n".join(f"Stand {i} open" for i in range(12))
        seen = SEEN.replace(SEEN[SEEN.index("<picture_text>") + 14:SEEN.index("</picture_text>")], "Spring fair\n" + "\n".join(f"Stand {i} open" for i in range(12)))
        self.assertEqual(read_all(poster, seen), seen)

    def test_switch(self):
        with mock.patch.object(pipeline, "_DOC_PICTURE", "0"):
            self.assertIn("<picture_text>", read_all(NOTICE, SEEN))


FIG = ('<figure data-type="flow_chart">\n<picture_text>Annex 1. Schedule\nAnnex 2. Request</picture_text>\n'
       '<picture_description>From Annex 1 to Annex 2.</picture_description>\n</figure>')
INSIDE = ["Annex 1. Schedule", "Annex 2. Request"]


class NativeStays(unittest.TestCase):
    PAGE = "# T\n\n- Annex 1. Schedule\n- Annex 2. Request\n\nAnnex 1. Schedule\n\nAnnex 2. Request\n\nEnd"

    def test_a_diagram_adds_its_description_and_repeats_no_words(self):
        result, moved = drawn._place([self.PAGE], FIG, INSIDE, None)
        self.assertEqual(moved, 0)
        self.assertEqual(core._FIG.sub("", result[0]).replace("\n\n\n\n", "\n\n"), self.PAGE)
        self.assertIn("From Annex 1 to Annex 2.", result[0])
        self.assertNotIn("<picture_text>", result[0])

    def test_a_few_text_boxes_are_no_picture(self):
        self.assertIsNone(drawn._place([self.PAGE], FIG.replace("flow_chart", "infographic"), INSIDE, None))

    def test_words_the_parser_lacks_are_added(self):
        more = FIG.replace("flow_chart", "infographic").replace("Request<", "Request\nSeal of the office<")
        page = drawn._place([self.PAGE], more, INSIDE, None)[0][0]
        self.assertIn("<picture_text>Seal of the office</picture_text>", page)
        self.assertEqual(page.count("Annex 1. Schedule"), 2)

    def test_body_lines_joined_by_the_reading_are_known(self):
        fig = '<figure data-type="bar_chart"><picture_text>- Apple 21\n- Pear 34\nPlum 5</picture_text></figure>'
        out, printed = core.new_words(fig, ["Apple", "21", "Pear", "34", "Plum and more", "5"])
        self.assertTrue(printed)
        self.assertIn("<picture_text>Plum 5</picture_text>", out)

    def test_a_slide_read_as_one_picture_adds_nothing(self):
        native = ["# Thank you\n\n- Questions welcome\n- Room 301"]
        whole = '\n\n<figure data-type="infographic">\n<picture_text>Thank you\nQuestions welcome\nRoom 301</picture_text>\n<picture_description>A slide.</picture_description>\n</figure>'
        self.assertEqual(pipeline._only_new_words([native[0] + whole], native, True)[0].strip(), native[0])
        sourced = whole.replace("<figure ", '<figure data-kind="image" data-src="a.png" ')
        self.assertEqual(pipeline._only_new_words([native[0] + sourced], native, True), [native[0] + sourced])

    def test_the_guard_does_not_take_a_figure_for_the_body(self):
        native = "# T\n\nRoom 301\n\n12"
        page = "# T\n\n<figure><picture_text>Room 301\n12</picture_text></figure>"
        self.assertEqual(pipeline._never_less(page, native, native), native)
        with mock.patch.object(drawn, "_KEEP_NATIVE", "0"):
            self.assertEqual(pipeline._never_less(page, native, native), page)

    def test_the_data_table_of_a_chart_stays_in_the_body(self):
        table = "<table><tr><td></td><td>Sales</td></tr><tr><td>May</td><td>12</td></tr><tr><td>June</td><td>30</td></tr></table>"
        source = ['<figure data-kind="chart" data-src="c.xml"></figure>', table]
        reading = [f'<figure data-type="chart">\n<picture_text>Sales by month</picture_text>\n{table.replace("30", "80")}\n<picture_description>June leads.</picture_description>\n</figure>']
        office._chart_tables(source, reading)
        self.assertEqual(source[1], table)
        self.assertIn("Sales by month", source[0])
        self.assertIn("June leads.", source[0])
        self.assertNotIn("<table", source[0])

    def test_a_native_chart_is_one_object(self):
        table = "<table><tr><td></td><td>Sales</td></tr><tr><td>May</td><td>12</td></tr></table>"
        crop = '<figure data-type="bar_chart">\n<table><tr><td>2019</td><td>88</td></tr></table>\n<picture_description>One bar.</picture_description>\n</figure>'
        page = '# Sales\n\n<figure data-kind="chart" data-src="c.xml"></figure>\n\n' + table
        out = drawn._place([page], crop, ["May"], "# Sales")[0][0]
        self.assertEqual(out.count("<figure"), 1)
        self.assertIn("One bar.", out)
        self.assertNotIn("2019", out)
        self.assertIsNone(drawn._place([out], crop, ["May"], "# Sales"))


class TrueCopies(unittest.TestCase):
    def test_the_guard_counts_copies(self):
        twice = "Dates may change at any time.\n\nMiddle\n\nDates may change at any time."
        once = "Dates may change at any time.\n\nMiddle"
        self.assertEqual(pipeline._never_less(once, twice), twice)
        moved = once + '\n\n<figure><picture_text>Dates may change at any time.</picture_text></figure>'
        self.assertEqual(pipeline._never_less(moved, twice), moved)
        with mock.patch.object(pipeline, "_COPIES", "0"):
            self.assertEqual(pipeline._never_less(once, twice), once)


class ParserForms(unittest.TestCase):
    def test_a_heading_or_list_item_of_the_parser_that_became_text_gives_the_picture_only_page(self):
        native = "# Head line\n\n- first item\n- second item"
        for page in ("Head line\n\n- first item\n- second item", "# Head line\n\nfirst item\n\nsecond item"):
            self.assertEqual(pipeline._never_less(page, native, native), native)
            with mock.patch.object(pipeline, "_FORM", "0"):
                self.assertEqual(pipeline._never_less(page, native, native), page)
        more = native + "\n\nA line only the page has"
        self.assertEqual(pipeline._never_less(more, native, native), more)


def sheet(lines, objs=(), w=600, h=800):
    return {"w": w, "h": h, "objs": list(objs)}, [(t, 50, 80 + 20 * i, 50 + 6 * len(t), 92 + 20 * i) for i, t in enumerate(lines)]


class PrintedEvidence(unittest.TestCase):
    NATIVE = ["# Report\n\nThe committee met in May and will meet again soon, as the plan says.\n\nSecond paragraph of the text."]

    def refused(self, readings, pages, native=None):
        with mock.patch.object(evidence.regions, "scan", return_value=[p for p, _ in pages]), \
                mock.patch.object(evidence.regions, "lines", return_value=[t for _, t in pages]):
            return evidence.judge("x.pdf", readings, native or self.NATIVE)[0]

    PRINT = ["Report", "The committee met in May and will", "meet again soon, as the plan", "says.", "Second paragraph of the text."]

    def test_a_line_that_is_not_printed_is_refused_unless_a_picture_can_carry_it(self):
        reading = "# Report\n\nThe committee met in May and will\n\nMeeting on 3 August at 11:00\n\nSecond paragraph of the text."
        self.assertIn(core.norm("Meeting on 3 August at 11:00"), self.refused([reading], [sheet(self.PRINT)]))
        raster = [3, 50, 400, 300, 600, 0, 0]
        self.assertNotIn(core.norm("Meeting on 3 August at 11:00"), self.refused([reading], [sheet(self.PRINT, [raster])]))

    def test_a_cut_line_of_the_native_text_is_refused(self):
        gone = self.refused(["# Report\n\nin May and will\n\nsays.\n\nSecond paragraph of the text."], [sheet(self.PRINT)])
        self.assertIn(core.norm("in May and will"), gone)
        self.assertIn("says", gone)

    def test_printed_text_that_the_parser_lacks_is_not_refused(self):
        gone = self.refused(["# Report\n\nApproved copy\n\nSecond paragraph of the text."], [sheet([*self.PRINT, "Approved copy"])])
        self.assertNotIn(core.norm("Approved copy"), gone)

    def test_a_running_header_read_as_one_line_is_no_text(self):
        page, lines = sheet(self.PRINT)
        lines = [(t, a, b + 60, c, d + 60) for t, a, b, c, d in lines]
        head = [("7058", 50, 30, 80, 42), ("28.08.2024", 480, 30, 540, 42)]
        reading = "7058 28.08.2024\n\n# Report\n\nApproved copy\n\nSecond paragraph of the text."
        gone = self.refused([reading], [(page, [*head, *lines, ("Approved copy", 50, 300, 120, 312)])])
        self.assertIn("705828082024", gone)
        self.assertNotIn("approvedcopy", gone)

    def test_the_lettering_of_a_drawing_is_refused_as_body_text(self):
        def rect(l, t, r, b):
            return [2, l, t, r, b, 1, 5]
        boxes = [rect(40, 175, 240, 200), rect(260, 175, 460, 200), rect(240, 186, 260, 188)]
        page = sheet([*self.PRINT, "Visitors by month"], boxes)
        self.assertTrue(evidence.regions.page_regions(page[0]))
        gone = self.refused(["# Report\n\n## Visitors by month\n\nSecond paragraph of the text."], [page])
        self.assertIn(core.norm("Visitors by month"), gone)

    def test_a_misread_sheet_name_in_the_printed_header_is_the_sheet_name(self):
        native = ["# 결산\n\nBudget by quarter\n\n<table><tr><td>Rent</td><td>1200</td></tr></table>"]
        reading = "# 걸산\n\nBudget by quarter\n\n<table><tr><td>Rent</td><td>1200</td></tr></table>\n\n<page_number>Page 1</page_number>"
        for objs in ((), ([3, 50, 400, 300, 600, 0, 0],)):
            page = sheet(["결산", "Budget by quarter", "Rent", "1200", "Page 1"], objs)
            self.assertIn(core.norm("걸산"), self.refused([reading], [page], native))
        extra = reading.replace("# 걸산\n\n", "결산\n\n").replace("\n\n<table>", "\n\n인장\n\n<table>")
        self.assertNotIn(core.norm("인장"), self.refused([extra], [page], native))

    def test_a_page_without_a_text_layer_refuses_nothing(self):
        self.assertEqual(self.refused(["# Another title\n\nAll words of a scan."], [sheet([])]), frozenset())

    def test_words_that_only_a_picture_can_carry_never_become_body_text(self):
        reading = "# Report\n\nThe committee met in May and will meet again soon, as the plan says.\n\n## READ MORE\n\nSecond paragraph of the text."
        raster = [3, 50, 400, 300, 600, 0, 0]
        with mock.patch.object(evidence.regions, "scan", return_value=[sheet(self.PRINT, [raster])[0]]), \
                mock.patch.object(evidence.regions, "lines", return_value=[sheet(self.PRINT)[1]]), \
                mock.patch.object(core.printed, "read", return_value=core.printed.Print()), mock.patch.object(core, "_BODY_POLICY", "novel"):
            self.assertIn("readmore", evidence.judge("x.pdf", [reading], self.NATIVE)[1])
            out = pipeline.merge("docx", self.NATIVE, [reading], pdf="x.pdf")[0]
        self.assertNotIn("READ MORE", core._FIG.sub("", out))
        self.assertIn("<picture_text>READ MORE</picture_text>", out)

    def test_a_slide_full_of_screenshots_still_proves_what_is_text(self):
        reading = "# Report\n\n" + "\n\n".join(f"Menu entry number {i} of the shown program" for i in range(9))
        raster = [3, 50, 400, 300, 600, 0, 0]
        letters = [[2, 50 + 9 * i, 100, 57 + 9 * i, 110, 0, 20] for i in range(60)]
        for objs, words_of_a_picture in (((raster,), True), ((raster, *letters), False), ((), False)):
            page = sheet(["Report"], objs)
            with mock.patch.object(evidence.regions, "scan", return_value=[page[0]]), mock.patch.object(evidence.regions, "lines", return_value=[page[1]]):
                lettering = evidence.judge("x.pdf", [reading], ["# Report"])[1]
            self.assertEqual(core.norm("Menu entry number 3 of the shown program") in lettering, words_of_a_picture)

    def test_an_empty_slide_stays_empty_of_page_furniture(self):
        with mock.patch.object(core, "_BODY_POLICY", "novel"):
            self.assertEqual(pipeline.merge("pptx", ["", "# Second"], ["<page_number>1</page_number>", "# Second"]), ["", "# Second"])

    def test_a_refused_block_is_no_addition(self):
        token = core._REFUSED.set(frozenset({"says"}))
        try:
            self.assertTrue(core._is_refused("says."))
            self.assertFalse(core._is_refused("says who"))
        finally:
            core._REFUSED.reset(token)


class ChartUnits(unittest.TestCase):
    TABLE = "<table><tr><th>Month</th><th>Sales</th></tr><tr><td>May</td><td>12</td></tr></table>"
    READ = '<figure data-kind="chart" data-src="c.xml" data-type="chart">\n<picture_description>One bar.</picture_description>\n</figure>'

    def test_a_chart_with_a_description_and_its_data_stay_one_unit(self):
        from atparser import compactmd
        empty = '<figure data-kind="chart" data-src="c.xml"></figure>'
        other = self.TABLE.replace("Sales", "Staff")
        for figure in (empty, self.READ):
            out = compactmd.compact(f"# Sales\n\n{figure}\n\n{self.TABLE}\n\nNext\n\n{other}", False, True)
            self.assertEqual((figure in out, out.count("<table"), out.count("|---|---|")), (True, 1, 1), out)


class KnownPictures(unittest.TestCase):
    LOGO = '<figure data-type="logo">\n<picture_text>Linden Works</picture_text>\n</figure>'
    FLOW = '<figure data-type="flow_chart">\n<picture_text>Apply\nCheck</picture_text>\n</figure>'
    OWN = '<figure data-kind="image" data-src="a.png" data-type="logo">\n<picture_text>Linden Works</picture_text>\n</figure>'

    def test_a_picture_seen_again_gives_no_figure(self):
        page = f"Intro\n\n{self.OWN}\n\n{self.LOGO}\n\n<table><tr><td>A {self.LOGO}</td></tr></table>\n\nEnd"
        out, = pipeline._no_new_pictures([page])
        self.assertEqual(out.count("<figure"), 1)
        self.assertIn(self.OWN, out)
        self.assertIn("<td>A </td>", out)

    def test_the_figures_of_a_pictures_own_transcription_stay(self):
        page = f"{self.OWN}\n\n# Partners\n\n{self.LOGO}\n\n{self.LOGO.replace('Linden Works', 'Harrow Lane')}"
        out, = pipeline._no_new_pictures([page + "\n\n" + self.LOGO.replace("Linden Works", "Seen again")], [page])
        self.assertEqual(out.strip(), page)
        out, = pipeline._no_new_pictures([f"{self.OWN}\n\n{self.LOGO}"], [self.OWN])
        self.assertEqual(out.strip(), self.OWN)

    def test_only_a_diagram_of_shapes_is_a_new_figure(self):
        regions_ = [({"page": 1, "box": [0, 0, 9, 9], "inside": ["Annex 1"], "anchor": "Intro line", "spots": []}, None)]
        for fmt, figure, there in (("hwp", self.LOGO, False), ("hwp", self.FLOW, True), ("pdf", self.LOGO, True)):
            with mock.patch.object(drawn, "views", return_value=regions_):
                predict = lambda reader, batch, info, ended: ((item, figure) for item, _ in batch)
                page, = drawn.add("x", fmt, ["Intro line\n\nEnd"], None, {}, predict, lambda t: t)
            self.assertEqual("<figure" in page, there)


class NativeForm(unittest.TestCase):
    def merged(self, native, reading, printed=None):
        lines = {core.norm(v): v for v in printed or ()}
        with mock.patch.object(core, "_BODY_POLICY", "novel"), mock.patch.object(core.printed, "read", return_value=core.printed.Print(lines=lines)), \
                mock.patch.object(evidence, "judge", return_value=(frozenset(), frozenset())):
            return pipeline.merge("hwp", [native], [reading], pdf="x.pdf")[0]

    def test_a_box_that_opens_the_lines_of_a_group_is_their_bullet(self):
        native = "Intro of the plan\n\n- first native item\n- second native item\n\nEnd of the plan"
        page = ("Intro of the plan\n\n- <checkbox_selected>first native item</checkbox_selected>\n- <checkbox_selected>second native item</checkbox_selected>\n"
                "\n- <checkbox_selected>third item</checkbox_selected> with more words\n- <checkbox_selected>fourth</checkbox_selected> line of it\n\nEnd of the plan")
        out = self.merged(native, page)
        self.assertIn("- third item with more words\n- fourth line of it", out)
        self.assertNotIn("checkbox", out)

    def test_neighbours_that_are_plain_lines_with_a_printed_bullet(self):
        native = "\u25a1 First native line\n\n\u25a1 Second native line"
        page = "\u25a1 First native line\n\n<checkbox_unselected>Words the parser lacks</checkbox_unselected>\n\n\u25a1 Second native line"
        self.assertEqual(self.merged(native, page, ["\u25a1 Words the parser lacks"]), "\u25a1 First native line\n\n\u25a1 Words the parser lacks\n\n\u25a1 Second native line")

    def test_a_document_with_real_boxes_keeps_them(self):
        native = "\u2611 I agree to the use\n\nName and date"
        self.assertIn("<checkbox_unselected>", self.merged(native, "<checkbox_unselected>I accept messages</checkbox_unselected>\n\nName and date"))

    def test_a_heading_only_where_the_parser_has_such_headings(self):
        page = "## Aims here\n\nText one of it.\n\n## Budget part\n\n## Means used\n\nText two of it."
        self.assertIn("### Budget part", self.merged("### Aims here\n\nText one of it.\n\n### Means used\n\nText two of it.", page).splitlines())
        self.assertIn("Budget part", self.merged("Aims here\n\nText one of it.\n\nMeans used\n\nText two of it.", page).splitlines())


class StrictPrint(unittest.TestCase):
    def judge(self, printed_lines, reading, native, strict=True):
        page = sheet(printed_lines)
        with mock.patch.object(evidence.regions, "scan", return_value=[page[0]]), mock.patch.object(evidence.regions, "lines", return_value=[page[1]]):
            return evidence.judge("x.pdf", [reading], [native], strict)[0]

    NATIVE = "The committee met in May and approved the plan.\n\nThe budget was raised by a tenth.\n\nWork starts in autumn."

    def test_a_garbled_print_adds_nothing(self):
        garbled = ["The cmtiomee mte in Mya", "Work starts in autumn.", "The bgduet wsa raised"]
        self.assertIn("thebgduetwsaraised", self.judge(garbled, "The bgduet wsa raised\n\nWork starts in autumn.", self.NATIVE))
        good = [*self.NATIVE.split("\n\n"), "Approved copy"]
        self.assertNotIn("approvedcopy", self.judge(good, self.NATIVE + "\n\nApproved copy", self.NATIVE))

    def test_numbers_that_the_renderer_puts_before_headings_are_no_text(self):
        lines = ["1.", *self.NATIVE.split("\n\n"), "2.", "Not Supported Object", "Approved copy"]
        gone = self.judge(lines, "1.\n\n" + self.NATIVE + "\n\n2.\n\nNot Supported Object\n\nApproved copy", self.NATIVE)
        self.assertTrue({"1", "2", "notsupportedobject"} <= gone)
        self.assertNotIn("approvedcopy", gone)

    def test_an_empty_document_does_not_get_the_numbers_of_its_empty_paragraphs(self):
        with mock.patch.object(core, "_BODY_POLICY", "novel"), mock.patch.object(evidence, "judge", return_value=(frozenset({"1", "2"}), frozenset())), \
                mock.patch.object(core.printed, "read", return_value=core.printed.Print()):
            self.assertEqual(pipeline.merge("hwp", [""], ["1.\n\n2.\n\nWords of the page"], pdf="x.pdf"), ["Words of the page"])

    def test_an_empty_document_does_not_get_its_running_lines(self):
        seen = "<page_header>Harbour office</page_header>\n\n<page_number>1</page_number>"
        self.assertEqual(pipeline.merge("docx", [""], [seen]), [""])
        self.assertEqual(pipeline.merge("pdf", [""], [seen]), [seen])

    def test_a_line_across_the_seam_of_two_native_pages_and_a_letter_as_bullet(self):
        lines = ["The committee met in May and approved the plan.", "The budget was raised", "by a tenth. Work starts in autumn.", "\u3147 Main points"]
        page = sheet(lines)
        native = ["The committee met in May and approved the plan.\n\nThe budget was raised by a", "tenth. Work starts in autumn.\n\n- Main points"]
        with mock.patch.object(evidence.regions, "scan", return_value=[page[0]]), mock.patch.object(evidence.regions, "lines", return_value=[page[1]]):
            gone = evidence.judge("x.pdf", ["\n\n".join(lines)], native, True)[0]
        self.assertTrue({core.norm("by a tenth. Work starts in autumn."), core.norm("\u3147 Main points")} <= gone)

    def test_a_caption_that_the_document_has_as_a_line_is_not_added(self):
        table = "<table><tr><td>North</td><td>41</td></tr><tr><td>South</td><td>17</td></tr></table>"
        read = table.replace("<table>", "<table><caption>Calls by area</caption>")
        with mock.patch.object(core, "_BODY_POLICY", "novel"):
            self.assertNotIn("<caption", pipeline.merge("hwpx", ["Calls by area (all days)\n\n" + table], [read])[0])
            self.assertIn("<caption", pipeline.merge("hwpx", ["Another line\n\n" + table], [read])[0])

    def test_a_word_that_is_not_the_printed_one_at_its_place_is_not_added(self):
        self.assertIn(core.norm("\uc634\ud130"), self.judge(["7"], "\uc634\ud130", ""))

    def test_a_print_without_text_adds_nothing_but_a_pdf_page_does(self):
        self.assertIn("wordsofascan", self.judge([], "Words of a scan", self.NATIVE))
        self.assertEqual(self.judge([], "Words of a scan", self.NATIVE, strict=False), frozenset())

    def test_a_table_must_be_printed_as_it_was_read(self):
        lines = [*self.NATIVE.split("\n\n"), "North 41", "South 17"]
        table = lambda *c: self.NATIVE + "\n\n<table>" + "".join(f"<tr><td>{v}</td></tr>" for v in c) + "</table>"
        self.assertIn("north41suoht17", self.judge(lines, table("North 41", "Suoht 17"), self.NATIVE))
        self.assertNotIn("north41south17", self.judge(lines, table("North 41", "South 17"), self.NATIVE))


class RunningLines(unittest.TestCase):
    def judge(self, pages, readings, native, **more):
        with mock.patch.object(evidence.regions, "scan", return_value=[p for p, _ in pages]), mock.patch.object(evidence.regions, "lines", return_value=[t for _, t in pages]):
            return evidence.judge("x.pdf", readings, native, True, **more)[0]

    BODY = ["The committee met in May.", "Work starts in autumn.", "The budget was raised.", "The hall is closed."]

    def page(self, n, *extra):
        page, lines = sheet(self.BODY[2 * n:2 * n + 2])
        return page, [(t, a, b + 200, c, d + 200) for t, a, b, c, d in lines] + [(t, x, y, x + 6 * len(t), y + 12) for t, x, y in extra]

    def test_a_line_at_the_same_place_on_two_pages(self):
        pages = [self.page(0, ("Harrow Lane Library", 50, 140), ("Version 1.0 page 3", 400, 160), ("Approved copy", 60, 400)),
                 self.page(1, ("Harrow Lane Library", 52, 146), ("Version 1.0 page 4", 400, 160), ("Approved copy", 300, 600))]
        readings = [f"## Harrow Lane Library\n\n{a}\n\n{b}\n\nApproved copy\n\n<table><tr><td>Version 1.0 page {n}</td><td>Harrow Lane Library</td></tr></table>"
                    for n, a, b in ((3, *self.BODY[:2]), (4, *self.BODY[2:]))]
        gone = self.judge(pages, readings, ["\n\n".join(self.BODY)])
        self.assertIn(core.norm("Harrow Lane Library"), gone)
        self.assertIn(core.norm("Version 1.0 page 3 Harrow Lane Library"), gone)
        self.assertNotIn(core.norm("Approved copy"), gone)

    def test_the_file_names_the_text_of_its_masters(self):
        import io
        import zipfile
        raw = io.BytesIO()
        with zipfile.ZipFile(raw, "w") as z:
            z.writestr("ppt/slideMasters/slideMaster1.xml", "<p><a:p><a:r><a:t>Harrow &amp; Lane</a:t></a:r></a:p><a:p><a:r><a:t>Slide 3</a:t></a:r></a:p></p>")
            z.writestr("ppt/slides/slide1.xml", "<p><a:p><a:r><a:t>Content</a:t></a:r></a:p></p>")
        shapes = furniture.in_file(raw, "pptx")
        self.assertEqual(shapes, frozenset({"harrowlane", "slide0"}))
        pages = [self.page(0, ("Harrow & Lane", 50, 140), ("Slide 9", 50, 400))]
        gone = self.judge(pages, ["Harrow & Lane\n\n" + "\n\n".join(self.BODY[:2]) + "\n\nSlide 9"], ["\n\n".join(self.BODY[:2])], furniture=shapes)
        self.assertTrue({"harrowlane", "slide9"} <= gone)
        self.assertEqual(furniture.in_file("missing.pptx", "pptx"), frozenset())

    def test_a_row_must_stand_in_one_printed_row(self):
        page, _ = sheet([])
        body = [(t, 50, 300 + 20 * i, 250, 312 + 20 * i) for i, t in enumerate(self.BODY)]
        cells = [("North", 50, 100, 90, 112), ("41 calls", 200, 100, 260, 112), ("South", 50, 130, 90, 142), ("17 calls", 200, 130, 260, 142)]
        table = lambda *rows: "\n\n".join(self.BODY) + "\n\n<table>" + "".join("<tr>" + "".join(f"<td>{c}</td>" for c in r) + "</tr>" for r in rows) + "</table>"
        good, merged = table(("North", "41 calls"), ("South", "17 calls")), table(("North", "17 calls"), ("South", "41 calls"))
        for reading, refused in ((good, False), (merged, True)):
            gone = self.judge([(page, body + cells)], [reading], ["\n\n".join(self.BODY)])
            self.assertEqual(core.norm(core.blocks(reading)[-1]) in gone, refused)

    def test_a_table_with_a_picture_and_the_rest_of_a_cut_line_are_judged_too(self):
        page, _ = sheet([])
        body = [(t, 50, 300 + 20 * i, 250, 312 + 20 * i) for i, t in enumerate(self.BODY)]
        table = "<table><tr><td>Invented 96.2</td><td><figure><picture_text>Bars</picture_text></figure></td></tr><tr><td>Made up 17</td><td>Never printed</td></tr></table>"
        native = "\n\n".join(self.BODY)
        with mock.patch.object(evidence.regions, "scan", return_value=[page]), mock.patch.object(evidence.regions, "lines", return_value=[body]), \
                mock.patch.object(core.printed, "read", return_value=core.printed.Print()), mock.patch.object(core, "_BODY_POLICY", "novel"):
            out = pipeline.merge("odt", [native], [native + "\n\n" + table + "\n\nWork starts in autumn. DataCenter of the hall"], pdf="x.pdf")[0]
        self.assertNotIn("Invented", out)
        raster = dict(page, objs=[[3, 50, 500, 300, 700, 0, 0]])
        with mock.patch.object(evidence.regions, "scan", return_value=[raster]), mock.patch.object(evidence.regions, "lines", return_value=[body]), \
                mock.patch.object(core.printed, "read", return_value=core.printed.Print()), mock.patch.object(core, "_BODY_POLICY", "novel"):
            self.assertNotIn("Invented", core._FIG.sub("", pipeline.merge("odt", [native], [native + "\n\n" + table], pdf="x.pdf")[0]))
        self.assertNotIn("DataCenter", out)
        self.assertEqual(core._FIG.sub("", out).split(), native.split())

    def test_a_document_that_is_one_picture_is_read_alike_in_both_modes(self):
        asked = []
        with mock.patch.object(pipeline, "_predict", side_effect=lambda reader, items, info, native=None: asked.append(native is not None) or iter([({"page": 1}, "Text")])):
            for mode in ("image", "page_hybrid"):
                pipeline._read_pages("x.png", "png", [""], mock.Mock(duplicates=set()), None, dict(mode=mode, readings=[], warnings=[]), None)
        self.assertEqual(asked, [True, True])


class PrintedContents(unittest.TestCase):
    def merged(self, native, reading, fmt="odt"):
        with mock.patch.object(core, "_BODY_POLICY", "novel"):
            return pipeline.merge(fmt, native, reading)

    def test_entries_with_leader_dots_are_native_lines(self):
        native = ["# Report\n\nAims\n\nMeans used\n\n# Aims\n\nText one of it."]
        for fmt in ("odt", "hwpx", "rtf"):
            self.assertEqual(self.merged(native, ["# Report\n\nAims ........ 2\n\n2. Means used ...... 13\n\n# Aims\n\nText one of it."], fmt), native)

    def test_without_dots_only_a_heading_text_counts(self):
        with mock.patch.object(core, "_BODY_POLICY", "novel"):
            self.assertTrue(core._contents_lines("Aims 2", ["# Aims"]))
            self.assertFalse(core._contents_lines("Members 12", ["# Aims", "Members"]))

    def test_a_page_without_headings_gets_none_when_the_document_has_its_own(self):
        out = self.merged(["# Report\n\nFirst words here.", "Text one of it.\n\nText two of it."],
                          ["# Report\n\nFirst words here.", "## Seal of the office\n\nText one of it.\n\nText two of it."])
        self.assertIn("Seal of the office", out[1])
        self.assertNotIn("## Seal", out[1])


class KnownWords(unittest.TestCase):
    NATIVE = "# Plan\n\nEach team hands in a detailed plan by the end of January.\n\nStock is counted twice a year in both halls."

    def merged(self, native, reading, known=None):
        with mock.patch.object(core, "_BODY_POLICY", "novel"):
            return pipeline.merge("docx", [native], [reading], known=known)[0]

    def test_paragraphs_in_a_layout_table_are_not_added_again(self):
        table = "<table><tr><td>Each team hands in a detailed plan by the end of January.</td><td>Stock is counted twice a year in both halls.</td></tr></table>"
        self.assertEqual(self.merged(self.NATIVE, "# Plan\n\n" + table), self.NATIVE)

    def test_native_and_picture_words_mixed_in_one_table_are_known(self):
        fig = '<figure data-kind="image" data-src="a.png" data-type="bar_chart"><picture_text>Lowest 96.2%\nHighest 95.7%</picture_text></figure>'
        table = "<table><tr><td>Each team hands in a detailed plan by the end of January.</td></tr><tr><td>Lowest 96.2%, Highest 95.7%</td></tr></table>"
        native = self.NATIVE + '\n\n<figure data-kind="image" data-src="a.png"></figure>'
        seen = lambda t: "# Plan\n\n" + t + "\n\n" + fig.replace(' data-kind="image" data-src="a.png"', "")
        known = [self.NATIVE + "\n\n" + fig]
        self.assertNotIn("<table", self.merged(native, seen(table), known))
        self.assertIn("<table", self.merged(native, seen(table.replace("Lowest 96.2%, Highest 95.7%", "Budget of the second hall is 4,300")), known))

    def test_the_cells_of_a_native_table_with_a_picture_are_known(self):
        native = self.NATIVE + '\n\n<table><tr><td>Accuracy of the daily log</td><td><figure data-kind="image" data-src="a.png"></figure></td></tr></table>'
        known = [native.replace("</figure>", "<picture_text>Lowest 96.2%</picture_text></figure>")]
        page = "# Plan\n\nIntro of another kind\n\n<table><tr><td>Accuracy of the daily log</td></tr><tr><td>Lowest 96.2%</td></tr></table>"
        self.assertEqual(self.merged(native, page, known).count("Accuracy of the daily log"), 1)

    def test_lettering_beside_a_figure_and_then_a_table_on_one_page(self):
        native = "Intro of the page\n\n" + '<figure data-kind="image" data-src="a.png"><picture_text>Stand</picture_text></figure>' + "\n\nEnd of the page"
        page = "Intro of the page\n\nNew lettering here\n\n<figure><picture_text>Stand</picture_text></figure>\n\n<table><tr><td>North 41</td><td>South 17</td></tr></table>\n\nEnd of the page"
        out = self.merged(native, page)
        self.assertIn("New lettering here", out)
        self.assertIn("North 41", out)

    def test_native_lines_that_the_page_shows_as_a_grid_stay_lines(self):
        native = "# T\n\nName\n\nCount\n\nApples\n\n12\n\nEnd of the list."
        table = "<table><tr><td>Name</td><td>Count</td></tr><tr><td>Apples</td><td>12</td></tr></table>"
        self.assertEqual(self.merged(native, f"# T\n\n{table}\n\nEnd of the list."), native)
        with mock.patch.object(core, "_BODY_POLICY", "novel"):
            self.assertEqual(pipeline.merge("pdf", [native], [f"# T\n\n{table}\n\nEnd of the list."])[0], f"# T\n\n{table}\n\nEnd of the list.")
        with mock.patch.object(core, "_KEEP_LINES", "0"), mock.patch.object(core, "_NEW_CELLS", "0"):
            self.assertEqual(self.merged(native, f"# T\n\n{table}\n\nEnd of the list."), f"# T\n\n{table}\n\nEnd of the list.")

    def test_a_box_needs_a_printed_box(self):
        native, box = "Intro\n\n<Written by: J. Lind>", "Intro\n\n<checkbox_unselected>Written by: J. Lind</checkbox_unselected>"
        self.assertEqual(self.merged(native, box), native)
        token = core._DOCUMENT.set((*core._DOCUMENT.get()[:4], core.printed.Print(lines={"writtenbyjlind": "\u2610 Written by: J. Lind"})))
        try:
            self.assertTrue(core._box_printed("writtenbyjlind"))
        finally:
            core._DOCUMENT.reset(token)

    def test_text_in_angle_brackets_is_text(self):
        self.assertEqual(core.norm("<Written by: J. Lind>"), "writtenbyjlind")
        self.assertEqual(core.norm("<Table 1. Sales>"), "table1sales")
        for tag in ('<td colspan="2">', "<table border=1>", "</figure>", "<br/>", '<figure data-kind="image" data-src="a b.png">', "<checkbox_unselected>"):
            self.assertEqual(core.norm(tag + "x"), "x")
        self.assertEqual(self.merged("Intro\n\n<Notes for editors>", "Intro\n\nNotes for editors"), "Intro\n\n<Notes for editors>")

    def test_a_caption_beside_a_photo_is_no_print_of_the_photo(self):
        own = '<figure data-type="natural_image"><picture_description>A portrait.</picture_description></figure>'
        seen = '<figure data-kind="image" data-src="a.png" data-type="natural_image">\n<picture_text>J. Lind, first author</picture_text>\n</figure>'
        out = read_all(own, "J. Lind, first author\n\n" + seen)
        self.assertNotIn("<picture_text>", out)
        self.assertIn("A portrait.", out)


class PageLevels(unittest.TestCase):
    def test_a_page_in_the_middle_starts_below_the_title(self):
        native = ["# Title\n\n## First\n\nWords", "", "## Third\n\nWords"]
        pages = [native[0], "# Second\n\nWords\n\n## Detail\n\nWords", native[2]]
        self.assertEqual(pipeline._fit_levels(pages, native)[1], "## Second\n\nWords\n\n### Detail\n\nWords")

    def test_a_scanned_page_has_the_levels_of_its_picture_reading(self):
        scan = '<figure data-ocr="needed"></figure>'
        native, picture = ["# Title\n\nWords", scan], ["# Title\n\nWords", "## Second\n\nWords\n\n## Third\n\nMore"]
        page = ["# Title\n\nWords", "# Second\n\nWords\n\n## Third\n\nMore\n\n### Own"]
        self.assertEqual(pipeline._same_levels(page, native, picture)[1], "## Second\n\nWords\n\n## Third\n\nMore\n\n### Own")
        self.assertEqual(pipeline._same_levels(["### Title\n\nWords", ""], ["### Title\n\nWords", ""], picture), ["### Title\n\nWords", ""])

    def test_the_first_heading_of_the_first_page_is_the_title(self):
        native = ["", "## Second\n\nWords"]
        pages = ["## Title\n\n### First\n\nWords", native[1]]
        self.assertEqual(pipeline._fit_levels(pages, native)[0], "# Title\n\n## First\n\nWords")

    def test_nothing_changes_without_a_native_title_or_for_a_scanned_document(self):
        for native, pages in ((["# One\n\nWords", "", "# Three\n\nWords"], ["# One\n\nWords", "# Two\n\nWords", "# Three\n\nWords"]),
                              (["", ""], ["## A\n\nWords", "# B\n\nWords"])):
            self.assertEqual(pipeline._fit_levels(pages, native), pages)


class WorkbookGrid(unittest.TestCase):
    def test_a_printed_table_without_a_new_cell_adds_nothing(self):
        native = "# Sheet1\n\nColumn 1\n\nColumn 2\n\nColumn 3"
        table = "<table><tr><td>Column 1</td><td>Column 2</td><td>Column 3</td></tr><tr><td></td><td></td><td></td></tr></table>"
        self.assertEqual(office._sheet(native, [table]), native)
        self.assertIn("Column 9", office._sheet(native, [table.replace("<td></td><td></td><td></td>", "<td>Column 7</td><td>Column 8</td><td>Column 9</td>")]))

    def test_the_page_reading_makes_no_headings(self):
        out = office._sheet("# Sheet1\n\nTotal of all units", ["## Seal of the office\n\nTotal of all units"])
        self.assertIn("Seal of the office", out)
        self.assertNotIn("## Seal", out)
        with mock.patch.object(office, "_SHEET_GRID", "0"):
            self.assertIn("## Seal", office._sheet("# Sheet1\n\nTotal of all units", ["## Seal of the office\n\nTotal of all units"]))


if __name__ == "__main__":
    unittest.main()
