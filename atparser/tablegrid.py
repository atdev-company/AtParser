"""Normalises table grids and spans."""
def canon_rows(rows, keepcols=False):
    cells = [c for row in rows for c in row]
    if not cells:
        return rows
    cb = sorted({c["c"] for c in cells} | {c["c"] + c.get("cs", 1) for c in cells})
    if keepcols:
        cb = list(range(max(c["c"] + c.get("cs", 1) for c in cells) + 1))
    rb = sorted({c["r"] for c in cells} | {c["r"] + c.get("rs", 1) for c in cells})
    if len(cb) - 1 == max(c["c"] + c.get("cs", 1) for c in cells) and len(rb) - 1 == len(rows):
        return rows
    ci, ri = {v: i for i, v in enumerate(cb)}, {v: i for i, v in enumerate(rb)}
    out = [[] for _ in range(len(rb) - 1)]
    for c in cells:
        n = dict(c)
        n["c"], n["cs"] = ci[c["c"]], ci[c["c"] + c.get("cs", 1)] - ci[c["c"]]
        n["r"], n["rs"] = ri[c["r"]], ri[c["r"] + c.get("rs", 1)] - ri[c["r"]]
        out[n["r"]].append(n)
    return [sorted(r, key=lambda x: x["c"]) for r in out if r]


def drop_slivers_w(grid, ncols, frac=0.01, x0=False):
    cells = [c for row in grid for c in row]
    if not cells or any(c.get("w") is None for c in cells) or ncols < 2:
        return grid, ncols
    w = [None] * ncols
    for c in cells:
        if c["cs"] == 1 and 0 <= c["c"] < ncols and not (x0 and c["w"] <= 1):
            w[c["c"]] = max(w[c["c"]] or 0, c["w"])
    for _ in range(ncols + 2):
        ch = False
        for c in cells:
            if c["cs"] < 2 or c["c"] + c["cs"] > ncols or (x0 and c["w"] <= 1):
                continue
            idx = range(c["c"], c["c"] + c["cs"])
            unk = [j for j in idx if w[j] is None]
            if len(unk) == 1:
                w[unk[0]] = max(0, c["w"] - sum(w[j] for j in idx if w[j] is not None))
                ch = True
        if not ch:
            break
    tot = max((sum(c["w"] for c in row) for row in grid), default=0)
    if tot <= 0:
        return grid, ncols
    alone = {c["c"] for c in cells if c["cs"] == 1}
    drop = {j for j in range(ncols) if w[j] is not None and (not x0 or w[j] >= 2) and w[j] < frac * tot and j not in alone}
    if not drop:
        return grid, ncols
    newc, k = {}, 0
    for j in range(ncols):
        newc[j] = k
        if j not in drop:
            k += 1
    for c in cells:
        cov = [j for j in range(c["c"], min(ncols, c["c"] + c["cs"])) if j not in drop]
        c["cs"] = max(1, len(cov))
        c["c"] = newc[cov[0]] if cov else newc[min(c["c"], ncols - 1)]
    return grid, ncols - len(drop)
