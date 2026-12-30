"""Tables in headers and footers."""
import io
import tempfile
import unittest
import zipfile
from pathlib import Path

from atparser.formats import docx
from atparser.mdapi import to_markdown

W = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"'
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
TERMS = "You may copy all or parts of this document for educational purposes."


def par(text):
    return f"<w:p><w:r><w:t>{text}</w:t></w:r></w:p>"


def table(*cells):
    return "<w:tbl><w:tr>" + "".join("<w:tc>" + "".join(map(par, c)) + "</w:tc>" for c in cells) + "</w:tr></w:tbl>" + par("")


def package(*footers, last=""):
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w") as z:
        z.writestr("[Content_Types].xml", '<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"/>')
        z.writestr("_rels/.rels", f'<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="{REL}/officeDocument" Target="word/document.xml"/></Relationships>')
        z.writestr("word/_rels/document.xml.rels", '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
                   + "".join(f'<Relationship Id="f{n}" Type="{REL}/footer" Target="footer{n}.xml"/>' for n in range(len(footers))) + "</Relationships>")
        for n, body in enumerate(footers):
            z.writestr(f"word/footer{n}.xml", f"<w:ftr {W}>{body}</w:ftr>")
        z.writestr("word/document.xml", f"<w:document {W}><w:body>{par('The first paragraph of the text, which is long enough.')}{par('The second paragraph of the text.')}{last}<w:sectPr>"
                   + "".join(f'<w:footerReference w:type="{t}" r:id="f{n}"/>' for n, t in enumerate(("default", "first", "even")[:len(footers)])) + "<w:titlePg/></w:sectPr></w:body></w:document>")
    return out.getvalue()


def markdown(*footers, legacy=True, last=""):
    with tempfile.TemporaryDirectory() as t:
        path = Path(t) / "a.docx"
        path.write_bytes(package(*footers, last=last))
        docx._LEGACY_DOC[0] = legacy
        try:
            return to_markdown(str(path))
        finally:
            docx._LEGACY_DOC[0] = False


class FooterTables(unittest.TestCase):
    def test_an_imprint_is_kept_behind_the_text(self):
        md = markdown(table([TERMS, "This text is available at example.org for everybody."], ["Maple Buildings", "No. 12"]))
        order = [md.index(v) for v in ("second paragraph", TERMS, "This text is available", "Maple Buildings", "No. 12")]
        self.assertEqual(order, sorted(order))

    def test_the_lines_around_stay_what_they_are(self):
        bold = lambda text, size: f'<w:p><w:r><w:rPr><w:b/><w:sz w:val="{2 * size}"/></w:rPr><w:t>{text}</w:t></w:r></w:p>'  # noqa: E731
        last = bold("Key findings", 16) + par("The office checked all entrances in spring and replaced the worn parts before the season.") + bold("Main report published in January", 11)
        for footers in ((), (table([TERMS, "This text is available at example.org for everybody."], ["Maple Buildings", "No. 12"]),)):
            self.assertEqual([x for x in markdown(*footers, last=last).split("\n") if x.startswith("#")], ["# Key findings"])

    def test_only_in_a_doc(self):
        self.assertNotIn(TERMS, markdown(table([TERMS], ["Maple Buildings"]), legacy=False))

    def test_labels_and_page_numbers_stay_out(self):
        md = markdown(table(["Harbour Works Ltd.", "Doc. No. 77"], ["Page 1 of 3"], ["Copyright 2020 by the owner, all of it is reserved for them."]))
        self.assertNotIn("Harbour", md)

    def test_another_version_of_the_same_table_is_said_once(self):
        md = markdown(table([TERMS, "Maple Buildings", "No. 12"]), table([TERMS, "Maple Buildings", "No. 13"]))
        self.assertEqual((md.count(TERMS), "No. 12" in md, "No. 13" in md), (1, True, False))


if __name__ == "__main__":
    unittest.main()
