"""Markdown files that are already right stay as written."""
import re
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from atparser.convert import convert  # noqa: E402
from atparser.formats import lightmark, text  # noqa: E402


def page(src):
    """The page Markdown by the default path (the Rust reader where it takes the file)."""
    with tempfile.TemporaryDirectory() as t:
        f = Path(t) / "a.md"
        f.write_text(src, encoding="utf-8")
        convert(str(f), t, page_md=str(Path(t) / "o.md"), mode="parser", log=None)
        out = (Path(t) / "o.md").read_text(encoding="utf-8")
        return re.sub(r"<!-- (?:page 1|document:[^>]*) -->\n\n?", "", out).strip()


class OtherMarkup(unittest.TestCase):
    def test_a_markdown_heading_keeps_the_file_markdown(self):
        for s in ("# Words\n\nWrite {{template}} or {% include x %} here.\n\nh1. not textile", "# Cheatsheet\n\nh1. Title\n\nh2. Sub",
                  "# Notes\n\n* one\n* two\n\n#+title: x\n\n#+author: z"):
            self.assertIsNone(lightmark.to_markdown(s + "\n", True))
            self.assertEqual(page(s + "\n"), s)

    def test_another_markup_is_still_read(self):
        self.assertIsNotNone(lightmark.to_markdown("h1. Title\n\n# one\n# two\n\nbq. said\n", True))


class FrontMatter(unittest.TestCase):
    def test_text_between_rules_is_kept(self):
        for s in ("---\n\n# Slide one\n\nAgenda: things\n\n---\n\n# Slide two", "---\nSummary: a short one.\n\nBody text.\n\n---\n\nEnd."):
            self.assertEqual(page(s + "\n"), s)

    def test_front_matter_is_still_taken(self):
        src = "---\ntitle: Notes\ntags:\n  - a\n- b\n# said\nsummary: >\n  long\n  words\n---\n\ntext\n"
        self.assertEqual(text.front_matter(src, True), text.front_matter(src))
        self.assertEqual(page(src), "# Notes\n\ntext")


class Captions(unittest.TestCase):
    def test_caption_of_a_table_is_kept(self):
        self.assertEqual(page("# T\n\n<table>\n<caption>Table 1. <b>Stock</b></caption>\n<tr><td>a</td></tr>\n</table>\n"),
                         "# T\n\nTable 1. **Stock**\n\n| a |\n|---|")


class WrittenPictures(unittest.TestCase):
    def test_stay_as_written(self):
        for s in ("# T\n\n<!-- ![x](y.png) <img src=a> -->\n\ntext", "# T\n\n\\![not](pic) and \\<img src=x>", "# T\n\n<pre>\n<img src=x.png>\n![a](b)\n</pre>",
                  "# T\n\n<script>\nw('<img src=x>')\n</script>"):
            self.assertEqual(page(s + "\n"), s)

    def test_pictures_beside_them_are_still_marked(self):
        self.assertIn('data-src="y.png"', page("# T\n\n<!-- c -->\n\n![x](y.png)\n"))


class ContextMarks(unittest.TestCase):
    def test_no_mark_inside_a_comment(self):
        words = "word " * 90
        note = "<!--\n# not a heading\n- " + words + "\n\n- " + words + "\n-->"
        for head in ("# T\n\n", "## T\n\n" + words + "\n\n" + words + "\n\n"):
            with tempfile.TemporaryDirectory() as t:
                f = Path(t) / "a.md"
                f.write_text(head + note + "\n\nend\n", encoding="utf-8")
                convert(str(f), t, page_md=str(Path(t) / "o.md"), mode="parser", log=None)
                self.assertIn(note, (Path(t) / "o.md").read_text(encoding="utf-8"))


if __name__ == "__main__":
    unittest.main()
