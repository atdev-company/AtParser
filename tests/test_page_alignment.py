"""Page alignment."""
import re
import unittest

from atparser.mopd.pipeline import merge


def grid(*cells):
    return "<table><tr>" + "".join("<td>" + cell + "</td>" for cell in cells) + "</tr></table>"


def slot(ref, alt=""):
    return f'<figure data-kind="image" data-src="{ref}">{alt}</figure>'


def read(value):
    return f'<figure data-type="stamp"><picture_text>{value}</picture_text></figure>'


def bound(md, ref):
    match = re.search(r'<figure [^>]*data-src="' + ref + r'"[^>]*>(.*?)</figure>', md, re.S)
    return match[1] if match else ""


class TableRecovery(unittest.TestCase):
    def test_disjoint_table_in_picture_is_not_discarded_by_equal_count(self):
        native = grid("Station", "Altitude", "120") + "\n\n" + slot("map")
        reading = grid("Species", "Families", "Carnivora")
        for fmt in ("docx", "pdf", "odt", "pptx", "hwp", "md"):
            with self.subTest(fmt=fmt):
                page, = merge(fmt, [native], [reading])
                self.assertIn(reading, bound(page, "map"))
                self.assertIn(grid("Station", "Altitude", "120"), page)

    def test_do_not_swallow_unrelated_scan_just_because_it_is_a_table(self):
        native = grid("Title", "Author", "Price")
        other = grid("North", "Stock", "Quantity")
        page, = merge("pdf", [native], [other])
        self.assertIn(other, page)
        self.assertIn(native, page)

    def test_table_matching_reserves_strong_matches_before_caption_transfer(self):
        native = grid("Project", "Balance", "42") + "\n\n" + grid("Project", "Milestone", "phase two")
        caption = "<caption>Overview</caption>"
        reading = grid("Project", "Milestone", "phase two").replace("<table>", "<table>" + caption)
        page, = merge("docx", [native], [grid("Project", "Milestone") + "\n\n" + reading])
        self.assertEqual(page.count(caption), 1)
        self.assertIn(grid("Project", "Balance", "42"), page)
        self.assertIn(reading, page)

    def test_printed_table_has_nested_artwork_but_native_grid_is_authoritative(self):
        native = grid("Turbine", "007", slot("seal"), "Maintenance")
        scan = grid("Turbine", "097", read("Inspector"), "Maintenance")
        for fmt in ("hwp", "docx", "pptx", "html", "xlsx", "ods"):
            with self.subTest(fmt=fmt):
                page, = merge(fmt, [native], [scan])
                self.assertIn("Inspector", bound(page, "seal"))
                self.assertEqual(page.count("Inspector"), 1)
                self.assertEqual(page.count("<table"), 1)
                self.assertIn("<td>007</td>", page)
                self.assertNotIn("097", page)

    def test_ambiguous_grid_figure_never_loses_its_printed_text(self):
        native = grid("Team", slot("north"), slot("south"), "Review")
        scan = grid("Team", read("Pending"), "Review")
        page, = merge("hwpx", [native], [scan])
        self.assertEqual(page.count("Pending"), 1)
        self.assertNotIn("Pending", bound(page, "north") + bound(page, "south"))

    def test_keep_native_spans_and_values_when_printed_table_is_shorter(self):
        native = grid("District", "Office", "0081").replace("<td>", '<td colspan="2">', 1)
        page, = merge("pdf", [native], [grid("Office", "81")])
        self.assertEqual(page, native)


class Grounding(unittest.TestCase):
    def test_missing_picture_does_not_shift_later_section(self):
        src = "# Arrivals\n\n" + slot("a") + "\n\n# Transfers\n\n" + slot("b")
        for fmt in ("pdf", "docx", "epub", "pptx", "msg"):
            with self.subTest(fmt=fmt):
                page, = merge(fmt, [src], ["Arrivals\n\nTransfers\n\n" + read("Downtown")])
                self.assertNotIn("Downtown", bound(page, "a"))
                self.assertIn("Downtown", bound(page, "b"))

    def test_local_plain_reading_is_not_blocked_by_other_figures_on_page(self):
        src = "# 첫날\n\n" + slot("x") + "\n\n# 다음날\n\n" + slot("y")
        page, = merge("hwp", [src], ["첫날\n\n" + read("Bus") + "\n\n다음날\n\n급행 열차"])
        self.assertIn("급행 열차", bound(page, "y"))
        self.assertIn("Bus", bound(page, "x"))

    def test_mismatch_without_evidence_is_retained_but_not_attributed(self):
        page, = merge("odp", [slot("a") + "\n\n" + slot("b")], [read("Venus")])
        self.assertEqual(page.count("Venus"), 1)
        self.assertNotIn("Venus", bound(page, "a") + bound(page, "b"))

    def test_unique_label_can_identify_one_of_many_pictures(self):
        src = slot("a", "Exterior") + "\n\n" + slot("b", "Harbor terminal")
        page, = merge("pdf", [src], [read("Harbor terminal\nLine 7")])
        self.assertIn("Line 7", bound(page, "b"))

    def test_multiple_inline_pictures_in_one_block_keep_each_reference(self):
        src = slot("x") + " " + slot("y")
        page, = merge("docx", [src], [read("Blue") + "\n\n" + read("Green")])
        self.assertIn("Green", bound(page, "y"))
        self.assertIn("Blue", bound(page, "x"))

    def test_do_not_replace_a_second_image_with_duplicate_words_on_remerge(self):
        src = slot("a") + "\n\n" + slot("b")
        scan = read("Blue") + "\n\n" + read("Green")
        first = merge("pdf", [src], [scan])
        self.assertEqual(merge("pdf", first, [scan]), first)

    def test_a_code_example_is_not_a_slot(self):
        literal = "~~~html\n" + slot("dummy") + "\n~~~"
        src = literal + "\n\n" + slot("real")
        page, = merge("html", [src], [read("Visible")])
        self.assertIn(literal, page)
        self.assertIn("Visible", bound(page, "real"))


class ReadingOrder(unittest.TestCase):
    def test_printed_title_is_also_an_anchor(self):
        src = "# Departure\n\n" + slot("one") + "\n\n# Destination\n\n" + slot("two")
        for fmt in ("ppt", "ods"):
            with self.subTest(fmt=fmt):
                page, = merge(fmt, [src], ["Departure\n\nDestination\n\n" + read("Island")])
                self.assertIn("Island", bound(page, "two"))

    def test_wrapped_ocr_block_keeps_a_novel_line_between_native_anchors(self):
        src = "# Meter readings\n\nWest wing\n\n" + slot("plot") + "\n\nContact"
        scan = "Meter readings\n\nWest wing\nGeneration 519 kWh\nContact"
        for fmt in ("pptx", "hwpx", "html", "pdf", "odp"):
            with self.subTest(fmt=fmt):
                page, = merge(fmt, [src], [scan])
                self.assertIn("Generation 519 kWh", bound(page, "plot"))
                self.assertEqual(page.count("West wing"), 1)
                self.assertEqual(page.count("Contact"), 1)

    def test_repeated_long_paragraph_does_not_eat_a_short_new_part(self):
        a = "Sustainable urban transport in the coming decade"
        page, = merge("pdf", [a], [a + "\nB43"])
        self.assertIn("B43", page)
        self.assertEqual(page.count(a), 1)

    def test_fuzzy_alignment_does_not_erase_an_additional_field(self):
        a = "Please check the data on the reverse side before you proceed"
        page, = merge("doc", [a], [a + " Tag 843"])
        self.assertIn("Tag 843", page)
        self.assertEqual(page.count(a), 1)

    def test_do_not_infer_printed_words_from_an_equation_or_code(self):
        src = "Section title\n\n" + slot("box")
        for item in ("~~~txt\nSection title\nABC\n~~~", "$$\nSection title\nabc\n$$"):
            page, = merge("odt", [src], ["Section title\n\n" + item])
            self.assertIn(item, page)
            self.assertNotIn("abc", bound(page, "box").lower())


class PageRouting(unittest.TestCase):
    def test_equal_number_of_slides_can_hide_one_and_add_another(self):
        source = ["# Cover", "# Not printed", "# Notes\n\n" + slot("n"), "# End"]
        scan = ["Cover", "Notes\n\n" + read("Early"), "Appendix", "End"]
        output = merge("pptx", source, scan)
        self.assertEqual(len(output), 5)
        self.assertEqual(output[1], source[1])
        self.assertIn("Early", bound(output[2], "n"))
        self.assertEqual(output[3:], ["Appendix", "# End"])

    def test_repeated_slide_title_uses_unique_visible_body(self):
        src = ["# Progress\n\nPhase " + a + "\n\n" + slot(a) for a in ("Start", "Middle", "Finish")]
        scan = ["Progress\n\nPhase Middle\n\n" + read("Move"), "Progress\n\nPhase Finish"]
        for fmt in ("ppt", "pptx", "odp"):
            with self.subTest(fmt=fmt):
                out = merge(fmt, src, scan)
                self.assertEqual(out[0], src[0])
                self.assertIn("Move", bound(out[1], "Middle"))
                self.assertEqual(out[2], src[2])

    def test_ordinary_new_page_header_does_not_route_by_itself(self):
        src = ["# Account\n\n" + slot("left"), "# History\n\n" + slot("right")]
        out = merge("docx", src, ["", "<page_header>Account</page_header>\n\n" + read("Line")])
        self.assertIn("Line", bound(out[1], "right"))

    def test_joined_title_and_new_information_can_route_to_later_page(self):
        src = ["# Summary", "# Regional offices\n\n" + slot("offices"), "# Sources"]
        scan = ["Regional offices Directories\n\n" + read("Atlas")]
        for fmt in ("doc", "odt", "rtf", "hwp", "hwpx"):
            with self.subTest(fmt=fmt):
                out = merge(fmt, src, scan)
                self.assertEqual(out[0], "# Summary")
                self.assertIn("Atlas", bound(out[1], "offices"))
                self.assertIn("Directories", out[1])

    def test_routing_of_several_physical_sections_to_one_native_section_is_additive(self):
        src = ["# Introduction", "", "# Precautions\n\n" + slot("image")]
        scan = ["Precautions\n\nFirst line", "Second line", read("Extra detail")]
        out = merge("odt", src, scan)
        for phrase in ("First line", "Second line", "Extra detail"):
            self.assertEqual("\n".join(out).count(phrase), 1)

    def test_distinct_reflowed_long_lines_use_unique_text_evidence(self):
        src = ["# Overview", "# Registration\n\nA letter for the admission committee\n\n" + slot("badge")]
        scan = ["for the admission committee\n\n" + read("Annual pass")]
        out = merge("hwp", src, scan)
        self.assertIn("Annual pass", bound(out[1], "badge"))
        self.assertEqual(out[1].count("admission committee"), 1)


class WholePageRetry(unittest.TestCase):
    def recover(self, native, initial, alternate):
        from PIL import Image
        from unittest.mock import patch
        from atparser.mopd.pipeline import _pages
        from atparser.mopd import MOPD
        from fakes import FakeResolver

        sizes = []
        class Reader(MOPD):
            batch_size = 4
            def __init__(self):
                pass
            def read(self, images):
                sizes.append([im.size for im in images])
                return (initial, alternate)[len(sizes) - 1]

        frames = [Image.new("RGB", (1200, 900), "white") for _ in initial]
        info = {"readings": [], "warnings": [], "mode": "page_hybrid"}
        with patch("atparser.mopd.render.pages", return_value=iter(frames)):
            pages = _pages(None, "pdf", native, FakeResolver("pdf"), Reader(), info)
        return pages, info["readings"], sizes

    def reading(self, text, finish="stop", violations=()):
        return dict(raw=text, finish=finish, violations=list(violations), ntok=len(text))

    def test_retry_only_failed_whole_page_and_keep_other_slots_in_order(self):
        native = ["Front", "Photo\n\n" + slot("a"), "Back"]
        good = self.reading("Photo\n\n" + read("Ash"))
        output, history, sizes = self.recover(native, [
            self.reading("Front"), self.reading("partial", "length"), self.reading("Back")], [good])
        self.assertIn("Ash", bound(output[1], "a"))
        self.assertEqual(output[::2], ["Front", "Back"])
        self.assertEqual([r["page"] for r in history], [1, 2, 3])
        self.assertTrue(all(r["accepted"] for r in history))
        self.assertEqual(len(sizes[1]), 1)
        w, h = sizes[1][0]
        self.assertLess(w, 1200)
        self.assertEqual(3*w, 4*h)

    def test_a_failed_retry_does_not_leak_partial_or_unsafe_content(self):
        native = ["Preserve every field"]
        output, history, sizes = self.recover(native, [self.reading("cut", "length")], [self.reading("part", "length")])
        self.assertEqual(output, native)
        self.assertFalse(history[0]["accepted"])
        self.assertEqual(len(sizes), 2)
        output, history, sizes = self.recover(native, [self.reading("cut", "length")],
                                             [self.reading("<script>alert(1)</script>")])
        self.assertEqual(output, [native[0] + "\n\n&lt;script&gt;alert(1)&lt;/script&gt;"])
        self.assertEqual(len(sizes), 2)

    def test_second_view_may_supply_missing_figure_without_rewriting_printed_prose(self):
        native = ["# Field guide\n\n" + slot("a") + "\n\nClosing remarks"]
        primary = self.reading("Field guide\n\nClosing remarks")
        retry = self.reading("Field guide\n\n" + read("Beech") + "\n\nClosing remarks")
        pages, history, sizes = self.recover(native, [primary], [retry])
        self.assertIn("Beech", bound(pages[0], "a"))
        self.assertIn("# Field guide", pages[0])
        self.assertEqual(pages[0].count("Closing remarks"), 1)
        self.assertGreater(sizes[1][0][0], 1200)

    def test_unconfirmed_alternate_does_not_erase_the_primary(self):
        native = ["# Field guide\n\n" + slot("a")]
        primary = self.reading("Unique OCR line\n\nField guide")
        retry = self.reading("Different page\n\n" + read("Fiction"))
        pages, history, sizes = self.recover(native, [primary], [retry])
        self.assertIn("Unique OCR line", pages[0])
        self.assertNotIn("Fiction", pages[0])

    def test_visible_figure_needs_no_extra_call(self):
        native = [slot("a")]
        pages, history, sizes = self.recover(native, [self.reading(read("Birch"))], [])
        self.assertIn("Birch", bound(pages[0], "a"))
        self.assertEqual(len(sizes), 1)


class Integrity(unittest.TestCase):
    def test_reordered_sections_do_not_attach_by_global_ordinal(self):
        source = "# Mines\n\n" + slot("m") + "\n\n# Forest\n\n" + slot("f")
        scan = "# Forest\n\n" + read("Cedar") + "\n\n# Mines\n\n" + read("Quartz")
        page, = merge("pptx", [source], [scan])
        self.assertIn("Cedar", bound(page, "f"))
        self.assertIn("Quartz", bound(page, "m"))

    def test_crossed_prose_does_not_arbitrarily_fill_unrelated_slot(self):
        source = "First section\n\n" + slot("x") + "\n\nSecond section"
        page, = merge("odp", [source], ["Second section\n\nFirst section\n\nOther words"])
        self.assertNotIn("Other words", bound(page, "x"))
        self.assertEqual(page.count("Other words"), 1)

    def test_inline_art_inside_table_cell_can_be_read_as_plain_text(self):
        native = grid("Site", slot("diagram"), "Ref")
        page, = merge("hwp", [native], [grid("Site", "Pier eight", "Ref")])
        self.assertIn("Pier eight", bound(page, "diagram"))

    def test_different_row_order_requires_cell_evidence(self):
        src = grid("Morning", slot("am")).replace("</table>", "") + grid("Evening", slot("pm"))[7:]
        scan = grid("Evening", read("Dark")).replace("</table>", "") + grid("Morning", read("Sun"))[7:]
        page, = merge("docx", [src], [scan])
        self.assertIn("Sun", bound(page, "am"))
        self.assertIn("Dark", bound(page, "pm"))

    def test_grid_with_similar_labels_does_not_erase_a_different_table(self):
        src = grid("Warehouse", "West", "East") + "\n\n" + slot("chart")
        scan = grid("Warehouse", "Lab", "Storage", "South")
        page, = merge("pdf", [src], [scan])
        self.assertIn("Storage", page)

    def test_native_minus_sign_survives_an_ocr_latex_guess(self):
        page, = merge("docx", ["x = -25"], ["$$x=25$$"])
        self.assertEqual(page, "x = -25")

    def test_an_ocr_footnote_cannot_replace_an_unrelated_printed_picture(self):
        native = "# Legal\n\n" + slot("one")
        page, = merge("pdf", [native], ["Legal\n\n<footnote>Not a drawing</footnote>"])
        self.assertNotIn("Not a drawing", bound(page, "one"))
        self.assertIn("<footnote>", page)


class ReadingProtection(unittest.TestCase):
    recover = WholePageRetry.recover
    reading = WholePageRetry.reading
    def test_alternate_cannot_drop_a_recognized_page_number(self):
        src = ["# Area reports\n\n" + slot("x")]
        first = self.reading("Area reports\n\n<page_number>49</page_number>")
        alternate = self.reading("Area reports\n\n" + read("NEW"))
        pages, _, _ = self.recover(src, [first], [alternate])
        self.assertNotIn("NEW", pages[0])
        self.assertNotIn("<page_number>", pages[0])

    def test_extra_figures_cannot_exceed_the_missing_slots(self):
        src = ["# Overview\n\n" + slot("x")]
        first = self.reading("Overview")
        alternate = self.reading("Overview\n\n" + read("First") + "\n\n" + read("Another"))
        pages, _, _ = self.recover(src, [first], [alternate])
        self.assertEqual(pages, src)

    def test_well_formed_retry_does_not_sneak_past_the_unsafe_tag_filter(self):
        src = ["# Site\n\n" + slot("x")]
        primary = self.reading('<script>alert(1)</script>')
        output, _, sizes = self.recover(src, [primary], [self.reading(read("Retry"))])
        self.assertEqual(output, [src[0] + "\n\n&lt;script&gt;alert(1)&lt;/script&gt;"])
        self.assertEqual(len(sizes), 1)


class SafetyAndCost(unittest.TestCase):
    recover = WholePageRetry.recover
    reading = WholePageRetry.reading

    def test_no_second_view_when_source_has_no_text_for_agreement(self):
        pages, _, sizes = self.recover([slot("x")], [self.reading("Natural scene")],
                                       [self.reading("Natural scene\n\n" + read("Oak"))])
        self.assertEqual(len(sizes), 1)

    def test_description_only_visual_is_not_discarded_when_another_one_is_found(self):
        first = 'Location\n\n<figure data-type="natural_image"><picture_description>Canal</picture_description></figure>'
        src = ["Location\n\n" + slot("x") + "\n\n" + slot("y")]
        pages, _, _ = self.recover(src, [self.reading(first)], [self.reading("Location\n\n" + read("Cherry"))])
        self.assertIn("Canal", pages[0])

    def test_skipped_physical_page_can_have_native_text_on_its_own(self):
        one, two = "# Letter\n\n" + slot("marker"), "Original\n\n" + slot("x")
        pages, _, _ = self.recover([one, two], [self.reading("Letter\n\n" + read("Mark")),
                                 self.reading("bad", "length")], [self.reading("again", "length")])
        self.assertEqual(pages[1], two)
        self.assertIn("Mark", pages[0])

    def test_non_table_prose_cannot_be_made_a_caption_by_numeric_similarity(self):
        src = "# Notice\n\nFirst instruction\n\n" + slot("img") + "\n\nNext instruction"
        scan = "Notice\n\nFirst instruction\n\n" + read("A green route") + "\n\nNext instruction"
        page, = merge("html", [src], [scan])
        self.assertIn("A green route", bound(page, "img"))

    def test_existing_visual_text_inside_native_grid_survives_repeat_merge_once(self):
        native = grid("Supervisor", slot("stamp"), "District")
        scan = grid("Supervisor", read("Signed"), "District")
        first = merge("hwpx", [native], [scan])
        second = merge("hwpx", first, [scan])
        self.assertEqual(second, first)


class Locality(unittest.TestCase):
    def test_out_of_order_columns_do_not_disable_independent_figure_binding(self):
        source = "North\n\nSouth\n\n# Gallery\n\n" + slot("portrait") + "\n\nAttribution"
        scan = "South\n\nNorth\n\nGallery\n\n" + read("Portrait") + "\n\nAttribution"
        page, = merge("docx", [source], [scan])
        self.assertIn("Portrait", bound(page, "portrait"))

    def test_a_visual_reading_with_shifted_position_should_not_cross_a_reliable_anchor(self):
        source = slot("start") + "\n\nFinal words"
        page, = merge("hwp", [source], ["Final words\n\n" + read("Independent")])
        self.assertNotIn("Independent", bound(page, "start"))
        self.assertIn("Independent", page)

    def test_reordered_prose_alone_is_no_evidence_for_a_new_visual_binding(self):
        source = "Front\n\n" + slot("frame") + "\n\nBack\n\nOther section"
        scan = "Back\n\nFront\n\nUnknown text\n\nOther section"
        page, = merge("pdf", [source], [scan])
        self.assertNotIn("Unknown text", bound(page, "frame"))

    def test_duplicate_table_headers_do_not_get_assigned_as_image_text(self):
        native = grid("Dates", "Temperatures", "Weather") + "\n\n" + slot("photo")
        clipped = grid("Temperatures", "Weather")
        page, = merge("pdf", [native], [clipped])
        self.assertEqual(page, native)
