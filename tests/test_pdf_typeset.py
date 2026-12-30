"""Glyph geometry of PDF pages."""
import unittest

from atparser.formats.pdfparse import typeset as T


def line(text, sizes, font="Sans", base=700.0):
    size = {"B": 16.0, "s": 12.8, "x": 7.0}
    out = []
    for i, (ch, k) in enumerate(zip(text, sizes)):
        if not ch.isspace():
            out.append((i, {"text": ch, "size": size[k], "fontname": font, "matrix": (1, 0, 0, 1, 10.0 * i, base)}))
    return out


def run(text, sizes, **kw):
    return T.small_caps(text, line(text, sizes, **kw))


class SmallCaps(unittest.TestCase):
    def test_heading(self):
        self.assertEqual(run("BLORVAN TIMES", "Bssssss sssss"), "Blorvan times")
        self.assertEqual(run("BLORVAN OF ZELT", "Bssssss ss Bsss"), "Blorvan of Zelt")

    def test_acronym_and_digits_stay(self):
        self.assertEqual(run("QXZ BLORVAN 2031", "BBB Bssssss BBBB"), "QXZ Blorvan 2031")

    def test_one_size_stays(self):
        self.assertEqual(run("BLORVAN TIMES", "BBBBBBB BBBBB"), "BLORVAN TIMES")
        self.assertEqual(run("BLORVAN TIMES", "sssssss sssss"), "BLORVAN TIMES")

    def test_third_size_or_capital_inside_a_word_stays(self):
        self.assertEqual(run("BLORVAN TIMES", "Bssssss xxxxx"), "BLORVAN TIMES")
        self.assertEqual(run("BLORVAN TIMES", "Bssssss ssBss"), "BLORVAN TIMES")

    def test_other_font_or_baseline_is_no_small_capital(self):
        g = line("BLORVAN", "Bssssss")
        self.assertEqual(T.small_caps("BLORVAN", [g[0]] + [(i, dict(c, matrix=(1, 0, 0, 1, 0, 703.0))) for i, c in g[1:]]), "BLORVAN")
        self.assertEqual(run("BLORVAN", "Bssssss", font="XMono"), "BLORVAN")

    def test_line_with_small_letters(self):
        self.assertEqual(run("ask ZORBEK now", "BBB Bsssss BBB"), "ask Zorbek now")
        self.assertEqual(run("ask ZORBEK now", "BBB ssssss BBB"), "ask ZORBEK now")

    def test_accents_greek_cyrillic(self):
        self.assertEqual(run("ÉLVORÉ ΚΟΣΜΟΣ ДОМИК", "Bsssss Bsssss Bssss"), "Élvoré Κοσμος Домик")

    def test_glyphs_must_spell_the_text(self):
        seg = {"bbox": (0, 0, 100, 20), "text": "AB CD"}
        chars = [{"text": c, "x0": 10.0 * k, "x1": 10.0 * k + 8, "top": 2, "bottom": 18} for k, c in enumerate("ABCD")]
        self.assertEqual([i for i, _ in T.glyphs_of(seg, chars)], [0, 1, 3, 4])
        self.assertIsNone(T.glyphs_of(seg, chars[:3]))

    def test_candidate(self):
        self.assertTrue(T.caps_candidate({"text": "BLORVAN", "size_mix": 0.1}))
        self.assertFalse(T.caps_candidate({"text": "BLORVAN", "size_mix": 0.0}))
        self.assertFalse(T.caps_candidate({"text": "blorvan", "size_mix": 0.2}))


def placed(text, gap, at, size=12.0):
    x, out = 0.0, []
    for i, ch in enumerate(text):
        x += gap * size if i == at else 0.0
        out.append((i, {"text": ch, "size": size, "fontname": "Sans", "x0": x, "x1": x + 6, "top": 0, "bottom": 12, "matrix": (1, 0, 0, 1, x, 700.0)}))
        x += 6
    return out


class MarkBlank(unittest.TestCase):
    def fixed(self, text, gap):
        end = T.mark_end({"text": text})
        return text if end is None else T.mark_blank(text, placed(text, gap, end), end)

    def test_gap_gives_a_blank(self):
        for mark in ("(1)", "[2]", "3)", "b)", "(iv)", "(가)", "4.", "①"):
            self.assertEqual(self.fixed(mark + "Zorbek", 0.17), mark + " Zorbek")

    def test_no_gap_no_blank(self):
        self.assertEqual(self.fixed("(1)Zorbek", 0.0), "(1)Zorbek")
        self.assertEqual(self.fixed("(1)Zorbek", 0.05), "(1)Zorbek")

    def test_numbers_and_words_are_no_marks(self):
        for text in ("4.5 zelts", "(2024)Zorbek", "f(x)=2", "Zorbek(1)now", "(1), then"):
            self.assertEqual(self.fixed(text, 0.3), text)


class ScriptFace(unittest.TestCase):
    def test_candidate(self):
        self.assertTrue(T.face_candidate({"text": "a) QX-6020 좀벅"}))
        self.assertFalse(T.face_candidate({"text": "1. 좀벅 다룸"}))
        self.assertFalse(T.face_candidate({"text": "QX-6020 좀벅 4411"}))
        self.assertFalse(T.face_candidate({"text": "a) QX-6020"}))

    def test_face_of_the_east_asian_letters(self):
        g = [(i, {"text": ch, "fontname": "ABCDEF+Latin" if ch.isascii() else "ABCDEF+Wide"}) for i, ch in enumerate("a)QX6020좀벅")]
        self.assertEqual(T.wide_face(g), T.clean_font("ABCDEF+Wide"))
        self.assertIsNone(T.wide_face(g[:-1]))


if __name__ == "__main__":
    unittest.main()
