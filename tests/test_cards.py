"""Lettering of infographics."""
import unittest
from unittest import mock

from atparser.mopd import cards

HEAD = '<figure data-kind="image" data-type="%s">\n'
BODY = "<table><tr><td></td><td></td></tr><tr><td>Mill Lane</td><td>6,164</td></tr></table>\n<picture_description>Tiles.</picture_description>\n</figure>"


class Cards(unittest.TestCase):
    def test_words_of_the_tiles(self):
        got = cards.words(HEAD % "infographic" + "<picture_text>At a glance</picture_text>\n" + BODY)
        self.assertIn("<picture_text>At a glance\nMill Lane\n6,164</picture_text>", got)
        self.assertIn("<table><tr><td>Mill Lane</td>", got)
        self.assertEqual(got, cards.words(got))

    def test_no_lettering_yet(self):
        self.assertIn("<picture_text>Mill Lane\n6,164</picture_text>\n<table>", cards.words(HEAD % "infographic" + BODY))

    def test_chart_stays(self):
        tag = HEAD % "bar_chart" + BODY
        self.assertEqual(tag, cards.words(tag))

    def test_table_without_other_rows_stays(self):
        tag = HEAD % "infographic" + "<table><tr><td></td><td></td></tr></table>\n</figure>"
        self.assertEqual(tag, cards.words(tag))

    def test_chart_names(self):
        table = "<table><tr><td>Category</td><td>Hours</td></tr><tr><td>Mill Lane</td><td>6</td></tr><tr><td>Toll House</td><td>7</td></tr></table>\n"
        said = "<picture_description>A bar chart.</picture_description>\n</figure>"
        got = cards.named(HEAD % "bar_chart" + table + said)
        self.assertIn("A bar chart. It compares Mill Lane, Toll House.</picture_description>", got)
        other = HEAD % "infographic" + table + said
        self.assertEqual(other, cards.named(other))
        bare = HEAD % "bar_chart" + table + "</figure>"
        self.assertEqual(bare, cards.named(bare))

    def test_picture_only_mode(self):
        pages = [HEAD % "infographic" + BODY]
        self.assertEqual(cards.pages(pages), cards.pages(pages, "image"))
        self.assertIn("<picture_text>", cards.pages(pages, "image")[0])
        with mock.patch.object(cards, "ALONE", "0"):
            self.assertEqual(pages, cards.pages(pages, "image"))


if __name__ == "__main__":
    unittest.main()
