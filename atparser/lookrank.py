"""Ranks undeclared headings by their look."""
import re

from .trace import fire

_REF = re.compile(r"\[\^e?\d+\]")
_DEC = re.compile(r"\[?(\d{1,3})((?:\.0?\d{1,3})*)\.?\s*[)\]]?(?:\s|$|[-\u2013]\s)")
_ANNEX = re.compile(r"(?i)\W{0,2}(?:(?:annex|appendix|schedule|attachment|enclosure)(?:\s+(?:\d+|[A-Z]|[ivx]+)\b|\s*[:\u2013\u2014-]|$)|(?:\ubd99\s?\uc784|\ubcc4\s?\ucca8|\ucc38\s?\uace0|\ucca8\s?\ubd80|\ubd80\s?\ub85d)(?=[\s\d\]>\u3011:.)]|$))")
_WORD = re.compile(r"(?i)(part|section|chapter|volume|module|unit|step|stage|phase|tool|question|table|figure)\s+(?:\d+|[A-Z]|[ivx]+)\b")
_FAMS = (("par", re.compile(r"\((?:\d{1,2}|[a-z]|[ivx]+|[\uac00-\ud558])\)")), ("rpar", re.compile(r"(?:\d{1,2}|[a-z]|[\uac00-\ud558])\)\s")), ("rom", re.compile(r"[IVX]{1,5}\.\s|[\u2160-\u216b]")),
         ("alpha", re.compile(r"[A-Z]\.\s")), ("low", re.compile(r"(?:[a-z]|[ivx]{2,5})\.\s")), ("ko", re.compile(r"[\uac00\ub098\ub2e4\ub77c\ub9c8\ubc14\uc0ac\uc544\uc790\ucc28\uce74\ud0c0\ud30c\ud558]\.\s")),
         ("circ", re.compile(r"[\u2460-\u2473\u2776-\u277f\u2780-\u2793\U000f02b1-\U000f02c4]")))
_GLYPH = re.compile(r"\s*([\u25a1\u25a0\u25c7\u25c6\u25cb\u25cf\u25ce\u25aa\u25ab\u2610\u2751\u274d\u25b6\u25b7\u3141\u3147\u2022\u2756\u25a3<\u3008\u300a\[\u3010\u2329])")


def family(text):
    t = _REF.sub("", text or "").strip()
    if _ANNEX.match(t):
        return "annex", 0
    m = _DEC.match(t + " ")
    if m and not re.match(r"(?:19|20)\d\d\b", t) and not re.match(r"\d+\s*(?:st|nd|rd|th|%|\uc77c|\uc6d4|\ub144)", t):
        parts = [x for x in m.group(2).split(".") if x]
        return "dec", 0 if parts == ["0"] else len(parts)
    m = _WORD.match(t)
    if m:
        return "w", m.group(1).lower()
    for n, rx in _FAMS:
        if rx.match(t):
            return n, 0
    m = _GLYPH.match(t)
    if m:
        return "g", {"<": "<", "\u3008": "<", "\u300a": "<", "\u2329": "<", "[": "[", "\u3010": "["}.get(m.group(1), m.group(1))
    return None


def _number(text):
    m = _DEC.match(_REF.sub("", text or "").strip() + " ")
    return int(m.group(1)) if m else 0


def _capsline(t):
    t = _REF.sub("", t or "")
    return t.upper() == t and len(re.findall(r"[^\W\d_]", t)) >= 4 and t.lower() != t


def _look(b, body):
    s = b.get("style") or {}
    return round((s.get("size") or body) * 2) / 2.0, bool(s.get("bold") and not s.get("ulbold")), bool(s.get("italic")), bool(s.get("underline"))


def _once(looks):
    n = {}
    for look, _ in looks:
        n[look] = n.get(look, 0) + 1
    out = []
    for look, fam in looks:
        other = look[:3] + (not look[3],)
        if other in n and n[look] == n[other] == 1:
            look = look[:3] + (False,)
        out.append((look, fam))
    return out


def _above(p, q):
    (ps, pb, pi, pu, *pc), fp = p
    (qs, qb, qi, qu, *qc), fq = q
    if fp and fq and "over" in (fp[0], fq[0]) and abs(ps - qs) < 0.6 and pb == qb:
        return fp[0] == "over"
    if fp and fq and fp[0] == fq[0] == "dec" and fp[1] != fq[1]:
        return fp[1] < fq[1]
    if abs(ps - qs) >= 0.6:
        return ps > qs
    if pu != qu:
        return True
    if pb != qb:
        return pb
    if pc != qc and (fq if pc[0] else fp) is None:
        return pc[0]
    if bool(fp) != bool(fq):
        return fp is None if (fp or fq)[0] in ("par", "low") else None
    if pi != qi:
        return qi
    return True


def _holds(level, k):
    if k[1]:
        same = [p for p in level if p[1] and (p[1][0] == k[1][0] or not any(q[1] and q[1][0] == k[1][0] for q in level))]
        for p in same:
            if p[0] == k[0] or p[1][0] == k[1][0] == "dec":
                return _above(p, k)
    return _above(level[0], k)


def _capitals(heads, looks):
    big = [_capsline(b.get("text")) for b in heads]
    fam = {}
    for k, c in zip(looks, big):
        if k[1]:
            fam.setdefault(k, []).append(c)
    big = [2 * sum(fam[k]) > len(fam[k]) if k[1] else c for k, c in zip(looks, big)]
    n = {}
    for (look, _), c in zip(looks, big):
        n.setdefault(look, [0, 0])[c] += 1
    return [c and min(n[look]) >= 3 for (look, _), c in zip(looks, big)]


def _over(heads, looks, paras):
    if len(heads) < 2 or heads[0].get("is_title"):
        return len(heads) >= 2
    lists = _contents(heads, paras)
    main = next((n for n, k in enumerate(looks) if n and k[1] and k[1][0] == "annex"), len(heads))
    main = main if main > 2 else len(heads)
    rest = [(b, k) for b, k in zip(heads[1:main], looks[1:main]) if id(b) not in lists]
    fam = looks[0][1]
    alone = fam is not None and fam[0] == "w" and not any(k[1] == fam for k in looks[1:])
    if fam is not None and not alone or not rest or id(heads[0]) in lists:
        return False
    if looks[0][0][0] >= 1.12 * max(k[0][0] for _, k in rest):
        return True
    if len(rest) < 2 or any(_above((k[0], None), (looks[0][0], None)) for _, k in rest if k[0] != looks[0][0]):
        return False

    if alone:
        return True

    def marks(b):
        return (b.get("pinfo") or {}).get("align") == "CENTER", _capsline(b.get("text")), bool((b.get("style") or {}).get("underline"))
    same = [(b, k) for b, k in rest if k[0] == looks[0][0]]
    fams = [k[1] for _, k in same]
    if same and all(fams) and any(f[0] != "annex" and fams.count(f) >= 2 for f in fams):
        return True
    if same and any(m and not any(marks(b)[n] for b, _ in same) for n, m in enumerate(marks(heads[0]))):
        return True
    after = next((n + 1 for n, b in enumerate(paras) if b is heads[0]), len(paras))
    end = next((n for n in range(after, len(paras)) if paras[n] is heads[1]), after)
    if any(id(b) in lists for b in paras[after:end + 1]):
        return True
    name, more = _plain(heads[0].get("text")), [_plain(b.get("text")) for b, _ in same] + [""]
    return any(name.startswith(x) and len(x) >= max(8, 0.6 * len(name)) or x.startswith(name) and len(name) >= max(8, 0.6 * len(x)) for a, b in zip(more, more[1:]) for x in (a, a + b))


def _sure(heads, body, paras):
    looks = [(_look(b, body), family(b.get("text"))) for b in heads]
    if _over(heads, looks, paras) or looks[0][1] is not None or any(_above((k[0], None), (looks[0][0], None)) for k in looks if k[0] != looks[0][0]):
        return True
    return looks[1][0] != looks[0][0]


def _contents(heads, paras):
    from .structure import _TCL_HEAD
    out = {id(b) for b in paras if _TCL_HEAD.match(b.get("text") or "")}
    names = [_plain(b.get("text")) for b in heads]
    at = {id(b): n for n, b in enumerate(paras)}
    for i, h in enumerate(heads[:3]):
        later, n = {x for x in names[i + 1:] if len(x) >= 5}, at.get(id(h), len(paras))
        end = next((m for m in range(n + 1, len(paras)) if paras[m].get("role") == "heading"), len(paras))
        lines = [_plain(b.get("text")) for b in paras[n + 1:end]]
        if sum(any(t.startswith(x) and (t == x or len(t) - len(x) <= 10 and t[-1].isdigit()) for x in later) for t in lines if t) >= 3:
            out.add(id(h))
    return out


def _plain(t):
    return re.sub(r"[\W_]+", "", _REF.sub("", t or "")).lower()


def levels(heads, body=10.0, paras=None, over=None, series=()):
    from .structure import hconv
    looks = [(_look(b, body), ("over", 0) if i in series else family(b.get("text"))) for i, b in enumerate(heads)]
    n = len(looks)
    looks = _once(looks)
    if paras is not None:
        title = _over(heads, looks, paras) if over is None else over
        looks = [(k[0] + (c,), k[1]) for k, c in zip(looks, _capitals(heads, looks))]
    elif over is None:
        title = n >= 2 and (heads[0].get("is_title") or family(heads[0].get("text")) is None and looks[0][0][0] >= 1.12 * max(k[0][0] for k in looks[1:]))
    else:
        title = over
    base = 1 if title else 0
    out, stack = [], []
    main, last = None, {}
    for i, k in enumerate(looks):
        num = _number(heads[i].get("text")) if k[1] and k[1] == ("dec", 0) else 0
        if main is not None and num > 1 and num == main[1].get(k, 0) + 1 and last.get(k, 0) != num - 1:
            stack, last, main = main[0], main[1], None
        if num:
            last[k] = num
        if i < int(title):
            stack = [[k]]
            out.append(1)
            continue
        annex = k[1] is not None and k[1][0] == "annex"
        at = base if len(stack) <= base else next((j for j in range(base, len(stack) if hconv(None, "annexlevel") else base + 1) if stack[j][0][0][0] - k[0][0] < 0.6), None) if annex else None
        if annex and at is not None:
            if main is None:
                main = [list(x) for x in stack], dict(last)
            last = {}
            del stack[at:]
            stack.append([k])
            out.append(len(stack))
            continue
        floor = next((j + 1 for j in range(len(stack) - 1, base - 1, -1) if stack[j][0][1] and stack[j][0][1][0] == "annex"), base)
        if floor > base + 1 and k[0][0] - stack[floor - 1][0][0][0] >= 0.6:
            floor = base
        at = next((j for j in range(floor, len(stack)) if k in stack[j]), None)
        if at is not None:
            del stack[at + 1:]
            out.append(at + 1)
            continue
        beside = False
        while len(stack) > floor:
            r = _holds(stack[-1], k)
            if r:
                break
            if r is None:
                beside = True
                break
            stack.pop()
        if beside:
            stack[-1].append(k)
        else:
            stack.append([k])
        out.append(len(stack))
    return [min(6, x) for x in out]


def _caps(t):
    a = [c for c in _REF.sub("", t or "") if c.isalpha() and c.lower() != c.upper()]
    return len(a) >= 4 and all(c.isupper() for c in a)


def _face(b, body):
    a = ((b.get("pinfo") or {}).get("align") or "").upper()
    return _look(b, body), a if a in ("CENTER", "RIGHT") else "", _caps(b.get("text"))


def peers(paras, heads, body, marks=None):
    f = _face(heads[0], body)
    same = [b for b in heads[1:] if _face(b, body) == f and bool(family(b.get("text"))) == bool(family(heads[0].get("text")))]
    if not same or heads[0].get("is_title") or max(_look(b, body)[0] for b in heads) - f[0][0] >= 0.6:
        return False
    from .outline import _USUAL
    if _look(heads[1], body) == f[0] and _USUAL.match(heads[1]["text"].strip()) and not _USUAL.match(heads[0]["text"].strip()):
        return False
    own = []
    for h in [heads[0]] + same:
        i = next(i for i, b in enumerate(paras) if b is h)
        n = 0
        for b in paras[i + 1:]:
            if b in same:
                break
            n += len((b.get("text") or "").strip()) if b["t"] == "p" else 200 if b["t"] == "table" else 0
        own.append(n >= 200)
    if not own[0] or sum(own[1:]) * 2 < len(own) - 1:
        return False
    m = marks() if marks else {}
    mark = lambda b: next((v for t, v in m.items() if len(t) >= 4 and b["text"].strip().startswith(t)), None)  # noqa: E731
    return any(mark(b) == mark(heads[0]) for b in same)


def _followers(paras):
    after, last = {}, None
    for b in paras:
        if b["t"] != "break" and (b["t"] != "p" or (b.get("text") or "").strip()):
            after[id(last)] = b
            last = b
    return after


_WIDE = re.compile("[\u1100-\u11ff\u2e80-\ua4cf\uac00-\ud7a3\uf900-\ufaff\uff00-\uff60]")


def _cols(t):
    return len(t) + len(_WIDE.findall(t))


def prose(t):
    from .structure import SENT_END
    t = (t or "").strip()
    return _cols(t) >= 150 or _cols(t) >= 60 and SENT_END.search(t) is not None


def _rows(blocks):
    full = lambda b: b["t"] != "break" and (b["t"] != "p" or bool((b.get("text") or "").strip()))  # noqa: E731
    out = []
    for b in filter(full, blocks):
        if b["t"] == "box" and b.get("shape"):
            out.append([k for k in b["kids"] if full(k)])
        elif b.get("_shp") and out and isinstance(out[-1], list) and out[-1] and out[-1][-1].get("_shp") == b["_shp"]:
            out[-1].append(b)
        else:
            out.append([b] if b.get("_shp") else b)
    return [r for r in out if not isinstance(r, list) or r]


def _containers(blocks):
    yield blocks
    for b in blocks:
        for x in (b.get("kids"), b.get("items")):
            if isinstance(x, list):
                yield from _containers(x)
        for r in b.get("rows") or []:
            for c in r:
                if isinstance(c, dict) and isinstance(c.get("kids"), list):
                    yield from _containers(c["kids"])


def drawing_labels(blocks, body):
    own = {_look(b, body)[:2] for bl in _containers(blocks) for b in bl if b["t"] == "p" and b.get("_authlv")}
    lone = lambda r: isinstance(r, list) and len(r) == 1 and r[0]["t"] == "p" and len(r[0]["text"].strip()) <= 60 and not r[0].get("_authlv")  # noqa: E731
    found, begun, inside, outside = [], False, 0, 0
    for bl in _containers(blocks):
        rows = _rows(bl)
        for n, r in enumerate(rows):
            if isinstance(r, list):
                inside += sum(len(k.get("text") or "") for k in r)
                if begun and lone(r) and any(lone(x) for x in rows[max(0, n - 1):n] + rows[n + 1:n + 2]) and not (family(r[0]["text"]) and _look(r[0], body)[:2] in own):
                    found.append(r[0])
            elif r["t"] == "p" and bl is blocks:
                outside += len(r["text"])
                begun = begun or bool(r.get("_authlv")) or prose(r["text"])
    return found if inside < outside else []


_FIRST = re.compile(r"(?i)\W{0,2}(?:(?:part|section|chapter|module|unit|step|stage|phase)\s+)?(?:1(?:\.0)?|A|I|\uac00|\u2460|\u2160)(?:[\s.):]|$)")


def series_titles(paras, heads, body):
    from .outline import _USUAL
    after, group, hit = _followers(paras), {}, {}
    face = lambda b: (_look(b, body), True) if _caps(b.get("text")) else _face(b, body)  # noqa: E731
    for n, b in enumerate(heads):
        if family(b.get("text")) is None:
            group.setdefault(face(b), []).append(n)
    for a, b in zip(heads, heads[1:]):
        (za, ba, *_), (zb, bb, *_) = _look(a, body), _look(b, body)
        f = family(b.get("text"))
        if family(a.get("text")) is None and not _USUAL.match(a["text"].strip()) and f and f[0] not in ("annex", "g") and _FIRST.match(b["text"].strip()) and abs(za - zb) < 0.6 and ba == bb:
            hit.setdefault(face(a), []).append(after.get(id(a)) is b)
    return {n for k, m in hit.items() if sum(m) * 2 > len(m) and (k[1] or sum(m) * 2 >= len(group[k])) for n in group[k]}


def title_lines(paras, heads, body):
    k, n, after = _look(heads[0], body), 1, _followers(paras)
    while n < len(heads) and after.get(id(heads[n - 1])) is heads[n] and _look(heads[n], body) == k and family(heads[n]["text"]) is None:
        n += 1
    return n if family(heads[0]["text"]) is None and all(_look(b, body) != k for b in heads[n:]) else 1


def run_word(paras, cfg, body, marks=None):
    heads = [b for b in paras if b["t"] == "p" and b.get("role") == "heading" and b.get("level") and (b.get("text") or "").strip()]
    if len(heads) < 3:
        return
    cur = [b["level"] for b in heads]
    over = cur[0] == min(cur) and cur[1:].count(cur[0]) * 4 <= cur.count(cur[0] + 1)
    if over and peers(paras, heads, body, marks):
        fire("s-lookpeers", (heads[0].get("text") or "")[:60])
        over = False
    from .structure import hconv
    top = series_titles(paras, heads, body) if hconv(None, "overseries") else ()
    for b, lv in zip(heads, levels(heads, body, None, title_lines(paras, heads, body) if over else None, top)):
        if b["level"] != lv:
            fire("s-looklevels", (b.get("text") or "")[:60], before=b["level"], after=lv)
            b["level"] = lv


_CONTENTS = re.compile("(?i)(?:(?:table|list) of )?contents?(?: page)?$|\ubaa9\\s*\ucc28$|\ucc28\\s*\ub840$")
_ADDR = re.compile(r"(?i)\S@\S|\bwww\.|://")
_CODE = re.compile(r"[A-Za-z]\d|\d[A-Za-z]|[_/\\]|-.*-|\w\.\w")
_VALUE = re.compile(r"[:\uff1a]\s*[^\w\s]{0,2}\s*\d")
_LABELLED = re.compile(r"(?<![\d\s])\s*[:\uff1a]\s*\S")
_CAPTION = re.compile(r"\W{0,3}[^\W\d_]{1,12}\.?\s*\d+(?:[.-]\d+)*(?![^\W_])")
_MARK = re.compile(r"\W{0,2}(?:\d{1,3}(?:\.\d{1,3})*|\w)[.)]\s*")


def _title_words(t, strict=False):
    from .structure import SENT_END
    t = _REF.sub("", t).strip()
    if not 2 <= len(t) <= 150 or "\n" in t or t[-1] in ":\uff1a,;" or SENT_END.search(t) or _ADDR.search(t) or (_LABELLED if strict else _VALUE).search(t):
        return False
    if not re.search(r"[^\W\d_]{2}", t) or sum(c.isalpha() for c in t) <= sum(c.isdigit() for c in t) or t[0] + t[-1] in ("()", "[]") and not re.search(r"[)\]].", t):
        return False
    return not (t[0].islower() and not _MARK.match(t)) and (" " in t or not _CODE.search(_MARK.sub("", t, count=1))) and not re.search(r"(?=\S*(?:\d|[A-Z]{2}))\S+-\S+-\S+-\S", t)


def title_block(cands, seq, body):
    decl = [c for c in cands if c.get("_authlv")]
    if not decl or any(c.get("is_title") for c in cands):
        return []
    size = lambda c: (c.get("style") or {}).get("size") or 0  # noqa: E731
    lines = [b for b in seq if b["t"] == "table" or b["t"] == "p" and (b.get("text") or "").strip() and b.get("role") not in ("header", "footer", "footnote")]
    pos = {id(b): n for n, b in enumerate(lines)}
    start = next((n for n, b in enumerate(lines) if b["t"] == "table" or prose(b["text"])), len(lines))
    low = [c for c in decl if c["_authlv"] == min(d["_authlv"] for d in decl)]
    if len(low) == 1 and low[0] is decl[0] and pos.get(id(low[0]), 0) <= start:
        return []
    free = [c for c in cands if not c.get("_authlv") and not c.get("list") and not c.get("in_cell") and id(c) in pos and size(c) >= 1.15 * body and not _CONTENTS.match(c["text"].strip())]
    if not free:
        return []
    big, top = max(size(c) for c in free), max(size(c) for c in decl)
    free = [c for c in free if size(c) >= big - 0.3]
    n, k = pos[id(free[0])], _look(free[0], body)
    while pos.get(id(free[-1])) != n + len(free) - 1 and not _title_words(free[-1]["text"]):
        free.pop()
    if n >= start or any(pos[id(c)] != n + i or _look(c, body) != k for i, c in enumerate(free)):
        return []
    t = " ".join(c["text"].strip() for c in free)
    if not (big >= 1.15 * top and big >= 1.3 * body):
        nx = lines[n + len(free)] if n + len(free) < len(lines) else None
        if n or k in [_look(c, body) for c in decl] or not _title_words(t) or nx is None or nx.get("_authlv") and size(nx) - big >= 0.6 and family(nx["text"]) is None:
            return []
        if any(t in b["text"] for b in lines[len(free):] if b["t"] == "p" and not b.get("_authlv") and len(b["text"]) >= len(t) + 10):
            return []
    from .structure import SENT_END
    return free if len(t) <= 150 and not SENT_END.search(t) and re.search(r"[^\W\d_]{2}", t) else []


_AND = re.compile(r"(?i)\W*(?:and|\uacfc|\uc640|\ubc0f)\W*$")


def mid_title(cands, seq, body, body_bold=False):
    from .structure import _DATE_LINE, contents_ids
    secs = [c for c in cands if not re.fullmatch(r"[\[(<].*[\])>]", c["text"].strip())]
    if body_bold or len(secs) < 3 or any(c.get("is_title") for c in cands) or sum(_look(c, body) == _look(secs[0], body) for c in secs) < 3:
        return []
    rows = [b for b in seq if b["t"] in ("table", "figure") or b["t"] == "p" and (b.get("text") or "").strip() and b.get("role") not in ("header", "footer", "footnote", "endnote")]
    toc, runs, near, most = contents_ids(rows), [], None, 1.15 * body if any(c.get("_authlv") for c in cands) else 1000.0
    for n, b in enumerate(rows):
        t = _REF.sub("", b.get("text") or "").strip()
        mid = (b.get("pinfo") or {}).get("align") == "CENTER"
        if b is secs[0] or b["t"] == "table" or b.get("in_cell") or id(b) in toc or b["t"] == "p" and _cols(t) >= 80 and not mid:
            break
        k = _look(b, body)
        if b["t"] == "p" and mid and k[1] and body - 0.6 <= k[0] < most and not b.get("list") and family(t) is None and "__" not in t and _title_words(t, strict=True) and \
                not _DATE_LINE.match(t) and not _WHEN.match(t) and not _CONTENTS.match(t):
            if near == (n - 1, k):
                runs[-1].append(b)
            else:
                runs.append([b])
            near = n, k
    else:
        return []
    pos = {id(b): n for n, b in enumerate(rows)}
    for r in runs:
        t = " ".join(b["text"].strip() for b in r)
        if _AND.match(rows[pos[id(r[-1])] + 1].get("text") or "") is None and " " in t and len(t) <= 150 and not any(t.lower() in b["text"].lower() for b in rows if b["t"] == "p" and len(b["text"]) >= len(t) + 10):
            return r
    return []


def shown(cands, seq, body, title=(), blocks=()):
    pos = {id(b): n for n, b in enumerate(seq)}
    decl = [c for c in cands if c.get("_authlv")]
    tint = lambda b: str((b.get("style") or {}).get("color") or "").lower().lstrip("#")  # noqa: E731
    ink = {}
    for b in seq:
        if b["t"] == "p" and not b.get("_authlv"):
            ink[tint(b)] = ink.get(tint(b), 0) + len(b.get("text") or "")
    ink = max(ink, key=ink.get) if ink else ""

    def look(b):
        c = tint(b)
        plain = c in ("", "auto", ink) or re.fullmatch(r"(?:[0-3][0-9a-f]){3}", c)
        return _look(b, body) + ("" if plain else c,)

    def face(b):
        return look(b) + (_caps(b.get("text")), bool(family(b.get("text"))))
    free = [c for c in cands if not c.get("_authlv") and not c.get("is_title") and not any(c is x for x in title) and not c.get("list") and not c.get("in_cell") and id(c) in pos and _title_words(c.get("text") or "")]
    if not decl or not free:
        return []
    from .structure import SENT_END, contents_ids
    toc = contents_ids(seq)
    real = [b for b in seq if b["t"] != "break" and (b["t"] != "p" or (b.get("text") or "").strip() and b.get("role") != "footnote")]
    side = {id(b): real[max(0, n - 1):n] + real[n + 1:n + (3 if n + 1 < len(real) and real[n + 1]["t"] == "p" and len(real[n + 1]["text"].strip()) <= 30 else 2)] for n, b in enumerate(real)}
    free = [c for c in free if id(c) not in toc and not (_CAPTION.match(c["text"].strip()) and family(c["text"]) is None and any(b["t"] != "p" for b in side.get(id(c), ())))]
    start = next((n for n, b in enumerate(seq) if b["t"] == "table" or b["t"] == "p" and prose(b.get("text"))), len(seq))
    heads = {id(c) for c in decl}
    shape = {id(k): (rows, n, m) for bl in _containers(blocks) for rows in [_rows(bl)] for n, r in enumerate(rows) if isinstance(r, list) for m, k in enumerate(r)}
    sizes = {_look(c, body)[:2] for c in decl}
    text = {}
    for b in seq:
        if b["t"] == "p" and prose(b.get("text")):
            text[_look(b, body)[0]] = text.get(_look(b, body)[0], 0) + len(b["text"])
    text = max(text, key=text.get) if text else body

    def alone(c):
        rows, n, _ = shape[id(c)]
        nx, t = rows[n + 1] if n + 1 < len(rows) else {"t": "figure"}, c["text"].strip()
        more = sum(len(k["text"]) if k["t"] == "p" else 60 for k in nx) >= 60 if isinstance(nx, list) else nx["t"] != "figure"
        return family(t) and _look(c, body)[:2] in sizes or more and _look(c, body)[0] >= 1.15 * max(body, text) and all(d["text"].strip().lower() != t.lower() for d in decl) and \
            not any(t in b["text"] for b in seq if b["t"] == "p" and len(b["text"]) >= len(t) + 10 and not b.get("_authlv") and SENT_END.search(b["text"].strip()))
    size = lambda c: len(shape[id(c)][0][shape[id(c)][1]])  # noqa: E731
    free = [c for c in free if id(c) not in shape or shape[id(c)][2] < size(c) - 1 or size(c) == 1 and alone(c)]
    group = {}
    for c in free:
        group.setdefault(face(c), []).append(c)
    for k, v in list(group.items()):
        if k[0] < 1.15 * body:
            good = [c for c in v if _title_words(c["text"], True) and "table" not in ((c.get("pinfo") or {}).get("style_name") or "").lower()]
            group[k] = good if len(good) * 2 > len(v) else []

    def under(c):
        n, (rows, i, m) = 0, shape.get(id(c), ((), 0, 0))
        for b in rows[i][m + 1:] if rows and len(rows[i]) > 1 else seq[pos[id(c)] + 1:]:
            if b["t"] == "break" or b["t"] == "p" and (not (b.get("text") or "").strip() or b.get("role") == "footnote"):
                continue
            if id(b) in heads or b["t"] == "p" and any(b is x for x in group.get(face(b), ())):
                return n, None if n else b
            n += len(b["text"].strip()) if b["t"] == "p" else 60
            if n >= 60:
                break
        return n, None
    looks = {}
    for c in decl:
        looks.setdefault(look(c), []).append(c)
    faces = {face(c) for c in decl}

    def fits(k, v):
        own = k[:4] in looks
        if not (k[0] >= 1.15 * body or k[1] and k[0] >= body - 0.3 and (len(v) >= 3 or k in faces or k[:2] in sizes and k[-1])):
            return False
        good = same = 0
        for c in v:
            n, nx = under(c)
            if n >= 60:
                good += 1
            elif nx is not None and (own or pos[id(c)] > start):
                same += face(nx) == k and id(nx) not in heads
                good += id(nx) in heads or face(nx) != k
        return bool(v) and good * 2 > len(v) and same * 2 < len(v)
    while True:
        bad = [k for k, v in group.items() if not fits(k, v)]
        if not bad:
            break
        for k in bad:
            del group[k]
    lead = {}
    for k, v in group.items():
        below = [b["_authlv"] for b in (under(c)[1] for c in v) if b is not None and id(b) in heads and _look(b, body)[:2] == k[:2]]
        if len(v) >= 2 and len(below) * 3 >= len(v) * 2:
            lead[k] = min(below)
    if 1 in lead.values():
        for c in decl:
            c["_authlv"] = min(6, c["_authlv"] + 1)
        lead = {k: n + 1 for k, n in lead.items()}
    main = {}
    for k, v in looks.items():
        n = [c["_authlv"] for c in v]
        main[k] = max(sorted(set(n)), key=n.count)
    out = []
    for k, v in group.items():
        twins = looks.get(k[:4]) or [c for q, w in looks.items() if q[:2] == k[:2] for c in w]
        if k in lead:
            out += [(c, lead[k] - 1) for c in v]
        elif twins:
            for c in v:
                near = [d for d in twins if id(d) in pos and pos[id(d)] < pos[id(c)]]
                out.append((c, (near[-1] if near else twins[0])["_authlv"]))
        else:
            over = [n for q, n in main.items() if q[0] >= k[0] + 0.6 or abs(q[0] - k[0]) < 0.6 and q[1] and not k[1]]
            less = [n for q, n in main.items() if q[0] <= k[0] - 0.6 or abs(q[0] - k[0]) < 0.6 and k[1] and not q[1]]
            out += [(c, max(1, min([6, max(over) + 1 if over else min(main.values())] + less))) for c in v]
    top = min([c["_authlv"] for c in decl] + [lv for _, lv in out], default=1)
    return [(c, top if (family(c["text"]) or ("",))[0] == "annex" or _CONTENTS.match(c["text"].strip()) else lv) for c, lv in out]


_ADDRESS = re.compile(r"(?i)<?(?:mailto:)?(?:https?://\S+|www\.\S+|[\w.+-]+@[\w-]+(?:\.[\w-]+)+)>?[.,;]?")
_SMALL = re.compile(r"[a-z\u00df-\u00f6\u00f8-\u00ff](?![A-Z\u00c0-\u00de]|-[A-Z])")


def continued(paras, body, body_bold=False):
    head = lambda b: b["t"] == "p" and b.get("role") == "heading" and b.get("level")  # noqa: E731
    small = lambda t: _SMALL.match(t) is not None and not re.match(r"\w{1,5}[.)]\s", t) and family(t) is None  # noqa: E731
    clear = lambda b: _look(b, body)[1] and not body_bold or _look(b, body)[0] >= 1.15 * body  # noqa: E731
    look = lambda b: (round((b.get("style") or {}).get("size") or 0), bool((b.get("style") or {}).get("bold")))  # noqa: E731
    hs = [b for b in paras if head(b) and (b.get("text") or "").strip()]
    few = sum(small(b["text"].strip()) for b in hs) * 2 < max(len(hs), 6)
    sizes = sorted((look(b)[0] for b in hs), reverse=True)
    alone = lambda b: look(b)[0] == sizes[0] and look(b)[0] >= 1.15 * body and sizes[1:2] != sizes[:1]  # noqa: E731
    last = None
    for b in paras:
        t = (b.get("text") or "").strip() if b["t"] == "p" else ""
        if b["t"] == "break" or b["t"] == "p" and (not t or b.get("role") in ("header", "footer", "footnote", "endnote")):
            continue
        if head(b) and not b.get("is_title"):
            decl = b.get("_authlv") or b.get("outline")
            if _ADDRESS.fullmatch(t) and not decl:
                b["role"] = "paragraph"
                b.pop("level", None)
                fire("s-address", t[:60])
            elif few and small(t):
                a = last
                if a is not None and head(a) and look(a) == look(b) and clear(b) and (a.get("_authlv") or a.get("outline")) == decl and re.search(r"\s", t) and \
                        a["text"].strip()[-1:] not in ".:;!?" and len(a["text"]) + len(t) <= 300:
                    a["text"] = a["text"].rstrip() + " " + t
                    a["merged_lines"] = a.get("merged_lines", 1) + 1
                    if b.get("links"):
                        a["links"] = list(a.get("links") or []) + list(b["links"])
                    b["text"], b["role"] = "", "paragraph"
                    b.pop("level", None)
                    fire("s-smalljoin", a["text"][:100])
                    continue
                if not decl and last is not None and not alone(b):
                    b["role"] = "paragraph"
                    b.pop("level", None)
                    fire("s-smallstart", t[:60])
        last = b


_WHEN = re.compile(r"\W*(?:\d{1,2}(?:st|nd|rd|th)?\s+)?[^\W\d_]{3,9}\.?,?\s+(?:19|20)\d\d\W*$")


def owned(blocks, body, body_bold=False, tree=()):
    from .structure import _DATE_LINE, _rx201, BULLET_RE, CAPTION_RE, contents_ids
    rows = [b for b in blocks if b["t"] in ("table", "figure") and not b.get("in_cell") or
            b["t"] == "p" and not b.get("in_cell") and (b.get("text") or "").strip() and b.get("role", "paragraph") in ("paragraph", "heading")]
    head = lambda b: b.get("role") == "heading" and b.get("level")  # noqa: E731
    toc, group = contents_ids(rows), {}
    label = {id(r[-1]) for bl in _containers(tree) for r in _rows(bl) if isinstance(r, list)}
    for n, b in enumerate(rows):
        if b["t"] == "p" and id(b) not in toc and not b.get("_tocl") and (head(b) or id(b) not in label):
            k = _look(b, body)
            if k[1] and not body_bold or k[0] >= 1.15 * body:
                group.setdefault(k, []).append(n)
    for k, v in group.items():
        up = [n for n in v if head(rows[n])]
        if len(up) < 5 or len(up) < 0.8 * len(v):
            continue
        low = {n for n in v if not head(rows[n])}
        for n in sorted(low):
            b, nx = rows[n], rows[n + 1] if n + 1 < len(rows) else None
            t = _REF.sub("", b["text"]).strip()
            if b.get("list") or n - 1 in low or n + 1 in low or nx is None or head(nx) and _look(nx, body)[0] >= k[0] and _caps(t) <= _caps(nx["text"]) or \
                    not _title_words(t, strict=k[0] < 1.15 * body) or BULLET_RE.match(t) or _DATE_LINE.match(t) or _WHEN.match(t) or CAPTION_RE.match(t) or _rx201.match(t):
                continue
            b["role"], b["level"] = "heading", rows[min(up, key=lambda i: abs(i - n))]["level"]
            for x in ("_notitem", "_parenp"):
                b.pop(x, None)
            fire("s-lookhead", t[:80], level=b["level"], share=round(len(up) / len(v), 2))


_LABEL = re.compile(r"(?i)\W{0,2}(?:annex|appendix|schedule|attachment|enclosure)\s+(?:\d+|[A-Z]|[ivx]+)\W{0,2}$")


def siblings(paras, body, body_bold=False):
    from .structure import contents_ids, hconv
    paras = [b for b in paras if (b.get("text") or "").strip() and b.get("role", "paragraph") in ("paragraph", "heading") and not b.get("in_cell")]
    bare = lambda t: re.sub(r"[\W_]+", "", _REF.sub("", t)).lower()  # noqa: E731

    def kind(b):
        t = _REF.sub("", b["text"]).strip()
        f = family(t)
        if f is None or f[0] == "g" or b.get("_drawn") or not _title_words(t) and not _LABEL.match(t):
            return None
        m = _DEC.match(t) if f[0] == "dec" else None
        return _look(b, body), _caps(t), f, m and m.group(0).strip().rstrip(")]")[-1:] == "."
    group = {}
    for n, b in enumerate(paras):
        k = kind(b)
        if k is not None and (k[0][1] and not body_bold or k[0][0] >= 1.15 * body):
            group.setdefault(k, []).append(n)
    head = lambda b: b.get("role") == "heading" and b.get("level")  # noqa: E731
    toc, words = contents_ids(paras), {bare(b["text"]) for b in paras if head(b)}

    def entry(b):
        t, li = b["text"].strip(), b.get("list") or {}
        return id(b) in toc or b.get("_tocl") or li and not li.get("ordered") or re.match(r"(?i)toc\s*\d", (b.get("pinfo") or {}).get("style_name") or "") or \
            bare(t) in words or not _LABEL.match(t) and bare(re.sub(r"[\s.\u2026]+\d{1,3}$", "", t)) in words
    for k, v in group.items():
        up = [n for n in v if head(paras[n])]
        low = [n for n in v if not head(paras[n]) and not entry(paras[n])]
        if not up or not low or k[2][0] != "annex" and len(up) < len(low):
            continue
        for n in low:
            nx = paras[n + 1] if n + 1 < len(paras) else None
            if nx is None or kind(nx) == k:
                continue
            b, lv = paras[n], paras[min(up, key=lambda i: abs(i - n))]["level"]
            for x in ("list", "_notitem", "_parenp"):
                b.pop(x, None)
            b["role"], b["level"] = "heading", lv
            fire("s-sibhead", b["text"][:60], level=lv)
            if _LABEL.match(b["text"].strip()) and not head(nx) and _look(nx, body) == k[0] and not nx.get("list") and family(nx["text"]) is None and _title_words(nx["text"]):
                nx["role"], nx["level"] = "heading", min(6, lv + 1)
                fire("s-sibname", nx["text"][:60], level=nx["level"])
    if hconv(None, "gapnum"):
        series = {}
        for b in paras:
            f, k = family(b["text"]), _look(b, body)
            if f and f[0] == "dec" and (k[1] and not body_bold or k[0] >= 1.15 * body):
                series.setdefault((k, f), []).append((b, [int(x) for x in re.findall(r"\d+", _DEC.match(_REF.sub("", b["text"]).strip() + " ").group(0))]))
        for v in series.values():
            for (a, na), (b, nb), (c, nc) in zip(v, v[1:], v[2:]):
                if head(a) and head(c) and not head(b) and a["level"] == c["level"] and na[:-1] == nb[:-1] == nc[:-1] and na[-1] + 1 == nb[-1] == nc[-1] - 1 and \
                        re.search(r"[^\W\d_]{2}", b["text"]) and len(b["text"]) <= 300 and not entry(b):
                    for x in ("list", "_notitem", "_parenp"):
                        b.pop(x, None)
                    b["role"], b["level"] = "heading", a["level"]
                    fire("s-gapnum", b["text"][:60], level=a["level"])


def run(paras, cfg, body):
    heads = [b for b in paras if b.get("role") == "heading" and b.get("level") and (b.get("text") or "").strip()]
    if len(heads) < 3:
        return
    from .structure import hconv
    over = None
    if cfg.get("_fmt") == "rtf" and not _sure(heads, body, paras):
        over = heads[0]["level"] < min(b["level"] for b in heads[1:])
    new = levels(heads, body, paras if hconv(cfg, "lookcaps") else None, over)
    for b, lv in zip(heads, new):
        if b["level"] != lv:
            fire("s-looklevels", (b.get("text") or "")[:60], before=b["level"], after=lv)
            b["level"] = lv
