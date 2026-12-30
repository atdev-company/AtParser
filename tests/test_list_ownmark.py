"""Lines with their own list mark."""
import unittest

from atparser.emit import Emitter


def md(text):
    it = {"t": "p", "text": text, "list": {"level": 0, "ordered": False, "marker": "•", "explicit": True}}
    return Emitter.list_md(Emitter.__new__(Emitter), [it])


class TestOwnMark(unittest.TestCase):
    def test_lines_with_their_own_dash_are_sub_items(self):
        self.assertEqual(md("Repair the quay first\n - twelve places in the first stage\n - the rest later").split("\n"),
                         ["- Repair the quay first", "  - twelve places in the first stage", "  - the rest later"])

    def test_a_note_sign_is_kept(self):
        self.assertEqual(md("Repair the quay first\n \u203b decided later").split("\n"), ["- Repair the quay first", "  - \u203b decided later"])

    def test_a_listing_is_not_cut(self):
        it = {"t": "p", "text": "./install.sh\n- not a list", "fence": "bash", "list": {"level": 0, "ordered": False, "marker": "\u2022", "explicit": True}}
        self.assertNotIn("\n- not", Emitter.list_md(Emitter.__new__(Emitter), [it]))

    def test_a_wrapped_line_stays_in_its_item(self):
        self.assertEqual(md("The difference is\n-5 degrees at night").split("\n"), ["- The difference is -5 degrees at night"])


if __name__ == "__main__":
    unittest.main()
