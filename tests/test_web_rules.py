"""Reading rules for web content."""
from unittest import mock
import io
import os
import shutil
import sys
import tempfile
import unittest
import zipfile
from email.message import EmailMessage

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from atparser.convert import convert  # noqa: E402


_HTML_TABLES = mock.patch.dict(os.environ, ATPARSER_TABLE_FORMAT="html")


def setUpModule():
    _HTML_TABLES.start()


def tearDownModule():
    _HTML_TABLES.stop()


def conv(data, ext):
    d = tempfile.mkdtemp()
    try:
        p = os.path.join(d, "x" + ext)
        with open(p, "wb") as f:
            f.write(data if isinstance(data, bytes) else data.encode("utf-8"))
        convert(p, d, page_md=os.path.join(d, "p.md"), log=None)
        with open(os.path.join(d, "p.md"), encoding="utf-8") as f:
            return f.read()
    finally:
        shutil.rmtree(d, ignore_errors=True)


def page(body, head=""):
    return ('<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>Doc title</title>%s</head><body>'
            '<main><article><h1>Doc title</h1>%s</article></main></body></html>' % (head, body))


LONG = "This sentence is long enough to count as running text of the document. "


class Lists(unittest.TestCase):
    def test_ul_directly_in_ul_nests_under_previous_item(self):
        md = conv(page("<ul><li>alpha one</li><ul><li>beta two</li><li>gamma three</li></ul><li>delta four</li></ul>"), ".html")
        self.assertIn("- alpha one\n  - beta two\n  - gamma three\n- delta four", md)

    def test_list_inside_item_wrapper_is_the_items_sublist(self):
        md = conv(page('<ul><li><div class="c">alpha one<ul><li>beta two</li></ul></div></li><li><div>gamma three</div></li></ul>'), ".html")
        self.assertIn("- alpha one\n  - beta two\n- gamma three", md)

    def test_item_paragraphs_are_not_glued(self):
        md = conv(page("<ol><li><p>first part</p><p>second part</p></li><li>next item</li></ol>"), ".html")
        self.assertNotIn("first partsecond", md)
        self.assertIn("1. first part\n\n   second part\n2. next item", md)

    def test_table_inside_item_stays_a_table(self):
        md = conv(page("<ul><li>item text<figure><table><tr><th>A</th><th>B</th></tr><tr><td>1</td><td>2</td></tr></table></figure></li></ul>"), ".html")
        self.assertIn("<table>", md)
        self.assertNotIn("AB 12", md.replace("\n", " "))

    def test_ol_type_letters_are_digits(self):
        md = conv(page('<ol type="A"><li>one entry</li><li>two entry</li></ol>'), ".html")
        self.assertIn("1. one entry", md)
        self.assertNotIn("A.", md)

    def test_word_mso_list_levels(self):
        body = ("<p class=MsoListParagraph style='margin-left:36pt;text-indent:-18pt;mso-list:l0 level1 lfo1'>"
                "<span style='mso-list:Ignore'>1.</span>first item</p>"
                "<p class=MsoListParagraph style='margin-left:72pt;text-indent:-18pt;mso-list:l0 level2 lfo1'>"
                "<span style='mso-list:Ignore'>o</span>nested item</p>")
        md = conv(page(body), ".html")
        self.assertIn("1. first item\n   - nested item", md)


class Hidden(unittest.TestCase):
    def test_visibility_hidden_and_style_rules(self):
        head = "<style>.gone{display:none}.ghost{visibility:hidden}.pane{display:none}.pane.on{display:block}</style>"
        body = ('<p>visible one. %s</p><p style="visibility:hidden">secret inline</p><p class="gone">secret class</p>'
                '<p class="ghost">secret ghost</p><div class="pane on"><p>shown pane text</p></div><div class="pane"><p>second pane</p></div>' % LONG)
        md = conv(page(body, head), ".html")
        self.assertIn("visible one", md)
        self.assertNotIn("secret", md)
        self.assertIn("shown pane text", md)

    def test_fragment_link_glyph_in_heading_is_decoration(self):
        body = '<h2>Section title<a href="#sec" title="Permalink">\u00b6</a></h2><p>%s</p><h2><a href="#top">Back to top</a></h2>' % LONG
        md = conv(page(body), ".html")
        self.assertIn("## Section title\n", md)
        self.assertNotIn("\u00b6", md)

    def test_hover_only_rule_does_not_show_a_hidden_mark(self):
        head = "<style>a.permalink{visibility:hidden}h2:hover a.permalink{visibility:visible}</style>"
        body = '<h2>Section title<a class="permalink" href="#s">PILCROW</a></h2><p>%s</p>' % LONG
        md = conv(page(body, head), ".html")
        self.assertIn("## Section title", md)
        self.assertNotIn("PILCROW", md)


class Wrappers(unittest.TestCase):
    def test_figure_without_picture_is_plain_flow(self):
        md = conv(page("<figure><table><tr><th>A</th><th>B</th></tr><tr><td>1</td><td>2</td></tr></table></figure>"), ".html")
        self.assertNotIn("<figure", md)
        self.assertIn("<table>", md)

    def test_custom_element_around_a_table(self):
        md = conv(page("<my-table-wrap><table><tr><th>A</th><th>B</th></tr><tr><td>1</td><td>2</td></tr></table></my-table-wrap>"), ".html")
        self.assertIn("<table>", md)

    def test_aside_in_the_text_flow_is_content_sidebar_is_not(self):
        body = ("<p>%s</p><aside><h2>Side note</h2><p>%s</p></aside><p>%s</p>" % (LONG, LONG, LONG))
        md = conv(page(body), ".html")
        self.assertIn("## Side note", md)
        side = ("<html><body><div><main><h1>T</h1><p>%s</p></main><aside><h2>Elsewhere</h2><p>%s</p></aside></div></body></html>" % (LONG, LONG))
        self.assertNotIn("Elsewhere", conv(side, ".html"))

    def test_figcaption_of_a_picture_without_alt_is_a_paragraph(self):
        md = conv(page('<figure><img src="a.png" alt=""><figcaption>Caption line here</figcaption></figure>'), ".html")
        self.assertIn("\nCaption line here", md)

    def test_copyright_line_with_content_after_it_stays(self):
        body = "<p>%s</p><p>Copyright 2026 Someone. All rights reserved.</p><h2>More</h2><p>%s</p><table><tr><th>A</th><th>B</th></tr><tr><td>1</td><td>2</td></tr></table>" % (LONG * 3, LONG)
        md = conv(page(body), ".html")
        self.assertIn("All rights reserved", md)

    def test_double_br_is_a_paragraph_break(self):
        md = conv(page("<div>first block of text.<br><br>second block of text.<br>same paragraph continues.</div>"), ".html")
        self.assertIn("first block of text.\n\nsecond block of text. same paragraph continues.", md)


class Headings(unittest.TestCase):
    def test_authored_levels_are_kept(self):
        md = conv(page("<h3>Third level</h3><p>%s</p><h2>Second level</h2><p>%s</p>" % (LONG, LONG)), ".html")
        self.assertIn("### Third level", md)
        self.assertIn("## Second level", md)

    def test_header_under_body_with_the_page_heading(self):
        html = "<html><head><title>Site | Page</title></head><body><header><h1>The page heading</h1></header><h2>Part</h2><p>%s</p></body></html>" % LONG
        self.assertIn("# The page heading", conv(html, ".html"))

    def test_dt_is_a_term_not_a_heading(self):
        md = conv(page("<dl><dt>Observation</dt><dd>looking carefully</dd></dl>"), ".html")
        self.assertNotIn("#### Observation", md)
        self.assertIn("Observation", md)

    def test_ampersand_stays_literal(self):
        self.assertIn("Q&A", conv(page("<p>Q&amp;A is open. %s</p>" % LONG), ".html"))

    def test_blockquote_is_a_quote(self):
        md = conv(page("<blockquote><p>quoted words here</p></blockquote>"), ".html")
        self.assertIn("> quoted words here", md)


class Tables(unittest.TestCase):
    def test_bordered_grid_with_heading_in_a_cell_is_data(self):
        msg = EmailMessage()
        msg["Subject"] = "Grid mail"
        msg["From"] = "a@example.org"
        msg["To"] = "b@example.org"
        msg.set_content("plain")
        msg.add_alternative("<html><body><p>hello there</p><table border='1'><tr><td><b>Name</b></td><td><b>Qty</b></td></tr>"
                            "<tr><td><h4>Apple</h4></td><td>3</td></tr><tr><td>Pear</td><td>4</td></tr></table></body></html>", subtype="html")
        md = conv(msg.as_bytes(), ".eml")
        self.assertIn("<table>", md)


class Mail(unittest.TestCase):
    def test_plain_quote_and_dt(self):
        msg = EmailMessage()
        msg["Subject"] = " Re: spaced subject"
        msg["From"] = "a@example.org"
        msg["To"] = "b@example.org"
        msg.set_content("reply text\n\n> quoted line one\n>\n> quoted line two\n")
        md = conv(msg.as_bytes(), ".eml")
        self.assertIn("\n# Re: spaced subject\n", md)
        self.assertIn("> quoted line one", md)

    def test_html_levels_and_dt_in_mail(self):
        msg = EmailMessage()
        msg["Subject"] = "Levels"
        msg["From"] = "a@example.org"
        msg["To"] = "b@example.org"
        msg.set_content("plain")
        msg.add_alternative("<html><body><p>hello there</p><h3>Third</h3><p>text</p><dl><dt>Term</dt><dd>meaning</dd></dl></body></html>", subtype="html")
        md = conv(msg.as_bytes(), ".eml")
        self.assertIn("### Third", md)
        self.assertNotIn("# Term", md)


def epub_bytes(chapter, nav=True, in_spine=True):
    b = io.BytesIO()
    z = zipfile.ZipFile(b, "w")
    z.writestr("mimetype", "application/epub+zip")
    z.writestr("META-INF/container.xml", '<?xml version="1.0"?><container xmlns="urn:oasis:names:tc:opendocument:xmlns:container" version="1.0">'
               '<rootfiles><rootfile full-path="OEBPS/c.opf" media-type="application/oebps-package+xml"/></rootfiles></container>')
    spine = ('<itemref idref="nav"/>' if in_spine else "") + '<itemref idref="c1"/>'
    z.writestr("OEBPS/c.opf", '<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="i">'
               '<metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>Test book</dc:title><dc:identifier id="i">x</dc:identifier><dc:language>en</dc:language></metadata>'
               '<manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>'
               '<item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/></manifest><spine>%s</spine></package>' % spine)
    z.writestr("OEBPS/nav.xhtml", '<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>t</title></head><body>'
               '<nav epub:type="toc"><h2>Contents</h2><ol><li><a href="c1.xhtml">Chapter alpha</a></li><li><a href="c1.xhtml#x">Chapter beta</a></li>'
               '<li><a href="c1.xhtml#y">Chapter gamma</a></li></ol></nav></body></html>')
    z.writestr("OEBPS/c1.xhtml", '<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>c</title></head><body>%s</body></html>' % chapter)
    z.close()
    return b.getvalue()


class Epub(unittest.TestCase):
    CH = "<h2>Chapter alpha</h2><p>%s</p><dl><dt>Term</dt><dd>meaning</dd></dl><p><b>Bold line only</b></p><p>%s</p>" % (LONG, LONG)

    def test_nav_in_spine_is_a_page(self):
        md = conv(epub_bytes(self.CH), ".epub")
        self.assertIn("## Contents", md)
        self.assertIn("1. Chapter alpha", md)
        self.assertNotIn("](c1.xhtml", md.split("## Chapter alpha")[0])

    def test_nav_outside_the_spine_is_skipped(self):
        md = conv(epub_bytes(self.CH, in_spine=False), ".epub")
        self.assertNotIn("Contents", md)

    def test_dt_and_bold_line_are_not_headings(self):
        md = conv(epub_bytes(self.CH), ".epub")
        self.assertNotIn("# Term", md)
        self.assertNotIn("# Bold line only", md)

    def test_relative_link_between_files_kept(self):
        md = conv(epub_bytes('<h2>Chapter alpha</h2><p>See <a href="c2.xhtml">the next chapter</a> now. %s</p>' % LONG), ".epub")
        self.assertIn("[the next chapter](c2.xhtml)", md)


class Candidate(unittest.TestCase):
    def test_checkbox_state(self):
        md = conv(page('<ul><li><input type="checkbox" checked> done task</li><li><input type="checkbox"> open task</li></ul>'), ".html")
        self.assertIn("[x] done task", md)
        self.assertIn("[ ] open task", md)

    def test_indent_only_list_depth(self):
        body = ('<p style="margin-left:0pt">\u2022 top item</p><p style="margin-left:36pt">\u2022 deeper item</p><p style="margin-left:72pt">\u2022 deepest item</p>')
        md = conv(page(body), ".html")
        self.assertIn("- top item\n  - deeper item\n    - deepest item", md)


if __name__ == "__main__":
    unittest.main()
