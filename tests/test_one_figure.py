"""One picture read as several figures."""
import unittest

from atparser.mopd import core, pipeline
from test_second_look_flow import Views, png, run, table

TAG = '<figure data-kind="image" data-src="a.png"></figure>'
SALES = table(["Year", "Sales"], ["2021", "120"], ["2022", "140"])
STAFF = table(["Year", "Staff"], ["2021", "15"], ["2022", "19"])


def chart(caption, says, data, kind="chart"):
    return (f'<figure data-type="{kind}">\n<figcaption>{caption}</figcaption>\n<picture_text>{caption} axis</picture_text>\n{data}\n'
            f'<picture_description>{says}</picture_description>\n</figure>')


class SeveralFigures(unittest.TestCase):
    def test_two_charts_in_one_picture(self):
        reading = chart("Sales by year", "Sales rise.", SALES) + "\n\n" + chart("Staff by year", "Staff grows.", STAFF)
        for mode in ("image", "page_hybrid"):
            out, _ = run("Start here.\n\n![source](a.png)\n\nEnd here.\n", {"a.png": png()}, Views(reading, reading, "Start here.\n\nEnd here."), mode)
            figure, = core._FIG.findall(out)
            self.assertEqual(figure[1].count("<table"), 2)
            for word in ("Sales by year", "Sales rise.", "140", "Staff by year", "Staff by year axis", "Staff grows.", "19"):
                self.assertIn(word, figure[1])
            self.assertEqual(figure[1].count("<picture_description>"), 1)
            self.assertEqual(figure[1].count("<figcaption>"), 1)

    def test_every_word_once(self):
        value = pipeline._poster(core.blocks(chart("Sales", "Up.", SALES) + "\n\nSource: office\n\n" + chart("Staff", "More.", STAFF)))
        for word in ("Sales axis", "Staff axis", "Source: office", "Up.", "More.", "<td>19</td>"):
            self.assertEqual(value.count(word), 1, word)
        self.assertEqual(len(core._FIG.findall(value)), 1)

    def test_a_description_without_a_figure_before_it(self):
        value = pipeline._poster(['<figure data-type="logo"><picture_text>ACME</picture_text></figure>', "# Our offer",
                                  '<figure data-type="natural_image"><picture_description>A red car.</picture_description></figure>'])
        self.assertIn("<picture_description>A red car.</picture_description>", value)
        self.assertIn("Our offer", value)

    def test_words_beside_a_figure_and_without_a_tag(self):
        first, second = '<figure data-type="chart"><picture_text>Alpha</picture_text></figure>', '<figure data-type="chart">Loose words\n<picture_text>Beta</picture_text></figure>'
        for parts, words in (([first + " trailing words", "Next block"], ("Alpha", "trailing words", "Next block")), ([first, second], ("Alpha", "Loose words", "Beta"))):
            value = pipeline._poster(parts)
            self.assertEqual([w for w in words if value.count(w) != 1], [])
            self.assertTrue(core._FIG.fullmatch(value))


if __name__ == "__main__":
    unittest.main()
