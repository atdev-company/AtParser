"""Handles drawn figures that a page reading returns as plain lines."""
import os
import re
import tempfile
from pathlib import Path

from .. import figvlm
from . import core, pairs, printweb, regions, render, tiles, values

_BOXES = os.environ.get("ATPARSER_KNOWN_PICTURES", "1")
SIDE = 1800
PLAIN = {"text", "table", "plain_text"}
SLIDES = {"ppt", "pptx", "odp"}
_KEEP_NATIVE = os.environ.get("ATPARSER_KEEP_NATIVE", "1")
_OWN_PAGE = os.environ.get("ATPARSER_DRAWN_OWN_PAGE", "1")


def _keys(lines):
    return [k for t in lines if len(k := core.norm(t)) >= 2]


def _same(k, held):
    return k in held or any(abs(len(h) - len(k)) <= 2 + len(k) // 4 and core._ratio(k, h) >= .85 for h in held)


def _read_already(k, held):
    return _same(k, held) or any(k in h for h in held)


def _typed_figure(text):
    figures = [b for b in core.blocks(text) if core._FIG.search(b)]
    for block in figures:
        m = core._TYPE.search(block)
        if m and m[1].lower() not in PLAIN and re.search(r"<(?:picture_text|table)\b", block, re.I):
            return block
    return None


def _lines_of(block):
    return [line for line in core._TAG.sub("\n", block).splitlines() if line.strip()]


def _open_slot(block):
    m = core._FIG.search(block)
    return bool(m and figvlm._A_KIND.search(m[1]) and not core._CHILD.search(m[2]) and m[0].strip() == block.strip())


def _fill(parts, at, figure):
    for i in (at - 1, at):
        if 0 <= i < len(parts) and _open_slot(parts[i]):
            return i, core.merge_figure(parts[i], figure)
    return None


def _cells(table, figure, spots):
    lettering = core._CHILD.sub(lambda c: c[0] if c[1].lower() in ("picture_text", "figcaption") else "", figure)
    lines = [k for line in _lines_of(lettering) if (k := core.norm(line))]
    runs = [s[1:5] for s in spots if (k := core.norm(s[0])) and any(k in line for line in lines)]

    def part(box):
        return any(run != box and run[0] <= box[0] + 1 and run[1] <= box[1] + 1 and run[2] >= box[2] - 1 and run[3] >= box[3] - 1 for run in runs)
    alone = {core.norm(s[0]) for s in spots if not part(s[1:5])}
    cells = [core._TAG.sub(" ", c).strip() for c in re.findall(r"(?is)<t[dh]\b[^>]*>(.*?)</t[dh]\s*>", table)]
    cells = dict.fromkeys(c for c in cells if (key := core.norm(c)) and key in alone and key not in lines)
    return "<picture_text>" + "\n".join(cells) + "</picture_text>" if cells else ""


def _data(figure, spots, pages):
    typ = core._TYPE.search(figure)[1].lower()
    chart = typ.endswith("chart") and typ not in ("flow_chart", "navigation_chart")
    bare = lambda f: core._CHILD.sub(lambda c: "" if c[1].lower() == "table" else c[0], f)
    if spots and chart:
        for read in (figure, values.units(figure)):
            if table := pairs.table(read, spots, pages):
                return bare(read), table, True
        if table is not None:
            return core._CHILD.sub(lambda c: _cells(c[0], figure, spots) if c[1].lower() == "table" else c[0], figure), "", True
    listed = values.rows(figure)
    if spots and listed != figure and (rows := pairs.proven(listed, spots, pages)) and not pairs.written(rows, pages):
        return bare(listed), pairs.table(listed, spots, pages), True
    return figure, "", chart


def _add_beside(pages, figure, inside, anchor, spots=(), below=None, sheet=None):
    held = set(_keys(inside))
    figure, data, chart = _data(figure, spots, pages)
    figure, printed = core.new_words(figure, [line for page in pages for line in core.body_lines(page)])
    if data:
        end = figure.index("<picture_description") if "<picture_description" in figure else figure.rindex("</figure")
        figure = figure[:end].rstrip() + "\n" + data + "\n" + figure[end:]
    if not printed and not chart and not core.is_diagram(figure):
        return None
    at = None
    for p, page in enumerate(pages):
        if sheet is not None and p != sheet and _OWN_PAGE == "1":
            continue
        covered = [b for b, block in enumerate(core.blocks(page)) if core.kind(block) in ("text", "list") and not core._FIG.search(block)
                   and (keys := [k for line in block.splitlines() if (k := core.norm(line))]) and all(_same(k, held) for k in keys)]
        if covered and (at is None or len(covered) > at[2]):
            at = (p, covered[-1] + 1, len(covered))
    if at is None:
        at = _by_lines(pages, anchor, below, sheet)
    if at is None:
        return None
    p, b = at[:2]
    parts = core.blocks(pages[p])
    slot = _fill(parts, b, figure)
    names = {core.norm(v) for v in re.findall(r"<tr><td>(.*?)</td>", data)[1:]}
    charts = _native_charts(parts) if chart else {}
    if charts and (not names or any(names <= cells for cells in charts.values())):
        empty = [i for i in charts if _open_slot(parts[i])]
        if len(empty) != 1:
            return None
        described = core._CHILD.sub(lambda c: "" if c[1].lower() == "table" else c[0], figure)
        slot = empty[0], core.merge_figure(parts[empty[0]], described)
    if slot:
        parts[slot[0]] = slot[1]
    elif core._CHILD.search(figure):
        parts.insert(b, figure)
    else:
        return None
    result = list(pages)
    result[p] = "\n\n".join(parts)
    return result, 0


def _native_charts(parts):
    behind = {i: next((c for c in parts[i + 1:i + 5] if core.kind(c) in ("table", "figure", "heading")), "") for i, b in enumerate(parts[:-1])
              if core.kind(b) == "figure" and 'data-kind="chart"' in b}
    return {i: {core.norm(v) for v in core._CELL.findall(b) or re.split(r"[|\n]", b)} for i, b in behind.items() if core.kind(b) == "table"}


def _place(pages, figure, inside, anchor, spots=(), below=None, sheet=None):
    if _KEEP_NATIVE == "1":
        return _add_beside(pages, figure, inside, anchor, spots, below, sheet)
    held = set(_keys(inside))
    own = {k for line in core.picture_lines([figure]) if len(k := core.norm(line)) >= 2}
    best = None
    for p, page in enumerate(pages):
        covered = []
        for b, block in enumerate(core.blocks(page)):
            if core._FIG.search(block) or core.kind(block) not in ("text", "list") or "<" in block:
                continue
            keys = [k for line in block.splitlines() if (k := core.norm(line))]
            if keys and all(_same(k, held) for k in keys):
                covered.append(b)
        if covered and (best is None or len(covered) > len(best[1])):
            best = (p, covered)
    if best:
        p, covered = best
        parts = core.blocks(pages[p])
        flat = core.norm(core._TAG.sub("\n", figure))
        moved = [b for b in covered if all(_same(k, own) or k in flat for k in
                                           (core.norm(line) for line in parts[b].splitlines()) if k)]
        out = []
        slot = _fill(parts, covered[0], figure)
        for b, block in enumerate(parts):
            if slot and b == slot[0]:
                block = slot[1]
            elif not slot and b == covered[0]:
                out.append(figure)
            if b not in moved:
                out.append(block)
        result = list(pages)
        result[p] = "\n\n".join(out)
        return result, len(moved)
    found = _at(pages, anchor) or _at(pages, below, True, sheet)
    if found is None:
        return None
    p, b = found
    parts = core.blocks(pages[p])
    slot = _fill(parts, b, figure)
    parts = parts[:slot[0]] + [slot[1]] + parts[slot[0] + 1:] if slot else parts[:b] + [figure] + parts[b:]
    result = list(pages)
    result[p] = "\n\n".join(parts)
    return result, 0


def _by_lines(pages, anchor, below, sheet):
    if sheet is None or _OWN_PAGE != "1":
        return _at(pages, anchor) or _at(pages, below, True, sheet)
    found = _at(pages, anchor, only=sheet) or _at(pages, below, True, sheet)
    if found is None and _at(pages, anchor):
        found = sheet, len(core.blocks(pages[sheet]))
    return found


def _at(pages, line, over=False, only=None):
    key = core.norm(line or "")
    if len(key) < 4:
        return None
    blocks = [(p, b + (not over), block) for p, page in enumerate(pages) if only in (None, p) for b, block in enumerate(core.blocks(page)) if not core._FIG.search(block)]
    end = str.startswith if over else str.endswith
    for found in (lambda block: any(core.norm(v) == key for v in block.splitlines()) or end(core.norm(block), key),
                  lambda block: len(key) >= 10 and key in core.norm(block)):
        for p, b, block in blocks:
            if found(block):
                return p, b
    return None


def _sources(path, fmt, temp, pdf):
    if pdf:
        return [Path(pdf)]
    if (fmt in render.DOCS and fmt != "hwp") or fmt in SLIDES:
        if fmt == "pdf":
            return [Path(path)]
        made = render.export(path, fmt, Path(temp), binary=os.environ.get("ATPARSER_DRAWN_SOFFICE"))
        return [made] if made else []
    if fmt in printweb.FORMATS and os.environ.get("ATPARSER_PRINT_WEB", "1") == "1":
        return printweb.pdfs(path, fmt, temp)
    return []


def views(path, fmt, pdf=None):
    if not path or not os.path.exists(str(path)):
        return []
    out = []
    with tempfile.TemporaryDirectory(prefix="atparser_drawn_") as temp:
        for source in _sources(path, fmt, temp, pdf):
            found = regions.find(str(source))
            if not found:
                continue
            text, words = regions.lines(str(source)), regions.spots(str(source)) if pairs.ON == "1" else []
            for n, box, (w, h), inside in found:
                s = SIDE / max(w, h)
                view = tiles.PdfView(str(source), n, (round(w * s), round(h * s)))
                try:
                    side = min(SIDE, max(900, round(max(box[2] - box[0], box[3] - box[1]) * s * 1.5)))
                    image = view.render(tuple(v * s for v in box), side)
                except Exception:  # noqa: BLE001
                    continue
                within = [t for t in (words[n - 1] if n <= len(words) else ())
                          if box[0] <= (t[1] + t[3]) / 2 <= box[2] and box[1] <= (t[2] + t[4]) / 2 <= box[3]]
                out.append(({"page": n, "box": [round(v, 1) for v in box], "inside": inside, "spots": within,
                             "anchor": regions.above(text, n, box, set(inside)), "below": regions.below(text, n, box, set(inside)), "of": len(text)}, image))
    return out


def add(path, fmt, pages, reader, info, predict, normalize, pdf=None):
    if os.environ.get("ATPARSER_DRAWN", "1") != "1":
        return pages
    found = views(path, fmt, pdf)
    if not found:
        return pages
    held = {k for page in pages for block in core.blocks(page) if core._FIG.search(block)
            for line in core.picture_lines([block]) if len(k := core.norm(line)) >= 2}
    todo = [(r, im) for r, im in found
            if not (r["inside"] and sum(_read_already(k, held) for k in _keys(r["inside"])) >= .8 * len(_keys(r["inside"])))]
    info["drawn_regions"] = len(found)
    info["drawn_views"] = len(todo)
    if not todo:
        return pages
    office = _BOXES == "1" and fmt in (render.DOCS - {"pdf"}) | render.OFFICE
    items = ({"page": r["page"], "region": k} for k, (r, _) in enumerate(todo))
    batch = ((item, im) for item, (_, im) in zip(items, todo))
    for item, text in predict(reader, batch, info, ended=("stop",)):
        figure = _typed_figure(normalize(text)) if text else None
        if not figure:
            continue
        r = todo[item["region"]][0]
        if office and not core.is_diagram(figure) and not _data(figure, r["spots"], pages)[2]:
            continue
        sheet = r["page"] - 1 if r.get("of") == len(pages) else None
        placed = _place(pages, figure, r["inside"], r["anchor"], r["spots"], r.get("below"), sheet)
        if placed:
            pages = placed[0]
            info["drawn_figures"] = info.get("drawn_figures", 0) + 1
            info["drawn_moved"] = info.get("drawn_moved", 0) + placed[1]
    return pages
