"""Markdown file headings."""
import os
from unittest import mock
import re
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from atparser import docmark  # noqa: E402
from atparser.convert import convert  # noqa: E402
from atparser.formats import mdlook, text  # noqa: E402

MD = text._md_parser()


_HTML_TABLES = mock.patch.dict(os.environ, ATPARSER_TABLE_FORMAT="html")


def setUpModule():
    _HTML_TABLES.start()


def tearDownModule():
    _HTML_TABLES.stop()


def heads(src):
    return mdlook.headings(src, MD)[0]


def page(src, name="a.md"):
    with tempfile.TemporaryDirectory() as t:
        f = Path(t) / name
        f.write_text(src, encoding="utf-8")
        convert(str(f), t, page_md=str(Path(t) / "o.md"), mode="parser", log=None)
        return re.sub(r"^<!-- page 1 -->\n", "", (Path(t) / "o.md").read_text(encoding="utf-8")).strip()


class NumberedTitles(unittest.TestCase):
    def test_sections(self):
        self.assertEqual(heads("Title\n=====\n\n1. Purpose\n----------\n\ntext a\n\n2. Scope\n--------\ntext b\n"), "Title\n=====\n\n## 1. Purpose\n\ntext a\n\n## 2. Scope\ntext b\n")
        self.assertEqual(heads("1. Purpose\n==========\n\ntext a\n"), "# 1. Purpose\n\ntext a\n")
        self.assertEqual(heads("1. Purpose\r\n----------\r\n\r\ntext\r\n".replace("\r\n", "\n")), "## 1. Purpose\n\ntext\n")

    def test_lists_and_rules_stay(self):
        for s in ("Steps:\n\n1. open\n2. close\n3. go\n---\nnext part\n", "Steps:\n\n1. open\n\n2. close\n\n3. go\n---\nnext part\n", "```\n1. Purpose\n----\n```\n", "> 1. Purpose\n> ----\n> text\n",
                  "Intro\n\n1. Purpose\n---\n"):
            self.assertEqual(heads(s), s)


class BoldTitles(unittest.TestCase):
    def test_sections(self):
        self.assertEqual(heads("# T\n\n**Opening hours**\n\nWe open at 9.\n\n**Prices**\n\n- one\n- two\n\n**Way**\n\ntext\n"),
                         "# T\n\n## Opening hours\n\nWe open at 9.\n\n## Prices\n\n- one\n- two\n\n## Way\n\ntext\n")
        self.assertEqual(heads("**Shop guide**\n\n**Opening hours**\n\nWe open at 9.\n\n**Prices**\n\ntext\n"), "# Shop guide\n\n## Opening hours\n\nWe open at 9.\n\n## Prices\n\ntext\n")

    def test_numbers_give_the_level(self):
        self.assertEqual(re.findall(r"^#+", heads("# T\n\n**1. Hours**\n\nWe open.\n\n**1.1 Prices**\n\n- one\n\n**2. Way**\n\ntext\n"), re.M), ["#", "##", "###", "##"])

    def test_name_of_a_table_is_no_title(self):
        s = heads("# T\n\n**Opening hours**\n\nWe open at 9.\n\n**Table of rates**\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n**Way**\n\ntext\n")
        self.assertIn("## Opening hours\n", s)
        self.assertIn("\n**Table of rates**\n\n| a", s)
        self.assertIn("## Way\n", s)

    def test_bold_first_line(self):
        self.assertEqual(heads("**Describe the bug**\nThe page is empty.\n\n**To reproduce**\nSteps:\n1. open\n2. close\n"), "## Describe the bug\nThe page is empty.\n\n## To reproduce\nSteps:\n1. open\n2. close\n")

    def test_stays(self):
        for s in ("# T\n\n## S\n\n**Opening hours**\n\nWe open at 9.\n\n**Prices**\n\ntext\n",
                  "# T\n\n**Anna**\n\nHello.\n\n**Bob**\n\nHi.\n\n**Anna**\n\nBye.\n\n**Bob**\n\nBye.\n",
                  "# T\n\n**Note:**\n\nHello.\n\n**Hint:**\n\nHi.\n", "# T\n\n**Name** Kim\n\n**Age** 5\n", "# T\n\n**a** and **b**\n\ntext\n\n**c** and **d**\n\ntext\n",
                  "# T\n\n**A part**\n\ntext\n", "# T\n\n**Hours**\n\nWe open at 9.\n\n**Prices**\n\n- one\n- two\n",
                  "# T\n\n- **a**\n\n  text\n- **b**\n\n  text\n"):
            self.assertEqual(heads(s), s)

    def test_title_above_sections(self):
        self.assertEqual(heads("**Project X**\n\nintro\n\n## Install\n\ntext\n\n## Use\n\ntext\n"), "# Project X\n\nintro\n\n## Install\n\ntext\n\n## Use\n\ntext\n")


class HtmlTitles(unittest.TestCase):
    def test_heading(self):
        self.assertEqual(heads('<h1 align="center">qzvt</h1>\n\n<p align="center">text</p>\n'), '# qzvt\n\n<p align="center">text</p>\n')
        self.assertEqual(heads('<h2><a href="https://x.y/z">Site</a> page <a name="q"></a></h2>\n\ntext\n'), "## [Site](https://x.y/z) page\n\ntext\n")
        self.assertIn('<img src="logo.png" alt="logo"></a>\n\n# Name of `a<b`\n',
                      heads('<div align="center">\n  <h1>\n    <a href="https://x.y"><img src="logo.png" alt="logo"></a>\n    <br>\n    Name of <code>a&lt;b</code>\n  </h1>\n</div>\ntext\n'))

    def test_stays(self):
        for s in ('<h1 align="center"><img src="logo.png" alt="Name"></h1>\n\ntext\n', "<table><tr><td><h3>In cell</h3></td></tr></table>\n\ntext\n", "<details>\n<summary><h3>More</h3></summary>\n\ntext\n\n</details>\n",
                  "<pre>\n<h1>x</h1>\n</pre>\n\ntext\n", "<!-- <h1>x</h1> -->\n\ntext\n", "```html\n<h1>x</h1>\n```\n"):
            self.assertEqual(heads(s), s)


class HashTitles(unittest.TestCase):
    def test_without_space(self):
        self.assertEqual(heads("#through\n\nEasy.\n\n##Install\nnpm i\n\n###Usage\n\ntext\n"), "# through\n\nEasy.\n\n## Install\nnpm i\n\n### Usage\n\ntext\n")

    def test_stays(self):
        for s in ("#travel #food\n\ntext\n", "#31 empty lines\n\ntext\n", "# Setup\n\n#For python3.10\n\ntext\n", "text\n\n#pragma once\n\ntext\n"):
            self.assertEqual(heads(s), s)

    def test_pictures_and_names_of_places(self):
        self.assertEqual(heads("# uuid [![CI](https://a.b/c.svg?x=(1))](https://a.b/q) [![B](u)](v)\n\ntext\n"), "# uuid\n\n[![CI](https://a.b/c.svg?x=(1))](https://a.b/q) [![B](u)](v)\n\ntext\n")
        self.assertEqual(heads("# [![logo](l)](m) Name ![x](y)\n\ntext\n"), "[![logo](l)](m)\n\n# Name\n\n![x](y)\n\ntext\n")
        self.assertEqual(heads("### Mocking {#MockingMethods}\n\n## Set {1, 2}\n"), "### Mocking\n\n## Set {1, 2}\n")
        for s in ("# ![Qzv](https://qzv.test/x.png)\n\ntext\n", "# A ![x](y) B\n\ntext\n"):
            self.assertEqual(heads(s), s)


class FrontMatter(unittest.TestCase):
    F = '---\ntitle: "Harbour notes"\nauthor: Kim\n---\n'

    def test_title_is_written(self):
        self.assertTrue(page(self.F + "\nIntro.\n\n## Use\n\n```bash\n# install it\npip install x\n```\n").startswith("# Harbour notes\n"))
        self.assertTrue(page(self.F + "\n# 1.0\n\ntext\n\n# 0.9\n\ntext\n").startswith("# Harbour notes\n"))
        self.assertTrue(page("---\ntitle: >-\n  A long\n  title\nauthor: Kim\n---\n\ntext\n").startswith("# A long title\n"))
        self.assertTrue(page('+++\ntitle = "Notes"\n+++\n\ntext\n').startswith("# Notes\n"))

    def test_title_stands_in_the_text(self):
        for body in ("# Harbour notes\n\ntext", "# Another name\n\ntext\n\n## S", "Harbour\n=======\n\ntext"):
            self.assertEqual(len(re.findall(r"^# |^=+$", page(self.F + "\n" + body + "\n"), re.M)), 1)

    def test_no_title(self):
        self.assertEqual(page("---\ntitle:\nauthor: Kim\n---\n\ntext\n"), "text")
        self.assertIn("text\n", page("---\ntext\n---\n\nmore\n"))


class Notes(unittest.TestCase):
    def test_title(self):
        self.assertEqual(heads("Title: Walk along the harbour\nDate: 2025-03-18\nTags: walk, notes\n\ntext\n"), "# Walk along the harbour\n\nDate: 2025-03-18\nTags: walk, notes\n\ntext\n")
        self.assertEqual(heads("날짜: 2025-03-18\n제목: 산책\n\n본문입니다.\n"), "날짜: 2025-03-18\n\n# 산책\n\n본문입니다.\n")
        self.assertEqual(heads("From: Mira <mira@example.org>\nTo: all@example.org\nDate: Tue, 18 Mar 2025\nSubject: Version 2 is out\n\nHello,\n"),
                         "From: Mira <mira@example.org>\nTo: all@example.org\nDate: Tue, 18 Mar 2025\n\n# Version 2 is out\n\nHello,\n")

    def test_stays(self):
        for s in ("Title: Walk\nDate: 2025-03-18\n\n# Walk along\n\ntext\n", "Note: this is it\nand more: of it\n\ntext\n", "Title: one line only\n\ntext\n", "text\n\nTitle: Walk\nDate: 2025-03-18\n"):
            self.assertEqual(heads(s), s)


class Tables(unittest.TestCase):
    def test_words_in_angle_brackets(self):
        s = page("| Type | Text |\n|---|---|\n| `Array<string>` | a < b and <name> x<sup>2</sup> |\n| <https://x.y/z> | \\<esc\\> <b>bold</b> <br> next |\nText right below.\n")
        self.assertIn("<tr><td>`Array&lt;string&gt;`</td><td>a &lt; b and &lt;name&gt; x<sup>2</sup></td></tr>", s)
        self.assertIn("<tr><td>https://x.y/z</td><td>&lt;esc&gt; **bold** <br> next</td></tr>", s)
        self.assertTrue(s.endswith("</table>\n\nText right below."))

    def test_blocks_in_a_cell(self):
        s = page("<table>\n<tr><td><ul><li>one</li><li>two</li></ul></td><td><p>first para</p><p>second para</p></td></tr>\n</table>\n")
        self.assertIn("<tr><td>one<br>two</td><td>first para<br>second para</td></tr>", s)

    def test_drawn_tables(self):
        s = page("# T\n\n  Boat      Day\n  --------- -----\n  Canoe     10\n  Rowboat   20\n\n  : Table 1. Boats\n\n+-------+----------+\n| A     | B        |\n+=======+==========+\n| - one | First.   |\n| - two |          |\n|       | Second.  |\n"
                 "+-------+----------+\n| wide cell        |\n+------------------+\n")
        self.assertIn("<tr><td>Boat</td><td>Day</td></tr>\n<tr><td>Canoe</td><td>10</td></tr>\n<tr><td>Rowboat</td><td>20</td></tr>\n</table>\n\nTable 1. Boats", s)
        self.assertIn("<tr><td>- one<br>- two</td><td>First.<br>Second.</td></tr>\n<tr><td colspan=\"2\">wide cell</td></tr>", s)

    def test_rules_are_no_tables(self):
        for s in ("# T\n\n--- ---\n\ntext", "# T\n\nSome text  -- with dashes\n--- --- x", "# T\n\nusage: x [-h]\n\n--opt a  --opt b\n-- --", "# T\n\n    -- --\n    a  b\n    -- --"):
            self.assertEqual(page(s + "\n"), s)


class Blocks(unittest.TestCase):
    def test_picture_above_a_list(self):
        self.assertIn("</figure>\n\n- a", page("# T\n\n![x](y.png)\n- a\n- b\n"))

    def test_tree_keeps_its_lines(self):
        self.assertIn("project/\n├── src/\n│   ├── main.py\n└── README.md", page("# T\n\nproject/\n├── src/\n│   ├── main.py\n└── README.md\n"))

    def test_mark_never_stands_in_code(self):
        now = None
        for line, inside in (("````md", True), ("```", True), ("# no heading", True), ("````", False), ("# heading", False), ("~~~", True), ("```", True), ("~~~~", False), ("```a`b", False)):
            now = docmark._fence(line, now)
            self.assertEqual(bool(now), inside, line)


if __name__ == "__main__":
    unittest.main()
