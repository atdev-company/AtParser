"""Light markup in text files."""
import re
import sys
import time
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from atparser.formats import lightmark as L, txtstruct as X  # noqa: E402


class Case(unittest.TestCase):
    name = ""

    def has(self, src, *parts, kind=None):
        self.assertEqual(L.kind(src), kind or self.name)
        out, at = L.to_markdown(src), 0
        for p in parts:
            k = out.find(p, at)
            self.assertGreaterEqual(k, 0, "%r is not in, or not in this order:\n%s" % (p, out))
            at = k + len(p)
        return out


class Rest(Case):
    name = "rst"
    TOP = "==============\nHarbour Client\n==============\n\n"

    def test_page(self):
        self.has(self.TOP + ":Author: Mira\n:Version: 2.4.1\n\n.. contents:: Table of Contents\n   :depth: 2\n\nIt retries **three** times. See `the\nproject page <https://example.org/h>`_ for\nmore.\n\n"
                 "Installation\n============\n\nRun this::\n\n    pip install harbour\n\n.. note::\n\n   The old ``setup.py`` route is gone.\n\nFrom source\n-----------\n\n.. code-block:: bash\n\n   cd harbour\n",
                 "# Harbour Client\n\n- **Author**: Mira\n- **Version**: 2.4.1\n\nIt retries **three** times. See [the project page](https://example.org/h) for more.\n\n## Installation\n\nRun this:\n\n```\npip install harbour\n```\n\n"
                 "**Note:** The old `setup.py` route is gone.\n\n### From source\n\n```bash\ncd harbour\n```")

    def test_tables(self):
        self.has(self.TOP + "=======  ======\nName     Value\n=======  ======\na        1\nb  c     2\n=======  ======\n\n+-----+-----+\n| A   | B   |\n+=====+=====+\n| x         |\n+-----+-----+\n| - l | t   |\n+-----+-----+\n\n.. note:: x\n",
                 "<tr><td>Name</td><td>Value</td></tr>\n<tr><td>a</td><td>1</td></tr>\n<tr><td>b c</td><td>2</td></tr>", '<tr><td colspan="2">x</td></tr>\n<tr><td>- l</td><td>t</td></tr>')

    def test_lists(self):
        self.has(self.TOP + "* a wrapped\n  item\n* b\n\n  1. one\n  2. two\n\n#. first\n#. second\n\n``timeout``\n    Seconds to wait.\n\n-a  do this\n-b FILE  do that\n\nWhen the result of a lookup run is reported, we accept every kind of value except that:\n  * no text\n  * no numbers\n\n.. note:: x\n",
                 "- a wrapped item\n- b\n  1. one\n  2. two\n", "1. first\n2. second\n", "- **`timeout`**: Seconds to wait.\n", "- `-a` do this\n- `-b FILE` do that\n", "every kind of value except that:\n\n- no text\n- no numbers\n")

    def test_role_at_the_start_of_an_item(self):
        self.has(self.TOP + "* :ref:`one`: First page\n* :func:`two`: Second page\n", "- one: First page\n- `two`: Second page\n")

    def test_titles_under_backticks(self):
        self.has("Lead\n````\n\n- Ned\n\nPatches and more\n````````````````\n\n- Jay `x <y>`_\n\n.. note:: z\n", "# Lead\n\n- Ned\n\n# Patches and more\n\n- Jay [x](y)\n")

    def test_notes_and_comments(self):
        out = self.has(self.TOP + "Text [1]_ with |v|.\n\n.. |v| replace:: version 2\n.. [1] A footnote.\n\n.. a remark for writers\n\n.. figure:: a.png\n   :width: 30\n\n   The old port\n",
                       "Text [1] with version 2.", "[1] A footnote.", "<!-- a remark for writers -->", "![", "The old port")
        self.assertNotIn("width", out)


class Asciidoc(Case):
    name = "asciidoc"

    def test_page(self):
        self.has("= Harbour Guide\nMira Lindqvist <mira@example.org>\nv2.4, 2025-03-18\n:toc:\n:product: Harbour Tools\n\n{product} runs on *Linux* and _macOS_.footnote:[Not on Windows.] See https://example.org/h[the page].\n\n"
                 "== Installation\n\n[source,bash]\n----\npip install harbour\n----\n\nNOTE: Python 3.9 is needed.\n\n=== From source\n\n. Clone it.\n. Build it.\n.. Use a clean folder.\n",
                 "# Harbour Guide\n\nMira Lindqvist", "Harbour Tools runs on **Linux** and *macOS*.[1] See [the page](https://example.org/h).\n\n## Installation\n\n```bash\npip install harbour\n```\n\n**Note:** Python 3.9 is needed.\n\n"
                 "### From source\n\n1. Clone it.\n2. Build it.\n   1. Use a clean folder.", "[1] Not on Windows.")

    def test_table_and_blocks(self):
        self.has("= T\n\n.Exit codes\n[cols=\"1,3\",options=\"header\"]\n|===\n|Code |Meaning\n\n|0\n|All went well\n\n2+|Others are reserved\n.2+|both |x\n|z\n|===\n\n[WARNING]\n====\nDo not stop.\n\n* It locks.\n====\n\n[quote, A. Captain]\n____\nA calm sea.\n____\n\n`-p`:: The port.\n",
                 "Exit codes\n\n<table>\n<tr><td>Code</td><td>Meaning</td></tr>\n<tr><td>0</td><td>All went well</td></tr>\n<tr><td colspan=\"2\">Others are reserved</td></tr>\n<tr><td rowspan=\"2\">both</td><td>x</td></tr>\n<tr><td>z</td></tr>\n</table>",
                 "**Warning:** Do not stop.\n\n- It locks.", "> A calm sea.\n>\n> — A. Captain", "- **`-p`**: The port.")


class Wiki(Case):
    name = "mediawiki"

    def test_page(self):
        self.has("'''Harbour Bridge''' is in [[Northport]].<ref>City archive.</ref>\n\n== History ==\nWork began under [[John B (engineer)|John B]].\n\n=== Fire ===\n* one\n** two\n# three\n\n"
                 "{| class=\"wikitable\"\n|+ Data\n! Part !! Year\n|-\n| Main || 1930\n|-\n| colspan=\"2\" | none\n|}\n\n<syntaxhighlight lang=\"python\">\nx < 3\n</syntaxhighlight>\n",
                 "**Harbour Bridge** is in Northport.[1]\n\n## History\n\nWork began under John B.\n\n### Fire\n\n- one\n  - two\n1. three\n\nData\n\n<table>\n<tr><td>Part</td><td>Year</td></tr>\n<tr><td>Main</td><td>1930</td></tr>\n"
                 "<tr><td colspan=\"2\">none</td></tr>\n</table>\n\n```python\nx < 3\n```", "[1] City archive.")

    def test_code_tag_or_anchor_is_a_sign(self):
        self.has("= Minutes =\n\nVenue: Old Station\n\n<syntaxhighlight lang=\"yaml\">port: 8080</syntaxhighlight>\n\n== Actions ==\n\ntext\n", "# Minutes\n", "```yaml\nport: 8080\n```", "## Actions\n")
        self.has('<span id="a"></span>\n= Questions =\n\n<span id="b"></span>\n== How? ==\n\ntext\n', "# Questions\n\n## How?\n\ntext")

    def test_dokuwiki(self):
        self.has("====== Harbour Wiki ======\n\nIt //opens// at **8:00**. Call ''port'' or see [[https://example.org/p|the plan]].\n\n===== Prices =====\n\n^ Boat ^ Day ^\n| Canoe | 10 |\n| Raft ||\n\n  * first\n    * nested\n  - one\n\n<code bash>\n# all\nport\n</code>\n",
                 "# Harbour Wiki\n\nIt *opens* at **8:00**. Call `port` or see [the plan](https://example.org/p).\n\n## Prices\n\n<table>\n<tr><td>Boat</td><td>Day</td></tr>\n<tr><td>Canoe</td><td>10</td></tr>\n<tr><td colspan=\"2\">Raft</td></tr>\n</table>\n\n"
                 "- first\n  - nested\n1. one\n\n```bash\n# all\nport\n```", kind="dokuwiki")


class Org(Case):
    name = "org"

    def test_page(self):
        self.has("#+TITLE: Harbour Notes\n#+OPTIONS: toc:nil\n\nText with *bold*, /italic/ and =code=, but 2 * 3 * 4 and a/b/c.[fn:1]\n\n* Repair\n:PROPERTIES:\n:ID: 1234\n:END:\nOrder [[https://example.org][wood]].\n\n** Steps\n1. Measure\n   - length\n2. Saw\n- [X] done\n\n"
                 "| Item | Cost |\n|------+------|\n| Wood | 120 |\n\n#+BEGIN_SRC python\nx = 1  # * star\n#+END_SRC\n\n[fn:1] Not *all*.\n",
                 "# Harbour Notes\n\nText with **bold**, *italic* and `code`, but 2 * 3 * 4 and a/b/c.[1]\n\n## Repair\n\nOrder [wood](https://example.org).\n\n### Steps\n\n1. Measure\n   - length\n2. Saw\n- [X] done\n\n"
                 "<table>\n<tr><td>Item</td><td>Cost</td></tr>\n<tr><td>Wood</td><td>120</td></tr>\n</table>\n\n```python\nx = 1  # * star\n```\n\n[1] Not **all**.")


class Dots(Case):
    name = "dots"

    def test_textile(self):
        self.has('h1. Harbour Guide\n\nThe harbour is *open* to @all@. See "the plan":https://example.org/p.\n\nh2(#prices). Prices\n\n|_. Boat |_. Day |\n|Canoe |10 |\n|\\2. Rowboat |\n\n* first\n** nested\n# one\n\nbc. port --list\n\n!map.png(Map)!\n',
                 "# Harbour Guide\n\nThe harbour is **open** to `all`. See [the plan](https://example.org/p).\n\n## Prices\n\n<table>\n<tr><td>Boat</td><td>Day</td></tr>\n<tr><td>Canoe</td><td>10</td></tr>\n<tr><td colspan=\"2\">Rowboat</td></tr>\n</table>\n\n"
                 "- first\n  - nested\n1. one\n\n```\nport --list\n```")

    def test_jira(self):
        self.has("h1. Release 4.2\n\nIt is *stable* and _tested_. See [the notes|https://example.org/n].\n\nh2. Changes\n\n* new list\n** with {{--all}}\n# first\n\n||Area||After||\n|start|1 s|\n\n{code:java}\nint a = 1; // *no bold*\n{code}\n\n{quote}\nIt works.\n{quote}\n",
                 "# Release 4.2\n\nIt is **stable** and *tested*. See [the notes](https://example.org/n).\n\n## Changes\n\n- new list\n  - with `--all`\n1. first\n\n<table>\n<tr><td>Area</td><td>After</td></tr>\n<tr><td>start</td><td>1 s</td></tr>\n</table>\n\n"
                 "```java\nint a = 1; // *no bold*\n```\n\n> It works.")


class NoOther(unittest.TestCase):
    def test_markdown(self):
        for s in ("# Title\n\nText with **bold** and a [link](https://example.org).\n\n## Part\n\n* a\n* b\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
                  "Title\n=====\n\nPart\n----\n\n`code` and *emphasis*.\n", "# T\n\n```rst\n.. note:: x\n\nTitle\n=====\n```\n\n```\n{| class=\"wikitable\"\n|}\n== x ==\n```\n",
                  "* one\n* two\n\n**bold** text\n\n* three\n"):
            self.assertIsNone(L.kind(s), s)

    def test_plain_text(self):
        for s in ("Minutes\n\n1. Purpose\n\nWe met at 9:00.\n\n2. Result\n\nNothing was decided.\n", "== Sample application ==\nThis sample shows two kernels.\nCompile the code:\n==================\n",
                  "PURPOSE\n\n  * a point\n  * another point\n\nSee http://example.org for more.\n", "Total = 5\n\nName:  Kim\nAge:   40\n"):
            self.assertIsNone(L.kind(s), s)
            self.assertIsNone(L.to_markdown(s))

    def test_spaces_at_line_ends(self):
        for s in ("h1. Plan\n\nh2. Costs\n\n|_. Item |_. Sum |\n| Boat | 12 |\n| Rope | 3 |\n\n* one\n* two\n", "h1. Plan\n\n||Item||Sum||\n|Boat|12|\n|Rope|3|\n\n# one\n# two\n",
                  "= Plan\n\n== Costs\n\n|===\n|Item |Sum\n\n|Boat |12\n|===\n\n* one\n* two\n", "Plan\n====\n\nCosts\n-----\n\n+------+-----+\n| Item | Sum |\n+======+=====+\n| Boat | 12  |\n+------+-----+\n\n.. note:: Bring a rope.\n"):
            self.assertIn("Boat</td><td>12</td></tr>", L.to_markdown(s))
            self.assertEqual(L.to_markdown(s.replace("\n", "  \n")), L.to_markdown(s))

    def test_words_survive(self):
        src = "Harbour\n=======\n\n.. unknown:: argument words\n   :option: chosen value\n\n   Inner *text* here.\n\n.. |left| replace:: over\n\n:term:`Basin` and :doc:`the guide <guide>`.\n"
        out = L.to_markdown(src)
        for w in re.findall(r"[a-z]{4,}", "argument words chosen value Inner text here over Basin guide".lower()):
            self.assertIn(w, out.lower())


class Large(unittest.TestCase):
    def test_long_page(self):
        part = "== Part %d ==\nSome words about [[Pumps]].\n\n<syntaxhighlight lang=\"sh\">\nmake %d\n</syntaxhighlight>\n\n* one\n* two\n\n" + "Water runs through the pipe to the tank. " * 60 + "\n\n"
        src = "".join(part % (k, k) for k in range(400))
        self.assertGreater(len(src), 1_000_000)
        self.assertEqual(L.kind(src), "mediawiki")
        self.assertEqual(L.to_markdown(src).count("```sh\nmake "), 400)

    def test_tags_without_end(self):
        src = "= List =\n\n" + '<file name="a/b/c.txt" size="12">\n' * 30000
        t = time.time()
        self.assertIsNone(L.kind(src))
        self.assertLess(time.time() - t, 5)
        self.assertEqual(L._unclosed("<code>a</code> <ref name=x /> {code:java}b{code} {code}c{code}\n#+begin_src\nd\n#+end_src\n<pre>"), 1)
        t = time.time()
        X.txt_to_md("# a\n" * 20000)
        self.assertLess(time.time() - t, 5)

    def test_table_in_a_table(self):
        out = L.to_markdown('{| class="wikitable"\n|-\n| a || b\n|-\n| outer\n{| class="inner"\n| x || y\n|}\n| c\n|}\n\n== Part ==\nText.\n')
        self.assertIn("<tr><td>outer<br><table><tr><td>x</td><td>y</td></tr></table></td><td>c</td></tr>", out)


if __name__ == "__main__":
    unittest.main()
