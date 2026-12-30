"""Builds the heading tree of an e-book from what its package declares."""
import re
import unicodedata

from .trace import fire

FRONT = 2000
_LINE = 80
_SECTIONS = ("section", "article", "aside")
_TAIL = re.compile(r"\s*[:\uff1a;|(\[\uff08\uff3b\u3014\u3008\u300a<]\s*|\s+[\-\u2013\u2014\u2015/\u00b7~\u301c]+\s+|\s*[\u2014\u2015]\s*")
_NUMBER = re.compile(r"^\s*(?:\d{1,3}(?:\.\d{1,3})*[.)]?|[IVXLC]{1,6}[.)])\s+(?=\S)")
_MARK = re.compile(r"\[\^\w+\]")


def _key(t):
    return "".join(c for c in unicodedata.normalize("NFKC", _MARK.sub("", t or "")).casefold() if c.isalnum())


def _wide(k):
    return any(c > "\u2e7f" for c in k)


def says(line, titles):
    a, best = _key(line), 0
    for t in titles if a else ():
        b = _key(t)
        if a == b or b and (a == _key(_TAIL.split(t)[0]) or b == _key(_TAIL.split(line)[0])):
            return 2
        short, long = sorted((a, b), key=len)
        if len(short) >= (4 if _wide(short) else 8) and 2 * len(short) >= len(long) and (long.startswith(short) or long.endswith(short)):
            best = 1
    return best


def _head(b):
    return b.get("role") == "heading" and b.get("level")


def _level(b, lv, rule):
    lv = max(1, min(6, lv))
    if lv != b["level"]:
        fire(rule, (b.get("text") or "")[:60], before=b["level"], after=lv)
        b["level"] = lv


def locate(entries, heads, root):
    left, taken = [], set()
    for k, e in entries:
        q = _key(e.label)
        b = next((b for _, b in heads if id(b) not in taken and q and _key(b.get("text")) == q), None)
        if b is None:
            left.append((k, e))
        else:
            taken.add(id(b))
            b["_toc"] = k
    if not left or len(taken) == len(heads):
        return
    place, ids = {}, {}
    for n, x in enumerate(root.iter()):
        place[x] = n
        if isinstance(x.tag, str):
            for key in (x.get("id"), x.get("name") if x.tag == "a" else None):
                if key:
                    ids.setdefault(key, x)
    for k, e in left:
        at = ids.get(e.anchor) if e.anchor else root
        if at is None:
            continue
        b = next((b for h, b in heads if place.get(h, -1) >= place[at] or at in h.iter()), None)
        q, t = _key(e.label), _key(b.get("text")) if b is not None else ""
        if t and id(b) not in taken and (t in q or q in t):
            taken.add(id(b))
            b["_toc"] = k


def sections(heads, base):
    of = {}
    for h, n, rank in heads:
        around, mark = list(h.iterancestors(*_SECTIONS)), {"_no": base + n}
        if around:
            by = next((k for r, k in reversed(of.get(around[0], ())) if r <= rank), None)
            up = next((of[s] for s in around[1:] if s in of), None)
            if by is not None:
                mark["_by"] = by
            elif up:
                r, mark["_in"] = min(reversed(up), key=lambda x: x[0])
                mark["_sub"] = r == rank == 1
            of.setdefault(around[0], []).append((rank, base + n))
        yield n, mark


def lines(blocks):
    for b in blocks:
        if b.get("t") == "p":
            yield b
        for kids in [b.get("kids")] + [c.get("kids") for row in b.get("rows") or () for c in row if isinstance(c, dict)]:
            yield from lines(kids or ())


def pointers(blocks, own, entries, place):
    for b in lines(blocks):
        links = [k for k in b.get("links") or () if k and k[0] and k[1]]
        q = _key(b.get("text")) if links else ""
        if not q or sum(len(_key(k[0])) for k in links) < 0.8 * len(q):
            continue
        if b.get("outline"):
            if all(place(url)[0] for _, url in links):
                b["links"] = None
            continue
        if b.get("list") and all(place(url)[0] for _, url in links):
            b["_tocl"] = True
        for _, url in links:
            name, anchor = place(url)
            if any(t and (t in q or q in t) for t in (_key(e.label) for _, e in entries.get(name, ()) if name != own or e.anchor == anchor)):
                b["_tocl"] = True
                break


def nest(heads, toc):
    up, open_ = {}, []
    for k, (_, depth) in enumerate(toc):
        while open_ and toc[open_[-1]][1] >= depth:
            open_.pop()
        up[k] = open_[-1] if open_ else None
        open_.append(k)
    of, by = {}, {}
    was, trail = {}, []

    def below(k, p):
        while k is not None and k != p:
            k = up.get(k)
        return k is not None
    for b in heads:
        lv = was[id(b)] = b["level"]
        k = b.get("_toc")
        around, step = by.get(b.get("_in")), by.get(b.get("_by"), (None, None))[1]
        if step is None:
            step = around[1] if around else next((d for l, d, page in reversed(trail) if l <= lv and (page is None or page == b.get("page") and "_no" not in b)), 0)
        if k is not None:
            p = up.get(k)
            while p is not None and p not in of:
                p = up[p]
            step = max(of[p]["level"] + 1 - lv, of[p]["level"] - was[id(of[p])]) if p is not None and was[id(of[p])] <= lv else 0
            of.setdefault(k, b)
        if around and b.get("_sub") and lv + step <= around[0]["level"] and (k is None or around[0].get("_toc") is None or below(k, around[0]["_toc"])):
            step = around[0]["level"] + 1 - lv
        trail.append((lv, step, b.get("page") if around else None))
        if "_no" in b:
            by[b["_no"]] = b, step
        _level(b, lv + step, "s-booknest")


def title(paras, book):
    names, before = list(book.get("titles") or ()), 0
    top, sure, line = None, -1, None
    for b in paras:
        text = b.get("text") or ""
        if not _head(b):
            if line is None and len(text) <= 3 * _LINE and b.get("role", "paragraph") == "paragraph" and not (b.get("list") or b.get("in_cell") or b.get("_tocl")) and says(text, names) == 2:
                line = b
            before += len(text) if len(text) > _LINE else 0
            if before > FRONT:
                break
            continue
        good = says(text, names) or (0 if b.get("page") in book.get("titlepages", ()) else -1)
        if good > sure:
            top, sure = b, good
            if sure == 2:
                break
    if line is not None and sure < 1:
        top = line
        fire("s-booktitle", (top["text"] or "")[:60], before=0, after=1)
        top["role"], top["level"] = "heading", 1
    if top is None:
        return
    names.append(top.get("text") or "")
    rest = [b for b in paras[next(i for i, b in enumerate(paras) if b is top) + 1:] if _head(b)]
    while rest and says(_NUMBER.sub("", rest[0].get("text") or ""), names) and rest[0]["level"] <= max(1, top["level"]):
        b = rest.pop(0)
        if b.get("page") in book.get("contents", ()) and b.get("page") != top.get("page"):
            fire("s-booktitle2", b["text"][:60])
            b["role"], b["text"] = "paragraph", ""
            b.pop("level")
    _level(top, 1, "s-booktitle")
    first = next((n for n, b in enumerate(rest) if b["level"] <= 1), None)
    for b in rest[first:] if first is not None else ():
        _level(b, b["level"] + 1, "s-booktitle")


def run(paras, book, on):
    if on("booknest"):
        nest([b for b in paras if _head(b)], book.get("toc") or ())
    if on("booktitle"):
        title(paras, book)
