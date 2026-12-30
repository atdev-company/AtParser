"""Computes the left edge of an element from its style boxes."""
import re
import unicodedata

PT = {"pt": 1.0, "px": 0.75, "in": 72.0, "cm": 72.0 / 2.54, "mm": 72.0 / 25.4, "q": 72.0 / 101.6, "pc": 12.0}
ROOT_FS = 12.0
ROOT_W = 450.0
KW = {"xx-small": 0.5625, "x-small": 0.625, "small": 0.8125, "medium": 1.0, "large": 1.125, "x-large": 1.5, "xx-large": 2.0,
      "xxx-large": 3.0, "smaller": 0.8333, "larger": 1.2}
UA_PAD = {"ul": 30.0, "ol": 30.0, "menu": 30.0, "dir": 30.0}
UA_MARGIN = {"blockquote": 30.0, "dd": 30.0}
FS_TAG = {"h1": 2.0, "h2": 1.5, "h3": 1.17, "h4": 1.0, "h5": 0.83, "h6": 0.67, "small": 0.8333, "big": 1.2, "sub": 0.8333, "sup": 0.8333}

_COMMENT = re.compile(r"/\*.*?\*/", re.S)
_RULE = re.compile(r"(?:^|(?<=[{}]))([^{}]+)\{([^{}]*)\}")
_LEN = re.compile(r"^\s*([+-]?(?:\d+\.?\d*|\.\d+))\s*([a-z%]*)\s*$", re.I)
_DECL = re.compile(r"\s*([-\w]+)\s*:\s*([^;]*?)\s*(?:;|$)")
_COMPOUND = re.compile(r"(?:(\*|[A-Za-z][\w-]*)|#([\w-]+)|\.([\w-]+)|\[\s*([\w:-]+)\s*(?:([~|^$*]?=)\s*(?:\"([^\"]*)\"|'([^']*)'|([^\]\s]*))\s*)?\])")

WS_EM = {"\u00a0": 0.28, "\u2002": 0.5, "\u2003": 1.0, "\u2004": 0.33, "\u2005": 0.25, "\u2006": 0.17, "\u2007": 0.56, "\u2008": 0.28,
         "\u2009": 0.2, "\u200a": 0.1, "\u3000": 1.0, "\u202f": 0.2, "\u1680": 0.3}

_PROPS = {"margin-left", "margin-inline-start", "margin", "margin-inline", "padding-left", "padding-inline-start", "padding",
          "padding-inline", "text-indent", "font-size", "font", "border", "border-left", "border-right", "border-top", "border-bottom"}


def _parse_decls(body):
    out = []
    for m in _DECL.finditer(body or ""):
        v = m.group(2)
        imp = "!important" in v.lower()
        if imp:
            v = re.sub(r"\s*!important", "", v, flags=re.I)
        out.append((m.group(1).lower(), v.strip(), imp))
    return out


def _parse_compound(s):
    pos, tag, ids, cls, attrs = 0, None, [], [], []
    if not s:
        return None
    while pos < len(s):
        m = _COMPOUND.match(s, pos)
        if not m:
            return None
        if m.group(1):
            tag = None if m.group(1) == "*" else m.group(1).lower()
        elif m.group(2):
            ids.append(m.group(2))
        elif m.group(3):
            cls.append(m.group(3))
        else:
            val = m.group(6) if m.group(6) is not None else m.group(7) if m.group(7) is not None else m.group(8)
            attrs.append((m.group(4).lower(), m.group(5), val))
        pos = m.end()
    return (tag, tuple(ids), tuple(cls), tuple(attrs))


def _parse_selector(sel):
    sel = re.sub(r"\s*>\s*", " > ", sel.strip())
    if "+" in sel or ("~" in sel and "~=" not in sel):
        return None
    parts, comb = [], " "
    for t in sel.split():
        if t == ">":
            comb = ">"
            continue
        c = _parse_compound(t)
        if c is None:
            return None
        parts.append((c, comb))
        comb = " "
    if not parts:
        return None
    return [(parts[i][0], parts[i][1] if i > 0 else None) for i in range(len(parts) - 1, -1, -1)]


def _match_compound(el, c):
    tag, ids, cls, attrs = c
    if not isinstance(el.tag, str) or (tag and el.tag.lower() != tag):
        return False
    if ids and el.get("id") not in ids:
        return False
    if cls:
        have = (el.get("class") or "").split()
        for k in cls:
            if k not in have:
                return False
    for name, op, val in attrs:
        v = el.get(name)
        if v is None:
            return False
        if op is None:
            continue
        if (op == "=" and v != val) or (op == "~=" and val not in v.split()) or (op == "^=" and not v.startswith(val)) or \
                (op == "$=" and not v.endswith(val)) or (op == "*=" and val not in v) or \
                (op == "|=" and not (v == val or v.startswith(val + "-"))):
            return False
    return True


def _match_up(el, chain, i):
    if i + 1 >= len(chain):
        return True
    nxt = chain[i + 1][0]
    p = el.getparent()
    if chain[i][1] == ">":
        return p is not None and _match_compound(p, nxt) and _match_up(p, chain, i + 1)
    while p is not None:
        if _match_compound(p, nxt) and _match_up(p, chain, i + 1):
            return True
        p = p.getparent()
    return False


def _spec(chain):
    a = b = c = 0
    for comp, _ in chain:
        a += len(comp[1])
        b += len(comp[2]) + len(comp[3])
        c += 1 if comp[0] else 0
    return (a, b, c)


def _expand(out, p, v):
    if p in ("margin-left", "margin-inline-start"):
        out["margin-left"] = v
    elif p in ("padding-left", "padding-inline-start"):
        out["padding-left"] = v
    elif p in ("margin", "padding"):
        parts = v.split()
        k = {1: 0, 2: 1, 3: 1, 4: 3}.get(len(parts))
        if k is not None:
            out[p + "-left"] = parts[k]
    elif p in ("margin-inline", "padding-inline"):
        parts = v.split()
        if parts:
            out[p.split("-")[0] + "-left"] = parts[0]
    elif p == "font":
        m = re.search(r"(?:^|\s)((?:\d*\.?\d+)(?:px|pt|em|rem|%)|xx-small|x-small|small|medium|large|x-large|xx-large)(?:/|\s|$)", v)
        if m:
            out["font-size"] = m.group(1)
    else:
        out[p] = v


_RULES = {}


class Cascade:
    def __init__(self, css_text=""):
        css_text = css_text or ""
        idx = _RULES.get(css_text)
        if idx is None:
            idx = _RULES[css_text] = self._index(css_text)
            if len(_RULES) > 64:
                _RULES.pop(next(iter(_RULES)))
        self.index_tag, self.index_cls, self.index_any = idx
        self._decl = {}
        self._box = {}
        self._keep = []

    @staticmethod
    def _index(css_text):
        index_tag, index_cls, index_any = {}, {}, []
        n = 0
        for sel, body in _RULE.findall(_COMMENT.sub("", css_text)):
            if "@" in sel:
                continue
            decls = [d for d in _parse_decls(body) if d[0] in _PROPS]
            if not decls:
                continue
            for one in sel.split(","):
                chain = _parse_selector(one)
                if chain is None:
                    continue
                n += 1
                r = (_spec(chain), n, chain, decls)
                comp = chain[0][0]
                if comp[2]:
                    index_cls.setdefault(comp[2][0], []).append(r)
                elif comp[0]:
                    index_tag.setdefault(comp[0], []).append(r)
                else:
                    index_any.append(r)
        return index_tag, index_cls, index_any

    def declared(self, el):
        k = id(el)
        r = self._decl.get(k)
        if r is not None:
            return r
        cand = list(self.index_any)
        if self.index_tag:
            cand += self.index_tag.get(el.tag.lower(), [])
        if self.index_cls:
            for c in (el.get("class") or "").split():
                cand += self.index_cls.get(c, [])
        seq, seen = [], set()
        for spec, order, chain, decls in cand:
            if order in seen:
                continue
            seen.add(order)
            if _match_compound(el, chain[0][0]) and _match_up(el, chain, 0):
                for p, v, imp in decls:
                    seq.append((imp, 0, spec, order, p, v))
        st = el.get("style")
        if st:
            for i, (p, v, imp) in enumerate(_parse_decls(st)):
                if p in _PROPS:
                    seq.append((imp, 1, (9, 9, 9), i, p, v))
        seq.sort(key=lambda x: x[:4])
        out = {}
        for x in seq:
            _expand(out, x[4], x[5])
        self._decl[k] = out
        self._keep.append(el)
        return out

    def font_size(self, el):
        k = ("fs", id(el))
        b = self._box.get(k)
        if b is not None:
            return b
        p = el.getparent()
        pf = self.font_size(p) if p is not None and isinstance(p.tag, str) else ROOT_FS
        v = self.declared(el).get("font-size")
        f = None
        if v:
            v = v.strip().lower()
            if v in KW:
                f = pf * KW[v] if v in ("smaller", "larger") else ROOT_FS * KW[v]
            else:
                m = _LEN.match(v)
                if m:
                    x, u = float(m.group(1)), m.group(2).lower()
                    f = x * pf if u == "em" else x * pf / 100.0 if u == "%" else x * ROOT_FS if u == "rem" else x * PT[u] if u in PT else None
        if f is None:
            f = pf * FS_TAG.get(el.tag.lower(), 1.0)
        self._box[k] = f
        self._keep.append(el)
        return f

    @staticmethod
    def _len(v, fs, width):
        if not v:
            return None
        m = _LEN.match(v.strip().lower())
        if not m:
            return None
        x, u = float(m.group(1)), m.group(2)
        if not u:
            return 0.0 if x == 0 else None
        if u in PT:
            return x * PT[u]
        if u == "em":
            return x * fs
        if u == "rem":
            return x * ROOT_FS
        if u in ("ex", "ch"):
            return x * fs * 0.5
        if u == "%":
            return x * width / 100.0
        return None

    def content(self, el):
        k = ("ct", id(el))
        r = self._box.get(k)
        if r is not None:
            return r
        p = el.getparent()
        if p is None or not isinstance(p.tag, str):
            r = (0.0, ROOT_W, 0.0)
            self._box[k] = r
            self._keep.append(el)
            return r
        pl, pw, pti = self.content(p)
        d = self.declared(el)
        fs = self.font_size(el)
        tag = el.tag.lower()
        ml = self._len(d.get("margin-left"), fs, pw)
        pd = self._len(d.get("padding-left"), fs, pw)
        if ml is None:
            ml = 0.0 if "margin-left" in d else UA_MARGIN.get(tag, 0.0)
        if pd is None:
            pd = 0.0 if "padding-left" in d else UA_PAD.get(tag, 0.0)
        ti = pti
        x = self._len(d.get("text-indent"), fs, pw)
        if x is not None:
            ti = x
        r = (pl + ml + pd, max(pw - ml - pd, 20.0), ti)
        self._box[k] = r
        self._keep.append(el)
        return r

    def left_of(self, el, lead=True):
        cl, w, ti = self.content(el)
        return cl + ti + (lead_width(el, self.font_size(el)) if lead else 0.0)

    def hanging(self, el):
        cl, w, ti = self.content(el)
        return ti < -0.5 and cl + ti > -0.5 and cl > 0.5


def lead_width(el, fs):
    w, n = 0.0, 0
    for t in el.itertext():
        for ch in t:
            n += 1
            if ch in WS_EM:
                w += WS_EM[ch] * fs
            elif ch not in " \t\r\n":
                return w
        if n > 80:
            break
    return w


def rank_levels(items, tol=1.0):
    xs = sorted({round(x, 3) for x, _ in items})
    cl, cur, last = {}, -1, None
    for x in xs:
        if last is None or x - last > tol:
            cur += 1
        cl[x] = cur
        last = x
    keys = sorted({(cl[round(x, 3)], n) for x, n in items})
    idx = {k: i for i, k in enumerate(keys)}
    return [idx[(cl[round(x, 3)], n)] for x, n in items]


def is_symbol(ch):
    if not ch or ch.isalnum() or ch in "\"'`\u00b4\u00bf\u00a1.,;:!?/\\&@#%^_|~\u201c\u201d\u2018\u2019\u201e\u201a":
        return False
    return unicodedata.category(ch) in ("So", "Sm", "Sk", "Pd", "Po", "Pc", "Pf", "Pi")


def has_rule(decl):
    for k in ("border", "border-left", "border-right", "border-top", "border-bottom"):
        v = (decl.get(k) or "").strip().lower()
        if v and not re.search(r"\b(none|hidden)\b", v) and not re.fullmatch(r"0(?:\.0+)?(?:px|pt|em)?", v.split()[0]):
            return True
    return False
