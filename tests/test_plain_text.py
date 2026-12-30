"""Plain text files."""
import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from atparser.formats import txtstruct as X  # noqa: E402

WRAPPED = ("The harbour was built in the spring of the year and has been repaired three\ntimes since then, most recently after the storm that broke the outer wall in\n"
           "the night of the second of March. The town paid for the work.\n")
SENTENCE = "The office is open from nine to five and closed on public holidays."


def out(src):
    return X.txt_to_md(src).strip()


class Case(unittest.TestCase):
    def gives(self, src, want):
        self.assertEqual(out(src), want.strip())

    def heads(self, src):
        return re.findall(r"^#+ .*", re.sub(r"^```.*?^```", "", out(src), flags=re.M | re.S), re.M)


class Titles(Case):
    def test_number_over_a_rule(self):
        self.assertEqual(self.heads("Rules of the house\n==================\n\n1. Purpose\n----------\n" + SENTENCE + "\n\n2. Scope\n--------\n" + SENTENCE + "\n"), ["# Rules of the house", "## 1. Purpose", "## 2. Scope"])

    def test_marks_around_a_title(self):
        self.assertEqual(self.heads("= House rules =\n\n" + SENTENCE + "\n\n== Purpose ==\n\n" + SENTENCE + "\n\n== Scope ==\n\n" + SENTENCE + "\n"), ["# House rules", "## Purpose", "## Scope"])
        self.assertEqual(self.heads("--------------- Monday ---------------\n[Kim] [8:12] Where do we meet?\n[Lee] [8:13] At the station.\n[Kim] [8:14] Good.\n--------------- Tuesday ---------------\n[Kim] [9:12] Here.\n"), ["# Monday", "# Tuesday"])
        self.assertEqual(self.heads("*** Sat, 3 Sep 2016 22:23:21 ***\nresult 5\n\n--- end of the file ---\n"), [])

    def test_note_with_keys(self):
        self.gives("Title: Walk along the harbour\nDate: 2025-03-18\nTags: walk, notes\n\n" + SENTENCE + "\n\nThings to bring\n- water\n- a map\n",
                   "# Walk along the harbour\n\nDate: 2025-03-18\n\nTags: walk, notes\n\n" + SENTENCE + "\n\nThings to bring\n\n- water\n- a map")

    def test_signs_of_chapters(self):
        self.assertEqual(self.heads("안내문\n\n□ 신청 방법\n\n신청서는 쓰려는 날의 3일 전까지 냅니다.\n\n□ 문의\n\n생활문화과로 전화해 주시기 바랍니다.\n"), ["# 안내문", "## □ 신청 방법", "## □ 문의"])

    def test_titles_under_backticks(self):
        self.gives("The list is kept by hand.\n\nDevelopment Lead\n````````````````\n\n- Ned\n- Tavi\n\nRequests\n````````\n\n- Rodrick\n", "The list is kept by hand.\n\n# Development Lead\n\n- Ned\n- Tavi\n\n# Requests\n\n- Rodrick")

    def test_first_line_of_a_numbered_paragraph(self):
        s = ("2. Limits\n\n2.1 You may not take apart, change or translate the program, or remove the\nnotes about the rights from any part of the program or its copies.\n\n"
             "2.2 You may not use the program in any manner that would cause it to become\nsubject to another licence, and you may not lend it to other persons.\n\n" + WRAPPED)
        self.assertFalse([h for h in self.heads(s) if "You may" in h])
        self.assertIn("2.1 You may not take apart, change or translate the program, or remove the notes about the rights from any part of the program or its copies.\n", out(s))

    def test_comments_are_no_titles(self):
        s = "# This list names the values of the sensor\n# one value in a line\n#\n# Version 2\n\n10 20 30\n\n# next part\n\n40 50 60\n"
        self.assertFalse(X.is_markdown(s.split("\n")))
        self.assertFalse([h for h in self.heads(s) if "list" in h or "Version" in h])
        self.assertTrue(X.is_markdown("# Title\n\nSome text here.\n\n## Part\n\nMore text.\n".split("\n")))


class Centred(Case):
    T = "The members of the club may use the boats on every day of the week, but\nonly when the wind is weak and the water is calm.  A boat that is taken\nout has to be back before it gets dark.\n"

    def mid(self, *lines):
        return "".join(" " * ((70 - len(x)) // 2) + x + "\n" for x in lines) + "\n"

    def test_title_block_and_sections(self):
        src = self.mid("Rules for the Use", "of the Boats", "River Trust", "2 June 2028") + self.T + "\n" + self.mid("Preamble") + self.T + "\n" + self.mid("TERMS OF USE") + self.T
        md = out(src)
        self.assertEqual(re.findall(r"(?m)^#.*$", md), ["# Rules for the Use of the Boats", "## Preamble", "## TERMS OF USE"])
        self.assertIn("\n\nRiver Trust\n\n2 June 2028\n\nThe members of the club may use the boats on every day of the week, but only when", md)

    def test_title_block_in_single_lines(self):
        md = out(self.mid("Boats") + self.mid("Owen Tarrant") + self.T + "\n" + self.mid("First part") + self.T + "\n" + self.mid("Second part") + self.T)
        self.assertEqual(re.findall(r"(?m)^#.*$", md), ["# Boats", "## First part", "## Second part"])

    def test_no_titles(self):
        md = out("Boats\n\n" + "".join(self.T + "\n" + self.mid(x) for x in ("River Trust, page", "Table 1 Boats", "River Trust, page", "the rest of it:")) + self.T)
        self.assertEqual(re.findall(r"(?m)^#.*$", md), ["# Boats"])
        code = "Tool\n\n" + self.T + "\n" + " " * 8 + "def run(x):\n" + "".join(" " * 24 + y + "\n" for y in ("a = open(x)", "# close the file", "b = a.read(12)", "a.close()", "return b[:-1], len(b)"))
        self.assertIn("```\ndef run(x):\n                a = open(x)\n                # close the file\n", out(code + "\n" + self.T))


class Lines(Case):
    def test_wrapped_paragraph(self):
        self.gives(WRAPPED + "\n" + WRAPPED, "\n\n".join([WRAPPED.replace("\n", " ").strip()] * 2))

    def test_short_lines_stay_lines(self):
        self.gives("Weekend trip\n\npicnic blanket\ntwo bottles of water\nspare socks\nsnacks\n\nLucy Hart\n010-0000-0007\nx36@example.org\n",
                   "# Weekend trip\n\npicnic blanket\n\ntwo bottles of water\n\nspare socks\n\nsnacks\n\nLucy Hart\n\n010-0000-0007\n\nx36@example.org")

    def test_chinese_and_japanese(self):
        self.assertIn("交換品の価格は4,200円です。タンクは41度以下のぬるま湯で洗ってください。",
                      out("フィルターは10か月ごとに交換し、交換品の価格は4,200円です。タンクは41度以下\nのぬるま湯で洗ってください。\n\n本体のまわり38センチ以内に燃えやすい物を置かないでください。ぬれた手でボタンに触\nれないでください。\n"))

    def test_chat(self):
        s = "12/03/2024, 15:21 - Anna Berg: Did the parcel arrive?\n12/03/2024, 15:23 - Tom Reed: Not yet. The courier said it will be here today\n12/03/2024, 15:24 - Anna Berg: Good\n13/03/2024, 09:02 - Tom Reed: It is here now\n"
        self.assertEqual(out(s).split("\n\n"), s.strip().split("\n"))

    def test_mail(self):
        o = out("From: Mira <mira@example.org>\nTo: users@example.org\nDate: Tue, 18 Mar 2025 21:10:44 +0100\nSubject: Version 2.4.1 is out\n\nHello everyone,\n\n" + WRAPPED + "\nOn Mon, 17 Mar 2025, Tom wrote:\n> Will the next version close the sockets? We see about 300 of\n> them after a night.\n\n"
                "Best regards\nMira\n")
        self.assertTrue(o.startswith("# Version 2.4.1 is out\n\nFrom: Mira <mira@example.org>\n\nTo: users@example.org\n\nDate: "))
        self.assertIn(WRAPPED.replace("\n", " ").strip(), o)
        self.assertIn("> Will the next version close the sockets? We see about 300 of them after a night.", o)
        self.assertIn("Best regards\n\nMira", o)

    def test_rest_of_an_item_at_the_margin(self):
        self.assertIn("- The committee agreed to buy new chairs for the hall and to paint the walls before the summer begins.\n- The next meeting", out(
            WRAPPED + "\n- The committee agreed to buy new chairs for the hall and to paint the walls\nbefore the summer begins.\n- The next meeting is in May.\n"))

    def test_term_and_explanation(self):
        self.gives("These programs show how the parts of the library work together, and all of them\nmay be used in other projects.\n\notter.py\n   A short quiz starring an otter that draws on a set of common and\n   important modules.\n\nfonts.py\n   Shows all fonts of the system in a window, one below the other, and\n   lets you choose.\n",
                   "These programs show how the parts of the library work together, and all of them may be used in other projects.\n\notter.py\n\nA short quiz starring an otter that draws on a set of common and important modules.\n\nfonts.py\n\n"
                   "Shows all fonts of the system in a window, one below the other, and lets you choose.")


class Verbatim(Case):
    def test_fence(self):
        s = "How to start\n\n```\n# a comment\nport --list\n\n1. no list\n```\n\n" + SENTENCE + "\n"
        self.assertIn("```\n# a comment\nport --list\n\n1. no list\n```\n\n" + SENTENCE, out(s))

    def test_code_without_a_fence(self):
        self.assertIn("```\ndef load(path):\n    # read the plan\n    with open(path) as f:\n        return json.load(f)\n```", out("Use it like this:\n\n    def load(path):\n        # read the plan\n        with open(path) as f:\n            return json.load(f)\n\n" + SENTENCE + "\n"))
        self.assertIn("```\n$ cd harbour\n$ make install\n```", out(SENTENCE + "\n\n$ cd harbour\n$ make install\n\n" + SENTENCE + "\n"))

    def test_indented_text_is_no_code(self):
        self.assertNotIn("```", out("Notes\n\n    The hall is let to clubs and families of the town, and the fee is paid\n    in advance.\n\n    Please leave the rooms as you found them.\n"))

    def test_tree(self):
        t = "project/\n├── src/\n│   ├── main.py      # the program\n│   └── util.py\n└── README.md"
        self.gives("The files are kept like this:\n\n" + t + "\n\n" + SENTENCE + "\n", "The files are kept like this:\n\n```\n" + t + "\n```\n\n" + SENTENCE)
        t = "docs\n|-- index.txt\n|-- guide\n|   `-- first.txt\n`-- licence.txt"
        self.assertIn("The files:\n\n```\n" + t + "\n```", out("The files:\n" + t + "\n\n" + SENTENCE + "\n"))

    def test_boxes_and_arrows(self):
        for t in ("+--------+      +--------+\n| Client | ---> | Server |\n+--------+      +--------+", "+-------+\n| Start |\n+-------+\n    |\n    v\n+-------+\n| Check |\n+-------+"):
            self.assertIn("```\n" + t + "\n```", out("This is the way:\n\n" + t + "\n\n" + SENTENCE + "\n"))

    def test_table_with_empty_row_is_no_drawing(self):
        o = out("Values:\n\n+------+-------+\n| Name | Count |\n+======+=======+\n| a    | 1     |\n|      |       |\n| b    |       |\n+------+-------+\n")
        self.assertIn("<td>Name</td><td>Count</td>", o)
        self.assertNotIn("```", o)

    def test_encoded_data_in_its_frame(self):
        key = "-----BEGIN CERTIFICATE-----\nMIICNqVwYS81VP7Hb1DX8pPd5khxE3pyIgKpaUnArl63XykWZeiNNCiia3anXn9k\n3ksu9mI4ROnl89Sm995ytbxAk7jqevt0MLaMRTvetw0tESulEETldq8b8Vw2zbJY\n\nq7RmTzXa==\n-----END CERTIFICATE-----"
        self.assertEqual(out("Keys of the office\n\nUse this one.\n\n" + key + "\n\nIt ends in May.\n"), "# Keys of the office\n\nUse this one.\n\n```\n" + key + "\n```\n\nIt ends in May.")
        self.assertNotIn("```", out("Keys of the office\n\nUse this one.\n\n-----BEGIN CERTIFICATE-----\n\nThe rest of the page is missing.\n"))

    def test_rules_of_a_grammar(self):
        g = "args: '(' [list] ')'\nlist: (\n  (item ['=' test] (',' item ['=' test])* [',' [\n        '*' [item] (',' item)*\n      | '**' item [',']]]\n)"
        self.assertEqual(out("Rules\n\nThis is the grammar of the tool.\n\n" + g + "\n\nIt was made in 2019.\n"), "# Rules\n\nThis is the grammar of the tool.\n\n```\n" + g + "\n```\n\nIt was made in 2019.")
        self.assertNotIn("```", out("Order\n\nPlease tick what you need.\n\n[ ] apples  [ ] pears\n[x] plums   [ ] figs\n\nThank you.\n"))


if __name__ == "__main__":
    unittest.main()
