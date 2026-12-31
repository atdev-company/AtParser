"""Readers for plain text formats."""
import csv
import io

from .. import fcache as _fc
from .html import decode, read_html_text
import re as _re_hoist
_rx1 = _re_hoist.compile('^ {0,3}(```|~~~)')
_rx2 = _re_hoist.compile(' {0,3}(=+|-{2,})[ \\t]*')
_rx3 = _re_hoist.compile('^\\s*([#>|*+\\-]|\\d+[.)]|<|```|~~~|\\{%|\\{\\{)')
_rx4 = _re_hoist.compile('^\\s*\\|?\\s*:?-{2,}:?\\s*(\\|\\s*:?-{2,}:?\\s*)*\\|?\\s*$')
_rx5 = _re_hoist.compile('(?<!\\\\)\\|')
_rx6 = _re_hoist.compile('\\d+')
_rx7 = _re_hoist.compile('\\s+')
_rx8 = _re_hoist.compile('(?ms)(^[ \\t]*(?:```|~~~).*?^[ \\t]*(?:```|~~~)[^\\n]*$)')
_rx9 = _re_hoist.compile('(?is)^<table\\b[^>]*>.*?</table>[ \\t]*$', 24)
_rx10 = _re_hoist.compile('(?s)\\A(---|\\+\\+\\+)[ \\t]*\\r?\\n(.*?)\\r?\\n\\1[ \\t]*(?:\\r?\\n|\\Z)')
_rx11 = _re_hoist.compile('(?m)^[A-Za-z_][\\w-]*\\s*[:=]')
_rx12 = _re_hoist.compile('(?m)^title[ \\t]*[:=][ \\t]*(\\S.*?)[ \\t]*$')
_rx15 = _re_hoist.compile('(?<!\\\\)\\|$')
_rx16 = _re_hoist.compile('^ {0,3}(?:>[ ]?)+')
_rx17 = _re_hoist.compile('^[ >]*')
_rx18 = _re_hoist.compile('[-*+]\\s|\\d+[.)]\\s')
_rx19 = _re_hoist.compile('(?:\\s*\\n[ \\t]+\\S.*)*')
_ENTS = _re_hoist.compile(r"&(?=(?:lt|gt|amp);)")
_STRAY_AMP = _re_hoist.compile(r"&(?=[A-Za-z#])(?!(?:[A-Za-z][A-Za-z0-9]*|#[0-9]+|#[xX][0-9A-Fa-f]+);)")


def md_passthrough(src):
    import re
    from .. import structure as _st
    compact = _st.hconv(None, "mdcompact")
    lines = src.replace("\r\n", "\n").split("\n")
    if compact:
        res, fence, k = [], False, 0
        while k < len(lines):
            ln = lines[k]
            if _rx1.match(ln):
                fence = not fence
            if (not fence and k + 1 < len(lines) and _rx2.fullmatch(lines[k + 1]) and ln.strip()
                    and (k == 0 or not lines[k - 1].strip()) and not _rx3.match(ln) and "|" not in ln
                    and len(ln) < 120 and not (k + 2 < len(lines) and lines[k + 2].strip() and lines[k + 1].strip().startswith("-") and False)):
                res.append(("# " if lines[k + 1].strip().startswith("=") else "## ") + ln.strip())
                k += 2
                continue
            res.append(ln)
            k += 1
        lines = res
    out, i = [], 0
    sep = _rx4
    while i < len(lines):
        if i + 1 < len(lines) and "|" in lines[i] and sep.match(lines[i + 1]):
            rows = [lines[i]]
            j = i + 2
            while j < len(lines) and "|" in lines[j] and lines[j].strip():
                rows.append(lines[j])
                j += 1
            h = ["<table>"]
            for k, r in enumerate(rows):
                r = r.strip().strip("|")
                tag = "th" if k == 0 else "td"
                cells = _rx5.split(r)
                if compact:
                    h.append("<tr>" + "".join("<td>%s</td>" % c.strip() for c in cells) + "</tr>")
                else:
                    h.append("  <tr>" + "".join("<%s>%s</%s>" % (tag, c.strip(), tag) for c in cells) + "</tr>")
            h.append("</table>")
            out.append("\n".join(h))
            i = j
            continue
        out.append(lines[i])
        i += 1
    txt = "\n".join(out).strip() + "\n"
    if compact:
        txt = _html_tables_compact(txt)
    if _st.hconv(None, "mdfigstd"):
        from .. import stdmark
        txt = stdmark.md_standard(txt, (_st._RFMT[-1] if _st._RFMT else None) or _st._FMT[0] or "md")
    return txt


def _html_tables_compact(txt):
    import re
    from html.parser import HTMLParser

    class P(HTMLParser):
        def __init__(self):
            super().__init__(convert_charrefs=False)
            self.rows, self.row, self.cell, self.attrs, self.depth, self.bad, self.href = [], None, None, None, 0, False, None
            self.caption, self.in_caption = [], False

        def handle_starttag(self, tag, a):
            a = dict(a)
            if tag == "table":
                self.depth += 1
                if self.depth > 1:
                    self.bad = True
            elif tag == "tr":
                self.row = []
            elif tag == "caption" and self.cell is None:
                self.cell, self.in_caption = [], True
            elif tag in ("td", "th"):
                if self.row is None:
                    self.bad = True
                    return
                self.cell, self.attrs = [], "".join(' %s="%s"' % (k, a[k]) for k in ("rowspan", "colspan") if k in a and _rx6.fullmatch(a[k] or ""))
            elif self.cell is not None:
                if tag == "a" and a.get("href"):
                    self.href = a["href"]
                    self.cell.append("[")
                elif tag in ("br",):
                    self.cell.append("<br>")
                elif tag in ("img", "sub", "sup"):
                    self.cell.append(self.get_starttag_text() if tag == "img" else "<%s>" % tag)
                elif not a and tag not in _INLINE and tag not in _VOID and "-" not in tag:
                    self.cell.append(_lt(self.get_starttag_text()))
                elif tag == "code":
                    self.cell.append("`")
                elif tag in _BLOCKS:
                    self.cell.append("\x01")
                elif tag in ("strong", "b"):
                    self.cell.append("**")
                elif tag in ("em", "i"):
                    self.cell.append("_")

        def handle_endtag(self, tag):
            if tag == "caption" and self.in_caption:
                self.caption.append(_rx7.sub(" ", "".join(self.cell).replace("\x01", " ")).strip())
                self.cell, self.in_caption = None, False
            elif tag in ("td", "th") and self.cell is not None:
                t = _rx7.sub(" ", "".join(self.cell)).strip()
                if "\x01" in t:
                    t = "<br>".join(x.strip() for x in t.split("\x01") if x.strip())
                self.row.append("<td%s>%s</td>" % (self.attrs, t))
                self.cell = None
            elif tag == "tr" and self.row is not None:
                self.rows.append(self.row)
                self.row = None
            elif self.cell is not None:
                if tag == "a" and self.href:
                    self.cell.append("](%s)" % self.href)
                    self.href = None
                elif tag == "code":
                    self.cell.append("`")
                elif tag in ("strong", "b"):
                    self.cell.append("**")
                elif tag in ("em", "i"):
                    self.cell.append("_")
                elif tag in ("sub", "sup"):
                    self.cell.append("</%s>" % tag)
                elif tag in _BLOCKS:
                    self.cell.append("\x01")
            if tag == "table":
                self.depth -= 1

        def handle_data(self, d):
            if self.cell is not None:
                self.cell.append(d.replace("<", "&lt;"))

        def handle_entityref(self, n):
            if self.cell is not None:
                self.cell.append("&%s;" % n)

        def handle_charref(self, n):
            if self.cell is not None:
                self.cell.append("&#%s;" % n)

    def fix(m):
        raw = m.group(0)
        if raw.lower().count("<table") != 1:
            return raw
        p = P()
        try:
            p.feed(_STRAY_AMP.sub("&amp;", raw))
            p.close()
        except Exception:  # noqa: BLE001
            return raw
        if p.bad or not p.rows or p.cell is not None or p.row is not None or any("{{" in c or "{%" in c for r in p.rows for c in r):
            return raw
        cap = "".join("<caption>%s</caption>\n" % c for c in p.caption if c)
        return "<table>\n" + cap + "\n".join("<tr>" + "".join(r) + "</tr>" for r in p.rows) + "\n</table>"

    parts = _rx8.split(txt)
    for k in range(0, len(parts), 2):
        parts[k] = _rx9.sub(fix, parts[k])
    return "".join(parts)


_YAML_LINE = _re_hoist.compile(r"""(?:[ \t].*|#.*|-(?:[ \t].*)?|[\]\[{}].*|(?:"[^"]*"|'[^']*'|[^\s:=#"'][^:=]{0,60})[:=].*)?\Z""")


def front_matter(src, strict=False):
    import os
    if "-md_front" in os.environ.get("ATPARSER_HCONV", ""):
        return src, None
    s = src.lstrip("\ufeff")
    m = _rx10.match(s)
    if not m:
        return src, None
    head = m.group(2)
    if not _rx11.search(head):
        return src, None
    if strict and m.group(1) == "---":
        rows = head.split("\n")
        if not rows[0].strip() or not all(_YAML_LINE.match(x.rstrip()) for x in rows):
            return src, None
    t = _rx12.search(head)
    title = None
    if t:
        title = t.group(1).strip()
        if title[0] in ">|" and len(title) <= 2:
            title = " ".join(x.strip() for x in _rx19.match(head, t.end()).group(0).split("\n")).strip()
        if len(title) >= 2 and title[0] == title[-1] and title[0] in "\"'":
            title = title[1:-1].replace('\\"', '"')
        title = title.strip() or None
    return s[m.end():], title


def split_front_matter(src, inject_title=True):
    body, title = front_matter(src)
    if title:
        from . import mdlook
        if mdlook.own_title(_md_parser().parse(body), title):
            title = None
    if title and inject_title:
        body = "# " + title + "\n\n" + body.lstrip("\n")
    return body, title


def _md_out(src, body, title):
    from .. import structure as _st
    if _st.hconv(None, "mdpass"):
        return md_pass(body, title)
    return md_passthrough(src)


_MDI = []


def _md_parser():
    if not _MDI:
        from markdown_it import MarkdownIt
        _MDI.append(MarkdownIt("commonmark", {"html": True}).enable("table").enable("strikethrough"))
    return _MDI[0]


def read_md(path):
    text = decode(_fc.read(path)).replace("\r\n", "\n").replace("\r", "\n")
    return read_md_text(_light(text, True) or text, True)


def _light(text, md=False):
    from .. import structure as _st
    if not _st.hconv(None, "lightmark"):
        return None
    from . import lightmark
    try:
        return lightmark.to_markdown(text, md)
    except Exception:
        return None


def read_md_text(text, strict=False):
    from .. import structure as _st
    from . import mdlook
    md = _md_parser()
    body, title = front_matter(text, strict)
    if _st.hconv(None, "mddrawn"):
        from . import lightmark
        body = lightmark.drawn_tables(body, md)
    body, title = mdlook.headings(body, md, title, lambda flag: _st.hconv(None, flag))
    src = "# " + title + "\n\n" + body.lstrip("\n") if title else body
    html = md.render(src)
    blocks, meta = read_html_text("<html><body>%s</body></html>" % html)
    for b in blocks:
        b["page"] = 1
    return {"blocks": blocks, "meta": meta, "n_pages": 1, "page_wh": None, "comments": [], "warnings": [],
            "md_override": _md_out(src, body, title)}


def read_txt(path):
    r = read_txt_blocks(path)
    text = decode(_fc.read(path)).replace("\r\n", "\n").replace("\r", "\n")
    if len(text) > 3_000_000:
        return r
    try:
        from . import txtstruct
        light = _light(text)
        if light:
            return read_md_text(light)
        md = txtstruct.txt_to_md(text)
        if md is None:
            return read_md_text(text)
        if md.strip():
            from .. import structure as _st
            if _st.hconv(None, "clauselist"):
                from .. import emit as _em
                md = _em.clause_text(md)
            r["md_override"] = md
    except Exception:
        pass
    return r


def read_txt_blocks(path):
    text = decode(_fc.read(path)).replace("\r\n", "\n").replace("\r", "\n")
    blocks = []
    page = 1
    for chunk in text.split("\n\n"):
        if "\f" in chunk:
            page += chunk.count("\f")
            chunk = chunk.replace("\f", "")
        lines = [ln.rstrip() for ln in chunk.split("\n") if ln.strip()]
        if not lines:
            continue
        from ..structure import BULLET_RE, ENUM_RE
        if len(lines) > 1 and all(BULLET_RE.match(x) or ENUM_RE.match(x) for x in lines):
            for x in lines:
                lead = len(x) - len(x.lstrip())
                blocks.append({"t": "p", "text": x.strip(), "role": "paragraph", "style": {}, "page": page,
                               "pinfo": {"left": lead}})
            continue
        blocks.append({"t": "p", "text": " ".join(x.strip() for x in lines), "role": "paragraph", "style": {},
                       "page": page})
    return {"blocks": blocks, "meta": {"title": None, "author": None, "creation date": None, "modification date": None},
            "n_pages": page, "page_wh": None, "comments": [], "warnings": [], "cfg": {"implicit_headings": False}}


def _lead_ok(nf, r0):
    k = 0
    for n in nf[r0 + 1:]:
        if n >= 2:
            return True
        if n == 1:
            k += 1
            if k >= 4:
                return False
    return False


def read_csv(path, delim=None):
    text = decode(_fc.read(path))
    from ..structure import hconv as _hcv_
    if delim is None and _hcv_(None, "csvhead"):
        from .csvgrid import said_delimiter
        delim, text = said_delimiter(text)
    said = delim
    if delim is None:
        try:
            delim = csv.Sniffer().sniff(text[:20000], delimiters=",\t;|").delimiter
        except csv.Error:
            delim = "\t" if path.lower().endswith(".tsv") else ","
    _sheet = _hcv_(None, "csvsheet")
    if _sheet:
        from . import csvgrid
        try:
            delim = said or csvgrid.delimiter(text, delim)
            got = csvgrid.blocks(csvgrid.parse(text, delim))
        except csv.Error:
            got = None
        if got:
            return {"blocks": got, "meta": {"title": None, "author": None, "creation date": None, "modification date": None},
                    "n_pages": 1, "page_wh": None, "comments": [], "warnings": [], "cfg": {"implicit_headings": False, "no_degen": True}}
    try:
        rows = csvgrid.records(text, delim) if _sheet and _hcv_(None, "csvdialect") else csv.reader(io.StringIO(text), delimiter=delim)
        rows = [r for r in rows if any(x.strip() for x in r)]
    except csv.Error:
        text = text.replace("\r\n", "\n").replace("\r", "\n")
        csv.field_size_limit(1 << 30)
        rows = [r for r in csv.reader(io.StringIO(text), delimiter=delim) if any(x.strip() for x in r)]
    grid = []
    for i, r in enumerate(rows):
        grid.append([{"r": i, "c": j, "rs": 1, "cs": 1, "header": i == 0,
                      "kids": [{"t": "p", "text": x.strip(), "role": "paragraph", "style": {}}] if x.strip() else []}
                     for j, x in enumerate(r)])
    blocks = []
    if grid and _hcv_(None, "csvnoterows"):
        from .xlsx import note_tail
        nf = [sum(1 for x in r if x.strip()) for r in rows]
        r0 = 0
        while r0 < len(rows) - 1 and nf[r0] == 1 and _lead_ok(nf, r0) and _hcv_(None, "csvtitlerows"):
            blocks.append({"t": "p", "text": next(x for x in rows[r0] if x.strip()).strip(), "role": "paragraph", "page": 1,
                           "style": {"bold": False}, "sheet_title": True, "row0": r0})
            r0 += 1
        used = list(range(r0, len(rows)))
        tail = []
        w = max((len(r) for r in rows), default=0)
        if len(used) >= 2 and w >= 2:
            cells = {(i, j): (x.strip(), "s") for i, r in enumerate(rows) for j, x in enumerate(r) if x.strip()}
            used, tail = note_tail(cells, used, list(range(w)), 1, {}, False, any_one=True)
        if used:
            sub = grid[used[0]:used[-1] + 1]
            for k, g in enumerate(sub):
                for c in g:
                    c["r"] = k
                    c["header"] = k == 0
            blocks.append({"t": "table", "rows": sub, "ncols": w, "kind": "sheet" if _sheet else "csv", "page": 1})
        blocks.extend(tail)
    elif grid:
        blocks = [{"t": "table", "rows": grid, "ncols": max((len(r) for r in rows), default=0), "kind": "sheet" if _sheet else "csv", "page": 1}]
    return {"blocks": blocks, "meta": {"title": None, "author": None, "creation date": None, "modification date": None},
            "n_pages": 1, "page_wh": None, "comments": [], "warnings": [], "cfg": {"implicit_headings": False, "no_degen": True}}


def _unesc_pipe(x):
    import re
    return _rx5.search(x) is not None


_VOID = frozenset("br hr img wbr source input".split())
_INLINE = frozenset(("a abbr b bdi bdo big blockquote button center cite code dd del details dfn div dl dt em figcaption figure font h1 h2 h3 h4 h5 h6 i ins kbd label li mark nobr ol p picture pre "
                     "q s samp small span strike strong sub summary sup table tbody td tfoot th thead time tr tt u ul var video audio svg").split())
_BLOCKS = frozenset("p div ul ol li dl dt dd h1 h2 h3 h4 h5 h6 blockquote pre figure".split())
_CELL = _re_hoist.compile(r"(?P<code>(?<!`)(?P<n>`+)(?!`).+?(?<!`)(?P=n)(?!`))|<(?P<link>[A-Za-z][A-Za-z0-9+.\-]{1,31}:[^\s<>]*|[\w.!#$%&'*+/=?^{|}~\-]+@[\w.\-]+)>"
                          r"|(?P<tag><(?P<end>/?)(?P<name>[A-Za-z][A-Za-z0-9\-]*)(?:\s[^<>]*|/)?>)|\\(?P<esc>[<>])|(?P<note><!--.*?-->)|<")


def _lt(x):
    return x.replace("<", "&lt;").replace(">", "&gt;")


def _cell(c):
    if "<" not in c and "\\>" not in c and ("`" not in c or "&" not in c):
        return c

    def rep(m):
        if m.group("code"):
            return _lt(_ENTS.sub("&amp;", m.group(0)))
        if m.group("link"):
            return m.group("link")
        if not m.group("tag"):
            return m.group("note") or _lt(m.group("esc") or "<")
        n = m.group("name").lower()
        pair = n in _INLINE and _re_hoist.search(r"<%s%s\b" % ("" if m.group("end") else "/", _re_hoist.escape(n)), c, _re_hoist.I)
        return m.group(0) if n in _VOID or pair else _lt(m.group(0))
    return _CELL.sub(rep, c)


def _split_row(x):
    import re
    x = x.strip()
    if x.startswith("|"):
        x = x[1:]
    if _rx15.search(x):
        x = x[:-1]
    return [c.strip().replace("\\|", "|") for c in _rx5.split(x)]


def _md_edits(lines, off, md, _st, depth=0, toks=None):
    import re
    quote = _rx16
    if toks is None:
        toks = md.parse("\n".join(lines))
    edits, i = [], 0
    while i < len(toks):
        t = toks[i]
        if t.type == "heading_open" and t.markup in ("=", "-") and t.map:
            a, b = t.map
            seg = lines[a:b]
            pre, ok = "", True
            if t.level > 0:
                m0 = quote.match(seg[0])
                ok = bool(m0) and all(quote.match(x) for x in seg)
                pre = m0.group(0) if m0 else ""
            body_l = [quote.sub("", x).strip() for x in seg[:-1] if quote.sub("", x).strip()]
            if t.markup == "-" and len(quote.sub("", seg[-1]).strip()) < 2:
                ok = False
            if len(body_l) != 1 and not _st.hconv(None, "mdpassmulti"):
                ok = False
            if ok and body_l:
                edits.append((off + a, off + b, [pre + ("#" if t.markup == "=" else "##") + " " + " ".join(body_l)]))
        elif t.type == "table_open" and t.map:
            a, b = t.map
            j = i + 1
            while j < len(toks) and toks[j].type != "table_close":
                j += 1
            pre = _rx17.match(lines[a]).group(0) if t.level > 0 else ""
            k = a + 2
            while k < b and _unesc_pipe(lines[k][len(pre):]):
                k += 1
            if t.level == 0 or not _rx18.match(lines[a][len(pre):]):
                rows = [_split_row(lines[a][len(pre):])] + [_split_row(x[len(pre):]) for x in lines[a + 2:k]]
                w = max(len(r) for r in rows)
                rows = [r + [""] * (w - len(r)) for r in rows]
                edits.append((off + a, off + k, [pre + "<table>"] + [pre + "<tr>" + "".join("<td>%s</td>" % _cell(c) for c in r) + "</tr>" for r in rows] + [pre + "</table>"]
                              + ([pre.rstrip()] if k < len(lines) and lines[k][len(pre):].strip() else [])))
                if k < b and depth < 50 and t.level == 0:
                    edits.extend(_md_edits(lines[k:b], off + k, md, _st, depth + 1))
            i = j
        i += 1
    return edits


def md_pass(body, title=None):
    import re
    from .. import structure as _st
    lines = body.replace("\r\n", "\n").replace("\r", "\n").split("\n")
    md = _md_parser()
    toks0 = md.parse("\n".join(lines))
    edits = _md_edits(lines, 0, md, _st, toks=toks0)
    for i, t in enumerate(toks0):
        if t.type == "paragraph_open" and t.level == 0 and t.map[1] < len(lines) and lines[t.map[1]].strip() and toks0[i + 3].type != "html_block" and \
                any(x.lstrip().startswith("![") for x in lines[t.map[0]:t.map[1]]):
            edits.append((t.map[1], t.map[1], [""]))
    for t in toks0:
        if t.type in ("fence", "code_block") and t.map:
            for k in range(t.map[0], min(t.map[1], len(lines))):
                lines[k] = lines[k].replace("![", "!\x00[").replace("<img", "<\x00img").replace("<figure", "<\x00figure")
    for a, b, new in sorted(edits, key=lambda e: (-e[0], e[0] - e[1])):
        lines[a:b] = new
    txt = "\n".join(lines).strip("\n")
    if _st.hconv(None, "mdpasshtml"):
        txt = _html_tables_compact(txt)
    if _st.hconv(None, "mdfigstd"):
        from .. import stdmark
        txt = stdmark.md_standard(txt, (_st._RFMT[-1] if _st._RFMT else None) or _st._FMT[0] or "md")
    txt = txt.replace("\x00", "")
    if title and _st.hconv(None, "mdpasstitle"):
        txt = "# " + title + "\n\n" + txt
    return txt + "\n"
