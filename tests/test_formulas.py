"""Repeated formulas."""
import unittest

from atparser.mopd import formulas as F


class Key(unittest.TestCase):
    def same(self, *spellings):
        self.assertEqual(len({F.key(s) for s in spellings}), 1, [F.key(s) for s in spellings])

    def test_spellings_of_one_formula(self):
        self.same(r"\text{RMSE} = \sqrt{\frac{1}{n}\sum_{i=1}^{n}(y_i-\hat{y}_i)^2}", r"\mathrm{RMSE}=\sqrt{\dfrac{1}{n} \sum_{i=1}^n \left( y_{i} - \hat{y}_{i} \right)^{2}}")
        self.same(r"f(x) = \frac{1}{2}", r"f\!\left(x\right) = \tfrac{1}{2}", r"f \bigl( x \bigr) = 1/2")
        self.same("a \u2212 b \u00d7 c \u2264 d", r"a - b \times c \le d")
        self.same(r"\begin{aligned} a &= b \\ c &= d \end{aligned}", "a = b c = d")

    def test_a_fraction_on_one_line_needs_brackets_that_the_bar_does_not(self):
        self.same(r"\eta = \frac{A - B}{A} \times 100", r"\eta = (A - B)/A \times 100", r"\eta = \left( A - B \right) / A \times 100")
        self.same(r"\frac{f(x)}{g(x)} = 2", "f(x)/g(x) = 2")
        self.assertNotEqual(F.key("a(b + c) = 4"), F.key("ab + c = 4"))

    def test_the_number_beside_a_formula_is_no_part_of_it(self):
        self.same(r"s = \frac{a}{b}", r"s = \frac{a}{b} \tag{3.1}", r"s = \frac{a}{b} \tag*{(Eq. 3)}", r"s = \frac{a}{b} \label{eq:s} \nonumber")

    def test_different_formulas(self):
        for a, b in ((r"a + b = c", r"a - b = c"), (r"x^{2} = 14", r"x^{2} = 15"), (r"\alpha = 0.5", r"\beta = 0.5"), (r"a \leq b", r"a \geq b"), ("k_a = 3", "k_A = 3")):
            self.assertNotEqual(F.key(a), F.key(b))


class Once(unittest.TestCase):
    A, B = "$$\nE = \\frac{F_{1}}{F_{2}}\n$$", "$$\n\\text{E} = \\text{F}_1/\\text{F}_2\n$$"

    def test_added_copy_goes(self):
        own = "# Heat\n\nText.\n\n" + self.A
        self.assertEqual(F.once([own + "\n\n" + self.B + "\n\nMore text."], [own]), [own + "\n\nMore text."])

    def test_copy_of_an_inline_formula_and_of_one_in_a_figure(self):
        own = "The load $E=\\frac{F_{1}}{F_{2}}$ is small."
        self.assertEqual(F.once([own + "\n\n" + self.B], [own]), [own])
        own = "Text.\n\n<figure data-type=\"other\">\n<picture_text>" + self.A + "</picture_text>\n</figure>"
        self.assertEqual(F.once([own + "\n\n" + self.B], [own]), [own])

    def test_what_the_document_has_twice_stays(self):
        own = self.A + "\n\nand again\n\n" + self.B
        self.assertEqual(F.once([own + "\n\nadded line"], [own]), [own + "\n\nadded line"])

    def test_new_and_short_formulas_stay(self):
        own = "Text.\n\n" + self.A
        for new in ("$$\nG = \\frac{F_{1}}{F_{3}}\n$$", "$$\nn\n$$"):
            page = own + "\n\n$n$ items\n\n" + new
            self.assertEqual(F.once([page], [own + "\n\n$n$ items"]), [page])

    def test_only_formulas_go(self):
        own = "One.\n\n" + self.A + "\n\n| a | b |\n|---|---|\n| 1 | 2 |"
        page = "One.\n\n" + self.A + "\n\n- new item\n\n" + self.B + "\n\n| a | b |\n|---|---|\n| 1 | 2 |"
        self.assertEqual(F.once([page], [own]), ["One.\n\n" + self.A + "\n\n- new item\n\n| a | b |\n|---|---|\n| 1 | 2 |"])
        self.assertEqual(F.once(["x"], ["x", "y"]), ["x"])


if __name__ == "__main__":
    unittest.main()
