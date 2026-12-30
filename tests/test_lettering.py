"""Words that belong into picture tags."""
import unittest
from unittest import mock

from atparser.mopd import lettering, printed
from atparser.mopd.core import norm

BODY = ["# Parking\n\nThe office answers within three days.\n\nFigure 2. Places in the town centre and around the harbour\n\n그림 3. 분기별 이용 현황"]


def figure(*children, typ="map", more=""):
    return f'<figure data-kind="image" data-src="a.png" data-type="{typ}"{more}>\n' + "\n".join(children) + "\n</figure>"


def words(*lines):
    return "<picture_text>" + "\n".join(lines) + "</picture_text>"


SAYS = "<picture_description>A map of the town.</picture_description>"


class TestLabel(unittest.TestCase):
    def test_captions(self):
        self.assertEqual(lettering.label("Figure 2. Places"), ("figure", "2"))
        self.assertEqual(lettering.label("<figcaption>그림 3-1. 현황</figcaption>"), ("그림", "3-1"))

    def test_other_lines(self):
        for line in ("2. Places", "Figures of 2024", "도로 3호선", "Table of 3", "표준 2", ""):
            self.assertIsNone(lettering.label(line), line)


class TestCaptions(unittest.TestCase):
    body = lettering.Body(BODY)

    def test_the_caption_of_the_document_is_no_word_of_the_picture(self):
        tag = figure(words("Town hall"), words("Figure 2. Places in the to"), "<figcaption>그림 3. 분기별</figcaption>", SAYS)
        self.assertEqual(lettering.without_captions(tag, self.body), figure(words("Town hall"), SAYS))

    def test_a_label_the_document_does_not_have_stays(self):
        tag = figure(words("Figure 7. Printed in the picture"), "<figcaption>Figure 9. x</figcaption>")
        self.assertEqual(lettering.without_captions(tag, self.body), tag)


class TestAdd(unittest.TestCase):
    body = lettering.Body(BODY)

    def test_lines_the_own_reading_left_out(self):
        own = figure(words("Town hall", "Library"), SAYS)
        page = figure(words("Town hall", "Library", "Harbour", "Old mill"), typ="other")
        self.assertEqual(lettering.add(own, page, self.body), figure(words("Town hall", "Library"), words("Harbour", "Old mill"), SAYS))

    def test_copies_cuts_and_misreadings_add_nothing(self):
        own = figure(words("Marrow Bridge", "Recycling market"), SAYS)
        page = figure(words("Marlow Bridge", "Recycli", "market", "Marrow Bridge"))
        self.assertEqual(lettering.add(own, page, self.body), own)

    def test_text_of_the_document_is_not_added(self):
        own = figure(words("Town hall"), SAYS)
        self.assertEqual(lettering.add(own, figure(words("Town hall", "Parking", "The office answers within three days.")), self.body), own)

    def test_the_table_of_the_own_reading_counts_as_words(self):
        own = figure("<table border=1><tr><td>Planning</td><td>45</td></tr></table>", SAYS, typ="chart")
        self.assertEqual(lettering.add(own, figure(words("Planning 45", "Logistics")), self.body),
                         figure("<table border=1><tr><td>Planning</td><td>45</td></tr></table>", words("Logistics"), SAYS, typ="chart"))

    def test_the_lines_of_one_cell_are_lines(self):
        grid = "<table><tr><td>Task<br>Send report</td><td>Owner<br>Ann Lee</td></tr></table>"
        own = figure(grid, SAYS, typ="screenshot_from_computer")
        self.assertEqual(lettering.add(own, figure(words("Task", "Send report", "Owner", "Ann Lee")), self.body), own)
        self.assertEqual(lettering.more(own, figure(words("Task", "Send report", "Owner", "Ann Lee", "Status")), self.body),
                         figure(grid, words("Status"), SAYS, typ="screenshot_from_computer"))


class TestDescribed(unittest.TestCase):
    own = figure(words("Town hall", "Library", "Old mill"))

    def test_what_only_the_page_reading_says(self):
        page = figure(words("Town hall", "Library", "Old mill", "Harbour"), SAYS, typ="other")
        self.assertEqual(lettering.described(self.own, page), figure(words("Town hall", "Library", "Old mill"), SAYS))

    def test_the_own_description_counts(self):
        own = figure(words("Town hall"), "<picture_description>Three places.</picture_description>")
        self.assertEqual(lettering.described(own, figure(words("Town hall"), SAYS)), own)

    def test_another_picture_or_nothing_said(self):
        for page in (figure(words("Rain", "Snow", "Library"), SAYS), figure(words("Town hall", "Library", "Old mill")),
                     figure(words("Town hall", "Library", "Old mill"), "<picture_description> </picture_description>")):
            self.assertEqual(lettering.described(self.own, page), self.own)
        for own in (figure(), figure(words("Town hall")) + "\n\n# Notice"):
            self.assertEqual(lettering.described(own, figure(words("Town hall"), SAYS)), own)


class TestPhoto(unittest.TestCase):
    def test_a_photo_has_a_description_and_no_words(self):
        self.assertTrue(lettering.photo(figure("<picture_description>Hills under a sun.</picture_description>", typ="natural_image")))
        self.assertFalse(lettering.photo(figure(words("Exit"), SAYS, typ="natural_image")))
        self.assertFalse(lettering.photo(figure("<picture_description>Signature</picture_description>", typ="signature")))
        self.assertFalse(lettering.photo(figure(typ="natural_image")))


class TestWhole(unittest.TestCase):
    def test_one_figure_and_nothing_else(self):
        one = figure(words("Town hall"))
        self.assertTrue(lettering.whole(one + "\n"))
        self.assertFalse(lettering.whole(one + "\n\nLibrary"))
        self.assertFalse(lettering.whole(one + "\n\n" + one))


class TestCharts(unittest.TestCase):
    data = "<table>\n<tr><th></th><th>Value</th></tr>\n<tr><td>North</td><td>19</td></tr>\n<tr><td>South</td><td>89</td></tr>\n</table>"
    copy = "<table border=1><tr><td>Area</td><td>Value</td></tr><tr><td>North</td><td>19</td></tr><tr><td>South</td><td>88</td></tr></table>"

    def tidy(self, *children, lines=("Requests by area", "Number of requests"), behind=None):
        keys = {norm(v): v for v in lines}
        sheet = printed.Print(lines=keys, key="".join(keys))
        chart = '<figure data-kind="chart" data-src="chart1.xml" data-type="chart">\n' + "\n".join(children) + "\n</figure>"
        with mock.patch.object(printed, "read", return_value=sheet):
            page = lettering.charts([chart + "\n\n" + (self.data if behind is None else behind)], BODY, "x.pdf")[0]
        return page.split("</figure>")[0].split("\n", 1)[1].strip()

    def test_the_numbers_of_the_file_need_no_second_table(self):
        self.assertEqual(self.tidy(words("Requests by area"), self.copy, SAYS), words("Requests by area") + "\n" + SAYS)

    def test_another_table_behind_the_chart(self):
        other = "<table><tr><td>Rain</td><td>4</td></tr><tr><td>Snow</td><td>7</td></tr></table>"
        self.assertIn(self.copy, self.tidy(words("Requests by area"), self.copy, behind=other))

    def test_only_printed_words(self):
        self.assertEqual(self.tidy(words("Requests by area"), words("Requests by month", "Number of requests", "Number of"), SAYS),
                         words("Requests by area") + "\n" + words("Number of requests") + "\n" + SAYS)

    def test_without_a_print_the_first_reading_counts(self):
        self.assertEqual(self.tidy(words("Requests by area"), words("Requests by month"), SAYS, lines=()), words("Requests by area") + "\n" + SAYS)

    def test_a_picture_is_not_touched(self):
        page = figure(words("Requests by month"), self.copy) + "\n\n" + self.data
        self.assertEqual(lettering.charts([page], BODY, None), [page])

    def test_a_chart_and_its_numbers_keep_one_form_in_every_mode(self):
        from atparser import compactmd
        empty = '<figure data-kind="chart" data-src="c">Requests</figure>'
        read = '<figure data-kind="chart" data-src="c" data-type="chart">\n' + words("Requests by area") + "\n" + SAYS + "\n</figure>"
        table = "<table>\n<tr><th>Area</th><th>Value</th><th>Share</th></tr>\n<tr><td>North</td><td>19</td><td>18%</td></tr>\n</table>"
        for figure_ in (empty, read):
            text = compactmd.compact(figure_ + "\n\n" + table + "\n\nSome text.\n\n" + table, False, True)
            self.assertEqual((text.count("<table"), text.count("|---|---|---|")), (1, 1), figure_)
            self.assertLess(text.index("<table"), text.index("|---|"))

    def test_off(self):
        with mock.patch.object(lettering, "_ON", "0"):
            self.assertIn(self.copy, self.tidy(self.copy))
            self.assertFalse(lettering.photo(figure("<picture_description>Hills.</picture_description>", typ="natural_image")))


if __name__ == "__main__":
    unittest.main()
