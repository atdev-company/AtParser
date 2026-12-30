"""Links note marks of a book to their notes."""
import re
import unicodedata
from collections import Counter

from lxml import etree
from lxml import html as LH

REAR = {"endnote", "endnotes", "rearnote", "rearnotes"}
REF = {"noteref", "annoref"}
BODY = {"footnote", "endnote", "rearnote", "annotation"}
LISTS = {"footnotes", "endnotes", "rearnotes"}
LONG = 20000
_HEADS = ("h1", "h2", "h3", "h4", "h5", "h6")
_BLOCK = {"p", "li", "div", "aside", "dd", "dt", "td", "th", "tr", "tbody", "table", "blockquote", "section", "article", "main", "body", "ul", "ol", "dl", "pre", "figure", "figcaption", "caption",
          "header", "footer", "nav", "center", "hr", *_HEADS}
_LARGE = {"html", "body", "section", "article", "main", "ul", "ol", "dl", "nav", "header"}
_HEAVY = ("table", "ul", "ol", "dl", "pre", "figure", "img", "svg")
_NAMED = re.compile(r"note|(?:^|[\s_\-])fn|ftn", re.I)
_BACK = {"backlink", "referrer"}
_SIGNS = "*\u2020\u2021\u00a7\u00b6#\u203b\u2731\u204e"
_WORDS = r"(?:\u6ce8|\u8a3b|\uc8fc|\u8a33\u6ce8|(?:foot|end)?note|fn)?[\s.]*"
_MARK = re.compile(r"[\[({<]*\s*" + _WORDS + r"(\d{1,4}[a-z]?|(?=[ivxl])(?:xl|l?x{0,3})(?:ix|iv|v?i{0,3})|[a-z]|[%s]{1,5}\s?\d{0,3})\s*[\])}>]*[.:]?" % re.escape(_SIGNS), re.I)
_OPEN = re.compile(r"[\s\[({<\uff08\uff3b\u3014\u3010]*" + _WORDS, re.I)
_CLOSE = re.compile(r"[\s\])}>\uff09\uff3d\u3015\u3011.:\uff1a\uff0e\u3001,]*")
_REST = re.compile(r"\s*(?:\(\s*,*\s*\)|\[\s*,*\s*\]|[\s,.:])*")
_PAIRS = {"[": "]", "(": ")", "\uff08": "\uff09", "\uff3b": "\uff3d", "\u3014": "\u3015"}


def _types(e):
    v = " ".join(e.get(k) or "" for k in ("epub:type", "{http://www.idpf.org/2007/ops}type", "role"))
    return {t.lower().removeprefix("doc-") for t in v.split()} if v.strip() else set()


def _said(e):
    return "".join(e.itertext())


def _word(t):
    return any(c.isalnum() for c in t)


def _size(t):
    return sum(map(str.isalnum, t))


def _named(e, *more):
    return e is not None and _NAMED.search(" ".join([e.get("class") or "", e.get("id") or "", *more])) is not None


def canon(t):
    m = _MARK.fullmatch(unicodedata.normalize("NFKC", t).strip())
    k = m[1].casefold().replace(" ", "") if m else None
    return k and (k.lstrip(_SIGNS) or k)


def _block(e):
    while e.tag not in _BLOCK and e.getparent() is not None:
        e = e.getparent()
    return e


def _before(x, top):
    out = []
    while x is not top:
        for s in x.itersiblings(preceding=True):
            out.append(s.tail or "")
            if isinstance(s.tag, str):
                out.append(_said(s))
        x = x.getparent()
        out.append(x.text or "")
    return "".join(reversed(out))


def _next(e):
    e = e.getnext()
    while e is not None and not isinstance(e.tag, str):
        e = e.getnext()
    return e


def _start(x, mark):
    b = _block(x)
    if x is not b:
        front = _before(x, b)
        if _word(front) and canon(front.strip(" ([\n")) != mark:
            b = _next(b) if not _word(_said(b)[len(front):]) else None
        elif not _word(_said(x) + (x.tail or "")) and any(isinstance(c.tag, str) and c.tag in _BLOCK for c in b):
            b = _next(x)
    for _ in range(3):
        if b is None or _word(_said(b)):
            break
        b = _next(b)
    if b is None or b.tag not in _BLOCK or b.tag in _HEADS:
        return None
    return next(b.iterancestors("tr"), b) if b.tag in ("td", "th", "tbody") else b


def _whole(b, load):
    for up in b.iterancestors():
        if up.tag in _LARGE or b.tag == "li" or load[up] > 1 or _word(_before(b, up)):
            break
        if up.tag in ("li", "aside", "dd") or _types(up) & BODY or up.tag in ("div", "blockquote") and re.search(r"note(?!s)", up.get("class") or "", re.I):
            b = up
        elif up.tag != "div":
            break
    if b.tag != "tr":
        return b
    table = next(b.iterancestors("table"), None)
    return b if table is not None and all(load[r] for r in table.iter("tr") if _word(_said(r))) else None


def _parts(note):
    out = [note]
    while note.tag == "dt" and _next(out[-1]) is not None and _next(out[-1]).tag == "dd":
        out.append(_next(out[-1]))
    return out


def _number(li):
    ol = li.getparent()
    if li.tag != "li" or ol is None or ol.tag != "ol":
        return None
    n = int(ol.get("start")) if (ol.get("start") or "").isdigit() else 1
    for c in ol.iterchildren("li"):
        n = int(c.get("value")) if (c.get("value") or "").isdigit() else n
        if c is li:
            return str(n)
        n += 1


def _lead(raw, mark):
    i = _OPEN.match(raw).end()
    for k in range(1, 9) if mark else ():
        if canon(raw[i:i + k]) == mark and not raw[i + k:i + k + 1].isalnum():
            return i, _CLOSE.match(raw, i + k).end()
    return 0, 0


class _Pages:
    def __init__(self, docs, place):
        self.docs, self.place = docs, place
        self.ids = {}
        for name, doc in docs.items():
            d = self.ids[name] = {}
            for e in doc.iter(etree.Element):
                for key in (e.get("id"), e.get("name") if e.tag == "a" else None):
                    if key:
                        d.setdefault(key, e)

    def target(self, a, at):
        name, anchor = self.place(a.get("href"), at)
        return name, anchor, self.ids.get(name, {}).get(anchor)

    def back(self, a, at, ref, home):
        name, _, x = self.target(a, at) if "#" in (a.get("href") or "") else (None, "", None)
        if x is None or name != home:
            return 0
        line = _block(ref)
        return 2 if x.tag not in _BLOCK and (_block(x) is line or ref in x.iter("a")) else 1 if x is line or x in line.iterancestors() and x.tag not in _LARGE else 0


def _marks(pages, skip, closed):
    for at, doc in pages.docs.items():
        for a in doc.iter("a") if at not in skip else ():
            if "#" not in (a.get("href") or ""):
                continue
            kinds, said = _types(a), _said(a)
            if kinds & (_BACK | {"biblioref", "glossref"}):
                continue
            name, anchor, x = pages.target(a, at)
            typed = bool(kinds & REF) or x is not None and bool(_types(x) & BODY)
            mark = canon(said) if typed or len(said) <= 24 else None
            if not typed and (mark is None and (_word(said) or next(a.iter("img"), None) is None) or not _word(_before(a, _block(a)))):
                continue
            note = _start(x, mark) if x is not None and (name, anchor) not in closed else None
            if note is not None and a not in note.iter("a"):
                yield a, at, mark, note, name, anchor


def _sure(pages, a, at, mark, note, name, anchor):
    own = _types(note)
    if _types(a) & REF or own & BODY or any(_types(u) & (BODY | LISTS) for u in note.iterancestors()):
        return note.tag not in _LARGE or bool(own & BODY)
    said = " ".join(map(_said, _parts(note)))
    if note.tag in _LARGE or next(note.iter(*_HEADS), None) is not None or len(said) > LONG or _size(said) < len(mark or "") + 2:
        return False
    look = unicodedata.normalize("NFKC", _said(a)).strip()
    raised = next(a.iter("sup"), None) is not None or next(a.iterancestors("sup"), None) is not None
    raised = raised or look[:1] == "[" or _before(a, _block(a)).rstrip()[-1:] == "[" and (a.tail or "").lstrip()[:1] == "]" or mark is not None and not mark.isalnum()
    way = max([pages.back(k, name, a, at) for part in _parts(note) for k in part.iter("a")], default=0)
    if mark is None or mark.isalpha() and not raised:
        way = way if way == 2 and mark is not None else 0
    same = mark is not None and (_lead(said, mark)[1] > 0 or _number(note) == mark)
    return way + raised + same + _named(a) + _named(note, anchor) >= 2


def _texts(e):
    yield e, "text"
    for c in e:
        if isinstance(c.tag, str):
            yield from _texts(c)
        yield c, "tail"


def _cut(e, n):
    for x, at in _texts(e) if n else ():
        t = getattr(x, at) or ""
        setattr(x, at, t[n:])
        n -= min(n, len(t))
        if not n:
            return


def _around(e):
    prev, up = e.getprevious(), e.getparent()

    def write(head, tail):
        e.tail = tail
        if prev is not None:
            prev.tail = head
        else:
            up.text = head
    return (prev.tail if prev is not None else up.text) or "", e.tail or "", write


def _put(e, text=""):
    alone = e
    while alone.getparent().tag in ("sup", "span", "small", "b", "strong", "i", "em") and _said(alone.getparent()).strip() == _said(alone).strip() and len(alone.getparent()) == 1:
        alone = alone.getparent()
    head, tail, write = _around(alone)
    close = _PAIRS.get(head.rstrip()[-1:])
    if close and tail.lstrip()[:1] == close:
        write(head.rstrip()[:-1], tail.lstrip()[1:])
    head, tail, write = _around(e)
    write(head + text + tail, None)
    e.getparent().remove(e)


def _write_mark(a, mark, label):
    if mark is not None or not _word(_said(a)):
        _put(a, "[^%s]" % label)
    else:
        for k in ("href", "epub:type", "role"):
            a.attrib.pop(k, None)
        a.tail = "[^%s]%s" % (label, a.tail or "")


def _no_mark(note, mark):
    raw = _said(note)
    begin, end = _lead(raw, mark)
    if end and _number(note) is not None and not raw[:begin].strip():
        n = begin
        for x, at in _texts(note):
            n -= len(getattr(x, at) or "")
            if n < 0:
                return end if at == "text" and x.tag not in _BLOCK else 0
    return end


def _write_note(pages, note, name, refs, label):
    mark = refs[0][2]
    for more in _parts(note)[1:]:
        note.append(more)
    prev = note.getprevious()
    if note.tag == "dd" and prev is not None and prev.tag == "dt" and mark and canon(_said(prev)) == mark:
        note.getparent().remove(prev)
    n = _no_mark(note, mark)
    _cut(note, n)
    size = _size(_said(note))
    for a in list(note.iter("a")):
        if not (_types(a) & _BACK or any(pages.back(a, name, r, at) for r, at, _ in refs)):
            continue
        said, front = _said(a), _before(a, note)
        letters = _size(said)
        if not letters or letters <= 20 and 2 * letters < size and (not _word(front) or not _word(_said(note)[len(front) + len(said):])):
            n = n or not _word(front)
            _put(a)
        else:
            a.drop_tag()
    if n:
        _cut(note, _REST.match(_said(note)).end())
    rest = None
    for c in list(note):
        if rest is None and isinstance(c.tag, str) and (c.tag in _HEAVY or next(c.iter(*_HEAVY), None) is not None) and _word(_before(c, note)):
            rest = LH.Element("div")
        if rest is not None:
            rest.append(c)
    for c in note.iter(etree.Element):
        if c is not note and c.tag in _BLOCK:
            c.tail = " " + (c.tail or "")
    note.attrib.clear()
    note.tag = "aside"
    note.set("epub:type", "footnote")
    note.set("data-note", label)
    if rest is not None:
        rest.tail, note.tail = note.tail, None
        note.addnext(rest)
        rest.set("data-note-rest", label)


def _is_note(e):
    return e.tag == "aside" and e.get("data-note") is not None


def _open_up(notes, typed):
    boxes = {}
    for note in notes:
        for up in note.iterancestors():
            if up.tag in ("body", "html") or up in boxes:
                break
            boxes[up] = True
    for up in boxes:
        if up.tag in ("ol", "ul", "dl"):
            for c in up.iterchildren("li", "dt", "dd"):
                c.text = ("%s. " % c.get("value") if up.tag == "ol" and c.get("value") else "") + (c.text or "").lstrip()
                c.tag = "div"
        if up.tag in ("ol", "ul", "dl", "table", "tbody", "aside", "footer"):
            up.tag = "div"
        if all(_is_note(c) for c in up if isinstance(c.tag, str)):
            for k in ("class", "style"):
                up.attrib.pop(k, None)
    for e in [*boxes, *typed]:
        for k in ("epub:type", "{http://www.idpf.org/2007/ops}type", "role", "hidden"):
            e.attrib.pop(k, None)
        if re.search(r"display\s*:\s*none", e.get("style") or "", re.I):
            e.attrib.pop("style")
        e.tag = "div" if e.tag in ("aside", "footer") else e.tag


def _heading(docs, notes):
    levels = Counter(int(h.tag[1]) for h in (next(d.iter(*_HEADS), None) for d in docs.values()) if h is not None)
    boxes = {up: name for note, name in notes for up in note.iterancestors() if up.tag != "html"} if levels else {}
    for box, name in boxes.items():
        kids = [c for c in box if isinstance(c.tag, str) and _word(_said(c))]
        if len(kids) < 2 or kids[0].tag not in ("p", "div") or not all(map(_is_note, kids[1:])) or _word((box.text or "") + "".join(c.tail or "" for c in box)):
            continue
        line = _said(kids[0]).strip()
        if len(line) <= 40 and "[^" not in line and next(kids[0].iter(*_HEADS, "aside", "img", "table", "li"), None) is None:
            above = next(docs[name].iter(*_HEADS), None)
            kids[0].tag = "h%d" % (min(6, int(above.tag[1]) + 1) if above is not None else levels.most_common(1)[0][0])


def _unit(ref):
    unit = _block(ref)
    for up in unit.iterancestors():
        if up.tag in ("body", "section", "article", "main", "aside"):
            break
        if up.tag in ("ul", "ol", "dl", "table", "blockquote", "figure"):
            unit = up
    return unit


def _follow(docs, notes, units):
    stay = set()
    for doc in docs.values():
        fresh, inside = False, None
        for event, e in etree.iterwalk(doc, events=("start", "end")):
            if event == "end":
                inside = None if e is inside else inside
                fresh = fresh and (inside is not None or not _word(e.tail or ""))
            elif inside is None:
                if e.tag in _HEADS:
                    fresh, inside = True, e
                elif _is_note(e) or e.get("data-note-rest"):
                    inside = e
                    if fresh:
                        stay.add(e)
                elif _word(e.text or ""):
                    fresh = False
    last = {}
    for note, unit in zip(notes, units):
        if note in stay or unit is None or unit in note.iterancestors():
            continue
        unit = next((up for up in unit.iterancestors() if _is_note(up)), unit)
        rest = _next(note)
        for e in (note, rest) if rest is not None and rest.get("data-note-rest") == note.get("data-note") else (note,):
            head, tail, write = _around(e)
            write(head + tail, None)
            last.get(unit, unit).addnext(e)
            last[unit] = e


def _labels(marks):
    own = [m for m in marks if m and m.isdigit()]
    own = {m: str(int(m)) for m in own} if len({int(m) for m in own}) == len(own) else {}
    n = max(map(int, own), default=0)
    for m in marks:
        n += m not in own
        yield own[m] if m in own else str(n)


def link(docs, place, skip=(), closed=(), near=True):
    pages = _Pages(docs, place)
    found = [x for x in _marks(pages, skip, closed) if _sure(pages, *x)]
    starts = {x[3]: None for x in found}
    load = Counter(up for b in starts for up in [b, *b.iterancestors()])
    whole = {b: _whole(b, load) for b in starts}
    notes = {}
    for a, at, mark, b, name, _ in found:
        w = whole[b]
        if w is not None and load[w] == 1 and w not in a.iterancestors():
            notes.setdefault(w, (name, []))[1].append((a, at, mark))
    typed = [e for name, d in docs.items() if name not in skip for e in d.iter(etree.Element) if e not in notes and _types(e) & (BODY | LISTS)]
    for ol in {note.getparent(): None for note in notes if _number(note)}:
        for li, n in [(li, _number(li)) for li in ol.iterchildren("li")]:
            li.set("value", n)
    units = [_unit(refs[0][0]) if refs[0][1] == name and not any(_types(e) & REAR for e in [note, *note.iterancestors()]) else None for note, (name, refs) in notes.items()]
    for (note, (name, refs)), label in zip(notes.items(), list(_labels([next((m for _, _, m in refs if m), None) for _, refs in notes.values()]))):
        _write_note(pages, note, name, refs, label)
        note.set("data-note", label)
    for note, (_, refs) in notes.items():
        for a, _, mark in refs:
            _write_mark(a, mark, note.get("data-note"))
    _open_up(notes, typed)
    _heading(docs, [(n, name) for n, (name, _) in notes.items()])
    if near:
        _follow(docs, notes, units)
    return len(notes)
