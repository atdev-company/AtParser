"""Recovers the data table of a chart drawn from shapes."""
import html
import os
import re
import unicodedata

from .core import _CELL, _ROW, _TAG, blocks, body_lines, kind, norm

ON = os.environ.get("ATPARSER_CHART_PAIRS", "1")
_NUMBER = re.compile(r"[^\w\d]*[-+]?\d[\d.,]*\s*[^\d\s]{0,4}")


def _plain(cell):
    return " ".join(html.unescape(_TAG.sub(" ", cell)).split())


def _digits(text):
    text = unicodedata.normalize("NFKC", text).replace("\u2212", "-")
    return re.sub(r"[^\d.,-]", "", text).strip(".,-") if not text.strip().startswith("-") else "-" + re.sub(r"[^\d.,]", "", text).strip(".,")


def _is_number(text):
    return bool(_NUMBER.fullmatch(unicodedata.normalize("NFKC", text).strip()))


def _aligned(names, values, axis):
    mid = lambda spot: (spot[1 + axis] + spot[3 + axis]) / 2
    used = set()
    for row, spots in enumerate(values):
        best = None
        for spot in spots:
            if spot[1:] in used:
                continue
            near = sorted((min(abs(mid(spot) - mid(s)) for s in found), r) for r, found in enumerate(names))
            if near[0][1] == row and near[0][0] < .8 * near[1][0] and (best is None or near[0][0] < best[0]):
                best = (near[0][0], spot[1:])
        if best is None:
            return False
        used.add(best[1])
    return True


def _touching(key, printed):
    found, begun, seen = [], [(k, s) for k, _, s in printed if k and k != key and key.startswith(k)], set()
    while begun:
        done, (_, x0, y0, x1, y1) = begun.pop()
        if (done, round(x1), round(y1)) in seen:
            continue
        seen.add((done, round(x1), round(y1)))
        for k, _, (_, a0, b0, a1, b1) in printed:
            if k and key.startswith(done + k) and abs(a0 - x1) <= .3 * (y1 - y0) and min(y1, b1) - max(y0, b0) >= .5 * min(y1 - y0, b1 - b0):
                (found if done + k == key else begun).append((done + k, (key, x0, min(y0, b0), a1, max(y1, b1))))
    return [s for _, s in found]


def _name_spots(name, printed, lines):
    key = norm(name)
    exact = [s for k, _, s in printed if k == key] or _touching(key, printed)
    whole = [line for k, line in lines.items() if len(key) >= 2 and k.startswith(key) and len(k) - len(key) <= 2 and k[len(key):].isalpha()]
    if exact and key not in lines and len(whole) == 1:
        return whole[0], exact
    if exact:
        return name, exact
    least = 1 if len(key) == 2 and not key.isascii() else 2
    pieces = [(len(k), s) for k, _, s in printed if len(k) >= least and key.startswith(k) and 2 * len(k) >= len(key)]
    if key in lines and pieces:
        longest = max(n for n, _ in pieces)
        return lines[key], [s for n, s in pieces if n == longest]
    return None


def proven(reading, spots, pages):
    if ON != "1" or "<table" not in reading.lower():
        return None
    rows = [[_plain(c) for c in _CELL.findall(row)] for row in _ROW.findall(reading)]
    if reading.lower().count("<table") != 1 or len(rows) < 2 or len({len(r) for r in rows}) != 1 or len(rows[0]) < 2:
        return []
    head = [""] * len(rows[0]) if all(_is_number(c) for c in rows[0][1:]) else rows.pop(0)
    if len(rows) < 2 or not all(norm(r[0]) for r in rows) or not all(_is_number(c) for r in rows for c in r[1:]):
        return []
    printed = [(norm(s[0]), _digits(s[0]) if _is_number(s[0]) else None, tuple(s)) for s in spots]
    lines = {k: _plain(line) for page in pages for line in body_lines(page) if (k := norm(line))}
    named = [_name_spots(r[0], printed, lines) for r in rows]
    if not all(named) or len({norm(n) for n, _ in named}) != len(named):
        return []
    names, name_spots = [n for n, _ in named], [found for _, found in named]
    for column in range(1, len(rows[0])):
        value_spots = [[s for _, d, s in printed if d == _digits(r[column])] for r in rows]
        together = all(any(k in (norm(r[0]) + norm(r[column]), norm(r[column]) + norm(r[0])) for k, _, _ in printed) for r in rows)
        if not together and not (all(value_spots) and any(_aligned(name_spots, value_spots, axis) for axis in (0, 1))):
            return []
    shown = {k for k, _, _ in printed}
    if len(rows[0]) > 2 and not all(norm(h) in shown or _touching(norm(h), printed) for h in head[1:]):
        return []
    return [head] + [[name, *r[1:]] for name, r in zip(names, rows)]


def written(rows, pages):
    lines = {norm(line) for page in pages for line in body_lines(page)}
    return all(norm(a) + norm(b) in lines or norm(b) + norm(a) in lines for a, b in rows[1:])


def table(reading, spots, pages):
    rows = proven(reading, spots, pages)
    if not rows:
        return None if rows is None else ""
    cells = {norm(c) for r in rows[1:] for c in r}
    for page in pages:
        for block in blocks(page):
            if kind(block) == "table" and len(cells & {norm(c) for c in _CELL.findall(block)}) >= .8 * len(cells):
                return ""
    line = lambda r: "<tr>" + "".join(f"<td>{html.escape(c, quote=False)}</td>" for c in r) + "</tr>"
    return "<table>" + "".join(map(line, rows)) + "</table>"
