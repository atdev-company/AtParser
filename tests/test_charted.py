"""Charted pictures."""
import unittest

from atparser.mopd import lettering

VALUE = '<figure data-type="chart">\n<picture_text>Loans</picture_text>\n<picture_description>A bar chart.</picture_description>\n</figure>'
TABLE = '<table><tr><td>Item</td><td>loans</td></tr><tr><td>North Gate</td><td>502</td></tr><tr><td>Weir</td><td>99</td></tr></table>'
SECOND = '<figure data-type="chart">\n' + TABLE + '\n</figure>'


class ChartedTest(unittest.TestCase):
    def test_table_where_both_looks_state_the_values(self):
        out = lettering.charted(VALUE, "North Gate is highest at 502, Weir lowest at 99.", SECOND)
        self.assertIn(TABLE + "\n<picture_description>", out)

    def test_no_table_without_two_agreeing_rows(self):
        for first in ("A bar chart of loans.", "North Gate is highest at 502.", "North Gate is highest at 5023, Weir lowest at 99."):
            self.assertEqual(lettering.charted(VALUE, first, SECOND), VALUE)

    def test_a_figure_with_a_table_stays(self):
        value = VALUE.replace("<picture_description>", TABLE + "\n<picture_description>")
        self.assertEqual(lettering.charted(value, "North Gate at 502, Weir at 99.", SECOND), value)

    def test_values_that_the_figure_already_prints_are_not_repeated(self):
        value = VALUE.replace("Loans</picture_text>", "Loans\nNorth Gate 502</picture_text>")
        self.assertEqual(lettering.charted(value, "North Gate at 502, Weir at 99.", SECOND), value)


if __name__ == "__main__":
    unittest.main()
