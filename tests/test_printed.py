"""Printed PDF text."""
import unittest
from unittest.mock import patch

from atparser.mopd import core, pipeline, printed


def page(*rows):
    body = "".join(f'<line xMin="0" yMin="{y}" xMax="9" yMax="{y}"><word xMin="0">{t}</word></line>' for y, t in rows)
    return f'<page width="600" height="1000">{body}</page>'


XML = (page((30, "RESTRICTED"), (120, "Harbour office 1 of 2"), (130, "Arrivals"), (500, "Ferry timetable"))
       + page((125, "Harbour office 2 of 2"), (500, "Tide gauge reading"), (600, "Arrivals")))


class Printed(unittest.TestCase):
    def test_a_line_printed_in_two_spellings_corrects_nothing(self):
        found = printed.parse(XML + page((500, "Tide-gauge reading")), core.norm)
        self.assertEqual(set(found.lines), {"restricted", "harbouroffice1of2", "harbouroffice2of2", "arrivals", "ferrytimetable"})
        self.assertIn("tidegaugereading", found.key)

    @patch.object(core, "_BODY_POLICY", "novel")
    def test_new_text_is_spelled_as_printed(self):
        native = ["Ferry timetable"]
        ocr = ["Ferry timetable\n\nTide gauqe reading\n\nHandwritten remark"]
        with patch.object(printed, "read", return_value=printed.parse(XML, core.norm)):
            out, = pipeline.merge("docx", native, ocr, pdf="x.pdf")
        self.assertEqual(out, "Ferry timetable\n\nTide gauge reading\n\n" + core._as_picture("Handwritten remark"))

    @patch.object(core, "_BODY_POLICY", "novel")
    def test_unseen_words_stay_in_the_body_when_the_print_has_no_usable_text(self):
        with patch.object(printed, "read", return_value=printed.parse(page((500, "zzzz")), core.norm)):
            out, = pipeline.merge("docx", ["Ferry timetable"], ["Ferry timetable\n\nHandwritten remark"], pdf="x.pdf")
        self.assertEqual(out, "Ferry timetable\n\nHandwritten remark")

    @patch.object(core, "_BODY_POLICY", "novel")
    def test_badly_read_native_paragraph_is_not_repeated(self):
        line = "The harbour office opens every morning at nine and closes when the last ferry has left"
        bad = "Thc harbor offlce opcns evcry mornlng at nlne and closcs whcn tho last fcrry has lcft"
        with patch.object(printed, "read", return_value=printed.parse(page((500, line)), core.norm)):
            out, = pipeline.merge("docx", ["Opening\n\n" + line, ], ["Opening\n\n" + line + "\n\n" + bad], pdf="x.pdf")
        self.assertEqual(out, "Opening\n\n" + line)

    @patch.object(core, "_BODY_POLICY", "novel")
    def test_page_drawn_from_native_text_shows_other_words_only_in_pictures(self):
        native = ["Ferry timetable\n\nThe harbour opens at nine"]
        out, = pipeline.merge("hwp", native, [native[0] + "\n\n## Ministry logo"], drawn=True)
        self.assertEqual(out, native[0] + "\n\n" + core._as_picture("Ministry logo"))

    def test_missing_pdf_changes_nothing(self):
        self.assertEqual(printed.read("/nonexistent.pdf", core.norm), printed.Print())

    @patch.object(core, "_BODY_POLICY", "novel")
    def test_parser_characters_win_over_a_flat_formula(self):
        out, = pipeline.merge("pptx", ["Share\n\n68%"], ["Share\n\n$$68\\%$$"])
        self.assertIn("68%", out)
        self.assertNotIn("$$", out)


if __name__ == "__main__":
    unittest.main()
