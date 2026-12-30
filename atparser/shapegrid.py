"""Recovers tables drawn with shapes."""
def grid_table(items, tol, long_pairs=False, cells=None):
    res = _grid(items, tol, 90, cells)
    if res is None and long_pairs:
        res = _grid(items, tol, 400, cells)
    return res


def _grid(items, tol, maxlen, cells=None):
    def ok(it):
        bb, kind, bl = it
        if not bb or bb[2] <= 0 or bb[3] <= 0:
            return False
        return kind == "text" and bl and len(bl) <= 3 and all(b.get("t", "p") == "p" for b in bl) and \
            sum(len(b.get("text", "")) for b in bl) <= maxlen and (maxlen > 90 or not any(b.get("list") for b in bl))
    cand = [it for it in items if ok(it)]
    if len(cand) < 6:
        return None
    rows = []
    for it in sorted(cand, key=lambda i: (i[0][1], i[0][0])):
        for r in rows:
            if abs(it[0][1] - r[0][0][1]) <= 0.35 * min(it[0][3], r[0][0][3]):
                r.append(it)
                break
        else:
            rows.append([it])
    for r in rows:
        r.sort(key=lambda i: i[0][0])
    best = None
    i = 0
    while i < len(rows):
        n = len(rows[i])
        j = i
        while j + 1 < len(rows) and len(rows[j + 1]) == n:
            j += 1
        grid = rows[i:j + 1]
        if n >= 2 and len(grid) >= 3 and all(abs(r[c][0][0] - grid[0][c][0][0]) <= tol for r in grid for c in range(n)) and \
                (maxlen <= 90 or (n == 2 and all(abs(r[0][0][1] - r[1][0][1]) <= 0.1 * r[0][0][3] and abs(r[0][0][3] - r[1][0][3]) <= 0.15 * r[0][0][3] and
                                                  abs(r[0][0][2] - grid[0][0][0][2]) <= tol for r in grid))) and \
                all(grid[k][0][0][1] + grid[k][0][0][3] * 0.5 < grid[k + 1][0][0][1] + grid[k + 1][0][0][3] for k in range(len(grid) - 1)):
            if best is None or len(grid) * n > len(best) * len(best[0]):
                best = grid
        i = j + 1
    if best is None:
        return None
    trows, used = [], set()
    if cells is not None:
        cells[:] = [list(r) for r in best]
    for r_i, r in enumerate(best):
        row = []
        for c_i, it in enumerate(r):
            used.add(id(it))
            kids = [dict(b) for b in it[2]]
            for k_ in kids:
                k_.pop("list", None)
            row.append({"r": r_i, "c": c_i, "rs": 1, "cs": 1, "header": False, "kids": kids})
        trows.append(row)
    xs = [it[0] for r in best for it in r]
    x0, y0 = min(b[0] for b in xs), min(b[1] for b in xs)
    x1, y1 = max(b[0] + b[2] for b in xs), max(b[1] + b[3] for b in xs)
    return {"t": "table", "rows": trows, "ncols": len(best[0]), "kind": "native"}, used, [x0, y0, x1 - x0, y1 - y0]


def _runs_on(items, sh, lx, ly, gap):
    ins = {id(it) for _, it in sh if it is not None}
    hs = sorted(b - a for a, b in zip(ly, ly[1:]))
    spans = {(round(bb[0] / gap), round((bb[0] + bb[2]) / gap)) for bb, _ in sh}
    cols = set()
    for it in items:
        bb, kind, bl = it
        if not bb or id(it) in ins or kind != "text" or not (0 <= bb[1] - ly[-1] + gap <= max(hs[len(hs) // 2], hs[-1]) + gap):
            continue
        a, b = bb[0] / gap, (bb[0] + bb[2]) / gap
        if any(abs(a - x) <= 1.5 and abs(b - y) <= 1.5 for x, y in spans):
            cols.add(round(a))
    return len(cols) >= 2


def _second_table(rows, ncols):
    txt = lambda r: [" ".join(" ".join((k.get("text") or "").split()) for k in c["kids"]) for c in r]  # noqa: E731
    for k in range(2, len(rows) - 1):
        if len(rows[k]) == 1 and rows[k][0]["cs"] == ncols and rows[k][0]["kids"]:
            head = txt(rows[k + 1])
            if sum(1 for t in head if t) >= 2 and any(txt(r) == head for r in rows[:k]):
                return k
    return None


def tile_table(items, empties, gap, maxlen=200, strict=False):
    cand = []
    for it in items:
        bb, kind, bl = it
        if not bb or bb[2] <= 0 or bb[3] <= 0 or kind != "text" or not bl:
            continue
        if not all(b.get("t", "p") == "p" for b in bl) or len(bl) > 4 or sum(len(b.get("text", "")) for b in bl) > maxlen:
            continue
        cand.append((bb, it))
    for bb in empties or ():
        if bb and bb[2] > 0 and bb[3] > 0:
            cand.append((bb, None))
    n = len(cand)
    if n < 4:
        return None
    par = list(range(n))

    def find(a):
        while par[a] != a:
            par[a] = par[par[a]]
            a = par[a]
        return a
    for i in range(n):
        a = cand[i][0]
        for j in range(i + 1, n):
            b = cand[j][0]
            dx = max(a[0], b[0]) - min(a[0] + a[2], b[0] + b[2])
            dy = max(a[1], b[1]) - min(a[1] + a[3], b[1] + b[3])
            ox = -dx if dx < 0 else 0
            oy = -dy if dy < 0 else 0
            if (dx <= gap and oy >= 0.3 * min(a[3], b[3])) or (dy <= gap and ox >= 0.3 * min(a[2], b[2])):
                par[find(i)] = find(j)
    comps = {}
    for i in range(n):
        comps.setdefault(find(i), []).append(i)
    best = None
    for idx in comps.values():
        if len(idx) < 4:
            continue
        sh = [cand[i] for i in idx]
        xs = sorted({v for bb, _ in sh for v in (bb[0], bb[0] + bb[2])})
        ys = sorted({v for bb, _ in sh for v in (bb[1], bb[1] + bb[3])})

        def lines(vs):
            out = [[vs[0]]]
            for v in vs[1:]:
                if v - out[-1][-1] <= gap:
                    out[-1].append(v)
                else:
                    out.append([v])
            return [sum(g) / len(g) for g in out]
        lx, ly = lines(xs), lines(ys)
        if len(lx) < 3 or len(ly) < 3:
            continue
        near = lambda ls, v: min(range(len(ls)), key=lambda k: abs(ls[k] - v))  # noqa: E731
        cells, occ, ok = [], {}, True
        for bb, it in sh:
            c0, c1 = near(lx, bb[0]), near(lx, bb[0] + bb[2])
            r0, r1 = near(ly, bb[1]), near(ly, bb[1] + bb[3])
            if c1 <= c0 or r1 <= r0:
                ok = False
                break
            for r in range(r0, r1):
                for c in range(c0, c1):
                    if (r, c) in occ:
                        ok = False
                    occ[(r, c)] = 1
            cells.append((r0, c0, r1 - r0, c1 - c0, it))
        R, C = len(ly) - 1, len(lx) - 1
        if not ok or len(occ) < 0.75 * R * C or sum(1 for x in cells if x[4] is not None) < 3:
            continue
        if strict and (len(occ) < R * C or _runs_on(items, sh, lx, ly, gap)):
            continue
        if best is None or len(occ) > best[0]:
            best = (len(occ), cells, R, C, sh)
    if best is None:
        return None
    _, cells, R, C, sh = best
    rows = [[] for _ in range(R)]
    used = set()
    for r0, c0, rs, cs, it in sorted(cells, key=lambda x: (x[0], x[1])):
        kids = []
        if it is not None:
            used.add(id(it))
            kids = [dict(b) for b in it[2]]
            for k_ in kids:
                k_.pop("list", None)
        rows[r0].append({"r": r0, "c": c0, "rs": rs, "cs": cs, "header": False, "kids": kids})
    for r in range(R):
        have = {(x["r"] + a, x["c"] + b) for rw in rows for x in rw for a in range(x["rs"]) for b in range(x["cs"])}
        for c in range(C):
            if (r, c) not in have:
                rows[r].append({"r": r, "c": c, "rs": 1, "cs": 1, "header": False, "kids": []})
        rows[r].sort(key=lambda x: x["c"])
    cut = _second_table(rows, C) if strict else None
    if cut is not None:
        low = {id(it) for r0, c0, rs, cs, it in cells if r0 >= cut and it is not None}
        y_ = min(bb[1] for bb, it in sh if it is not None and id(it) in low)
        up = tile_table([it for it in items if id(it) not in low], [e for e in empties or () if e[1] + e[3] / 2.0 < y_], gap, maxlen, False)
        if up is not None:
            return up
    bbs = [bb for bb, _ in sh]
    x0, y0 = min(b[0] for b in bbs), min(b[1] for b in bbs)
    x1, y1 = max(b[0] + b[2] for b in bbs), max(b[1] + b[3] for b in bbs)
    return {"t": "table", "rows": rows, "ncols": C, "kind": "native"}, used, [x0, y0, x1 - x0, y1 - y0]


def _face(b):
    st = b.get("style") or {}
    return (round(st.get("size", 0) or 0, 1), bool(st.get("bold")))


def is_card(bl):
    ps = [b for b in bl if b.get("t", "p") == "p" and (b.get("text") or "").strip()]
    if sum(1 for b in ps if b.get("list")) >= 2:
        return True
    if len(ps) < 2 or ps[0].get("list"):
        return False
    (s0, b0), rest = _face(ps[0]), [_face(b) for b in ps[1:]]
    return all((b0 and not b1 and s0 >= s1) or (s0 >= 1.3 * s1 > 0 and b0 >= b1) for s1, b1 in rest)


def _by_column(rows):
    if len(rows) < 3 or len(rows[0]) < 2:
        return False
    faces = []
    for r in rows:
        f = {_face(b) for it in r for b in it[2] if b.get("t", "p") == "p" and (b.get("text") or "").strip()}
        if len(f) != 1:
            return False
        faces.append(f.pop())
    return len(set(faces[1:])) > 1 and all(a != b for a, b in zip(faces, faces[1:]))


def slide_table(items, empties, width, long_pairs=False, tiles=True, info=None, strict=True):
    cells = []
    cards = {id(it) for it in items if it[1] == "text" and it[2] and is_card(it[2])}
    if cards:
        items = [it for it in items if id(it) not in cards]
    a = grid_table(items, 0.05 * width, long_pairs=long_pairs, cells=cells)
    b = tile_table(items, empties, 0.012 * width, strict=strict) if tiles else None
    if a is not None and b is not None and b[1] > a[1]:
        a = None
    if a is not None and b is not None and b[1] < a[1]:
        rest = [it for it in items if id(it) in a[1] and id(it) not in b[1]]
        c = tile_table(rest, empties, 0.012 * width, strict=strict)
        if c is not None and c[1] == {id(it) for it in rest}:
            a = None
    if a is not None:
        if _by_column(cells):
            return ("cards", [[r[c] for r in cells] for c in range(len(cells[0]))], a[1], a[2])
        inf = [info(it[2]) for r in cells for it in r] if info is not None else []
        if any(i is not None and not (i.get("fill") or i.get("line")) for i in inf):
            return ("cards", cells, a[1], a[2])
        return ("table",) + a
    return ("table",) + b if b is not None else None


def join_heads(items, W, made):
    tab = [it for it in items if it[0] and it[2] and any(it[2][0] is t for t in made)]
    for a in tab:
        ta = a[2][0]
        if len(ta["rows"]) > 2 or not any(not c["kids"] for c in ta["rows"][-1][:1]):
            continue
        for b in tab:
            tb = b[2][0]
            gap = b[0][1] - a[0][1] - a[0][3]
            if b is a or tb["ncols"] != ta["ncols"] or abs(a[0][0] - b[0][0]) > 0.02 * W or abs(a[0][0] + a[0][2] - b[0][0] - b[0][2]) > 0.02 * W or \
                    not -0.01 * W <= gap <= b[0][3] / len(tb["rows"]):
                continue
            n = len(ta["rows"])
            rows = ta["rows"] + [[dict(c, r=c["r"] + n) for c in r] for r in tb["rows"]]
            new = ([a[0][0], a[0][1], a[0][2], b[0][1] + b[0][3] - a[0][1]], a[1], [dict(ta, rows=rows)])
            return join_heads([new if it is a else it for it in items if it is not b], W, made)
    return items


def side_labels(cols, W):
    out = [cols[0]]
    for a, c in zip(cols, cols[1:]):
        if len(a) >= 2 and (len(c) == len(a) or len(c) > len(a) and all(i[0][2] <= 0.15 * W and (
                i[1] == "figure" or i[1] == "text" and sum(len(b.get("text") or "") for b in i[2]) <= 4) for i in a)):
            mate = [next((k for k, j in enumerate(c) if j[0][1] <= i[0][1] + i[0][3] / 2.0 <= j[0][1] + j[0][3]), None) for i in a]
            if None not in mate and len(set(mate)) == len(mate):
                out[-1] = out[-1] + c
                continue
        out.append(c)
    return out


def card_bands(bands, W, H, headcols=False):
    def row(g):
        if len(g) < 2 or any(not i[0] for i in g):
            return None
        g = sorted(g, key=lambda i: i[0][0])
        if any(g[k][0][0] + g[k][0][2] > g[k + 1][0][0] + 0.02 * W for k in range(len(g) - 1)):
            return None
        tops = [i[0][1] for i in g]
        return g if max(tops) - min(tops) <= 0.04 * H else None

    def over(a, b):
        w = lambda x, y: (min(x[0][0] + x[0][2], y[0][0] + y[0][2]) - max(x[0][0], y[0][0])) / max(1.0, min(x[0][2], y[0][2]))  # noqa: E731
        if min(y[0][1] for y in b) >= 0.9 * H:
            return False
        return all((w(x, y) >= 0.6) if i == j else (w(x, y) <= 0.3) for i, x in enumerate(a) for j, y in enumerate(b))

    def same_cols(a, b):
        return len(a) == len(b) and (over(a, b) or all(abs(x[0][0] - y[0][0]) <= 0.03 * W or
                                                       abs(x[0][0] + x[0][2] / 2 - y[0][0] - y[0][2] / 2) <= 0.03 * W for x, y in zip(a, b)))

    def aligned(a, b):
        return same_cols(a, b) and min(y[0][1] for y in b) - max(x[0][1] + x[0][3] for x in a) <= 0.1 * H

    def values(a, b):
        from .formats.pptx import is_value
        one = lambda i: i[1] == "text" and len(i[2]) == 1 and not i[2][0].get("list") and (i[2][0].get("text") or "").strip()  # noqa: E731
        if len(a) != len(b) or not all(one(i) for i in a + b) or not all(is_value(i[2][0]["text"].strip()) for i in a) or \
                any(is_value(i[2][0]["text"].strip()) or len(i[2][0]["text"]) > 80 for i in b):
            return False
        return all(min(x[0][0] + x[0][2], y[0][0] + y[0][2]) - max(x[0][0], y[0][0]) >= 0.5 * min(x[0][2], y[0][2]) for x, y in zip(a, b)) and \
            0 <= min(y[0][1] for y in b) - max(x[0][1] + x[0][3] for x in a) <= 0.35 * H

    def sig(r):
        ps = [b for i in r for b in i[2] if b.get("t", "p") == "p" and (b.get("text") or "").strip()]
        if all(i[1] == "unit" for i in r):
            return "unit", None, False
        f = [_face(b) for b in ps[:1]]
        return r[0][1], f[0] if f else None, sum(1 for b in ps if b.get("list")) * 2 > len(ps)

    def whole(r):
        for i in r:
            ls = [x.strip() for b in i[2] for x in (b.get("text") or "").split("\n") if x.strip()] if i[1] == "text" else []
            if len(ls) < 2 or len(ls[0]) > 60:
                return False
        return True

    def like(a, b):
        return sig(a) == sig(b) or whole(a) and whole(b)

    def captions(r, k):
        if k == 0 or any(i[1] != "text" or len(i[2]) > 2 for i in r):
            return False
        pics = [i[0] for i in bands[k - 1] if i[0] and i[1] == "figure"]
        return all(any(-0.03 * H <= i[0][1] - p[1] - p[3] <= 0.05 * H and min(i[0][0] + i[0][2], p[0] + p[2]) - max(i[0][0], p[0]) >= 0.5 * min(i[0][2], p[2]) for p in pics)
                   for i in r)

    def under(r, k):
        if any(i[1] != "text" or len(i[2]) != 1 or i[2][0].get("list") or len(i[2][0].get("text") or "") > 80 for i in r) or len({_face(i[2][0]) for i in r}) > 1:
            return None
        x = [i[0][0] for i in r] + [float("inf")]
        cols, n = [[l] for l in r], 0
        for g in bands[k + 1:]:
            q = row(g)
            if q and sig(q) == sig(r) and same_cols(r, q):
                break
            put = []
            for it in g:
                c = next((c for c in range(len(r)) if it[0] and it[0][0] >= x[c] - 0.03 * W and it[0][0] + it[0][2] <= x[c + 1] + 0.02 * W), None)
                if c is None:
                    break
                put.append((c, it))
            if len(put) < len(g):
                break
            if not n and (min(i[0][1] for i in g) - max(i[0][1] + i[0][3] for i in r) > 0.05 * H or
                          any(min((i[0][0] for c, i in put if c == d), default=-W) - x[d] < -0.03 * W or
                              min((i[0][0] for c, i in put if c == d), default=W * 9) - x[d] > 0.03 * W for d in range(len(r)))):
                break
            for c, it in put:
                cols[c].append(it)
            n += 1
        return (cols, n) if n else None
    out, i = [], 0
    while i < len(bands):
        r = row(bands[i])
        run = [r] if r and not captions(r, i) else []
        while run and i + len(run) < len(bands):
            nx = row(bands[i + len(run)])
            if not nx or not aligned(run[-1], nx) and not (len(run) == 1 and values(run[0], nx)):
                break
            run.append(nx)
        m = len(run)
        res = under(r, i) if headcols and r and not captions(r, i) and (m < 2 or m == 2 and not like(run[0], run[1])) else None
        if res and res[1] >= m:
            out.extend(res[0])
            i += 1 + res[1]
            continue
        if m < 2:
            out.append(bands[i])
            i += 1
            continue
        p = next((p for p in range(1, m + 1) if m % p == 0 and all(like(run[k], run[k + p]) for k in range(m - p))), m)
        if (p == 1 or any(like(run[k], run[k + 1]) for k in range(p - 1))) and not (m == 2 and values(run[0], run[1])):
            out.extend(run)
        else:
            p = max(p, 2)
            for k in range(0, m, p):
                for c in range(len(run[0])):
                    out.append([run[k + q][c] for q in range(p)])
        i += m
    return out
