"""Checks the words of a page reading against the printed page."""
import os
import re
from collections import Counter, defaultdict

from . import furniture as running, regions
from .core import _CELL, _FIG, _ROW, _TAG, _ratio, blocks, body_lines, kind, norm
from .printed import EDGE, _shape

STRICT = os.environ.get("ATPARSER_STRICT_PRINT", "1")
CHROME = {"page_header", "page_footer", "page_number"}
JUDGED = {"text", "heading", "list", "table", "checkbox"}
MESSAGES = {"notsupportedobject"}
BULLETS = "\u110b\u3147o"
COVERED = .8
GRAM = 6
CARRIER = .002
SHORT = 4
OUTLINES = 40
WHOLE = 6


class Sheet:
    def __init__(self, page, lines):
        self.lines = [(k, box) for t, *box in lines if (k := norm(t))]
        self.key = "".join(k for k, _ in self.lines)
        self.height, self.width = max(page["h"], 1), max(page["w"], 1)
        full = page["w"] * page["h"]
        self.rasters = any(o[0] == 3 and (o[3] - o[1]) * (o[4] - o[2]) >= CARRIER * full for o in page["objs"])
        paths = [max(o[3] - o[1], o[4] - o[2]) for o in page["objs"] if o[0] == 2 and o[-1] > 8]
        self.pictured = self.rasters or len(paths) >= 2
        self.outlined = sum(side <= 30 for side in paths) >= OUTLINES
        self.drawings = regions.page_regions(page)

    def carriers(self, key):
        found, share = [], 0
        for i, (k, _) in enumerate(self.lines):
            if key in k and len(key) >= 2 or min(len(k), len(key)) >= 5 and _ratio(k, key) >= .75:
                return [i]
            if len(k) >= 2 and k in key:
                found.append(i)
                share += len(k)
        return found if share >= .6 * len(key) else [] if len(key) >= 2 and key in self.key else None

    def proves(self, blocks_, found):
        if not self.lines or self.outlined:
            return False
        carried = sum(len(norm(b)) for b, f in zip(blocks_, found) if f is not None)
        return self.rasters or 2 * carried >= sum(len(norm(b)) for b in blocks_)

    def in_margin(self, i):
        y = (self.lines[i][1][1] + self.lines[i][1][3]) / 2 / self.height
        return min(y, 1 - y) <= EDGE

    def in_drawing(self, i):
        box = self.lines[i][1]
        x, y = (box[0] + box[2]) / 2, (box[1] + box[3]) / 2
        return any(a[0] <= x <= a[2] and a[1] <= y <= a[3] for a in self.drawings)


class Native:
    def __init__(self, pages):
        units = [part for page in pages for b in blocks(page) if not _FIG.fullmatch(b.strip())
                 for part in (_CELL.findall(b) if kind(b) == "table" else b.splitlines())]
        self.units = {k for u in units if (k := norm(u))}
        self.joined = "\n".join(k for page in pages for b in blocks(page) if (k := norm(b)))
        self.flat = self.joined.replace("\n", "")

    def has(self, lines, i):
        key = lines[i][0]
        if key in self.units or len(key) >= WHOLE and key in self.joined or len(key) >= 2 * WHOLE and key in self.flat:
            return True
        if len(key) > 2 and key[0] in BULLETS and (key[1:] in self.units or len(key) > WHOLE and key[1:] in self.joined):
            return True
        before, after = lines[i - 1][0] if i else "", lines[i + 1][0] if i + 1 < len(lines) else ""
        return len(before) >= 2 and before + key in self.flat or len(after) >= 2 and key + after in self.flat


def _keys(block):
    parts = _CELL.findall(block) if kind(block) == "table" else _TAG.sub("\n", block).splitlines()
    return [k for part in parts if (k := norm(part))]


def _found(block, sheet):
    keys = _keys(block)
    carried = [(k, c) for k in keys if (c := sheet.carriers(k)) is not None]
    if not keys or sum(len(k) for k, _ in carried) < .5 * sum(map(len, keys)):
        return None
    return {i for _, c in carried for i in c}


def _at_its_place(j, blocks_, found, sheet):
    claimed = {i for f in found if f for i in f}
    middle = lambda i: (sheet.lines[i][1][1] + sheet.lines[i][1][3]) / 2
    top = max((middle(i) for i in next((f for f in reversed(found[:j]) if f), ())), default=float("-inf"))
    end = min((middle(i) for i in next((f for f in found[j + 1:] if f), ())), default=float("inf"))
    if top > end:
        top, end = float("-inf"), float("inf")
    key = norm(blocks_[j])
    near = [i for i, (k, _) in enumerate(sheet.lines)
            if i not in claimed and top <= middle(i) <= end and abs(len(k) - len(key)) <= max(1, len(key) // 3)]
    alike = [i for i in near if _ratio(sheet.lines[i][0], key) >= (.4 if len(key) <= SHORT else .6)]
    if not alike and len(near) == 1 and len(key) <= SHORT:
        return set(near)
    return {max(alike, key=lambda i: _ratio(sheet.lines[i][0], key))} if alike else set()


def _renderer(block):
    lines = [line for line in _TAG.sub("\n", block).splitlines() if line.strip()]
    return bool(lines) and all(not any(c.isalpha() for c in line) or norm(line) in MESSAGES for line in lines)


def _verdict(j, blocks_, found, sheet, native):
    block, at = blocks_[j], found[j]
    if not _keys(block):
        return None
    if at is None:
        at = _at_its_place(j, blocks_, found, sheet) if kind(block) != "table" else set()
        if not at:
            return None if sheet.pictured else False
        if STRICT == "1":
            return False
    if kind(block) == "table":
        cells = _keys(block)
        return STRICT != "1" or sum(len(k) for k in cells if k in sheet.key) >= .9 * sum(map(len, cells)) and _rows_printed(block, sheet)
    if not at:
        return True
    return not (all(native.has(sheet.lines, i) for i in at) or all(sheet.in_drawing(i) for i in at)
                or all(sheet.in_margin(i) for i in at))


def _coverage(sheets, pages):
    index = defaultdict(set)
    for n, sheet in enumerate(sheets):
        for i in range(len(sheet.key) - GRAM + 1):
            index[sheet.key[i:i + GRAM]].add(n)
    total, found, at = Counter(), Counter(), 0
    for page in pages:
        for line in body_lines(page):
            key = norm(_TAG.sub(" ", line))
            parts = [key[i:i + GRAM] for i in range(0, len(key) - GRAM + 1, GRAM)]
            if not parts:
                continue
            votes = Counter(n for part in parts for n in index.get(part, ()))
            if votes:
                at = min(votes, key=lambda n: (-votes[n], abs(n - at)))
            total[at] += len(parts)
            found[at] += votes[at]
    return [found[n] / total[n] if total[n] else None for n in range(len(sheets))]


def _running(block, sheet, at, shapes):
    keys = _keys(block)
    return bool(keys and shapes) and (all(_shape(k) in shapes for k in keys)
                                      or bool(at) and all(_shape(sheet.lines[i][0]) in shapes for i in at))


def _rows_printed(block, sheet):
    for row in _ROW.findall(block):
        ranges = []
        for attrs, cell in re.findall(r"<t[dh]\b([^>]*)>(.*?)</t[dh]>", row, re.S | re.I):
            key = norm(cell)
            if len(key) < 2 or "rowspan" in attrs.lower():
                continue
            whole = [(box[1], box[3]) for k, box in sheet.lines if key in k]
            parts = [] if whole else [box for k, box in sheet.lines if len(k) >= 2 and k in key]
            ranges.append(whole or ([(min(b[1] for b in parts), max(b[3] for b in parts))] if parts else []))
        if len(ranges) >= 2 and not any(all(any(a[0] < b[1] and b[0] < a[1] for b in other) for other in ranges[1:]) for a in ranges[0]):
            return False
    return True


def judge(pdf, readings, pages, strict=False, furniture=frozenset()):
    nothing = frozenset(), frozenset()
    printed = regions.scan(pdf)
    text = regions.lines(pdf) if printed else []
    if not text or len(printed) != len(text) or len(printed) != len(readings):
        return nothing
    native, keys = Native(pages), {True: set(), False: set(), None: set()}
    sheets = [Sheet(page, lines) for page, lines in zip(printed, text)]
    strict = strict and STRICT == "1"
    furniture = furniture | running.in_print(sheets)
    covered = _coverage(sheets, pages) if strict else [None] * len(sheets)
    for reading, sheet, share in zip(readings, sheets, covered):
        whole = [b for b in blocks(reading) if kind(b) in JUDGED | CHROME and (kind(b) == "table" or not _FIG.search(b))]
        every = [_FIG.sub(" ", b) if kind(b) == "table" else b for b in whole]
        found = [_found(b, sheet) for b in every]
        proves = sheet.proves(every, found) and (share is None or share >= COVERED)
        if strict and not proves:
            keys[False].update(k for b in blocks(reading) if kind(b) in ("formula", "code") and (k := norm(b)))
        for j, b in enumerate(every):
            if kind(b) not in CHROME:
                verdict = False if (strict and kind(b) != "table" and _renderer(b) or _running(b, sheet, found[j], furniture)) else _verdict(j, every, found, sheet, native) if proves else not strict
                keys[verdict].update(k for k in (norm(b), norm(whole[j]), *(norm(line) for line in b.splitlines())) if k)
    return frozenset(keys[False] - keys[True] - keys[None]), frozenset(keys[None] - keys[True])
