"""Tells posters and covers from sheets of text."""
import hashlib
import os
import re

import numpy as np
from PIL import Image, ImageFilter

from . import core, letters, values

SHEET = 250, 15
MODE = os.environ.get("ATPARSER_POSTER", "body")
PAGES = os.environ.get("ATPARSER_POSTER_PAGES", "1")
OPEN = {None, "table", "written", "wrapped"}
SCALES = (1400, 6, 24), (700, 12, 24), (350, 12, 24), (175, 12, 48)
LARGE, SOME = 2, .1
HUGE, MUCH = 3, .38
WORD = 4
FINE = .01
PAPER = .85
BESIDE = 3
RUNNING = .8
PARAGRAPH = 80


def lettering(image):
    found = []
    for side, least, most in SCALES:
        k = side / max(image.size)
        small = image.resize([max(8, round(v * k)) for v in image.size], Image.BOX if k < 1 else Image.BICUBIC)
        a = np.asarray(small).astype(np.int16)
        away = a - np.asarray(small.filter(ImageFilter.BoxBlur(15))).astype(np.int16)
        away = np.take_along_axis(away, np.abs(away).argmax(2)[..., None], 2)[..., 0]
        sums = np.cumsum(np.pad(a, ((0, 0), (1, 0), (0, 0))), 1, dtype=int)
        for ink in (away < -36, away > 36):
            (top, foot, left, right, area), (part, row, start, end) = letters.parts(ink)
            h, w = foot - top, right - left
            full = area >= .9 * (h - 1) * (w - 1)
            some = (h >= least) & (h < most) & (w <= 3 * h) & (w >= .12 * h) & (area >= .18 * h * w)
            some &= ~full | (w < .55 * h)
            if not some.any():
                continue
            colour = np.stack([np.bincount(part, sums[row, end, c] - sums[row, start, c]) for c in range(3)], 1)[some] / area[some][:, None]
            some[some] = _beside(top[some], foot[some], left[some], right[some], colour, full[some])
            found.append(np.stack([h / side, h * w / side ** 2, (top + foot) / 2 / side, (left + right) / 2 / side], 1)[some])
    return np.concatenate(found or [np.zeros((0, 4))])


def _beside(top, foot, left, right, colour, full, block=500):
    h, w = foot - top, right - left
    found = np.zeros(len(h), bool)
    for i in range(0, len(h), block):
        v = slice(i, i + block)
        less, more = np.minimum(h[v, None], h), np.maximum(h[v, None], h)
        gap = np.maximum(left[v, None], left) - np.minimum(right[v, None], right)
        found[v] = ((np.minimum(foot[v, None], foot) - np.maximum(top[v, None], top) >= .5 * less) & (less >= .4 * more) & (gap <= 1.5 * more)
                    & (gap >= -.25 * np.minimum(w[v, None], w)) & (np.abs(colour[v, None] - colour).max(2) <= 80) & ~(full[v, None] & full)).any(1)
    return found


def _ground(image, tile=6):
    k = min(1., 720 / max(image.size))
    a = np.asarray(image.convert("RGB").resize([max(8, round(v * k)) for v in image.size], Image.BOX))
    h, w = a.shape[0] // tile, a.shape[1] // tile
    ground = np.median(a[:h * tile, :w * tile].reshape(h, tile, w, tile, 3), axis=(1, 3)).astype(np.uint8)
    if min(h, w) >= 3:
        ground = np.asarray(Image.fromarray(ground).filter(ImageFilter.MedianFilter(5)))
    return ground.astype(np.int16), max(a.shape[:2]) / tile


def margin(image, width=.03, near=12):
    ground, long = _ground(image)
    n = max(1, round(width * long))
    if min(ground.shape[:2]) <= 2 * n:
        return False
    edge = np.concatenate([v.reshape(-1, 3) for v in (ground[:n], ground[-n:], ground[n:-n, :n], ground[n:-n, -n:])])
    usual = np.median(edge, axis=0)
    return bool(usual.min() >= 200 and usual.max() - usual.min() <= 16 and (np.abs(edge - usual).max(1) <= near).mean() >= .95)


def paper(image, around=None, near=6):
    ground, long = _ground(image)
    h, w = ground.shape[:2]
    if h < 3 or w < 3:
        return 1.
    if around is not None:
        high, size, down, across = around.T
        high, wide, down, across = np.stack([high, size / high, down, across]) * long
        top, foot = (np.clip((down + v * 1.5 * high).astype(int), 0, h - 1) for v in (-1, 1))
        left, right = (np.clip((across + v * (.5 * wide + high)).astype(int), 0, w - 1) for v in (-1, 1))
        seen = np.zeros((h + 1, w + 1), int)
        for row, column, v in ((top, left, 1), (top, right + 1, -1), (foot + 1, left, -1), (foot + 1, right + 1, 1)):
            np.add.at(seen, (row, column), v)
        ground = ground[seen.cumsum(0).cumsum(1)[:h, :w] > 0]
    ground = ground.reshape(-1, 3)
    tint = (ground[:, [0, 2]] - ground[:, [1]])[ground.min(1) >= 110]
    if not len(tint):
        return 0.
    cell = np.round(tint / near).astype(int)
    cells, count = np.unique(cell, axis=0, return_counts=True)
    usual = np.median(tint[(np.abs(cell - cells[count.argmax()]) <= 1).all(1)], axis=0)
    return float((np.abs(tint - usual).max(1) <= near).sum() / len(ground))


def measure(image):
    image = image.convert("RGB")
    key = image.size, hashlib.sha1(image.tobytes()).digest()
    answer = _SEEN.get(key)
    if answer:
        return answer
    found = lettering(image)
    if len(found) < letters.FEW:
        answer = 0., 0., paper(image)
    else:
        size, times = found[:, 1], found[:, 0] / max(FINE, np.percentile(found[:, 0], 75))
        large, huge = (float(size[times >= v].sum() / size.sum()) if (times >= v).sum() >= WORD else 0. for v in (LARGE, HUGE))
        answer = large, huge, paper(image, found[times < LARGE])
    if len(_SEEN) >= 1000:
        _SEEN.clear()
    _SEEN[key] = answer
    return answer


_SEEN = {}


def on_paper(image):
    return measure(image)[2] >= PAPER or margin(image)


def designed(image):
    large, huge, _ = measure(image)
    return huge > MUCH or large > SOME and not on_paper(image)


def plain(block):
    text = re.sub(r"</t[dh]\s*>", " ", block, flags=re.I)
    text = core._TAG.sub("", re.sub(r"</tr\s*>|<br\s*/?>", "\n", text, flags=re.I))
    return [re.sub(r"^\s*(?:#{1,6}|[-*+])\s+", "", v).strip() for v in text.splitlines() if v.strip()]


def running(parts):
    lines = [len(core.norm(line)) for b in parts if core.kind(b) != "figure" for line in plain(b)]
    return sum(n for n in lines if n >= PARAGRAPH) >= RUNNING * max(1, sum(lines))


def numbered(parts):
    return any(core.kind(b) == "page_number" for b in parts)


def _headings(parts):
    return sum(b.lstrip().startswith("#") for b in parts if core.kind(b) != "figure")


def rich(parts):
    lines = [line for b in parts if core.kind(b) != "figure" for line in plain(b)]
    return ((any(core.kind(b) == "table" for b in parts) or _headings(parts) >= 2)
            and sum(len(core.norm(line)) for line in lines) >= SHEET[0] and len(lines) >= SHEET[1])


def unpacked(parts):
    return MODE == "body" and rich(parts)


def is_poster(parts, rule, image):
    kinds = [core.kind(b) for b in parts]
    types = {t.lower() for b, k in zip(parts, kinds) if k == "figure" for t in core._TYPE.findall(b)}
    figures, tables = kinds.count("figure"), kinds.count("table")
    body = len(parts) - figures
    if MODE == "0" or rule not in OPEN or image is None or not (figures or _headings(parts)):
        return False
    if tables and body - tables <= BESIDE or running(parts) or numbered(parts) or "chart" in types:
        return False
    return not unpacked(parts) and designed(image() if callable(image) else image)


def figure(parts, label="infographic"):
    return f'<figure data-type="{label}">\n{values.inside(parts)}\n</figure>'
