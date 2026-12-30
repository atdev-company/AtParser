"""Prepares an ODT file for printing."""
import os
import re
import zipfile

from ..xmlutil import parse_xml

_O = "urn:oasis:names:tc:opendocument:xmlns:"
_STYLE, _FO, _DRAW, _TEXT = "{%sstyle:1.0}" % _O, "{%sxsl-fo-compatible:1.0}" % _O, "{%sdrawing:1.0}" % _O, "{%stext:1.0}" % _O
_SVG, _TABLE = "{%ssvg-compatible:1.0}" % _O, "{%stable:1.0}" % _O
_UNIT = {"in": 72.0, "cm": 72 / 2.54, "mm": 7.2 / 2.54, "pt": 1.0, "pc": 12.0, "px": 0.75}
_BREAK = "{urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0}may-break-between-pages"
_LIMIT = 200 * 1024 * 1024
_HANGUL = (b"hwp", b"hancom", b"haansoft")


def by_hangul(archive):
    try:
        meta = archive.read("meta.xml").lower()
    except KeyError:
        return False
    at = meta.find(b"generator>")
    return at >= 0 and meta[at + 10:].lstrip().startswith(_HANGUL)


def _unstrike(root):
    n = 0
    for e in root.iter(_STYLE + "text-properties"):
        if e.get(_STYLE + "text-line-through-style", "none") != "none" and not e.get(_STYLE + "text-line-through-type"):
            e.set(_STYLE + "text-line-through-style", "none")
            n += 1
    return n


def _host(frame):
    p = frame.getparent()
    while p is not None and p.tag not in (_TEXT + "p", _TEXT + "h"):
        p = p.getparent()
    return p


def _boxes(root):
    return [f for f in root.iter(_DRAW + "frame") if f.find(_DRAW + "text-box") is not None]


def _tall_lines(roots):
    names = set()
    for root in roots:
        for f in (f for f in root.iter(_DRAW + "frame") if f.find(_DRAW + "text-box") is not None or f.find(_DRAW + "image") is not None):
            p = _host(f) if f.get(_TEXT + "anchor-type") == "as-char" else None
            if p is not None:
                names.add(p.get(_TEXT + "style-name"))
    n = 0
    for root in roots:
        for st in root.iter(_STYLE + "style"):
            if st.get(_STYLE + "name") not in names or st.get(_STYLE + "family") != "paragraph":
                continue
            for pp in st.iter(_STYLE + "paragraph-properties"):
                v = pp.get(_FO + "line-height") or ""
                try:
                    low = v.endswith("%") and float(v[:-1]) < 100
                except ValueError:
                    low = False
                if low:
                    pp.set(_FO + "line-height", "100%")
                    n += 1
    return n


def _go_on(root):
    n = 0
    for f in _boxes(root):
        if f.get(_TEXT + "anchor-type") == "paragraph" and not f.get(_BREAK):
            f.set(_BREAK, "true")
            n += 1
    return n


def _own_line(root):
    lines = {}
    for f in _boxes(root):
        p = _host(f)
        if p is not None:
            lines.setdefault(p, {}).setdefault(f.get(_TEXT + "anchor-type"), []).append(f)
    n = 0
    for p, by in lines.items():
        if any((_pt(f.get(_SVG + "y")) or 0) > 0 for f in by.get("paragraph", ())) and by.get("as-char"):
            q = p.makeelement(_TEXT + "p", {_TEXT + "style-name": p.get(_TEXT + "style-name")} if p.get(_TEXT + "style-name") else {})
            for f in by["as-char"]:
                if f.tail:
                    before = f.getprevious()
                    if before is None:
                        f.getparent().text = (f.getparent().text or "") + f.tail
                    else:
                        before.tail = (before.tail or "") + f.tail
                    f.tail = None
                q.append(f)
            p.addprevious(q)
            n += 1
    return n


def _as_box(root):
    n = 0
    looks = {st.get(_STYLE + "name"): st for st in root.iter(_STYLE + "style") if st.get(_STYLE + "family") == "graphic"}
    for r in list(root.iter(_DRAW + "rect")):
        if r.get(_TEXT + "anchor-type") == "as-char" and next(r.iter(_DRAW + "image"), None) is not None:
            tall = r.attrib.pop(_SVG + "height", None)
            box = r.makeelement(_DRAW + "text-box", {_FO + "min-height": tall} if tall else {})
            box.extend(list(r))
            r.append(box)
            r.tag = _DRAW + "frame"
            st = looks.get(r.get(_DRAW + "style-name"))
            if st is not None and not st.get(_STYLE + "parent-style-name"):
                st.set(_STYLE + "parent-style-name", "Frame")
            n += 1
    return n


def _pt(v):
    m = re.fullmatch(r"(-?\d*\.?\d+)(in|cm|mm|pt|pc|px)", (v or "").strip())
    return float(m.group(1)) * _UNIT[m.group(2)] if m else None


def _looks(roots, root, family, props):
    return {st.get(_STYLE + "name"): (st, st.find(_STYLE + props)) for r in (*roots, root) for box in r if str(box.tag).endswith("styles")
            for st in box if st.tag == _STYLE + "style" and st.get(_STYLE + "family") == family}


def _table_width(roots):
    n = 0
    for root in roots:
        tables, columns = _looks(roots, root, "table", "table-properties"), _looks(roots, root, "table-column", "table-column-properties")
        none = {name: pr for name, (_, pr) in tables.items() if pr is not None and not pr.get(_STYLE + "rel-width") and (_pt(pr.get(_STYLE + "width")) or 0) < 1 and pr.get(_STYLE + "width")}
        wide = dict.fromkeys(none, 0.0)
        for t in root.iter(_TABLE + "table") if none else ():
            name, total = t.get(_TABLE + "style-name"), 0.0
            for c in t.iter(_TABLE + "table-column") if name in none else ():
                own = next(a for a in c.iterancestors(_TABLE + "table"))
                cp = columns.get(c.get(_TABLE + "style-name"), (None, None))[1]
                if own is t and cp is not None:
                    times = c.get(_TABLE + "number-columns-repeated") or "1"
                    total += (_pt(cp.get(_STYLE + "column-width")) or 0.0) * (int(times) if times.isdigit() else 1)
            if name in none:
                wide[name] = max(wide[name], total)
        for name, total in wide.items():
            if total >= 1:
                none[name].set(_STYLE + "width", "%.2fpt" % total)
                n += 1
    return n


def _no_room(roots):
    pages = [pp for root in roots for pp in root.iter(_STYLE + "page-layout-properties")]
    page = max(((_pt(p.get(_FO + "page-width")) or 0) - (_pt(p.get(_FO + "margin-left")) or 0) - (_pt(p.get(_FO + "margin-right")) or 0) for p in pages), default=0)
    if page < 72:
        return 0
    n = 0
    for root in roots:
        looks = _looks(roots, root, "paragraph", "paragraph-properties")

        def edge(name, side):
            for _ in range(20):
                st, pp = looks.get(name, (None, None))  # noqa: B023
                if st is None:
                    break
                if pp is not None and pp.get(_FO + side) is not None:
                    return _pt(pp.get(_FO + side)) or 0.0
                name = st.get(_STYLE + "parent-style-name")
            return 0.0
        for name in {p.get(_TEXT + "style-name") for p in root.iter(_TEXT + "p", _TEXT + "h")} & set(looks):
            left, right = edge(name, "margin-left"), edge(name, "margin-right")
            if page - left - right < 36:
                st, pp = looks[name]
                if pp is None:
                    pp = st.makeelement(_STYLE + "paragraph-properties", {})
                    st.insert(0, pp)
                for side in ("margin-left", "text-indent", *(("margin-right",) if page - right < 36 else ())):
                    pp.set(_FO + side, "0pt")
                n += 1
    return n


def repair(path):
    from lxml import etree
    new = str(path) + ".new"
    try:
        with zipfile.ZipFile(path) as z:
            names = [n for n in ("content.xml", "styles.xml") if n in z.namelist()]
            if sum(z.getinfo(n).file_size for n in names) > _LIMIT:
                return False
            roots = {n: parse_xml(z.read(n)) for n in names}
            if not names or None in roots.values():
                return False
            every = list(roots.values())
            done = _table_width(every) + _no_room(every)
            if by_hangul(z):
                done += sum(map(_as_box, every)) + sum(map(_unstrike, every)) + _tall_lines(every) + sum(map(_own_line, every)) + sum(map(_go_on, every))
            if not done:
                return False
            with zipfile.ZipFile(new, "w", zipfile.ZIP_DEFLATED) as out:
                for item in z.infolist():
                    out.writestr(item, etree.tostring(roots[item.filename], xml_declaration=True, encoding="UTF-8") if item.filename in roots else z.read(item))
        os.replace(new, path)
        return True
    except (OSError, ValueError, KeyError, RuntimeError, NotImplementedError, zipfile.BadZipFile):
        if os.path.exists(new):
            os.remove(new)
        return False
