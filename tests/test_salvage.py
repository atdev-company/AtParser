"""Recovery of damaged readings."""
import random
import re
import unittest

from atparser.mopd import salvage
from atparser.mopd.core import norm

try:
    from atocr.std1 import validate_std1
except ImportError:
    def validate_std1(text):
        return [] if salvage._valid(text) or not text else ["the tags do not nest"]


def words(rng, n=3):
    return " ".join("".join(rng.choices("가나다라마도시산강빛ABCDEFGHJKLMNPQRS", k=rng.randrange(4, 10))) for _ in range(n))


def page(rng):
    t = [words(rng) for _ in range(8)]
    return t, "\n\n".join([
        f"<page_header>{t[0]}</page_header>", f"# {t[1]}", t[2],
        f'<figure data-type="bar_chart">\n<figcaption>{t[3]}</figcaption>\n<picture_text>{t[4]}</picture_text>\n'
        "<picture_description>bars</picture_description>\n</figure>",
        f"<table><tr><td>{t[5]}</td><td rowspan=\"2\">{t[6]}</td></tr></table>", f"- {t[7]}"])


def valid(text):
    assert validate_std1(text) == [], text


class Salvage(unittest.TestCase):
    def valid(self, text):
        self.assertEqual(validate_std1(text), [], text)

    def test_valid_page_keeps_every_block(self):
        rng = random.Random(1)
        for _ in range(50):
            _, md = page(rng)
            self.assertEqual(norm(salvage.repair(md)), norm(md))
            self.valid(salvage.repair(md))

    def test_damaged_markup_keeps_the_words(self):
        rng = random.Random(2)
        for _ in range(1500):
            tokens, md = page(rng)
            tags = list(re.finditer(r"<[^>]+>", md))
            for m in sorted(rng.sample(tags, rng.randrange(1, 4)), key=lambda m: -m.start()):
                new = rng.choice(["", m[0] * 2, "<unknown_tag>", "</figure>", '<figure data-type="bad_value">', "<header>"])
                md = md[:m.start()] + new + md[m.end():]
            out = salvage.salvage(dict(raw=md, finish="stop", violations=["x"]))
            self.valid(out)
            seen = norm(out)
            for t in tokens:
                if norm(t) in norm(md):
                    self.assertIn(norm(t), seen, md + "\n=====\n" + out)

    def test_repetition_is_cut_to_one_copy(self):
        rng = random.Random(3)
        for _ in range(200):
            tokens, md = page(rng)
            unit = rng.choice([words(rng, 2) + "\n", words(rng, 4) + " ", "<tr><td>" + words(rng) + "</td></tr>\n"])
            raw = md + "\n\n" + rng.choice(['<figure data-type="other"><picture_text>', "<table>", ""]) + unit * 60
            raw = raw[:len(raw) - rng.randrange(len(unit))]
            out = salvage.salvage(dict(raw=raw, finish="length", violations=[]))
            self.valid(out)
            for t in tokens:
                self.assertIn(norm(t), norm(out))
            self.assertLessEqual(norm(out).count(norm(unit)), 2)

    def test_counter_is_cut(self):
        raw = "Title words\n\n" + "".join(f"item number {i}\n" for i in range(900))
        out = salvage.salvage(dict(raw=raw, finish="length", violations=[]))
        self.assertIn("Title words", out)
        self.assertLess(len(out), 200)

    def test_truncation_without_repetition_stays_rejected(self):
        rng = random.Random(4)
        raw = "\n\n".join(words(rng, 9) for _ in range(300))
        self.assertEqual(salvage.salvage(dict(raw=raw, finish="length", violations=[])), "")

    def test_finished_attempt_wins(self):
        out = salvage.salvage(dict(raw=prose(random.Random(8), 300), finish="length", violations=[],
                                   retry=dict(raw="Full page</figure>", finish="stop_rescued")))
        self.assertEqual(out, "Full page")

    def test_code_is_untouched(self):
        raw = "```html\n<header><figure>x</header>\n```\n\nafter</figure>"
        self.assertEqual(salvage.repair(raw), "```html\n<header><figure>x</header>\n```\n\nafter")


SUP = str.maketrans("0123456789", "⁰¹²³⁴⁵⁶⁷⁸⁹")


def prose(rng, n=8):
    return "\n\n".join(words(rng, 8) for _ in range(n))


def cut(raw, native=""):
    return salvage.cut_repetition(raw, native)


class Markup(unittest.TestCase):
    def test_inequality_in_math_is_not_markup(self):
        raw = "Text $x<y and z>w$ more\n\n$$a<b>c$$"
        self.assertEqual(salvage.repair(raw), raw)

    def test_unclosed_checkbox_and_page_number_end_at_their_line(self):
        out = salvage.repair("<checkbox_selected>Yes <checkbox_unselected>No\n\nnext")
        self.assertEqual(out, "<checkbox_selected>Yes </checkbox_selected><checkbox_unselected>No</checkbox_unselected>\n\nnext")
        out = salvage.repair("<page_number>47\n\n- one\n- two")
        self.assertEqual(out, "<page_number>47</page_number>\n\n- one\n- two")
        self.assertEqual(salvage.repair("<page_number>see 47 below x\n\nafter"), "see 47 below x\n\nafter")

    def test_dropped_tags_never_glue_words(self):
        self.assertEqual(salvage.repair("<td>a</td><td>b</td>").split(), ["a", "b"])
        self.assertEqual(salvage.repair("<p>para</p><div>x</div>").split(), ["para", "x"])
        self.assertEqual(salvage.repair("one<figcaption></picture_text>two").split(), ["one", "two"])

    def test_spans_survive_in_any_quoting(self):
        out = salvage.repair("<table><tr><td rowspan=2>a</td><td colspan='3' style=\"x\">b</td></tr></table>")
        self.assertEqual(out, '<table><tr><td rowspan="2">a</td><td colspan="3">b</td></tr></table>')

    def test_footnote_must_follow_a_table(self):
        out = salvage.repair("Text <footnote>note</footnote>")
        self.assertNotIn("<footnote>", out)
        self.assertIn("note", out)
        both = "<table><tr><td>a</td></tr></table>\n\n<footnote>note</footnote>"
        self.assertEqual(salvage.repair(both), both)

    def test_nesting_is_bounded(self):
        out = salvage.repair("<table><tr><td>" * 3000 + "x")
        self.assertLessEqual(out.count("<table>"), 3)
        self.assertIn("x", out)

    def test_never_returns_invalid_markup(self):
        raw = "<figure data-type=\"other\">\n```x</figcaption>\n</figure>"
        out = salvage.salvage(dict(raw=raw + "\n```", finish="stop", violations=["x"]))
        self.assertEqual(out, '<figure data-type="other">\n<figcaption>x</figcaption>\n</figure>')
        self.assertFalse(salvage._valid('<figure data-type="other">\n<picture_text>```x</picture_text>\n</figure>\n\n```</figure>'))
        self.assertTrue(salvage._valid('<figure data-type="other">\n<picture_text>x</picture_text>\n</figure>\n\n```\n</figure>\n```'))

    def test_a_reading_that_ends_inside_a_tag(self):
        for end in ("<picture_description", "</page_hea", "<td rowspan=\"2", "</"):
            self.assertEqual(salvage.repair("The last words\n" + end).strip(), "The last words", end)
        for text in ("The value is 3 <5", "where a<b", "x < table 2"):
            self.assertEqual(salvage.repair(text), text)

    def test_unsafe_attempt_is_skipped(self):
        out = salvage.salvage(dict(raw=prose(random.Random(8), 300), finish="length", violations=[],
                                   retry=dict(raw="Page <script>x</script>", finish="stop_rescued")))
        self.assertEqual(out, "")

    def test_generated_damage_yields_valid_or_nothing(self):
        rng = random.Random(11)
        for _ in range(600):
            tokens, md = page(rng)
            tags = list(re.finditer(r"<[^>]+>", md))
            for m in sorted(rng.sample(tags, rng.randrange(0, 4)), key=lambda m: -m.start()):
                md = md[:m.start()] + rng.choice(["", "<footnote>", "<checkbox_selected>", "</td>", "<figcaption>", "<table>", "<td>"]) + md[m.end():]
            out = salvage.salvage(dict(raw=md[:rng.randrange(len(md) // 2, len(md) + 1)], finish="stop", violations=["x"]))
            valid(out)
            self.assertEqual(salvage.repair(salvage.repair(out)), salvage.repair(out))


class Degenerate(unittest.TestCase):
    def setUp(self):
        self.rng = random.Random(21)
        self.base = prose(self.rng)

    def test_counter_in_superscript_digits_without_line_breaks(self):
        raw = self.base + "\n\n" + ",".join(str(i).translate(SUP) for i in range(2400, 3000))
        out = cut(raw)
        self.assertTrue(out.startswith(self.base))
        self.assertLess(len(out) - len(self.base), 12)

    def test_alphabet_run_before_the_loop_is_dropped(self):
        letters = " ".join("ABCDEFGHIJKLMNOPQRSTUVWXYZ")
        raw = self.base + "\n\nX O Y P Q R " + letters + " " + letters[:20] + "\n" + (letters + " ") * 20
        self.assertEqual(cut(raw), self.base)

    def test_list_that_restates_itself_with_small_changes(self):
        rows = ["- Alpha record %s: 100", "- Bravo record %s: 100", "- Charlie record %s: 100", "- Delta record %s: 100", "- Echo record %s: 100", "- Foxtrot record %s: 100"]
        raw = self.base + "\n\n" + "\n".join(r % w for w in ("one", "two", "three", "four", "five", "six") for r in rows)
        out = cut(raw)
        self.assertIn("Alpha record one", out)
        self.assertNotIn("Alpha record two", out)
        self.assertTrue(out.startswith(self.base))

    def test_native_text_confirms_the_start_of_a_cut_stretch(self):
        lines = [f"item number {i} {words(self.rng, 1)}" for i in range(1, 7)]
        raw = self.base + "\n\n" + "".join(f"entry number {i}\n" for i in range(1, 600))
        native = self.base + "\n" + "entry number 1\nentry number 2\nentry number 3\n" + "x" * 100
        self.assertNotIn("entry number 3", cut(raw))
        self.assertIn("entry number 3", cut(raw, native))
        self.assertNotIn("entry number 4", cut(raw, native))

    def test_legitimate_repeats_survive_without_a_loop(self):
        rng = self.rng
        numbered = "<table>" + "".join(f"<tr><td>{i}</td><td>{words(rng, 1)}</td></tr>" for i in range(1, 400))
        numeric = "<table>" + "".join(f"<tr><td>{rng.randrange(1000)}</td><td>{rng.random():.3f}</td></tr>" for i in range(400))
        for table in (numbered, numeric):
            self.assertIsNone(cut(self.base + "\n\n" + table))
        self.assertIsNone(cut(prose(rng, 400)))

    def test_legitimate_rows_before_the_loop_are_kept(self):
        rng = self.rng
        rows = "".join(f"<tr><td>{words(rng, 1)}</td><td>{rng.randrange(100)}</td></tr>\n" for _ in range(30))
        raw = self.base + "\n\n<table>" + rows + "<tr><td>loop</td><td>cell here</td></tr>\n" * 60
        out = cut(raw)
        self.assertTrue(out.startswith(self.base + "\n\n<table>" + rows))
        self.assertEqual(out.count("loop"), 1)

    def test_cut_ends_on_a_whole_row_and_never_inside_a_word_or_tag(self):
        rng = self.rng
        for _ in range(100):
            unit = f"<tr><td>{words(rng, 2)}</td><td>{words(rng, 1)}</td></tr>\n"
            raw = self.base + "\n\n<table>\n" + rng.choice(["", "<tr><td>x</td></tr>\n"]) + unit * 40
            raw = raw[:len(raw) - rng.randrange(len(unit))]
            out = cut(raw)
            self.assertRegex(out, r"</tr>$|</table>$|\w$")
            self.assertNotRegex(out, r"<[^<>]*$")
            self.valid(salvage.repair(out))

    def valid(self, text):
        self.assertEqual(validate_std1(text), [], text)

    def test_time_on_long_responses(self):
        import time
        rng = self.rng
        cases = [prose(rng, 1500)[:60000], "".join(f"row {i} x\n" for i in range(8000))[:60000],
                 "<table>" + "<tr><td>a</td><td>b</td></tr>" * 2000, "<figure>" * 7000, "<x>a</x> " * 6000,
                 "".join(rng.choices("ab \n", k=60000)), "\n".join(words(rng, 5) for _ in range(5000))[:60000],
                 "".join(rng.choice(["<td>", "</td>", "<table>", "</table>", "<figure>", "<caption>", "text ", "\n", "```", "$$"]) for _ in range(12000))]
        start = time.time()
        for raw in cases:
            salvage.salvage(dict(raw=raw, finish="length", violations=[], retry=dict(raw=raw[::-1], finish="length_rescued"),
                                 views=[dict(raw=raw[1:], finish="length")]))
        self.assertLess(time.time() - start, 30)


class Attempts(unittest.TestCase):
    def test_majority_spelling_wins_and_native_breaks_ties(self):
        rng = random.Random(5)
        lines = [words(rng, 4) for _ in range(30)]
        loop = "\n" + "same loop line here\n" * 40

        def read(bad):
            seen = [l[:3] + "Z" + l[4:] if i in bad else l for i, l in enumerate(lines)]
            return dict(raw="\n".join(seen) + loop, finish="length")
        result = dict(read({1, 5}), retry=read({2}), views=[read({7}), read(set())])
        out = salvage.salvage(result)
        for i in (1, 2, 5, 7):
            self.assertIn(norm(lines[i]), norm(out))
        tied = salvage.salvage(dict(read({3}), retry=read(set())), native="\n".join(lines))
        self.assertIn(norm(lines[3]), norm(tied))

    def test_longest_confirmed_reading_wins(self):
        rng = random.Random(6)
        lines = [words(rng, 4) for _ in range(40)]
        loop = "\nsame loop line here\n" * 40
        short = dict(raw="\n".join(lines[:20]) + loop, finish="length")
        long = dict(raw="\n".join(lines[:35]) + loop, finish="length")
        out = salvage.salvage(dict(short, views=[long]))
        self.assertIn(norm(lines[34]), norm(out))
        self.assertNotIn(norm(lines[36]), norm(out))

    def test_page_retry_keeps_the_failed_views(self):
        from PIL import Image
        from atparser.mopd import page_retry
        bad = dict(raw="<figure> broken " * 10, finish="stop", violations=["unclosed:<figure>"])
        view = dict(raw="word " * 50 + "<script>x</script>", finish="length", violations=[])
        second = dict(raw="plain words " * 30, finish="length", violations=[])

        class Reader:
            def read(self, images):
                return [second if im.size[0] < 1000 else view for im in images]
        im = Image.new("RGB", (1200, 900), "white")
        accepted = lambda r: r["finish"] == "stop" and not r["violations"]
        out = page_retry.recover(Reader(), [({"page": 1}, im)], [dict(bad, finish="length")], ["native"], accepted,
                                 re.compile("<script"))
        self.assertEqual([v["raw"] for v in out[0].get("views", [])], [("plain words " * 30).strip()])


class Framed(unittest.TestCase):
    def test_the_table_of_a_chart_goes_back_into_its_figure(self):
        out = salvage.repair("Floor 1\n\n<table><tr><td>Lobby</td></tr></table>\n<picture_text>Entrance</picture_text>\n"
                             "<picture_description>One room.</picture_description>\n</figure>\n\nBody text")
        self.assertEqual(out.count("<figure "), 1)
        self.assertIn('<figure data-type="chart">', out)
        self.assertLess(out.index("Floor 1"), out.index("<figure"))
        self.assertLess(out.index("<table"), out.index("</figure>"))
        self.assertGreater(out.index("Body text"), out.index("</figure>"))

    def test_a_table_with_a_caption_is_no_chart(self):
        out = salvage.repair("<table><tr><td>1</td></tr></table>\n<figcaption>Table 1</figcaption>\n</figure>\nBody")
        self.assertNotIn("<figure", out)
        self.assertIn("Table 1", out)

    def test_a_blank_line_separates_a_printed_table_from_lettering(self):
        out = salvage.repair("<table><tr><td>1</td></tr></table>\n\n<picture_text>SENT</picture_text>")
        self.assertLess(out.index("</table>"), out.index("<figure"))
        self.assertIn('<figure data-type="other">\n<picture_text>SENT</picture_text>\n</figure>', out)

    def test_a_stamp_in_a_cell(self):
        out = salvage.repair("<table><tr><td><picture_text>SENT</picture_text>Norvik</td><td>1</td></tr></table>")
        self.assertIn('<figure data-type="other">\n<picture_text>SENT</picture_text>\n</figure>', out)
        self.assertEqual(out.count("<table"), 1)

    def test_sound_figures_and_open_figures_are_not_framed_twice(self):
        sound = '<figure data-type="map">\n<picture_text>A</picture_text>\n</figure>'
        self.assertEqual(salvage.repair(sound), sound)
        self.assertEqual(salvage.repair('<figure data-type="map">\n<picture_text>A</picture_text>'), sound)


if __name__ == "__main__":
    unittest.main()
