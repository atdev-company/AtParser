"""Merges page readings with parsed documents."""
from __future__ import annotations

import os
import re
from bisect import bisect_left
from collections import Counter
from itertools import zip_longest

from .alignment import PageIndex
from .core import blocks, kind, merge_page, norm
from .printed import _shape


_PROSE = {"heading", "list", "text"}
_CHROME = {"page_header", "page_footer", "page_number"}
_NOTE = re.compile(r"\[\^e?[0-9]+\]:?")
_CID = re.compile(r"(?:\(cid:\d+\)|\ufffd|\s)+", re.I)


def _visible(block: str) -> str:
    return norm(_NOTE.sub("", block))


def _align(source: list[list[str]], pages: list[str]) -> list[list[str]]:
    result = [[] for _ in source]
    if len(source) == 1:
        return [[b for page in pages for b in blocks(page)]]
    index = PageIndex((pos, _visible(b)) for pos, page in enumerate(source)
                      for b in page if kind(b) in _PROSE or kind(b) == "table")
    titles = {_visible(b) for page in source for b in page if kind(b) == "heading"}
    titles = {t for t in titles if len(t) >= 8 and not t.isdecimal()}
    longest = max(map(len, titles), default=0)
    for i, page in enumerate(pages):
        parts = blocks(page)
        if not parts:
            continue
        if len(source) == len(pages) and not any(_visible(b) for b in source[i]):
            result[i].extend(parts)
            continue
        anchors = {}
        for j, part in enumerate(parts):
            if kind(part) not in _PROSE and kind(part) != "table":
                continue
            key = _visible(part)
            pos = index.lookup(key)
            if pos is None and titles and key not in index.exact and kind(part) in _PROSE:
                candidates = set()
                prefix = ""
                for word in part.split():
                    prefix += _visible(word)
                    if len(prefix) > longest:
                        break
                    if prefix in titles:
                        candidates.add(index.exact.get(prefix))
                if len(candidates) == 1:
                    pos = candidates.pop()
            if pos is not None:
                anchors[j] = pos
        fallback = round(i * (len(source) - 1) / max(1, len(pages) - 1))
        indices = list(anchors)
        for j, part in enumerate(parts):
            if not indices:
                pos = fallback
            else:
                k = bisect_left(indices, j)
                nearby = indices[max(0, k - 1):k + 1]
                pos = anchors[min(nearby, key=lambda a: abs(a - j))]
            result[pos].append(part)
    return result


def _running(pages: list[str]) -> set[str]:
    seen = Counter()
    for page in pages:
        src = [b for b in blocks(page) if kind(b) in {"text", "list"}]
        seen.update({_shape(norm(b)) for b in (*src[:2], *src[-2:])})
    return {k for k, n in seen.items() if k and n >= 2}


def _pdf(source: str, reading: str, running) -> str:
    from .standard import normalize, scan_placeholder
    if not reading.strip():
        return source
    if scan_placeholder(source):
        source = ""
    reading = normalize(reading)
    if not source.strip():
        return reading
    src = blocks(source)
    seen = blocks(reading)
    if any(kind(b) not in _CHROME and norm(b) for b in seen):
        src = [b for b in src if kind(b) != "text" or not _CID.fullmatch(b)]
    lifted = []
    for i, margin in (((0, seen), (-1, reversed(seen))) if os.environ.get("ATPARSER_LIFT", "1") == "1" else ()):
        for b in margin:
            role = kind(b)
            if role not in _CHROME or (role == "page_header") != (i == 0):
                continue
            if src and (kind(src[i]) == "text" or
                        (role == "page_number" and kind(src[i]) == "list")):
                if norm(src[i]) == norm(b) and norm(b) and _shape(norm(b)) in running:
                    lifted.append(src.pop(i))
    return merge_page("\n\n".join(src), reading, furniture=lifted)


def merge(fmt: str, native: list[str], ocr: list[str]) -> list[str]:
    if fmt == "pdf":
        running = _running(native)
        return [_pdf(a, b, running) for a, b in zip_longest(native, ocr, fillvalue="")]
    if not native:
        return list(ocr)
    source = [blocks(page) for page in native]
    return [merge_page("\n\n".join(blocks_), "\n\n".join(reading), styled=True) if reading else page
            for page, blocks_, reading in zip(native, source, _align(source, ocr))]
