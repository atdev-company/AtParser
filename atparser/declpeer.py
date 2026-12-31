"""Finds titles that a file shows but does not declare."""
import re
from collections import Counter

from .titlekin import count_label, counted
from .headtree import LIMIT
from .trace import fire

_CJK = re.compile("[\u3040-\u30ff\u3400-\u9fff\uac00-\ud7a3]")
_MARK = re.compile(r"^\W*(?:\d{1,3}(?:\.\d{1,3})*[.)]?|[A-Za-z][.)]|\(?[ivxIVX]{1,5}[.)])\s+")
_NUM = re.compile(r"(\d{1,3}(?:\.\d{1,3})*)[.)]?\s")
_WRAPPED = re.compile(r"\W*[(\[\u201c\"].*[)\]\u201d\"]\W*")
_CONTACT = re.compile(r"\S@\S|https?://|\bwww\.")
_DATE = re.compile(r"(?i)\W*(?:\d{1,2}(?:st|nd|rd|th)?\s+)?[^\W\d_]{3,9}\.?,?\s+(?:19|20)\d\d\W*")
_SENT = re.compile("[.\u3002]\\s*$|(?:\ub2e4|\ub2c8\ub2e4)\\s*[.\u3002]?\\s*$")
_FIELD = re.compile(r"[^\d:\uff1a]{2,40}[:\uff1a]\s*\S.*")
_PAGE_END = re.compile(r"(\D.*?)[\s.]+(\d{1,3})")


def look(b, body):
    s = b.get("style") or {}
    return round((s.get("size") or body) * 2) / 2.0, bool(s.get("bold")), bool(s.get("italic")), bool(s.get("underline"))


def align(b):
    return {"CENTER": "C", "RIGHT": "R", "END": "R"}.get((b.get("pinfo") or {}).get("align") or "", "L")


def stronger(a, b):
    if abs(a[0] - b[0]) >= 0.6:
        return a[0] > b[0]
    if a[1] != b[1]:
        return a[1]
    if a[2] != b[2]:
        return b[2]
    return None


def titleform(t):
    t = (t or "").strip()
    core = _MARK.sub("", t)
    n = len(re.findall(r"[^\W\d_]", core))
    if n < (2 if _CJK.search(core) else 3) or not re.search(r"[^\W\d_]{2}", core) or 2 * n < len(re.sub(r"\s", "", core)) or "=" in t or "\t" in t or _CONTACT.search(t) or _DATE.fullmatch(t):
        return False
    return not (core[:1].islower() or t[-1] in ",;:\uff1a" or _WRAPPED.fullmatch(t))


def _norm(t):
    return re.sub(r"\W+", "", _MARK.sub("", (t or "").strip())).lower()


def _number(t):
    m = _NUM.match((t or "").strip())
    return tuple(int(x) for x in m.group(1).split(".")) if m else None


def _numbered_groups(declared, seq, want):
    from .structure import _is_heading_text
    groups, own = {}, {id(b) for b in declared}
    for b in seq:
        no = _number(b.get("text")) if b["t"] == "p" else None
        lv = b.get("outline") or b.get("_authlv") or b.get("_hbody")
        if no and lv and want(b):
            t = " ".join(b["text"].split())
            groups.setdefault((lv, len(no)), []).append((b, no, id(b) in own and titleform(t) and _is_heading_text(t, 120)))
    return groups.values()


def clauses(declared, seq):
    return {id(b) for ms in _numbered_groups(declared, seq, lambda b: True) if len(ms) >= 3 and 2 * sum(ok for _, _, ok in ms) < len(ms) for b, _, _ in ms}


def numbered_titles(declared, seq, cued):
    at = {id(b): n for n, b in enumerate(seq)}
    out = set()
    for ms in _numbered_groups(declared, seq, lambda b: not cued(b)):
        if len(ms) < 3 or sum(ok for _, _, ok in ms) < 0.8 * len(ms):
            continue
        for b, no, ok in ms:
            nx = next((x for x in seq[at[id(b)] + 1:] if not _blank(x)), None) if ok and id(b) in at else None
            if nx is not None and not (nx["t"] == "p" and _number(nx.get("text")) == no[:-1] + (no[-1] + 1,)):
                out.add(id(b))
    return out


def listed_titles(seq, declared, cued, body):
    face = lambda b: ((b.get("pinfo") or {}).get("style_name"), look(b, body)[:2])  # noqa: E731
    have, more = Counter(face(b) for b in declared), {}
    for b in seq:
        if b["t"] == "p" and (b.get("list") or {}).get("ordered") and b.get("_authlv") and not b.get("outline") and not b.get("in_cell") and cued(b):
            t = (b.get("text") or "").strip()
            if face(b)[0] and "\n" not in t:
                more.setdefault(face(b), []).append((b, len(t) <= (400 if look(b, body)[0] >= 1.1 * body else 120)))
    return [b for k, bs in more.items() if have[k] >= max(2, len(bs)) for b, short in bs if short]


_INNER = re.compile(r"[.!?;]\s+\S*[^\W\d_]|[.\u2026]{3}|_{3}")


def standing_titles(declared, seq, cued):
    from .structure import _is_heading_text
    dec, at = {id(b) for b in declared}, {id(b): n for n, b in enumerate(seq)}
    out = set()
    for b in reversed(declared):
        t = " ".join((b.get("text") or "").split())
        core = _MARK.sub("", t)
        if cued(b) or id(b) not in at or b.get("list") or b.get("in_cell") or not t[:1].isalnum() or not (core[:1].isupper() or _CJK.match(core) or core[:1] in "\u2018\u201c\"'") \
                or not titleform(t) or not _is_heading_text(t, 120) or _INNER.search(core) or _FIELD.fullmatch(t) or core[:1] in "[(":
            continue
        n = at[id(b)]
        nx = next((x for x in seq[n + 1:] if not _blank(x)), None)
        pv = next((x for x in reversed(seq[:n]) if not _blank(x)), None)
        if nx is None or nx["t"] != "p" or pv is not None and id(pv) in dec and not cued(pv) and pv.get("outline") == b.get("outline"):
            continue
        title = id(nx) in dec and (cued(nx) or id(nx) in out)
        if (id(nx) not in dec or (nx.get("outline") or 0) > (b.get("outline") or 0)) and (title or not nx.get("list") and len((nx.get("text") or "").strip()) > max(60, len(t))):
            out.add(id(b))
    return out


def _blank(b):
    return b["t"] == "p" and not (b.get("text") or "").strip()


def sort(cands, seq, body, title=None, heavy=False, drawn=(), ends=()):
    from .structure import CAPTION_RE, _TCL_HEAD
    order = {id(b) for b in seq}
    free = [c for c in cands if not c.get("_authlv") and not c.get("is_title") and c is not title and id(c) in order]
    if not free or not any(c.get("_authlv") for c in cands):
        return set(), {}
    full = [b for b in seq if not _blank(b) and b.get("role", "paragraph") == "paragraph" and not b.get("_tocl")]
    at = {id(b): i for i, b in enumerate(full)}
    names = Counter(_norm(c.get("text")) for c in cands)
    first = next((b for b in full if b["t"] == "p"), None)
    ids = {id(c) for c in cands}
    front = next((i for i, b in enumerate(full) if b["t"] != "p" and b["t"] != "figure" or b.get("_authlv") and id(b) in ids or len(b.get("text") or "") >= 150), 0)
    biggest = max((look(c, body)[0] for c in cands), default=0)

    def line(b):
        return b["t"] == "p" and not b.get("_authlv") and not b.get("list") and len(b.get("text") or "") <= 100 and titleform(b.get("text")) and not _SENT.search(b["text"])

    def like(a, c):
        return line(a) and look(a, body) == look(c, body) and align(a) == align(c) and a.get("page") == c.get("page")
    below, above = {}, {}
    for near, way in ((below, reversed(seq)), (above, seq)):
        last = None
        for b in way:
            near[id(b)] = last
            last = b if not _blank(b) else last

    def paged(c):
        no = []
        for b in (above[id(c)], below[id(c)]):
            m = _PAGE_END.fullmatch(_MARK.sub("", (b.get("text") or "").strip())) if b is not None and b["t"] == "p" and b.get("page") == c.get("page") else None
            if m is None:
                return False
            no.append(int(m.group(2)))
        return no[0] <= no[1]

    def opens(c, n):
        return n is not None and n.get("page") == c.get("page") and (n["t"] not in ("p", "figure") or bool(n.get("list") or n.get("_tocl") or n.get("_authlv")) or len(n.get("text") or "") >= 60)
    stay, no = [], {}
    parts = {counted(c["text"])[0] for c in cands if count_label(c.get("text")) and id(c) not in drawn}
    for c in free:
        t = (c.get("text") or "").strip()
        why = None
        if id(c) not in at or not titleform(t):
            why = "form"
        else:
            i = at[id(c)]
            a = z = i
            while a > 0 and like(full[a - 1], c):
                a -= 1
            while z + 1 < len(full) and like(full[z + 1], c):
                z += 1
            pv, nx, end = full[a - 1] if a else None, full[i + 1] if i + 1 < len(full) else None, full[z + 1] if z + 1 < len(full) else None
            m = _PAGE_END.fullmatch(_MARK.sub("", t))
            if CAPTION_RE.match(t):
                why = "caption"
            elif id(c) in drawn and not (count_label(t) and counted(t)[0] in parts):
                why = "drawing"
            elif m and names.get(_norm(m.group(1))) or paged(c):
                why = "contents"
            elif nx is not None and nx["t"] == "p" and _number(t) and _number(nx.get("text")) == _number(t)[:-1] + (_number(t)[-1] + 1,):
                why = "list"
            elif nx is None or z - a >= 2 or nx["t"] == "p" and look(nx, body) == look(c, body) and (_CONTACT.search(nx.get("text") or "") or _DATE.fullmatch((nx.get("text") or "").strip())):
                why = "block"
            elif i < front and c is not first and look(c, body)[0] < biggest - 0.3 and not opens(c, below[id(c)]):
                why = "cover line"
            elif i == a and pv is not None and pv.get("_authlv") and look(pv, body) == look(c, body) and _FIELD.fullmatch(t):
                why = "field"
            elif nx.get("_authlv") and look(nx, body) == look(c, body) and c is not first and not (below[id(c)] or {}).get("_tocl"):
                why = "bare"
        if why:
            no[id(c)] = why
        else:
            stay.append(c)
    face = lambda c: (look(c, body), align(c))  # noqa: E731
    often = Counter(f for f, _ in {(face(c), _norm(c.get("text"))) for c in stay})
    known = {face(c) for c in cands if c.get("_authlv")}
    nums = {_number(c.get("text")) for c in stay + [c for c in cands if c.get("_authlv")]}

    def series(c):
        k = _number(c.get("text"))
        return k is not None and any(k[:-1] + (k[-1] + d,) in nums for d in (-1, 1))

    def stands(c):
        i = at[id(c)]
        nx = full[i + 1]
        return look(c, body)[0] >= 1.12 * body and i > 0 and (c.get("pbrk") or full[i - 1].get("page") != c.get("page") or
                                                             i > front and id(c) not in ends and nx["t"] == "p" and not nx.get("_authlv") and len(nx.get("text") or "") >= 100)

    def marked(c):
        sz, bold, italic, under = look(c, body)
        return sz >= 1.05 * body or bold and not heavy or italic or under or _caps(c.get("text"))
    decl = [c for c in cands if c.get("_authlv")]
    plain = 2 * sum(map(marked, decl)) < len(decl)
    out = set()
    for c in stay:
        t = c["text"].strip()
        why = None
        if _TCL_HEAD.match(t) and (below[id(c)] or {}).get("_tocl"):
            pass
        elif not marked(c) or plain and look(c, body)[0] < 1.12 * body:
            why = "looks like the text"
        elif face(c) not in known:
            if often[face(c)] == 1 and not series(c) and not (at[id(c)] <= front and look(c, body)[0] >= biggest - 0.3) and not stands(c):
                why = "single look"
            elif _FIELD.fullmatch(t) and look(c, body)[0] < 1.12 * body:
                why = "label"
        if why:
            no[id(c)] = why
        else:
            out.add(id(c))
    return out, no


def keep(cands, peers, no):
    for c in cands:
        if id(c) in peers:
            c["_peer"] = True
            fire("s-declpeer", c["text"][:60])
        elif id(c) in no:
            fire("s-declpeer-not", (c.get("text") or "")[:60], why=no[id(c)])


def levels(heads, body):
    from .lookrank import family
    of = {}
    for b in heads:
        if b.get("_authlv"):
            of.setdefault(look(b, body), []).append((b["level"], _caps(b.get("text")), align(b), family(b.get("text"))))
    numbered = {}
    for k in of:
        fams = [family(b.get("text")) is not None for b in heads if b.get("_authlv") and look(b, body) == k]
        numbered[k] = len(fams) >= 3 and sum(fams) >= 0.8 * len(fams)
    top = min((b["level"] for b in heads if b.get("_authlv")), default=1)
    heads = [b for b in heads if b.get("_authlv") or not b.get("is_title")]
    path = []
    near = {}
    number = {}
    for b in heads:
        k = look(b, body)
        if b.get("_authlv"):
            near[k, _caps(b.get("text")), align(b)] = b["level"]
            if family(b.get("text")):
                number[k] = b["level"]
        if b.get("_peer") and not b.get("_authlv") and not b.get("_titled"):
            over = [p for p in path if stronger(p[1], k)]
            floor = over[-1][0] + 1 if over else top
            if numbered.get(k) and k in number and family(b.get("text")) is None:
                lv = number[k] + 1
            elif k in of:
                fit = lambda c, a: 2 * (c == _caps(b.get("text"))) + (a == align(b))  # noqa: E731,B023
                best = max(fit(c, a) for _, c, a, _ in of[k])
                like = {(c, a) for _, c, a, _ in of[k] if fit(c, a) == best}
                n = Counter(lv for lv, c, a, _ in of[k] if (c, a) in like)
                last = max((near.get((k, c, a), 0) for c, a in like), default=0)
                deep, kinds = [x for x in n if x >= floor], {f for _, c, a, f in of[k] if (c, a) in like}
                if last < floor and not deep and len(kinds) == 1 and None not in kinds and family(b.get("text")) not in kinds:
                    lv = floor
                else:
                    lv = last if last >= floor else max(deep or n, key=lambda x: (n[x], -x))
            else:
                lv = floor
            lv = min(LIMIT[0], lv)
            if b["level"] != lv:
                fire("s-declpeer-level", (b.get("text") or "")[:60], before=b["level"], after=lv)
                b["level"] = lv
        while path and path[-1][0] >= b["level"]:
            path.pop()
        path.append((b["level"], k))
    most = max((look(b, body)[0] for b in heads if b.get("_authlv") and b["level"] == top), default=0)
    big = {id(b) for b in heads if b.get("_peer") and not b.get("_authlv") and most and look(b, body)[0] >= 1.12 * most}
    first = next((i for i, b in enumerate(heads) if b.get("_authlv") and b["level"] == top), len(heads))
    if len(big) > 1 and not any(id(b) in big for b in heads[first:]):
        big = ()
    seen = down = False
    for b in heads if big else ():
        if id(b) in big:
            seen, down = True, False
        elif seen:
            down = down or b["level"] <= top
            if down:
                fire("s-declpeer-level", (b.get("text") or "")[:60], before=b["level"], after=min(LIMIT[0], b["level"] + 1), why="under a larger title")
                b["level"] = min(LIMIT[0], b["level"] + 1)


def _caps(t):
    return (t or "").upper() == (t or "") and len(re.findall(r"[^\W\d_]", t or "")) >= 4 and not _CJK.search(t or "")


def _contents(paras, heads):
    from .structure import _TCL_HEAD
    names = Counter(_norm(b.get("text")) for b in heads)
    text = [b for b in paras if (b.get("text") or "").strip()]
    at = {id(b): i for i, b in enumerate(text)}
    out = set()
    for h in heads:
        if not _TCL_HEAD.match(h.get("text") or ""):
            continue
        i = at.get(id(h))
        nx = text[i + 1] if i is not None and i + 1 < len(text) else None
        if nx is None or nx.get("page") != h.get("page") or nx.get("role") == "heading":
            continue
        t = _MARK.sub("", nx["text"].strip())
        m = _PAGE_END.fullmatch(t)
        if nx.get("_tocl") or names.get(_norm(t)) or m and names.get(_norm(m.group(1))):
            out.add(id(h))
    return out


def title_over(paras, heads, body, contents=()):
    if len(heads) < 3:
        return None
    pos = {id(b): i for i, b in enumerate(paras)}
    text = next((i for i, b in enumerate(paras) if len(b.get("text") or "") >= (60 if _SENT.search(b.get("text") or "") else 150)), len(paras))

    def run(k):
        r = [heads[k]]
        for b in heads[k + 1:]:
            between = paras[pos[id(r[-1])] + 1:pos[id(b)]]
            if any((x.get("text") or "").strip() for x in between) or look(b, body) != look(r[-1], body) or align(b) != align(r[-1]) \
                    or _MARK.match(b.get("text") or "") or _caps(b.get("text")) != _caps(r[-1].get("text")):
                break
            r.append(b)
        return r
    size = [look(b, body)[0] for b in heads]
    k = size.index(max(size))
    r = run(k)
    rest = [s for b, s in zip(heads, size) if not any(b is x for x in r)]
    if rest and size[k] >= 1.12 * max(rest) and pos[id(heads[k])] <= text and id(r[-1]) not in contents:
        return r, "larger"
    h, r = heads[0], run(0)
    after = [b for b in heads[len(r):] if not again(b, r)]
    top = min((b["level"] for b in after), default=9)
    if h["level"] < top or pos[id(h)] > text or id(r[-1]) in contents:
        return None
    tops = [b for b in after if b["level"] == top]
    best = max((look(b, body) for b in tops), key=lambda f: (f[0], f[1], not f[2]))
    if stronger(best, look(h, body)):
        return None
    face = lambda b: (look(b, body), align(b), _caps(b.get("text")))  # noqa: E731
    if h.get("_peer") and not h.get("_authlv") and face(h) not in {face(b) for b in after if b.get("_authlv")}:
        return r, "own look"
    if _caps(h.get("text")) and not any(_caps(b.get("text")) for b in tops):
        return r, "capitals"
    return None


def again(b, lines):
    t, names = _norm(b.get("text")), [_norm(x.get("text")) for x in lines]
    whole = "".join(names)
    return len(t) >= 4 and t in whole and (t in names or len(t) >= min(15, 0.6 * len(whole)))


def order_top(paras, heads, body, put):
    from .structure import _TCL_HEAD
    contents = _contents(paras, heads)
    for i, b in enumerate(heads):
        nx = next((x for x in heads[i + 1:] if not _TCL_HEAD.match(x.get("text") or "")), None) if id(b) in contents else None
        if nx is not None:
            put(b, nx["level"], "s-decltop", why="contents")
    t = next((b for b in heads if b.get("is_title") or b.get("_titled")), None)
    if t is not None:
        if t.get("_authlv"):
            return
        lines, why = [t], "title"
    else:
        hit = title_over(paras, heads, body, contents)
        if hit is None:
            return
        lines, why = hit
    a = next(i for i, b in enumerate(heads) if b is lines[0])
    for b in heads[:a]:
        put(b, min(2, b["level"]), "s-decltop", why="line above the title")
    for b in lines:
        put(b, 1, "s-decltop", why=why)
    rest = [b for b in heads[a + len(lines):] if not again(b, lines)]
    first = next((i for i, b in enumerate(rest) if b["level"] <= 1), len(rest))
    for b in rest[first:]:
        put(b, min(LIMIT[0], b["level"] + 1), "s-decltop", why=why)
