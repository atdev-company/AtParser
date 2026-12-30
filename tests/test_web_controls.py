"""Controls of web pages."""
from unittest import mock
import os
import shutil
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from atparser.convert import convert  # noqa: E402

LONG = "This sentence is long enough to count as running text of the document. "
P = "<p>%s</p>" % (LONG * 2)


_HTML_TABLES = mock.patch.dict(os.environ, ATPARSER_TABLE_FORMAT="html")


def setUpModule():
    _HTML_TABLES.start()


def tearDownModule():
    _HTML_TABLES.stop()


def conv(data, ext=".html"):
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


def page(body, head="", title="Doc title"):
    return ('<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>%s</title>%s</head><body>'
            '<main><article><h1>Doc title</h1>%s</article></main></body></html>' % (title, head, body))


def heads(md):
    return [ln for ln in md.split("\n") if ln.startswith("#")]


class HeadingControls(unittest.TestCase):
    def titles(self, body):
        return heads(conv(page(body)))[1:]

    def test_edit_link_in_brackets(self):
        body = '<h2><span id="a">History</span><span class="x-editsection"><span>[</span><a href="/edit?s=1">edit</a><span>]</span></span></h2>' + P
        md = conv(page(body))
        self.assertEqual(heads(md)[1:], ["## History"])
        self.assertNotIn("edit", md)

    def test_two_links_in_one_pair_of_brackets(self):
        self.assertEqual(self.titles('<h2>History <small class="editsection">[<a href="/i?t=A&amp;action=edit&amp;section=1">edit</a> | <a href="/i?t=A&amp;veaction=edit&amp;section=1">edit source</a>]</small></h2>' + P),
                         ["## History"])

    def test_link_beside_the_title_in_the_same_box(self):
        md = conv(page('<div class="hd"><h2 id="a">History</h2><span class="editsection">[<a href="/i?action=edit&amp;section=1">edit</a>]</span></div>' + P))
        self.assertEqual(heads(md)[1:], ["## History"])
        self.assertNotIn("edit", md)

    def test_link_in_front_of_the_title(self):
        self.assertEqual(self.titles('<h2><span class="editsection">[<a href="/w?action=edit&amp;section=1">edit</a>]</span> <span>History</span></h2>' + P), ["## History"])

    def test_same_words_with_other_targets_in_a_language_without_the_word_edit(self):
        body = "".join('<h2>%s <small>[<a href="/bearbeiten?abschnitt=%d">Bearbeiten</a>]</small></h2>%s' % (t, n, P) for n, t in enumerate(("Geschichte", "Klima")))
        self.assertEqual(self.titles(body), ["## Geschichte", "## Klima"])

    def test_link_to_the_top_of_the_page(self):
        self.assertEqual(self.titles('<h2>One <a href="#top">[top]</a></h2>%s<h2>Two <a href="#top">[top]</a></h2>%s' % (P, P)), ["## One", "## Two"])

    def test_own_punctuation_of_the_title_stays(self):
        self.assertEqual(self.titles('<h2>What is it? [<a href="/edit?s=1">edit</a>]</h2>%s<h2>Mercury (planet) [<a href="/edit?s=2">edit</a>]</h2>%s' % (P, P)),
                         ["## What is it?", "## Mercury (planet)"])

    def test_a_link_that_belongs_to_the_title_stays(self):
        self.assertEqual(self.titles('<h2>How to <a href="/help/edit">edit a page</a></h2>' + P), ["## How to [edit a page](/help/edit)"])
        self.assertEqual(self.titles('<h2><a href="/edit/1">Edit rules</a></h2>' + P), ["## [Edit rules](/edit/1)"])

    def test_category_label_file_link_and_note_number_stay(self):
        cat = self.titles('<h3><a href="/c/1">[News]</a> First</h3>%s<h3><a href="/c/1">[News]</a> Second</h3>%s' % (P, P))
        self.assertTrue(all("News" in t for t in cat) and len(cat) == 2, cat)
        cat = self.titles('<h3>First <a href="/c/1">[News]</a></h3>%s<h3>Second <a href="/c/1">[News]</a></h3>%s' % (P, P))
        self.assertTrue(all("News" in t for t in cat) and len(cat) == 2, cat)
        pdf = self.titles('<h3>Report A <a href="/a.pdf">(PDF)</a></h3>%s<h3>Report B <a href="/b.pdf">(PDF)</a></h3>%s' % (P, P))
        self.assertTrue(all("PDF" in t for t in pdf), pdf)
        note = self.titles('<h2>Results <sup><a href="#c1">[1]</a></sup></h2>%s<h2>Methods <sup><a href="#c1">[1]</a></sup></h2>%s<p id="c1">[1] From the yearbook.</p>' % (P, P))
        self.assertTrue(all("[1]" in t for t in note), note)

    def test_switch(self):
        old = os.environ.get("ATPARSER_HCONV")
        os.environ["ATPARSER_HCONV"] = "-html_headctl"
        try:
            self.assertIn("edit", self.titles('<h2>History [<a href="/edit?s=1">edit</a>]</h2>' + P)[0])
        finally:
            os.environ.pop("ATPARSER_HCONV") if old is None else os.environ.__setitem__("ATPARSER_HCONV", old)


def lines(md):
    return [ln for ln in md.split("\n") if ln.strip() and ln != "# Doc title" and LONG.strip() not in ln and not ln.startswith("<!--")]


class Switch:
    def __init__(self, *names):
        self.v = ",".join("-" + n for n in names)

    def __enter__(self):
        self.old = os.environ.get("ATPARSER_HCONV")
        os.environ["ATPARSER_HCONV"] = self.v

    def __exit__(self, *a):
        os.environ.pop("ATPARSER_HCONV") if self.old is None else os.environ.__setitem__("ATPARSER_HCONV", self.old)


def bare(body, title, head=""):
    return '<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>%s</title>%s</head><body>%s</body></html>' % (title, head, body)


class PageTitle(unittest.TestCase):
    BOARD = '<div id="header"><h1><a href="/">Town hall</a></h1></div><div class="view"><h3>Water supply cut on Friday</h3>%s<p><b>1. When and where</b></p>%s<p><b>2. Questions</b></p>%s</div>' % (P, P, P)

    def test_title_in_h3_above_bold_section_lines(self):
        self.assertEqual(heads(conv(bare(self.BOARD, "Water supply cut on Friday | Notices"))), ["# Water supply cut on Friday", "## 1. When and where", "## 2. Questions"])

    def test_title_in_h2_with_sections_in_h3(self):
        body = '<div class="view"><h2>Water supply cut on Friday</h2>%s<h3>When</h3>%s<h3>Questions</h3>%s</div>' % (P, P, P)
        self.assertEqual(heads(conv(bare(body, "Notices - Water supply cut on Friday")))[0], "# Water supply cut on Friday")

    def test_first_heading_that_is_not_the_title_keeps_its_rank(self):
        body = '<div class="view"><h2>When</h2>%s<h2>Questions</h2>%s</div>' % (P, P)
        self.assertNotIn("# When", heads(conv(bare(body, "Water supply cut on Friday"))))

    def test_name_of_the_site_above_the_title(self):
        body = '<div id="header"><h1><a href="/">Oak Town</a></h1></div><div class="view"><h4>Oak Town</h4>%s<h2>News of May</h2>%s</div>' % (P, P)
        self.assertNotIn("# Oak Town", heads(conv(bare(body, "News of May - Oak Town"))))
        body = '<div id="header"><h1><a href="/">Oak Town</a></h1></div><div class="view"><h3>News of May</h3>%s<h4>Roads</h4>%s</div>' % (P, P)
        self.assertEqual(heads(conv(bare(body, "Oak Town - News of May"))), ["# News of May", "#### Roads"])

    def test_title_that_links_to_its_own_page(self):
        body = '<div id="question-header"><h1><a href="/questions/12/shelf-falls">Shelf falls</a></h1></div>%s<h2>One answer</h2>%s' % (P, P)
        self.assertEqual(heads(conv(bare(body, "wood - Shelf falls - Home Stack"))), ["# Shelf falls", "## One answer"])
        site = '<div id="header"><h1><a href="/town/">Oak Town</a></h1></div><h2>News of May</h2>%s' % (P * 2)
        self.assertNotIn("Oak Town", "".join(heads(conv(bare(site, "News of May - Oak Town")))))

    def test_title_set_as_plain_text_in_a_header_box(self):
        top = '<div id="top"><div id="project">Shelf Reference</div></div>'
        head = '<div class="header"><div class="summary"><a href="#a">Types</a> | <a href="#b">Functions</a></div><div class="title">board::cut Class</div></div>'
        body = top + '<div id="doc">' + head + '<div class="contents">%s<h2>Types</h2>%s</div></div>' % (P, P)
        self.assertEqual(heads(conv(bare(body, "Shelf Reference: board::cut Class"))), ["# board::cut Class", "## Types"])
        body = '<div id="doc"><div class="header"><div class="title">Oak Town</div></div><div class="subject">News of May</div>%s</div>' % (P * 2)
        self.assertNotIn("# Oak Town", heads(conv(bare(body, "News of May - Oak Town"))))

    def test_guessed_heading_stays_below_the_authored_one(self):
        body = self.BOARD
        self.assertEqual(heads(conv(bare(body, "Notices of the town"))), ["# Notices of the town", "### Water supply cut on Friday", "#### 1. When and where", "#### 2. Questions"])
        with Switch("webguess"):
            self.assertIn("### 1. When and where", heads(conv(bare(body, "Notices of the town"))))

    def test_switch(self):
        with Switch("html_titletop"):
            self.assertNotIn("# Water supply cut on Friday", heads(conv(bare(self.BOARD, "Water supply cut on Friday | Notices"))))


class PictureAboveTitle(unittest.TestCase):
    IMG = '<div class="gallery"><img src="/p/1.jpg" width="600" height="400" alt="Oak shelf, front view"></div>'

    def test_picture_goes_below_the_title(self):
        md = conv(bare('<main>%s<h1>Oak shelf</h1>%s</main>' % (self.IMG, P), "Oak shelf"))
        self.assertIn("Oak shelf, front view", md)
        self.assertLess(md.index("# Oak shelf"), md.index("Oak shelf, front view"))

    def test_text_above_the_title_stays_there(self):
        md = conv(bare('<main><p>Special offer of the week in our garden shop.</p>%s<h1>Oak shelf</h1>%s</main>' % (self.IMG, P), "Oak shelf"))
        self.assertLess(md.index("Special offer"), md.index("# Oak shelf"))

    def test_switch(self):
        with Switch("html_toppic"):
            md = conv(bare('<main>%s<h1>Oak shelf</h1>%s</main>' % (self.IMG, P), "Oak shelf"))
        self.assertLess(md.index("Oak shelf, front view"), md.index("# Oak shelf"))


class Furniture(unittest.TestCase):
    TEXT = "<p>%s</p>" % (LONG * 4)
    PARTS = '<h2 id="a">First long section name</h2>%s<h2 id="b">Second long section name</h2>%s' % (P, P)
    LINKS = '<ul><li><a href="#a">First long section name</a></li><li><a href="#b">Second long section name</a></li></ul>'

    def out(self, body):
        return lines(conv(page(body)))

    def test_contents_list_declared_by_role(self):
        toc = '<div id="toc" role="navigation"><div><h2>Contents</h2></div>%s</div>' % self.LINKS
        self.assertEqual(self.out(self.TEXT + toc + self.PARTS), ["## First long section name", "## Second long section name"])
        with Switch("html_landmark"):
            self.assertIn("## Contents", self.out(self.TEXT + toc + self.PARTS))

    def test_title_of_a_menu_goes_with_the_menu(self):
        self.assertEqual(self.out(self.TEXT + "<h2>Contents</h2><nav>%s</nav>" % self.LINKS + self.PARTS), ["## First long section name", "## Second long section name"])
        short = '<aside class="rel"><h3>Seen too</h3><ul><li><a href="/p/1">Shelf</a></li><li><a href="/p/2">Kettle</a></li><li><a href="/p/3">Bag</a></li></ul></aside>'
        self.assertEqual(self.out(self.TEXT + short), [])
        with Switch("html_emptied"):
            self.assertEqual(self.out(self.TEXT + short), ["### Seen too"])

    def test_what_follows_the_menu_is_furniture_too(self):
        share = '<h3>Share this</h3><ul class="share"><li><a href="https://a.example/x">Site A</a></li><li><a href="https://b.example/x">Site B</a></li></ul><nav><a href="/p/1">Older record</a></nav>'
        self.assertEqual(self.out(self.TEXT + share), [])

    def test_title_with_text_of_its_own_stays(self):
        self.assertIn("## Contents", self.out(self.TEXT + "<h2>Contents</h2><p>What this page tells about the matter.</p><nav>%s</nav>" % self.LINKS + self.PARTS))

    def test_parts_that_are_not_for_paper(self):
        self.assertEqual(self.out('<div class="noprint">Slogan of the site</div>' + self.TEXT + '<div class="d-print-none"><a href="/x">Tools of the page</a></div>'), [])
        self.assertEqual(self.out(self.TEXT + '<div class="no-print"><h2>Real part</h2>%s</div>' % P), ["## Real part"])

    def test_parts_that_are_only_for_paper(self):
        self.assertEqual(self.out(self.TEXT + '<div class="printfooter">Retrieved from "https://example.org/w/index.php?title=Oak"</div><div class="d-none d-print-block">Printed copy</div>'), [])
        self.assertEqual(self.out('<div class="print-only">%s</div>' % self.TEXT.replace(LONG.strip(), "Kept text.")), ["Kept text. Kept text. Kept text. Kept text."])

    def test_way_to_the_neighbour_records(self):
        ul = '<ul class="pn"><li>Previous: <a href="?n=354">Another record of the board</a></li><li>Next: <a href="?n=356">One more record</a></li></ul>'
        tb = '<table><tr><th>Before</th><td><a href="/v.do?seq=354&amp;b=1">Another record of the board</a></td></tr><tr><th>After</th><td><a href="/v.do?seq=356&amp;b=1">One more record</a></td></tr></table>'
        self.assertEqual(self.out(self.TEXT + ul), [])
        self.assertEqual(self.out(self.TEXT + tb), [])
        with Switch("html_webtail"):
            self.assertEqual(len(self.out(self.TEXT + ul)), 2)

    def test_two_links_that_do_not_lead_around_this_page_stay(self):
        row = '<tr><th>%s</th><td><a href="/form/%d">%s</a></td></tr>'
        two = "<table>" + row % ("Form A", 1, "Application for a place") + row % ("Form B", 2, "Cancellation of a place") + "</table>"
        self.assertTrue(any("Cancellation of a place" in x for x in self.out(self.TEXT + two)))

    def test_box_of_category_links(self):
        self.assertEqual(self.out(self.TEXT + '<div class="catlinks"><a href="/cat">Categories</a>: <ul><li><a href="/1/">Lighthouses</a></li><li><a href="/2/">Buildings of the coast</a></li></ul></div>'), [])

    def test_lists_of_links_that_are_text_stay(self):
        see = '<ul><li><a href="/w/first">First subject of the list</a></li><li><a href="/w/second">Second subject of the list</a></li></ul>'
        self.assertEqual(len(self.out(self.TEXT + "<h2>See also</h2>" + see)), 3)
        self.assertEqual(len(self.out(self.TEXT + see)), 2)
        self.assertEqual(len(self.out(self.TEXT + '<div class="file-links"><a href="/f/a.pdf">Notice.pdf</a> <a href="/f/b.pdf">Form.pdf</a></div>')), 1)
        self.assertEqual(len(self.out(self.TEXT + '<p>Source: <a href="https://example.org/x">Statistics office</a></p>')), 1)

    def test_small_form_and_form_to_fill_in(self):
        self.assertEqual(self.out(self.TEXT + '<form action="/cart"><label>Q <select><option>1</option></select></label> <button>Add</button></form>' + P), [])
        self.assertEqual(self.out(self.TEXT + '<form><fieldset><legend>Was this page helpful?</legend><button>Yes</button><button>No</button></fieldset></form>' + P), [])
        self.assertEqual(self.out(self.TEXT + '<section><h3>Sign up</h3><form><label>Email <input type="email"></label><button>Go</button></form></section><h2>Next</h2>' + P), ["## Next"])
        self.assertEqual(self.out('<h2>Search the archive</h2><form><label>Word <input type="text"></label><button>Go</button></form>' + self.TEXT), ["## Search the archive"])
        self.assertEqual(self.out(self.TEXT + '<div class="tabs"><label for="a">Linux</label><label for="b">Windows</label></div>' + P), ["Linux Windows"])
        big = "".join('<p><label>%s <input type="text"></label></p>' % x for x in ("Name", "Phone", "Address", "Date of birth"))
        self.assertEqual(self.out(self.TEXT + "<form>%s<button>Send</button></form>" % big), ["Name", "Phone", "Address", "Date of birth"])

    def test_way_to_the_top(self):
        up = '<div><a href="#">Up</a></div>'
        self.assertEqual(self.out(self.TEXT + '<p><a href="#top">Back to top</a></p><h2>Next</h2>' + P + up + "<h2>More</h2>" + P + up), ["## Next", "## More"])
        self.assertEqual(self.out(self.TEXT + '<p><a href="#">Programme of the day</a></p>'), ["Programme of the day"])


class Code(unittest.TestCase):
    CODE = '<pre><code class="language-bash"># first comment\n./install.sh --prefix /opt\n\n- not a list\n</code></pre>'
    FENCE = ["```bash", "# first comment", "./install.sh --prefix /opt", "- not a list", "```"]

    def test_code_is_a_code_block(self):
        md = conv(page(P + self.CODE + P))
        self.assertIn("\n".join(("```bash", "# first comment", "./install.sh --prefix /opt", "", "- not a list", "```")), md)
        with Switch("html_prefence"):
            self.assertNotIn("```", conv(page(P + self.CODE + P)))

    def test_code_in_a_list_item_and_in_a_quotation(self):
        self.assertEqual(lines(conv(page("<ol><li><p>Run this:</p>%s</li><li>Then wait</li></ol>" % self.CODE))), ["1. Run this:"] + ["   " + x for x in self.FENCE] + ["2. Then wait"])
        self.assertIn("> # first comment", lines(conv(page("<blockquote><p>He wrote:</p>%s</blockquote>" % self.CODE))))

    def test_backticks_inside(self):
        self.assertIn("````\ntext\n```\ninner\n```\n````", conv(page(P + "<pre><code>text\n```\ninner\n```</code></pre>")))

    def test_running_text_with_line_ends_is_no_code(self):
        md = conv(page(P + "<pre>This letter was typed with line ends of its own, as many\nold pages did, and every line of it is part of a sentence\nthat goes on in the next one. It is no code at all.</pre>"))
        self.assertNotIn("```", md)
        text = "Visitors of the public garden must follow all of the above\nclosing hours, these rules about dogs and the following\nrequests on the boards and other signs placed at the gates."
        self.assertNotIn("```", conv(page(P + '<div class="highlight-none"><pre>%s</pre></div>' % text)))
        self.assertIn("```", conv(page(P + '<div class="highlight-none"><pre>key = value\nother = 3</pre></div>')))

    def test_block_without_a_declaration_is_judged_by_its_text(self):
        for t in ("name = value\nretry = 3", "# \uc124\uce58\n./install.sh --prefix /opt", "void mil_concat (mil_State *L, int n);", "name        amount     note\nrooms       12         ok", "import os\nimport sys"):
            self.assertIn("```\n" + t + "\n```", conv(page(P + "<pre>%s</pre>" % t)))
        for t in ("1. \uc77c\uc2dc: 2024. 1. 5. 14:00\n2. \uc7a5\uc18c: \uc2dc\uccad \ub300\ud68c\uc758\uc2e4\n3. \ubb38\uc758: 02-000-0012", "Date: 5 January\nPlace: City Hall\nPlease bring your card"):
            md = conv(page(P + "<pre>%s</pre>" % t))
            self.assertNotIn("```", md)
            self.assertIn(t.split("\n")[1], md)

    def test_listing_as_it_is_shown(self):
        want = "import os\n# check\nprint(1)"
        spans = '<span class="token keyword">import</span> os%s<span class="token comment"># check</span>%sprint(1)'
        br = '<div class="box"><pre class="language-python"><code>%s</code></pre><button>Copy</button></div>' % (spans % ("<br>", "<br>"))
        self.assertIn("```python\n" + want + "\n```", conv(page(P + br)))
        num = '<div class="highlight"><pre><span class="linenos">1</span>import os\n<span class="linenos">2</span># check\n<span class="linenos">3</span>print(1)\n</pre></div>'
        self.assertIn("```\n" + want + "\n```", conv(page(P + num)))
        tab = '<table class="t"><tr><td class="gutter"><pre>1\n2\n3</pre></td><td><pre><code>%s</code></pre></td></tr></table>' % want
        self.assertIn("```\n" + want + "\n```", conv(page(P + tab)))
        two = conv(page(P + "<table><tr><td><pre>1\n2</pre></td><td>Some text beside it</td></tr></table>"))
        self.assertIn("Some text beside it", two)

    def test_listing_of_one_box_per_line(self):
        line = '<div class="line"><span class="lineno">%5d</span>\u00a0%s</div>'
        body = '<div class="fragment">' + "".join(line % (k + 1, t) for k, t in enumerate((
            '<span class="comment">// two boards</span>', '<span class="keywordtype">int</span> n = 2;', "\u00a0", "  cut(n);"))) + \
            '<div class="tip"><b>cut</b> cuts boards</div></div>'
        self.assertIn("```\n// two boards\nint n = 2;\n\n  cut(n);\n```", conv(page(P + body)))
        poem = '<div class="line-block"><div class="line">The wood is dry,</div><div class="line">the saw is keen;</div></div>'
        self.assertNotIn("```", conv(page(P + poem)))

    def test_titles_inside_a_listing(self):
        body = "<pre>\n<h2>NAME</h2>\n       oaksaw - cuts oak planks\n\n<b><h2>SYNOPSIS</h2></b>\n       <b>oaksaw</b> [-a] [-b width] file ...\n</pre>"
        md = conv(page(P + body + P))
        self.assertEqual(heads(md), ["# Doc title", "## NAME", "## SYNOPSIS"])
        self.assertIn("```\n       oaksaw [-a] [-b width] file ...\n```", md)

    def test_listing_that_is_never_closed(self):
        md = conv(page(P + "<pre>cut --all\n%s<h2>Planks</h2>%s<ul><li>oak</li><li>ash</li></ul>" % (P, P)))
        self.assertIn("```\ncut --all\n```", md)
        self.assertEqual(heads(md), ["# Doc title", "## Planks"])
        self.assertIn("\n- oak\n- ash", md)
        self.assertEqual(md.count(LONG.strip()), 6)

    def test_numbers_of_the_lines_in_a_cell_beside_them(self):
        want = "```\nint a;\nint b;\n  return a;\n```"
        cell = "<div>%s</div>".__mod__
        for a, b in (("".join(map(cell, "123")), "".join(map(cell, ("int a;", "int&nbsp;b;", "&nbsp;&nbsp;return a;")))),
                     ("1<br>2<br>3<br>", "int a;<br>int b;<br>&nbsp; return a;<br>"),
                     ("<pre>1\n2\n3\n</pre>", "<pre>int a;\nint b;\n  return a;\n</pre>")):
            for box in ("<table><tr><td>%s</td><td>%s</td></tr></table>", '<div class="highlight"><code><table><tr><td>%s</td><td>%s</td></tr></table></code></div>'):
                self.assertIn(want, conv(page(P + box % (a, b) + P)), a)
        rows = "".join('<tr><td data-line-number="%d"></td><td>%s</td></tr>' % (i + 1, t) for i, t in enumerate(("int a;", "int b;", "<span>  </span>return a;")))
        self.assertIn(want, conv(page(P + "<table>%s</table>" % rows + P)))
        for body in ("<table><tr><td>1<br>2<br>3</td><td>Kim Oak<br>Lee Ash<br>Park Elm</td></tr></table>", "<table><tr><td>1</td><td>a = 1;</td></tr><tr><td>2</td><td>b = 2;</td></tr></table>"):
            self.assertNotIn("```", conv(page(P + body + P)))

    def test_code_with_line_ends_but_no_pre(self):
        want = "cd /opt/mill\nmake all\nmake install"
        text = want.replace("\n", "<br>")
        for box in ("<p><code>%s</code></p>", "<p>Run this:<br><code>%s</code></p>", '<p style="font-family:Consolas, monospace">%s</p>', '<div class="language-bash">%s</div>'):
            self.assertRegex(conv(page(P + box % text + P)), "```(bash)?\n" + want + "\n```", box)
        self.assertEqual(lines(conv(page("<ul><li>Run<br><code>%s</code></li><li>Look</li></ul>" % text))), ["- Run", "   ```", "   cd /opt/mill", "   make all", "   make install", "   ```", "- Look"])
        for body in ("<p>Run <code>%s</code> now.</p>" % text, '<p style="font-family:monospace">The mill is old.<br>The saw is new and it cuts well.</p>'):
            self.assertNotIn("```", conv(page(P + body + P)))

    def test_language_that_the_page_names(self):
        code = "<pre>a = 1\nb = 2\n</pre>"
        for box, lang in (('<div class="highlight-python notranslate"><div class="highlight">%s</div></div>', "python"), ('<div class="highlight highlight-source-c++">%s</div>', "c++"),
                          ('<div class="highlight-default notranslate"><div class="highlight">%s</div></div>', ""), ('<div class="highlight-box">%s</div>', ""), ('<div class="lang-ko">%s</div>', "")):
            self.assertIn("```%s\na = 1" % lang, conv(page(P + box % code + P)), box)
        self.assertIn("```go\na = 1", conv(page(P + code.replace("<pre>", '<pre data-lang="go">') + P)))
        self.assertIn("```perl\na = 1", conv(page(P + code.replace("<pre>", '<pre class="brush: perl; gutter: true">') + P)))

    def test_cell_stays_a_cell(self):
        self.assertNotIn("```", conv(page("<table><tr><th>A</th><td>%s</td></tr><tr><th>B</th><td>two</td></tr></table>" % self.CODE)))


class WordsOfALine(unittest.TestCase):
    def out(self, body, title="Doc title"):
        return [ln for ln in lines(conv(page(P + body + P, title=title))) if LONG.strip() not in ln and ln != "# Doc title"]

    def test_label_in_front_of_the_text(self):
        self.assertEqual(self.out('<p><span class="tag">Notice</span> The office is closed on Friday.</p>'), ["Notice The office is closed on Friday."])
        self.assertEqual(self.out('<section><h2><span class="tag">1 </span>Introduction</h2><p>Body.</p></section>'), ["## 1 Introduction", "Body."])
        self.assertIn("<td>new Ann</td>", conv(page('<table><tr><th>Name</th><th>Age</th></tr><tr><td><span class="tag">new</span> Ann</td><td>12</td></tr></table>')))

    def test_link_inside_a_sentence(self):
        self.assertEqual(self.out('<p>We sell <a class="ad" href="/oak">oak</a> and pine boards.</p>'), ["We sell [oak](/oak) and pine boards."])

    def test_controls_go_and_the_text_behind_them_stays(self):
        self.assertEqual(self.out('<p><button class="search">Find</button> Type a word and press the button.</p>'), ["Type a word and press the button."])
        self.assertEqual(self.out('<div><a class="nav-prev" href="?p=1">Previous</a> | <a class="nav-next" href="?p=3">Next</a> |</div>'), [])

    def test_switch(self):
        with Switch("html_inline"):
            self.assertEqual(self.out('<p><span class="tag">Notice</span> The office is closed on Friday.</p>'), [])


class Sections(unittest.TestCase):
    IDS = [("search-and-replace", "Search and Replace"), ("window-menu", "3. Window menu"), ("send-feedback", "Send feedback"), ("roads", "Roads")]

    def test_id_made_of_the_title_is_an_address(self):
        body = "".join('<section id="%s"><h2>%s</h2><p>Few words.</p></section>' % x for x in self.IDS)
        doc = bare("<h1>Guide</h1>" + P * 3 + body, "Guide")
        self.assertEqual(heads(conv(doc))[1:], ["## " + t for _, t in self.IDS])
        with Switch("html_address"):
            self.assertEqual(heads(conv(doc))[1:], ["## Roads"])

    def test_id_known_by_the_link_of_the_title(self):
        body = "".join('<section id="%s"><h2>%s<a class="headerlink" href="#%s">\u00b6</a></h2><p>Few words.</p></section>' % (i, t, i)
                       for i, t in (("viewer-nav", "Moving about"), ("top", "First steps"), ("k-3", "Roads")))
        self.assertEqual(heads(conv(page(P + body)))[1:], ["## Moving about", "## First steps", "## Roads"])

    def test_one_menu_with_its_title_is_a_menu(self):
        md = conv(page(P + '<div id="menu"><h2>Menu</h2><ul><li><a href="/a">Start</a></li><li><a href="/b">Shop</a></li></ul></div>' + P))
        self.assertNotIn("Menu", md)

    def test_introduction_and_appendix_beside_the_largest_section(self):
        part = '<div class="%s" id="%s"><h2>%s</h2>%s</div>'
        intro = "<p>This guide tells how the boards are cut, dried and stored before they are sold.</p>"
        body = "<h1>Boards</h1>" + intro + part % ("chapter", "c1", "Cutting", P * 6) + part % ("appendix", "a1", "Tables", P) + '<div id="copy">Copyright 2024 Oak Town, all rights reserved.</div>'
        md = conv(bare(body, "Boards"))
        self.assertEqual(heads(md), ["# Boards", "## Cutting", "## Tables"])
        self.assertIn("cut, dried and stored", md)
        self.assertNotIn("Copyright", md)
        with Switch("html_rootwide"):
            self.assertNotIn("cut, dried and stored", conv(bare(body, "Boards")))

    def test_sections_of_one_kind_full_of_links(self):
        word = '<a href="/r/%d">record holder number %d</a> says something about it, '
        dense = '<div class="sect"><h2>Description</h2><p>%s and so on.</p></div>' % "".join(word % (k, k) for k in range(6))
        body = '<div id="doc">%s<div class="sect"><h2>Functions</h2>%s</div></div>' % (dense, P * 12)
        self.assertEqual([h for h in heads(conv(bare(body, "Reference"))) if h.startswith("## ")], ["## Description", "## Functions"])

    def test_table_that_comes_back_in_each_section_stays(self):
        tab = "<table><tr><th>Name</th><th>Meaning</th></tr><tr><td>device</td><td>The device to be asked about</td></tr></table>"
        body = "".join("<h2>Function %s</h2><p>What it does.</p>%s" % (n, tab) for n in "abcd")
        self.assertEqual(conv(page(P + body)).count("The device to be asked about"), 4)

    def test_sentence_about_copyright_at_the_end_stays(self):
        last = "<dl><dt><a href='/c.html'>Copyright and Licenses</a></dt><dd><p>Where the licence of the program is found.</p></dd></dl>"
        self.assertIn("Where the licence", conv(page(P * 2 + last)))
        self.assertNotIn("Oak Town", conv(page(P * 2 + "<p>Copyright 2024 Oak Town</p>")))


class Lists(unittest.TestCase):
    def out(self, body):
        return [ln for ln in lines(conv(page(P + body + P))) if LONG.strip() not in ln]

    def test_boxes_and_links_around_the_items(self):
        self.assertEqual(self.out("<ul><div><li>a saw</li><li>a level</li></div><div><li>screws</li></div></ul>"), ["- a saw", "- a level", "- screws"])
        self.assertEqual(self.out('<ul><a href="/x"><li>the first item</li></a><a href="/y"><li>the second item</li></a></ul>'), ["- [the first item](/x)", "- [the second item](/y)"])
        with Switch("html_looselist"):
            self.assertEqual(self.out("<ul><div><li>a saw</li><li>a level</li></div></ul>"), [])

    def test_titles_and_paragraphs_between_the_items(self):
        self.assertEqual(self.out("<ul><h3>What to bring</h3><li>a saw</li><li>a level</li></ul>"), ["### What to bring", "- a saw", "- a level"])
        self.assertEqual(self.out("<ol><li>a saw</li><h3>For the wall</h3><li>a level</li></ol>"), ["1. a saw", "### For the wall", "2. a level"])
        self.assertEqual(self.out("<ol><li>Cut</li><p>Mind the fingers.</p><li>Dry</li></ol>"), ["1. Cut", "   Mind the fingers.", "2. Dry"])
        self.assertEqual(self.out("<ol><li>Cut</li>Mind the fingers.<li>Dry</li></ol>"), ["1. Cut", "   Mind the fingers.", "2. Dry"])

    def test_list_without_an_item_is_a_box(self):
        self.assertEqual(self.out("<ul>A paragraph set in a list to indent it.</ul>"), ["A paragraph set in a list to indent it."])
        self.assertEqual(self.out("<ul><p>One.</p><p>Two.</p></ul>"), ["One.", "Two."])

    def test_nested_list_beside_the_items_stays_nested(self):
        self.assertEqual(self.out("<ul><li>One</li><ul><li>One a</li></ul><li>Two</li></ul>"), ["- One", "  - One a", "- Two"])

    def test_list_that_is_never_closed(self):
        md = conv("<html><head><title>Doc title</title><ul></head><body><div><div>Menu</div><div><header><h1>Doc title</h1></header>%s<h2>Planks</h2>%s<ul><li>oak</li><li>ash</li></ul></div></div></body></html>" % (P, P))
        self.assertEqual(heads(md), ["# Doc title", "## Planks"])
        self.assertEqual(md.count(LONG.strip()), 4)
        self.assertIn("\n- oak\n- ash", md)

    def test_text_behind_a_term(self):
        self.assertEqual(self.out('<dl><dt><b>gui</b></dt> with a <a href="/w">window</a>, the <i>default</i> one <dt><b>text</b></dt><dd>without</dd></dl>'),
                         ["gui", "with a [window](/w), the default one", "text", "without"])

    def test_boxes_inside_an_item(self):
        self.assertEqual(self.out("<ul><li>one<dl><dt>Oak</dt><dd>Hard</dd></dl></li><li>two</li></ul>"), ["- one", "   Oak", "   Hard", "- two"])

    def test_picture_of_a_step(self):
        fig = '<figure data-kind="image" data-src="s%d.png">%s</figure>'
        body = '<ol><li><p>Press the button.</p><figure><img src="s1.png" alt="The button"><figcaption>Where it is</figcaption></figure></li>' \
               '<li>Close it.<br><img src="s2.png" alt="The lid"></li></ol>'
        self.assertEqual(self.out(body), ["1. Press the button.", fig % (1, "The button"), "Where it is", "2. Close it.", fig % (2, "The lid")])
        with Switch("html_lifig"):
            self.assertNotIn("<figure", conv(page(P + body)))

    def test_thumbnail_of_a_card_is_a_part_of_its_link(self):
        body = '<ul><li><a href="/p/1"><img src="1.jpg" alt=""><span>An oak shelf</span></a></li><li><a href="/p/2"><img src="2.jpg" alt=""><span>A pine shelf</span></a></li></ul>'
        self.assertEqual(self.out(body), ["- [An oak shelf](/p/1)", "- [A pine shelf](/p/2)"])

    def test_picture_as_small_as_a_letter(self):
        self.assertEqual(self.out('<p>Press <img src="i.png" alt="Save" width="16" height="16"> to keep it.</p>'), ["Press Save to keep it."])
        self.assertEqual(self.out('<p>Well done <img src="e.svg" alt="\U0001f642" style="height:1em"> and thanks.</p>'), ["Well done \U0001f642 and thanks."])
        self.assertEqual(len([x for x in self.out('<p>The saw <img src="s.png" alt="The saw" width="400" height="300"> cuts.</p>') if x.startswith("<figure")]), 1)

    def test_picture_that_is_loaded_late(self):
        fig = '<figure data-kind="image" data-src="/saw.jpg">The saw</figure>'
        for im in ('<img src="data:image/gif;base64,R0lGODlhAQABAAAAACw=" data-src="/saw.jpg" alt="The saw">', '<img data-original="/saw.jpg" alt="The saw">',
                   '<img class="lazy" src="blank.gif" alt="The saw"><noscript><img src="/saw.jpg" alt="The saw"></noscript>'):
            self.assertEqual(self.out("<p>%s</p>" % im), [fig], im)
        self.assertEqual(self.out('<p><img src="/saw.jpg" data-zoom="/saw-large.jpg" alt="The saw"></p>'), [fig])
        three = "".join('<p><img src="wait.gif" data-src="/%d.jpg" alt="Saw %d"></p>' % (i, i) for i in range(3))
        self.assertEqual(self.out(three), ['<figure data-kind="image" data-src="/%d.jpg">Saw %d</figure>' % (i, i) for i in range(3)])

    def test_signs_nobody_sees_and_quotation_marks(self):
        self.assertEqual(self.out("<p>Wood&shy;house&#8203;s sell <q>oak</q> only.\ufeff</p>"), ["Woodhouses sell \u201coak\u201d only."])

    def test_link_to_the_place_it_stands_in(self):
        self.assertEqual(self.out('<dl><dt id="cut">cut(n)<a class="k" href="#cut">\u00b6</a></dt><dd><p>Cuts.</p></dd></dl>'), ["cut(n)", "Cuts."])


class OldPages(unittest.TestCase):
    A, B, D = "The oak shelf holds forty books and a lamp.", "The door to the hall is closed in the evening.", "A plank of elm bends sooner than one of ash."

    def out(self, body):
        return [ln for ln in lines(conv(page(P + body + P))) if LONG.strip() not in ln]

    def bare(self, body):
        return lines(conv("<html><head><title>Wood</title></head><body>" + body + "</body></html>"))

    def test_tags_that_are_never_closed(self):
        for tag in ('<p><font size="2">', '<p><a name="n">', '<div class="row">', "<center>", "<section><p>"):
            got = self.bare("".join("%sLine %d says that the shelf holds %d books.\n" % (tag, i, 3 * i) for i in range(1300)))
            self.assertEqual(got, ["Line %d says that the shelf holds %d books." % (i, 3 * i) for i in range(1300)], tag)
        with Switch("html_deeppage"):
            self.assertLess(len(self.bare("".join('<p><font size="2">Line %d.\n' % i for i in range(1300)))), 200)

    def test_empty_line_divides_paragraphs_inside_any_wrapper(self):
        for box in ("<div>%s</div>", "<div><font size=2>%s</font></div>", '<span style="color:#333">%s</span>', "<div><font size=2><b>%s</b></font></div>", "<p>%s</p>", "<blockquote>%s</blockquote>"):
            got = [x.lstrip("> ") for x in self.out(box % (self.A + "<br>" + self.B + "<br> <br>" + self.D)) if x.strip("> ")]
            self.assertEqual(got, [self.A + " " + self.B, self.D], box)
        with Switch("html_brwrap"):
            self.assertEqual(self.out("<div><font size=2>%s<br><br>%s</font></div>" % (self.A, self.B)), [self.A + " " + self.B])

    def test_empty_line_in_an_item(self):
        self.assertEqual(self.out("<ul><li>%s<br><br>%s</li><li>two</li></ul>" % (self.A, self.B)), ["- " + self.A, "   " + self.B, "- two"])

    def test_bullets_typed_in_a_font(self):
        self.assertEqual(self.out("<div><font size=2>- a saw<br>- a level<br>- screws</font></div>"), ["- a saw", "- a level", "- screws"])

    def test_bold_line_above_a_text_is_a_line_of_its_own(self):
        for box in ("<p>%s</p>", "<div>%s</div>", "<center>%s</center>"):
            self.assertEqual(self.out(box % ("<b>Opening times</b><br>" + self.A)), ["Opening times", self.A], box)
            self.assertEqual(self.out(box % ("%s<br><b>Mind</b> the gap.<br>%s" % (self.A, self.B))), ["%s Mind the gap. %s" % (self.A, self.B)], box)
        self.assertEqual(self.out("<p><b>Dear friends,</b><br>%s</p>" % self.A), ["Dear friends, " + self.A])
        self.assertEqual(self.out("<ul><li><b>Oak</b><br>Hard wood.</li><li><b>Elm</b><br>Tough wood.</li></ul>"), ["- Oak", "   Hard wood.", "- Elm", "   Tough wood."])
        with Switch("html_boldline"):
            self.assertEqual(self.out("<p><b>Opening times</b><br>%s</p>" % self.A), ["Opening times " + self.A])

    def test_section_titles_in_a_larger_font_above_their_text(self):
        body = "<br><br>".join("<font size=4><b>%s</b></font><br>%s" % (t, x) for t, x in (("Load", self.A), ("Screws", self.B), ("Wood", self.D)))
        self.assertEqual(self.out("<div>%s</div>" % body), ["## Load", self.A, "## Screws", self.B, "## Wood", self.D])

    def test_font_size_counts_like_a_css_size(self):
        text = "".join("<p>%s</p>" % x for x in (self.A, self.B, self.D))
        for t in ("<font size=5>Questions about shelves</font>", '<p style="font-size:18pt">Questions about shelves</p>', "<p><font size=+2>Questions about shelves</font></p>"):
            self.assertEqual(self.bare(t + text)[0], "# Questions about shelves", t)
        self.assertEqual(self.bare("".join("<p><font size=5>%s</font></p>" % x for x in (self.A, self.B, self.D)))[0], self.A)

    def test_link_and_title_stay_whole(self):
        self.assertEqual(self.out('<h2><span>Boards<br>and planks</span></h2><p><a href="/x">one<br>two</a></p>'), ["## Boards and planks", "[one two](/x)"])

    def test_text_in_two_cells_of_a_layout_table(self):
        two = "<table width=700><tr><td><h2>One</h2><p>%s</p><p>%s</p></td><td><h2>Two</h2><p>%s</p><p>%s</p></td></tr></table>" % (self.A * 2, self.B, self.D * 2, self.B)
        self.assertEqual(self.bare(two), ["## One", self.A * 2, self.B, "## Two", self.D * 2, self.B])
        rows = "<table width=700>" + "".join("<tr><td>%s<br><br>%s</td></tr>" % x for x in ((self.A * 2, self.B * 2), (self.D, self.B))) + "</table>"
        self.assertEqual(self.bare(rows), [self.A * 2, self.B * 2, self.D, self.B])
        with Switch("html_celljoin"):
            self.assertEqual(len(self.bare(two)), 3)

    def test_menu_beside_the_text_stays_outside(self):
        menu = "<br>".join('<a href="/%d">Page %d</a>' % (i, i) for i in range(12))
        got = self.bare("<table width=700><tr><td>%s</td><td>%s<br><br>%s</td></tr></table>" % (menu, self.A * 3, self.B * 3))
        self.assertEqual(got, [self.A * 3, self.B * 3])

    def test_rows_with_one_cell_are_boxes(self):
        row = "<tr><td bgcolor=#cccccc><b>%s</b></td></tr><tr><td>- %s<br>- %s</td></tr>"
        body = "<table width=500>" + "".join(row % (t, self.A, self.B) for t in ("Shelves", "Boards", "Glue")) + "</table>"
        self.assertEqual(self.out(body), [x for t in ("Shelves", "Boards", "Glue") for x in ("## " + t, "- " + self.A, "- " + self.B)])
        ruled = self.out("<table border=1><tr><td>Oak</td></tr><tr><td>Elm</td></tr></table>")
        self.assertEqual(ruled[0], "<table>")
        self.assertEqual(self.out("<table><tr><td>Oak</td><td>hard</td></tr><tr><td>Elm</td><td>tough</td></tr></table>")[0], "<table>")

    def test_text_in_a_table_but_in_no_cell(self):
        row = "<tr><td>oak</td><td>12</td></tr><tr><td>ash</td><td>10</td></tr>"
        cells = ["<table>", "  <tr>", "    <td>oak</td>", "    <td>12</td>", "  </tr>", "  <tr>", "    <td>ash</td>", "    <td>10</td>", "  </tr>", "</table>"]
        for body in ("<table><p>%s</p>" + row + "</table>", "<table>" + row + "<p>%s</p></table>", "<table>%s" + row + "</table>", "<table><tr>%s</tr>" + row + "</table>", "<table><form><tbody>" + row + "</tbody>%s</form></table>"):
            self.assertEqual(self.out(body % self.A), [self.A] + cells, body)
        self.assertEqual(self.out("<table><h2>Prices</h2>" + row + "</table>"), ["## Prices"] + cells)
        self.assertEqual(self.out("<table>%s</table><table><td>%s</td></table>" % (self.A, self.B)), [self.A, self.B])
        self.assertEqual(self.out("<table>\n&nbsp;" + row + " </table>"), cells)
        with Switch("html_loosecell"):
            self.assertEqual(self.out("<table><p>%s</p>%s</table>" % (self.A, row)), cells)

    def test_double_line_end_in_a_cell_of_a_table(self):
        got = "".join(x.strip() for x in self.out("<table border=1><tr><th>Wood</th><th>Use</th></tr><tr><td>Oak</td><td>floors<br><br>- a<br>- b<br><br>and more</td></tr></table>"))
        self.assertIn("<td>floors<br>- a<br>- b<br>and more</td>", got)

    def test_short_line_beside_the_paragraphs(self):
        body = "<p>Version 2 of the list</p><p>%s</p><div class='part'><h2>One</h2><p>%s</p><p>%s</p></div><p>%s</p><p>The mill</p>" % (self.A * 2, self.B * 9, self.D * 9, self.B * 2)
        self.assertEqual(self.bare(body), ["Version 2 of the list", self.A * 2, "## One", self.B * 9, self.D * 9, self.B * 2, "The mill"])

    def test_link_over_a_line_end(self):
        self.assertEqual(self.out('<p>See <a href="/x">the oak\n   shelf</a> and <a href="/y">the<br>door</a>.</p>'), ["See [the oak shelf](/x) and [the door](/y)."])
        with Switch("html_linkline"):
            self.assertEqual(self.out('<p>See <a href="/x">the oak\n   shelf</a>.</p>'), ["See the oak shelf."])

    def test_broken_nesting_stops_nothing(self):
        menu = '<nav><a href="#a">One</a> <a href="#b">Two</a></nav>'
        for body in ("<h2>Contents%s%s</h2>" % (menu, menu), "<h2>Search<form><input name=q><button>Go</button></form></h2>", "<b>Title</b><br><ul></b><li>x</ul>",
                     "<h3><div><ul><li><a href=/a>One</a></li><li><a href=/b>Two</a></li></ul></h3></div>"):
            self.assertIn(LONG.strip(), conv(page(P + body + P)), body)
            self.assertIn("oak", conv("<html><body>" + body + "<p>" + self.A + "</p></body></html>"), body)

    def test_style_that_is_never_closed(self):
        import time
        t = time.process_time()
        conv("<html><body><p>%s</p><style>/* old */ %s</body></html>" % (self.A, "the oak shelf, " * 12000))
        self.assertLess(time.process_time() - t, 8)

    def test_control_characters(self):
        self.assertEqual(self.out('<p>One\x0b two&#11; three&#x1f; four</p><font>a&#1;<br>b</font>'), ["One two three four", "a b"])


class NoteMarks(unittest.TestCase):
    TEXT = "First sentence of the text about it.%s Second sentence."

    def out(self, mark, rest=""):
        return lines(conv(page("<p>%s</p>" % (self.TEXT % mark) + P + rest)))

    def test_mark_without_a_note_goes(self):
        self.assertEqual(self.out('<sup class="reference"><a href="#cite1">[1]</a></sup>'), [self.TEXT % ""])
        with Switch("html_notemark"):
            self.assertEqual(self.out('<sup class="reference"><a href="#cite1">[1]</a></sup>'), [self.TEXT % "[1]"])

    def test_mark_that_is_a_word_of_the_sentence_stays(self):
        self.assertEqual(self.out(' As shown in [<a href="#b3">3</a>], it holds.'), [self.TEXT % " As shown in [3], it holds."])
        self.assertEqual(self.out('<a href="#b3">[3]</a>'), [self.TEXT % ""])

    def test_mark_with_a_note_stays_and_the_way_back_goes(self):
        two = '<sup id="r1_a"><a href="#n1">[1]</a></sup> More.<sup id="r1_b"><a href="#n1">[1]</a></sup>'
        note = '<h2>References</h2><ol><li id="n1"><span>^ <a href="#r1_a">a</a> <a href="#r1_b">b</a></span> <span>Smith, J. (2001). A book.</span></li></ol>'
        self.assertEqual(self.out(two, note), [self.TEXT % "[1] More.[1]", "## References", "1. Smith, J. (2001). A book."])

    def test_number_of_the_note_that_leads_back_stays(self):
        self.assertEqual(self.out(' <a href="#n1" id="r1">[1]</a>', '<p id="n1"><a href="#r1">[1]</a> The text of the note.</p>'), [self.TEXT % " [1]", "[1] The text of the note."])

    def test_note_without_an_address(self):
        self.assertEqual(self.out('<sup><a href="#n1">1)</a></sup>', "<p>1) The text of the note.</p>"), [self.TEXT % "1)", "1) The text of the note."])

    def test_declared_notes(self):
        note = '<section role="doc-endnotes"><ol><li id="fn1"><p>The text of the note.<a href="#r1" role="doc-backlink">\u21a9</a></p></li></ol></section>'
        self.assertEqual(self.out('<a href="#fn1" id="r1" role="doc-noteref"><sup>1</sup></a>', note), [self.TEXT % "[^1]", "[^1]: The text of the note."])
        self.assertEqual(self.out('<sup id="r1" role="doc-noteref"><a href="#fn1">1</a></sup>', note), [self.TEXT % "[^1]", "[^1]: The text of the note."])

    def test_remark_beside_the_text_is_no_footnote(self):
        self.assertEqual(self.out("", '<div role="note">For other uses, see <a href="/w/x">Other thing</a>.</div>')[1:], ["For other uses, see [Other thing](/w/x)."])


class SectionLines(unittest.TestCase):
    NAMES = ("Safety information", "Parts and controls", "Cleaning and care")

    def out(self, form, names=NAMES, more=""):
        return heads(conv(page(more + "".join(form % n + P for n in names))))[1:]

    def test_font_size_and_class(self):
        want = ["## " + n for n in self.NAMES]
        self.assertEqual(self.out('<p><font size="4" color="#003366"><b>%s</b></font></p>'), want)
        self.assertEqual(self.out('<p class="t1"><strong>%s</strong></p>'), want)
        with Switch("html_headfam"):
            self.assertNotEqual(self.out('<p class="t1"><strong>%s</strong></p>'), want)

    def test_bold_lines_that_are_no_titles(self):
        self.assertNotIn("## Cleaning and care", self.out("<p><b>%s</b></p>"))
        self.assertEqual(self.out('<p class="t1"><strong>%s</strong></p>', more='<p class="t1">Text of the same class that is not bold at all.</p>'), [])
        self.assertEqual(self.out('<p class="t1"><strong>%s</strong></p>', more="<h2>Real title</h2>" + P), ["## Real title"])
        self.assertEqual(self.out('<p>Text.</p><p class="t1"><strong>%s</strong></p>', names=("Reporter", "Mayor", "Reporter", "Mayor")), [])
        card = '<div><p class="name"><b>%s</b></p><p>Head of office, 0100 555 010</p></div>'
        self.assertEqual(heads(conv(page(P + "".join(card % n for n in ("Ann Smith", "Bob Jones", "Carol King", "Dan Lee")))))[1:], [])

    def test_list_below_a_numbered_title_starts_at_the_margin(self):
        body = "<p><b>1. Results</b></p>%s<p><b>2. Methods</b></p>%s<p><b>3. Open points</b></p><ul><li>Rooms<ul><li>The heating failed twice.</li></ul></li><li>Staff</li></ul>" % (P, P)
        self.assertEqual(lines(conv(page(body)))[-4:], ["## 3. Open points", "- Rooms", "  - The heating failed twice.", "- Staff"])
        with Switch("headkids"):
            self.assertIn("  - Rooms", lines(conv(page(body))))


class SignsAndBars(unittest.TestCase):
    def out(self, body):
        return lines(conv(page(P + body)))

    def bare(self, body, title="Boards in the yard - Mill"):
        return [x.replace((LONG * 2).strip(), "TEXT") for x in conv("<html><head><title>%s</title></head><body>%s</body></html>" % (title, body)).split("\n") if x.strip() and "<!--" not in x]

    def test_option_is_no_bullet(self):
        self.assertEqual(self.out("<dl><dt>-h</dt><dt>--help</dt><dd>Shows this text.</dd></dl>"), ["-h", "--help", "Shows this text."])
        self.assertEqual(self.out("<p>--width=N</p><p>The width.</p><p>-5 degrees at night</p><p>And so on.</p><p>+1 555 0100</p>"), ["--width=N", "The width.", "-5 degrees at night", "And so on.", "+1 555 0100"])
        self.assertEqual(self.out("<ul><li>--dry</li><li>*.txt files</li><li>\u2022 typed</li></ul>"), ["- --dry", "- *.txt files", "- typed"])
        with Switch("html_signword"):
            self.assertEqual(self.out("<p>--width=N</p>"), ["- -width=N"])

    def test_typed_bullets_stay_bullets(self):
        self.assertEqual(self.out("<p>-Bring a saw</p>"), ["- Bring a saw"])
        self.assertEqual(self.out("<p>-\uc0ac\uacfc\ub97c \uac00\uc838\uc628\ub2e4</p>"), ["- \uc0ac\uacfc\ub97c \uac00\uc838\uc628\ub2e4"])
        self.assertEqual(self.out("<p>- one</p><p>- two</p>"), ["- one", "- two"])

    def test_comment_lines_are_no_title(self):
        long = "# made in May by the people of the mill # and used by all of them until the winter # when the water froze # and nobody could work"
        self.assertEqual(self.out("<p>%s</p>" % long), ["\\" + long])
        self.assertEqual(self.out("<p>## Typed title</p>")[0], "## Typed title")

    def test_item_that_goes_on_in_the_next_line(self):
        self.assertEqual(self.out("<div>- one item that is long<br>&nbsp;&nbsp;and goes on here<br>- two</div>"), ["- one item that is long and goes on here", "- two"])
        with Switch("html_brhang"):
            self.assertEqual(len(self.out("<div>- one item that is long<br>&nbsp;&nbsp;and goes on here<br>- two</div>")), 1)

    def test_listing_in_typewriter_face(self):
        self.assertEqual(self.out("<p><tt>import os<br>for x in os.listdir('.'):<br>&nbsp;&nbsp;&nbsp;&nbsp;print(x)</tt></p>"), ["```", "import os", "for x in os.listdir('.'):", "    print(x)", "```"])
        self.assertEqual(self.out("<p><tt>The saw hangs in the long shed.<br>The key hangs beside the door.</tt></p>"), ["The saw hangs in the long shed. The key hangs beside the door."])
        self.assertEqual(self.out("<p>Type <tt>saw</tt><br>and then <tt>stop</tt>.</p>"), ["Type saw and then stop."])

    def test_term_that_was_never_closed(self):
        self.assertEqual(self.out("<dl><dt><pre>class <b>Saw</b><dt>extends Tool</dl>")[-2:], ["class Saw", "extends Tool"])
        self.assertEqual(self.out("<dl><dt>oak<dt>ash<dd>Trees.</dl>"), ["oak", "ash", "Trees."])

    def test_word_of_an_icon(self):
        self.assertEqual(self.out('<p><img src="m.gif" width="12" height="9" alt="Post">Posted: Tuesday</p>'), ["Post Posted: Tuesday"])

    def test_links_that_say_that_they_lead_on(self):
        bar = '<div class="node"><a name="D"></a>Next:&nbsp;<a rel="next" href="g.html">Gluing</a>, Up:&nbsp;<a rel="up" href="i.html">Top</a></div>'
        self.assertEqual(self.out(bar + P), [])
        with Switch("html_relbar"):
            self.assertEqual(self.out(bar + P), ["Next: Gluing, Up: Top"])
        text = '<p>The next step is described in <a rel="next" href="g.html">Gluing</a>, please read on there.</p>'
        self.assertEqual(self.out(text), ["The next step is described in Gluing, please read on there."])

    BAR = '<b>Next:</b> <a href="n3.html">Gluing</a> <b>Up:</b> <a href="i.html">Work</a>'

    def test_same_line_of_links_above_and_below_the_text(self):
        icons = '<a href="n3.html"><img src="next.png" alt="next"></a><br>'
        for bar in (self.BAR, icons + self.BAR, "<ul><li>Next message: <a href='3.html'>Glue</a></li><li>Last message: <a href='1.html'>Friday</a></li></ul>",
                    "<table><tr><td><a href='a.html'>Overview</a></td><td><a href='b.html'>Tree</a></td><td>FRAMES</td></tr></table>"):
            md = self.bare(bar + "<h1>Drying</h1>" + P + P + "<hr>" + bar, "Drying")
            self.assertEqual(md, ["# Drying", "TEXT", "TEXT"])
        with Switch("html_twinbar"):
            self.assertIn("Next: Gluing Up: Work", self.bare(self.BAR + "<h1>Drying</h1>" + P + P + "<hr>" + self.BAR, "Drying"))

    def test_links_that_belong_to_the_text(self):
        for x in ("<p>Write to <a href='mailto:user9@example.com'>the mill</a>, <a href='mailto:user10@example.com'>the shop</a></p>", "<p>Plans: <a href='a.pdf'>yard</a>, <a href='b.pdf'>shed</a></p>",
                  "<p>By <a href='u1'>Alex</a></p>"):
            md = self.bare("<h1>Drying</h1>" + x + P + P + x, "Drying")
            self.assertEqual(len(md), 5, md)
        self.assertEqual(self.bare("<h1>Drying</h1>" + P + P + "<p>" + self.BAR + "</p>", "Drying")[-1], "Next: Gluing Up: Work")

    def test_title_line_without_a_heading_tag(self):
        self.assertEqual(self.bare("<div>Mill</div><div>Boards in the yard</div>" + P), ["Mill", "# Boards in the yard", "TEXT"])
        self.assertEqual(self.bare("<b>Boards in the yard</b><br><br>" + P, "Mill Forum :: View topic - Boards in the yard"), ["# Boards in the yard", "TEXT"])
        self.assertEqual(self.bare("<div>Another line</div>" + P), ["Another line", "TEXT"])
        self.assertEqual(self.bare("<div>Boards in the yard</div><h2>Oak</h2>" + P)[0], "Boards in the yard")
        with Switch("html_titleline"):
            self.assertEqual(self.bare("<div>Boards in the yard</div>" + P)[0], "Boards in the yard")

    def test_sections_that_are_set_as_tables(self):
        box = '<p><table width="100%%" border=0><tr bgcolor="#55aa55"><td colspan=2><big><strong>%s</strong></big></td></tr><tr><td></td><td>%s</td></tr></table>'
        md = self.bare(P + box % ("Functions", LONG * 6) + box % ("Data", "WIDTH = 3") + box % ("Author", "The mill"), "Python: module mill")
        self.assertEqual(md, ["TEXT", "## Functions", "TEXT TEXT TEXT", "## Data", "WIDTH = 3", "## Author", "The mill"])

    def test_title_in_a_table_of_one_cell(self):
        self.assertEqual(self.out("<table border=1><tr><th><font size='+2'><b>Details</b></font></th></tr></table>" + P)[0].lstrip("# "), "Details")

    def test_names_of_boxes_in_camel_case(self):
        box = '<div class="%s"><p>Quick menu of the page</p></div>'
        for name in ("quick-menu", "quickMenu", "QuickMenu", "searchBox"):
            self.assertEqual(self.out(box % name + P), [], name)
        self.assertEqual(self.out(box % "pageFooter" + P), self.out(box % "page-footer" + P))
        for name in ("boardText", "kMenuAd", "xAdB"):
            self.assertEqual(self.out(box % name + P), ["Quick menu of the page"], name)
        with Switch("html_camel"):
            self.assertEqual(self.out(box % "quickMenu" + P), ["Quick menu of the page"])

    def test_line_below_the_title_of_a_page_of_tables(self):
        table = "<table border=1>" + "".join("<tr><td>Button %d of the machine</td><td>%d seconds</td><td>Sets the light to one half of it</td></tr>" % (i, i) for i in range(12)) + "</table>"
        body = "<h1>Dryer manual</h1><p align=center><i>Office of works | 2027-11-07</i></p><p>Keep away 42 cm.</p>" + table
        self.assertEqual(self.bare(body, "Dryer manual")[:2], ["# Dryer manual", "Office of works | 2027-11-07"])
        with Switch("html_cellsize"):
            self.assertEqual(self.bare(body, "Dryer manual")[1], "## Office of works | 2027-11-07")


class QuestionsAndLabels(unittest.TestCase):
    def out(self, body):
        return lines(conv(page(P + body)))

    def test_long_term_with_an_open_end_or_code_is_no_title(self):
        long = "Boards of oak that lie in the yard for more than two years:"
        self.assertEqual(self.out("<dl><dt>%s</dt><dd>They are dry.</dd></dl>" % long + P), [long, "They are dry."])
        sig = "mill.cut_board(length, width, *, keep_edges=False, dry=True)"
        self.assertEqual(self.out("<dl><dt>%s</dt><dd>Cuts one board.</dd></dl>" % sig + P), [sig, "Cuts one board."])
        ask = "How long do boards of oak lie in the yard before they can be used?"
        self.assertTrue(self.out("<dl><dt>%s</dt><dd>Two years.</dd></dl>" % ask + P)[0].endswith("# " + ask))
        with Switch("html_dtlong"):
            self.assertTrue(self.out("<dl><dt>%s</dt><dd>They are dry.</dd></dl>" % long + P)[0].startswith("#"))

    def test_questions_of_one_list_have_one_rank(self):
        asks = ["How long does the glue of the mill dry in winter?", "How much is one board of oak in the yard today?", "Who has the key of the long shed on Sunday?", "Where is the mill when I come by the train?"]
        body = "<h2>Questions</h2><dl>" + "".join("<dt>%s</dt><dd>Answer %d of the mill.</dd>" % (q, i) for i, q in enumerate(asks)) + "</dl>" + P
        got = [x.split(" ")[0] for x in self.out(body) if x.startswith("#")]
        self.assertEqual(got, ["##"] + ["###"] * 4)
        with Switch("html_dtpeer"):
            self.assertNotEqual([x.split(" ")[0] for x in self.out(body) if x.startswith("#")], got)

    def test_question_in_a_button_with_a_short_answer(self):
        body = "".join('<div class="faq-item"><button aria-expanded="false" aria-controls="p%d">Where is the key of the shed number %d?</button><div id="p%d" style="display:none"><p>Behind door %d.</p></div></div>' % (i, i, i, i)
                       for i in range(3))
        got = self.out(body + P)
        self.assertEqual([x.lstrip("# ") for x in got], [y for i in range(3) for y in ("Where is the key of the shed number %d?" % i, "Behind door %d." % i)])
        with Switch("html_shortanswer"):
            self.assertLess(len(self.out(body + P)), 6)

    def test_letter_that_does_not_count(self):
        body = "<p><b>Q. How long does the glue dry?</b></p><p>A. One night.</p><p><b>Q. Who has the key?</b></p><p>A. Morgan Reed has it.</p>" + P
        self.assertEqual([x.lstrip("# ") for x in self.out(body)], ["Q. How long does the glue dry?", "A. One night.", "Q. Who has the key?", "A. Morgan Reed has it."])
        with Switch("html_letterrun"):
            self.assertIn("1. One night.", self.out(body))
        count = '<p style="margin-left:2em">a) on weekdays,</p><p style="margin-left:2em">b) in the morning,</p><p style="margin-left:2em">c) at night.</p>'
        self.assertEqual([x.strip() for x in self.out(count + P)], ["1. on weekdays,", "2. in the morning,", "3. at night."])
        hung = "".join('<p style="margin-left:%dpt;text-indent:-15pt">%s</p>' % (m, t) for m, t in ((45, "c.  Boards"), (90, "a.  Oak"), (90, "b.  Ash"), (45, "d.  Glue"), (90, "a.  Bone glue")))
        self.assertEqual(self.out(hung + P), ["3. Boards", "   1. Oak", "   2. Ash", "4. Glue", "   1. Bone glue"])
        hung = "".join('<p style="margin-left:%dpt;text-indent:-15pt">%s</p>' % (m, t) for m, t in ((45, "1.  Boards"), (90, "a.  Oak"), (45, "2.  Glue"), (90, "a.  Bone glue"), (45, "3.  Keys"), (90, "a.  Long shed"), (90, "b.  Yard")))
        self.assertEqual(self.out(hung + P), ["1. Boards", "   1. Oak", "2. Glue", "   1. Bone glue", "3. Keys", "   1. Long shed", "   2. Yard"])
        level = lambda *ts: "".join('<p style="padding-left:%dem">%s</p>' % t for t in ts)  # noqa: E731
        self.assertEqual(self.out(level((0, "a. Boards"), (2, "a. Oak"), (0, "b. Glue"), (2, "a. Bone glue")) + P), ["1. Boards", "   1. Oak", "2. Glue", "   1. Bone glue"])
        self.assertEqual(self.out(level((0, "Q. Who has the key?"), (2, "A. Morgan Reed."), (0, "Q. Where is it?"), (2, "A. In the shed.")) + P),
                         ["Q. Who has the key?", "A. Morgan Reed.", "Q. Where is it?", "A. In the shed."])

    def test_tab_label_stands_in_front_of_its_box(self):
        lx, wn = "<p>Unpack the archive and call the saw.</p>", "<p>Start the installer and follow the steps.</p>"
        want = ["Linux", "Unpack the archive and call the saw.", "Windows", "Start the installer and follow the steps."]
        for body in ('<div role="tablist"><button role="tab" id="t0" aria-controls="p0">Linux</button><button role="tab" id="t1" aria-controls="p1">Windows</button></div>'
                     '<div role="tabpanel" id="p0" aria-labelledby="t0">%s</div><div role="tabpanel" id="p1" aria-labelledby="t1" hidden>%s</div>',
                     '<div><ul role="tablist"><li role="tab" aria-selected="true">Linux</li><li role="tab">Windows</li></ul><div><div role="tabpanel">%s</div><div role="tabpanel" hidden="">%s</div></div></div>',
                     '<ul class="nav nav-tabs"><li class="active"><a href="#home" data-toggle="tab">Linux</a></li><li><a href="#more" data-toggle="tab">Windows</a></li></ul>'
                     '<div class="tab-content"><div class="tab-pane active" id="home">%s</div><div class="tab-pane" id="more">%s</div></div>',
                     '<ul class="tab_menu"><li class="on"><a href="#t1">Linux</a></li><li><a href="#t2">Windows</a></li></ul><div id="t1" class="tab_con">%s</div><div id="t2" class="tab_con" style="display:none">%s</div>',
                     '<div class="set"><input type="radio" id="r1" name="r" checked><input type="radio" id="r2" name="r"><div class="labels"><label for="r1">Linux</label><label for="r2">Windows</label></div>'
                     '<div class="content"><div>%s</div><div>%s</div></div></div>'):
            self.assertEqual(self.out(body % (lx, wn) + P), want, body)
        titled = ('<div role="tablist"><button role="tab" id="a1" aria-controls="b1">Linux</button><button role="tab" id="a2" aria-controls="b2">Windows</button></div>'
                  '<div role="tabpanel" id="b1"><h3>Linux</h3>%s</div><div role="tabpanel" id="b2" hidden><h3>Windows</h3>%s</div>')
        self.assertEqual(self.out(titled % (lx, wn) + P), ["### Linux", want[1], "### Windows", want[3]])
        with Switch("html_tablabel"):
            self.assertNotIn("Linux", self.out('<ul class="tab_menu"><li class="on"><a href="#t1">Linux</a></li><li><a href="#t2">Windows</a></li></ul><div id="t1">%s</div><div id="t2">%s</div>' % (lx, wn) + P))

    def test_row_of_links_that_is_no_row_of_tabs(self):
        links = '<ul><li><a href="#s1">Boards of oak</a></li><li><a href="#s2">Boards of ash</a></li></ul><div id="s1"><h2>Boards of oak</h2>%s</div><div id="s2"><h2>Boards of ash</h2>%s</div>' % (P, P)
        got = self.out(links)
        self.assertEqual([x for x in got if x.startswith("##")], ["## Boards of oak", "## Boards of ash"])
        self.assertEqual(sum("Boards of oak" in x for x in got), sum("Boards of ash" in x for x in got))
        ask = '<div class="q"><label for="y"><input type="radio" id="y" name="q"> Yes</label><label for="n"><input type="radio" id="n" name="q"> No</label></div><div><p>We ask every guest of the mill.</p><p>Nobody has to answer it.</p></div>'
        got = self.out(ask + P)
        self.assertEqual(got[-2:], ["We ask every guest of the mill.", "Nobody has to answer it."])
        views = '<ul class="tabs"><li><a href="/wiki/Saw">Read</a></li><li><a href="/w?action=edit">Edit</a></li></ul>'
        got = self.out(views + P)
        with Switch("html_tablabel"):
            self.assertEqual(self.out(views + P), got)

    def test_title_by_role(self):
        self.assertEqual(self.out('<div role="heading" aria-level="3">Dry wood</div>' + P), ["### Dry wood"])
        self.assertEqual(self.out('<div role="heading">Dry wood</div>' + P), ["## Dry wood"])
        self.assertEqual(self.out('<h2><span role="heading" aria-level="4">Dry wood</span></h2>' + P), ["## Dry wood"])
        with Switch("html_rolehead"):
            self.assertEqual(self.out('<div role="heading" aria-level="3">Dry wood</div>' + P), ["Dry wood"])

    def test_label_beside_its_value(self):
        for body, want in (('<ul><li><span class="label">Hours</span><span class="value">40 a week</span></li><li><span class="label">Place</span><span class="value">Oak town</span></li></ul>', ["- Hours 40 a week", "- Place Oak town"]),
                           ("<ul><li><span>\uc791\uc131\uc790</span>\uad00\ub9ac\uc790</li><li><span>\uc870\ud68c</span>1,234</li></ul>", ["- \uc791\uc131\uc790 \uad00\ub9ac\uc790", "- \uc870\ud68c 1,234"]),
                           ('<ul><li><span class="name">\u30aa\u30fc\u30af\u6750</span><span class="amount">\u56db\u679a</span></li></ul>', ["- \u30aa\u30fc\u30af\u6750 \u56db\u679a"]),
                           ("<p><time>10:00</time><span>Long shed</span></p>", ["10:00 Long shed"]),
                           ('<p>See <a href="/a">Oak</a><a href="/b">Ash</a> in the yard of the mill.</p>', ["See Oak Ash in the yard of the mill."])):
            self.assertEqual([x.replace("[Oak](/a)", "Oak").replace("[Ash](/b)", "Ash") for x in self.out(body + P)], want, body)
        with Switch("html_labelgap"):
            self.assertEqual(self.out("<p><time>10:00</time><span>Long shed</span></p>" + P), ["10:00Long shed"])

    def test_pieces_of_one_word_stay_together(self):
        for body, want in (('<p><span class="c1">Boards are c</span><span class="c4">ut here.</span></p>', "Boards are cut here."),
                           ('<p><span class="first">O</span><span class="rest">ak is hard.</span></p>', "Oak is hard."),
                           ("<p><strong>\ucc38\ub098\ubb34</strong>\ub294 \ub2e8\ub2e8\ud558\ub2e4</p><p><strong>\uc18c\ub098\ubb34</strong>\ub294 \uac00\ubccd\ub2e4</p>", "\ucc38\ub098\ubb34\ub294 \ub2e8\ub2e8\ud558\ub2e4"),
                           ("<p><span>\uc81c3</span>\uc870\uc758 \uaddc\uc815</p>", "\uc81c3\uc870\uc758 \uaddc\uc815"),
                           ('<p><span class="num">1,200</span><span class="unit">\uc6d0</span></p>', "1,200\uc6d0"),
                           ('<p>\u4f4d\u4e8e<a href="/a">\u4e2d\u56fd</a><a href="/b">\u4e0a\u6d77</a>\u5e02\u7684\u952f\u6728\u5382</p>', "\u4f4d\u4e8e[\u4e2d\u56fd](/a)[\u4e0a\u6d77](/b)\u5e02\u7684\u952f\u6728\u5382"),
                           ('<p>The word <span class="prefix">un</span><span class="stem">happy</span> has two parts.</p>', "The word unhappy has two parts."),
                           ("<p><b>2</b>nd floor of the mill</p>", "2nd floor of the mill"),
                           ("<p><b>Mc</b><b>Donald</b> of the mill</p>", "McDonald of the mill"),
                           ("<p>H<sub>2</sub>O of the river</p>", "H2O of the river")):
            self.assertEqual(self.out(body + P)[0], want, body)
        code = '<pre><code><span class="kw">int</span><span class="nm">a</span> = 1;\n<span class="kw">int</span><span class="nm">b</span> = 2;</code></pre>'
        self.assertIn("inta = 1;", self.out(code + P))

    def test_what_an_icon_says(self):
        cell = '<table border="1"><tr><th>Service</th><th>Basic</th><th>Pro</th></tr><tr><td>Cutting</td><td>%s</td><td>%s</td></tr><tr><td>Boards a month</td><td>5</td><td>50</td></tr></table>'
        for no, yes in (('<i class="fa fa-times" aria-hidden="true"></i><span class="sr-only">Not included</span>', '<i class="fa fa-check" aria-hidden="true"></i><span class="sr-only">Included</span>'),
                        ('<i class="icon-x" title="Not included"></i>', '<i class="icon-v" title="Included"></i>'),
                        ('<img src="/no.svg" alt="Not included" width="16" height="16">', '<img src="/yes.svg" alt="Included" width="16" height="16">')):
            got = [x.strip() for x in self.out(cell % (no, yes) + P)]
            self.assertEqual([x for x in got if "ncluded" in x], ["<td>Not included</td>", "<td>Included</td>"], no)
        self.assertEqual(self.out('<div class="stars" role="img" aria-label="Rated 4 out of 5"><span></span></div><p>Good blade.</p>' + P), ["Rated 4 out of 5", "Good blade."])
        got = [x.strip() for x in self.out(cell % ('<i class="icon-x" title="Not included"></i> no', '<i class="icon-v" title="Included"></i> yes') + P)]
        self.assertEqual([x for x in got if x in ("<td>no</td>", "<td>yes</td>")], ["<td>no</td>", "<td>yes</td>"])

    def test_title_of_a_group_of_fields(self):
        got = self.out('<form><fieldset><legend>Your address</legend><label>Name <input></label><label>Street <input></label></fieldset></form>' + P)
        self.assertEqual(got[0], "Your address")

    def test_name_below_a_quotation(self):
        got = self.out("<p>The river turns the wheel of the mill.</p><p>\u2014 Robin Hale, 1922</p>" + P)
        self.assertEqual(got[-1], "\u2014 Robin Hale, 1922")


if __name__ == "__main__":
    unittest.main()
