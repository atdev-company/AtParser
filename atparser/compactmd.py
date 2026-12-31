"""Writes tables in a compact Markdown form that needs fewer tokens."""
import re
from contextvars import ContextVar

from .listnest import nest
from .stdmark import INLINE, short_sources

CAPTION_LIMIT = 600
FORMATS = ("auto", "html", "compact", "compact_tables")
SHEETS = frozenset(("xlsx", "xls", "ods"))


def chosen(kind, fmt):
    return kind if kind != "auto" else "compact_tables"


def is_sheet(fmt):
    if fmt in ("csv", "tsv"):
        from .structure import hconv
        return bool(hconv(None, "csvsheet"))
    return fmt in SHEETS

_TBL = re.compile(r"<table\b|</table>")
_FIGT = re.compile(r"<figure\b|</figure>")
_STRUCT = r"</?(?:table|thead|tbody|tfoot|tr|td|th|caption)\b[^<>]*>"
_GAP = re.compile("(" + _STRUCT + r")\s+(?=" + _STRUCT + ")")
_TAGS = re.compile(_STRUCT)
_CELL = re.compile(r"\s*<(t[dh])>(.*?)</\1>\s*", re.S)
_CAPT = re.compile(r"\s*<caption>(.*?)</caption>", re.S)
_ANYTAG = re.compile(r"<(!--|/?[A-Za-z][A-Za-z0-9-]*)")
_INLINE = frozenset("br sup sub b i u s em strong code a span img figure del ins mark small".split())
_MATHBAR = re.compile(r"\$[^$]*\|[^$]*\$")
_DASHROW = re.compile(r":?--+:?")
_PRE = re.compile(r"[ ]{0,3}(?:>[ ]?)*")
_FENCE = re.compile(r"^(?: {0,3}(?:>[ ]?)*)(`{3,}|~{3,})", re.M)
_CHART = re.compile(r'<figure\b[^<>]*\bdata-kind="chart"[^<>]*>(?:(?!</?figure\b).)*</figure>\s*\Z', re.S)
_FIGURE = re.compile(r'<figure data-kind="image"(?: data-bbox="([\d.,-]+)")?(?: data-src="([^"<>\s\\]+(?: [^"<>\s\\]+)*)")?>([^<\n\[\]\\`]*)</figure>')
_HTMLBLOCK = re.compile(r"</?[A-Za-z]")
_PAGE = re.compile(r"\s*<!-- page \d+ -->\s*")
_MARKER = re.compile(r"(?:#{1,6}|[-*+]|\d{1,9}[.)])(?:\s|$)|[>|<]|```|~~~|(?:[-*_=] ?){3,}$")
_CODESPAN = re.compile(r"(?<![\\`])(`+)(?!`)(?:[^\n]|\n(?!\s*\n))+?(?<!`)\1(?!`)")
_AMP = re.compile(r"&amp;(?![A-Za-z#][A-Za-z0-9]*;)")
_ENTITY = re.compile(r"&(lt|gt|amp);")
_LT = re.compile(r"(?!)")


FORM = ContextVar("atparser_table_form", default=False)


class Pipe(str):
    def __new__(cls, text, write):
        x = super().__new__(cls, text)
        x.write = write
        return x

    @property
    def html(self):
        return self.write()


_KEPT = ContextVar("atparser_kept", default=None)


def _state(p):
    import os
    q = os.stat(p)
    return q.st_ino, q.st_size, q.st_mtime_ns


def keep(p, text):
    d = _KEPT.get()
    if d is not None:
        d[str(p)] = text, _state(p)


def _text(p, kept):
    text, state = kept.get(str(p), (None, None))
    if text is not None and state == _state(p):
        return text
    with open(p, encoding="utf-8", newline="") as f:
        return f.read()


def run(convert, path, out_dir, page_md, fmt, cfg, log, trace, use_vlm, mode, model):
    import os
    kind, cfg = split_cfg(cfg)
    tok = FORM.set(kind != "html" and mode == "parser" and not use_vlm and not (cfg and cfg.get("use_vlm")))
    kept = {}
    keeping = _KEPT.set(kept if os.linesep == "\n" else None)
    try:
        doc, page_mds, stats = convert(path, out_dir, page_md, fmt, cfg, log, trace, use_vlm, mode=mode, model=model)
        done = FORM.get() and is_sheet(stats.get("format"))
    finally:
        FORM.reset(tok)
        _KEPT.reset(keeping)
    sheet = is_sheet(stats.get("format"))
    kind = chosen(kind, stats.get("format"))
    if done and kind == "compact_tables":
        for p in (os.path.join(out_dir, os.path.splitext(os.path.basename(path))[0] + ".md"), page_md):
            if p:
                old = _text(p, kept)
                new = covered(old)
                if new != old:
                    with open(p, "w", encoding="utf-8", newline="") as f:
                        f.write(new)
        return doc, page_mds and [(n, covered(m)) for n, m in page_mds], stats

    def compact(text, pictures, _c=globals()["compact"]):
        return _images(text, _fences(text), 0) if done else _c(text, pictures, sheet)
    short = stats.get("format") in INLINE and os.environ.get("ATPARSER_PICTURE_DATA") != "1"
    lists = stats.get("format") != "md"  # a Markdown file keeps the lists as its author wrote them
    if kind != "html" or short or lists:
        def last(text, counters=None):
            if short:
                text = short_sources(text, stats["format"], counters)
            if kind != "html":
                text = covered(compact(text, kind == "compact"))
            return nest(text) if lists else text
        for p in (os.path.join(out_dir, os.path.splitext(os.path.basename(path))[0] + ".md"), page_md):
            if p:
                old = _text(p, kept)
                new = last(old)
                if new != old:
                    with open(p, "w", encoding="utf-8", newline="") as f:
                        f.write(new)
        seen = {}
        page_mds = page_mds and [(n, last(m, seen)) for n, m in page_mds]
    return doc, page_mds, stats


def split_cfg(cfg):
    import os
    cfg = dict(cfg or {})
    kind = cfg.pop("table_format", None) or os.environ.get("ATPARSER_TABLE_FORMAT") or "auto"
    if kind not in FORMATS:
        raise ValueError("Expected table_format='auto', 'html', 'compact' or 'compact_tables'")
    return kind, cfg or None


def _spans(rx, text, opener, *code):
    out, depth, start = [], 0, 0
    for m in rx.finditer(text):
        if any(_inside(c, m.start()) for c in code if c):
            continue
        if m[0].startswith(opener):
            if depth == 0:
                start = m.start()
            depth += 1
        elif depth:
            depth -= 1
            if depth == 0:
                out.append((start, m.end()))
    return out


def _fences(text):
    if "```" not in text and "~~~" not in text:
        return []
    out, op = [], None
    for m in _FENCE.finditer(text):
        end = text.find("\n", m.end())
        end = len(text) if end < 0 else end
        if op is None:
            if m[1][0] == "`" and "`" in text[m.end():end]:
                continue
            op = (m.start(), m[1])
        elif m[1].startswith(op[1]) and not text[m.end():end].strip():
            out.append((op[0], end))
            op = None
    if op is not None:
        out.append((op[0], len(text)))
    return out


def _inside(spans, pos):
    from bisect import bisect_right
    k = bisect_right(spans, (pos, float("inf"))) - 1
    return k >= 0 and spans[k][0] <= pos < spans[k][1]


def compact(text, pictures=True, sheet=False):
    if "<table" not in text and "<figure" not in text:
        return text
    fences = _fences(text)
    code = [m.span() for m in _CODESPAN.finditer(text)] if "`" in text else []
    tables = _spans(_TBL, text, "<table", fences, code) if "<table" in text else []
    figures = [s for s in _spans(_FIGT, text, "<figure", fences, code) if "<table" in text[s[0]:s[1]]] if tables else []
    cut = _cut(text, tables)
    out, pos, shut = [], 0, -1
    for a, b in tables:
        line = text.rfind("\n", 0, a) + 1
        pre, end = text[line:a], text.find("\n", b)
        end = len(text) if end < 0 else end
        if not _PRE.fullmatch(pre) or text[b:end].strip() or _inside(figures, a):
            continue
        raw = text[a:b]
        if pre and "\n" in raw:
            ls = raw.split("\n")
            if not all(x.startswith(pre) for x in ls[1:]):
                continue
            raw = "\n".join([ls[0]] + [x[len(pre):] for x in ls[1:]])
        cap, new = "", None
        if not (text[max(0, a - 40):a].rstrip().endswith("</figure>") and _CHART.search(text, max(0, a - 4000), a)):
            full = raw
            cap, raw = _caption(raw)
            new = None if a in cut else _pipe(raw, pictures, sheet)
            if cap and (new is None or len(new) > CAPTION_LIMIT):
                cap, new, raw = "", None, _oneline(full)
        out.append(_images(text[pos:line], fences, pos) if pictures else text[pos:line])
        block = cap or new is not None
        new = cap + (_tight(raw) if new is None else new)
        if block:
            above = text[text.rfind("\n", 0, line - 1) + 1:line - 1] if line else ""
            if above.strip(" >") and shut != line - 1:
                out.append((pre.rstrip() if above.lstrip().startswith(">") else "") + "\n")
            shut, nxt = -1, text.find("\n", end + 1)
            below = text[end + 1:nxt if nxt >= 0 else len(text)]
            if below.strip(" >"):
                shut = end
        out.append(pre + new.replace("\n", "\n" + pre))
        if shut == end:
            out.append("\n" + (pre.rstrip() if below.lstrip().startswith(">") else ""))
        pos = end
    out.append(_images(text[pos:], fences, pos) if pictures else text[pos:])
    return "".join(out)


# A cell that spans rows is written once, so a later row of an HTML table does not say which group it belongs to.
# A comment at the head of each covered row repeats it; the table itself is unchanged.
_TR = re.compile(r"<tr>(.*?)</tr>", re.S)
_SPANCELL = re.compile(r'<(t[dh])((?: [a-z]+="[0-9]+")*)>(.*?)</\1>', re.S)
_NOTEGAP = re.compile(r"<[^<>]*>|--")


def _span(attrs, name):
    m = re.search(' %s="([0-9]+)"' % name, attrs)
    return min(int(m[1]), 1000000) if m else 1


def _notes(t):
    """[(offset of a covered row's content, comment)] for one table; [] if any row or cell is written another way."""
    if "rowspan=" not in t or not t.startswith("<table>") or "<table" in t[7:]:
        return []
    rows = list(_TR.finditer(t))
    cells = [_SPANCELL.findall(r[1]) for r in rows]
    if len(rows) != t.count("<tr") or sum(map(len, cells)) != t.count("<td") + t.count("<th") - t.count("<thead"):
        return []
    out, open_ = [], {}                      # column -> (rows still covered, text, columns wide)
    for row, new in zip(rows, cells):
        c, k, covered = 0, 0, []
        while True:
            if c in open_:
                left, tx, wide = open_.pop(c)
                covered.append(tx)
                if left > 1:
                    open_[c] = (left - 1, tx, wide)
                c += wide
            elif k < len(new):
                _, attrs, tx = new[k]
                k += 1
                down, wide = _span(attrs, "rowspan"), _span(attrs, "colspan")
                if down > 1:
                    open_[c] = (down - 1, tx, wide)
                c += wide
            else:
                later = [x for x in open_ if x > c]
                if not later:
                    break
                c = min(later)
        words = dict.fromkeys(" ".join(_NOTEGAP.sub(" ", x).split()) for x in covered)
        note = " ".join(x for x in words if 0 < len(x) <= 200)      # a long text is not a label
        if note and not row[1].startswith("<!--"):
            out.append((row.start(1), "<!-- %s -->" % note))
    return out


def covered(text):
    if "rowspan=" not in text:
        return text
    fences = _fences(text)
    code = [m.span() for m in _CODESPAN.finditer(text)] if "`" in text else []
    out, pos = [], 0
    for a, b in _spans(_TBL, text, "<table", fences, code):
        for at, note in _notes(text[a:b]):
            out += (text[pos:a + at], note)
            pos = a + at
    out.append(text[pos:])
    return "".join(out)


def _oneline(t):
    m = _CAPT.match(t, 7)
    return t[:m.start(1)] + " ".join(m[1].replace("<br>", " ").split()) + t[m.end(1):] if m and "<br>" in m[1] else t


def _caption(t):
    m = _CAPT.match(t, 7) if t.startswith("<table>") else None
    if m is None or any(x[1].lstrip("/").lower() not in _INLINE for x in _ANYTAG.finditer(m[1])):
        return "", t
    cap = "\n\n".join(_plain(" ".join(x.split())) for x in m[1].split("<br>") if x.strip())
    return ("", t) if cap and _MARKER.match(cap) else (cap + "\n\n" if cap else "", "<table>" + t[m.end():])


def _cut(text, tables):
    out = set()
    for (a, b), (c, _) in zip(tables, tables[1:]):
        if c - b < 60 and _PAGE.fullmatch(text, b, c):
            n, k = (len(_CELL.findall(text, x + 4, text.find("</tr>", x))) for x in (text.find("<tr>", a), text.find("<tr>", c)))
            if n == k and not _CAPT.match(text, c + 7):
                out |= {a, c}
    return out


def _tight(t):
    t = _GAP.sub(r"\1", t)
    out, pos, depth = [], 0, 0
    for m in _TAGS.finditer(t):
        g = m[0]
        if g.startswith("<table"):
            depth += 1
        elif depth == 1 and g.startswith(("<tr", "</table")):
            out += (t[pos:m.start()], "\n")
            pos = m.start()
        if g.startswith("</table"):
            depth -= 1
    out.append(t[pos:])
    return "".join(out)


def _rows(t):
    if not t.startswith("<table>") or "<table" in t[7:]:
        return None
    body = t[7:-8]
    if "<thead" in body or "<tbody" in body:
        if body.count("<tr", 0, body.find("</thead>") + 1) > 1:
            return None
        body = re.sub(r"</?(?:thead|tbody)>", "", body)
    rows = body.split("</tr>")
    if rows.pop().strip() or not rows:
        return None
    out = []
    for r in rows:
        r = r.strip()
        if not r.startswith("<tr>"):
            return None
        p, n, cells = 4, len(r), []
        while p < n:
            m = _CELL.match(r, p)
            if m is None:
                return None
            cells.append((m[1] == "th", m[2]))
            p = m.end()
        if not cells:
            return None
        out.append(cells)
    return out


_VALUE = re.compile(r"[\s(△▲▼$€£¥₩+−-]*\d[\d.,:/\s-]*(?:%|[a-zA-Z가-힣]{1,3})?[)%]*|\d{1,4}[-./년]\s?\d{1,2}([-./월]\s?\d{1,4}일?)?.{0,6}|\d{1,2}[ -][A-Za-z]{3,9}[ -]\d{2,4}")
_TAGGED = re.compile(r"<[^>]*>")


def _can_head(row, width):
    x = [" ".join(_TAGGED.sub(" ", c).split()) for c in row]
    x = [t for t in x if t]
    from .formats.sheetjoin import is_word
    return width > 2 and len(x) >= 2 and all(map(is_word, x)) and not any(_VALUE.fullmatch(t) or t.endswith((":", "：")) or len(t) > 80 for t in x)


def _header(heads, texts, sheet=False):
    first, h0 = texts[0], heads[0]
    if sheet and sum(1 for c in first if c.strip()) < 2:
        return None
    if not any(heads[1:]):
        if h0 is None:
            return () if not sheet or _can_head(first, max(map(len, texts))) else None
        return () if all(h or not c.strip() for h, c in zip(h0, first)) else None
    marks = [[h or not c.strip() for h, c in zip(hs or (False,) * len(r), r)] for hs, r in zip(heads, texts)]
    if all(map(all, marks)):
        return ()
    if not all(marks[0]):
        return None
    cols = {j for hs in heads[1:] for j, h in enumerate(hs or ()) if h}
    return cols if all(r[j] for r in marks[1:] for j in cols if j < len(r)) else None


def _pipe(t, pictures, sheet=False):
    rows = _rows(t)
    return pipe_rows([[h for h, _ in r] if any(h for h, _ in r) else None for r in rows], [[c for _, c in r] for r in rows], pictures, sheet) if rows else None


def pipe_rows(heads, texts, pictures=False, sheet=False):
    labels = _header(heads, texts, sheet)
    if labels is None:
        return None
    w = max(map(len, texts))
    lines = []
    for r in texts:
        x = "\0".join(r)
        if "<" in x or "|" in x or "&" in x or "\n" in x:
            r = [_cell(c, pictures) for c in r]
            if None in r:
                return None
        elif " \0" in x or "\0 " in x or x[:1] in " \t" or x[-1:] in " \t" or "\t" in x:
            r = [c.strip(" \t") for c in r]
        if "--" in x and all(_DASHROW.fullmatch(c) for c in r):
            return None
        if len(r) == w and "" not in r:
            lines.append("| " + " | ".join(r) + " |")
        else:
            lines.append("|" + "".join(" %s |" % c if c else " |" for c in r) + " |" * (0 if lines else w - len(r)))  # a short row stays short: an added cell would claim an empty value
    lines.insert(1, "|" + "".join(":--|" if j in labels else "---|" for j in range(w)))
    return "\n".join(lines)


def _plain(c):
    if "&" in c:
        c = _AMP.sub("&", _LT.sub("<", c).replace("&gt;", ">"))
    return c


def _code(m):
    return _ENTITY.sub(lambda e: {"lt": "<", "gt": ">", "amp": "&"}[e[1]], m[0])


def _cell(c, pictures):
    if "<" in c:
        if any(m[1].lstrip("/").lower() not in _INLINE for m in _ANYTAG.finditer(c)):
            return None
        if pictures and "<figure" in c:
            c = _FIGURE.sub(_image, c)
    c = _plain(" ".join(c.split("\n")) if "\n" in c else c).strip(" \t")
    if "`" in c and "&" in c:
        c = _CODESPAN.sub(_code, c)
    if "|" in c:
        if "\\|" in c or ("$" in c and _MATHBAR.search(c)):
            return None
        c = c.replace("|", "\\|")
    return c


def _image(m):
    box, src, alt = m[1], m[2] or "", " ".join(m[3].split())
    if not (box or src) or (re.search(r"[ ()]", src) and re.search(r"%2[089]", src)):
        return m[0]
    src = src.replace(" ", "%20").replace("(", "%28").replace(")", "%29")
    return "![%s](%s%s)" % (alt, src or "bbox", ' "%s"' % box if box else "")


def _images(s, fences, off):
    if '<figure data-kind="image"' not in s:
        return s
    code = [m.span() for m in _CODESPAN.finditer(s)] if "`" in s else []

    def one(m):
        a = m.start()
        if _inside(fences, off + a) or _inside(code, a):
            return m[0]
        k = max(0, s.rfind("\n\n", 0, a))
        while s[k] in " \n":
            k += 1
        return m[0] if _HTMLBLOCK.match(s, k) and not _FIGURE.match(s, k) else _image(m)
    return _FIGURE.sub(one, s)


_DELIM = re.compile(r"\|(?::?-{2,}\|)+")
_MDIMG = re.compile(r'!\[([^\[\]\n\\]*)\]\((?:([^()\s"]+))(?: "([\d.,-]+)")?\)')
_BAR = re.compile(r"(?<!\\)\|")
_ENT = re.compile(r"&(?![A-Za-z#][A-Za-z0-9]*;)")
_TAG = re.compile(r"</?(?:" + "|".join(sorted(_INLINE, key=len, reverse=True)) + r")\b[^<>]*>")


def _figure(m):
    src = _ENT.sub("&amp;", m[2].replace("%20", " ").replace("%28", "(").replace("%29", ")"))
    return '<figure data-kind="image"%s%s>%s</figure>' % (' data-bbox="%s"' % m[3] if m[3] else "",
                                                          "" if src == "bbox" and m[3] else ' data-src="%s"' % src, m[1])


def _html(c):
    c = _MDIMG.sub(_figure, c.strip(" \t").replace("\\|", "|"))
    out, pos = [], 0
    for m in _TAG.finditer(c):
        out += (_ENT.sub("&amp;", c[pos:m.start()]).replace("<", "&lt;").replace(">", "&gt;"), m[0])
        pos = m.end()
    out.append(_ENT.sub("&amp;", c[pos:]).replace("<", "&lt;").replace(">", "&gt;"))
    return "".join(out)


def to_html(text):
    if "|" not in text and "![" not in text:
        return text
    fences, lines, out, i, off = _fences(text), text.split("\n"), [], 0, 0
    while i < len(lines):
        ln = lines[i]
        pre = _PRE.match(ln)[0]
        if ln.startswith("|", len(pre)) and i + 1 < len(lines) and _DELIM.fullmatch(lines[i + 1][len(pre):]) and not _inside(fences, off):
            delim, tab, k = lines[i + 1][len(pre):].split("|")[1:-1], ["<table>"], i
            while k < len(lines) and lines[k].startswith(pre + "|"):
                if k != i + 1:
                    cells = _BAR.split(lines[k][len(pre) + 1:].rstrip())[:-1]
                    tab.append("<tr>" + "".join("<%s>%s</%s>" % (t, _html(c), t) for t, c in
                                                (("th" if k == i or d[0] == ":" else "td", c) for d, c in zip(delim, cells))) + "</tr>")
                off += len(lines[k]) + 1
                k += 1
            tab.append("</table>")
            out.extend(pre + x for x in tab)
            i = k
            continue
        out.append(ln if "![" not in ln or _inside(fences, off) else _md_images(ln))
        off += len(ln) + 1
        i += 1
    return "\n".join(out)


def _md_images(ln):
    code = [m.span() for m in _CODESPAN.finditer(ln)] if "`" in ln else []
    return _MDIMG.sub(lambda m: m[0] if _inside(code, m.start()) else _figure(m), ln)
