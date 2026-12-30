"""Keeps running headers and footers for the document metadata."""
import re
import threading

_TL = threading.local()
_LETTER = re.compile(r"[^\W\d_]")
_MINLET = 2


def reset():
    _TL.d = {"header": [], "footer": []}
    _TL.seen = {"header": set(), "footer": set()}


def _d():
    if not hasattr(_TL, "d"):
        reset()
    return _TL.d


def norm(s):
    return re.sub(r"\d+", "#", " ".join(s.split())).casefold()


def add(kind, text):
    if kind not in ("header", "footer") or not isinstance(text, str):
        return
    d = _d()
    for ln in re.split(r"[\r\n  ]+", text):
        ln = " ".join(ln.split())
        if not ln or len(_LETTER.findall(ln)) < _MINLET:
            continue
        k = norm(ln)
        if k in _TL.seen[kind]:
            continue
        _TL.seen[kind].add(k)
        d[kind].append(ln)


def from_blocks(blocks):
    for b in blocks or ():
        if isinstance(b, dict) and b.get("t") == "p" and b.get("role") in ("header", "footer"):
            add(b["role"], b.get("text") or "")


def from_kids(kids, n_pages=None):
    occ, order = {}, []
    maxp = 0
    for k in kids or ():
        if not isinstance(k, dict):
            continue
        pn = k.get("page number")
        if isinstance(pn, int):
            maxp = max(maxp, pn)
        if k.get("type") not in ("header", "footer"):
            continue
        for ln in re.split(r"[\r\n\u2028\u2029]+", k.get("content") or ""):
            ln = " ".join(ln.split())
            if not ln or len(_LETTER.findall(ln)) < _MINLET:
                continue
            key = (k["type"], norm(ln))
            if key not in occ:
                occ[key] = [ln, set()]
                order.append(key)
            occ[key][1].add(pn)
    n = n_pages or maxp or 1
    for key in order:
        txt, pgs = occ[key]
        if n <= 1 or (len(pgs) >= 2 and len(pgs) >= 0.6 * n):
            add(key[0], txt)


def result():
    d = _d()
    return (list(d["header"]) or None, list(d["footer"]) or None)
