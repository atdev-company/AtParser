import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from atparser import compactmd  # noqa: E402

PYTHON = getattr(compactmd.covered, "python", compactmd.covered)


def table(*rows):
    return "<table>\n" + "\n".join("<tr>%s</tr>" % r for r in rows) + "\n</table>"


HEAD = "<th>Zone</th><th>Item</th><th>Charge</th>"
CASES = {
    "one group": (table(HEAD, '<td rowspan="3">North</td><td>a</td><td>1</td>', "<td>b</td><td>2</td>", "<td>c</td><td>3</td>"),
                  table(HEAD, '<td rowspan="3">North</td><td>a</td><td>1</td>', "<!-- North --><td>b</td><td>2</td>", "<!-- North --><td>c</td><td>3</td>")),
    "two spans, one wide": (table(HEAD, '<td rowspan="2" colspan="2">East<br>wing</td><td>1</td>', "<td>2</td>", '<td>x</td><td rowspan="2">y -- z</td><td>3</td>', "<td>w</td><td>4</td>"),
                            table(HEAD, '<td rowspan="2" colspan="2">East<br>wing</td><td>1</td>', "<!-- East wing --><td>2</td>", '<td>x</td><td rowspan="2">y -- z</td><td>3</td>', "<!-- y z --><td>w</td><td>4</td>")),
    "no span": (table(HEAD, "<td>a</td><td>b</td><td>c</td>"),) * 2,
    "cell written another way": (table(HEAD, '<td rowspan="2" class="x">N</td><td>a</td><td>1</td>', "<td>b</td><td>2</td>"),) * 2,
    "in a code fence": ("```\n" + table('<td rowspan="2">N</td><td>a</td>', "<td>b</td>") + "\n```",) * 2,
}


class CoveredRows(unittest.TestCase):
    def test_python_and_rust_write_the_same(self):
        for name, (given, want) in CASES.items():
            with self.subTest(name):
                self.assertEqual(PYTHON(given), want)
                self.assertEqual(compactmd.covered(given), want)
                self.assertEqual(compactmd.covered(want), want)


if __name__ == "__main__":
    unittest.main()
