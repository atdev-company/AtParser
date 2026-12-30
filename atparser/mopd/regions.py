"""Finds drawn regions of a printed page."""
from collections import defaultdict
from itertools import product
import json
import os
import re
import subprocess
import sys

import numpy as np

GAP = 8.0
MIN_SHAPE = 8.0
MIN_AREA = 0.008
MAX_AREA = 0.80
MAX_PER_DOCUMENT = 8
PAD = 8.0


def _scan(pdf):
    import pypdfium2 as pdfium
    pages = []
    for page in pdfium.PdfDocument(pdf):
        w, h = page.get_size()
        objs = []
        for o in page.get_objects(max_depth=3):
            if o.type in (2, 3, 4):
                l, b, r, t = o.get_bounds()
                objs.append([o.type, l, h - t, r, h - b, pdfium.raw.FPDFPath_CountSegments(o.raw) if o.type == 2 else 0])
        pages.append({"w": w, "h": h, "objs": objs})
    return pages


def scan(pdf):
    try:
        out = subprocess.run([sys.executable, "-I", "-B", os.path.abspath(__file__), str(pdf)], capture_output=True,
                             timeout=120, check=True).stdout
        return json.loads(out)
    except (OSError, subprocess.SubprocessError, ValueError):
        return []


def raster_count(pages):
    seen = set()
    for n, page in enumerate(pages):
        full = page["w"] * page["h"]
        for typ, l, t, r, b, *_ in page["objs"]:
            if typ == 3 and (r - l) * (b - t) >= .002 * full:
                seen.add((n, round(l), round(t), round(r), round(b)))
    return len(seen)


def _area(boxes):
    return (boxes[..., 2] - boxes[..., 0]) * (boxes[..., 3] - boxes[..., 1])


def _touch(a, b, gap):
    return (a[..., 0] - gap <= b[2]) & (b[0] - gap <= a[..., 2]) & (a[..., 1] - gap <= b[3]) & (b[1] - gap <= a[..., 3])


def _inside(a, b, slack=2.0):
    return (a[..., 0] >= b[0] - slack) & (a[..., 1] >= b[1] - slack) & (a[..., 2] <= b[2] + slack) & (a[..., 3] <= b[3] + slack)


def _overlap(a, b):
    return np.maximum(0, np.minimum(a[..., 2], b[2]) - np.maximum(a[..., 0], b[0])) * np.maximum(0, np.minimum(a[..., 3], b[3]) - np.maximum(a[..., 1], b[1]))


def _union(boxes, gap):
    squares, parent = defaultdict(list), list(range(len(boxes)))

    def find(i):
        while parent[i] != i:
            parent[i] = i = parent[parent[i]]
        return i
    for i, (x0, y0, x1, y1) in enumerate((boxes // gap).astype(int).tolist()):
        for square in product(range(x0, x1 + 1), range(y0, y1 + 1)):
            squares[square].append(i)
            parent[find(i)] = find(squares[square][0])
    for (x, y), here in squares.items():
        for there in filter(None, (squares.get(s) for s in ((x + 1, y), (x, y + 1), (x + 1, y + 1), (x + 1, y - 1)))):
            if find(here[0]) != find(there[0]) and any(_touch(boxes[there], boxes[i], gap).any() for i in here):
                parent[find(here[0])] = find(there[0])
    groups = defaultdict(list)
    for i in range(len(boxes)):
        groups[find(i)].append(i)
    return [boxes[g] for g in groups.values()]


def _dedupe(shapes):
    kept, n = np.empty_like(shapes), 0
    for s in shapes:
        if not (abs(kept[:n] - s) <= 3).all(axis=1).any():
            kept[n], n = s, n + 1
    return kept[:n]


def _tiles(leaves, group, box):
    area = _area(leaves)
    joined = sum((_touch(leaves, s, 1.0) & (_overlap(leaves, s) <= .1 * np.minimum(area, a))).any() for s, a in zip(leaves, area))
    if joined < .7 * len(leaves):
        return False
    (width, height), (wide, high) = box[2:] - box[:2], (group[:, 2:] - group[:, :2]).T
    thin = np.minimum(wide, high) < 2.5
    rules = thin & (np.maximum(wide, high) >= .8 * min(width, height)) & ((wide >= .8 * width) | (high >= .8 * height))
    return rules.sum() >= 2 or area.sum() >= .6 * max(width * height, 1.0) or thin.sum() >= max(8, .5 * len(group))


def page_regions(page):
    w, h = page["w"], page["h"]
    full = w * h
    boxes, images = [], []
    for typ, l, t, r, b, *_, segs in page["objs"]:
        if typ == 2 and segs > 30 and max(r - l, b - t) <= 30:
            continue
        if typ == 3:
            images.append((l, t, r, b))
        elif (r - l) * (b - t) <= MAX_AREA * full:
            boxes.append((l, t, r, b))
    result, images = [], np.array(images, float).reshape(-1, 4)
    boxes = np.clip(np.array(boxes, float).reshape(-1, 4), (-w, -h) * 2, (2 * w, 2 * h) * 2)
    for group in _union(boxes, GAP):
        box = np.concatenate([group[:, :2].min(axis=0), group[:, 2:].max(axis=0)])
        area, (wide, high) = _area(box), (group[:, 2:] - group[:, :2]).T
        if not MIN_AREA * full <= area <= MAX_AREA * full or (_overlap(images, box) >= .3 * area).any():
            continue
        if ((high < 2.5) & (wide >= .5 * (box[2] - box[0]))).sum() >= 3 and ((wide < 2.5) & (high >= .5 * (box[3] - box[1]))).sum() >= 3:
            continue
        shapes = _dedupe(group[np.minimum(wide, high) >= MIN_SHAPE])
        leaves = shapes[[_inside(shapes, s).sum() < 2 for s in shapes]] if len(shapes) else shapes
        if len(leaves) < 2 or _tiles(leaves, group, box):
            continue
        result.append((max(0.0, box[0] - PAD), max(0.0, box[1] - PAD), min(w, box[2] + PAD), min(h, box[3] + PAD)))
    return sorted((tuple(map(float, b)) for b in result), key=lambda b: (b[1], b[0]))


_PAGE = re.compile(r'<page width="([\d.]+)" height="([\d.]+)">(.*?)</page>', re.S)
_LINE = re.compile(r'<line xMin="([\d.-]+)" yMin="([\d.-]+)" xMax="([\d.-]+)" yMax="([\d.-]+)">(.*?)</line>', re.S)
_WORD = re.compile(r"<word\b[^>]*>(.*?)</word>", re.S)


def lines(pdf):
    import html
    try:
        xml = subprocess.run(["pdftotext", "-bbox-layout", "-enc", "UTF-8", str(pdf), "-"], timeout=120, check=True,
                             capture_output=True, env=dict(os.environ, LC_ALL="C")).stdout.decode("utf-8", "replace")
    except (OSError, subprocess.SubprocessError):
        return []
    return [[(html.unescape(" ".join(_WORD.findall(words))), float(a), float(b), float(c), float(d))
             for a, b, c, d, words in _LINE.findall(body)] for _, _, body in _PAGE.findall(xml)]


_PLACED = re.compile(r'<word xMin="([\d.-]+)" yMin="([\d.-]+)" xMax="([\d.-]+)" yMax="([\d.-]+)">(.*?)</word>', re.S)


def spots(pdf, run=8):
    import html
    try:
        xml = subprocess.run(["pdftotext", "-bbox-layout", "-enc", "UTF-8", str(pdf), "-"], timeout=120, check=True,
                             capture_output=True, env=dict(os.environ, LC_ALL="C")).stdout.decode("utf-8", "replace")
    except (OSError, subprocess.SubprocessError):
        return []
    result = []
    for _, _, body in _PAGE.findall(xml):
        found = []
        for *_, words in _LINE.findall(body):
            row = [(html.unescape(t), float(a), float(b), float(c), float(d)) for a, b, c, d, t in _PLACED.findall(words)]
            for i in range(len(row)):
                for j in range(i + 1, min(len(row), i + run) + 1):
                    part = row[i:j]
                    found.append((" ".join(w[0] for w in part), min(w[1] for w in part), min(w[2] for w in part),
                                  max(w[3] for w in part), max(w[4] for w in part)))
        result.append(found)
    return result


def find(pdf):
    pages = scan(pdf)
    found = [page_regions(p) for p in pages]
    if not any(found):
        return []
    text = lines(pdf)
    out = []
    seen = defaultdict(int)
    for boxes in found:
        for key in {tuple(round(v / 12) for v in b) for b in boxes}:
            seen[key] += 1
    repeated = {k for k, c in seen.items() if len(pages) >= 3 and c >= max(2, .4 * len(pages))}
    for n, page in enumerate(pages):
        for box in found[n]:
            if tuple(round(v / 12) for v in box) in repeated:
                continue
            inside = [(t, y0) for t, x0, y0, x1, y1 in (text[n] if n < len(text) else ())
                      if box[0] <= (x0 + x1) / 2 <= box[2] and box[1] <= (y0 + y1) / 2 <= box[3]]
            out.append((n + 1, box, (page["w"], page["h"]), [t for t, _ in inside]))
    return out[:MAX_PER_DOCUMENT]


def _beside(pdf_lines, page_no, inside):
    return [v for v in (pdf_lines[page_no - 1] if page_no <= len(pdf_lines) else ()) if v[0] not in inside and sum(map(str.isalnum, v[0])) >= 4]


def above(pdf_lines, page_no, box, inside):
    return max((v for v in _beside(pdf_lines, page_no, inside) if (v[2] + v[4]) / 2 <= box[1]), key=lambda v: v[4], default=(None,))[0]


def below(pdf_lines, page_no, box, inside):
    return min((v for v in _beside(pdf_lines, page_no, inside) if (v[2] + v[4]) / 2 >= box[3]), key=lambda v: v[2], default=(None,))[0]


if __name__ == "__main__":
    print(json.dumps(_scan(sys.argv[1])))
