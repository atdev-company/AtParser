"""Finds boxes with round corners in pictures."""
from typing import NamedTuple

import numpy as np

from .letters import parts

SIDE = 1000
LEVELS = 10, 20, 40, 100
PROOF = frozenset(("talk", "switches", "tabs", "search", "scroll"))
HINT = frozenset(("right", "buttons", "end", "row", "states"))
SHEET = frozenset(("labels", "form"))
PALE = .75


class Box(NamedTuple):
    left: int
    top: int
    right: int
    foot: int
    fill: tuple
    filled: bool
    lines: tuple
    corner: int

    @property
    def wide(self):
        return self.right - self.left

    @property
    def high(self):
        return self.foot - self.top


def _away(a, colour):
    out = np.abs(a[0] - round(colour[0]))
    for c in (1, 2):
        np.maximum(out, np.abs(a[c] - round(colour[c])), out=out)
    return out


def _colours(a, most, least):
    code = (a[0] >> 3).astype(np.int32) << 10 | (a[1] >> 3) << 5 | a[2] >> 3
    n, out = np.bincount(code.ravel(), minlength=1 << 15), []
    while len(out) < most and n.max() > 0:
        v = n.argmax()
        colour = tuple(float(c[code == v].mean()) for c in a)
        away = _away(a, colour)
        near = away <= 10
        if near.mean() < least:
            break
        out.append((colour, away))
        n = n - np.bincount(code[near], minlength=1 << 15)
        n[v] = 0
    return out


def _round(mask):
    h, w = mask.shape
    (top, foot, left, right, _), (part, row, start, end) = parts(mask)
    large = np.flatnonzero((right - left >= 36) & (foot - top >= 14) & (right - left < .98 * w) & (foot - top < .98 * h))
    order = np.argsort(part, kind="stable") if len(large) else part
    cut = np.searchsorted(part[order], np.arange(len(top) + 1))
    found = []
    for i in large:
        mine = order[cut[i]:cut[i + 1]]
        rows, starts, ends = row[mine], start[mine], end[mine]

        def edge(y):
            p, q = np.searchsorted(rows, [y, y + 1])
            return (int(starts[p]), int(ends[q - 1]), (ends[p:q] - starts[p:q]).sum() / (ends[q - 1] - starts[p])) if q > p else (0, w, 0.)
        high = int(foot[i] - top[i])
        sides = np.array([edge(top[i] + high * k // 6)[:2] for k in (2, 3, 4)])
        l, r = np.median(sides, axis=0).astype(int).tolist()
        wide = r - l
        if max(l - left[i], right[i] - r) > max(2, min(.35 * high, .02 * SIDE)) or (np.abs(sides - (l, r)) > 3).sum() > 1:
            continue
        above, below = (max(map(edge, ys), key=lambda v: v[2] * (v[1] - v[0] >= .5 * wide)) for ys in ((top[i], top[i] + 1), (foot[i] - 1, foot[i] - 2)))
        corners = np.array([above[0] - l, r - above[1], below[0] - l, r - below[1]])
        if (min(above[2], below[2]) >= .9 and max(corners[:2].sum(), corners[2:].sum()) <= .6 * wide and (corners >= 2).sum() >= 3
                and corners.max() <= high / 2 + 3):
            found.append((l, int(top[i]), r, int(foot[i]), int(np.median(corners))))
    return found


def _content(a, left, top, right, foot, corner):
    m = 3 + round(.35 * corner)
    inside = a[:, top + m:foot - m, left + m:right - m]
    if min(inside.shape[1:]) < 6:
        return tuple(float(v) for v in a[:, (top + foot) // 2, (left + right) // 2]), ()
    (colour, _), = _colours(np.concatenate([inside[:, :3], inside[:, -3:]], 1), 1, 0.)
    ink = _away(inside, colour) > 50
    ends = np.flatnonzero(np.diff(np.concatenate([[0], ink.any(1).astype(np.int8), [0]]))).tolist()
    rows, lines = [], []
    for y, z in zip(ends[::2], ends[1::2]):
        if rows and y - rows[-1][1] <= max(1, .2 * max(z - y, rows[-1][1] - rows[-1][0])):
            rows[-1][1] = z
        else:
            rows.append([y, z])
    tall = max((z - y for y, z in rows), default=0)
    for y, z in rows:
        if z - y >= max(4, .35 * tall):
            x = np.flatnonzero(ink[y:z].any(0))
            gap = np.flatnonzero(np.diff(x) > max(8, z - y))
            lines.append((y + top + m, z + top + m, tuple((int(p) + left + m, int(q) + left + m + 1) for p, q in zip([x[0], *x[gap + 1]], [*x[gap], x[-1]]))))
    return colour, tuple(lines)


def _same(p, q):
    x, y = min(p[2], q[2]) - max(p[0], q[0]), min(p[3], q[3]) - max(p[1], q[1])
    return x > 0 and y > 0 and x * y >= .75 * max((p[2] - p[0]) * (p[3] - p[1]), (q[2] - q[0]) * (q[3] - q[1]))


def find(image):
    im = image.convert("RGB")
    k = SIDE / max(im.size)
    if k < 1 or k > 1.3:
        im = im.resize([max(8, round(v * min(k, 3))) for v in im.size], 4 if k < 1 else 3)
    a = np.ascontiguousarray(np.asarray(im).transpose(2, 0, 1)).astype(np.int16)
    grounds, found = _colours(a, 3, .04), []
    for ground, away in grounds:
        for level in LEVELS:
            for *place, corner in _round(away > level):
                if not any(_same(place, b) for b in found):
                    fill, lines = _content(a, *place, corner)
                    found.append(Box(*place, fill, _apart(fill, ground) > 10, lines, corner))
    return [away for _, away in grounds] or [_away(a, a[:, 0, 0])], found, a


def _apart(p, q):
    return max(abs(x - y) for x, y in zip(p, q))


def _label(b):
    return len(b.lines) == 1 and len(b.lines[0][2]) == 1


def _centred(b):
    (left, right), = b.lines[0][2]
    return abs((left - b.left) - (b.right - right)) <= .3 * b.high


def _field(b):
    return b.wide >= 5 * b.high and (not b.lines or _label(b) and b.lines[0][2][0][0] - b.left <= 1.2 * b.high and b.right - b.lines[0][2][0][1] >= .3 * b.wide)


def _unit(b):
    return b.high - (b.lines[-1][0] - b.lines[0][0])


def _fits(b):
    ends = [v for _, _, spans in b.lines for span in spans for v in span]
    return len(ends) > 0 and b.wide - (max(ends) - min(ends)) <= (1.3 if len(b.lines) == 1 else 2.2) * _unit(b)


def _covered(ink, unit):
    x = np.flatnonzero(ink.any(0))
    gaps = np.diff(x)
    return int(x[-1] - x[0] + 1 - (gaps[gaps > .6 * unit] - 1).sum()) if len(x) else 0


def _talk(found, away):
    ink, said, n = away > 50, [b for b in found if _fits(b) and not _field(b)], 0
    for p in said:
        for q in said:
            unit = min(_unit(p), _unit(q))
            if not -2 <= q.top - p.foot <= 1.3 * unit:
                continue
            left, right = min(p.left, q.left), max(p.right, q.right)
            moved = max(min(q.left - p.left, q.right - p.right), min(p.left - q.left, p.right - q.right)) >= .5 * unit
            ragged = min(abs(p.left - q.left), abs(p.right - q.right)) <= 4 and abs(p.wide - q.wide) >= .5 * unit and len(p.lines) + len(q.lines) > 2
            n += ((moved or ragged) and _covered(ink[p.foot + 2:q.top - 2, left:right], unit) <= .3 * (right - left)
                  and all(_covered(ink[b.top + 2:b.foot - 2, x:y], unit) <= .2 * (right - left) for b in (p, q) for x, y in ((left, max(left, b.left - 3)), (b.right + 3, right))))
    return n


def _right(b, away):
    x = np.flatnonzero((away[b.top + 2:b.foot - 2, :max(1, b.left - 3)] > 50).any(0))
    return b.filled and _fits(b) and not _field(b) and away.shape[1] - b.right < .12 * away.shape[1] < .6 * b.left and (not len(x) or b.left - x[-1] >= 2 * _unit(b))


def _entry(b, away):
    if not 1 <= len(b.lines) <= 3 or b.wide < .3 * away.shape[1]:
        return False
    for _, _, spans in b.lines:
        ends = [*(v for span in spans for v in span), b.right]
        if max(q - p for p, q in zip(ends[1::2], ends[2::2])) < .3 * b.wide:
            return False
    (top, foot, ((left, right), *_)), page = b.lines[0], away.copy()
    page[b.top:b.foot, b.left:b.right] = 0
    inside = np.median(away[b.top + 4:b.foot - 4, b.left + 6:b.right - 6])
    words, others = np.abs(away[top:foot, left:right] - inside), page[page > 50]
    return left - b.left <= 1.2 * _unit(b) and len(others) > 0 and np.percentile(words, 97) <= PALE * np.percentile(others, 80)


def _last(b, away):
    return b.wide >= .4 * away.shape[1] and (away[b.foot + 3:] > 50).any(1).sum() <= .7 * _unit(b)


def _search(b, found, away):
    if (len(b.lines) != 1 or b.wide < 5 * b.high or any(c is not b and abs(b.wide - c.wide) <= 4 and abs(b.high - c.high) <= 4 for c in found)
            or not _entry(b, away)):
        return False
    inside = away[b.top + 4:b.foot - 4, b.left + 6:b.right - 4]
    x = np.flatnonzero((np.abs(inside - np.median(inside)) > 20).any(0))
    gap = np.flatnonzero(np.diff(x) >= .25 * b.wide)
    return len(gap) > 0 and x[-1] - x[gap[-1] + 1] < 3 * b.high and b.wide - 6 - x[-1] <= 1.2 * b.high


def _scroll(a, aways):
    h, w = a.shape[1:]
    words, edge = aways[0][aways[0] > 50], w - max(48, round(.1 * w))
    for away in aways if len(words) else ():
        for level in 20, 40, 80:
            (top, foot, left, right, area), _ = parts(away[:, edge:] > level)
            wide, high, off = right - left, foot - top, w - edge - right
            bars = np.flatnonzero((wide >= 4) & (wide <= 40) & (high >= np.maximum(40, 2.5 * wide)) & (area >= .8 * wide * high) & (off > 0) & (off <= wide + 3))
            if len(bars) != 1 or high[bars[0]] > .9 * h:
                continue
            t, f, l, r = (int(v[bars[0]]) for v in (top, foot, left + edge, right + edge))
            bar = a[:, t + 3:f - 3, l + 1:r - 1].reshape(3, -1)
            colour = np.median(bar, 1)
            around = away[max(0, t - 12):max(0, t - 2), l:], away[f + 2:f + 12, l:], away[t:f, r + 2:]
            if (max(colour) - min(colour) <= 24 and (np.abs(bar - colour[:, None]).max(0) <= 16).mean() >= .8 and all((v > level).sum() <= .1 * v.size for v in around)
                    and np.median(away[t + 3:f - 3, l + 1:r - 1]) >= 40 and np.median(aways[0][t + 3:f - 3, l + 1:r - 1]) <= PALE * np.percentile(words, 80)):
                return 1
    return 0


def _switch(b, away):
    if not (b.filled and b.high <= 60 and 1.4 * b.high <= b.wide <= 3 * b.high and b.corner >= .25 * b.high):
        return False
    if b.lines:
        top, foot, ((left, right), *more) = b.lines[0]
        return _label(b) and foot - top >= .4 * b.high and .6 <= (right - left) / (foot - top) <= 1.5 and min(left - b.left, b.right - right) <= .35 * b.high
    y, r = (b.top + b.foot) // 2, b.high // 2
    knob = abs(np.median(away[y - 2:y + 3, b.left + r - 2:b.left + r + 3]) - np.median(away[y - 2:y + 3, b.right - r - 2:b.right - r + 3])) > 25
    line = away[b.top:b.foot] > 50
    return bool(knob or line[:, :max(1, b.left - 3)].any() and not line[:, b.right + 3:].any())


def _tabs(b, found):
    if len(b.lines) != 1 or len(b.lines[0][2]) < 2:
        return False
    for c in found:
        if (c is not b and c.left >= b.left - 2 and c.right <= b.right + 2 and c.top >= b.top - 2 and c.foot <= b.foot + 2 and c.high >= .6 * b.high and c.wide <= .6 * b.wide
                and _label(c)):
            rest = [(p, q) for p, q in b.lines[0][2] if q <= c.left or p >= c.right]
            left, right = (b.left, c.left) if rest and rest[0][1] <= c.left else (c.right, b.right)
            if len(rest) != 1 or abs((rest[0][0] - left) - (right - rest[0][1])) <= .3 * b.high:
                return True
    return False


def _rows(found):
    left, rows, used = sorted(found), [], set()
    for i, b in enumerate(left):
        row = [b]
        for j in range(i + 1, len(left)):
            c, last = left[j], row[-1]
            level = min(last.foot, c.foot) - max(last.top, c.top) >= .8 * max(last.high, c.high) or abs(last.top - c.top) <= 3
            if i not in used and j not in used and level and 0 <= c.left - last.right <= max(b.high, c.high):
                row.append(c)
                used.add(j)
        if len(row) > 1:
            rows.append(row)
    return rows


def _end(b, found, away):
    ink = np.flatnonzero((away[b.top + 2:b.foot - 2, :max(1, b.left - 4)] > 50).any(0))
    return (_label(b) and _centred(b) and b.right > .7 * away.shape[1] and len(ink) > 0 and b.left - ink[-1] > .5 * b.high
            and not any(c.right <= b.left and min(b.foot, c.foot) - max(b.top, c.top) > .5 * b.high for c in found))


def _equal(p, q, away):
    if abs(p.wide - q.wide) > 3 or p is q:
        return False
    h, w = min(p.high, q.high) - 6, min(p.wide, q.wide) - 6
    letter = np.ones(max(5, round(.4 * h)))

    def sums(a):
        return np.convolve(np.abs(a).sum(0), letter, "same")
    word = away[p.top + 3:p.top + 3 + h, p.left + 3:p.left + 3 + w]
    ink = sums(word - np.median(word))
    ink = np.maximum(ink, .25 * ink.max())
    return min((sums(word - away[q.top + y:q.top + y + h, q.left + x:q.left + x + w]) / ink).max() for y in (2, 3, 4) for x in (2, 3, 4)) < .42


def _labels(found, away):
    names = [b for b in found if _label(b) and 1.5 * b.high <= b.wide <= .4 * away.shape[1]
             and (away[b.top + 2:b.foot - 2, b.right + 2:b.right + 2 + round(2.5 * b.high)] > 50).any()]
    best = max(([c for c in names if abs(b.left - c.left) <= 5 and abs(b.high - c.high) <= 4] for b in names), key=len, default=[])
    if len(best) < 3:
        return 0, 0
    if any(_equal(p, q, away) for p in best for q in best):
        return 0, len(best)
    return len(best) if all(_apart(best[0].fill, b.fill) <= 12 for b in best) else 0, 0


def _form(found, away):
    fields = [b for b in found if _field(b) and min(b.fill) >= 225]
    if len(fields) < 3 or max(b.top for b in fields) - min(b.top for b in fields) < fields[0].high:
        return 0
    button = any(_label(b) and _centred(b) and b.top >= max(b.top for b in fields) - 5 for b in found)
    (top, foot, left, right, area), _ = parts(away > 40)
    wide, high = right - left, foot - top
    disc = ((wide >= 40) & (abs(wide - high) <= 2) & (abs(area / (wide * high) - .775) <= .045)).any()
    return 0 if button or disc else len(fields)


def signs(image):
    aways, found, a = find(image)
    away = aways[0]
    switches = [b for b in found if _switch(b, away)]
    right = [b for b in found if _right(b, away)]
    rows = _rows(found)
    labels, states = _labels(found, away)
    form = _form(found, away)
    asked = 0 if form else sum(b.top >= c.foot for b in found if _entry(b, away) and _last(b, away) for c in right)
    count = dict(
        talk=_talk(found, away) + asked,
        right=len(right),
        switches=sum(abs(p.left - q.left) <= 4 and abs(p.wide - q.wide) <= 4 and p.foot <= q.top for p in switches for q in switches),
        tabs=sum(_tabs(b, found) for b in found),
        search=0 if form else sum(bool(_search(b, found, away)) for b in found),
        scroll=_scroll(a, aways),
        buttons=int(sum(all(_label(b) and _centred(b) for b in r) and len({b.filled for b in r}) == 2 for r in rows) == 1),
        row=sum(not all(map(_field, r)) for r in rows),
        end=sum(_end(b, found, away) for b in found),
        states=states,
        labels=labels,
        form=form,
        blank=sum(_field(b) and not b.lines for b in found),
        boxes=len(found))
    return {name: n for name, n in count.items() if n and not (name in SHEET and count["end"])}
