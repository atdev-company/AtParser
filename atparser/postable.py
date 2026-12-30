"""Recovers tables drawn with positioned boxes."""
import re

from lxml import html as LH

_AT = {k: re.compile(r"(?:^|;)\s*%s\s*:\s*(-?\d+(?:\.\d+)?|-?\.\d+)\s*([a-z]*|%%)\s*(?:!important\s*)?(?:;|$)" % k, re.I) for k in ("left", "top", "width", "height")}
_UNIT = {"": 1, "px": 1, "pt": 4 / 3, "pc": 16, "in": 96, "cm": 37.8, "mm": 3.78, "em": 16, "rem": 16, "%": 8}
_FREE = re.compile(r"position\s*:\s*(?:static|relative|fixed|sticky)|display\s*:\s*none|visibility\s*:\s*hidden", re.I)
FRAME = re.compile(r"(?:^|;)\s*border(?:-(?:top|bottom|left|right))?\s*:(?!\s*(?:0|none)\b)", re.I)
_BLOCKS = ("table", "ul", "ol", "dl", "h1", "h2", "h3", "h4", "h5", "h6", "img", "svg", "form")
NEAR = 4
LONG = 80


def px(style, name):
    m = _AT[name].search(style)
    return float(m[1]) * _UNIT[m[2].lower()] if m and m[2].lower() in _UNIT else None


def _steps(values):
    out = []
    for v in sorted(values):
        if not out or v - out[-1] > NEAR:
            out.append(v)
    return out


def _at(steps, v):
    return max(i for i, s in enumerate(steps) if s <= v)


def _ruled(rows, cols, cells, lines):
    def gaps(steps, at):
        return sum(any(a < v <= b + NEAR for v in at) for a, b in zip(steps, steps[1:]))
    across, down = [top for top, _, w, h in lines if h <= 3 < w], [left for _, left, w, h in lines if w <= 3 < h]
    return (2 * gaps(rows, [v for v in across if rows[0] < v]) >= len(rows) - 1 or gaps(cols, down) == len(cols) - 1
            or 2 * sum(bool(FRAME.search(c.get("style") or "")) for c in cells) >= len(cells))


def _grids(boxes, lines):
    tops = _steps(top for top, _, _ in boxes)
    rows = [[] for _ in tops]
    for top, left, e in boxes:
        rows[_at(tops, top)].append((left, e))
    out, run = [], []
    for k, row in enumerate([*rows, []]):
        if len(row) > 1:
            run.append(row)
            continue
        cols, at = _steps(left for r in run for left, _ in r), tops[k - len(run):k]
        grid = [[None] * len(cols) for _ in run]
        for r, cs in enumerate(run):
            for left, e in cs:
                c = _at(cols, left)
                grid[r][c] = e if grid[r][c] is None else False
        run = []
        cells = [c for r in grid for c in r if c is not None]
        if len(grid) < 3 or any(c is False for c in cells) or len(cells) < .8 * len(grid) * len(cols):
            continue
        texts = sorted((" ".join("".join(c.itertext()).split()) for c in cells), key=len)
        if len(texts[-1]) <= LONG and (_ruled(at, cols, cells, lines) or
                                       len(cols) >= 3 and len(texts[len(texts) // 2]) <= 16 and 3 * sum(any(ch.isdigit() for ch in t) for t in texts) >= len(texts)):
            out.append(grid)
    return out


def take(root):
    for box in [e for e in root.iter("div", "section", "article", "body", "td") if len(e) >= 6]:
        cells, lines = [], []
        for e in box:
            style = e.get("style") or "" if isinstance(e.tag, str) else ""
            left, top = px(style, "left"), px(style, "top")
            if left is None or top is None or _FREE.search(style):
                continue
            if not "".join(e.itertext()).strip():
                lines.append((top, left, *(99 if v is None else v for v in (px(style, "width"), px(style, "height")))))
            elif next(e.iter(*_BLOCKS), None) is None and not (e.tail or "").strip():
                cells.append((top, left, e))
        for grid in _grids(cells, lines) if len(cells) >= 6 else ():
            table = LH.Element("table")
            next(e for e in box if any(e is c for r in grid for c in r)).addprevious(table)
            for r in grid:
                tr = LH.Element("tr")
                table.append(tr)
                for c in r:
                    td = LH.Element("td")
                    tr.append(td)
                    if c is not None:
                        c.attrib.pop("style", None)
                        td.append(c)
