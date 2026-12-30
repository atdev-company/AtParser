"""Context marks near figures."""
import re
import unittest

from atparser import docmark, slidectx

FIG = "<figure data-type=\"screenshot\">\n<picture_text>server:\n\n# port of the service\n\nport: 80\n%s</picture_text>\n</figure>"


def inside(md):
    return [f for f in re.findall(r"<figure\b.*?</figure>", md, re.S) if "<!-- document" in f]


class Figures(unittest.TestCase):
    parts = [("", "Handbook \u00b7 IT Office", ["Handbook"])]

    def test_comment_line_of_a_code_picture(self):
        md = "# Handbook\n\nIT Office\n\n## Setup\n\nText.\n\n" + FIG % "" + "\n\n## Use\n\nMore text."
        out = docmark.put([(1, md)], self.parts)[0][1]
        self.assertEqual(inside(out), [])
        self.assertEqual(out.count("<!-- document: "), 2)
        self.assertEqual(re.sub(r"\n*<!-- document: [^\n]* -->\n?", "", out).replace("\n", ""), md.replace("\n", ""))

    def test_long_picture_text(self):
        md = "# Handbook\n\n## Setup\n\n" + "Running text of the section. " * 60 + "\n\n" + FIG % ("a line of the picture that goes on\n\n" * 80) + "\n\n" + "Text after the picture.\n\n" * 40
        out = docmark.put([(1, md)], self.parts)[0][1]
        self.assertEqual(inside(out), [])
        self.assertGreater(out.count("<!-- document: "), 1)

    def test_a_tag_that_is_only_named(self):
        md = "# Handbook\n\n## Tags\n\nA picture is written as `<figure ...>` and a grid as `<table>`.\n\n## Use\n\n" + "Running text of the section. " * 60 + "\n\n" + "More text.\n\n" * 40
        md += FIG % "" + "\n\n## End\n\nThe last words."
        out = docmark.put([(1, md)], self.parts)[0][1]
        self.assertEqual(inside(out[out.index("<figure data-type"):]), [])
        for head in ("## Tags", "## Use", "## End"):
            self.assertRegex(out, head + r"\n\n<!-- document: ")
        self.assertGreater(out.count("<!-- document: "), 3)

    def test_picture_data_is_no_text(self):
        md = "# Handbook\n\n## Setup\n\n" + "\n\n".join("Text number %d of the section.\n\n<figure data-kind=\"image\" data-src=\"%%s\"></figure>" % i for i in range(12)) + "\n\nThe end."
        short, long = md.replace("%s", "html:image/1"), md.replace("%s", "data:image/png;base64," + "iVBORw0KGgo" * 900)
        a, b = (docmark.put([(1, m)], self.parts)[0][1] for m in (short, long))
        self.assertEqual(a.count("<!-- document: "), 1)
        self.assertEqual(re.sub(r"data:image[^\"]*", "html:image/1", b), a)

    def test_a_footnote_stays_with_its_table(self):
        table = "<table border=1><tr><th>Item</th><th>Price</th></tr>" + "<tr><td>Bread of the house</td><td>2.40</td></tr>" * 60 + "</table>"
        md = "# Handbook\n\n## Prices\n\nThe list of this year.\n\n" + table + "\n\n<footnote>Prices with tax.</footnote>\n\n" + "Text after the table.\n\n" * 5
        out = docmark.put([(1, md)], self.parts)[0][1]
        self.assertIn("</table>\n\n<footnote>Prices with tax.</footnote>\n\n<!-- document: ", out)

    def test_slides(self):
        md = "# Setup\n\n" + FIG % ""
        out = slidectx.put([(1, "# Cover"), (2, md)], "<!-- document: Cover -->")
        self.assertEqual(inside(out[1][1]), [])
        self.assertEqual(out[1][1].count("<!-- document: "), 1)

    def test_a_heading_inside_a_table_cell_gets_no_mark(self):
        cell = '<table><tr><td><figure data-kind="image"></figure>\n\n# Opening hours\n\nMonday to Friday</td></tr></table>'
        out = docmark.put([(1, "# Report\n\nText of it.\n\n" + cell + "\n\n## Costs\n\nMore text.\n")], [("", "Harbour", [])])[0][1]
        self.assertIn(cell, out)
        self.assertEqual(out.count("<!-- document: Harbour -->"), 2)
        named = "# Report\n\nIt opens with `<table>`.\n\n## Costs\n\nIt ends with `</table>`.\n\n" + cell
        self.assertEqual(docmark.put([(1, named)], [("", "Harbour", [])])[0][1].count("<!-- document: Harbour -->"), 2)


if __name__ == "__main__":
    unittest.main()
