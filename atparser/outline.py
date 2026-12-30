"""Repairs outlines with inconsistent levels."""
import re
from collections import Counter

from .lookrank import family
from .trace import fire

_USUAL = re.compile(r"(?i)^\W*(?:table of )?(?:contents?|introduction|background|summary|executive summary|foreword|preface|abstract|overview|purpose|scope|aims?|definitions?|"
                    r"acknowledge?ments?|references|appendix|annex|schedule|notes?|cynnwys|cyflwyniad|cefndir|crynodeb|rhagair|목\s*차|차\s*례|개\s*요|머리말|서\s*론|배\s*경)\b.{0,14}$")
_WORDNO = re.compile(r"(?i)^\W*(?:part|section|chapter|volume|module|unit|step|stage|phase)\s+(\d{1,3})\b")
_DECNO = re.compile(r"^\s*\[?(\d{1,3})[.)\]]?\s")


def _size(b):
    return float((b.get("style") or {}).get("size") or 0)


def _title(paras, heads):
    lv = [b["level"] for b in heads]
    top = min(lv)
    k = lv.index(top)
    if not 1 <= k <= 4 or lv.count(top) < 2 and not _USUAL.match((heads[k].get("text") or "").strip()):
        return None
    first, section, seen = heads[0], heads[k], False
    for b in paras:
        if b is first:
            break
        if b.get("role") != "heading" and not b.get("in_cell") and len((b.get("text") or "").strip()) > 80:
            return None
    for b in paras:
        if b is section:
            break
        seen = seen or b is first
        if seen and k > 1 and b.get("role") != "heading" and not b.get("in_cell") and len((b.get("text") or "").strip()) > 80:
            return None
    at = max(range(k), key=lambda i: (_size(heads[i]), -i))
    t = (heads[at].get("text") or "").strip()
    if _USUAL.match(t) or family(t) or t.endswith((":", ".")) or len(t) < 4:
        return None
    if _size(heads[at]) and _size(section) and _size(heads[at]) < _size(section) - 0.4:
        return None
    return at, k


def _series(heads):
    out = []
    for rx, kind in ((_WORDNO, "w"), (_DECNO, "dec")):
        s = {}
        for i, b in enumerate(heads):
            t = b.get("text") or ""
            m = rx.match(t + " ")
            f = family(t) if m else None
            if f and f[0] == kind and (kind == "w" or f[1] == 0):
                s.setdefault(f, []).append((i, int(m.group(1))))
        for v in s.values():
            no = [n for _, n in v]
            if len(v) >= 3 and all(a < b <= a + 3 for a, b in zip(no, no[1:])) and no[0] <= 2:
                out.append(v)
    return out


def repair(paras, cfg, on):
    heads = [b for b in paras if b.get("role") == "heading" and b.get("level") and (b.get("text") or "").strip()]
    if len(heads) < 3:
        return
    if on("numpeers"):
        for v in _series(heads):
            lv = Counter(heads[i]["level"] for i, _ in v)
            if len(lv) < 2:
                continue
            want = heads[v[0][0]]["level"]
            if lv[want] < 2 and want != min(lv):
                want = max(lv.items(), key=lambda x: (x[1], -x[0]))[0]
            for i, _ in v:
                old = heads[i]["level"]
                if old == want:
                    continue
                j = i + 1
                while j < len(heads) and heads[j]["level"] > old and j not in {x for x, _ in v}:
                    heads[j]["level"] = max(want + 1, min(6, heads[j]["level"] + want - old))
                    j += 1
                fire("s-numpeers", (heads[i].get("text") or "")[:60], before=old, after=want)
                heads[i]["level"] = want
    if on("titledeep"):
        found = _title(paras, heads)
        if found:
            at, k = found
            shift = 2 - min(b["level"] for b in heads[k:])
            fire("s-titledeep", (heads[at].get("text") or "")[:60], before=heads[at]["level"], after=1)
            for i, b in enumerate(heads):
                b["level"] = 1 if i == at else 2 if i < k else max(2, min(6, b["level"] + shift))
