"""Finds the positions of cells typed with tab stops."""
import collections
import unicodedata

_NARROW = {c: w for w, cs in ((222, "ijl'|"), (278, " .,:;!/\\fIt[]\u00a0"), (333, "()-r`\u2018\u2019\u201c\u201d"), (500, "ckvxyzJ\u2013"), (584, "+<=>~"), (611, "FTZ"), (667, "ABEKPSVXY&"),
                              (722, "CDHNRUw"), (778, "GOQ"), (833, "mM"), (889, "%"), (944, "W"), (1000, "\u2014\u2026"), (1015, "@")) for c in cs}
_NEAR = 2.0
_FACES = ((("arial", "helvetica", "liberation sans", "arimo"), (0.98, 1.0, 1.02)), (("times", "liberation serif", "tinos"), (0.86, 0.9, 0.93)))
_ANY = (0.87, 1.0, 1.07)


def width(text, size, bold=False):
    em = sum(1000 if unicodedata.east_asian_width(c) in "WF" else _NARROW.get(c, 556) for c in text)
    return em * size / 1000.0 * (1.06 if bold else 1.0)


def _next(x, tabs):
    for at, kind in tabs["stops"]:
        if at > x + 0.1:
            return at, kind
    every = tabs.get("every") or 36.0
    return (int(x / every + 0.01) + 1) * every, "l"


def _set(cells, block, factor):
    tabs, st = block["tabs"], block.get("style") or {}
    size, bold = st.get("size") or 12.0, st.get("bold")
    x, out = tabs.get("start", 0.0), []
    for k, cell in enumerate(cells):
        w = factor * width(cell, size, bold)
        if k == 0:
            x += w
            continue
        for _ in range(tabs["gaps"][k - 1]):
            x, kind = _next(x, tabs)
        out.append(round(x, 1))
        x += w if kind == "l" else w / 2 if kind == "c" else 0.0
    return tuple(out)


def cells(block):
    cols = block.get("cols") or []
    return [""] + (cols or [block.get("text") or ""]) if (block.get("tabs") or {}).get("lead") else cols


def places(block):
    tabs, cs = block.get("tabs"), cells(block)
    if not tabs or len(cs) < 2 or any("\n" in c for c in cs[1:]):
        return None
    gaps = ([tabs["lead"]] if tabs.get("lead") else []) + tabs["gaps"]
    if len(gaps) != len(cs) - 1:
        return None
    block = dict(block, tabs=dict(tabs, gaps=gaps))
    cs = [cs[0].split("\n")[-1]] + cs[1:]
    face = (tabs.get("face") or "").lower()
    found = {_set(cs, block, f) for f in next((r for names, r in _FACES if any(n in face for n in names)), _ANY)}
    return found.pop() if len(found) == 1 else None


def columns(blocks):
    c = collections.Counter(p for p in map(places, blocks) if p)
    return c.most_common(1)[0][0] if c else None


def row(block, cols):
    here = places(block)
    if not here or not cols:
        return None
    out, last = [cells(block)[0]] + [""] * len(cols), -1
    for x, text in zip(here, cells(block)[1:]):
        at = next((c for c, y in enumerate(cols) if abs(x - y) <= _NEAR), None)
        if at is None or at <= last:
            return None
        out[at + 1], last = text, at
    return out


def stated(raw, gap, stops, every, start, hang=None, face=""):
    body = raw.strip()
    lead = raw[:len(raw) - len(raw.lstrip())].count("\t")
    stops = sorted(set(stops) | ({(hang, "l")} if hang is not None and hang > start else set()))
    return {"gaps": [len(g) for g in gap.findall(body)], "lead": lead, "stops": stops, "every": every, "start": start, "face": face}
