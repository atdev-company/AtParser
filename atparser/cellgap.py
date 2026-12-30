"""Tells whether neighbouring cells read as one line of text or as separate columns."""
import re
import unicodedata

TIGHT = 1.05
FULL = -1.0


def one_text(pairs):
    near = full = 0
    for L, R in pairs:
        g = L.get("gapr")
        if L.get("tint") != R.get("tint") or g is not None and g > TIGHT:
            return False
        if g is None:
            continue
        if g == FULL or len(_lines(L)) != len(_lines(R)):
            full += 1
        else:
            near += 1
    if not near and not full:
        return None
    return near > 0 and near >= full


def _lines(cell):
    return [k for k in cell["kids"] if (k.get("text") or "").strip()]


def join_lines(cells):
    ks = [x for x in (_lines(c) for c in cells) if x]
    if len(ks) < 2 or len(ks[0]) < 2 or any(len(x) != len(ks[0]) for x in ks) or any(k.get("t") != "p" for x in ks for k in x):
        return None
    return [dict(row[0], text=" ".join(k["text"].strip() for k in row)) for row in zip(*ks)]


def _wide(ch, _c={}):
    r = _c.get(ch)
    if r is None:
        r = _c[ch] = unicodedata.east_asian_width(ch) in "WFA"
    return r


def ink(segs):
    lines, cur, size = [], [0.0, 0.0, 0.0], 0.0
    for text, pt, ratio, spc in segs:
        em = (pt or 10.0) * 100.0
        for ch in text:
            if ch == "\t":
                return None
            if ch == "\n":
                lines.append(cur)
                cur = [0.0, 0.0, 0.0]
                continue
            w = em * (ratio or 100) / 100.0 * ((1.0 if _wide(ch) else 0.5) + (spc or 0) / 100.0)
            if ch.isspace():
                cur[2 if cur[1] else 0] += w
            else:
                cur[1] += cur[2] + w
                cur[2] = 0.0
                size = max(size, em)
    lines.append(cur)
    lines = [x for x in lines if x[1] > 0]
    if not lines:
        return None
    return tuple(max(lines, key=lambda x: x[1])) + (size,)


def sides(cell, segs_of, unit=1.0):
    res = None
    pad = cell.get("pad") or (0, 0)
    for k in cell["kids"]:
        pi = k.get("pinfo")
        if k.get("t") != "p" or not pi:
            return None
        m = ink(segs_of(pi))
        if m is None:
            if (k.get("text") or "").strip():
                return None
            continue
        before, w, after, size = m
        left, right = pad[0] + pi.get("left", 0) * unit, pad[1] + pi.get("right", 0) * unit
        free = cell["w"] - left - right - before - w - after
        al = pi.get("align", "")
        full = free < 0 or al in ("DISTRIBUTE", "DISTRIBUTE_SPACE", "DIVIDE")
        f = 1.0 if al == "RIGHT" else 0.5 if al == "CENTER" else 0.0
        lb, rb = (left, right) if full else (left + before + free * f, right + after + free * (1.0 - f))
        res = (lb, rb, size, full) if res is None else (min(res[0], lb), min(res[1], rb), max(res[2], size), res[3] or full)
    return res


def share_edges(grid):
    occ = {}
    for row in grid:
        for c in row:
            for a in range(c["rs"]):
                for b in range(c["cs"]):
                    occ[(c["r"] + a, c["c"] + b)] = c
    new = {}
    for (r, c), x in occ.items():
        for y, i, k in ((occ.get((r, c + 1)), 1, 0), (occ.get((r + 1, c)), 3, 2)):
            if y is None or y is x or x.get("bv") is None or y.get("bv") is None or x["bv"][i] == y["bv"][k]:
                continue
            for z, e in ((x, i), (y, k)):
                new.setdefault(id(z), (z, list(z["bv"])))[1][e] = True
    for z, bv in new.values():
        z["bv"] = tuple(bv)


def too_narrow(cells, nrows):
    return all(0 < (c.get("w") or 0) < 1000 for c in cells) and sum(c.get("rs", 1) for c in cells) >= max(2, nrows // 3)


def mark(grid, segs_of, unit=1.0):
    for row in grid:
        for L, R in zip(row, row[1:]):
            a, b = L.get("bv"), R.get("bv")
            if a is None or b is None or a[1] or b[0] or L["c"] + L["cs"] != R["c"] or not L.get("w") or not R.get("w"):
                continue
            x, y = sides(L, segs_of, unit), sides(R, segs_of, unit)
            if x and y:
                L["gapr"] = FULL if x[3] or y[3] else max(0.0, x[1] + y[0]) / max(x[2], y[2])


_AMOUNT = re.compile(r"[△▲▽▼+\-−–]?\s*\d[\d,.]*\s*(?:%p?|p)?")
_BRACKETED = re.compile(r"\(.*\)|\[.*\]|[-−–―]")
_ITEM = re.compile(r"[\u2460-\u24ff\u2776-\u2793]|[^\w\s(\[<{〈《「『【'\"‘“△▲▽▼+\-−–]|\(?[0-9가-하a-z][.)]\s")


def own_rows(rows, ncols):
    occ = {}
    for row in rows:
        for c in row:
            for a in range(c["rs"]):
                for b in range(c["cs"]):
                    occ[(c["r"] + a, c["c"] + b)] = c
    text = {}

    def tx(c):
        t = text.get(id(c))
        if t is None:
            t = text[id(c)] = " ".join((k.get("text") or "").strip() for k in c["kids"]).strip()
        return t
    res = {}
    for r in range(1, len(rows)):
        pairs, left, right, seen = [], 0, 0, set()
        for j in range(ncols):
            U, D = occ.get((r - 1, j)), occ.get((r, j))
            if U is None or D is None or (id(U), id(D)) in seen:
                continue
            seen.add((id(U), id(D)))
            if U is D:
                left, right = left + (not pairs), right + bool(pairs)
            elif U["bv"][3] or D["bv"][2]:
                break
            else:
                pairs.append((tx(U), tx(D), j, U["bv"][0] and U["bv"][1] and D["bv"][0] and D["bv"][1]))
        else:
            both = [p for p in pairs if p[0] and p[1]]
            low = [p for p in pairs if p[1]]
            if len(both) < 2 or right >= len(pairs) or all(_BRACKETED.fullmatch(p[1]) for p in low) or all(_ITEM.match(p[1]) for p in low):
                continue
            amounts = any(_AMOUNT.fullmatch(p[0]) and _AMOUNT.fullmatch(p[1]) for p in both)
            if (left and _AMOUNT.fullmatch(low[0][1]) or not pairs[0][1] and not amounts) and all(p[3] for p in both):
                continue
            res[r] = low[0][2]
    return res
