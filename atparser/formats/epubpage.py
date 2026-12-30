"""Prepares one page of a book for the HTML reader."""
import posixpath
import re
import unicodedata
from collections import Counter

from lxml import etree
from lxml import html as LH

from .cssbox import _COMMENT, _RULE, _match_compound, _match_up, _parse_selector

_HEADS = ("h1", "h2", "h3", "h4", "h5", "h6")
_INLINE = {"a", "span", "small", "sup", "sub", "b", "i", "em", "strong", "font", "tt"}
_NUMBER = r"(\d{1,4}|[ivxlc]{1,8})"
_PAGE = re.compile(r"\W*(?:p(?:a?ge?)?|s(?:eite)?|\u7b2c)?\W*" + _NUMBER + r"\s*(?:\ucabd|\u9801|\u9875)?\W*", re.I)
_PAGE_ID = re.compile(r"(?:^|[^a-z])(?:page|pg|p)[_\-.]?" + _NUMBER + "$", re.I)
_PAGE_CLASS = re.compile(r"page[_\-]?(?:num|no(?!t)|nr|break)", re.I)
_BRACKETED = re.compile(r"\s*[\[({]\W*(?:p(?:a?ge?)?)?\W*" + _NUMBER + r"[\])}]", re.I)
CAPTION = 20
LINE = 80
WIDTH = (55, 100)
_APART = re.compile(r"float\s*:\s*right|position\s*:\s*absolute", re.I)
KEPT = "\ue00b"
_BLOCK = {"p", "div", "ul", "ol", "dl", "li", "table", "blockquote", "section", "article", "main", "aside", "header", "footer", "nav", "pre", "figure", "hr", "center", "address", *_HEADS}
_VERSE = re.compile(r"(?:^|[^a-z])(?:poem|poetry|verse|stanza|strophe|line-?group|lg|song|hymn|lyrics?)(?![a-z])", re.I)
_ITEM = re.compile(r"\s*(?:[\-*+#>|=\u2010-\u2013\u2022-\u2043\u25a0-\u25ff\u2700-\u27bf\u00b7\u30fb\u203a\u00bb\u00a7]|\d{1,3}[.)\uff0e\uff09]|[a-zA-Z]\)|\(\w{1,3}\))")
_END = re.compile(r"[.!?:\u2026\u3002\uff01\uff1f\uff1a][\"'\u201d\u2019\u300d\u300f)\]]*$")


def _types(e):
    v = " ".join(e.get(k) or "" for k in ("epub:type", "{http://www.idpf.org/2007/ops}type", "role"))
    return {t.lower().removeprefix("doc-") for t in v.split()} if v.strip() else set()


def _said(e):
    return "".join(e.itertext())


def _key(t):
    return "".join(c for c in unicodedata.normalize("NFKC", t or "").casefold() if c.isalnum())


def ruby(doc):
    for e in list(doc.iter("rp")):
        e.drop_tree()
    for r in list(doc.iter("ruby")):
        small = list(r.iter("rt", "rtc"))
        if small and not _key(_said(r))[len(_key("".join(map(_said, r.iter("rt"))))):]:
            continue
        for e in small:
            if e.getparent() is not None:
                e.drop_tree()


def pagemarks(doc, listed=None):
    listed = listed or {}
    for e in list(doc.iter(etree.Element)):
        ids = [k for k in (e.get("id"), e.get("name") if e.tag == "a" else None) if k]
        said = _said(e) if ids or e.get("class") or _types(e) else ""
        if len(said) > 24:
            continue
        numbers = {listed[k].casefold() for k in ids if listed.get(k)} | {m[1].casefold() for k in ids if (m := _PAGE_ID.search(k))}
        m = _PAGE.fullmatch(said)
        if m:
            brk = "pagebreak" in _types(e)
            if brk or e.tag in _INLINE and not e.get("href") and (_PAGE_CLASS.search(e.get("class") or "") or m[1].casefold() in numbers):
                if not brk and any(a.tag in _HEADS for a in e.iterancestors()):
                    continue
                for x in e.iter():
                    x.text = None if isinstance(x.tag, str) else x.text
                    x.tail = x.tail if x is e else None
        elif not said.strip() and numbers:
            m = _BRACKETED.match(e.tail or "")
            if m and m[1].casefold() in numbers:
                e.tail = e.tail[m.end():]


def _is_file(alt, src):
    base = posixpath.basename((src or "").split("?")[0]).casefold()
    return bool(base) and posixpath.basename(alt.strip().replace("\\", "/")).casefold() in (base, base.rsplit(".", 1)[0])


def _caption(img):
    for up in img.iterancestors("figure"):
        cap = next(up.iter("figcaption"), None)
        return _said(cap) if cap is not None else ""
    e = img
    while e.getnext() is None and not (e.tail or "").strip() and e.getparent() is not None and e.getparent().tag in ("p", "div", "a", "span", "center") and not _key(_said(e.getparent())):
        e = e.getparent()
    if (e.tail or "").strip():
        return ""
    e = e.getnext()
    while e is not None and (not isinstance(e.tag, str) or e.tag == "br"):
        e = e.getnext()
    return _said(e) if e is not None else ""


def pictures(doc):
    for s in list(doc.iter("svg")):
        inside = [x for x in s.iter(etree.Element) if x.tag.rsplit(":", 1)[-1] in ("image", "text", "path", "rect", "circle", "ellipse", "line", "polygon", "polyline", "use", "foreignobject")]
        if len(inside) == 1 and inside[0].tag.rsplit(":", 1)[-1] == "image" and s.getparent() is not None:
            src = next((v for k, v in inside[0].attrib.items() if k.rsplit("}", 1)[-1].rsplit(":", 1)[-1] == "href"), None)
            if src and not src.startswith("data:"):
                img = LH.Element("img", src=src, alt=" ".join(_said(next(s.iter("title"), s)).split()))
                img.tail = s.tail
                s.getparent().replace(s, img)
    for img in doc.iter("img"):
        alt = img.get("alt") or ""
        a = _key(alt)
        if a and _is_file(alt, img.get("src")):
            img.set("alt", "")
        elif a:
            c = _key(_caption(img))
            if a in c and len(c) <= len(a) + CAPTION:
                img.set("alt", "")


def pictitles(doc, entries):
    heads = [h for h in doc.iter(*_HEADS)]
    for h in heads:
        img = next(h.iter("img"), None)
        if img is None or _key(_said(h)):
            continue
        around = {k for x in [h, *h.iter(), *h.iterancestors("div", "section", "article")] for k in ((x.get("id"), x.get("name")) if isinstance(x.tag, str) else ()) if k}
        prev = h.getprevious()
        if prev is not None and isinstance(prev.tag, str) and not _key(_said(prev)):
            around |= {k for k in (prev.get("id"), prev.get("name")) if k}
        label = next((t for t, at in entries if at in around or not at and h is heads[0]), None) or (img.get("alt") or "").strip()
        if _key(label) and not _is_file(label, img.get("src")):
            h.text = label
            if _key(img.get("alt")) in _key(label):
                img.set("alt", "")


def boxes(docs):
    found, seen = [], Counter()
    for doc in docs:
        body = doc.find("body")
        for e in body.iterchildren("header", "footer") if body is not None else ():
            words = "".join(c for c in _key(_said(e)) if not c.isdigit())
            found.append((e, words))
            seen[words] += 1
    for e, words in found:
        if words and seen[words] == 1 or next(e.iter(*_HEADS), None) is not None:
            e.tag = "div"


def _leaf(e):
    return not any(c.tag in _BLOCK for c in e.iterdescendants(etree.Element))


def _broken(e):
    out = [e.text or ""]
    for c in e:
        if c.tag == "br":
            out.append("")
        elif isinstance(c.tag, str):
            inner = _broken(c)
            out[-1] += inner[0]
            out += inner[1:]
        out[-1] += c.tail or ""
    return out


def _wide(c):
    return unicodedata.east_asian_width(c) in "WF"


def _columns(t):
    return sum(2 if _wide(c) else 1 for c in t)


def _full(rows):
    width = max(map(_columns, rows))
    if not WIDTH[0] <= width <= WIDTH[1]:
        return [None] * (len(rows) - 1)
    full = [bool(a and b) and _columns(a) + _columns(b[0] if _wide(b[0]) else b.split(" ")[0]) + 1 > width - 3 for a, b in zip(rows, rows[1:])]
    sure = sum(f and not _END.search(a) for f, a in zip(full, rows))
    return full if sure and sure >= 0.7 * sum(bool(a and b) for a, b in zip(rows, rows[1:])) else [None] * len(full)


def lines(doc):
    for box in list(doc.iter("div", "section", "blockquote")):
        if not (_VERSE.search(box.get("class") or "") or _VERSE.search(" ".join(_types(box)))) or any(a.tag in ("td", "th", "li") for a in box.iterancestors()):
            continue
        run = []
        for c in [*box.iterchildren(etree.Element), None]:
            text = " ".join(_said(c).split()) if c is not None and c.tag in ("div", "p") and _leaf(c) and next(c.iter("img", "br"), None) is None else ""
            if _key(text) and len(text) <= LINE and not _ITEM.match(text):
                run.append(c)
                continue
            for x in run[1:]:
                last = run[0][-1] if len(run[0]) else None
                if last is None:
                    run[0].text = (run[0].text or "").rstrip()
                else:
                    last.tail = (last.tail or "").rstrip()
                x.text, x.tail = KEPT + (x.text or "").lstrip(), None
                run[0].append(x)
                x.drop_tag()
            if len(run) > 1:
                run[0].tag = "p"
            run = []
    for e in list(doc.iter("p", "div", "blockquote", "center", "address")):
        if next(e.iter("br"), None) is None or not _leaf(e) or any(a.tag in ("td", "th", "li", "dd", "dt", *_HEADS) for a in e.iterancestors()):
            continue
        rows = [" ".join(t.split()) for t in _broken(e)]
        if any(map(_ITEM.match, rows)) or sum(map(bool, rows)) < 2:
            continue
        for br, a, b, full in zip(list(e.iter("br")), rows, rows[1:], _full(rows)):
            if a and b and (not full or _wide(a[-1]) and _wide(b[0])):
                br.tail = ("" if full else KEPT) + (br.tail or "").lstrip()
                br.drop_tag()


def ready(doc, on, entries=(), listed=None):
    if on("bookruby"):
        ruby(doc)
    if on("bookpagemark"):
        pagemarks(doc, listed)
    if on("bookpicture"):
        pictures(doc)
        pictitles(doc, entries)


def beside(doc, css):
    chains = []
    for names, rule in _RULE.findall(_COMMENT.sub("", css)) if _APART.search(css) else ():
        if "@" not in names and _APART.search(rule):
            chains += filter(None, map(_parse_selector, names.split(",")))

    def apart(e):
        return _APART.search(e.get("style") or "") or any(_match_compound(e, c[0][0]) and _match_up(e, c, 0) for c in chains)
    for e in doc.iter(*_INLINE):
        if apart(e):
            prev = e.getprevious()
            front = (e.getparent().text if prev is None else prev.tail or (_said(prev) if prev.tag in _INLINE else "")) or ""
            if front[-1:].strip() and _key(_said(e)):
                e.text = " " + (e.text or "")
            if (e.tail or "")[:1].isalnum():
                e.tail = " " + e.tail
