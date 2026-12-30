"""Page merge for reflowable input such as web pages, books and mail."""
from __future__ import annotations

from .core import blocks, kind, merge_page
from .standard import normalize

_CHROME = {"page_header", "page_number", "page_footer"}


def _section(source: str, reading: str) -> str:
    seen = [b for b in blocks(reading) if kind(b) not in _CHROME]
    return merge_page(source, "\n\n".join(seen), styled=True) if seen else source


def _parts(source, views):
    if len(views) < 2 or any(span is None for span, _ in views):
        return None
    native = blocks(source)
    breaks = []
    end = 0
    for k, ((left, right), _) in enumerate(views):
        if not (0 <= left < right <= len(native)) or right < end:
            return None
        if k and left == end:
            breaks.append((left, k))
        end = right
    if not breaks:
        return None
    out, a, b = [], 0, 0
    for i, j in [*breaks, (len(native), len(views))]:
        out.append(_section("\n\n".join(native[a:i]), normalize("\n\n".join(text for _, text in views[b:j] if text))))
        a, b = i, j
    return "\n\n".join(out)


def merge(fmt: str, native: list[str], ocr: list[str], *, physical=None) -> list[str]:
    result = []
    for i in range(max(len(native), len(ocr))):
        source = native[i] if i < len(native) else ""
        reading = ocr[i] if i < len(ocr) else ""
        if not source.strip() or not reading.strip():
            result.append(source if source.strip() else reading)
        else:
            parts = _parts(source, physical.get(i + 1, ()) if physical else ())
            result.append(parts if parts is not None else _section(source, reading))
    return result
