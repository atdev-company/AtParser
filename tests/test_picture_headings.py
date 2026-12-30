"""Headings inside picture text."""
import unittest
from io import BytesIO

from PIL import Image

from atparser.mopd import core, pipeline

PROSE = "Bring your ticket to the gate at least ten minutes before the ferry leaves."
RECEIPT = ["# Corner Shop", *[f"Line {i} of the printed receipt" for i in range(10)], "<table><tr><td>Tea</td><td>3</td></tr></table>"]


def parts(*blocks):
    return core.blocks("\n\n".join(blocks))


class DocumentLike(unittest.TestCase):
    def test_a_page_of_many_short_lines_is_a_document(self):
        text = "\n".join(f"Line {i} of the printed receipt" for i in range(10))
        self.assertTrue(core.document_like(parts("# Corner Shop", text)))
        self.assertTrue(core.document_like(parts(*RECEIPT)))

    def test_a_few_short_labels_are_a_poster(self):
        self.assertFalse(core.document_like(parts("# Certificate", "Awarded to\nJane Roe\n2026")))
        self.assertFalse(core.document_like(parts("# Menu", "Tea 3\nCake 5", "Open daily")))

    def test_prose_and_tables_are_documents(self):
        self.assertTrue(core.document_like(parts("# Notice", PROSE)))
        self.assertTrue(core.document_like(parts("<table><tr><td>Station</td><td>Departure</td></tr><tr><td>Harbour</td><td>09:00</td></tr></table>", "Note")))


class PictureMarkdown(unittest.TestCase):
    def test_a_table_picture_has_no_section_titles(self):
        out = core.picture_markdown(parts("# October 2026", "<table><tr><td>1</td><td>2</td></tr></table>"))
        self.assertEqual(out[0], "October 2026")

    def test_running_text_keeps_its_sections(self):
        out = core.picture_markdown(parts("# Notice", PROSE, "## Rules", PROSE))
        self.assertEqual([b for b in out if b.startswith("#")], ["# Notice", "## Rules"])

    def test_a_page_of_lines_keeps_its_title(self):
        self.assertEqual(core.picture_markdown(parts(*RECEIPT))[0], "# Corner Shop")

    def test_a_heading_over_check_boxes_labels_the_options(self):
        boxes = "<checkbox_selected>New card</checkbox_selected> <checkbox_unselected>Renewal</checkbox_unselected>"
        out = core.picture_markdown(parts("# Application form", PROSE, "## Request", boxes, "## Remarks", PROSE))
        self.assertEqual([b for b in out if b.startswith("#")], ["# Application form", "## Remarks"])
        self.assertIn("Request", out)


class OneReader:
    batch_size = 4

    def __init__(self, raw):
        self.raw = raw

    def read(self, images):
        return [dict(raw=self.raw, finish="stop", ntok=9, violations=[]) for _ in images]


class Resolver:
    fmt = "docx"
    duplicates = ()

    def __call__(self, attrs, n):
        buf = BytesIO()
        Image.new("RGB", (8, 8), "white").save(buf, "PNG")
        return buf.getvalue()


class PicturesOnTheirOwn(unittest.TestCase):
    NATIVE = '<figure data-kind="image" data-src="a.png"></figure>'

    def read(self, raw):
        info = {"warnings": [], "readings": []}
        page, = pipeline._pictures([self.NATIVE], Resolver(), OneReader(raw), info)
        return page

    def test_a_poster_stays_inside_its_figure_with_its_type(self):
        page = self.read('<figure data-type="certificate"><picture_text>Seal</picture_text></figure>\n\n# Certificate\n\nAwarded to Jane Roe')
        self.assertTrue(page.startswith("<figure") and page.endswith("</figure>"))
        self.assertNotIn("# Certificate", page)
        self.assertIn('data-type="certificate"', page)
        self.assertIn("Awarded to Jane Roe", page)

    def test_a_picture_with_two_charts_keeps_both_tables_and_what_is_said_of_each(self):
        chart = lambda name, n: (f'<figure data-type="chart">\n<picture_text>{name}</picture_text>\n<table><tr><td>Year</td><td>{name}</td></tr><tr><td>2024</td><td>{n}</td></tr>'
                                 f"<tr><td>2025</td><td>{n + 5}</td></tr></table>\n<picture_description>{name} rose.</picture_description>\n</figure>")
        page = self.read("# Harbour in numbers\n\n" + chart("Boats", 12) + "\n\n" + chart("Guests", 340))
        self.assertEqual((page.count("<figure"), page.count("<table")), (1, 2))
        self.assertIn("<td>2025</td><td>345</td>", page)
        self.assertIn("<picture_text>Harbour in numbers\nBoats</picture_text>\n<table", page)
        self.assertIn("<picture_description>Boats rose. Guests rose.</picture_description>", page)

    def test_a_document_page_is_written_out_after_its_figure(self):
        page = self.read('<figure data-type="other"><picture_text>Logo</picture_text></figure>\n\n# Notice\n\n' + PROSE)
        self.assertTrue(page.rstrip().endswith(PROSE))
        self.assertIn("# Notice", page)
        self.assertLess(page.index("</figure>"), page.index("# Notice"))


if __name__ == "__main__":
    unittest.main()
