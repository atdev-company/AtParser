"""Unmatched page text and running lines."""
import unittest
from unittest.mock import patch

from atparser.mopd import core, pipeline

SLOT = '<figure data-kind="image" data-src="a.png"></figure>'


@patch.object(core, "_BODY_POLICY", "novel")
class Novel(unittest.TestCase):
    def merge(self, native, ocr, fmt="docx"):
        return "\n\n".join(pipeline.merge(fmt, native, ocr))

    def test_a_paragraph_joined_in_print_is_a_reread(self):
        a, b = "The harbour opens at nine every morning", "and closes when the last ferry has left"
        out = self.merge([f"# Port\n\n{a}\n\n{b}\n\nEnd."], [f"Port\n\n{a} {b}\n\nEnd."])
        self.assertEqual(out.count("last ferry"), 1)

    def test_a_different_number_is_new_text(self):
        line = "The harbour opens at 9 every morning"
        token = core.document_scope([line])
        try:
            self.assertTrue(core._reread("The harbuor opens at 9 every morning", []))
            self.assertFalse(core._reread("The harbour opens at 7 every morning", [core.norm(line)]))
        finally:
            core._DOCUMENT.reset(token)

    def test_running_line_is_dropped_but_a_single_new_line_stays(self):
        native = [f"# Part {c}\n\nBody of chapter {c}" for c in "ABCD"]
        ocr = [f"## DRAFTT\n\n{p}" for p in native]
        ocr[1] += "\n\nUnseen remark"
        out = self.merge(native, ocr)
        self.assertNotIn("DRAFTT", out)
        self.assertIn("Unseen remark", out)

    def test_native_checkbox_mark_is_not_rewritten(self):
        out = self.merge(["Pick one\n\n☐ Ferry pass"],
                         ["Pick one\n\n<checkbox_unselected>Ferry pass</checkbox_unselected>"])
        self.assertTrue(out.endswith("☐ Ferry pass"))

    def test_empty_native_page_keeps_only_new_text(self):
        line = "The harbour opens at nine every morning"
        _, page = pipeline.merge("odt", [line, ""], [line, line + "\n\nUnseen remark\n\n<page_number>2</page_number>"])
        self.assertEqual(page, "Unseen remark")

    def test_new_text_beside_a_figure_goes_inside(self):
        out = self.merge([f"Intro text\n\n{SLOT}\n\nOutro text"],
                         ['Intro text\n\n<figure data-type="chart"><picture_text>Sales</picture_text></figure>'
                          "\n\nPeak in May\n\nOutro text"])
        self.assertLess(out.index("Peak in May"), out.index("</figure>"))


class References(unittest.TestCase):
    def test_moved_chart_is_linked_only_by_a_unique_label(self):
        slot = '<figure data-kind="chart" data-src="o">Yearly contributions</figure>'
        read = '<figure data-type="chart"><picture_text>Yearly contributions</picture_text></figure>'
        one, two = pipeline._link_by_label([read, slot])
        self.assertEqual(one, "")
        self.assertIn("<picture_text>Yearly", two)
        self.assertEqual(pipeline._link_by_label([read, slot, slot]), [read, slot, slot])

    def test_label_of_an_unread_picture_is_not_body_text(self):
        info = {"warnings": []}
        page, = pipeline._preserve_unmatched([SLOT.replace("></", ">Harbour map</")], info)
        self.assertEqual(page, "<!-- atparser figure p1f1: Harbour map -->")


if __name__ == "__main__":
    unittest.main()
