"""Nested lists keep their nesting in CommonMark; damaged files are reported."""
import contextlib
import io
import os
import sys
import tempfile
import unittest
import warnings
import zipfile

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from markdown_it import MarkdownIt  # noqa: E402

from atparser import to_markdown  # noqa: E402
from atparser.listnest import nest  # noqa: E402

DOCX = ('<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>%s</w:body></w:document>'
        % "".join("<w:p><w:r><w:t>Line %d of the report.</w:t></w:r></w:p>" % i for i in range(300)))
TYPES = ('<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package'
         '.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxml'
         'formats-officedocument.wordprocessingml.document.main+xml"/></Types>')
RELS = ('<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/'
        'officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>')


def shape(md):
    return "".join(t.type[0] + t.type[-5] for t in MarkdownIt().parse(md) if "list" in t.type)


class Nested(unittest.TestCase):
    def test_child_of_a_numbered_item(self):
        self.assertEqual(nest("1. a\n  - b\n    - c\n2. d"), "1. a\n   - b\n     - c\n2. d")
        self.assertEqual(nest("10. a\n  - b"), "10. a\n    - b")

    def test_bullets_stay_as_they_are(self):
        t = "- a\n  - b\n    - c\n- d"
        self.assertEqual(nest(t), t)

    def test_right_text_is_not_changed_again(self):
        t = nest("1. a\n  1. b\n    - c\n12. d\n  - e")
        self.assertEqual(nest(t), t)

    def test_code_and_tables_are_left_alone(self):
        for t in ("```\n1. a\n  - b\n```", "<table>\n<tr><td>1. a\n1. a\n  - b</td></tr>\n</table>"):
            self.assertEqual(nest(t), t)

    def test_a_paragraph_line_does_not_open_a_list(self):
        t = "text\n10. a\n  - b"
        self.assertEqual(nest(t), t)

    def test_html_document(self):
        with tempfile.TemporaryDirectory() as d:
            p = os.path.join(d, "a.html")
            with open(p, "w") as f:
                f.write("<html><body><p>Steps</p><ol><li>One<ul><li>a<ul><li>b</li></ul></li></ul></li><li>Two</li></ol></body></html>")
            md = to_markdown(p)
            self.assertIn("1. One\n   - a\n     - b\n2. Two", md)
            self.assertEqual(shape(md), shape("1. x\n   - x\n     - x\n2. x"))


class Damaged(unittest.TestCase):
    def test_cut_docx(self):
        from atparser import __main__ as cli
        with tempfile.TemporaryDirectory() as d:
            whole, cut = os.path.join(d, "a.docx"), os.path.join(d, "b.docx")
            with zipfile.ZipFile(whole, "w", zipfile.ZIP_DEFLATED) as z:
                for n, x in (("[Content_Types].xml", TYPES), ("_rels/.rels", RELS), ("word/document.xml", DOCX)):
                    z.writestr(n, x)
            with open(whole, "rb") as f:
                data = f.read()
            with open(cut, "wb") as f:
                f.write(data[:-200])
            for path, said in ((whole, False), (cut, True)):
                with warnings.catch_warnings(record=True) as w:
                    warnings.simplefilter("always")
                    self.assertIn("Line 0 of the report.", to_markdown(path))
                self.assertEqual(any("incomplete" in str(x.message) for x in w), said)
                err, argv = io.StringIO(), sys.argv
                sys.argv = ["atparser", path, d]
                try:
                    with contextlib.redirect_stderr(err), contextlib.redirect_stdout(io.StringIO()):
                        cli.main()
                finally:
                    sys.argv = argv
                self.assertEqual("incomplete" in err.getvalue(), said)


if __name__ == "__main__":
    unittest.main()
