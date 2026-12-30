"""Finds cover pages and contents pages of HWP and HWPX documents."""
import re

from . import hwpletter
from .trace import fire

TOC_LABEL = re.compile(r"[\s<\u3008\u300a\[\u3010\u25a1\u25a0\u25cb\u25cf\u25c6\u25c7]*(?:\ubaa9\s*\ucc28|\ucc28\s*\ub840|\uc21c\s*\uc11c|contents)[\s>\u3009\u300b\]\u3011]*", re.I)
_TAIL = re.compile(r"(?:[\s.\u00b7\u2026\u22ef\u2024\u2025\u30fb-]{2,}|\s)-?\s*\d{1,3}\s*-?\s*$")
_ANNEX = re.compile(r"\W{0,2}\s*(?:\ubd99\s?\uc784|\ubcc4\s?\ucca8|\ubcc4\s?\uc9c0|\ucc38\s?\uace0|\ucca8\s?\ubd80|\ubd80\s?\ub85d)")
_NUMBERED = re.compile(r"(?:\d{1,2}|[\uac00-\ud558]|[IVX]{1,4})\s*[.)]|[\u2160-\u216b\u2460-\u2473\u2776-\u2793\U000f02b1-\U000f02c4\u25a1\u25a0\u25cb\u25cf\u25c6\u25c7]|\uc81c\s*\d+\s*[\uc7a5\uc808\ud3b8\uc870]")


_DATE = re.compile(r"\W{0,3}(?:19|20)\d\d\s*(?:[.\u2024\u00b7/-]|\ub144)\s*(?:\d{1,2}\s*(?:[.\u2024\u00b7/-]|\uc6d4)?)?\s*(?:\d{1,2}\s*(?:\.|\uc77c)?)?\s*(?:\(.\))?\W{0,3}")


def _norm(t):
    return re.sub(r"[\W_]+", "", t).lower()


def _lines(blocks):
    out = []

    def walk(bl, page, tab):
        for b in bl:
            pg = b.get("page") if b.get("page") is not None else page
            if b["t"] == "p":
                if (b.get("text") or "").strip() and b.get("role", "paragraph") not in ("header", "footer", "comment", "note"):
                    out.append((b, pg, tab))
            elif b["t"] == "box":
                walk(b.get("kids") or [], pg, tab)
            elif b["t"] == "table":
                for row in b["rows"]:
                    for c in row:
                        walk(c.get("kids") or [], pg, True)
    walk(blocks, None, False)
    return out


def _names_page(line):
    p, _, tab = line
    s = " ".join(p["text"].split())
    cut = _TAIL.sub("", s)
    return not tab and len(s) <= 90 and cut != s and len(_norm(cut)) >= 2


def contents(lines):
    keys = [_norm(b["text"]) for b, _, _ in lines]
    last = {k: i for i, k in enumerate(keys) if k}
    for i, (b, page, tab) in enumerate(lines):
        if tab or not TOC_LABEL.fullmatch(b["text"].strip()):
            continue
        run, seen = [], set()
        for j in range(i + 1, len(lines)):
            p, pg, t = lines[j]
            s = " ".join(p["text"].split())
            cut = _TAIL.sub("", s)
            named = cut != s and len(_norm(cut)) >= 2
            key = _norm(cut) if named else keys[j]
            over = any(_names_page(x) for x in lines[j + 1:j + 3] if x[1] == pg)
            if t or len(s) > 90 or not (named or over or last.get(key, -1) > j):
                break
            if not named and (key in seen or not over and run and pg is not None and page is not None and pg != page):
                break
            run.append(p)
            seen.add(key)
            page = pg
        if len(run) >= 2:
            for p in run:
                p["_toctab"] = p["toc_line"] = True
                fire("s-hwptoc", " ".join(p["text"].split())[:80])


def covers(lines, body):
    pages = {}
    for b, pg, tab in lines:
        if pg is not None:
            pages.setdefault(pg, []).append(b)
    for pg in sorted(pages):
        ls = pages[pg]
        size = lambda b: (b.get("style") or {}).get("size") or body
        text = lambda b: " ".join(b["text"].split())
        free = [b for b in ls if not _ANNEX.match(b["text"]) and not _NUMBERED.match(b["text"].strip()) and not TOC_LABEL.fullmatch(b["text"].strip())]
        if len(ls) > 12 or len(free) < 2 or any(len(text(b)) > 80 for b in ls) or max(size(b) for b in free) < 1.6 * body or \
                any(b.get("toc_line") for b in ls) or sum(1 for b in ls if size(b) <= 1.05 * body) * 2 >= len(ls):
            continue
        day = next((i for i, b in enumerate(free) if _DATE.fullmatch(text(b))), None)
        zone = free[:day] if day and max(size(b) for b in free[:day]) >= 1.4 * body else free
        top = max(size(b) for b in zone)
        at = next(i for i, b in enumerate(zone) if size(b) == top)
        for i, b in enumerate(free):
            if (i >= len(zone) or size(b) < (0.8 * top if i < at or day else top - 0.5)) and not b.get("outline"):
                b["_cover"] = True
                fire("s-hwpcover", text(b)[:80], size=size(b), title=top)


def subtitles(cands, seq, box_of, body):
    from .hwplevel import marker
    if len(cands) < 2:
        return []
    top, have = cands[0], {id(c) for c in cands}
    size = lambda b: (b.get("style") or {}).get("size") or body
    face = lambda b: (size(b), bool((b.get("style") or {}).get("bold")), (b.get("style") or {}).get("font"))
    look = lambda b: (marker(b.get("text"))[0], id(b) in box_of, face(b), (b.get("pinfo") or {}).get("align"))
    middle = lambda b: (b.get("pinfo") or {}).get("align") in ("CENTER", "RIGHT")
    whole = lambda b: " ".join(b["text"].split())[-1:] in ">\u3009\uff1e\u300b\u226b]\uff3d\u3011"
    at = next((i for i, b in enumerate(seq) if b is top), None)
    box = box_of.get(id(top))
    page = top.get("page") if box is None or top.get("page") is not None else box.get("page")
    if at is None or not (marker(top["text"])[0] is None or marker(top["text"])[0] in "<[" and not whole(top)) or not (middle(top) or box is not None) or size(top) < 1.15 * body:
        return []
    out, wait = [], []
    for b in seq[at + 1:]:
        if b["t"] != "p":
            break
        t = " ".join((b.get("text") or "").split())
        if not t:
            continue
        own = box_of.get(id(b))
        inside = own is not None and own is box
        if not inside and (own is not None or b.get("page") != page) or TOC_LABEL.fullmatch(t) or b.get("_tabtitle"):
            break
        if id(b) in have:
            if size(b) >= size(top) or marker(t)[0] not in ((None, "\u25c7", "\u25c6") if inside else (None,)) or b.get("outline"):
                break
            wait.append(b)
            if inside or middle(b):
                if all(inside or face(x) == face(b) for x in wait):
                    out += wait
                wait = []
        elif not (inside or middle(b)) or len(t) > 100:
            break
    ids = {id(b) for b in out}
    others = {look(c) for c in cands[1:] if id(c) not in ids}
    return [b for b in out if look(b) not in others]


def mark(blocks, body, letters=False):
    lines = _lines(blocks)
    if letters:
        hwpletter.mark(lines)
    contents(lines)
    covers(lines, body)
    return blocks
