"""Takes exact characters and positions from the printed PDF."""
from collections import defaultdict
from dataclasses import dataclass, field
import html
import os
import re
import subprocess

try:
    from rapidfuzz.fuzz import partial_ratio_alignment
except ImportError:
    partial_ratio_alignment = None

_LINE = re.compile(r'<line xMin="[\d.-]+" yMin="[\d.-]+" xMax="[\d.-]+" yMax="[\d.-]+">(.*?)</line>', re.S)
_WORD = re.compile(r"<word\b[^>]*>(.*?)</word>", re.S)
EDGE = .08


@dataclass
class Print:
    lines: dict = field(default_factory=dict)
    key: str = ""
    text: str = ""
    index: tuple = ()

    def find(self, key):
        at = self.key.find(key) if len(key) >= 4 else -1
        if at >= 0:
            return self.text[self.index[at]:self.index[at + len(key) - 1] + 1]
        if len(key) < 8 or partial_ratio_alignment is None:
            return None
        least = 65 if len(key) >= 30 else 80
        if len(key) > len(self.key):
            return None
        hit = partial_ratio_alignment(key, self.key, score_cutoff=least)
        if not hit or hit.dest_end <= hit.dest_start:
            return None
        return self.text[self.index[hit.dest_start]:self.index[hit.dest_end - 1] + 1]


def _shape(key):
    return re.sub(r"\d+", "0", key)


def drawn_from(text, norm):
    key, index = [], []
    for i, char in enumerate(text):
        for c in norm(char):
            key.append(c)
            index.append(i)
    return Print(key="".join(key), text=text, index=tuple(index))


def parse(xml, norm):
    texts = [html.unescape(" ".join(_WORD.findall(words))) for words in _LINE.findall(xml)]
    variants = defaultdict(set)
    for text in texts:
        variants[norm(text)].add(text)
    whole = drawn_from("\n".join(t for t in texts if norm(t)), norm)
    return Print({k: min(v) for k, v in variants.items() if k and len(v) == 1}, whole.key, whole.text, whole.index)


def read(path, norm):
    try:
        xml = subprocess.run(["pdftotext", "-bbox-layout", "-enc", "UTF-8", str(path), "-"], timeout=120,
                             check=True, capture_output=True, env=dict(os.environ, LC_ALL="C")).stdout
    except (OSError, subprocess.SubprocessError):
        return Print()
    return parse(xml.decode("utf-8", "replace"), norm)


def match(key, keys, ratio, least=.8):
    if key in keys:
        return key
    if len(key) < 5:
        return None
    near = [(ratio(key, k), k) for k in keys if .75 * len(key) <= len(k) <= 1.34 * len(key)]
    near = sorted((r for r in near if r[0] >= least), reverse=True)[:2]
    return near[0][1] if near and (len(near) == 1 or near[0][0] > near[1][0]) else None
