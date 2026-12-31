import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from atparser.convert import convert  # noqa: E402

ITEM = "\\pard\\li360\\fi-360{\\listtext\\pard\\plain %d.\\tab}%s\\par\n"


class BodyAfterList(unittest.TestCase):
    def read(self, after):
        body = ITEM % (1, "Collect cases from other bodies") + ITEM % (2, "Survey satisfaction after the trial") + after + ITEM % (3, "Run the weekly review")
        with tempfile.TemporaryDirectory() as t:
            with open(os.path.join(t, "a.rtf"), "w", encoding="ascii") as f:
                f.write("{\\rtf1\\ansi\\deff0{\\fonttbl{\\f0 Arial;}}\n" + body + "}")
            convert(os.path.join(t, "a.rtf"), t, log=None)
            with open(os.path.join(t, "a.md"), encoding="utf-8") as f:
                return f.read()

    def test_a_paragraph_at_the_margin_stays_on_its_own(self):
        md = self.read("\\pard matching rules is kept simple enough for staff to install.\\par\n")
        self.assertNotIn("trial matching", md)
        self.assertIn("matching rules is kept", md)

    def test_an_indented_rest_of_the_item_is_joined(self):
        md = self.read("\\pard\\li360 matching rules is kept simple enough for staff to install.\\par\n")
        self.assertIn("trial matching", md)


if __name__ == "__main__":
    unittest.main()
