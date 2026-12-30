"""Titles of document pictures."""
import unittest
from unittest import mock
from atparser.mopd import pictitle

TAG = '<figure data-kind="image" data-src="image1.png"></figure>'
GRID = "<table border=1>\n<tr><td>Item</td><td>Count</td></tr>\n<tr><td>North</td><td>4</td></tr>\n</table>"


class PictureTitles(unittest.TestCase):
    def setUp(self):
        on = mock.patch.object(pictitle, "_ON", True)
        on.start()
        self.addCleanup(on.stop)

    def one(self, *blocks):
        return pictitle.titles(["\n\n".join(blocks)])[0]

    def test_the_title_goes_below_its_section(self):
        out = self.one("# Guide", "## Use", "Text.", TAG, "Harbour ledger", GRID)
        self.assertIn("\n\n### Harbour ledger\n\n<table", out)

    def test_captions_and_pictures_may_follow(self):
        self.assertIn("### Harbour ledger", self.one("## Use", TAG, "Harbour ledger", GRID, "Figure 2. The ledger", TAG, "## Next", "Text."))

    def test_text_of_the_section_keeps_its_section(self):
        page = "\n\n".join(("## Use", TAG, "Harbour ledger", GRID, "The counts are checked monthly.", "## Next"))
        self.assertEqual(pictitle.titles([page]), [page])

    def test_sentences_units_and_tables_of_the_file_stay(self):
        for blocks in ((TAG, "The counts are as follows:", GRID), (TAG, "(unit: t)", GRID), (TAG, "All counts were checked.", GRID), ("Harbour ledger", GRID), (TAG, "2026", GRID)):
            page = "\n\n".join(("## Use",) + blocks)
            self.assertEqual(pictitle.titles([page]), [page])

    def test_the_level_comes_from_an_earlier_page(self):
        self.assertTrue(pictitle.titles(["# A\n\n## B\n\nText.", "\n\n".join((TAG, "Harbour ledger", GRID))])[1].count("### Harbour ledger"))

    def test_formula_and_code(self):
        self.assertIn("### Rule", self.one("## Use", TAG, "Rule", "$$\nx = 1\n$$"))


if __name__ == "__main__":
    unittest.main()
