import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from atparser.convert import convert  # noqa: E402


def item(number, text, level):
    return "\\pard\\li%d{\\listtext\\pard\\plain %s\\tab}%s\\par\n" % (720 * (level + 1), number, text)


class FullListNumbers(unittest.TestCase):
    def test_compound_numbers_with_a_closing_dot_are_kept(self):
        body = item("1.", "Count the shelves", 0) + item("1.1.", "Start at the door", 1) + item("1.1.1.", "Write the bay number", 2) + item("2.", "Report the total", 0)
        with tempfile.TemporaryDirectory() as t:
            with open(os.path.join(t, "a.rtf"), "w", encoding="ascii") as f:
                f.write("{\\rtf1\\ansi\\deff0{\\fonttbl{\\f0 Arial;}}\n" + body + "}")
            convert(os.path.join(t, "a.rtf"), t, log=None)
            with open(os.path.join(t, "a.md"), encoding="utf-8") as f:
                md = f.read()
        for want in ("1.1. Start at the door", "1.1.1. Write the bay number"):
            self.assertIn(want, md)


if __name__ == "__main__":
    unittest.main()
