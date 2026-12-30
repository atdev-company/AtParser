"""Document merges."""
import unittest

from atparser.mopd import core, pipeline
from atparser.mopd.documents import merge


def _table(*rows):
    return "<table>" + "".join("<tr><td>" + r + "</td></tr>" for r in rows) + "</table>"


class DocumentMergeTests(unittest.TestCase):
    def test_no_ocr_keeps_native_page_slots(self):
        pages = ["# Title\n\n1. First\n2. Second", "", "Last page\n"]
        for fmt in ("pdf", "doc", "docx", "odt", "rtf", "hwp", "hwpx"):
            with self.subTest(fmt=fmt):
                self.assertEqual(merge(fmt, pages, ["", "", ""]), pages)
                self.assertEqual(merge(fmt, [], ["First scan", ""]), ["First scan", ""])

    def test_pdf_absolute_index_replaces_broken_font_without_shifting_blank_page(self):
        native = ["# Front", "", "(cid:19)(cid:23)", "Native ending"]
        ocr = ["", "Scanned page", "Recovered line", ""]
        self.assertEqual(merge("pdf", native, ocr), [
            "# Front", "Scanned page", "Recovered line", "Native ending"
        ])

    def test_pdf_printed_margins_do_not_duplicate_untagged_text(self):
        original = "Book title\n\n# Chapter one\n\n- 5 -"
        printed = "<page_header>Book title</page_header>\n\nChapter one\n\n<page_number>- 5 -</page_number>"
        self.assertEqual(merge("pdf", [original], [printed]), [original])
        merged, _ = merge("pdf", [original, original.replace("- 5 -", "- 6 -").replace("one", "two")],
                          [printed, printed.replace("- 5 -", "- 6 -").replace("one", "two")])
        self.assertEqual(merged.count("Book title"), 1)
        self.assertEqual(merged.count("- 5 -"), 1)
        self.assertIn("# Chapter one", merged)
        self.assertIn("<page_number>- 5 -</page_number>", merged)
        self.assertIn("<page_header>Book title</page_header>", merged)

    def test_doc_recomputed_contents_references_do_not_rewrite_original(self):
        contents = "- [Overview](#overview)\n- Methods"
        for fmt in ("doc", "docx", "odt", "rtf", "hwp", "hwpx"):
            result, = pipeline.merge(fmt, [contents], ["Overview ...... 1\nMethods ....... 5"])
            self.assertEqual(result.strip(), contents)

    def test_a_line_with_a_link_is_the_same_line_in_print(self):
        native = ("See [the guide](https://example.com/very/long/path/to/a/page-of-the-guide.html?x=1&y=2) for details of the plan.\n\n"
                  "[Contact the office](mailto:office@example.com)\n\nLast line of the page")
        seen = "See the guide for details of the plan.\n\nContact the office\n\nLast line of the page"
        for fmt in ("doc", "docx", "odt", "rtf", "hwp", "hwpx", "pdf", "ppt", "pptx", "odp", "xlsx", "html", "md", "epub", "eml", "msg", "txt"):
            with self.subTest(fmt=fmt):
                self.assertEqual(pipeline.merge(fmt, [native], [seen]), [native])
        self.assertEqual(core.norm("[\ubcc4\ud45c 1](\uc81c5\uc870 \uad00\ub828)"), "\ubcc4\ud45c1\uc81c5\uc870\uad00\ub828")

    def test_docx_continued_table_does_not_repeat_automatic_header(self):
        rows = [_table("Product name", "Cereals"), _table("Fruit")]
        rendered = [rows[0], _table("Product name", "Fruit") + "\n\n<footnote>Prices include tax</footnote>"]
        combined = merge("docx", rows, rendered)
        self.assertEqual(combined[0].count("Product name"), 1)
        self.assertNotIn("Product name", combined[1])
        self.assertIn("Fruit", combined[1])
        self.assertIn("<footnote>Prices include tax</footnote>", combined[1])

    def test_odt_auto_numbering_does_not_add_a_second_heading(self):
        output, = merge("odt", ["## Sales"], ["# 4.12 Sales\n\nNew paragraph"])
        self.assertEqual(output.count("Sales"), 1)
        self.assertIn("## Sales", output)
        self.assertIn("New paragraph", output)

    def test_hwp_form_notice_lifted_out_of_spanned_grid(self):
        form = "[별지 제1호서식]"
        source = form + '\n\n<table><tr><td colspan="2">신청인</td></tr></table>'
        output, = merge("hwp", [source], [_table(form, "신청인")])
        self.assertEqual(output.count(form), 1)
        self.assertIn('colspan="2"', output)
        self.assertEqual(output.count("신청인"), 1)

    def test_hwpx_paragraph_split_at_lineseg_page_restart(self):
        p1 = "본문 문단 첫째 줄"
        p2 = "본문 문단 둘째 줄"
        pages = merge("hwpx", [p1, p2], ["", p1 + " " + p2 + "\n\n추가 그림 설명"])
        self.assertEqual(pages[0], p1)
        self.assertNotIn("첫째", pages[1])
        self.assertEqual(pages[1].count("둘째"), 1)
        self.assertIn("추가 그림 설명", pages[1])

    def test_repagination_uses_distinct_block_anchors(self):
        for fmt in ("doc", "docx", "odt", "rtf", "hwp", "hwpx"):
            with self.subTest(fmt=fmt):
                native = ["# Introduction\n\nFirst page", "# Revenue\n\nSecond page"]
                readings = ["Introduction\n\nFirst page", "Revenue\n\nChart label", "Second page"]
                a, b = merge(fmt, native, readings)
                self.assertIn("# Introduction", a)
                self.assertNotIn("Chart label", a)
                self.assertIn("# Revenue", b)
                self.assertIn("Chart label", b)
                self.assertEqual(b.count("Second page"), 1)

    def test_blank_scan_on_next_page_with_repeated_title(self):
        native = ["# Budget\n\nFirst page", ""]
        result = merge("odt", native, ["", "Budget\n\nScanned page"])
        self.assertEqual(result[0], native[0])
        self.assertIn("Scanned page", result[1])

    def test_multiple_rendered_pages_in_one_native_page(self):
        native = ["# Book\n\nFirst chapter\n\nSecond chapter"]
        printed = ["Book\n\nFirst chapter\n\nNote from scan",
                   "Second chapter\n\nAnother label"]
        page, = merge("doc", native, printed)
        self.assertIn("Note from scan", page)
        self.assertIn("Another label", page)
        self.assertEqual(page.count("Second chapter"), 1)

    def test_native_hyperlink_and_footnote_reference_survive_rendering(self):
        note = "[^1]: 참조 자료"
        source = f"[원본 보고서](https://example.org/a)[^1]\n\n{note}"
        result, = merge("docx", [source], ["원본 보고서\n\n참조 자료"])
        self.assertIn("https://example.org/a", result)
        self.assertIn(note, result)
        self.assertEqual(result.count("참조 자료"), 1)
        self.assertEqual(result.count("원본 보고서"), 1)


if __name__ == "__main__":
    unittest.main()
