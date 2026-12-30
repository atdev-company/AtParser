"""List depth from rendered edges."""
from unittest import mock
import os
import sys
import unittest
from email.message import EmailMessage

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from test_web_rules import LONG, conv, page  # noqa: E402


_HTML_TABLES = mock.patch.dict(os.environ, ATPARSER_TABLE_FORMAT="html")


def setUpModule():
    _HTML_TABLES.start()


def tearDownModule():
    _HTML_TABLES.stop()


def depths(md):
    out = []
    for ln in md.split("\n"):
        s = ln.lstrip(" ")
        if s[:2] == "- " or (s[:1].isdigit() and ". " in s[:5]):
            sp = len(ln) - len(s)
            out.append((sp, s))
    lv = sorted({d for d, _ in out})
    return [(lv.index(d), s.split(" ", 1)[1] if s[:2] == "- " else s.split(". ", 1)[1]) for d, s in out]


def eml(html):
    m = EmailMessage()
    m["From"], m["To"], m["Subject"], m["Date"] = "a@example.org", "b@example.org", "Hi", "Sat, 1 Jan 2028 10:00:00 +0000"
    m.set_content("plain")
    m.add_alternative("<html><body>%s</body></html>" % html, subtype="html")
    return conv(m.as_bytes(), ".eml")


class EdgeDepth(unittest.TestCase):
    def test_li_padding_and_units(self):
        md = conv(page(LONG + '<ul><li style="padding-left:0">a1</li><li style="padding-left:2em">a2</li><li style="padding-left:48px">a3</li>'
                       '<li style="padding-left:36pt">a4</li><li style="padding-left:1.27cm">a5</li></ul>'), ".html")
        self.assertEqual([d for d, _ in depths(md)], [0, 1, 2, 2, 2])

    def test_whole_list_indented_stays_level0(self):
        md = conv(page(LONG + '<ul style="margin-left:80px"><li>a</li><li>b</li></ul>'), ".html")
        self.assertEqual([d for d, _ in depths(md)], [0, 0])

    def test_indented_container_stays_level0(self):
        md = conv(page(LONG + '<div style="margin-left:3em"><div style="padding-left:2em"><ul><li>a</li><li>b</li></ul></div></div>'), ".html")
        self.assertEqual([d for d, _ in depths(md)], [0, 0])

    def test_wrapper_divs_each_add_indentation(self):
        md = conv(page(LONG + '<div style="margin-left:2rem"><ul><li>a</li></ul></div><div style="margin-left:2rem"><div style="margin-left:2rem">'
                       '<ul><li>b</li></ul></div></div><div style="margin-left:2rem"><ul><li>c</li></ul></div>'), ".html")
        self.assertEqual([d for d, _ in depths(md)], [0, 1, 0])

    def test_class_rule_and_precedence(self):
        head = "<style>.a{padding-left:20px}.b{padding-left:60px}li.b{padding-left:40px}#x{padding-left:0 !important}</style>"
        md = conv(page(LONG + '<ul><li class="a">a</li><li class="b">b</li><li class="a" id="x">c</li></ul>', head), ".html")
        self.assertEqual([d for d, _ in depths(md)], [1, 2, 0])

    def test_real_nesting_and_indent_combined(self):
        md = conv(page(LONG + '<ul><li>a<ul><li>b</li><li style="margin-left:40px">c</li></ul></li><li>d</li></ul>'), ".html")
        self.assertEqual([d for d, _ in depths(md)], [0, 1, 2, 0])

    def test_nested_with_reset_padding_ties_by_nesting(self):
        md = conv(page(LONG + '<style>ul{padding:0}</style><ul><li>a<ul><li>b</li></ul></li><li>c</li></ul>'), ".html")
        self.assertEqual([d for d, _ in depths(md)], [0, 1, 0])

    def test_glyph_paragraphs_with_hanging_indent(self):
        body = LONG + "".join('<p style="margin-left:%sem;text-indent:-1.5em">%s  item %d</p>' % (m, g, i)
                              for i, (m, g) in enumerate([(1.5, "\u2022"), (4.5, "\u203a"), (7.5, "\u00bb"), (4.5, "\u203a"), (1.5, "\u2022")]))
        md = conv(page(body), ".html")
        self.assertEqual(depths(md), [(0, "item 0"), (1, "item 1"), (2, "item 2"), (1, "item 3"), (0, "item 4")])

    def test_numbered_and_lettered_glyph_paragraphs(self):
        body = LONG + '<div style="padding-left:3em;text-indent:-1.5em">1)  first</div><div style="padding-left:6em;text-indent:-1.5em">a)  inner</div>' \
                      '<div style="padding-left:6em;text-indent:-1.5em">b)  inner two</div><div style="padding-left:3em;text-indent:-1.5em">(2)  second</div>'
        md = conv(page(body), ".html")
        self.assertEqual(depths(md), [(0, "first"), (1, "inner"), (1, "inner two"), (0, "second")])
        self.assertIn("2. inner two", md)

    def test_blank_indentation_of_marker_paragraphs(self):
        body = LONG + "<div>\u2022 top</div><div>\u00a0\u00a0\u00a0\u00a0\u2022 sub</div><div>\u2003\u2003\u2003\u2022 other</div>"
        md = conv(page(body), ".html")
        self.assertEqual(depths(md)[0][0], 0)
        self.assertEqual(len({d for d, _ in depths(md)}), 3)

    def test_plain_marker_paragraphs_without_hint_stay_paragraphs(self):
        md = conv(page(LONG + "<p>1) this is one numbered sentence in running prose that is not a list.</p>"), ".html")
        self.assertNotIn("\n1. this", md)

    def test_ol_value_attribute(self):
        md = conv(page(LONG + '<ol><li value="3" style="padding-left:0">x</li><li value="1" style="padding-left:20px">y</li></ol>'), ".html")
        self.assertIn("3. x", md)
        self.assertIn("1. y", md)

    def test_eml_body_uses_the_same_rule(self):
        md = eml('<p>Intro text.</p><ul><li style="padding-left:0">a</li><li style="padding-left:2em">b</li></ul>')
        self.assertEqual([d for d, _ in depths(md)], [0, 1])


class RuledTables(unittest.TestCase):
    def test_ruled_one_row_table_with_list_cell_is_a_table(self):
        md = conv(page(LONG + '<table border="1"><tr><td>Item</td><td><ul><li>one</li><li>two</li></ul></td></tr></table>'), ".html")
        self.assertIn("<table>", md)
        self.assertIn("one", md)

    def test_unruled_layout_table_is_unwrapped(self):
        md = conv(page(LONG + '<table border="0"><tr><td>Item</td><td><ul><li>one</li><li>two</li></ul></td></tr></table>'), ".html")
        self.assertNotIn("<table>", md)

    def test_css_border_makes_a_table_ruled_but_border0_attribute_wins(self):
        head = "<style>td{border:1px solid #ccc}</style>"
        md = conv(page(LONG + '<table><tr><td>Item</td><td><ul><li>one</li><li>two</li></ul></td></tr></table>', head), ".html")
        self.assertIn("<table>", md)
        md = conv(page(LONG + '<table border="0"><tr><td>Item</td><td><ul><li>one</li><li>two</li></ul></td></tr></table>', head), ".html")
        self.assertNotIn("<table>", md)

    def test_ruled_table_in_mail(self):
        md = eml('<p>Intro.</p><table border="1"><tr><td>Item</td><td><ul><li>one</li><li>two</li></ul></td></tr></table>')
        self.assertIn("<table>", md)

    def test_ordered_list_in_cell_has_no_numbers(self):
        md = conv(page(LONG + '<table border="1"><tr><td>Item</td><td><ol><li>one</li><li>two</li></ol></td></tr></table>'), ".html")
        self.assertIn("one", md)
        self.assertNotIn("1. one", md)


class CellMarkers(unittest.TestCase):
    def test_printed_markers_in_a_cell_stay_cell_text(self):
        md = conv(page(LONG + '<table border="1"><tr><td>Item</td><td><div>\u2022 one</div><div>\u2022 two</div></td></tr></table>'), ".html")
        self.assertIn("<table>", md)
        self.assertIn("\u2022 one", md)

    def test_word_faux_list_in_a_cell_keeps_its_markers(self):
        li = '<p class="MsoListParagraph" style="margin-left:48px;text-indent:-24px;mso-list:l0 level1 lfo1"><span style="mso-list:Ignore">\u00b7<span style="font:7pt serif">&nbsp;&nbsp;</span></span>%s</p>'
        md = conv(page(LONG + '<table border="1"><tr><td>Item</td><td>%s%s</td></tr></table>' % (li % "alpha", li % "beta")), ".html")
        self.assertIn("<table>", md)
        self.assertIn("\u00b7 alpha", md)


class AsideAndQuote(unittest.TestCase):
    def test_aside_in_cell_is_cell_content(self):
        md = conv(page(LONG + '<table border="1"><tr><td>Item</td><td><aside><ul><li>kept text</li></ul></aside></td></tr></table>'), ".html")
        self.assertIn("kept text", md)

    def test_plain_aside_in_text_flow_is_content(self):
        md = conv(page("<p>%s</p><aside><ul><li>plain item text</li></ul></aside><p>%s</p>" % (LONG, LONG)), ".html")
        self.assertIn("plain item text", md)

    def test_link_menu_aside_is_still_chrome(self):
        md = conv(page("<p>%s</p><aside><a href='/a'>Related one</a> <a href='/b'>Related two</a></aside><p>%s</p>" % (LONG, LONG)), ".html")
        self.assertNotIn("Related one", md)

    def test_list_in_blockquote_is_a_quoted_list(self):
        md = conv(page(LONG + "<blockquote><ul><li>a</li><li>b</li></ul></blockquote>"), ".html")
        self.assertIn("> - a", md)
        self.assertIn("> - b", md)


if __name__ == "__main__":
    unittest.main()
