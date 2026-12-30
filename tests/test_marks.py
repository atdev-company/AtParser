"""Readings with damaged marks."""
import html
import random
import re
import time
import unittest
from unittest.mock import patch

from PIL import Image

from atparser.mopd import core, docpic, marks, notation, pipeline, salvage
from test_second_look_flow import Views, png, run

LOGO = '<figure data-type="logo">\n<picture_text>Acme\nHarbour</picture_text>\n<picture_description>A blue logo.</picture_description>\n</figure>'
CHART = ('<figure data-type="chart">\n<figcaption>Fig. 2</figcaption>\n<picture_text>Sales by town</picture_text>\n'
         "<table border=1><tr><td>Town</td><td>Sales</td></tr><tr><td>Orrin</td><td>40</td></tr></table>\n"
         "<picture_description>Orrin sells most.</picture_description>\n</figure>")
TABLE = "<table border=1><tr><td>Town</td><td>Sales</td></tr><tr><td>Orrin</td><td>40</td></tr></table>"
PAGE = "\n\n".join(["<page_header>Harbour news</page_header>", "# Ships", "Two ships came in.", CHART, TABLE + "\n<footnote>* in boxes</footnote>",
                    "- one\n- two", "$$\nE = mc^2\n$$", "```python\nif a < b:\n    print(a)\n```", "<page_number>7</page_number>"])


def mend(text):
    return marks.restore(marks.clean(text))


def result(raw, *faults, finish="stop"):
    return dict(raw=raw, finish=finish, ntok=1, violations=list(faults))


def read(raw, *faults):
    info = dict(readings=[], warnings=[])

    class Reader:
        batch_size = 4

        def read(self, images):
            return [result(raw, *faults) for _ in images]
    return next(pipeline._predict(Reader(), iter([({"page": 1}, None)]), info))[1]


def told(text):
    return " ".join(re.findall(r"(?s)<picture_description>(.*?)</picture_description>", text)).split()


def printed(text):
    text = re.sub(r"(?s)<picture_description>.*?</picture_description>", " ", text)
    return re.sub(r"<[^<>]*>", " ", text).split()


class Sound(unittest.TestCase):
    def test_a_sound_reading_stays_as_it_is(self):
        for text in (LOGO, CHART, TABLE, PAGE, "A plain line.", "a < b and c > d", "$a<b>c$ and <b>bold</b>", LOGO + "\n\n" + LOGO, "Mail <kim@example.org>",
                     "see <Fig. 2>", '<figure data-type="table_image">\n' + TABLE + "\n</figure>", "~~~\n<figure>\n~~~", "Price 5$ or 6$$"):
            self.assertEqual(mend(text), text)

    def test_the_nearest_sound_reading_is_found(self):
        for text in (LOGO, CHART, PAGE):
            for m in re.finditer(r"</?[a-z_]+(?: [^<>]*)?>", text):
                if m[0].startswith("</table") or re.match(r"</?t[rd]", m[0]):
                    continue
                for new in ("", m[0] * 2):
                    out = mend(text[:m.start()] + new + text[m.end():])
                    self.assertEqual(printed(out), printed(text), (m[0], new))
                    self.assertEqual(told(out), told(text), (m[0], new))

    def test_random_damage_keeps_words_and_time(self):
        rng = random.Random(5)
        for _ in range(400):
            text = PAGE
            for _ in range(rng.randint(1, 3)):
                m = rng.choice(list(re.finditer(r"</?(?!code)[a-z_]+(?: [^<>]*)?>", text)))
                text = text[:m.start()] + rng.choice(("", m[0] * 2, "</figure>", "<picture_text>", "</td>")) + text[m.end():]
            began = time.time()
            out = mend(text)
            self.assertLess(time.time() - began, 1)
            self.assertEqual(sorted(printed(out) + told(out)), sorted(printed(PAGE) + told(PAGE)), text)
            self.assertEqual(mend(out), out)


class Figures(unittest.TestCase):
    def test_the_description_does_not_become_print(self):
        self.assertEqual(mend(LOGO.replace("</picture_text>\n<picture_description>", "</picture_description>\n<picture_text>")), LOGO)
        self.assertEqual(mend(LOGO.replace("</picture_description>", "")), LOGO)
        self.assertEqual(mend(LOGO.replace("</picture_text>", "")), LOGO)
        self.assertEqual(mend(LOGO.replace("</figure>", "")), LOGO)

    def test_many_lines_are_no_description(self):
        lines = "\n".join(["Ferry", "Harbour", "Lighthouse", "Market", "Station", "Town hall"])
        plan = '<figure data-type="map">\n<picture_text>' + lines + "</picture_text>\n<picture_description>A plan of the town with six places.</picture_description>\n</figure>"
        self.assertEqual(mend(plan.replace("<picture_text>", "<picture_description>").replace("</picture_text>\n<picture_description>", "\n")), plan)
        only = LOGO.replace("Acme\nHarbour", lines).replace("\n<picture_description>A blue logo.</picture_description>", "")
        self.assertEqual(mend(only.replace("picture_text", "picture_description")), only)
        two = LOGO.replace("A blue logo.", "A blue logo\nof a shipping company.")
        self.assertEqual(mend(two), two)

    def test_a_figure_without_its_first_mark(self):
        out = mend("Text before.\n\n" + LOGO.replace('<figure data-type="logo">\n', ""))
        self.assertEqual(out, "Text before.\n\n" + LOGO.replace("logo\"", 'other"'))

    def test_a_loose_line_does_not_split_a_closed_figure(self):
        out = mend(CHART.replace("</picture_text>\n", "</picture_text>\nloose words\n"))
        self.assertEqual(out.count("<figure"), 1)
        self.assertEqual(told(out), told(CHART))
        self.assertIn("loose words", out)

    def test_a_caption_stands_first_or_last(self):
        chart = CHART.replace("<figcaption>Fig. 2</figcaption>\n", "")
        out = mend(chart.replace("<table border=1>", "<table -->border=1>"))
        self.assertNotIn("<figcaption>", out)
        self.assertLess(out.index("border=1>"), out.index("</picture_text>"))
        between = chart.replace("</picture_text>\n", "</picture_text>\n<figcaption>Fig. 2</figcaption>\n")
        self.assertEqual(mend(between), between)
        self.assertEqual(mend(between.replace("</table>", "")), between)

    def test_a_figure_stands_alone(self):
        self.assertEqual(mend(LOGO + "  Scan me"), LOGO + "\n\nScan me")

    def test_no_figure_inside_of_a_figure(self):
        inner = CHART.replace("<td>40</td>", f"<td>{LOGO}</td>")
        out = mend(inner)
        self.assertEqual(out.count("<figure"), 1)
        self.assertIn("Acme", out)
        self.assertNotIn("A blue logo.", out)


class Tables(unittest.TestCase):
    def test_cells_without_their_marks(self):
        for old, new in (("</td><td>Sales", "<td>Sales"), ("</td></tr><tr>", "</tr><tr>"), ("</tr></table>", "</table>"), ("</td></tr></table>", ""), ("<table border=1><tr>", "<tr>")):
            out = mend(TABLE.replace(old, new, 1))
            self.assertEqual(printed(out), printed(TABLE), (old, out))
            self.assertEqual(out.count("<tr"), 2)
            self.assertEqual((out.count("<td"), out.count("</td>"), out.count("</table>")), (4, 4, 1), out)

    def test_a_loose_cell_mark_glues_no_words(self):
        self.assertEqual(mend("<td>a</td><td>b</td>").split(), ["a", "b"])
        self.assertEqual(mend("one</td> two"), "one two")
        self.assertEqual(mend("the <td> element"), "the &lt;td&gt; element")

    def test_marks_of_a_page_in_a_cell(self):
        for piece in ("<page_footer>x</page_footer>", "</page_header>", "<caption>x</caption>", "<page_number>"):
            words = re.sub("<[^<>]*>", "", piece)
            for text in (TABLE, CHART):
                raw = text.replace("<td>Orrin", "<td>" + piece + "Orrin")
                for out in (mend(raw), salvage.repair(raw)):
                    self.assertEqual(printed(out), printed(text.replace("<td>Orrin", "<td>" + words + " Orrin")), (piece, out))
                    self.assertEqual((out.count("<table"), out.count("<td"), out.count("</td>")), (1, 4, 4), (piece, out))

    def test_a_table_in_a_cell_of_a_figure(self):
        whole = CHART.replace("<td>40</td>", f"<td>{TABLE}</td>")
        out = salvage.repair(whole)
        self.assertEqual((printed(out), out.count("<table"), out.count("<tr"), out.count("</table>")), (printed(whole), 2, 4, 2))
        deep = TABLE
        for _ in range(5):
            deep = TABLE.replace("<td>40</td>", f"<td>{deep}</td>")
        out = salvage.repair(deep)
        self.assertEqual((printed(out), out.count("<table"), out.count("</table>"), out.count("<tr"), out.count("</tr>")), (printed(deep), 3, 3, 6, 6))
        self.assertEqual(out.count("<td"), out.count("</td>"))

    def test_the_stump_of_a_mark(self):
        self.assertEqual(mend(TABLE.replace("</td></tr></table>", "</t<table border=1><tr><td>x</td></tr></table>")).count("</t<"), 0)
        self.assertEqual(printed(mend(TABLE.replace("Orrin", "</\ud56d\uad6c"))), printed(TABLE.replace("Orrin", "\ud56d\uad6c")))
        self.assertEqual(mend("a<b<c and w/</b>"), "a<b<c and w/</b>")

    def test_a_table_with_a_stamp_in_a_cell_is_no_chart(self):
        stamp = '<figure data-type="stamp">\n<picture_text>Paid</picture_text>\n</figure>'
        for cell in (stamp, "<picture_text>Paid</picture_text>"):
            out = mend(TABLE.replace("Orrin", cell + "Orrin") + "\n<picture_text>Harbour</picture_text>")
            self.assertRegex(out, r"(?s)\A<table.*Paid.*</figure>Orrin</td>.*</table>\n\n<figure.*Harbour")

    def test_cell_marks_that_lost_their_first_character(self):
        for old, new in (("<td>Orrin", "td>Orrin"), ("Orrin</td>", "Orrin/td>"), ("<tr><td>Orrin", "tr><td>Orrin"), ("</tr></table>", "/tr></table>"), ("</table>", "/table>")):
            self.assertEqual(mend(TABLE.replace(old, new)), TABLE, new)
        self.assertEqual(mend("w/td and std>1"), "w/td and std>1")

    def test_a_table_that_is_closed_closes_its_cells(self):
        out = salvage._balance("<table><tr><td>a<figure><picture_text>b</picture_text></table>")
        self.assertEqual(out.replace("\n", ""), "<table><tr><td>a<figure data-type=\"other\"><picture_text>b</picture_text></figure></td></tr></table>")

    def test_a_figure_holds_tables_in_the_cells_of_its_table(self):
        inner = TABLE.replace("<td>40</td>", f"<td>{TABLE}</td>")
        child, = core._CHILD.finditer("<figure>" + inner + "</figure>")
        self.assertEqual((child[0], child[1]), (inner, "table"))
        began = time.time()
        list(core._CHILD.finditer("<table><tr><td>" * 3000))
        self.assertLess(time.time() - began, 5)


class Halves(unittest.TestCase):
    def test_marks_that_lost_characters(self):
        for old, new in (("<picture_description>", "<picture_descriptio"), ("<picture_description>", "<picture_description"), ("</picture_text>", "</picturext>"),
                         ("</picture_text>", "/picture_text>"), ("</figure>", "</figure"), ('"logo">', '"logo'), ('"logo">', '"lo\u2028go">'), ("<figure", "figure")):
            self.assertEqual(mend(LOGO.replace(old, new)), LOGO, new)

    def test_every_mark_that_lost_its_first_its_last_or_an_inner_character(self):
        for text in (LOGO, CHART.replace("<td>Town</td>", '<td colspan="2">Town</td>'), PAGE, TABLE.replace("td>", "th>")):
            whole = salvage.repair(text)
            for m in re.finditer(r"</?[a-z_]+(?: [^<>]*)?>", text):
                half = len(m[0]) // 2
                for left in (m[0][1:], m[0][2:], m[0][:-1], m[0][:-2], m[0][:half] + m[0][half + 1:]):
                    if left != '<td colspan="2':
                        self.assertEqual(salvage.repair(text[:m.start()] + left + text[m.end():]), whole, (m[0], left))

    def test_a_whole_other_mark_is_no_rest_of_a_mark(self):
        first, more = '<figure data-type="natural_image">\n', "<picture_description>"
        self.assertEqual(salvage.repair(f"{first}{more}{more}{more}A blue sign.\n</figure>"), f"{first}{more}A blue sign.</picture_description>\n</figure>")
        self.assertEqual(salvage.repair(f"{first}{more}Acme\nHarbour{more}\n{more}{more}A blue sign.</picture_description>\n</figure>"),
                         f"{first}<picture_text>Acme\nHarbour</picture_text>\n{more}A blue sign.</picture_description>\n</figure>")

    def test_a_number_behind_a_cut_span_may_be_printed(self):
        table = "<table border=1><tr><td%s</td><td>Sales</td></tr></table>"
        for left, cell in (('>240 mg', ">240 mg"), (' colspan="240 mg', ">240 mg"), (' colspan="2"240 mg', ' colspan="2">240 mg'),
                           (' colspan="2" rowspan="3 days', ' colspan="2">3 days'), (" colspa240 mg", ">240 mg"), (' colsan="2">240 mg', ' colspan="2">240 mg')):
            self.assertEqual(salvage.repair(table % left), table % cell)

    def test_what_is_printed_is_no_rest_of_a_mark(self):
        code = "<td>a > b</td><td>> 5</td></tr><tr><td>List<T></td><td>x < d></td></tr></table>"
        for text in ("<table border=1><tr>" + code, "Sign up\n  data-type=\"foo\"\n>", "the table>\nable to\nfigure> 1", "Press td> or tr>"):
            out = salvage.repair(text + "\n\n" + LOGO.replace("</picture_text>", ""))
            self.assertEqual(re.findall(r"\w+", html.unescape(re.sub(r"</?(?:t[rd]|table)\b[^<>]*>", " ", out[:out.index("<figure")]))), re.findall(r"\w+", re.sub(r"</?(?:t[rd]|table)\b[^<>]*>", " ", text)), text)

    def test_characters_that_got_into_a_mark(self):
        for old, new in (("</picture_text>", "</picture_`text>"), ("<picture_text>", "<picture_<style>text>"), ("</picture_description>", "</pict|ure_description>"),
                         ("<figure ", "<figure| "), ("<figure ", "<figure[x]( "), ("<figure ", "<figure<style> ")):
            self.assertEqual(mend(LOGO.replace(old, new)), LOGO, new)
        for kind in ('data-type="data-type="logo"', 'data-type=```"logo"', 'data-type="lo---go"', 'data-type```="logo"', '```data-type="logo"', "data-type=logo"):
            self.assertEqual(mend(LOGO.replace('data-type="logo"', kind)), LOGO, kind)
        for text in ("Write <page number> here", "Press <any other key>", "<table name>"):
            self.assertEqual(re.sub("&lt;", "<", re.sub("&gt;", ">", mend(text))), text)

    def test_a_tag_without_its_end_hides_no_words(self):
        for label in ("<5 kg", "< 5 %", "<0.05", "<<!--Acme"):
            self.assertIn(label.lstrip("<! -"), salvage.repair(LOGO.replace("Acme\nHarbour", label)[:-10]))
        for tag in ("<p<!--", "<pic<![CDATA[", "<b", "</x"):
            for text in (LOGO.replace("Acme", tag + " Acme"), TABLE.replace("Orrin", tag + " Orrin"), f"<page_header>Ships {tag} came</page_header>\n\n{TABLE}"):
                out = salvage.repair(text)
                self.assertNotRegex(out, r"<[^<>]*(?:<|\Z)")
                self.assertEqual(re.findall(r"[A-Z][a-z]+", re.sub("<[^<>]*>", " ", out)), re.findall(r"[A-Z][a-z]+", re.sub("<[^<>]*>", " ", text.replace(tag, ""))), text)
        self.assertEqual(mend("It says $a<b$ here.\n\n" + LOGO), "It says $a<b$ here.\n\n" + LOGO)

    def test_what_the_end_cut_off(self):
        for tail in ("<", "</", "<table bor", "</pict", '<figure data-type="lo'):
            self.assertEqual(mend(LOGO + "\n\n" + tail).strip(), LOGO, tail)
        for text in ("x < 3", "if (a<table && b)", "x <"):
            self.assertEqual(mend(text), text)
        self.assertEqual(mend(TABLE[:TABLE.index("Orrin")] + "Orrin<"), TABLE.replace("<td>40</td>", ""))

    def test_a_reading_that_was_cut_off_is_told_from_one_with_wrong_marks(self):
        for text in (LOGO, TABLE, "Words", LOGO[:-len("\n</figure>")], LOGO[:-3], LOGO + "\n</table>", LOGO.replace("</picture_text>", ""), LOGO + "\n\nWords", TABLE[:-4], ""):
            self.assertFalse(marks.cut_off(text), text)
        for text in ('<figure data-type="logo">\n<picture_text>Acme', TABLE[:-8], TABLE[:-13], TABLE[:-15], TABLE + "\n<picture_te", LOGO[:LOGO.index("blue")]):
            self.assertTrue(marks.cut_off(text), text)

    def test_known_names_are_not_near_each_other(self):
        text = "<table border=1><caption>Table 1</caption><tr><td>a</td></tr></table>"
        self.assertEqual(mend(text), text)
        self.assertEqual(mend("<projects> <string> <iostream>"), "<projects> <string> <iostream>")


class CodeAndFormulas(unittest.TestCase):
    def test_a_fence_without_partner(self):
        self.assertEqual(mend("```python\nx = 1"), "```python\nx = 1\n```")
        self.assertEqual(mend("A page\n\n````\n\n# Title\n\nGoes on."), "A page\n\n\n# Title\n\nGoes on.")
        self.assertEqual(mend("```\n" + LOGO), LOGO)
        self.assertEqual(mend("```python\nx = 1\n\n" + LOGO), "```python\nx = 1\n```\n\n" + LOGO)
        self.assertEqual(mend("```python\n" + TABLE), TABLE)
        self.assertEqual(mend(LOGO.replace("Acme\n", "Acme\n```\n")), LOGO)

    def test_a_formula_without_partner(self):
        self.assertEqual(mend("$$\nE = mc^2\n\nWords"), "$$\nE = mc^2\n$$\n\nWords")
        self.assertEqual(mend("$$E = mc^2"), "$$E = mc^2$$")
        self.assertEqual(mend("$$\n$$x = 1\ny\n$$"), "$$x = 1\ny\n$$")

    def test_a_lone_formula_mark_in_a_figure(self):
        for old, new in (("<picture_text>", "$$\n<picture_text>"), ("Acme\n", "Acme\n$$\n"), ("</figure>", "$$\n</figure>")):
            self.assertEqual(mend(LOGO.replace(old, new)), LOGO)
        self.assertEqual(mend(LOGO.replace("Acme\nHarbour", "$$x = 1")), LOGO.replace("Acme\nHarbour", "$$x = 1$$"))
        self.assertEqual(mend("Meals $$\n\nDrinks $"), "Meals $$\n\nDrinks $")

    def test_a_formula_ends_with_its_own_lines(self):
        self.assertEqual(mend("Tide\n$$h = 2t\nHarbour"), "Tide\n$$h = 2t$$\nHarbour")
        self.assertEqual(mend("Tide\nh = 2t$$\nHarbour"), "Tide\n$$h = 2t$$\nHarbour")
        self.assertEqual(mend("The tide\n$$\nh = 2t\n+ 1\nHarbour"), "The tide\n$$\nh = 2t\n+ 1\n$$\nHarbour")
        self.assertEqual(mend("The tide\nh = 2t\n$$"), "The tide\n$$\nh = 2t\n$$")
        self.assertEqual(mend("Ferry\n$$\nTide"), "Ferry\nTide")
        self.assertEqual(mend("Fare 5 $$\nh = 2t"), "Fare 5 $$\nh = 2t")

    def test_a_tag_in_a_formula_does_not_act(self):
        for tag in ("<script>", "<pre>", "<!--", "<![CDATA[", "<style>", "<textarea>"):
            for text in (f"$$\nE = {tag}mc^2\n$$", f"The tide $x_1 {tag} 2$ falls"):
                for out in (mend(text), marks.inert(text) if tag == "<script>" else mend(text)):
                    self.assertNotIn(tag, out)
                    self.assertIn("\\lt ", out)
                    self.assertIsNone(pipeline._UNSAFE.search(out), out)
        self.assertEqual(mend("$$\nA < base \\cdot h\n$$"), "$$\nA \\lt base \\cdot h\n$$")
        for text in ("$$a<b>c$$", "$$\na < b\n$$", "It says $a<b>c$ here"):
            self.assertEqual(mend(text), text)
        self.assertEqual(mend("From $5 <pre> or $6"), "From $5 &lt;pre&gt; or $6")

    def test_a_mark_that_got_into_a_formula_goes(self):
        for mark in ("<tr>", "</td>", "<page_header>", "</page_footer>", "<checkbox_selected>", "</checkbox_selected>", "</picture_text>"):
            self.assertEqual(mend(f"Tide\n\n$$\nx_1 {mark}+ \\frac{{a}}{{b}}\n$$\n\nHarbour"), "Tide\n\n$$\nx_1 + \\frac{a}{b}\n$$\n\nHarbour", mark)
        self.assertEqual(mend("$$\nk \\cdot<tr>h\n$$"), "$$\nk \\cdot h\n$$")
        for mark in ("</checkbox_selected>", "</page_header>", "</page_footer>"):
            self.assertEqual(mend(f"Tide\n\n$$\nx_1 = 2\n$${mark}\n\nHarbour"), "Tide\n\n$$\nx_1 = 2\n$$\n\nHarbour", mark)
        out = mend("<figure data-type=\"logo\">\n<picture_text>Acme\n$$\n</picture_text>\n</figure>\n\n$$\nx_1 = 2\n$$")
        self.assertIn("<picture_text>Acme\n</picture_text>\n</figure>", out)
        self.assertIn("$$\nx_1 = 2\n$$", out)

    def test_code_begins_at_the_start_of_a_line(self):
        for text in (LOGO.replace("A blue", "A ```blue"), LOGO.replace("Harbour", "Harbour ```"), "Type ``` to begin.\n\n" + LOGO, TABLE.replace("Orrin", "```Orrin")):
            self.assertEqual(salvage.repair(text), text)
            self.assertTrue(salvage._valid(text), text)
        for end in ("```", "`````"):
            self.assertEqual(salvage.repair(f"```python\nx = 1\n{end}\n\n" + LOGO[:-10]), f"```python\nx = 1\n{end}\n\n" + LOGO)
        self.assertEqual(salvage.repair("~~~python\nx = 1"), "~~~python\nx = 1\n~~~")

    def test_prices_are_no_formula(self):
        menu = "# Menu\n\nStarters $$\n\n<table border=1><tr><td>Fish</td><td>$$</td></tr><tr><td>Beef</td><td>$$$</td></tr></table>"
        for text in (menu, menu.replace("$$", "```"), LOGO.replace("Acme", "Acme $$") + "\n\n" + TABLE.replace("40", "$$")):
            self.assertEqual(mend(text), text)
            self.assertEqual(salvage.repair(text), text)
            self.assertTrue(salvage._valid(text), text)
            self.assertEqual(read(text, "unopened:</table>"), text)
        self.assertEqual(mend("$$x = 1\n$$\n\\sin(x)\n$$"), "$$x = 1\n$$\n$$\n\\sin(x)\n$$")

    def test_a_lone_formula_mark_before_words_opens_nothing(self):
        self.assertEqual(mend("# Food\n\n$$ Italian, by the harbour\n\nOpen daily"), "# Food\n\n\\$\\$ Italian, by the harbour\n\nOpen daily")
        for text in ("# Food\n\nItalian $$\n\nOpen daily", LOGO.replace("Acme", "$$ Acme"), TABLE.replace("Orrin", "$$ Orrin"), "$$\\sin x$$ is the tide"):
            self.assertEqual(mend(text), text)

    def test_a_fence_beside_a_figure_opens_nothing(self):
        for fence in ("```", "~~~~"):
            self.assertEqual(re.sub("\n{3,}", "\n\n", mend(LOGO + fence + "\n\n# Ships\n\nTide")), LOGO + "\n\n# Ships\n\nTide")
        self.assertEqual(mend(LOGO + "```python\nx = 1\n```\n\nTide"), LOGO + "\n\n```python\nx = 1\n```\n\nTide")

    def test_words_beside_a_lone_fence_stay(self):
        for words in ("Show error", "Halden", "\u2212 10 kg", "-10", "\ud56d\uad6c"):
            self.assertEqual(mend(LOGO.replace("Harbour", "```" + words + "\nHarbour")), LOGO.replace("Harbour", words + "\nHarbour"))
            self.assertEqual(mend("Ships\n\n~~~" + words + "\nTide"), "Ships\n\n" + words + "\nTide")
            self.assertEqual(mend("Ships\n\n```" + words + "\nx = 1\n```\n\nTide"), "Ships\n\n```\n" + words + "\nx = 1\n```\n\nTide")
        self.assertEqual(mend(LOGO.replace("Harbour", "```python\nHarbour")), LOGO)

    def test_nothing_printed_is_nothing(self):
        for text in ("```\n```", "$$$$", "$$\n$$", "&nbsp;", "<br>", " \n"):
            self.assertEqual(mend(text), "", text)
        self.assertEqual(mend("-"), "-")

    def test_an_element_that_holds_nothing_goes(self):
        for text in ("<picture_text></picture_text>", '<figure data-type="map">\n<picture_text> </picture_text>\n</figure>', '<figure data-type="chart">\n<table border=1></table>\n</figure>', "<page_header></page_header>"):
            self.assertEqual(mend(text), "", text)
        self.assertEqual(mend(LOGO.replace("Acme\nHarbour", "")), LOGO.replace("<picture_text>Acme\nHarbour</picture_text>\n", ""))
        self.assertEqual(mend("Words\n\n<figure data-type=\"map\">\n</figure>\n\nMore"), "Words\n\nMore")
        self.assertEqual(mend(TABLE.replace("40", "")), TABLE.replace("40", ""))


class Characters(unittest.TestCase):
    def test_characters_that_no_file_takes(self):
        out = mend("a\ud800b\x00c\u202ed\ufffee\x0bf")
        self.assertEqual(out, "abcde\nf")
        out.encode("utf-8")

    def test_the_reader_cleans_every_answer(self):
        self.assertEqual(notation.repair(result("Tide\udfff table\x00"))["raw"], "Tide table")
        self.assertEqual(notation.repair(result("Tide\udfff", "unclosed:<table>"))["raw"], "Tide")


class PrintedTags(unittest.TestCase):
    def test_tags_that_change_what_follows(self):
        self.assertEqual(mend("Card <S>\n\nNo. 14"), "Card &lt;S&gt;\n\nNo. 14")
        self.assertEqual(mend("a <textarea>\nb"), "a &lt;textarea&gt;\nb")
        self.assertEqual(mend("<b>bold</b> <pre>x</pre>"), "<b>bold</b> <pre>x</pre>")

    def test_source_code_of_a_page_is_read(self):
        code = '<!DOCTYPE html>\n<html>\n<script src="a.js"></script>\n<p onclick="go()">Tide table</p>\n</html>'
        self.assertIsNone(re.search(r"<(?:script|p|html|!)", marks.inert(code)))
        out = read(code)
        self.assertIn("Tide table", out)
        self.assertIn("&lt;script", out)
        self.assertFalse(pipeline._UNSAFE.search(out))
        fenced = "```html\n" + code + "\n```"
        self.assertEqual(read(fenced), fenced)

    def test_an_active_tag_never_gets_through(self):
        for text in ("<script>x</script>", "a <img src=x onerror=y> b", "<iframe src='//x'>", "<svg/onload=x>", "```\nx\n```\n<object data=x>", LOGO.replace("Acme", "<style>*{}</style>")):
            out = read(text)
            self.assertIsNone(re.search(r"<(?:script|img|iframe|svg|object|style)", out), text)
        self.assertTrue(marks.Active.search("<script>"))

    def test_characters_without_width_leave_a_mark(self):
        text = '<table border=1><tr><td colspan%s="2">Stairs</td></tr><tr><td>a</td><td>b%s</td></tr></table>'
        for c in ("\ufeff", "\u200b", "\u200e", "\u2060", "\xad", "\x1c"):
            self.assertEqual(marks.clean(text % (c, "")), text % ("", ""))
        self.assertEqual(marks.clean(text % ("", "\u200c")), text % ("", "\u200c"))
        self.assertEqual(marks.clean("\ufeffLine"), "Line")

    def test_a_figure_mark_in_the_place_of_the_end_of_the_lettering(self):
        self.assertEqual(mend(LOGO.replace("</picture_text>", '<figure data-type="logo">')), LOGO)
        self.assertEqual(mend(CHART.replace("</picture_text>", '<figure data-type="chart">')), CHART)
        self.assertEqual(mend("Ships\n\n" + LOGO + "\n\n" + CHART), "Ships\n\n" + LOGO + "\n\n" + CHART)

    def test_one_mark_of_a_table_in_the_place_of_another(self):
        head, row, last = "<tr><td>Category</td><td>Value</td></tr>", "<tr><td>Design</td><td>24</td></tr>", "<tr><td>Planning</td><td>32</td></tr>"
        table = f"<table border=1>{head}{row}{last}</table>"
        marks_of = [m for m in re.finditer(r"<[^<>]*>", row)]
        for m in marks_of:
            for other in ("<tr>", "</tr>", "<td>", "</td>", ""):
                with self.subTest(mark=m[0], at=m.start(), other=other):
                    self.assertEqual(mend(table.replace(row, row[:m.start()] + other + row[m.end():])), table)
        group = '<table border=1><tr><td>Group</td><td>Name</td></tr><tr><td rowspan="3">A</td><td>1</td></tr><tr><td>2</td></tr><tr><td>3</td></tr></table>'
        for m in re.finditer(r"</?tr>", group):
            with self.subTest(lost=m[0], at=m.start()):
                self.assertEqual(mend(group[:m.start()] + group[m.end():]), group)
        wide = group.replace("<td>2</td></tr>", "<td>2</td><td>x</td></tr>").replace("Name</td>", "Name</td><td>Mark</td>").replace("<td>1</td>", "<td>1</td><td></td>").replace("<td>3</td>", "<td>3</td><td></td>")
        self.assertEqual(mend(wide.replace("<td>2</td><td>x", "<td>2</td><tr>x")), wide)
        short = f"<table border=1>{head}<tr><td>Design</td></tr><tr><td>24</td></tr>{last}</table>"
        self.assertEqual(mend(short), short)
        self.assertEqual(mend(short.replace("Planning</td>", "Planning")), short)

    def test_the_end_of_a_figure_in_the_place_of_the_beginning_of_its_table(self):
        self.assertEqual(mend(CHART.replace("<table border=1>", "</figure>")), CHART)
        self.assertEqual(mend(CHART.replace("<table border=1>", "</figure>").replace("</table>", "")), CHART)

    def test_a_table_that_lost_its_first_mark_gets_the_one_the_model_writes(self):
        for text in (CHART, TABLE, PAGE):
            for wrong in ("", "<footnote>", "<table border=1><table border=1>"):
                self.assertEqual(mend(text.replace("<table border=1>", wrong)), text, wrong)

    def test_a_mark_in_a_line_of_its_own_leaves_no_line(self):
        note = TABLE + "\n<footnote>Unit: people</footnote>\n\nMore"
        self.assertEqual(mend(note.replace("<footnote>", "<footnote>\n<footnote>")), note)
        self.assertEqual(mend(note.replace("</footnote>", "</footnote>\n</footnote>")), note)
        self.assertEqual(mend(LOGO.replace("<picture_text>", "<picture_text>\n<picture_text>")), LOGO)

    def test_an_endless_run_within_a_line_is_no_print(self):
        for unit in ("ZQX", " ", "<", "漢", "1", "$", "_ ", "a@b.c ", "abcdefghij klmnopqrs"):
            start = time.process_time()
            out = read("import a\nx = f(1)\n" + unit * 50000 + "\nreturn x\ndef g():")
            self.assertLess(len(out), 4100)
            self.assertTrue(out.startswith("import a\nx = f(1)\n") and out.endswith("return x\ndef g():"))
            docpic.read_as(out)
            docpic.file(out)
            self.assertLess(time.process_time() - start, 5)
        for line in ("Chapter 1 " + "." * 150 + " 12", "_" * 180, "| " * 90, "0 " * 150, "a\n" * 300 + "b"):
            self.assertEqual(marks.clean(line), line)

    def test_rows_do_not_begin_and_end_in_the_middle_of_a_line(self):
        for wrong in ("A sign <td><tr>that</td> says closed.", "A sign that</tr> says closed."):
            self.assertEqual(mend(LOGO.replace("A blue logo.", wrong)), LOGO.replace("A blue logo.", "A sign that says closed."))
        self.assertEqual(mend("Rest</td><td>3</td></tr></table>\n\nMore"), "<table border=1><tr><td>Rest</td><td>3</td></tr></table>\n\nMore")

    def test_words_do_not_stick_together_where_a_mark_goes(self):
        chart = '<figure data-type="chart">\n<table border=1><tr><td>%s</td><td>50</td></tr><tr><td>b</td><td>65</td></tr></table>\n</figure>'
        for wrong, right in (("<picture_text>No</picture_text>Law", "No Law"), ("Law<figure>No</figure>", "Law No"), ("<picture_text>No</picture_text>", "No"), ("Law</t는", "Law 는")):
            self.assertEqual(mend(chart % wrong), chart % right)

    def test_an_element_that_holds_nothing_glues_no_words(self):
        said = '<figure data-type="logo">\n<picture_description>A sun, a green <checkbox_selected>field, and hills.</picture_description>\n</figure>'
        self.assertRegex(mend(said), "a green (<checkbox_selected>)?field")
        self.assertEqual(mend("Two <checkbox_selected></checkbox_selected> ships\n\n" + LOGO[:-10]), "Two ships\n\n" + LOGO)
        self.assertEqual(mend("Two <checkbox_selected></checkbox_selected>\nships\n\n" + LOGO[:-10]), "Two\nships\n\n" + LOGO)

    def test_two_marks_that_run_into_each_other(self):
        rows = "<table border=1><tr><td>a</td><td>x</td></tr><tr><td>y</td><td>50</td></tr></table>"
        self.assertEqual(mend(rows.replace("</td></tr><tr>", "</td></tr/td>", 1)), rows)

    def test_a_formula_that_says_nothing_goes(self):
        self.assertEqual(mend("Text\n\n$$\n\\\n$$\n\nMore").split(), ["Text", "More"])
        self.assertEqual(mend("$$\n\\"), "")
        two = "$$\na = 9\n$$\n\n$$\nh = 32\n$$"
        self.assertEqual(mend(two), two)

    def test_table_marks_around_plain_words_are_no_table(self):
        self.assertEqual(mend("<table border=1><tr><td>Hall<table>12</table>B</td><td>4</td></tr></table>"), "<table border=1><tr><td>Hall 12 B</td><td>4</td></tr></table>")
        self.assertEqual(mend("Line\n\n<table border=1>Only words</table>\n\nMore"), "Line\n\nOnly words\n\nMore")

    def test_nothing_but_such_a_tag_is_refused(self):
        for text in ("<iframe src='//x'>", '<img src="file:///a.png">', LOGO[:LOGO.index("Acme")] + "<script></script></picture_text>\n</figure>"):
            self.assertEqual(read(text), "", text)

    def test_the_place_of_a_picture_is_no_print(self):
        self.assertEqual(read('Tide table\n\n<img src="images/bbox_12_30_400_500.png">\n\nHarbour', "legacy_img_bbox").split(), ["Tide", "table", "Harbour"])


class ThroughThePipeline(unittest.TestCase):
    def test_damaged_answers_are_read(self):
        for raw, faults in ((LOGO.replace("</picture_text>", ""), ["unclosed:<picture_text>"]), (TABLE.replace("</td></tr></table>", ""), ["unclosed:<table>"]),
                            (LOGO.replace("<figure data-type=\"logo\">\n", ""), ["stray_close:</figure>"]), (PAGE.replace("</page_header>", ""), ["unclosed:<page_header>"])):
            out = read(raw, *faults)
            self.assertEqual(set(printed(raw)) - set(printed(out)), set())
            self.assertEqual(mend(out), out)

    def test_salvage_keeps_printed_paragraph_tags(self):
        out = salvage.repair("<p>one</p><section>two</section>")
        self.assertIn("one", out)
        self.assertIn("two", out)


class WholeDocuments(unittest.TestCase):
    def run_all(self, raw):
        for mode in ("image", "page_hybrid"):
            out, _ = run("# Report\n\nFirst line.\n\n![source](a.png)\n\nLast line.\n", {"a.png": png()}, Views(raw, raw, "# Report\n\nFirst line.\n\nLast line."), mode)
            self.assertEqual((out.count("First line."), out.count("Last line."), out.count("<figure"), out.count("</figure>")), (1, 1, 1, 1), (mode, out))
            for name in ("picture_text", "picture_description", "figcaption", "table", "tr", "td"):
                self.assertEqual(len(re.findall(rf"<{name}[ >]", out)), out.count(f"</{name}>"), (mode, name, out))
            yield out

    def test_a_character_that_no_file_takes_does_not_end_the_document(self):
        for out in self.run_all(LOGO.replace("Harbour", "Harbour\ud83d Club")):
            self.assertIn("Harbour Club", out)

    def test_damaged_marks(self):
        for old, new in (("</picture_text>", ""), ("<picture_text>", ""), ("</picture_description>\n</figure>", ""), ('<figure data-type="logo">\n', ""), ("Acme\n", "Acme\n```\n"),
                         ("</picture_text>\n<picture_description>", "</picture_text>\n<picture_descriptio"), ("Acme", "<td>Acme")):
            for out in self.run_all(LOGO.replace(old, new)):
                self.assertEqual(printed(out).count("Harbour"), 1, new)
                self.assertNotIn("logo.", printed(out))

    def test_tables_in_cells_and_code_in_a_figure(self):
        inner = CHART.replace("<td>40</td>", f"<td>{TABLE}</td>")
        for out in self.run_all(inner):
            self.assertIn("Sales by town", out)
        for out in self.run_all("```python\nif a < b:\n    go()\n```"):
            self.assertIn("<picture_text>if a < b:\n    go()</picture_text>", out)
        for out in self.run_all("<picture_text>Menu</picture_text>\n\n```html\n<p>Tide</p>\n```"):
            self.assertIn("<p>Tide</p>", out)

    def test_drawings_are_read_although_an_answer_is_damaged(self):
        plan = '<figure data-type="flow_chart">\n<picture_text>Apply\nCheck\nSend</picture_text>\n<picture_description>Three steps from Apply to Send.</picture_description>\n</figure>'
        text = "# Report\n\nFirst line.\n\nLast line.\n"
        region = dict(page=1, box=[0, 0, 9, 9], inside=["Apply"], spots=[], anchor="First line.")
        views = lambda *a: [(region, Image.new("RGB", (900, 500), "white"))]
        page = "# Report\n\nFirst line.\n\nLast line."
        with patch("atparser.mopd.drawn.views", views), patch("atparser.mopd.printweb.FORMATS", {"md"}):
            for answer in (plan, plan[:-len("\n</figure>")], plan.replace("</picture_text>\n<picture_description>", "\n"), plan.replace("<picture_text>", "")):
                for whole in (page, "", result(page, finish="length")):
                    out, _ = run(text, {}, Views(answer, "", whole))
                    self.assertIn("Check\nSend", out)
                    self.assertEqual((out.count("Three steps"), out.count("<figure"), out.count("</picture_text>"), out.count("</figure>")), (1, 1, 1, 1), out)

    def test_an_empty_answer_leaves_the_slot(self):
        for raw in ("", "```\n```", "$$$$", "&nbsp;", "\x00"):
            for out in self.run_all(raw):
                self.assertNotIn("<picture_text", out)


class Slow(unittest.TestCase):
    def test_degenerate_texts(self):
        texts = ["<figure " * 9000, "<picture_descriptio" * 5000, "/picture_text>" * 6000, "```\na\n" * 12000, "<td>x " * 12000, "$$ " * 25000, "$$" + " " * 90000 + "x",
                 "<table " + "data-x " * 9000 + "!", LOGO * 900, "<a\x0b" * 20000, "`$ " * 25000 + "x", '<figure data-type="' * 5000, "<" * 90000]
        for text in texts:
            began = time.time()
            mend(text)
            marks.inert(text)
            self.assertLess(time.time() - began, 6, text[:30])


class Boxes(unittest.TestCase):
    def test_a_box_in_a_running_line_keeps_its_mark(self):
        for name in ("page_header", "page_footer"):
            whole = f"<{name}>Survey <checkbox_unselected>Name</checkbox_unselected><checkbox_selected>Help</checkbox_selected></{name}>"
            for broken in (whole.replace("</checkbox_unselected>", ""), whole.replace("</checkbox_selected>", "")):
                self.assertEqual(marks.restore(broken + "\n\nBody"), whole + "\n\nBody")

    def test_boxes_below_a_running_line_stay_below_it(self):
        boxes = "<checkbox_selected>Yes</checkbox_selected> <checkbox_unselected>No</checkbox_unselected>"
        self.assertEqual(marks.restore(f"<page_header>Survey\n\n{boxes}\n\nBody"), f"<page_header>Survey</page_header>\n\n{boxes}\n\nBody")


if __name__ == "__main__":
    unittest.main()
