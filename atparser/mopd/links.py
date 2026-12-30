"""Finds the arrows of a flow chart from its pixels."""
import unicodedata
from typing import NamedTuple

import numpy as np
from PIL import Image

from .letters import parts

SMALL, LARGE = 700, 1400
INK = 35
THIN = 11
CONVEX = .92
BOXES, LINES = 14, 20
RMS, WORST = .2, .4
BETTER, TIMES = .01, 2.


class _Box(NamedTuple):
    top: int
    lo: np.ndarray
    hi: np.ndarray
    holed: bool

    @property
    def foot(self):
        return self.top + len(self.lo)

    @property
    def left(self):
        return int(self.lo.min())

    @property
    def right(self):
        return int(self.hi.max())

    @property
    def centre(self):
        return (self.left + self.right) / 2, (self.top + self.foot) / 2


def _picture(image):
    im = image.convert("RGB")
    side = max(im.size)
    k = LARGE / side if side > LARGE else min(2., LARGE / side) if side < SMALL else 1.
    if k != 1:
        im = im.resize([max(8, round(v * k)) for v in im.size], Image.BOX if k < 1 else Image.BICUBIC)
    return np.asarray(im).astype(np.int16)


def _common(pixels):
    if pixels.ndim == 3:
        pixels = pixels[::3, ::3]
    code = (pixels[..., 0] >> 3).astype(np.int32) << 10 | (pixels[..., 1] >> 3) << 5 | pixels[..., 2] >> 3
    return pixels[code == np.bincount(code.ravel()).argmax()].mean(0).astype(np.int16)


def _spread(mask, k, both):
    r = k // 2
    out = np.pad(mask, r)
    for axis in (0, 1):
        done = 1
        while done < k:
            step = min(done, k - done)
            a, b = (out[:-step], out[step:]) if axis == 0 else (out[:, :-step], out[:, step:])
            out = both(a, b)
            done += step
    return out


def _erode(mask, k):
    return _spread(mask, k, np.logical_and)


def _dilate(mask, k):
    return _spread(mask, k, np.logical_or)


def _edge(mask):
    return mask & ~_erode(mask, 3)


def _area(points):
    points = sorted(set(points))
    hull = []
    for run in (points, points[::-1]):
        part = []
        for p in run:
            while len(part) > 1 and ((part[-1][0] - part[-2][0]) * (p[1] - part[-2][1]) - (part[-1][1] - part[-2][1]) * (p[0] - part[-2][0])) <= 0:
                part.pop()
            part.append(p)
        hull += part[:-1]
    return abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(hull, hull[1:] + hull[:1]))) / 2


def _shapes(mask, holed):
    h, w = mask.shape
    (top, foot, left, right, area), (part, row, start, end) = parts(mask)
    fits = (right - left >= 45) & (foot - top >= 22) & (area >= 900) & ((right - left) * (foot - top) < .5 * w * h)
    if holed:
        fits &= (top > 0) & (left > 0) & (foot < h) & (right < w)
    out = []
    for i in np.flatnonzero(fits):
        mine = part == i
        rows = row[mine] - top[i]
        lo, hi = np.full(foot[i] - top[i], w), np.zeros(foot[i] - top[i], int)
        np.minimum.at(lo, rows, start[mine])
        np.maximum.at(hi, rows, end[mine])
        filled = (hi - lo).sum()
        if area[i] < .45 * filled:
            continue
        corners = [(int(x), y + d) for y, (a, b) in enumerate(zip(lo, hi)) for x in (a, b) for d in (0, 1)]
        if filled >= CONVEX * _area(corners):
            out.append(_Box(int(top[i]), lo, hi, holed))
    return out


def _overlap(p, q):
    x, y = min(p.right, q.right) - max(p.left, q.left), min(p.foot, q.foot) - max(p.top, q.top)
    small = min((p.right - p.left) * (p.foot - p.top), (q.right - q.left) * (q.foot - q.top))
    return x * y / small if x > 0 and y > 0 else 0.


def _boxes(ink):
    filled = _dilate(_erode(ink, THIN), THIN)
    found = _shapes(~ink, True) + _shapes(filled, False)
    size = lambda b: (b.hi - b.lo).sum()
    kept = []
    for b in sorted(found, key=size):
        inside = [q for q in kept if _overlap(b, q) > .6]
        if not inside:
            kept.append(b)
    return kept


def _words(pix, box):
    y0, y1, x0, x1 = box.top, box.foot, box.left, box.right
    crop = pix[y0:y1, x0:x1]
    cols = np.arange(x0, x1)
    m = 5
    inside = (cols >= box.lo[:, None] + m) & (cols < box.hi[:, None] - m)
    inside[:m] = inside[-m:] = False
    if inside.sum() < 100:
        return None
    fill = _common(crop[inside][::3])
    ink = (np.abs(crop - fill).max(2) > 2 * INK - 10) & inside
    (top, foot, left, right, area), _ = parts(ink)
    edge = _edge(inside)
    if edge.any() and len(top):
        _, (part, row, start, end) = parts(ink)
        along = np.concatenate([np.zeros((len(ink), 1), int), edge.cumsum(1)], 1)
        touch = np.zeros(len(top), bool)
        touch[part[along[row, end] > along[row, start]]] = True
        keep = ~touch & (area >= 4)
    else:
        keep = area >= 4
    if not keep.any():
        return None
    top, foot, left, right = top[keep], foot[keep], left[keep], right[keep]
    lines = []
    for a, b in sorted(zip(top.tolist(), foot.tolist())):
        if lines and a <= lines[-1][1] + 2:
            lines[-1][1] = max(lines[-1][1], b)
        else:
            lines.append([a, b])
    tall = max(b - a for a, b in lines)
    lines = [(a, b) for a, b in lines if b - a >= .45 * tall]
    if tall < 7:
        return None
    spans = sorted(zip(left.tolist(), right.tolist()))
    words, end = 1, spans[0][1]
    for a, b in spans[1:]:
        words += a - end > .22 * tall
        end = max(end, b)
    return end - spans[0][0], words, len(lines), tall


def _grown(box, pix_ink, shape, margin):
    h, w = shape
    g = [margin] * 4
    if box.holed:
        widths = []
        for side in range(4):
            seen = []
            for k in (3, 4, 5, 6, 7):
                if side < 2:
                    y = box.top + len(box.lo) * k // 10
                    x, dx, dy = (box.lo[y - box.top] - 1, -1, 0) if side == 0 else (box.hi[y - box.top], 1, 0)
                else:
                    x = box.left + (box.right - box.left) * k // 10
                    y, dx, dy = (box.top - 1, 0, -1) if side == 2 else (box.foot, 0, 1)
                n = 0
                while n < 2 and 0 <= y < h and 0 <= x < w and not pix_ink[y, x]:
                    x, y, n = x + dx, y + dy, n + 1
                while n < 16 and 0 <= y < h and 0 <= x < w and pix_ink[y, x]:
                    x, y, n = x + dx, y + dy, n + 1
                seen.append(n)
            widths.append(sorted(seen)[1])
        if max(widths) - min(widths) <= 4:
            widths = [max(widths)] * 4
        g = [min(14, n) + margin for n in widths]
    left, right, up, down = g
    rows = len(box.lo) + up + down
    lo, hi = np.full(rows, w + left), np.full(rows, -right)
    for d in range(up + down + 1):
        np.minimum(lo[d:d + len(box.lo)], box.lo - left, out=lo[d:d + len(box.lo)])
        np.maximum(hi[d:d + len(box.hi)], box.hi + right, out=hi[d:d + len(box.hi)])
    cols = np.arange(w)
    mask = np.zeros(shape, bool)
    a, b = max(0, box.top - up), min(h, box.foot + down)
    mask[a:b] = (cols >= lo[a - box.top + up:b - box.top + up, None]) & (cols < hi[a - box.top + up:b - box.top + up, None])
    return mask


def _distance(points, box):
    rows, lo, hi = box
    out = np.empty(len(points), np.float32)
    for i in range(0, len(points), 1024):
        y, x = points[i:i + 1024, 0, None], points[i:i + 1024, 1, None]
        across = np.maximum(np.maximum(lo - x, x - hi), 0)
        down = rows - y
        out[i:i + 1024] = (across * across + down * down).min(1)
    return np.sqrt(out, out=out)


def _stroke(mask):
    runs = []
    for m in (mask, mask.T):
        _, (_, row, start, end) = parts(m)
        along = np.zeros(m.shape, int)
        for y, a, b in zip(row.tolist(), start.tolist(), end.tolist()):
            along[y, a:b] = b - a
        runs.append(along)
    return float(np.percentile(np.minimum(runs[0], runs[1].T)[mask], 30))


def _heads(mask, stroke):
    k = max(5, int(1.25 * stroke) + 1) | 1
    core = _dilate(_erode(mask, k), k) & mask
    (top, _, _, _, area), (part, row, start, end) = parts(core)
    ys, xs = np.nonzero(mask)
    points = np.stack([ys, xs], 1).astype(np.float32)
    out = []
    for i in range(len(top)):
        if area[i] < 6:
            continue
        mine = np.flatnonzero(part == i)
        blob = np.array([(row[j], x) for j in mine for x in range(start[j], end[j])], np.float32)
        centre = blob.mean(0)
        away = np.sqrt(((points - centre) ** 2).sum(1))
        size = max(8., float(np.sqrt(area[i])))
        shaft = points[(away > 1.3 * size) & (away < 2.8 * size)]
        if not len(shaft):
            return None
        u = centre - shaft.mean(0)
        length = np.hypot(*u)
        if length < .5 * size:
            return None
        u /= length
        near = points[away <= 1.1 * size] - centre
        t = near @ u
        s = near @ np.array([-u[1], u[0]], np.float32)
        high = t.max()
        front, back = s[(t > .3 * high) & (t <= .7 * high)], s[(t > -.5 * high) & (t <= 0)]
        if len(front) < 2 or len(back) < 2 or np.ptp(front) + 1 >= np.ptp(back):
            return None
        out.append(near[t > 0] + centre)
    return out


def _connectors(ink, boxes, high, margin):
    shape = ink.shape
    masks = [_grown(b, ink, shape, margin) for b in boxes]
    for i, a in enumerate(masks):
        if any((a & b).any() for b in masks[i + 1:]):
            return None
    outside = ink & ~np.logical_or.reduce(masks)
    (top, foot, left, right, area), (part, row, start, end) = parts(outside)
    reach = int(round(max(8, min(18, .22 * high))))
    zone = int(round(max(18, min(45, .45 * high))))
    shapes, near = [], []
    for m in masks:
        rows = np.flatnonzero(m.any(1))
        lo, hi = m[rows].argmax(1), m.shape[1] - 1 - m[rows, ::-1].argmax(1)
        near.append((int(rows[0]) - reach, int(rows[-1]) + reach, int(lo.min()) - reach, int(hi.max()) + reach))
        some = np.unique(np.concatenate([np.arange(0, len(rows), 2), [len(rows) - 1]]))
        shapes.append(tuple(v[some].astype(np.float32) for v in (rows, lo, hi)))
    order = np.argsort(part, kind="stable")
    cut = np.searchsorted(part[order], np.arange(len(top) + 1))
    links, loose = [], []
    for i in range(len(top)):
        if area[i] < 8:
            continue
        maybe = [k for k, (a, b, c, d) in enumerate(near) if top[i] <= b and foot[i] > a and left[i] <= d and right[i] > c]
        touched, points = [], None
        if maybe:
            mine = order[cut[i]:cut[i + 1]]
            n = end[mine] - start[mine]
            x = np.repeat(start[mine] - np.cumsum(n) + n, n) + np.arange(n.sum())
            points = np.stack([np.repeat(row[mine], n), x], 1).astype(np.float32)
            if len(points) > 9000:
                return None
            far = {k: _distance(points, shapes[k]) for k in maybe}
            touched = [k for k in maybe if far[k].min() <= reach]
        if not touched:
            loose.append((int(top[i]), int(foot[i]), int(left[i]), int(right[i]), int(area[i])))
            continue
        if len(touched) == 1:
            long = max(foot[i] - top[i], right[i] - left[i])
            if far[touched[0]].max() <= 6 or far[touched[0]].max() <= reach + 6 and long >= .6 * high:
                continue
            if far[touched[0]].min() > max(6, .6 * reach):
                loose.append((int(top[i]), int(foot[i]), int(left[i]), int(right[i]), int(area[i])))
                continue
            return None
        own = np.zeros((int(foot[i] - top[i]), int(right[i] - left[i])), bool)
        own[points[:, 0].astype(int) - top[i], points[:, 1].astype(int) - left[i]] = True
        own = np.pad(own, 4)
        found = _heads(own, _stroke(own))
        if found is None:
            return None
        heads = [False] * len(touched)
        for pixels in found:
            pixels = pixels + np.array((top[i] - 4, left[i] - 4), np.float32)
            gaps = [_distance(pixels, shapes[k]).min() for k in touched]
            if min(gaps) > reach:
                return None
            heads[int(np.argmin(gaps))] = True
        for head, k in zip(heads, touched):
            if not head and (far[k].min() > max(6, .6 * reach)
                             or len(touched) > 2 and np.ptp(points[far[k] <= reach], axis=0).max() > 4 * reach + 10):
                return None
            gap = far[k] - far[k].min()
            here, there = int((gap <= 3).sum()), int(((gap > 7) & (gap <= 11)).sum())
            if not head and there and here > 1.25 * there + 6:
                return None
        if sum(heads) == 1:
            to = touched[heads.index(True)]
            links += [(k, to) for k in touched if k != to]
        elif len(heads) > 2 and sum(heads) == len(heads) - 1:
            source = touched[heads.index(False)]
            links += [(source, k) for k in touched if k != source]
        else:
            return None
    return links, loose


def _clusters(loose, high):
    for top, foot, left, right, area in loose:
        long = max(foot - top, right - left)
        if long > high and area < .25 * (foot - top) * (right - left) or long > 1.5 * high and min(foot - top, right - left) < 8:
            return None
    if len(loose) > 400:
        return None
    found = [list(v[:4]) for v in loose]
    merged = True
    while merged:
        merged = False
        out = []
        for c in found:
            for o in out:
                tall = max(c[1] - c[0], o[1] - o[0])
                down, along = min(c[1], o[1]) - max(c[0], o[0]), min(c[3], o[3]) - max(c[2], o[2])
                if down > .3 * min(c[1] - c[0], o[1] - o[0]) and -along < .9 * tall or along > 0 and -down < .25 * tall:
                    o[:] = min(o[0], c[0]), max(o[1], c[1]), min(o[2], c[2]), max(o[3], c[3])
                    merged = True
                    break
            else:
                out.append(c)
        found = out
    if sum(1 for c in found if c[1] - c[0] < 8 and c[3] - c[2] >= 6) >= 3:
        return None
    return [c for c in found if c[1] - c[0] >= 8 and c[3] - c[2] >= 6]


def _expected(line):
    total = 0.
    for c in line.strip():
        if unicodedata.east_asian_width(c) in "WF":
            total += .95
        elif c == " ":
            total += .28
        elif c in "ilIjtfr.,:;'!|()[]":
            total += .33
        elif c in "mwMW":
            total += .85
        else:
            total += .66 if c.isupper() else .56
    return max(total, .3)


def _rows(boxes, high):
    rows = []
    for i in sorted(range(len(boxes)), key=lambda i: boxes[i].centre[1]):
        if rows and boxes[i].centre[1] - boxes[rows[-1][0]].centre[1] < .5 * high:
            rows[-1].append(i)
        else:
            rows.append([i])
    return [i for row in rows for i in sorted(row, key=lambda i: boxes[i].centre[0])]


def _match(lines, words, clusters, boxes, links, high):
    rows = _rows(boxes, high)
    title = [c for c in clusters if c[1] <= min(b.top for b in boxes)]
    if sorted(links) != sorted(zip(rows, rows[1:])) or len(title) > 1 or len(clusters) > len(title) or len(lines) != len(boxes) + len(title):
        return []
    names = lines[len(title):]
    wide = np.log([words[k][0] for k in rows])
    size = np.log([_expected(v) for v in names])

    def off(order):
        ratio = wide - size[list(order)]
        return ratio - np.median(ratio)
    own = off(range(len(names)))
    if np.sqrt((own ** 2).mean()) > RMS or np.abs(own).max() > WORST:
        return []
    cost = float((own ** 2).sum())
    for i in range(len(names)):
        rest = [k for k in range(len(names)) if k != i]
        for at in range(len(names)):
            other = float((off(rest[:at] + [i] + rest[at:]) ** 2).sum())
            if cost > max(other + BETTER, TIMES * other):
                return []
    return list(zip(names, names[1:]))


def arrows(image, steps):
    lines = [v.strip() for v in steps if v and v.strip()]
    if not 2 <= len(lines) <= LINES:
        return []
    pix = _picture(image)
    ink = np.abs(pix - _common(pix)).max(2) > INK
    if ink.mean() > .6:
        return []
    boxes, words = [], []
    for box in _boxes(ink):
        said = _words(pix, box)
        if said:
            boxes.append(box)
            words.append(said)
    if not 2 <= len(boxes) <= min(BOXES, len(lines)) or any(w[2] != 1 for w in words):
        return []
    high = float(np.median([b.foot - b.top for b in boxes]))
    for margin in (2, 1):
        found = _connectors(ink, boxes, high, margin)
        pairs = _chart(found, lines, words, boxes, high)
        if pairs:
            return pairs
    return []


def _chart(found, lines, words, boxes, high):
    if not found or not found[0]:
        return []
    links, loose = found
    links = sorted(set(links))
    joined = {0}
    for _ in boxes:
        joined |= {b for a, b in links if a in joined} | {a for a, b in links if b in joined}
    if len(joined) != len(boxes) or any((b, a) in links for a, b in links):
        return []
    clusters = _clusters(loose, high)
    if clusters is None:
        return []
    return _match(lines, words, clusters, boxes, links, high)
