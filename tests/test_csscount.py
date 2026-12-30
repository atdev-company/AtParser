"""Numbers printed by style sheets."""
import unittest
from unittest import mock

from lxml import html as LH

from atparser.formats import csscount
from atparser.formats.html import _read_html_text


def lines(css, body):
    root = LH.document_fromstring(f"<html><head><style>{css}</style></head><body>{body}</body></html>")
    count = csscount.take(root, css)
    return count, ["".join(e.itertext()) for e in root.iter("h1", "h2", "h3", "p", "caption", "figcaption", "code", "li")]


class Numbers(unittest.TestCase):
    def test_headings_of_two_levels(self):
        css = ("body{counter-reset:h2} h2{counter-reset:h3} h2::before{counter-increment:h2;content:counter(h2) '. '} "
               "h3:before{counter-increment:h3;content:counter(h2) '.' counter(h3)}")
        self.assertEqual(lines(css, "<h1>T</h1><h2>A</h2><h3>a</h3><h3>b</h3><h2>B</h2><h3>c</h3><p>text</p>"),
                         (5, ["T", "1. A", "1.1 a", "1.2 b", "2. B", "2.1 c", "text"]))

    def test_what_is_not_displayed_does_not_count(self):
        css = ":root{counter-reset:n} .off{display:none} h2::before{counter-increment:n;content:counter(n) '. '}"
        self.assertEqual(lines(css, '<h2>A</h2><h2 class="off">x</h2><h2 style="display:none">y</h2><h2><a>B</a></h2>'), (2, ["1. A", "x", "y", "2. B"]))

    def test_a_reset_starts_again_and_nested_counters_are_joined(self):
        css = "section{counter-reset:s} h2::before{counter-increment:s;content:counter(s) ' '}"
        self.assertEqual(lines(css, "<section><h2>A</h2><h2>B</h2></section><section><h2>C</h2></section>"), (3, ["1 A", "2 B", "1 C"]))
        css = "div{counter-reset:s} h2{counter-increment:s} h2::before{content:counters(s, '.') ' '}"
        self.assertEqual(lines(css, "<div><h2>A</h2><div><h2>a</h2><h2>b</h2></div><h2>B</h2></div>"), (4, ["1 A", "1.1 a", "1.2 b", "2 B"]))

    def test_words_and_styles_of_a_label(self):
        css = "body{counter-reset:f} figcaption::before{counter-increment:f;content:'Figure ' counter(f, upper-roman) ': '}"
        self.assertEqual(lines(css, "<figure><figcaption>one</figcaption></figure><figure><figcaption>two</figcaption></figure>"), (2, ["Figure I: one", "Figure II: two"]))
        self.assertEqual([csscount._written(n, s) for n, s in ((3, "lower-alpha"), (28, "upper-latin"), (14, "lower-roman"), (7, "decimal-leading-zero"), (2, "hangul"), (0, None))],
                         ["c", "AB", "xiv", "07", "나", "0"])
        self.assertEqual(lines("body{counter-reset:c} p.c{counter-increment:c} p.c::before{content:'제' counter(c) '조'}", '<p class="c">목적</p><p>본문</p>'), (1, ["제1조 목적", "본문"]))

    def test_lines_of_a_listing_items_and_marks_stay(self):
        css = "pre{counter-reset:l} code::before,p::before{counter-increment:l;content:counter(l)}"
        self.assertEqual(lines(css, "<pre><code>x</code><code>y</code></pre><p>z</p>"), (0, ["z", "x", "y"][1:] + ["z"]))
        self.assertEqual(lines("li::before{counter-increment:l;content:counter(l) '. '}", "<ul><li>x</li></ul>"), (0, ["x"]))
        self.assertEqual(lines("h2::before{content:'\\e901'}", "<h2>A</h2>"), (0, ["A"]))

    def test_a_counter_that_is_not_understood_leaves_the_page_alone(self):
        self.assertEqual(lines("h2:first-child{counter-reset:a 4} h2::before{counter-increment:a;content:counter(a)}", "<h2>A</h2><h2>B</h2>"), (0, ["A", "B"]))

    def test_the_heading_of_the_markdown_has_its_number(self):
        page = ("<html><head><style>body{counter-reset:h2} h2::before{counter-increment:h2;content:counter(h2) '. '} @media print{h2::before{content:'x'}}</style></head><body><h1>Report</h1>"
                "<h2>Background</h2><p>A paragraph with some words in it.</p><h2>Results</h2><p>Another paragraph with words.</p></body></html>")
        heads = lambda: [b["text"] for b in _read_html_text(page)[0] if b.get("t") == "p" and b.get("outline")]  # noqa: E731
        self.assertEqual(heads(), ["Report", "1. Background", "2. Results"])
        with mock.patch.dict("os.environ", ATPARSER_HCONV="-html_countnum"):
            self.assertEqual(heads(), ["Report", "Background", "Results"])


if __name__ == "__main__":
    unittest.main()
