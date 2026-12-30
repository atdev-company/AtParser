"""Merges page readings with slides and worksheets."""
from __future__ import annotations

import os
import re
from collections import Counter
from itertools import zip_longest

from .alignment import PageIndex, ordered_anchors
from . import drawn
from .core import blocks, body_lines, kind, merge_figure, merge_page, new_words, norm

_CELL = re.compile(r"<(?:th|td)\b[^>]*>(.*?)</(?:th|td)>", re.I | re.S)
_CAPTION = re.compile(r"<caption\b[^>]*>.*?</caption>", re.I | re.S)
_CHART = re.compile(r"""\bdata-(?:kind|type)=["'](?:\w+_)?chart["']""", re.I)
_WORDS = {"text", "heading", "list"}
_SLIDES, _SHEETS = {"ppt", "pptx", "odp"}, {"xls", "xlsx", "ods"}
_SHEET_GRID = os.environ.get("ATPARSER_SHEET_GRID", "1")


def _title(page: str) -> str:
    for part in blocks(page):
        if kind(part) in ("heading", "text"):
            return norm(part)
        if kind(part) not in ("page_header", "page_number"):
            break
    return ""


def _slide_pairs(native, ocr):
    index = PageIndex((i, norm(b)) for i, page in enumerate(native)
                      for b in blocks(page) if kind(b) in _WORDS)
    titles = [_title(page) for page in native]
    counts = Counter(titles)
    named = {t: i for i, t in enumerate(titles) if t and not t.isdecimal() and counts[t] == 1}
    positions = {}
    for j, page in enumerate(ocr):
        title = _title(page)
        if title in named:
            positions[j] = named[title]
            continue
        votes = Counter()
        for key in {norm(b) for b in blocks(page) if kind(b) in _WORDS}:
            target = index.lookup(key)
            if target is not None:
                votes[target] += 1
        top = votes.most_common(2)
        if len(top) == 1 or (len(top) == 2 and top[0][1] > top[1][1]):
            positions[j] = top[0][0]
    a = b = 0
    for j, i in ordered_anchors(positions):
        yield from zip_longest(native[a:i], ocr[b:j], fillvalue="")
        yield native[i], ocr[j]
        a, b = i + 1, j + 1
    yield from zip_longest(native[a:], ocr[b:], fillvalue="")


def _chart_tables(source, reading):
    charts = [i for i, s in enumerate(source) if kind(s) == "figure" and _CHART.search(s)]
    found = [i for i, s in enumerate(reading) if kind(s) == "figure" and _CHART.search(s)]
    if not charts or not found:
        return
    caches = {i: source[i+1] for i in charts if i+1 < len(source) and kind(source[i+1]) == "table"}
    if not caches:
        return

    def owners(tables):
        labels = {}
        for n, table in tables.items():
            for key in _cell_keys(table):
                if any(c.isalpha() for c in key) and labels.setdefault(key, n) != n:
                    labels[key] = None
        return labels

    src = owners(caches)
    seen = owners({j: reading[j] for j in found})
    pairs = {(src[k], seen[k]) for k in src.keys() & seen.keys()
             if src[k] is not None and seen[k] is not None}
    if len(charts) == len(found) == 1 and not (src.keys() and seen.keys()):
        pairs.add((charts[0], found[0]))
    left, right = Counter(i for i, _ in pairs), Counter(j for _, j in pairs)
    for i, j in sorted(pairs):
        if left[i] != 1 or right[j] != 1:
            continue
        if i + 1 >= len(source) or kind(source[i + 1]) != "table":
            continue
        chart = reading[j]
        start = chart.find("<table")
        if start < 0 or chart.count("<table") != 1 or chart.count("</table>") != 1:
            continue
        end = chart.index("</table>") + len("</table>")
        if drawn._KEEP_NATIVE == "1":
            body = [line for part in source if part for line in body_lines(part)]
            source[i] = merge_figure(source[i], new_words(chart[:start] + chart[end:], body)[0])
            reading[j] = ""
            continue
        source[i] = merge_figure(source[i], chart[:start] + caches[i] + chart[end:])
        source[i + 1] = reading[j] = ""


def _slide(page, scan):
    if not page.strip() or not scan.strip():
        return page if page.strip() else scan
    source, reading = blocks(page), blocks(scan)
    _chart_tables(source, reading)
    return merge_page(_join(source), _join(reading), slide=True)


def _join(parts):
    return "\n\n".join(s for s in parts if s.strip())


def _cell_keys(page):
    return {norm(m.group(1)) for m in _CELL.finditer(page) if m.group(1).strip()}


def _by_sheet(native, ocr):
    if len(native) == 1:
        return [ocr]
    titles = [_title(s) for s in native]
    counts = Counter(titles)
    named = {name: i for i, name in enumerate(titles) if name and counts[name] == 1}
    owners = {}
    for i, sheet in enumerate(native):
        for key in _cell_keys(sheet):
            if key and not key.isdigit():
                if owners.setdefault(key, i) != i:
                    owners[key] = None
    buckets = [[] for _ in native]
    anchors = {}
    for j, page in enumerate(ocr):
        if not page.strip():
            continue
        hints = [norm(s) for s in blocks(page) if kind(s) in ("heading", "page_header", "text")]
        title = next((v for v in hints if v in named), None)
        if title is not None:
            anchors[j] = named[title]
            continue
        votes = Counter(owners[k] for k in _cell_keys(page) | set(hints) if owners.get(k) is not None)
        winners = votes.most_common(2)
        if len(winners) == 1 or (len(winners) == 2 and winners[0][1] > winners[1][1]):
            anchors[j] = winners[0][0]
    start, sheet = 0, 0
    for stop, target in [*anchors.items(), (len(ocr), len(native))]:
        for j in range(start, stop):
            offset = (j - start) * max(0, target - sheet) // (stop - start)
            buckets[sheet + offset].append(ocr[j])
        start, sheet = stop, target
    return buckets


def _sheet(page, scans):
    if not scans or not any(s.strip() for s in scans):
        return page
    if not page.strip():
        return _join(scans)
    source = blocks(page)
    reading = [s for scan in scans for s in blocks(scan)]
    _chart_tables(source, reading)
    grids = [i for i, s in enumerate(source) if s and kind(s) == "table"]
    keys = _cell_keys(page)
    has_image = any(s and kind(s) == "figure" and not _CHART.search(s) for s in source)
    known = keys | {k for s in source if s for line in body_lines(s) if (k := norm(line))}
    kept = []
    for part in reading:
        tag = kind(part)
        if tag == "table" and not grids and _SHEET_GRID == "1" and "<figure" not in part.lower():
            cells = [k for m in _CELL.finditer(part) if (k := norm(m.group(1)))]
            if sum(k in known for k in cells) >= .85 * len(cells):
                continue
        if tag == "table" and grids and "<figure" in part.lower():
            kept.append(part)
            continue
        if tag == "table" and grids:
            if has_image:
                labels = {v for v in _cell_keys(part) if len(v) >= 2 and not v.isdigit()}
                if len(labels) >= 2 and labels.isdisjoint(keys):
                    kept.append(f'<figure data-type="other">{part}</figure>')
                    continue
            if len(grids) == 1:
                i = grids[0]
                caption = _CAPTION.search(part)
                if caption and not _CAPTION.search(source[i]) and norm(caption[0]) not in norm(page):
                    pos = source[i].index(">") + 1
                    source[i] = source[i][:pos] + caption[0] + source[i][pos:]
            continue
        kept.append(part)
    return merge_page(_join(source), _join(kept), styled=_SHEET_GRID == "1")


def merge(fmt: str, native: list[str], ocr: list[str]) -> list[str]:
    if not native or not any(p.strip() for p in native):
        return list(ocr) if any(p.strip() for p in ocr) else list(native)
    if not any(p.strip() for p in ocr):
        return list(native)
    if fmt in _SLIDES:
        return [_slide(page, scan) for page, scan in _slide_pairs(native, ocr)]
    if fmt in _SHEETS:
        return [_sheet(page, scans) for page, scans in zip(native, _by_sheet(native, ocr))]
    if fmt == "csv":
        return list(native)
    raise ValueError(f"Unsupported Office format {fmt!r}")
