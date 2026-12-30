"""Decides for lines that look alike whether they are titles."""
import re

from .hwplevel import marker
from .hwpfront import _DATE
from .hwplook import bare, marker_ranks

_UNIT = re.compile(r"[(\[<\uff08\u3010].*[)\]>\uff09\u3011]")
_SENT = re.compile(r"(?:\ub2e4|\uc138\uc694|\ud574\uc694|\uc5b4\uc694|\uc544\uc694|\uc5d0\uc694|\uc608\uc694|\uc2b5\ub2c8\uae4c|\uc2dc\uc624)\s*[.\u3002!?]?\s*$|[,\uff0c]\s*$")
_FIRST = re.compile(r"\W?\s*(?:\ubd99\s?\uc784|\ubcc4\s?\ucca8|\ucc38\s?\uace0|\ucca8\s?\ubd80)\s*\W?\s*(\d{1,2})\.\s")
_ANNEXED = re.compile(r"\W*(?:\ubd99\s?\uc784|\ubcc4\s?\ucca8|\ubcc4\s?\uc9c0|\ubcc4\s?\ud45c|\ucc38\s?\uace0|\ucca8\s?\ubd80|\ubd80\s?\ub85d|\uc11c\s?\uc2dd)")
_DIVISION = ("part", "chapter", "section", "article")
_ASKED = re.compile(r"(?:[A-Za-z]|\uc9c8?\ubb38|\ub2f5\ubcc0?)\s?\d{0,3}\s?[.:)]|[\ue000-\uf8ff\U000f0000-\U0010ffff]")
_ENDS = re.compile(r"(?:\ub2e4|\uc138\uc694|\ud574\uc694|\uc5b4\uc694|\uc544\uc694)\s*[.\u3002!]?\s*$|[,\uff0c]\s*$")
_STOP = re.compile(r"[.!?\u3002\u2026:\uff1a][\"'\u201d\u2019\u300d\u300f)\]]*\s*$")
PRINTED = 45
RUN = 4


def _text(b):
    return " ".join((b.get("text") or "").split()) if b["t"] == "p" else ""


def _size(b):
    return (b.get("style") or {}).get("size") or 0


def _type(b):
    s = b.get("style") or {}
    return round((s.get("size") or 0) * 2), bool(s.get("bold")), s.get("font")


def running(seq, cands, box, inside=True):
    free = lambda b: b["t"] == "p" and marker(_text(b))[0] is None and not _ASKED.match(_text(b)) and not b.get("outline") and not b.get("_tabtitle") and not b.get("is_title")
    rows, row, n, inner, above = [], [], {}, {}, None
    for b in seq:
        if b["t"] == "p" and not _text(b):
            continue
        ok = free(b)
        if ok:
            n[_type(b)] = n.get(_type(b), 0) + 1
            if _ENDS.search(_text(b)) or above is not None and box(above) == box(b) and abs(_size(above) - _size(b)) < 0.3 and not _STOP.search(_text(above)):
                inner.setdefault(_type(b), set()).add(id(b))
        above = b if ok else None
        if ok and row and _type(row[-1]) == _type(b) and box(row[-1]) == box(b):
            row.append(b)
            continue
        rows.append(row)
        row = [b] if ok else []
    rows = [r for r in rows + [row] if len(r) >= RUN]
    lines = {id(b) for r in rows for b in r}
    text = {k for k, v in n.items() if 2 * sum(len(r) for r in rows if _type(r[0]) == k) > v}
    if inside:
        for k, v in inner.items():
            mine = [id(c) in v for c in cands if free(c) and _type(c) == k]
            if len(v) >= RUN and 2 * len(v) > n[k] and 2 * sum(mine) >= len(mine):
                text.add(k)
    return [c for c in cands if id(c) in lines or free(c) and _type(c) in text]


def names_table(b, angle):
    k, no = marker(_text(b))
    return no is None and not _ANNEXED.match(_text(b)) and (k or "")[:5] != "annex" and (k != "<" or angle)


def in_middle(b, body):
    return (b.get("pinfo") or {}).get("align") == "CENTER" and (_size(b) or body) <= body + 0.3


def captions(seq, cands, body, angle):
    out, have = [], {id(c) for c in cands[1:]}
    for i, b in enumerate(seq):
        if id(b) not in have or b.get("outline") or b.get("_tabtitle") or b.get("_tsz") or not in_middle(b, body):
            continue
        n = i + 1
        while n < len(seq) and seq[n]["t"] == "p" and (not _text(seq[n]) or _UNIT.fullmatch(_text(seq[n])) and len(_text(seq[n])) <= PRINTED and id(seq[n]) not in have):
            n += 1
        if n < len(seq) and seq[n]["t"] in ("table", "multi", "figure") and names_table(b, angle):
            out.append(b)
    return out


def closing(seq, cands):
    have, L = {id(c) for c in cands[1:]}, [b for b in seq if b["t"] != "p" or _text(b) and b.get("role", "paragraph") == "paragraph"]
    for i in range(len(L) - 2, max(-1, len(L) - 6), -1):
        if L[i + 1]["t"] != "p" or len(_text(L[i + 1])) > PRINTED:
            break
        if id(L[i]) in have and not L[i].get("outline") and _DATE.fullmatch(_text(L[i + 1])):
            return [L[i]]
    return []


def items(seq, cands, box, tops):
    have, rest = {id(c) for c in cands}, [b for b in seq if b["t"] != "p" or _text(b)]
    drop, runs, last = [], [], {}
    entry = lambda t: ("1.", int(_FIRST.match(t).group(1))) if _FIRST.match(t) else marker(t)
    near = lambda a, b: a.get("page") == b.get("page") or a.get("page") is None or b.get("page") is None
    for i, b in enumerate(rest):
        k, no = entry(_text(b)) if b["t"] == "p" else (None, None)
        if k is None or b.get("outline"):
            continue
        n = rest[i + 1] if i + 1 < len(rest) else None
        twin = n is not None and n["t"] == "p" and box(n) == box(b) and entry(_text(n))[0] == k and abs(_size(n) - _size(b)) < 0.3 and near(b, n)
        if k in tops:
            if twin and id(b) in have:
                drop.append(b)
        elif no is not None and k not in _DIVISION:
            key = (k, round(_size(b) * 2), box(b))
            run = last.get(key)
            if run is None or no != run[-1][1] + 1:
                run = last[key] = []
                runs.append(run)
            run.append((b, no, twin and entry(_text(n))[1] == no + 1))
    for run in runs:
        if len(run) > 1 and 2 * sum(1 for _, _, bare in run if bare) >= len(run):
            drop += [b for b, _, _ in run if id(b) in have]
    return drop


def same_class(blocks, box, bullet, tops, setlv):
    L = [b for b in blocks if b["t"] != "p" or _text(b) and b.get("role", "paragraph") in ("paragraph", "heading")]
    ranks = marker_ranks(L, bullet)

    def head(b):
        return b["t"] == "p" and b.get("role") == "heading" and bool(b.get("level"))

    def glyph(b):
        m = bullet.match(_text(b)) if b["t"] == "p" else None
        return m.group(1) if m else None

    def holds(j, lv):
        n = j + 1
        while n < len(L) and L[n]["t"] == "p" and not head(L[n]) and _UNIT.fullmatch(_text(L[n])) and len(_text(L[n])) <= PRINTED:
            n += 1
        if n >= len(L) or L[n]["t"] != "p":
            return n < len(L)
        x, b = L[j], L[n]
        if head(b):
            return b["level"] > lv
        g = glyph(b)
        if g is not None:
            return g not in "*\u203b" and (g not in tops or ranks.get(g, 0) > ranks.get(glyph(x), 0))
        return marker(_text(b))[0] is not None or _size(x) >= _size(b) + 0.5 or bool((x.get("style") or {}).get("bold")) and not (b.get("style") or {}).get("bold")

    def short(b):
        t = bare(_text(b))
        return len(t) <= PRINTED and "\n" not in b["text"].strip() and not _SENT.search(t)
    seen, found = set(), 0
    for i, y in enumerate(L):
        g = glyph(y)
        if g is None or g not in tops or not head(y) or i in seen:
            continue
        lv = y["level"]
        shut = lambda b: head(b) and (b["level"] < lv or b["level"] == lv and glyph(b) != g)
        a = e = i
        while a > 0 and not shut(L[a - 1]):
            a -= 1
        while e + 1 < len(L) and not shut(L[e + 1]):
            e += 1
        run = [j for j in range(a, e + 1) if glyph(L[j]) == g and abs(_size(L[j]) - _size(y)) < 0.3 and box(L[j]) == box(y)]
        seen.update(run)
        new = [j for j in run if not head(L[j]) and not L[j].get("outline") and not L[j].get("in_cell") and short(L[j]) and holds(j, lv)]
        if new and all(L[j]["level"] == lv for j in run if head(L[j])) and 2 * (len(new) + sum(1 for j in run if head(L[j]))) > len(run):
            for j in new:
                L[j]["hinfo"] = {"src": "bullet", "fam": None, "plain": False, "level": lv}
                L[j].pop("list", None)
                setlv(L[j], lv, "s-sameclass")
            found += len(new)
    return found


def same_number(blocks, box, setlv):
    L = [b for b in blocks if b["t"] != "p" or _text(b) and b.get("role", "paragraph") in ("paragraph", "heading")]
    head = lambda b: b["t"] == "p" and b.get("role") == "heading" and bool(b.get("level"))
    runs, going = [], {}
    for i, b in enumerate(L):
        if b["t"] != "p":
            continue
        k, no = marker(_text(b))
        key = (k, _type(b)[1], box(b)) if no is not None and k[:5] != "annex" and k not in _DIVISION else None
        if head(b):
            for x in [x for x, r in going.items() if x != key and any(head(L[j]) and L[j]["level"] >= b["level"] for j in r)]:
                del going[x]
        if key is None:
            continue
        run = going.get(key)
        if run is None or marker(_text(L[run[-1]]))[1] != no - 1 or not 0.9 < _size(b) / (_size(L[run[-1]]) or 1) < 1.1:
            run = going[key] = []
            runs.append(run)
        run.append(i)
    found = 0
    for run in runs:
        yes = [j for j in run if head(L[j])]
        if len(yes) < 2 or 2 * len(yes) < len(run) or len({L[j]["level"] for j in yes}) > 1:
            continue
        lv = L[yes[0]]["level"]
        for j in run:
            n = L[j + 1] if j + 1 < len(L) else None
            if head(L[j]) or L[j].get("outline") or L[j].get("in_cell") or n is None or j + 1 in run or len(bare(_text(L[j]))) > 3 * PRINTED or _SENT.search(bare(_text(L[j]))):
                continue
            if head(n) and n["level"] <= lv:
                k, top = marker(_text(n)), n["level"]
                if k[1] != 1:
                    continue
                for e in range(j + 1, len(L)):
                    if head(L[e]):
                        if e in run or L[e]["level"] < top or L[e]["level"] == top and marker(_text(L[e]))[0] != k[0]:
                            break
                        setlv(L[e], L[e]["level"] + lv + 1 - top, "s-samenumber")
            L[j]["hinfo"] = {"src": "bullet", "fam": None, "plain": False, "level": lv}
            L[j].pop("list", None)
            setlv(L[j], lv, "s-samenumber")
            found += 1
    return found


def raised(blocks, bullet, tops, setlv):
    L = [b for b in blocks if b["t"] != "p" or _text(b) and b.get("role", "paragraph") in ("paragraph", "heading")]
    ranks, at, new = marker_ranks(L, bullet), {}, set()
    head = lambda b: b["t"] == "p" and b.get("role") == "heading" and bool(b.get("level"))
    bold = lambda b: bool((b.get("style") or {}).get("bold"))
    mark = [m.group(1) if m else None for m in (bullet.match(_text(b)) if b["t"] == "p" else None for b in L)]
    for i, g in enumerate(mark):
        if g is not None and g not in tops and g not in "-*\u203b":
            at.setdefault(g, []).append(i)
    for g, lines in at.items():
        thin = [_size(L[i]) for i in lines if not bold(L[i])]
        for i in lines if len(thin) > 1 else ():
            b, t, low = L[i], bullet.sub("", _text(L[i]), count=1).strip(), mark[i + 1] if i + 1 < len(L) else None
            if head(b) or b.get("in_cell") or not bold(b) or _size(b) < max(thin) + 0.3 or 2 * len(t) > PRINTED or _SENT.search(t) or re.search(r"^\W|[:\uff1a]", t) or \
                    low is None or low in tops or ranks[low] <= ranks[g]:
                continue
            over = next((x for x in reversed(L[:i]) if head(x) and id(x) not in new and _size(x) >= _size(b)), None)
            if over is None:
                continue
            lv = over["level"] + 1
            for e in range(i + 1, len(L)):
                if mark[e] == g or head(L[e]) and (L[e]["level"] < lv or _size(L[e]) >= _size(b)):
                    break
                if head(L[e]):
                    setlv(L[e], L[e]["level"] + 1, "s-raised")
            b["hinfo"] = {"src": "bullet", "fam": None, "plain": False, "level": lv}
            b.pop("list", None)
            setlv(b, lv, "s-raised")
            new.add(id(b))
    return len(new)
