"""Heading levels of undeclared documents."""
import os
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
sys.path.insert(0, str(Path(__file__).resolve().parent))

import atparser  # noqa: E402
from atparser import lookrank as L  # noqa: E402
from test_word_rules7 import TEXT, Base, para  # noqa: E402


def lv(*rows, **title):
    heads = []
    for r in rows:
        t, size, look = (r.split("|") + ["12", "b"][len(r.split("|")) - 1:])[:3]
        heads.append({"text": t, "style": {"size": float(size), "bold": "b" in look, "italic": "i" in look}})
    heads[0].update(title)
    return L.levels(heads, 11.0)


class Families(unittest.TestCase):
    def test_family(self):
        f = L.family
        for t, want in (("1 Scope", ("dec", 0)), ("1. Scope", ("dec", 0)), ("1.0 Scope", ("dec", 0)), ("1.1 Scope", ("dec", 1)), ("3.2.1 Scope", ("dec", 2)), ("[2.11 Each party", ("dec", 1)), ("(2) Calls", ("par", 0)),
                        ("B. Scope", ("alpha", 0)), ("IV. Terms", ("rom", 0)), ("Part 2 Rooms", ("w", "part")), ("Section A", ("w", "section")), ("Annex A - Forms", ("annex", 0)), ("SCHEDULE 5", ("annex", 0)),
                        ("\ubd99\uc784 1 \uc77c\uc815", ("annex", 0)), ("\u25a1 \uac1c\uc694", ("g", "\u25a1")), ("\uac00. \uac1c\uc694", ("ko", 0))):
            self.assertEqual(f(t), want, t)
        for t in ("Scope", "2024 results", "2022\ub144 \uacc4\ud68d", "3rd meeting", "10% rule", "Annexes and forms", "Parties to the contract", "\ubd99\uc784\uc790\ub8cc \uc548\ub0b4"):
            self.assertIsNone(f(t), t)


class Levels(unittest.TestCase):
    def test_equal_looks_have_one_level(self):
        self.assertEqual(lv("Guide|20", "Rooms|14", "Keys|12", "Doors|14", "Locks|12", "Lights|14"), [1, 2, 3, 2, 3, 2])
        self.assertEqual(lv("Rooms|14", "Keys|12|", "Doors|14", "Locks|12", "Bolts|12|"), [1, 2, 1, 2, 3])

    def test_title(self):
        self.assertEqual(lv("Guide|20", "Rooms|14", "Doors|14"), [1, 2, 2])
        self.assertEqual(lv("Rooms|14", "Doors|14", "Keys|12"), [1, 1, 2])
        self.assertEqual(lv("Rooms|14", "Doors|14", is_title=True), [1, 2])
        self.assertEqual(lv("Report|16", "Guide|26", "Rooms|14", "Doors|14"), [1, 1, 2, 2])

    def test_numbers(self):
        self.assertEqual(lv("1. Rooms", "1.1 Keys", "1.2 Doors", "2. Lights", "2.1 Lamps", "2.1.1 Bulbs"), [1, 2, 2, 1, 2, 3])
        self.assertEqual(lv("Summary", "1 Rooms", "1.1 Keys", "2 Lights", "Literature"), [1, 1, 2, 1, 1])
        self.assertEqual(lv("1.0 Rooms|14", "1.1 Keys|12", "2.0 Lights|14", "2.1 Lamps|12"), [1, 2, 1, 2])
        self.assertEqual(lv("3. Aims", "(1) General", "(2) Special", "4. Powers", "(1) Loans"), [1, 2, 2, 1, 2])
        self.assertEqual(lv("Part 1 Rooms", "1. Keys", "2. Doors", "Part 2 Lights", "3. Lamps"), [1, 2, 2, 1, 2])

    def test_annex(self):
        self.assertEqual(lv("Guide|20", "Rooms|14", "Keys|12", "Annex A Forms|14", "Rooms|14", "Keys|12", "Annex B Plans|14"), [1, 2, 3, 2, 3, 4, 2])
        self.assertEqual(lv("1. Rooms", "2. Doors", "Annex A Forms", "3. Lights", "4. Lamps"), [1, 1, 1, 1, 1])
        self.assertEqual(lv("1. Rooms", "2. Doors", "Annex A Forms", "1. Name", "2. Date", "Annex B Plans"), [1, 1, 1, 2, 2, 1])
        self.assertEqual(lv("Section 5 Rooms|12", "Section 6 Annexes|12", "Annex A Forms|11"), [1, 1, 2])

    def test_never_deeper_than_six(self):
        self.assertEqual(max(lv(*("T%d|%d" % (n, 40 - 3 * n) for n in range(9)))), 6)


class Files(Base):
    def test_odt(self):
        p = lambda t, s: para(t, s, True) + para(TEXT)  # noqa: E731
        body = p("Duties in the evening", 14) + p("1. Keys", 14) + p("1.1 Doors", 14) + p("2. Lights", 14) + p("Reports", 14)
        g = "MicrosoftOffice/15.0 MicrosoftWord"
        self.assertEqual([x for x in self.md(body, g).split("\n") if x.startswith("#")], ["# Duties in the evening", "# 1. Keys", "## 1.1 Doors", "# 2. Lights", "# Reports"])
        self.assertNotEqual(self.md(body, g), self.md(body, g, off="-looklevels"))

    def test_declared_levels_stay(self):
        p = lambda t, s, h: para(t, s, True, h=h) + para(TEXT)  # noqa: E731
        body = p("Rooms", 14, 1) + p("Doors", 14, 2) + p("Lights", 14, 1) + p("Lamps", 14, 3)
        self.assertEqual([x.split(" ")[0] for x in self.md(body, "LibreOffice/7.0").split("\n") if x.startswith("#")], ["#", "##", "#", "###"])

    def test_title_over_declared_sections(self):
        body = para("Guide for new wardens", 24, False) + para(TEXT) + "".join(para(t, 14, True, h=1) + para(TEXT) for t in ("Rooms", "Doors", "Lights"))
        self.assertIn("\n## Rooms", self.md(body, "LibreOffice/7.0"))
        self.assertIn("\n# Rooms", self.md(body, "LibreOffice/7.0", off="-decltitover,-decltop"))
        body = para("Guide for new wardens", 24, False, h=1) + para(TEXT) + "".join(para(t, 14, True, h=1) + para(TEXT) for t in ("Rooms", "Doors"))
        self.assertIn("\n## Rooms", self.md(body, "LibreOffice/7.0"))
        self.assertIn("\n# Rooms", self.md(body, "LibreOffice/7.0", off="-decltop"))

    def test_defaults(self):
        from atparser import structure as S
        self.assertEqual([S.HCONV[k] for k in ("looklevels", "looklevrtf", "looklevword", "decltitover", "dashitem")], [True, True, False, True, False])
        f = os.path.join(self.d.name, "a.rtf")
        t = lambda x, n=28: "{\\b\\fs%d %s\\par}\\pard\\plain\\fs22 %s\\par " % (n, x, TEXT)  # noqa: E731
        got = []
        for heads in (("Duties in the evening", "Keys", "Lights"), ("Duties in the evening", ("Doors", 24), "Keys", ("Locks", 24), "Lights")):
            with open(f, "w") as fh:
                fh.write("{\\rtf1\\ansi " + "".join(t(*(x if isinstance(x, tuple) else (x,))) for x in heads) + "}")
            for h in ("", "-looklevrtf"):
                os.environ["ATPARSER_HCONV"] = h
                got.append([x.split(" ")[0] for x in atparser.to_markdown(f).split("\n") if x.startswith("#")])
        self.assertEqual(got[0], got[1])
        self.assertEqual(got[2], ["#", "##", "#", "##", "#"])
        self.assertNotEqual(got[2], got[3])


if __name__ == "__main__":
    unittest.main()
