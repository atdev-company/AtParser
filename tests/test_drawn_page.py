"""Drawings stay on their page."""
import unittest
from unittest import mock

from atparser.mopd import drawn

FIGURE = '<figure data-type="chart">\n<picture_description>PR is the highest.</picture_description>\n</figure>'
PAGES = ["## Overview\n\nSales by branch\n\nFirst text.", "## More\n\nSales by branch\n\nSecond text.", "## Last\n\nThird text."]


class OwnPage(unittest.TestCase):
    def test_title_on_two_pages(self):
        pages = drawn._add_beside(PAGES, FIGURE, [], "Sales by branch", sheet=1)[0]
        self.assertNotIn("<figure", pages[0])
        self.assertIn("Sales by branch\n\n<figure", pages[1])

    def test_line_known_only_elsewhere_goes_to_the_end_of_its_page(self):
        pages = drawn._add_beside(PAGES, FIGURE, [], "Sales by branch", sheet=2)[0]
        self.assertTrue(pages[2].endswith("</figure>"))
        self.assertEqual(pages[:2], PAGES[:2])

    def test_unknown_line_adds_nothing(self):
        self.assertIsNone(drawn._add_beside(PAGES, FIGURE, [], "Nowhere to be found", sheet=1))

    def test_page_unknown_keeps_the_first_match(self):
        self.assertIn("<figure", drawn._add_beside(PAGES, FIGURE, [], "Sales by branch", sheet=None)[0][0])

    def test_lines_of_the_drawing_are_looked_for_on_its_page(self):
        pages = ["Alpha\n\nBeta", "Intro\n\nAlpha\n\nBeta"]
        out = drawn._add_beside(pages, FIGURE, ["Alpha", "Beta"], None, sheet=1)[0]
        self.assertEqual(out[0], pages[0])
        self.assertTrue(out[1].endswith("</figure>"))

    def test_switch_off(self):
        with mock.patch.object(drawn, "_OWN_PAGE", "0"):
            self.assertIn("<figure", drawn._add_beside(PAGES, FIGURE, [], "Sales by branch", sheet=1)[0][0])


if __name__ == "__main__":
    unittest.main()
