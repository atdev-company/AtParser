"""E-book package, navigation and notes."""
import io
import os
import re
import shutil
import sys
import tempfile
import unittest
import zipfile
from urllib.parse import quote

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from atparser import booktree  # noqa: E402
from atparser.convert import UnsupportedFormat, convert  # noqa: E402
from atparser.formats import epubchap, epubnotes  # noqa: E402

PAGE = ('<?xml version="1.0" encoding="utf-8"?>\n<!DOCTYPE html>\n<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>t</title>'
        '<link rel="stylesheet" type="text/css" href="s.css"/></head><body>%s</body></html>')
CONTAINER = ('<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles>'
             '<rootfile full-path="%s" media-type="application/oebps-package+xml"/></rootfiles></container>')
S = ["The keeper wrote down the height of the river every morning before the kettle boiled.", "Nobody on the quay remembered a colder winter than that one, not even the miller.",
     "We mended the nets by lamplight and said very little about the boat that was late."]
TEXT = "<p>%s</p><p>%s</p>" % (" ".join(S), " ".join(S[::-1]))
TITLE = "A Year at the Weir"


def files(pages, nav=(), title=TITLE, meta="", guide="", more=None, ncx=None):
    def entries(rows):
        return "<ol>%s</ol>" % "".join('<li><a href="%s">%s</a>%s</li>' % (r[1], r[0], entries(r[2]) if len(r) > 2 else "") for r in rows)
    body = nav if isinstance(nav, str) else '<nav epub:type="toc"><h2>Contents</h2>%s</nav>' % entries(nav) if nav else ""
    man = "".join('<item id="i%d" href="%s" media-type="application/xhtml+xml"/>' % (k, n) for k, (n, _) in enumerate(pages))
    if body:
        man += '<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>'
    if ncx:
        man += '<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>'
    out = {"mimetype": "application/epub+zip", "META-INF/container.xml": CONTAINER % "O/b.opf",
           "O/b.opf": '<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>%s</dc:title>'
                      '<dc:creator>N. Writer</dc:creator><dc:publisher>Mill Press</dc:publisher>%s</metadata><manifest>%s</manifest><spine%s>%s</spine>%s</package>'
                      % (title, meta, man, ' toc="ncx"' if ncx else "", "".join('<itemref idref="i%d"/>' % k for k in range(len(pages))), guide), "O/s.css": "p{margin:0}"}
    out.update({"O/" + n: PAGE % b for n, b in pages})
    if body:
        out["O/nav.xhtml"] = PAGE % body
    if ncx:
        out["O/toc.ncx"] = ncx
    out.update(more or {})
    return out


def pack(parts):
    b = io.BytesIO()
    with zipfile.ZipFile(b, "w", zipfile.ZIP_DEFLATED) as z:
        for n, t in parts.items():
            z.writestr(n, t)
    return b.getvalue()


def read(data, off=""):
    d = tempfile.mkdtemp()
    was = os.environ.get("ATPARSER_HCONV")
    try:
        if off:
            os.environ["ATPARSER_HCONV"] = off
        p = os.path.join(d, "b.epub")
        with open(p, "wb") as f:
            f.write(pack(data) if isinstance(data, dict) else data)
        convert(p, d, page_md=os.path.join(d, "p.md"), log=None)
        with open(os.path.join(d, "p.md"), encoding="utf-8") as f:
            return f.read()
    finally:
        if off:
            os.environ.pop("ATPARSER_HCONV")
            if was is not None:
                os.environ["ATPARSER_HCONV"] = was
        shutil.rmtree(d, ignore_errors=True)


def heads(md):
    return [x for x in md.split("\n") if re.match(r"#{1,6} ", x)]


def novel(titles, tag="h1", first="<h1>%s</h1><p>N. Writer</p>" % TITLE, nav=True, **k):
    pages = [("t.xhtml", first)] + [("c%d.xhtml" % i, "<%s>%s</%s>%s" % (tag, t, tag, TEXT)) for i, t in enumerate(titles, 1)]
    labels = [TITLE] + [re.sub("<[^>]+>", " ", t) for t in titles]
    return files(pages, [(a, n) for a, (n, _) in zip(labels, pages)] if nav else (), **k)


class Title(unittest.TestCase):
    def test_title_above_chapters(self):
        md = read(novel(["Spring", "Summer"]))
        self.assertEqual(heads(md), ["# " + TITLE, "## Spring", "## Summer"])

    def test_sections_move_with_their_chapter(self):
        b = novel(["Spring", "Summer"])
        b["O/c1.xhtml"] = PAGE % ("<h1>Spring</h1>%s<h2>Ice</h2>%s" % (TEXT, TEXT))
        self.assertEqual(heads(read(b)), ["# " + TITLE, "## Spring", "### Ice", "## Summer"])

    def test_book_without_a_title_page_stays(self):
        b = files([("p.xhtml", "<h1>Preface</h1>" + TEXT), ("c.xhtml", "<h1>Spring</h1>" + TEXT)], [("Preface", "p.xhtml"), ("Spring", "c.xhtml")])
        self.assertEqual(heads(read(b)), ["# Preface", "# Spring"])

    def test_chapters_already_below_stay(self):
        self.assertEqual(heads(read(novel(["Spring", "Summer"], tag="h2"))), ["# " + TITLE, "## Spring", "## Summer"])

    def test_subtitle_in_the_metadata(self):
        self.assertEqual(heads(read(novel(["Spring", "Summer"], title=TITLE + ": A Memoir"))), ["# " + TITLE, "## Spring", "## Summer"])

    def test_plain_title_line(self):
        self.assertEqual(heads(read(novel(["Spring", "Summer"], first='<p class="x">%s</p><p>N. Writer</p>' % TITLE))), ["# " + TITLE, "## Spring", "## Summer"])

    def test_switch(self):
        self.assertEqual(heads(read(novel(["Spring", "Summer"]), "-booktitle")), ["# " + TITLE, "# Spring", "# Summer"])

    def test_says(self):
        self.assertEqual(booktree.says("A Year at the Weir", ["A Year at the Weir: A Memoir"]), 2)
        self.assertEqual(booktree.says("A Year at the Weir, Volume 2", ["A Year at the Weir"]), 1)
        self.assertEqual(booktree.says("Preface", ["A Year at the Weir"]), 0)
        self.assertEqual(booktree.says("A year at the weir[^1]", ["A Year at the Weir"]), 2)


class Navigation(unittest.TestCase):
    def test_parts_hold_their_chapters(self):
        b = files([("t.xhtml", "<h1>%s</h1>" % TITLE), ("p1.xhtml", "<h1>Part One</h1>"), ("c1.xhtml", "<h1>Spring</h1>" + TEXT), ("c2.xhtml", "<h1>Summer</h1>" + TEXT), ("p2.xhtml", "<h1>Part Two</h1>"),
                   ("c3.xhtml", "<h1>Autumn</h1><h2>Leaves</h2>" + TEXT)],
                  [(TITLE, "t.xhtml"), ("Part One", "p1.xhtml", [("Spring", "c1.xhtml"), ("Summer", "c2.xhtml")]), ("Part Two", "p2.xhtml", [("Autumn", "c3.xhtml")])])
        self.assertEqual(heads(read(b)), ["# " + TITLE, "## Part One", "### Spring", "### Summer", "## Part Two", "### Autumn", "#### Leaves"])

    def test_ncx(self):
        point = '<navPoint id="%s"><navLabel><text>%s</text></navLabel><content src="%s"/>%s</navPoint>'
        ncx = ('<?xml version="1.0"?><ncx xmlns="http://www.daisy.org/z3986/2005/ncx/"><docTitle><text>%s</text></docTitle><navMap>%s</navMap></ncx>'
               % (TITLE, point % ("a", "Part One", "p.xhtml", point % ("b", "Spring", "c.xhtml", ""))))
        b = files([("t.xhtml", "<h1>%s</h1>" % TITLE), ("p.xhtml", "<h1>Part One</h1>"), ("c.xhtml", "<h1>Spring</h1>" + TEXT)], ncx=ncx)
        self.assertEqual(heads(read(b)), ["# " + TITLE, "## Part One", "### Spring"])

    def test_printed_contents_are_no_headings(self):
        lines = "".join('<div class="toc"><h2 class="x"><a href="c%d.xhtml">%s</a></h2></div>' % (i, t) for i, t in ((1, "Spring"), (2, "Summer"), (3, "Autumn")))
        for text in (lines.replace("h2", "p"), "<ul>%s</ul>" % "".join('<li><p><a href="c%d.xhtml">%s</a></p></li>' % (i, t) for i, t in ((1, "Spring"), (2, "Summer"), (3, "Autumn")))):
            b = novel(["Spring", "Summer", "Autumn"])
            b["O/t.xhtml"] = PAGE % ("<h1>%s</h1>%s" % (TITLE, text))
            self.assertEqual(heads(read(b)), ["# " + TITLE, "## Spring", "## Summer", "## Autumn"])

    def test_way_back_is_no_part_of_a_heading(self):
        links = ['<a href="nav.xhtml#c0">The Arrival</a>', '<a href="https://example.org/x">The Mill</a>', "The <a href='nav.xhtml'>Flood</a> of the Year"]
        md = read(files([("c%d.xhtml" % k, "<h1>%s</h1>" % t + TEXT) for k, t in enumerate(links)], [(re.sub("<[^>]*>", "", t), "c%d.xhtml" % k) for k, t in enumerate(links)]))
        self.assertEqual([l for l in md.split("\n") if l.startswith("#")], ["# The Arrival", "# [The Mill](https://example.org/x)", "# The [Flood](nav.xhtml) of the Year"])

    def test_chapter_title_that_links_back_is_a_heading(self):
        b = novel(["Spring", "Summer", "Autumn"])
        for i, t in ((1, "Spring"), (2, "Summer"), (3, "Autumn")):
            b["O/c%d.xhtml" % i] = PAGE % ('<h1 id="h"><a href="t.xhtml#e%d">%s</a></h1>%s' % (i, t, TEXT))
        self.assertEqual([re.sub(r"\[(.*)\]\(.*\)", r"\1", h) for h in heads(read(b))], ["# " + TITLE, "## Spring", "## Summer", "## Autumn"])

    def test_contents_without_a_second_number(self):
        def printed(titles, off=""):
            book = files([("c%d.xhtml" % k, "<h1>%s</h1>" % t + TEXT) for k, t in enumerate(titles)], [(t, "c%d.xhtml" % k) for k, t in enumerate(titles)])
            book["O/b.opf"] = re.sub(r"(<spine[^>]*>)", r'\1<itemref idref="nav"/>', book["O/b.opf"])
            md = read(book, off)
            return [re.match(r"\S+ ", next(l for l in md.split("\n") if re.fullmatch(r"(?:\d+\.|-) " + re.escape(t), l)))[0].strip() for t in titles]
        for titles in (["Preface", "1 Tools", "2 Materials"], ["Preface", "Chapter 1. Tools", "Chapter 2. Materials"], ["\u524d\u8a00", "\u7b2c\u4e00\u7ae0 \u5de5\u5177", "\u7b2c\u4e8c\u7ae0 \u6750\u6599"]):
            self.assertEqual(printed(titles), ["-"] * 3, titles)
            self.assertEqual(printed(titles, "-booktoccount"), ["1.", "2.", "3."], titles)
        self.assertEqual(printed(["Preface", "Tools", "Materials"]), ["1.", "2.", "3."])
        self.assertEqual(printed(["Preface", "1 Tools", "1.1 The Basic Kit", "2 Materials", "2.1 Judging Quality", "2.2 Storing Supplies"]), ["-"] * 6)
        self.assertEqual(printed(["Preface", "2026 in numbers", "Materials"]), ["1.", "2.", "3."])

    def test_comment_names_the_book_only(self):
        md = read(novel(["Spring", "Summer", "Autumn"], meta="<dc:date>2011</dc:date>"))
        self.assertIn("<!-- document: %s -->" % TITLE, md)
        self.assertNotIn("Mill Press", md)


class Sections(unittest.TestCase):
    SEC = staticmethod(lambda head, *kids: "<section>%s%s%s</section>" % (head, TEXT, "".join(kids)))

    def tree(self, bodies, nav, off=""):
        md = read(files([("t.xhtml", "<h1>%s</h1><p>N. Writer</p>" % TITLE)] + [("c%d.xhtml" % k, b) for k, b in enumerate(bodies, 1)], [(TITLE, "t.xhtml")] + nav), off)
        return [h for h in heads(md) if h != "# " + TITLE]

    def test_equal_ranks_nest(self):
        s = self.SEC
        spring = s("<h1>Spring</h1>", s("<h1>Ice</h1>", s("<h2>Floes</h2>"), s("<h2>Thaw</h2>")), s("<h1>Nets</h1>"))
        nav = [("Spring", "c1.xhtml"), ("Summer", "c2.xhtml")]
        want = ["## Spring", "### Ice", "#### Floes", "#### Thaw", "### Nets", "## Summer"]
        self.assertEqual(self.tree([spring, s("<h1>Summer</h1>")], nav), want)
        self.assertEqual(self.tree([spring, s("<h1>Summer</h1>")], nav, "-booksection"), ["## Spring", "## Ice", "### Floes", "### Thaw", "## Nets", "## Summer"])
        self.assertEqual(self.tree([s("<h1>Spring</h1>", s("<h1>Ice</h1>", s("<h1>Floes</h1>"), s("<h1>Thaw</h1>")), s("<h1>Nets</h1>")), s("<h1>Summer</h1>")], nav), want)

    def test_right_ranks_stay(self):
        s = self.SEC
        body = s("<h1>Spring</h1>", s("<h2>Ice</h2>", s("<h3>Floes</h3>")), s("<h2>Nets</h2>"))
        want = ["## Spring", "### Ice", "#### Floes", "### Nets", "## Summer", "### Heat"]
        for off in ("", "-booksection"):
            self.assertEqual(self.tree([body, "<h1>Summer</h1>%s<h2>Heat</h2>%s" % (TEXT, TEXT)], [("Spring", "c1.xhtml"), ("Summer", "c2.xhtml")], off), want)

    def test_equal_lower_ranks_stay_side_by_side(self):
        body = "<article><h2>Ice</h2>%s<section><h2>Nets</h2>%s</section></article>" % (TEXT, TEXT)
        self.assertEqual(self.tree(["<article><h1>Spring</h1>%s</article>" % TEXT, body], [("Spring", "c1.xhtml")]), ["## Spring", "### Ice", "### Nets"])

    def test_label_and_title(self):
        s = self.SEC
        part = "<section><h1>Part One</h1>%s</section>"
        one = s("<header><h2>Chapter 1</h2><h1>Spring</h1></header>", s("<h1>Ice</h1>"), s("<h1>Nets</h1>"))
        self.assertEqual(self.tree([part % one], [("Part One", "c1.xhtml")]), ["## Part One", "### Chapter 1", "### Spring", "#### Ice", "#### Nets"])
        one = s("<header><h1>Chapter 1</h1><h1>Spring</h1></header>", s("<h1>Ice</h1>", s("<h2>Floes</h2>")))
        self.assertEqual(self.tree([part % one], [("Part One", "c1.xhtml")]), ["## Part One", "### Chapter 1", "### Spring", "#### Ice", "##### Floes"])

    def test_box_and_the_text_after_it(self):
        body = "<section><h1>Spring</h1>%s<aside><h1>The Mill</h1>%s</aside><h2>Ice</h2>%s</section>" % (TEXT, TEXT, TEXT)
        self.assertEqual(self.tree([body], [("Spring", "c1.xhtml")]), ["## Spring", "### The Mill", "### Ice"])

    def test_the_next_page_starts_anew(self):
        s = self.SEC
        body = s("<h1>Spring</h1>", s("<h1>Ice</h1>", s("<h1>Floes</h1>")))
        self.assertEqual(self.tree([body, "<h2>Colophon</h2>" + TEXT, s("<h2>Imprint</h2>")], [("Spring", "c1.xhtml")]), ["## Spring", "### Ice", "#### Floes", "### Colophon", "### Imprint"])

    def test_what_the_navigation_lists_side_by_side_stays_so(self):
        s = self.SEC
        body = s("<h1>Dedication</h1>", s('<h1 id="p">Preface</h1>'))
        self.assertEqual(self.tree([body], [("Dedication", "c1.xhtml"), ("Preface", "c1.xhtml#p")]), ["## Dedication", "## Preface"])


class Chapters(unittest.TestCase):
    def test_numbered_chapters_are_no_running_title(self):
        for titles in (["Chapter %d" % i for i in range(1, 7)], ["%d. The boat arrives." % i for i in range(1, 7)], ["Letter"] * 5):
            self.assertEqual(heads(read(novel(titles))), ["# " + TITLE] + ["## " + t for t in titles])
        self.assertEqual(len(heads(read(novel(["Chapter %d" % i for i in range(1, 7)], nav=False)))), 7)

    def test_title_repeated_on_every_page_is_one(self):
        b = novel(["Spring", "Summer", "Autumn", "Winter"])
        for i in range(1, 5):
            b["O/c%d.xhtml" % i] = b["O/c%d.xhtml" % i].replace("<body>", "<body><h3>Mill Press Classics</h3>")
        self.assertEqual(sum("Classics" in h for h in heads(read(b))), 1)

    def plain(self, opening, label, n=4, title="<p>%s</p>" % TITLE):
        t = ["The Arrival", "Salt and Rope", "Two Brothers", "The Long Table"][:n]
        return files([("t.xhtml", title)] + [("c%d.xhtml" % i, opening(i, x) + TEXT) for i, x in enumerate(t, 1)], [("Title Page", "t.xhtml")] + [(label(i, x), "c%d.xhtml" % i) for i, x in enumerate(t, 1)]), t

    def test_plain_lines(self):
        for opening, label, want in (
                (lambda i, x: '<p class="a">%s</p>' % x, lambda i, x: x, lambda i, x: x),
                (lambda i, x: '<p class="a">%s</p>' % x.upper(), lambda i, x: x, lambda i, x: x.upper()),
                (lambda i, x: '<p class="a">%s</p>' % x, lambda i, x: "%d. %s" % (i, x), lambda i, x: x),
                (lambda i, x: '<p>%d</p><p class="a">%s</p>' % (i, x), lambda i, x: "%d. %s" % (i, x), lambda i, x: "%d. %s" % (i, x)),
                (lambda i, x: '<div>Chapter %s</div><div class="a">%s</div>' % ("One Two Three Four".split()[i - 1], x), lambda i, x: "Chapter %d: %s" % (i, x), lambda i, x: "Chapter %d: %s" % (i, x)),
                (lambda i, x: "<p>%d</p>" % i, lambda i, x: "Chapter %d" % i, lambda i, x: "Chapter %d" % i),
                (lambda i, x: '<p><img src="a.png" alt="%s"/></p>' % x, lambda i, x: x, lambda i, x: x),
                (lambda i, x: "", lambda i, x: x, lambda i, x: x),
                (lambda i, x: '<h2>%d</h2><p class="a">%s</p>' % (i, x), lambda i, x: "%d %s" % (i, x), lambda i, x: "%d %s" % (i, x))):
            b, t = self.plain(opening, label)
            md = read(b)
            self.assertEqual(heads(md), ["# " + TITLE] + ["## " + want(i, x) for i, x in enumerate(t, 1)])
            for x in t:
                self.assertLessEqual(md.count(x) + md.count(x.upper()), 1)

    def test_titles_below_a_bar_of_links_and_in_other_words(self):
        rows = [("Genesis", ["The First Scroll,", "Commonly Called", "Genesis"]), ("1 Samuel", ["The First Book of Samuel"]), ("2 Samuel", ["The Second Book of Samuel"]), ("Ruth", ["Ruth"]),
                ("Esther", ["Esther"]), ("Esther (Greek)", ["Esther", "from the old Greek"]), ("Psalms", ["The Psalms"]), ("Psalm 151", ["Psalm 151"])]
        pages, nav = [], [(label, "b%d.xhtml" % k) for k, (label, _) in enumerate(rows)]
        for k, (label, lines) in enumerate(rows):
            bar = '<ul class="n"><li><a href="nav.xhtml">%s</a></li></ul><ul class="n"><li><a href="b%d.xhtml#c1">1</a></li><li><a href="b%d.xhtml#c2">2</a></li></ul>' % (label, k, k)
            title = max(lines, key=lambda t: ("Samuel" in t or t in label, len(t)))
            top = "".join('<div class="%s">%s</div>' % ("mt" if t == title else "sub", t) for t in lines)
            pages.append(("b%d.xhtml" % k, bar + top + "".join('<div class="n" id="c%d">%s%d</div><div class="p">%s</div>' % (c, "Psalm " if label == "Psalms" else "", c, " ".join(S)) for c in (1, 2))))
        self.assertEqual(heads(read(files(pages, nav))), ["# Genesis", "# The First Book of Samuel", "# The Second Book of Samuel", "# Ruth", "# Esther", "# Esther (Greek)", "# The Psalms", "# Psalm 151"])

    def test_no_heading_for_one_silent_page(self):
        b = novel(["Spring", "Summer", "Autumn"])
        b["O/c2.xhtml"] = PAGE % TEXT
        self.assertEqual(heads(read(b)), ["# " + TITLE, "## Spring", "## Autumn"])

    def test_lines_in_lists_and_tables_stay(self):
        cells = "".join("<tr><td id='r%d'>%s</td><td>4</td></tr>" % (i, x) for i, x in enumerate(["Oak", "Ash", "Elm", "Yew"]))
        b = files([("t.xhtml", "<h1>%s</h1><h2>Woods</h2>%s<table>%s</table>" % (TITLE, TEXT, cells))],
                  [(TITLE, "t.xhtml", [("Oak", "t.xhtml#r0"), ("Ash", "t.xhtml#r1"), ("Elm", "t.xhtml#r2"), ("Yew", "t.xhtml#r3")])])
        self.assertEqual(heads(read(b)), ["# " + TITLE, "## Woods"])

    def test_words(self):
        self.assertEqual(epubchap.words("CHAPTER IV. The Boat"), ["chapter", "4", "the", "boat"])
        self.assertEqual(epubchap.words("Chapter Four: the boat"), ["chapter", "4", "the", "boat"])
        self.assertTrue(epubchap._bare(epubchap.words("\uc81c12\uc7a5")) and epubchap._bare(epubchap.words("\u7b2c\u5341\u4e8c\u7ae0")) and epubchap._bare(["1"]))
        self.assertFalse(epubchap._bare(epubchap.words("Two Brothers")) or epubchap._bare(epubchap.words("The Boat")))
        self.assertEqual(epubchap._core(epubchap.words("\u7b2c\u4e00\u7ae0 \u7a93\u306e\u971c")), ["\u7a93", "\u306e", "\u971c"])

    def test_title_page_that_is_a_picture(self):
        b = novel(["Spring", "Summer"], first='<p><img src="t.jpg" alt="title page"/></p>')
        self.assertEqual(heads(read(b)), ["# " + TITLE, "## Spring", "## Summer"])


class Notes(unittest.TestCase):
    def one(self, mark, notes, more=()):
        b = files([("t.xhtml", "<h1>%s</h1>" % TITLE), ("c.xhtml", "<h1>Spring</h1><p>%s%s</p><p>%s</p>%s" % (" ".join(S), mark, " ".join(S[::-1]), notes)), *more], [(TITLE, "t.xhtml"), ("Spring", "c.xhtml")])
        return read(b)

    def test_kinds_of_markup(self):
        note = "Seen from the bank."
        for mark, notes in (
                ('<sup><a href="#n" id="r">1</a></sup>', '<p id="n"><a href="#r">1</a> %s</p>' % note),
                ('<a epub:type="noteref" href="#n">1</a>', '<aside epub:type="footnote" id="n"><p>%s</p></aside>' % note),
                ('<a epub:type="noteref" href="#n">*</a>', '<aside epub:type="footnote" id="n" hidden="hidden"><p>* %s</p></aside>' % note),
                ('<a class="footnote-ref" href="#n" id="r" role="doc-noteref"><sup>1</sup></a>', '<section role="doc-endnotes"><hr/><ol><li id="n"><p>%s<a href="#r" role="doc-backlink">&#8617;</a></p></li></ol></section>' % note),
                ('<a id="r" href="#n"><span>[1]</span></a>', '<div class="footnotes"><p><a id="n" href="#r">[1]</a> %s</p></div>' % note),
                ('<a href="#n" id="r"><sup>[1]</sup></a>', '<p><a href="#r" id="n">[1]</a>&#160;%s</p>' % note),
                ('<a id="r"></a>[<a href="#n">1</a>]', '<p><a id="n"></a>1 (<a href="#r">return</a>)<br/>[ %s ]</p>' % note),
                ('<a href="#n" id="r">[1]</a>', '<table><tr><td><a href="#r" id="n">[1]</a></td><td>%s</td></tr></table>' % note),
                ('<sup><a href="#n" id="r">1</a></sup>', '<dl><dt id="n"><a href="#r">1</a></dt><dd>%s</dd></dl>' % note)):
            md = self.one(mark, notes)
            self.assertEqual(len(re.findall(r"\[\^1\](?!:)", md)), 1, md)
            self.assertRegex(md, r"(?m)^\[\^1\]: (?:\[ )?%s" % re.escape(note), mark)
            self.assertEqual(md.count(note), 1)

    def test_words_that_carry_a_note(self):
        md = self.one(' The <a epub:type="annoref" href="#n">warrior</a> was brave.', '<aside epub:type="annotation" id="n"><p>The old print has warrier.</p></aside>')
        self.assertIn("The warrior[^1] was brave.", md)
        self.assertRegex(md, r"(?m)^\[\^1\]: The old print has warrier\.$")
        md = self.one(' The <a href="#n">warrior</a> was brave.', '<aside epub:type="annotation" id="n"><p>The old print has warrier.</p></aside>')
        self.assertIn("The warrior[^1] was brave.", md)

    def test_file_of_notes_with_its_heading(self):
        md = self.one('<sup><a href="n.xhtml#n" id="r">1</a></sup>', "", [("n.xhtml", '<p class="h">\uc8fc</p><p id="n"><a href="c.xhtml#r">1</a> Seen from the bank.</p>')])
        self.assertRegex(md, r"(?m)^## \uc8fc\n+(?:<!--.*-->\n+)?\[\^1\]: Seen from the bank\.$")

    def test_note_below_the_chapter_follows_its_paragraph(self):
        md = self.one('<sup><a href="#n" id="r">1</a></sup>', '<p id="n"><a href="#r">1</a> Seen from the bank.</p>')
        self.assertLess(md.index("[^1]: Seen"), md.index(S[2] + " " + S[1]))

    def test_notes_under_a_heading_stay(self):
        md = self.one('<sup><a href="#n" id="r">1</a></sup>', '<h2>Notes</h2><p id="n"><a href="#r">1</a> Seen from the bank.</p>')
        self.assertRegex(md, r"(?m)^### Notes\n+(?:<!--.*-->\n+)?\[\^1\]: Seen")

    def test_numbers_that_begin_again(self):
        c = '<h1>%s</h1><p>%s<sup><a href="#n" id="r">1</a></sup></p><p id="n"><a href="#r">1</a> Note of %s.</p>'
        md = read(files([("a.xhtml", c % ("Spring", S[0], "spring")), ("b.xhtml", c % ("Summer", S[1], "summer"))], [("Spring", "a.xhtml"), ("Summer", "b.xhtml")]))
        self.assertIn("[^1]: Note of spring.", md)
        self.assertIn("[^2]: Note of summer.", md)

    def test_what_is_no_note(self):
        for text in ('<p>See <a href="#x">1</a> and <a href="#y">2</a>.</p><h2 id="x">Ice</h2>%s<h2 id="y">Wind</h2>%s' % (TEXT, TEXT),
                     '<p>boats, <a href="#p1">1</a>, <a href="#p2">2</a></p><p id="p1">%s</p><p id="p2">%s</p>' % (S[0] * 3, S[1] * 3),
                     '<p><a href="#a">A</a> <a href="#b">B</a></p><p id="a">Ash</p><p id="b">Birch</p>',
                     '<p>1. How high was the river? <a href="#s1">1</a></p><h2>Answers</h2><p id="s1">Four feet.</p>'):
            md = read(files([("c.xhtml", "<h1>Spring</h1>" + text)], [("Spring", "c.xhtml")]))
            self.assertNotIn("[^", md)

    def test_marks(self):
        for t, k in (("[1]", "1"), ("\u00b9", "1"), ("\uff08\u6ce812\uff09", "12"), ("*", "*"), ("\u2020", "\u2020"), ("iv", "iv"), ("see 4", None), ("river", None)):
            self.assertEqual(epubnotes.canon(t), k, t)


class Page(unittest.TestCase):
    def page(self, body, off="", **k):
        return read(files([("t.xhtml", "<h1>%s</h1>" % TITLE), ("c.xhtml", "<h1>Spring</h1>%s%s" % (body, TEXT))], [(TITLE, "t.xhtml"), ("Spring", "c.xhtml")], **k), off)

    def test_ruby(self):
        self.assertIn("\u5c71\u8def\u3092\u767b\u308a", self.page("<p><ruby>\u5c71\u8def<rp>(</rp><rt>\u3084\u307e\u307f\u3061</rt><rp>)</rp></ruby>\u3092\u767b\u308a\u306a\u304c\u3089\u3001\u3053\u3046\u8003\u3048\u305f\u3002</p>"))

    def test_page_numbers(self):
        for mark in ('<span epub:type="pagebreak" id="p11">11</span>', '<span class="pagenum">[Pg 11]</span>', '<a class="pagenum" id="Page_11">11</a>', '<a id="page11"></a>[Pg 11]'):
            self.assertIn("The river rose 22 feet that year.", self.page("<p>The river %srose 22 feet that year.</p>" % mark), mark)
        self.assertIn("There were 11 boats.", self.page('<p>There were <span id="n">11</span> boats.</p>'))

    def test_pictures(self):
        md = self.page('<figure><img src="a.jpg" alt="The old weir"/><figcaption>The old weir</figcaption></figure><p><img src="b7.jpg" alt="b7.jpg"/></p>'
                       '<svg viewBox="0 0 6 8"><image width="6" height="8" xlink:href="i/cover.jpg"/></svg>')
        self.assertEqual(md.count("The old weir"), 1)
        self.assertNotIn(">b7.jpg<", md)
        self.assertIn("i/cover.jpg", md)

    def test_heading_that_is_a_picture(self):
        b = novel(['<img src="s.png" alt=""/>', "Summer"], nav=False)
        b.update(files([], [(TITLE, "t.xhtml"), ("Spring", "c1.xhtml"), ("Summer", "c2.xhtml")]) | {k: b[k] for k in ("O/b.opf",)})
        b["O/b.opf"] = b["O/b.opf"].replace("</manifest>", '<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/></manifest>')
        self.assertEqual([re.sub(r"\s*<.*", "", h) for h in heads(read(b))], ["# " + TITLE, "## Spring", "## Summer"])

    def test_boxes(self):
        md = self.page("")
        b = novel(["Spring", "Summer"])
        for i in (1, 2):
            b["O/c%d.xhtml" % i] = b["O/c%d.xhtml" % i].replace("<body>", "<body><header>Mill Press Classics</header>").replace("</body>", "<footer><p>Printed by hand in run %s.</p></footer></body>" % ("one", "two")[i - 1])
        md = read(b)
        self.assertNotIn("Classics", md)
        self.assertIn("Printed by hand in run one.", md)
        self.assertIn("Printed by hand in run two.", md)

    def test_verse_keeps_its_lines(self):
        want = "The orchard hums\nBee and fly\nThe swallows dip"
        for poem in ("<p>The orchard hums<br/>\nBee and fly<br/>\nThe swallows dip</p>", '<div class="poem"><div class="stanza"><div class="i0">The orchard hums</div><div class="i2">Bee and fly</div><div>The swallows dip</div></div></div>'):
            self.assertIn(want, self.page(poem))
        two = self.page("<p>The orchard hums<br/>Bee and fly<br/><br/>The swallows dip<br/>Over the pond</p>")
        self.assertIn("The orchard hums\nBee and fly\n\nThe swallows dip\nOver the pond", two)

    def test_wrapped_text_is_joined(self):
        rows = ["The keeper wrote down the height of the river every morning before the", "kettle boiled, and nobody on the quay remembered a colder winter than", "that one, not even the miller, who had seen more of them than all the", "others together."]
        self.assertIn(" ".join(rows), self.page("<p>%s</p>" % "<br/>\n".join(rows)))
        han = "\u670b\u53cb\u5011\u90fd\u4f86\u5230\u6cb3\u908a\u770b\u6c34\uff0c\u5b88\u9598\u7684\u4eba\u6bcf\u5929\u65e9\u6668\u8a18\u4e0b\u6c34\u7684\u9ad8\u5ea6\uff0c\u78e8\u574a\u7684\u4e3b\u4eba\u4e5f\u8a18\u4e0d\u5f97\u6709\u6bd4\u90a3\u5e74\u66f4\u51b7\u7684\u51ac\u5929\uff0c\u5927\u5bb6\u90fd\u4e0d\u8aaa\u8a71\u3002"
        self.assertIn(han, self.page("<p>%s<br/>\n%s</p>" % (han[:32], han[32:])))

    def test_numbers_at_the_edge_of_the_page(self):
        def lines(body, off=""):
            f = files([("c1.xhtml", "<h1>One</h1>" + body + TEXT)], [("One", "c1.xhtml")])
            f["O/s.css"] = ".n{float:right} .a{position:absolute;right:4%} .cap{float:left;font-size:3em}"
            return read(f, off)
        verse = '<p>Then we walked to the meadow,<span class="n">10</span><br/>And baked <i>apples</i><span class="a">11</span> for an hour.</p>'
        self.assertIn("to the meadow, 10\nAnd baked apples 11 for an hour.", lines(verse))
        self.assertIn("to the meadow,10\n", lines(verse, "-bookbeside"))
        self.assertIn("\nThe boat was late", lines('<p><span class="cap">T</span>he boat was late that evening.</p>'))

    def test_lines_with_marks_are_a_list(self):
        self.assertNotIn("nets\n- ", self.page("<p>Take these:<br/>- nets<br/>- rope<br/>- salt</p>").replace("- nets\n- rope", "ok"))


class Damage(unittest.TestCase):
    def setUp(self):
        self.book = novel(["Spring", "Summer"])
        self.want = ["# " + TITLE, "## Spring", "## Summer"]

    def change(self, **k):
        b = dict(self.book)
        for name, f in k.items():
            name = {"opf": "O/b.opf", "nav": "O/nav.xhtml", "c1": "O/c1.xhtml", "box": "META-INF/container.xml"}[name]
            b[name] = f(b[name])
        return b

    def test_the_book_is_found_anyway(self):
        def cut(t):
            return t[:t.index("<spine")] + "<spine/></package>"
        cases = {"spine without files": self.change(opf=cut), "unknown ids": self.change(opf=lambda t: t.replace('idref="i', 'idref="x')), "container names nothing": self.change(box=lambda t: CONTAINER % "x/y.opf"),
                 "no container": {k: v for k, v in self.book.items() if "container" not in k}, "a folder too much": self.change(opf=lambda t: t.replace('href="c', 'href="Text/c')),
                 "capitals": self.change(opf=lambda t: t.replace("c1.xhtml", "C1.XHTML")), "comments": self.change(opf=lambda t: t.replace("<dc:title>", "<!-- x --><dc:title><!-- y -->").replace("<manifest>", "<manifest><!-- z -->")),
                 "entities": self.change(opf=lambda t: t.replace("A Year", "A&nbsp;Year")), "broken xml": self.change(opf=lambda t: t.replace("</metadata>", "</metadat>")),
                 "no package": {k: v for k, v in self.book.items() if "opf" not in k}, "utf-16": self.change(c1=lambda t: t.replace("utf-8", "utf-16").encode("utf-16")),
                 "prefix": self.change(c1=lambda t: re.sub(r"<(/?)(?=[a-z])", r"<\1h:", t.replace("<!DOCTYPE html>", "")).replace("xmlns=", "xmlns:h="))}
        for name, b in cases.items():
            with self.subTest(name):
                got = heads(read(b))
                self.assertEqual([h.lstrip("# ") for h in got], [h.lstrip("# ") for h in self.want])
                self.assertEqual(got, self.want) if name != "no package" else None

    def test_names_with_blanks_and_letters(self):
        b = {k.replace("c1.xhtml", "\ubd04 \uc774\uc57c\uae30.xhtml"): v for k, v in self.book.items()}
        b["O/b.opf"] = b["O/b.opf"].replace("c1.xhtml", quote("\ubd04 \uc774\uc57c\uae30.xhtml"))
        b["O/nav.xhtml"] = b["O/nav.xhtml"].replace("c1.xhtml", "\ubd04 \uc774\uc57c\uae30.xhtml")
        self.assertEqual(heads(read(b)), self.want)

    def test_missing_and_empty_parts(self):
        for b in ({k: v for k, v in self.book.items() if "c1" not in k}, self.change(c1=lambda t: ""), self.change(c1=lambda t: t[:150])):
            self.assertEqual(heads(read(b))[-1], "## Summer")
        self.assertIn("## Summer", read(self.change(nav=lambda t: "\x00 no page")))

    def test_cut_archives(self):
        data = pack(self.book)
        for k in range(0, len(data), max(1, len(data) // 25)):
            try:
                read(data[:k])
            except UnsupportedFormat:
                pass

    def test_damaged_style_sheet(self):
        data = bytearray(pack(self.book))
        with zipfile.ZipFile(io.BytesIO(bytes(data))) as z:
            i = z.getinfo("O/s.css")
        at = i.header_offset + 30 + len("O/s.css")
        data[at:at + 3] = b"\xff\xff\xff"
        self.assertEqual(heads(read(bytes(data))), self.want)


if __name__ == "__main__":
    unittest.main()
