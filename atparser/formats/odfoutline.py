"""Computes the automatic heading numbers of ODT files."""
import re

from .. import numfmt
from ..xmlutil import attr, ln

FORMATS = {"1": "DIGIT", "a": "LATIN_SMALL", "A": "LATIN_CAPITAL", "i": "ROMAN_SMALL", "I": "ROMAN_CAPITAL"}
_ENTRY = re.compile(r"\s*((?:\d{1,3}|[A-Za-z]|[ivxIVX]{1,5})(?:\.\d{1,3})*[.)]?)\t+\s*(\S.*)", re.S)


def norm(t):
    return re.sub(r"\W+", "", t or "").lower()


def _text(e):
    out = []

    def walk(x):
        out.append(x.text or "")
        for c in x:
            if isinstance(c.tag, str) and ln(c) != "note":
                if ln(c) in ("tab", "s"):
                    out.append("\t" if ln(c) == "tab" else " ")
                walk(c)
            out.append(c.tail or "")
    walk(e)
    return "".join(out)


def _digits(no):
    return [int(x) for x in re.findall(r"\d+", no or "")]


def entries(content):
    out = {}
    for body in content.iter("{*}index-body"):
        if ln(body.getparent()) != "table-of-content":
            continue
        for p in body.iter("{*}p"):
            t = _text(p)
            m = _ENTRY.match(t)
            no, t = (m.group(1), m.group(2)) if m else (None, t)
            t = norm(re.sub(r"\t[^\t]*$", "", t))
            if t:
                out.setdefault(t, []).append(no)
    return out


class OutlineNumbers:
    def __init__(self, content, styles_root):
        self.levels, self.styles, self.count = {}, {}, {}
        for root in (styles_root, content):
            for o in (root.iter("{*}outline-level-style", "{*}style") if root is not None else ()):
                if ln(o) == "outline-level-style":
                    if attr(o, "num-format"):
                        self.levels[int(attr(o, "level", "1") or 1)] = (attr(o, "num-format"), attr(o, "num-prefix", "") or "", attr(o, "num-suffix", "") or "",
                                                                        int(attr(o, "start-value", "1") or 1), int(attr(o, "display-levels", "1") or 1))
                elif attr(o, "family") == "paragraph":
                    self.styles[attr(o, "name")] = (attr(o, "parent-style-name"), attr(o, "list-style-name") is not None)
        self.toc = entries(content) if self.levels else {}
        found = [self.toc[t][0] for h in (content.iter("{*}h") if self.toc else ()) if self.level(h) and not self.own_list(h) for t in (norm(_text(h)),) if t in self.toc]
        numbers = [x for x in found if x]
        self.shown = len(numbers) >= max(3, 2 * (len(found) - len(numbers)))
        self.depth = max((len(_digits(x)) for x in numbers), default=0)

    def level(self, h):
        lv = int(attr(h, "outline-level", "1") or 1)
        return lv if lv in self.levels and not any(ln(a) == "list" for a in h.iterancestors() if isinstance(a.tag, str)) else 0

    def own_list(self, h):
        name, seen = attr(h, "style-name"), set()
        while name in self.styles and name not in seen:
            seen.add(name)
            if self.styles[name][1]:
                return True
            name = self.styles[name][0]
        return False

    def label(self, h, text):
        lv = self.level(h) if self.shown and text.strip() else 0
        if not lv:
            return ""
        own = self.toc.get(norm(text), [])
        n = next((n for n, no in enumerate(own) if len(_digits(no)) in (0, 1, lv)), None)
        if n is not None:
            no = own.pop(n) or ""
            parts = _digits(no)
            self.count.update({lv - len(parts) + 1 + i: x for i, x in enumerate(parts)})
        elif lv <= self.depth or any(ln(a) == "table-cell" for a in h.iterancestors() if isinstance(a.tag, str)):
            return ""
        else:
            own = self.own_list(h)
            for d in range(1, lv):
                self.count.setdefault(d, 1)
            fmt, pre, suf, start, shown = self.levels[lv]
            self.count[lv] = self.count.get(lv, start - 1) + 1
            no = "" if own else pre + ".".join(numfmt.fmt(self.count[d], FORMATS.get(self.levels[d][0], "DIGIT")) for d in range(max(1, lv - shown + 1), lv + 1) if d in self.levels) + suf
        self.count = {k: v for k, v in self.count.items() if k <= lv}
        return no
