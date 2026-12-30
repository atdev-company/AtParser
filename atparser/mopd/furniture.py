"""Detects text repeated on every page."""
import html
import os
import re
import zipfile

from .core import norm
from .printed import _shape

ON = os.environ.get("ATPARSER_FURNITURE", "1")
HEIGHT, WIDTH = .02, .03
_PARTS = {
    "pptx": (re.compile(r"ppt/slide(?:Masters|Layouts)/[^/]+\.xml"), None, "a:p", "a:t"),
    "docx": (re.compile(r"word/(?:header|footer)\d*\.xml"), None, "w:p", "w:t"),
    "odp": (re.compile(r"styles\.xml"), "office:master-styles", "text:(?:p|h)", None),
    "odt": (re.compile(r"styles\.xml"), "office:master-styles", "text:(?:p|h)", None),
    "hwpx": (re.compile(r"Contents/section\d+\.xml"), "hp:(?:header|footer)", "hp:p", "hp:t"),
}


def in_file(path, fmt):
    if ON != "1" or fmt not in _PARTS or not path:
        return frozenset()
    member, scope, line, run = _PARTS[fmt]
    found = set()
    try:
        with zipfile.ZipFile(path) as z:
            for info in z.infolist():
                if not member.fullmatch(info.filename) or info.file_size > 20_000_000:
                    continue
                xml = z.read(info).decode("utf-8", "replace")
                for part in re.findall(rf"<(?:{scope})\b.*?</(?:{scope})>", xml, re.S) if scope else [xml]:
                    for p in re.findall(rf"<(?:{line})(?:\s[^>]*)?>(.*?)</(?:{line})>", part, re.S):
                        text = "".join(re.findall(rf"<{run}(?:\s[^>]*)?>([^<]*)", p)) if run else re.sub(r"<[^>]*>", "", p)
                        if len(k := norm(html.unescape(text))) >= 2:
                            found.add(_shape(k))
    except (OSError, zipfile.BadZipFile, KeyError, RuntimeError):
        return frozenset()
    return frozenset(found)


def in_print(sheets):
    if ON != "1":
        return frozenset()
    seen, found = {}, set()
    for n, sheet in enumerate(sheets):
        for key, (x0, y0, x1, y1) in sheet.lines:
            if len(key) < 2 or not any(c.isalpha() for c in key):
                continue
            shape, at = _shape(key), ((y0 + y1) / 2 / sheet.height, x0 / sheet.width, x1 / sheet.width)
            for m, other in seen.get(shape, ()):
                if m != n and abs(at[0] - other[0]) <= HEIGHT and min(abs(at[1] - other[1]), abs(at[2] - other[2]),
                                                                    abs(at[1] + at[2] - other[1] - other[2]) / 2) <= WIDTH:
                    found.add(shape)
                    break
            seen.setdefault(shape, []).append((n, at))
    return frozenset(found)
