"""Final adjustments of what a page shows in other ways than Markdown does."""
import hashlib
import html
import os
import re

from ..figvlm import _A_SRC as _SRC
from . import lettering, regions, render
from .core import _FIG, blocks, kind, norm
from .evidence import OUTLINES

ON = os.environ.get("ATPARSER_FINISH", "1")
LETTER = 30
SIDE = 64
PAGE = '<figure data-kind="image" data-bbox="0.000,0.000,1.000,1.000" data-ocr="needed"></figure>'
_RUNNING = {"page_header", "page_footer", "page_number"}
_NOTE = re.compile(r"<!--.*?-->", re.S)
_BOX = re.compile(r'\bdata-bbox="([\d.]+),([\d.]+),([\d.]+),([\d.]+)"')
_WORDS = re.compile(r"<(?:picture_text|table|figcaption)\b", re.I)


def _letters_beside(sheet, page):
    w, h = sheet["w"], sheet["h"]
    boxes = [(float(a) * w - 2, float(b) * h - 2, float(c) * w + 2, float(d) * h + 2) for a, b, c, d in _BOX.findall(page)]
    count = 0
    for typ, left, top, right, bottom, *_, segments in sheet["objs"]:
        if typ == 2 and segments > 8 and max(right - left, bottom - top) <= LETTER:
            x, y = (left + right) / 2, (top + bottom) / 2
            count += not any(a <= x <= c and b <= y <= d for a, b, c, d in boxes)
    return count


def whole_pages(path, native):
    bare = [n for n, page in enumerate(native) if 'data-ocr="needed"' not in page and not norm(_NOTE.sub("", _FIG.sub("", page)))]
    if ON != "1" or not bare:
        return native
    sheets = regions.scan(path)
    if len(sheets) != len(native):
        return native
    return [PAGE if n in bare and _letters_beside(sheets[n], page) >= OUTLINES else page for n, page in enumerate(native)]


def _places(page, parts):
    at, result = 0, []
    for part in parts:
        start = page.find(part, at)
        if start < 0:
            return None
        at = start + len(part)
        result.append((start, at))
    return result


def title_first(pages):
    n = next((n for n, page in enumerate(pages) if page.strip()), None)
    if ON != "1" or n is None:
        return pages
    page = pages[n]
    parts = blocks(page)
    k = next((i for i, part in enumerate(parts) if kind(part) not in _RUNNING), len(parts))
    if not k or k == len(parts) or kind(parts[k]) != "heading":
        return pages
    places = _places(page, parts[:k + 1])
    if not places:
        return pages
    title = page[places[k][0]:places[k][1]]
    lines = page[places[0][0]:places[k - 1][1]]
    result = list(pages)
    result[n] = page[:places[0][0]] + title + "\n\n" + lines + page[places[k][1]:]
    return result


def letters(pages, resolver):
    if ON != "1" or not resolver.drawings:
        return pages

    def one(m):
        src = _SRC.search(m[1])
        drawing = resolver.drawings.get(html.unescape(src[1])) if src else None
        return lettering.exact(m[0], drawing["lines"]) if drawing else m[0]
    return [_FIG.sub(one, page) for page in pages]


def _bullet(block, n, resolver):
    figure = _FIG.fullmatch(block.strip())
    if not figure or _WORDS.search(figure[2]):
        return None
    try:
        raw = resolver(figure[1], n)
        if not raw or max(render.rgb(raw).size) > SIDE:
            return None
    except (OSError, SyntaxError, ValueError, render.Image.DecompressionBombError):
        return None
    return hashlib.sha1(raw).hexdigest()


def _item_marks(page, n, resolver):
    parts = blocks(page) if page.count("<figure") >= 2 else []
    keys = {i: key for i in range(1, len(parts)) if kind(parts[i]) == "figure" and kind(parts[i - 1]) == "list" and (key := _bullet(parts[i], n, resolver))}
    marks = [i for i, key in keys.items() if list(keys.values()).count(key) >= 2]
    places = _places(page, parts) if marks else None
    for i in reversed(marks if places else []):
        end = places[i + 1][0] if i + 1 < len(parts) and kind(parts[i + 1]) == "list" else places[i][1]
        page = page[:places[i - 1][1]] + ("\n" + re.search(r"[^\S\n]*\Z", page[places[i][1]:end])[0] if end > places[i][1] else "") + page[end:]
    return page


def picture_bullets(pages, resolver):
    if ON != "1":
        return pages
    result = []
    for n, page in enumerate(pages, 1):
        page = _item_marks(page, n, resolver)
        parts = blocks(page) if page.count("<figure") >= 2 else []
        pair = [kind(a) == "figure" and kind(b) == "text" and not b.lstrip().startswith("<") for a, b in zip(parts, parts[1:])] + [False, False, False]
        runs, i = [], 0
        while i < len(parts):
            j = i
            if pair[i] and pair[i + 2] and (key := _bullet(parts[i], n, resolver)):
                j = i + 2
                while pair[j] and _bullet(parts[j], n, resolver) == key:
                    j += 2
            if j - i >= 4:
                runs.append((i, j))
            i = max(j, i + 1)
        places = _places(page, parts) if runs else None
        for i, j in reversed(runs if places else []):
            items = "\n".join("- " + "\n  ".join(line.strip() for line in part.splitlines()) for part in parts[i + 1:j:2])
            page = page[:places[i][0]] + items + page[places[j - 1][1]:]
        result.append(page)
    return result
