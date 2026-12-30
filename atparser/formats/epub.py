"""Reader for EPUB books."""
import posixpath
import re
from .. import booktree, postable, svgpic, zipsalv

from ..xmlutil import attr, ln, parse_xml
from . import epubchap, epubnotes, epubpage
from .epubpkg import Package
from .html import Walker, decode, _parse_css as parse_css, parse_indents
from . import csscount
from . import html as _H


_BREAK = re.compile(r"\s*%s\s*" % epubpage.KEPT)


def _similar92(a, b):
    import difflib
    sm = difflib.SequenceMatcher(None, a, b)
    return sm.real_quick_ratio() >= 0.92 and sm.quick_ratio() >= 0.92 and sm.ratio() >= 0.92


def _metatitle(blocks, title):
    import re as _re
    import difflib
    def key(t):
        return _re.sub(r"[\W_]+", "", _re.sub(r"<[^>]+>", "", t or "")).lower()
    k = key(title)
    if len(k) < 8:
        return
    def flat(bl, depth=0):
        for x in bl:
            if x.get("t") == "table" and depth < 2:
                for row in x.get("rows") or []:
                    for cell in row:
                        yield from flat(cell.get("kids") or [], depth + 1)
            elif x.get("t") == "p":
                yield x
    allp = list(flat(blocks))
    seen = 0
    for b in allp:
        seen += 1
        if seen > 60:
            return
        tx = b.get("text") or ""
        if b.get("list") or b.get("in_cell") or b.get("role", "paragraph") != "paragraph" or "\n" in tx.strip() or len(tx) > 300:
            continue
        kb = key(tx)
        if len(kb) >= 8 and (kb == k or _similar92(kb, k)):
            if b.get("outline"):
                return
            i = allp.index(b)
            later = max([(x.get("style") or {}).get("size") or 0 for x in allp[i + 1:]] or [0])
            rivals = [x for x in allp[:i] if not x.get("outline") and (x.get("style") or {}).get("bold") and
                      ((x.get("style") or {}).get("size") or 0) > later > 0 and not x.get("list") and x.get("role", "paragraph") == "paragraph"]
            if not rivals:
                if any(x.get("outline") for x in allp) or any(
                        ((x.get("style") or {}).get("bold") or ((x.get("style") or {}).get("size") or 0) > 12.5) for x in allp[:i]):
                    return
                b["outline"] = 1
                b["style"] = {"size": 24.0, "bold": True}
                return
            for x in rivals:
                x["style"] = {"size": 12.0, "bold": False}
            b["outline"] = 1
            b["style"] = {"size": 24.0, "bold": True}
            return


def _drm(z):
    out = set()
    if "META-INF/encryption.xml" in z.namelist():
        er = parse_xml(z.read("META-INF/encryption.xml"))
        for c in er.iter() if er is not None else []:
            if ln(c) == "CipherReference":
                out.add(attr(c, "URI"))
    return out


def _rules(z, book, name, doc):
    css = ""
    for e in doc.iter("link"):
        sheet = book.find(e.get("href"), posixpath.dirname(name))
        if (e.get("rel") or "").lower() == "stylesheet" and sheet:
            try:
                css += decode(z.read(sheet)) + "\n"
            except Exception:
                if "damaged style sheet %s" % sheet not in book.warnings:
                    book.warnings.append("damaged style sheet %s" % sheet)
    for e in doc.iter("style"):
        css += (e.text or "") + "\n"
    return css


class _Reader(Walker):
    def notes_one(self, el):
        label = el.get("data-note")
        if label is None:
            return Walker.notes_one(self, el)
        links = []
        text = " ".join(self.inline_text(el, links).split())
        self.para("[^%s]: %s" % (label, text), links, role="footnote")


def _walk(doc, css, name, navdoc, warnings):
    body = doc.find("body")
    if _H.hconv_html("postable"):
        postable.take(doc)
    svgpic.take(doc, css)
    if _H.hconv_html("countnum"):
        csscount.take(doc, css)
    w = _Reader(parse_css(css))
    w.cssind = parse_indents(css)
    if _H.hconv_html("edgedepth"):
        from .cssbox import Cascade
        w.cas = Cascade(css)
    if _H.hconv_html("listlabel"):
        from .listlabel import Labels
        w.labels = Labels(css, doc)
    _H._STATE["hidsel"] = _H.parse_hidden(css) if _H.hconv_html("hidcss") else {}
    _H._STATE["panels"] = ()
    w.epub = True
    if _H.hconv_html("epubrel"):
        w.base = name
    w.navdoc = navdoc
    if navdoc:
        for a in (body if body is not None else doc).iter("a"):
            a.attrib.pop("href", None)
    from ..structure import hconv
    if navdoc and hconv(None, "booktoccount"):
        epubchap.uncount(doc)
    if body is not None and hconv(None, "tocnest"):
        from .epubtoc import transform
        try:
            transform(body, css)
        except Exception:  # noqa: BLE001
            warnings.append("tocnest failed %s" % name)
    if hconv(None, "bookbeside"):
        try:
            epubpage.beside(doc, css)
        except Exception as e:  # noqa: BLE001
            warnings.append("boxes beside the lines of %s: %s" % (name, type(e).__name__))
    _H._STATE["epub"] = True
    try:
        w.walk(body if body is not None else doc)
    finally:
        _H._STATE["epub"] = False
    return w


WHOLE = 20 << 20


def _pages(z, book, names, navs):
    from ..structure import hconv
    names = list(names)
    closed = {(e.name, e.anchor) for e in book.toc} | {(n, a) for _, n, a in book.pages}
    entries, listed = {}, {}
    for e in book.toc:
        entries.setdefault(e.name, []).append((e.label, e.anchor))
    for number, n, a in book.pages:
        listed.setdefault(n, {})[a] = number

    def tried(what, f, *a):
        try:
            f(*a)
        except Exception as e:
            book.warnings.append("%s: %s: %s" % (what, type(e).__name__, str(e)[:100]))
    size = sum(z.getinfo(n).file_size for n in names)
    for part in [names] if size <= WHOLE else [[n] for n in names]:
        docs = {n: book.page(n) for n in part}
        good = {n: d for n, d in docs.items() if d is not None}
        for n, d in good.items():
            tried("page %s" % n, epubpage.ready, d, lambda rule: hconv(None, rule), entries.get(n, ()), listed.get(n))
        if hconv(None, "bookbox") and size <= WHOLE:
            tried("boxes", epubpage.boxes, good.values())
        if hconv(None, "bookopening"):
            tried("chapters not found", epubchap.openings, good, [(e.name, e.anchor, e.label, e.depth) for e in book.toc], navs, book.titles)
        if hconv(None, "booknotes"):
            tried("notes not linked", epubnotes.link, good, book.place, navs, closed, hconv(None, "booknotenear"))
        for n, d in good.items():
            if hconv(None, "bookline"):
                tried("lines of %s" % n, epubpage.lines, d)
        for n in part:
            yield n, docs.pop(n)


def read(path):
    from ..structure import hconv
    z = zipsalv.open_zip(path)
    book = Package(z)
    warnings = book.warnings
    locked = _drm(z)
    meta = {"title": book.title, "author": book.author, "creation date": book.date, "modification date": None}
    blocks, number, navs = [], {}, set()
    entries = {}
    for k, e in enumerate(book.toc):
        entries.setdefault(e.name, []).append((k, e))
    for item in filter(book.is_page, book.order):
        name = item.name
        if "nav" in item.props:
            if not (_H.hconv_html("navspine") and name in book.listed):
                continue
            navs.add(name)
        if name in locked or name.replace(book.base + "/", "") in locked:
            warnings.append("encrypted resource skipped: %s" % name)
            continue
        number[name] = len(number) + 1
    for name, doc in _pages(z, book, number, navs):
        page, navdoc = number[name], name in navs
        if doc is None:
            warnings.append("unreadable %s" % name)
            continue
        w = _walk(doc, _rules(z, book, name, doc), name, navdoc, warnings)
        for b in w.blocks:
            b["page"] = page
            if b["t"] == "p" and b.get("outline"):
                _cs = w.css.get("h%d" % b["outline"], {})
                b["style"] = {"size": _cs.get("size") or 12.0 * {1: 2.0, 2: 1.5, 3: 1.17, 4: 1.0, 5: 0.83, 6: 0.67}[b["outline"]],
                              "bold": _cs.get("bold", True)}
            elif b["t"] == "p" and not (b.get("style") or {}).get("size") and b.get("role", "paragraph") == "paragraph":
                b["style"] = dict(b.get("style") or {}, size=12.0, bold=bool((b.get("style") or {}).get("bold")))
            if b["t"] == "figure" and b.get("src") and not b["src"].startswith("svg:"):
                b["src"] = posixpath.normpath(posixpath.join(posixpath.dirname(name), b["src"]))
        for b in booktree.lines(w.blocks):
            if epubpage.KEPT in (b.get("text") or ""):
                to = " " if b.get("outline") or b.get("list") or b.get("role") == "footnote" else "\n"
                clean = lambda t: _BREAK.sub(to, t) if isinstance(t, str) else t  # noqa: E731, B023
                b["text"] = clean(b["text"]).strip()
                if b.get("links"):
                    b["links"] = [type(k)([clean(k[0]), *k[1:]]) if k else k for k in b["links"]]
        if navdoc and hconv(None, "bookpoint"):
            for b in filter(lambda b: b.get("list"), booktree.lines(w.blocks)):
                b["_tocl"] = True
        if entries and hconv(None, "bookpoint"):
            booktree.pointers(w.blocks, name, entries, lambda url: book.place(url, name))
        heads = [(h, w.hidx[id(h)], rank) for h, rank in w.heads if id(h) in w.hidx and w.hidx[id(h)] < len(w.blocks)]
        if name in entries:
            booktree.locate(entries[name], [(h, w.blocks[n]) for h, n, _ in heads], doc)
        if hconv(None, "booksection"):
            for n, mark in booktree.sections(heads, len(blocks)):
                w.blocks[n].update(mark)
        blocks.extend(w.blocks)
    if hconv(None, "epubmetatitle"):
        _metatitle(blocks, meta.get("title"))
    out = {"blocks": blocks, "meta": meta, "n_pages": max(1, len(number)), "page_wh": None, "comments": [], "warnings": warnings,
           "toc": [e.label for e in book.toc][:500]}
    out["cfg"] = {"_book": {"titles": [t for t in (*book.titles, book.navtitle) if t], "toc": [(e.label, e.depth) for e in book.toc],
                            "titlepages": {number[n] for n, k in book.marks.items() if "titlepage" in k and n in number},
                            "contents": {number[n] for n in number if n == book.nav or "toc" in book.marks.get(n, ())}}}
    if book.toc:
        out["cfg"]["toc"] = [(e.label, e.depth) for e in book.toc][:500]
    return out
