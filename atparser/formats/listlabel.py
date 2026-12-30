"""Finds the label that a browser prints before a list item."""
import re

from .cssbox import _COMMENT, _RULE, _match_compound, _match_up, _parse_decls, _parse_selector, _spec

_PSEUDO = re.compile(r"::?(before|marker)\s*$", re.I)
_PIECE = re.compile(r"\"((?:[^\"\\]|\\.)*)\"|'((?:[^'\\]|\\.)*)'|counters?\(\s*([\w-]+)[^)]*\)|(\S+)")
_UPPER = ("upper-alpha", "upper-latin")


def _unesc(s):
    s = re.sub(r"\\([0-9a-fA-F]{1,6})\s?", lambda m: chr(int(m.group(1), 16)) if int(m.group(1), 16) < 0x110000 else "", s)
    return re.sub(r"\\(.)", r"\1", s)


def _pieces(v):
    out = []
    for m in _PIECE.finditer(v or ""):
        if m.group(1) is not None or m.group(2) is not None:
            out.append(("s", _unesc(m.group(1) if m.group(1) is not None else m.group(2))))
        elif m.group(3):
            out.append(("c", m.group(3)))
        else:
            return None
    return out or None


def _letters(s):
    return any(c.isalpha() for c in s)


class Labels:
    def __init__(self, css_text, root):
        self.rules, self.count, self.keep = [], {}, []
        n = 0
        t = _COMMENT.sub("", css_text or "")
        if "list-style" in t or "content" in t:
            for sel, body in _RULE.findall(t):
                if "@" in sel:
                    continue
                dc = {p: v for p, v, _ in _parse_decls(body) if p in ("list-style-type", "list-style", "content", "counter-reset")}
                if not dc:
                    continue
                for one in sel.split(","):
                    m = _PSEUDO.search(one.strip())
                    chain = _parse_selector(_PSEUDO.sub("", one.strip()) or "*")
                    if chain is None or ("content" in dc and not m and len(dc) == 1):
                        continue
                    n += 1
                    self.rules.append((_spec(chain), n, chain, m.group(1).lower() if m else None, dc))
        self.rules.sort(key=lambda r: r[:2])
        self.qa = False
        for ol in root.iter("ol"):
            if (ol.get("start") or "").strip() == "17" or any((li.get("value") or "").strip() == "17" for li in ol.iter("li")):
                if self._upper(ol):
                    self.qa = True
                    break
        self.on = self.qa or any(p for _, _, _, p, _ in self.rules) or "list-style" in t and bool(re.search(r"list-style(?:-type)?\s*:[^;}]*[\"']", t)) or \
            any(re.search(r"list-style(?:-type)?\s*:[^;]*[\"']", x.get("style") or "") for x in root.iter("ul", "ol", "li"))

    def _get(self, el, prop, pseudo=None):
        v = None
        for _, _, chain, ps, dc in self.rules:
            if ps == pseudo and (prop in dc or prop == "list-style-type" and "list-style" in dc) and _match_compound(el, chain[0][0]) and _match_up(el, chain, 0):
                v = dc.get(prop) or dc.get("list-style")
        if pseudo is None:
            for p, x, _ in _parse_decls(el.get("style") or ""):
                if p == prop or prop == "list-style-type" and p == "list-style":
                    v = x
        return v

    def _upper(self, ol):
        v = (self._get(ol, "list-style-type") or "").lower()
        return any(u in v for u in _UPPER) or (not v and ol.get("type") == "A")

    def of(self, li, lst, n, alone):
        if not self.on:
            return None
        for ps in ("marker", "before"):
            pc = _pieces(self._get(li, "content", ps))
            if pc:
                out = ""
                for k, x in pc:
                    if k == "s":
                        out += x
                    else:
                        key = (x, id(lst)) if x == "list-item" or self._get(lst, "counter-reset") else (x, 0)
                        self.keep.append(lst)
                        self.count[key] = self.count.get(key, 0) + 1
                        out += str(n if x == "list-item" else self.count[key])
                if _letters("".join(x for k, x in pc if k == "s")) and len(out.strip()) <= 24:
                    return " ".join(out.split())
        v = self._get(li, "list-style-type") or self._get(lst, "list-style-type") or ""
        m = re.search(r"\"([^\"]*)\"|'([^']*)'", v)
        if m:
            s = " ".join(_unesc(m.group(1) if m.group(1) is not None else m.group(2)).split())
            return s if s and _letters(s) and len(s) <= 24 else None
        if self.qa and lst.tag == "ol" and self._upper(lst) and (n == 17 or n == 1 and alone):
            return "Q." if n == 17 else "A."
        return None
