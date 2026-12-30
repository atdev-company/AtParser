"""Avoids adding a formula that the text already holds."""
import os
import re

ON = os.environ.get("ATPARSER_FORMULA_ONCE", "1") == "1"
_DISPLAY = re.compile(r"\$\$(.+?)\$\$|\\\[(.+?)\\\]", re.S)
_INLINE = re.compile(r"(?<![\\$])\$(?!\$)([^$\n]+?)(?<!\\)\$(?!\$)")
_SAME = {"dfrac": "frac", "tfrac": "frac", "le": "leq", "ge": "geq", "ne": "neq", "to": "rightarrow", "ldots": "dots", "cdots": "dots", "varepsilon": "epsilon", "varphi": "phi", "ast": "*", "lvert": "|", "rvert": "|",
         "vert": "|", "mid": "|", "lbrace": "{", "rbrace": "}", "cdotp": "cdot"}
_SILENT = frozenset("left right middle big Big bigg Bigg bigl bigr Bigl Bigr biggl biggr Biggl Biggr displaystyle textstyle scriptstyle limits nolimits quad qquad mathrm mathbf mathit mathsf mathtt mathcal mathbb "
                    "mathnormal operatorname text textrm textbf textit textsf texttt mbox hbox boldsymbol bm rm bf it frac begin end hfill hspace thinspace enspace".split())
_PART = re.compile(r"\\([A-Za-z]+)\*?|\\(.)|(\S)", re.S)
_ENV = re.compile(r"\\(?:begin|end)\s*\{[A-Za-z]+\*?\}(?:\[[^\]]*\])?")
_NUMBER = re.compile(r"\\(?:tag|label)\*?\s*\{(?:[^{}]|\{[^{}]*\})*\}|\\(?:notag|nonumber)\b")
SHORT = 4


def key(tex):
    out = []
    tex = _NUMBER.sub(" ", _ENV.sub(" ", tex))
    drop = "{}_^&~/()" if "/" in tex or "frac" in tex else "{}_^&~/"
    for name, sign, char in _PART.findall(tex):
        if name:
            name = _SAME.get(name, name)
            if name not in _SILENT:
                out.append(name)
        elif sign:
            if sign in "{}%#$&_|":
                out.append(sign)
        elif char not in drop:
            out.append({"\u2212": "-", "\u00d7": "times", "\u00b7": "cdot", "\u22c5": "cdot", "\u2264": "leq", "\u2265": "geq", "\u2260": "neq", "\u2026": "dots", "\u2192": "rightarrow", "\u00b1": "pm"}.get(char, char))
    return "".join(out)


def _keys(page):
    found = [key(a or b) for a, b in _DISPLAY.findall(page)]
    return found + [key(x) for x in _INLINE.findall(_DISPLAY.sub(" ", page))]


def once(result, before):
    if not ON or len(result) != len(before):
        return result
    from .core import blocks
    out = []
    for page, own in zip(result, before):
        if page != own and ("$$" in page or "\\[" in page):
            have = _keys(page)
            keep = []
            for b in blocks(page):
                m = _DISPLAY.fullmatch(b.strip())
                k = key(m[1] or m[2]) if m else ""
                if len(k) >= SHORT and have.count(k) > 1 and b.strip() not in own:
                    have.remove(k)
                    continue
                keep.append(b)
            if len(have) < len(_keys(page)):
                page = "\n\n".join(keep)
        out.append(page)
    return out
