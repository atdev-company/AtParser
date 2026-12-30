"""Echoes in page readings."""
import unittest

from atparser.mopd import core, drawn, pipeline

BODY = "Participants are 86 in total and 7 have finished the pilot run.\n\nA briefing held outdoors drew about 30 people to the stage."


class BodyEcho(unittest.TestCase):
    def test_picture_text_that_repeats_the_body_is_dropped(self):
        tag = ('<figure data-kind="image" data-src="a.png" data-type="chart"><picture_text>'
               'Participants are 86 in total and 7 have finished the pilot run.\n'
               'A briefing held outdoors drew about 30 people to the stage.</picture_text></figure>')
        out = pipeline._body_echo(tag, BODY + "\n\n" + tag)
        self.assertNotIn("Participants", out)
        self.assertIn("<figure", out)

    def test_own_lettering_stays(self):
        tag = '<figure data-kind="image" data-src="a.png"><picture_text>Sales 120\nCosts 80\nProfit 40</picture_text></figure>'
        self.assertEqual(pipeline._body_echo(tag, BODY + "\n\n" + tag), tag)

    def test_figure_without_a_source_is_left_alone(self):
        tag = '<figure><picture_text>Participants are 86 in total and 7 have finished the pilot run.\nA briefing held outdoors drew about 30 people to the stage.</picture_text></figure>'
        self.assertEqual(pipeline._body_echo(tag, BODY), tag)


class HeldTables(unittest.TestCase):
    TABLE = "<table><tr><td>Name</td><td>Value</td></tr><tr><td>Alpha</td><td>10</td></tr><tr><td>Beta</td><td>20</td></tr></table>"

    def test_table_the_page_holds_is_not_written_twice(self):
        value = '<figure data-type="qr_code"></figure>\n\n' + self.TABLE
        out = pipeline._without_held_tables(value, "Text\n\n" + self.TABLE)
        self.assertNotIn("<table", out)
        self.assertIn("<figure", out)

    def test_new_table_stays(self):
        value = '<figure data-type="chart"></figure>\n\n' + self.TABLE
        self.assertEqual(pipeline._without_held_tables(value, "Text only"), value)


class ReadAlready(unittest.TestCase):
    def test_label_inside_a_longer_picture_line(self):
        held = {core.norm("Alpha 54"), core.norm("Beta 52")}
        self.assertTrue(drawn._read_already(core.norm("Alpha"), held))
        self.assertFalse(drawn._read_already(core.norm("Gamma"), held))


class RereadLines(unittest.TestCase):
    def test_block_mostly_held_line_by_line(self):
        a, b, c = "The first long native paragraph of the page.", "The second long native paragraph of the page.", "A third line the print made up."
        token = core._DOCUMENT.set(((), "", set(), {core.norm(a), core.norm(b)}, None))
        try:
            self.assertTrue(core._reread("\n".join([a, b, c]), []))
        finally:
            core._DOCUMENT.reset(token)


class BrokenTable(unittest.TestCase):
    def test_table_that_runs_on_past_its_cells_is_dropped(self):
        native = "# Title\n\nFirst paragraph of the page.\n\nSecond paragraph of the page."
        ocr = ("# Title\n\nFirst paragraph of the page.\n\n<table><tr><td><figure data-type=\"stamp\"><picture_text>Seal</picture_text></figure>\n\n"
               "Second paragraph of the page.</table>\n\nSecond paragraph of the page.")
        out = core.merge_page(native, ocr)
        self.assertNotIn("<table", out)
        self.assertEqual(out.count("Second paragraph"), 1)

    def test_closed_table_is_kept(self):
        self.assertFalse(core._broken_table("<table><tr><td>a</td><td>b</td></tr></table>"))
        self.assertFalse(core._broken_table("<table><tr><td>a</td><td>b</tr></table>"))
        self.assertTrue(core._broken_table("<table><tr><td><figure></figure>a</td><td>b</tr></table>"))
        self.assertFalse(core._broken_table("<table><tr><td><figure></figure>a</td><td>b</tr></table>", 1))


if __name__ == "__main__":
    unittest.main()
