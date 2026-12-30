"""Corrects misread words of a picture from the text of the file."""
import collections
import html
import os
import re
import unicodedata

from . import core

_ON = os.environ.get("ATPARSER_RESPELL", "1") != "0"
LEAST = 2
_TEXT = re.compile(r"(<picture_text>)(.*?)(</picture_text>)", re.S)
_FIGURE = re.compile(r"<figure\b.*?</figure\s*>", re.S | re.I)
_WORD = re.compile(r"[^\W_]+(?:['’-][^\W_]+)*")
_HANGUL = re.compile(r"[가-힣]+")
_LATIN = re.compile(r"[^\W\d_]{4,}")
_BESIDE = re.compile(r"[ \t]+")


def _one_stroke(a, b):
    if len(a) != len(b) or len(a) < 2:
        return False
    if _HANGUL.fullmatch(a) and _HANGUL.fullmatch(b):
        off = [(x, y) for x, y in zip(a, b) if x != y]
        if len(off) != 1:
            return False
        x, y = (unicodedata.normalize("NFD", v) for v in off[0])
        x, y = (v.ljust(3) for v in (x, y))
        return sum(p != q for p, q in zip(x, y)) == 1
    if _LATIN.fullmatch(a) and _LATIN.fullmatch(b) and a.isascii() and b.isascii() and a[0].isupper() == b[0].isupper():
        return a.lower() != b.lower() and sum(x != y for x, y in zip(a, b)) == 1
    return False


class Words:
    def __init__(self, native):
        self.count = collections.Counter()
        self.after, self.before = collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter)
        for page in native:
            for line in core._TAG.sub("\n", html.unescape(_FIGURE.sub("\n", page))).splitlines():
                found = list(_WORD.finditer(line))
                self.count.update(m[0] for m in found)
                for a, b in zip(found, found[1:]):
                    if _BESIDE.fullmatch(line[a.end():b.start()]):
                        self.after[a[0]][b[0]] += 1
                        self.before[b[0]][a[0]] += 1

    def line(self, line):
        found, out, at = list(_WORD.finditer(line)), [], 0
        for k, m in enumerate(found):
            if m[0] in self.count:
                continue
            near = set()
            if k and _BESIDE.fullmatch(line[found[k - 1].end():m.start()]):
                near |= {w for w, n in self.after.get(found[k - 1][0], {}).items() if n >= LEAST}
            if k + 1 < len(found) and _BESIDE.fullmatch(line[m.end():found[k + 1].start()]):
                near |= {w for w, n in self.before.get(found[k + 1][0], {}).items() if n >= LEAST}
            near = [w for w in near if _one_stroke(m[0], w)]
            if len(near) == 1:
                out += [line[at:m.start()], near[0]]
                at = m.end()
        return "".join(out) + line[at:]


def pages(result, native):
    if not _ON or not any("<picture_text>" in page for page in result):
        return result
    words = Words(native)
    if not words.count:
        return result
    return [_TEXT.sub(lambda m: m[1] + "\n".join(map(words.line, m[2].split("\n"))) + m[3], page) for page in result]
