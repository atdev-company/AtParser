"""Assigns heading levels in HWP and HWPX documents."""
import re

from . import hncsym
from .hwpfront import TOC_LABEL

_ANNEX = re.compile(r"[<\u3008\u300a\[\u3010(]?\s*(?:\ubd99\s?\uc784|\ubcc4\s?\ucca8|\ubcc4\s?\uc9c0|\ucc38\s?\uace0|\ucca8\s?\ubd80|\ubd80\s?\ub85d|\ubcc4\s?\ud45c)\s*(?:\uc790\ub8cc)?\s*(\d{0,2})(?=[\s\]>\u3011:.)-]|$)")
_FAMS = [(n, re.compile(r)) for n, r in (
    ("part", r"\uc81c\s*(\d+)\s*\ud3b8"), ("chapter", r"\uc81c\s*(\d+)\s*\uc7a5"), ("section", r"\uc81c\s*(\d+)\s*\uc808"), ("article", r"\uc81c\s*(\d+)\s*\uc870"),
    ("1.1.1", r"\d{1,2}\.\d{1,2}\.(\d{1,2})\.?(?=\s)"), ("1.1", r"\d{1,2}\.(\d{1,2})\.?(?=\s)"), ("1.", r"(\d{1,2})\.(?!\d)"), ("1)", r"(\d{1,2})\)"), ("(1)", r"\((\d{1,2})\)"),
    ("1", r"(\d{1,2})(?=\s+\S)(?!\s*(?:(?:\uc6d4|\uc77c|\ub144|\uac1c|\uba85)(?=[\s,.)~\u223c-]|$)|%))"), ("ga.", r"([\uac00-\ud7a3])\.(?=\s)"), ("ga)", r"([\uac00-\ud7a3])\)"), ("(ga)", r"\(([\uac00-\ud7a3])\)"),
    ("rom", r"([\u2160-\u2169])"), ("ROM", r"([IVX]{1,4})\.(?=\s)"), ("\u2460", r"([\u2460-\u2473])"), ("\u2776", r"([\u2776-\u277f])"), ("\u2780", r"([\u2780-\u2789])"),
    ("\u278a", r"([\u278a-\u2793])"), ("hnc", r"([\U000f02b1-\U000f02c4])"),
    ("ga", r"([\uac00-\ud7a3])(?=\s+[^\W\d_]{2})"))]
_KO = "\uac00\ub098\ub2e4\ub77c\ub9c8\ubc14\uc0ac\uc544\uc790\ucc28\uce74\ud0c0\ud30c\ud558"
_ROM = {"I": 1, "II": 2, "III": 3, "IV": 4, "V": 5, "VI": 6, "VII": 7, "VIII": 8, "IX": 9, "X": 10, "XI": 11, "XII": 12}
_BRACKET = re.compile(r"([<\u3008\uff1c\u300a\u226a\[\uff3b\u3010])")


def marker(text):
    t = " ".join((text or "").split())
    m = _ANNEX.match(t)
    if m:
        return "annex" if t[0].isalnum() else "annex<", int(m.group(1)) if m.group(1) else None
    for n, rx in _FAMS:
        m = rx.match(t)
        if not m:
            continue
        g = m.group(1)
        if g.isascii() and g.isdigit():
            return n, int(g)
        if g in _ROM:
            return n, _ROM[g]
        if len(g) == 1 and "\uac00" <= g <= "\ud7a3":
            if g not in _KO:
                continue
            return n, _KO.index(g) + 1
        base = {"rom": 0x2160, "\u2460": 0x2460, "\u2776": 0x2776, "\u2780": 0x2780, "\u278a": 0x278a, "hnc": 0xf02b1}.get(n)
        if base is not None:
            return n, ord(g) - base + 1
    t = hncsym.text(t[:1]) + t[1:]
    m = _BRACKET.match(t)
    if m:
        return "<" if m.group(1) in "<\u3008\uff1c\u300a\u226a" else "[", None
    if t and not t[0].isalnum() and t[0] not in "\"'\u2018\u2019\u201c\u201d(\uff62\u300c\u300e":
        return t[0], None
    return None, None


def section_number(text):
    f, n = marker(text)
    return n is not None and f not in ("1", "ga", "annex", "annex<")


def kind(b):
    s = b.get("style") or {}
    if not s.get("size"):
        return None
    word = label(b.get("text"))
    fam = marker(b.get("text"))[0] or (word and "#" + word[0])
    return fam, round(s["size"] * 2), bool(s.get("bold")), bool(s.get("italic")), s.get("font")


def _number(b):
    return marker(b.get("text"))[1] or (label(b.get("text")) or (None, None))[1]


def _goes_on(a, b):
    x, y = _number(a), _number(b)
    return x is None or y is None or y > x


def _size(b):
    return (b.get("style") or {}).get("size") or 0


def _larger(a, b):
    return _size(a) > 1.1 * _size(b)


def rule_samelook(heads, setlv):
    n, opened, before = len(heads), [], {}
    for i, b in enumerate(heads):
        lv = b["level"]
        while opened and opened[-1]["level"] >= lv:
            opened.pop()
        k = kind(b)
        annex = k is not None and (k[0] or "")[:5] == "annex"
        p = before.get(lv)
        if k is not None and not (p is not None and kind(p) == k and _number(p) is not None and _goes_on(p, b)):
            for j in range(len(opened) - 1, -1, -1):
                a = opened[j]
                ka = kind(a)
                if ka == k and _goes_on(a, b):
                    if any(_larger(x, a) for x in opened[j + 1:]):
                        break
                    up, e = lv - a["level"], i + 1
                    while e < n and heads[e]["level"] > lv:
                        e += 1
                    for x in heads[i:e]:
                        setlv(x, x["level"] - up, "s-samelook")
                    del opened[j:]
                    break
                if ka is not None and (ka[0] or "")[:5] == "annex" and not annex:
                    break
        opened.append(b)
        before = {l: x for l, x in before.items() if l <= b["level"]}
        before[b["level"]] = b


def rule_contents(heads, setlv):
    for i, b in enumerate(heads):
        if not TOC_LABEL.fullmatch((b.get("text") or "").strip()):
            continue
        run = []
        for x in heads[i + 1:]:
            if x["level"] <= b["level"]:
                break
            run.append(x)
        if run:
            up = min(x["level"] for x in run) - b["level"]
            for x in run:
                setlv(x, x["level"] - up, "s-tocsib")


def _came_first(heads, kinds, i, y):
    seen = False
    for j in range(i - 1, -1, -1):
        if heads[j]["level"] < heads[i]["level"] and kinds[j] != y:
            break
        if kinds[j] == y:
            seen = True
        elif kinds[j] == kinds[i]:
            seen = False
        if heads[j]["level"] < heads[i]["level"]:
            break
    return seen


def rule_holds(heads, blocks, setlv):
    prev, ids = None, {id(b): i for i, b in enumerate(heads)}
    kinds = [kind(b) for b in heads]
    direct, pairs = set(), set()
    for b in blocks:
        if b["t"] == "p" and (not (b.get("text") or "").strip() or b.get("role") in ("header", "footer", "comment", "note")):
            continue
        i = ids.get(id(b))
        if i is not None and prev is not None and i == prev + 1:
            x, y = kinds[prev], kinds[i]
            if x is not None and y is not None and x != y and x[0] is not None and (y[0] is not None or _number(heads[prev]) is not None) and (y[0] or "")[:5] != "annex" and not _larger(b, heads[prev]) and \
                    not TOC_LABEL.fullmatch(heads[prev]["text"].strip()) and (y, x) not in pairs and not _came_first(heads, kinds, prev, y):
                direct.add(prev)
                pairs.add((x, y))
        prev = i
    n, beside = len(heads), {}
    for i, a in enumerate(heads):
        lv, ka = a["level"], kinds[i]
        beside = {l: k for l, k in beside.items() if l <= lv}
        held = i + 1 < n and heads[i + 1]["level"] in (lv, lv + 1) and (i in direct or (ka, kinds[i + 1]) in pairs)
        if held:
            kb, down, j = kinds[i + 1], heads[i + 1]["level"] == lv, i + 1
            while j < n:
                x, kx = heads[j], kinds[j]
                if x["level"] < lv or kx == ka or kx is not None and (kx[0] or "")[:5] == "annex" or x["level"] == lv and kx != kb and (not down or kx in beside.get(lv, ())):
                    break
                if x["level"] == lv or down:
                    e = j + 1
                    while not down and e < n and heads[e]["level"] > lv:
                        e += 1
                    for y in heads[j:e]:
                        setlv(y, y["level"] + 1, "s-holds")
                    j = e
                else:
                    j += 1
        beside.setdefault(lv, set()).add(ka)


def rule_nextnumber(heads, setlv):
    last = {}
    for i, b in enumerate(heads):
        k, num = kind(b), _number(b)
        if k is None or num is None:
            continue
        j, lv = last.get(k), b["level"]
        if j is not None and _number(heads[j]) == num - 1 and heads[j]["level"] > lv and all(x["level"] >= heads[j]["level"] for x in heads[j + 1:i]):
            down, e, above = heads[j]["level"] - lv, i + 1, {}
            for x in heads[:j]:
                above = {l: v for l, v in above.items() if l < x["level"]}
                above[x["level"]] = kind(x)
            while e < len(heads) and heads[e]["level"] > lv and above.get(heads[e]["level"], 0) != kind(heads[e]):
                e += 1
            for x in heads[i:e]:
                setlv(x, x["level"] + down, "s-nextnumber")
        elif j is not None and _number(heads[j]) == num - 1 and heads[j]["level"] < lv and all(x["level"] >= heads[j]["level"] for x in heads[j + 1:i]):
            _shift(heads, i, heads[j]["level"] - lv, setlv)
        elif j is not None and _number(heads[j]) == num - 2 and heads[j]["level"] == lv and k[0]:
            m = [q for q in range(j + 1, i) if marker(heads[q].get("text")) == (k[0], num - 1)]
            if len(m) == 1 and heads[m[0]]["level"] != lv and all(x["level"] >= lv for x in heads[j + 1:m[0]]) and \
                    all(x["level"] > min(lv, heads[m[0]]["level"]) for x in heads[m[0] + 1:i]):
                _shift(heads[:i], m[0], lv - heads[m[0]]["level"], setlv)
        last[k] = i


def _shift(heads, i, by, setlv):
    e, lv = i + 1, heads[i]["level"]
    while e < len(heads) and heads[e]["level"] > lv:
        e += 1
    for x in heads[i:e]:
        setlv(x, x["level"] + by, "s-nextnumber")


_LABEL = re.compile(r"[<\u3008\u300a\[\u3010(]?\s*((?:[^\W\d_]+\s?){1,3}?)\s*(\d{1,2})(?!\d)(?=[\s\]>\u3009\u300b\u3011:.)-]|\ud638|$)")


def label(text):
    t = " ".join((text or "").split())
    m = _LABEL.match(t)
    fam = marker(t)[0]
    if not m or fam and fam[:5] != "annex" and fam not in "<[":
        return None
    word = "".join(m.group(1).split())
    return (word, int(m.group(2))) if len(word) >= 2 else None


def rule_labels(heads, setlv):
    last = {}
    for i, b in enumerate(heads):
        k = label(b.get("text"))
        if k is None:
            continue
        j, lv = last.get(k[0]), b["level"]
        if j is not None and label(heads[j]["text"])[1] == k[1] - 1 and heads[j]["level"] < lv:
            up, e = lv - heads[j]["level"], i + 1
            while e < len(heads) and heads[e]["level"] > lv:
                e += 1
            for x in heads[i:e]:
                setlv(x, x["level"] - up, "s-labels")
        last[k[0]] = i


_UNIT = re.compile(r"[(\[<\uff08\u3010].{1,40}[)\]>\uff09\u3011]")


def rule_tablenames(heads, blocks, setlv):
    at, over, prev = {id(b): i for i, b in enumerate(heads)}, [], None
    for b in blocks:
        t = " ".join((b.get("text") or "").split()) if b["t"] == "p" else ""
        if b["t"] == "p" and (not t or b.get("role") in ("header", "footer", "comment", "note") or prev is not None and id(b) not in at and _UNIT.fullmatch(t)):
            continue
        if b["t"] in ("table", "multi", "figure") and prev is not None:
            over.append(prev)
        prev = at.get(id(b))
    size = lambda b: (b.get("style") or {}).get("size") or 0
    for i in over:
        a = heads[i]
        k, no = marker(a.get("text"))
        if i + 1 == len(heads) or no is not None or k not in (None, "<", "[") or a.get("_tabtitle") or not size(a) or size(heads[i + 1]) < size(a) + 0.4:
            continue
        up, e = heads[i + 1]["level"] - a["level"], i + 1
        while up > 0 and e < len(heads) and heads[e]["level"] > a["level"]:
            setlv(heads[e], max(a["level"], heads[e]["level"] - up), "s-tablename")
            e += 1


def settle(heads, blocks, setlv):
    from .structure import hconv
    rule_contents(heads, setlv)
    for _ in range(4):
        old = [b["level"] for b in heads]
        rule_holds(heads, blocks, setlv)
        rule_samelook(heads, setlv)
        if hconv(None, "tabnames"):
            rule_tablenames(heads, blocks, setlv)
        if hconv(None, "nextnumber"):
            rule_nextnumber(heads, setlv)
        if hconv(None, "labelrow"):
            rule_labels(heads, setlv)
        if old == [b["level"] for b in heads]:
            break


def rule_titlebox(heads, setlv):
    t = next((i for i, b in enumerate(heads[:3]) if b.get("_tabtitle")), None)
    if t is None:
        return
    for b in heads[:t]:
        if b["level"] == 1:
            setlv(b, 2, "s-titlebox")
    if heads[t]["level"] != 1:
        up = heads[t]["level"] - 1
        for b in heads[t + 1:]:
            if b["level"] <= up + 1:
                break
            setlv(b, b["level"] - up, "s-titlebox")
        setlv(heads[t], 1, "s-titlebox")
    first = next((i for i in range(t + 1, len(heads)) if heads[i]["level"] == 1), len(heads))
    for b in heads[first:]:
        setlv(b, b["level"] + 1, "s-titlebox")


_ANNEX_ALONE = re.compile(r"[<\u3008\u300a\[\u3010(]\s*[^<>\u3008\u3009\u300a\u300b\[\]\u3010\u3011()]{1,12}[>\u3009\u300b\]\u3011)]")


def rule_lastannex(heads, blocks, setlv):
    page, opens = None, set()
    for b in blocks:
        if b["t"] == "p" and not (b.get("text") or "").strip() or b.get("role") in ("header", "footer", "comment", "note"):
            continue
        if b.get("page") is not None:
            if page is not None and b["page"] > page:
                opens.add(id(b))
            page = b["page"]
    fam = [(marker(b.get("text"))[0] or "") for b in heads]
    is_annex = [f == "annex" or f == "annex<" and bool(_ANNEX_ALONE.match(b["text"].strip())) for f, b in zip(fam, heads)]
    last = None
    for a, b in zip(is_annex, heads):
        if a:
            m = marker(b["text"])[1]
            if last and m is not None and marker(last["text"])[1] == m - 1 and last["level"] == b["level"] and id(last) not in opens:
                opens.discard(id(b))
            last = b
    ends = [i for i, b in enumerate(heads) if b["level"] == 1] + [len(heads)]
    for top, end in zip(ends, ends[1:]):
        for i in range(end - 1, top, -1):
            lv = heads[i]["level"]
            if not is_annex[i] or lv > 2 and id(heads[i]) not in opens:
                continue
            if any(b["level"] <= lv for b in heads[i + 1:end]):
                break
            if lv > 2:
                for b in heads[i:end]:
                    setlv(b, b["level"] - lv + 2, "s-lastannex")
            end = i
