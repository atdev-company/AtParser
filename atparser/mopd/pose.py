"""Second opinion on whether a picture is a document."""
import os

import numpy as np
from PIL import Image

from . import core, docpic, poster, salvage
from .poster import numbered, running
from .standard import normalize

_ON = os.environ.get("ATPARSER_POSE", "1")
_WITNESSES = set(os.environ.get("ATPARSER_POSE_WITNESSES", "look,page").split(","))
_KEEP = set(os.environ.get("ATPARSER_POSE_KEEP", "table,running").split(","))
HELD = .25
COLOUR = .05
FIRM = {"table", "formula", "code", "receipt", "listed", "typed"}
FIXED = .67
_TEXT = os.environ.get("ATPARSER_POSE_TEXT", "1")
ENOUGH = poster.SHEET
SOME = 8
INSIDE = .25


def coloured(image, side=640):
    scale = min(1.0, side / max(image.size))
    a = np.asarray(image.convert("RGB").resize([max(1, round(v * scale)) for v in image.size], Image.BOX)).astype(int)
    span = a.max(axis=2) - a.min(axis=2)
    return float(((span > 50) & (span > .35 * a.max(axis=2))).mean())


def _words(block):
    lines = core._CELL.findall(block) if core.kind(block) == "table" else core._TAG.sub("\n", block).splitlines()
    return [k for line in lines if len(k := core.norm(line)) >= 4]


def held(parts, pages):
    words = [k for b in parts for k in _words(b)]
    total = sum(map(len, words))
    best = 0
    for page in pages:
        figures = [core.norm(m[0]) for m in core._FIG.finditer(page)]
        best = max(best, sum(len(k) for k in words if any(k in f for f in figures)))
    return best / total if total else 0.0


def in_body(parts, image=None):
    reading = "\n\n".join(parts)
    verdict = docpic.read_as(reading, image)
    if verdict:
        return docpic.why(reading, image) if verdict[0] == "body" else None
    return "form" if docpic.by_form(parts) else None


def fixed(parts):
    body = [(core.kind(b), len(core.norm(b))) for b in parts if core.kind(b) != "figure"]
    return sum(n for k, n in body if k in ("table", "code", "formula")) >= FIXED * sum(n for _, n in body)


def nothing_but_text(parts, rule):
    figures = [b for b in parts if core.kind(b) == "figure"]
    lines = [line for b in parts for line in poster.plain(b)]
    size = sum(len(core.norm(line)) for line in lines)
    if rule == "written" and not any(core.kind(b) == "heading" for b in parts):
        return size >= ENOUGH[0] or len(lines) >= SOME
    types = {t.lower() for f in figures for t in core._TYPE.findall(f)}
    inside = sum(len(core.norm(line)) for f in figures for line in poster.plain(f))
    return (len(figures) <= 2 and types <= docpic._MARKS | {"other"} and size >= ENOUGH[0] and len(lines) >= ENOUGH[1] and inside <= INSIDE * size)


def is_picture(parts, image, pages):
    rule = in_body(parts, image)
    if not rule or rule in FIRM or poster.unpacked(parts) or ("table" in _KEEP and fixed(parts)) or coloured(image) < COLOUR:
        return False
    if "page" in _WITNESSES and held(parts, pages) >= HELD:
        return True
    if "look" not in _WITNESSES or "running" in _KEEP and (running(parts) or numbered(parts)) or _TEXT != "0" and nothing_but_text(parts, rule):
        return False
    if rule != "form" and docpic.Pixels(image).paper():
        return False
    return not poster.on_paper(image)


def figure(parts):
    kinds = {k for b in parts if core.kind(b) == "figure" for k in core._TYPE.findall(b)}
    return poster.figure(parts, kinds.pop() if len(kinds) == 1 and kinds <= {"chart", "flow_chart", "map", "natural_image"} else "infographic")


class Reader:
    def __init__(self, reader, pages, unsafe=None):
        self._reader, self._pages, self._unsafe = reader, [normalize(p) for p in pages if p], unsafe
        self.batch_size = reader.batch_size

    def read(self, images):
        return [self._second(result, image) for result, image in zip(self._reader.read(images), images)]

    def _second(self, result, image):
        if self._unsafe and self._unsafe.search(result["raw"]):
            return result
        raw = result["raw"].strip()
        parts = core.blocks(normalize(salvage.repair(raw) if result.get("violations") else raw))
        if not is_picture(parts, image, self._pages):
            return result
        return dict(result, raw=figure(parts), transcribed=result["raw"])


def second(reader, pages, native=(), unsafe=None):
    if _ON != "1" or not any(pages) or any('data-ocr="needed"' in page for page in native):
        return reader
    return Reader(reader, pages, unsafe)
