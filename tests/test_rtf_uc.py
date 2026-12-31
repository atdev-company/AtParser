"""\\ucN: how many fallback characters follow \\u, scoped by group, in every part of an RTF file that is read."""
import json
import os
import subprocess
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, ROOT)


def u(text, n=2):
    """text as \\u codes, each followed by n fallback bytes."""
    return "".join(c if ord(c) < 128 else "\\u%d%s" % (ord(c) - 65536 if ord(c) > 32767 else ord(c), "\\'3f" * n) for c in text)


PNG = ("89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000d49444154789c6360000002000154a24f5d"
       "0000000049454e44ae426082")


def pict(alt):
    return "{\\pict{\\*\\picprop{\\sp{\\sn wzDescription}{\\sv " + alt + "}}}\\pngblip\\picwgoal300\\pichgoal300 " + PNG + "}"


RTF = ("{\\rtf1\\ansi\\ansicpg949\\uc2\\deff0{\\fonttbl{\\f0\\fcharset129 Batang;}}\n"
       "{\\info{\\title " + u("제목정보") + "}{\\author {\\uc1 " + u("작성", 1) + "}" + u("자") + "}{\\subject \\uc0 " + u("주제어", 0) + "}}\n"
       "{\\*\\userprops{\\propname " + u("속성명") + "}\\proptype30{\\staticval " + u("속성값") + "}}\n"
       "{\\*\\listtable{\\list\\listtemplateid1{\\listlevel\\levelnfc0\\levelstartat1{\\leveltext\\'03" + u("제") + "\\'00" + u("장")
       + ";}{\\levelnumbers\\'02;}}\\listid1}}{\\*\\listoverridetable{\\listoverride\\listid1\\listoverridecount0\\ls1}}\n"
       "\\pard " + u("본문 문장입니다.") + "\\par\n"
       "\\pard {\\uc1 " + u("안쪽 묶음", 1) + "} " + u("바깥 묶음") + "\\par\n"
       "\\pard\\ls1\\ilvl0 " + u("목록 항목") + "\\par\n"
       "\\pard " + pict(u("그림 설명")) + "\\par\n"
       "\\pard " + pict(u("둘째 설명")) + "\\par\n"
       "\\pard " + pict("\\uc1 " + u("셋째 설명", 1)) + "\\par\n"
       "\\pard {\\mmath{\\*\\moMath{\\mr " + u("넓이") + "=a}}}\\par}")


class UnicodeFallbackCount(unittest.TestCase):
    def check(self, env):
        with tempfile.TemporaryDirectory() as t:
            with open(os.path.join(t, "a.rtf"), "w", encoding="ascii") as f:
                f.write(RTF)
            subprocess.run([sys.executable, "-B", "-c", "import sys; sys.path.insert(0, sys.argv[1]); from atparser.convert import convert; convert(sys.argv[2], sys.argv[3], log=None)",
                            ROOT, os.path.join(t, "a.rtf"), t], check=True, env=dict(os.environ, **env), timeout=90)
            with open(os.path.join(t, "a.md"), encoding="utf-8") as f:
                md = f.read()
            with open(os.path.join(t, "a.json"), encoding="utf-8") as f:
                meta = json.load(f)["metadata"]
        for want in ("본문 문장입니다.", "안쪽 묶음 바깥 묶음", "제1장", "목록 항목", ">그림 설명<", ">둘째 설명<", ">셋째 설명<", "넓이=a"):
            self.assertIn(want, md)
        self.assertEqual(meta.get("title"), "제목정보")
        self.assertEqual(meta.get("authors"), ["작성자"])
        self.assertEqual(meta.get("subject"), "주제어")
        self.assertEqual(meta.get("custom"), {"속성명": "속성값"})

    def test_default_path(self):
        self.check({})

    def test_python_path(self):
        self.check({"ATPARSER_RS_OFF": "e2e"})


if __name__ == "__main__":
    unittest.main()
