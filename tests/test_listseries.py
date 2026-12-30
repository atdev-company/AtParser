"""List depth within numbered series."""
import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))

from atparser import listseries as LS  # noqa: E402
from test_docx_declared import p  # noqa: E402
from test_word_files import FileCase, LONG  # noqa: E402


def items(s):
    return [{"t": "p", "text": "text"} if x == "|" else
            {"t": "p", "text": "text", "list": {"level": int(x[-1]), "ordered": x[0] != "*", "marker": x[:-1].replace("*", "\u2022"), "explicit": True}} for x in s.split()]


def after(s):
    b = items(s)
    LS.nest(b)
    return " ".join("%s%d" % (x["list"]["marker"].replace("\u2022", "*"), x["list"]["level"]) if x.get("list") else "|" for x in b)


class Series(unittest.TestCase):
    def test_markers(self):
        read = lambda *t: [(k[2] if len(k) > 1 else "*", v) for k, _, v in LS.read(t)]  # noqa: E731
        self.assertEqual(read("1.", "2.", "\u2022", "3."), [("1", 1), ("1", 2), ("*", None), ("1", 3)])
        self.assertEqual(read("(g)", "(h)", "(i)", "(j)"), [("a", 7), ("a", 8), ("a", 9), ("a", 10)])
        self.assertEqual(read("(b)", "(i)", "(ii)", "(v)", "(c)"), [("a", 2), ("i", 1), ("i", 2), ("a", 22), ("a", 3)])
        self.assertEqual(read("(iv)", "(v)", "A.", "B."), [("i", 4), ("i", 5), ("Aa", 1), ("Aa", 2)])

    def test_series_goes_on(self):
        for a, b in (("1.0 *0 *0 2.0 *0 3.0 *0 *0", "1.0 *1 *1 2.0 *1 3.0 *1 *1"), ("(1)0 (a)0 (b)0 (i)0 (ii)0 (c)0 (2)0 (a)0", "(1)0 (a)1 (b)1 (i)2 (ii)2 (c)1 (2)0 (a)1"),
                     ("1.0 1.10 1.20 2.0 2.10", "1.0 1.11 1.21 2.0 2.11"), ("a)0 *0 *1 b)0", "a)0 *1 *2 b)0"), ("1.0 a.1 *0 b.1 2.0", "1.0 a.1 *2 b.1 2.0"),
                     ("*0 1.0 *0 2.0 *0", "*0 1.0 *1 2.0 *1")):
            self.assertEqual(after(a), b)

    def test_nothing_to_tell(self):
        for a in ("1.0 *0 1.0 *0", "*0 1.0 2.0 *0", "1.0 2.0 3.0 a.0 b.0", "(g)0 (h)0 (i)0 (j)0", "1.0 a.1 b.1 2.0 a.1", "*0 *1 *0"):
            self.assertEqual(after(a), a)

    def test_order_of_the_document(self):
        self.assertEqual(after("1.0 *0 *0 2.0 *0 *0 3.0 | 4.0 *0 *0 | *0 *0"), "1.0 *1 *1 2.0 *1 *1 3.0 | 4.0 *1 *1 | *0 *0")
        self.assertEqual(after("(1)0 (a)1 (2)0 (a)1 (b)1 | (3)0 (a)0 (b)0"), "(1)0 (a)1 (2)0 (a)1 (b)1 | (3)0 (a)1 (b)1")
        self.assertEqual(after("(1)0 (a)1 (2)0 (a)1 | (3)0 (c)0"), "(1)0 (a)1 (2)0 (a)1 | (3)0 (c)0")

    def test_lines_of_a_contents_list(self):
        b = items("1.0 *0 2.0 *0 3.0")
        for x in b:
            x["pinfo"] = {"style_name": "toc 2"}
        LS.nest(b)
        self.assertEqual([x["list"]["level"] for x in b], [0] * 5)


class File(FileCase, unittest.TestCase):
    def test_two_lists(self):
        one, dot = lambda t: p(t, num=(3, 0)), lambda t: p(t, num=(1, 0))
        b = p(LONG) + one("The rooms are checked in spring.") + dot("doors") + dot("keys") + one("The halls are open.") + one("The office has more.") + dot("lights") + p(LONG)
        depth = lambda md: [len(m.group(1)) > 0 for m in re.finditer(r"(?m)^( *)(?:-|\d+\.) ", md)]  # noqa: E731
        self.assertEqual(depth(self.md(b)), [False, True, True, False, False, True])
        self.assertEqual(depth(self.md(b, off="-itemnest")), [False] * 6)


if __name__ == "__main__":
    unittest.main()
