"""Picture reading as the base of the merge."""
import unittest

from atparser.mopd import core, pipeline

FIG = '<figure data-kind="image" data-src="a.png" data-type="chart" data-alt="label">\n<picture_text>Old</picture_text>\n</figure>'


class PictureBase(unittest.TestCase):
    def test_bare_returns_the_native_reference(self):
        self.assertEqual(pipeline._bare(FIG), '<figure data-kind="image" data-src="a.png">label</figure>')
        beside = '<figure data-kind="image" data-src="a.png">my label<picture_text>def f():</picture_text>\n</figure>'
        self.assertEqual(pipeline._bare(beside), '<figure data-kind="image" data-src="a.png">my label</figure>')

    def test_keep_type_marks_a_figureless_reading(self):
        value = pipeline._keep_type('<figure data-kind="image" data-src="a.png"></figure>\n\n| a |', FIG)
        self.assertIn('data-type="chart"', value)
        typed = '<figure data-type="logo"></figure>'
        self.assertEqual(pipeline._keep_type(typed, FIG), typed)

    def test_known_picture_line_is_not_new_page_text(self):
        known = ['<figure data-kind="image" data-src="a.png" data-type="logo">\n<picture_text>Acme Works\nFree entry</picture_text>\n</figure>']
        core.document_scope(["Body text of the page."], [], None, False, known)
        self.assertTrue(core._reread("Free entry", ()))
        self.assertTrue(core._reread("Acme Works\n\nFree entry", ()))
        self.assertFalse(core._reread("Something else entirely", ()))

    def test_echo_of_a_read_picture_is_dropped_but_a_new_one_stays(self):
        known = [FIG.replace("Old", "Visitors by Product\nRice Roll 75")]
        echo = '<figure data-type="chart">\n<picture_text>Visitors by Product\nRice Roll 75</picture_text>\n</figure>'
        new = '<figure data-type="logo">\n<picture_text>Completely different words here</picture_text>\n</figure>'
        out = pipeline._drop_echoes([f"text\n\n{echo}\n\n{new}\n\n{FIG}"], known)[0]
        self.assertNotIn("Visitors", out.replace(FIG, ""))
        self.assertIn("Completely different", out)
        self.assertIn(FIG, out)


class Invariant(unittest.TestCase):
    def test_a_lost_body_table_gives_the_picture_only_page(self):
        table = "<table><tr><td>a</td><td>b</td></tr></table>"
        image = f"Intro line here\n\n{table}"
        self.assertEqual(pipeline._never_less("Intro line here", image), image)
        self.assertEqual(pipeline._never_less(image + "\n\nNew line only the page has", image),
                         image + "\n\nNew line only the page has")

    def test_a_line_moved_into_a_figure_is_kept(self):
        image = "Title line\n\nHelp Tools File"
        page = 'Title line\n\n<figure data-type="other">\n<picture_text>Help Tools File</picture_text>\n</figure>'
        self.assertEqual(pipeline._never_less(page, image), page)

    def test_a_lost_body_line_gives_the_picture_only_page(self):
        image = "Title line\n\nA sentence the page lost"
        self.assertEqual(pipeline._never_less("Title line", image), image)
