"""Picture titles inside a document."""
import unittest
from unittest import mock

from atparser.mopd import pictitle

NATIVE = ["# Guide\n\nWords\n\n## Report\n\n<figure></figure>\n\n## Next\n\nMore"]
READ = "# Guide\n\nWords\n\n## Report\n\n# Work report\n\nText\n\n## Part\n\nText\n\n## Next\n\nMore"


class Below(unittest.TestCase):
    def go(self, page, native=NATIVE, mode="title"):
        with mock.patch.object(pictitle, "_BELOW", mode):
            return pictitle.below([page], native)[0]

    def test_the_title_of_a_picture_goes_below_the_title_of_the_document(self):
        self.assertEqual(self.go(READ), READ.replace("# Work report", "## Work report").replace("## Part", "### Part"))

    def test_below_the_section(self):
        self.assertEqual(self.go(READ, mode="section"), READ.replace("# Work report", "### Work report").replace("## Part", "#### Part"))

    def test_nothing_changes(self):
        fine = READ.replace("# Work report", "## Work report")
        self.assertEqual(self.go(fine), fine)
        self.assertEqual(self.go(READ, mode="0"), READ)
        self.assertEqual(self.go(READ, ["Words\n\nMore"]), READ)
        two = ["# Guide\n\nWords\n\n# Report\n\nMore\n\n# Next"]
        self.assertEqual(self.go(READ, two), READ)

    def test_code_and_the_order_of_levels(self):
        page = "# Guide\n\nWords\n\n## Report\n\n```\n# comment\n```\n\n# A\n\n### B\n\n## Next\n\nMore"
        self.assertEqual(self.go(page), page.replace("\n# A", "\n## A").replace("### B", "#### B"))


class Captions(unittest.TestCase):
    TAG = '<figure data-kind="image" data-src="a.png">Picture</figure>\n\n'

    def go(self, text):
        with mock.patch.object(pictitle, "_CAPTIONED", True):
            return pictitle.captions([text])[0]

    def test_the_line_over_the_table_of_a_picture(self):
        self.assertEqual(self.go(self.TAG + "Costs of 2026\n\n<table>\n<tr><td>1</td></tr>\n</table>"),
                         self.TAG + "<table>\n<caption>Costs of 2026</caption>\n<tr><td>1</td></tr>\n</table>")

    def test_everything_else_stays(self):
        for text in ("Costs\n\n<table><tr><td>1</td></tr></table>",
                     self.TAG + "The costs are as follows:\n\n<table><tr><td>1</td></tr></table>",
                     self.TAG + "Costs\n\nMore\n\n<table><tr><td>1</td></tr></table>",
                     self.TAG + "Costs\n\n<table><caption>Own</caption><tr><td>1</td></tr></table>"):
            self.assertEqual(self.go(text), text)


if __name__ == "__main__":
    unittest.main()
