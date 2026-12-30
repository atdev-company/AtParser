"""Chooses between two readings of a drawing by its labels."""
import html
import os
import re

from . import core, lettering, letters, render, values

_ON = os.environ.get("ATPARSER_CODES", "1")
FEWEST = 2
FEW = 3
SHARE = .5
_LOOK = os.environ.get("ATPARSER_CODES_LOOK", "1")
_WHOLE = re.compile(r"\d{3,}")

_CODE = re.compile(r"(?<![\w.,])[^\W\d_]{1,6}[-‐‑–]?(\d{2,})(?![\w.,]\d|\w)")
_BARE = re.compile(r"(?<![\w.,\-‐‑–])\d[\d,]*(?:\.\d+)?(?![\w\-‐‑–]|[.,]\d)")
_NUMBER = re.compile(r"\d[\d,]*")
_SAID = re.compile(r"\s*<picture_description\b.*?</picture_description\s*>", re.I | re.S)
_ROW = re.compile(r"<tr\b[^>]*>(.*?)</tr\s*>", re.I | re.S)


def _plain(value):
    return " ".join(html.unescape(core._TAG.sub(" ", value)).split())


def print_only(reading):
    return _SAID.sub("", reading)


def _words(reading):
    reading = print_only(reading)
    text = core._TAG.sub("", re.sub(r"</t[dhr]\s*>|<br\s*/?>|</(?:picture_text|figcaption)\s*>", "\n", reading, flags=re.I))
    return [v for line in html.unescape(text).splitlines() if (v := line.strip())]


def _cells(value):
    names, numbers = [], []
    for child in core._CHILD.finditer(core._FIG.search(value)[2]):
        if child[1].lower() != "table":
            continue
        for row in _ROW.findall(child[0])[1:]:
            cells = [v for v in map(_plain, core._CELL.findall(row)) if v]
            numbers += [v.replace(",", "") for v in cells if _NUMBER.fullmatch(v)]
            names += [cells[0]] if cells and not _NUMBER.fullmatch(cells[0]) else []
    return names, numbers


def titled(picture):
    return letters.below_first_line(picture) is not None


def view(picture):
    rest = letters.below_first_line(picture)
    return render.on_page(picture if rest is None else rest)


def _values(value):
    return [v for child in core._CHILD.finditer(core._FIG.search(value)[2]) if child[1].lower() == "table"
            for row in _ROW.findall(child[0])[1:] for v in map(_plain, core._CELL.findall(row)[1:]) if v]


def doubted(value, second):
    if _ON != "1" or _LOOK != "1" or not lettering.whole(value):
        return False
    values_ = _values(value)
    numbers = [v.replace(",", "") for v in values_ if _NUMBER.fullmatch(v)]
    if len(numbers) < FEW:
        return False
    if len(numbers) == len(values_) and all(map(_WHOLE.fullmatch, numbers)) and len(set(map(len, numbers))) == 1:
        return True
    given = {n.replace(",", "") for v in _words(second) for n in _NUMBER.findall(v)}
    return sum(n in given for n in numbers) < SHARE * len(numbers)


def disproved(value, other):
    if not core._FIG.search(value) or "<table" not in value.lower():
        return False
    names, numbers = _cells(value)
    numbers = set(numbers)
    words = _words(other)
    found = {m[0]: m[1] for v in words for m in _CODE.finditer(v)}
    codes = set(found.values())
    alone = {n.replace(",", "") for v in words for n in _BARE.findall(_CODE.sub(" ", v))}
    if len(numbers & codes - alone) < max(FEWEST, SHARE * len(numbers)):
        own = core.norm(" ".join(_words(value)))
        new = [c for c in found if core.norm(c) not in own]
        few = max(FEWEST, SHARE * len(names))
        printed = {n.replace(",", "") for v in core._CHILD.finditer(core._FIG.search(value)[2]) if v[1].lower() == "picture_text" for n in _NUMBER.findall(_plain(v[0]))}
        if not numbers or numbers & (codes | alone) or len(new) < few and (len(found) < few or alone - printed):
            return False
    keys = [core.norm(v) for v in words]
    held = sum(any(core.norm(n) in k for k in keys) for n in names if core.norm(n))
    return held >= SHARE * len(names)


def pick(value, other, body):
    if _ON != "1" or not lettering.whole(value) or not disproved(value, other):
        return value
    inner = values.inside(core.blocks(other))
    first = core._FIG.search(value)
    printed = "".join(c[0] for c in core._CHILD.finditer(first[2]) if c[1].lower() == "picture_text")
    seen = core._FIG.search(other)
    kind = seen and core._TYPE.search(seen[1])
    tag = f"<figure{first[1]}>"
    if kind:
        tag = core._TYPE.sub(f'data-type="{kind[1]}"', tag, count=1)
    captions = [c[0] for c in core._CHILD.finditer(first[2]) if c[1].lower() == "figcaption" and core.norm(_plain(c[0])) not in core.norm(_plain(inner))]
    made = "\n".join([tag, *captions, inner, "</figure>"])
    return lettering.more(made, f"<figure>{printed}</figure>", body) if printed else made
