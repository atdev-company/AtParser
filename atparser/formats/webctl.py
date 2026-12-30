"""Removes controls and placeholders that surround the text of a web page."""
import re
from bisect import bisect_left, bisect_right

HEADS = ("h1", "h2", "h3", "h4", "h5", "h6")
_INLINE = {"a", "span", "small", "sup", "sub", "font", "b", "strong", "i", "em", "u", "big", "bdi"}
_OPEN, _CLOSE = "[(\uff3b\uff08\u3010\u3014", "])\uff3d\uff09\u3011\u3015"
_SEP = "|\u00b7\u2022/\uff5c\u2502-\u2013\u2014 \t\r\n\u00a0"
_EDIT = re.compile(r"(?<![a-z])edit(?:section|link|button|btn|mode|page|post)?(?![a-z])", re.I)


def _alnum(s):
    return any(ch.isalnum() for ch in s)


def _words(s):
    return " ".join("".join(ch if ch.isalnum() else " " for ch in s).lower().split())


def _pieces(e, link, out, skip):
    if e.text:
        out.append((e, "text", link))
    for c in e:
        if isinstance(c.tag, str) and not skip(c):
            _pieces(c, c if c.tag == "a" and c.get("href") else link, out, skip)
        if c.tail:
            out.append((c, "tail", link))


def _runs(ps):
    out = []
    for e, k, link in ps:
        if not out or out[-1][0] is not link:
            out.append([link, [], ""])
        out[-1][1].append((e, k))
        out[-1][2] += getattr(e, k)
    return out


def _edges(rs):
    own = [i for i, r in enumerate(rs) if r[0] is None and _alnum(r[2])]
    if not own:
        return []
    out = []
    t = rs[own[-1]][2]
    t = t[max(i for i, ch in enumerate(t) if ch.isalnum()) + 1:]
    for k in range(len(rs) - 1, own[-1], -1):
        if rs[k][0] is not None and _alnum(rs[k][2]):
            out.append((rs[k], _bracketed(t + _plain(rs[own[-1] + 1:k]), rs[k][2], _plain(rs[k + 1:])), "end"))
    t = rs[own[0]][2]
    t = t[:next(i for i, ch in enumerate(t) if ch.isalnum())]
    for k in range(own[0]):
        if rs[k][0] is not None and _alnum(rs[k][2]):
            out.append((rs[k], _bracketed(_plain(rs[:k]), rs[k][2], _plain(rs[k + 1:own[0]]) + t), "start"))
    return out


def _plain(rs):
    return "".join(r[2] for r in rs if r[0] is None)


def _bracketed(before, words, after):
    words = words.strip()
    return any(c in _OPEN for c in before) and any(c in _CLOSE for c in after) or words[:1] in _OPEN and words[-1:] in _CLOSE


def _beside(h, skip):
    ps = [(h, "tail", None)] if h.tail else []
    for s in h.itersiblings():
        if isinstance(s.tag, str) and not skip(s):
            if s.tag not in _INLINE:
                break
            _pieces(s, s if s.tag == "a" and s.get("href") else None, ps, skip)
        if s.tail:
            ps.append((s, "tail", None))
    rs = _runs(ps)
    stop = next((i for i, r in enumerate(rs) if r[0] is None and _alnum(r[2])), len(rs))
    return [(r, _bracketed(_plain(rs[:k]), r[2], _plain(rs[k + 1:stop])), "side") for k, r in enumerate(rs[:stop]) if r[0] is not None and _alnum(r[2])], rs


def _names(a, h):
    out = []
    for x in [a] + list(a.iterancestors()):
        if x is h or x is h.getparent():
            break
        out += [x.get(k) or "" for k in ("class", "id", "rel", "title", "aria-label")]
    return " ".join(out)


def _cut(rs, r):
    k = next(i for i, x in enumerate(rs) if x is r)
    for e, w in r[1]:
        setattr(e, w, "")
    for part, chars, right in ((rs[:k], _OPEN + _SEP, True), (rs[k + 1:], _CLOSE + _SEP, False)):
        ps = [p for x in part if x[0] is None for p in x[1]]
        for e, w in reversed(ps) if right else ps:
            t = getattr(e, w) or ""
            n = t.rstrip(chars) if right else t.lstrip(chars)
            setattr(e, w, n)
            if n:
                break


def head_controls(root):
    from .html import DROP, _file_href, _hidden
    from .. import trace as _tr
    skip = lambda x: x.tag.lower() in DROP or _hidden(x)  # noqa: E731
    cand, titles, places = [], {}, {}
    for h in root.iter(*HEADS):
        found = []
        if h.find(".//a") is not None:
            ps = []
            _pieces(h, None, ps, skip)
            rs = _runs(ps)
            found += [(e, rs) for e in _edges(rs)]
        side, rs = _beside(h, skip)
        found += [(e, rs) for e in side]
        for (r, br, place), rs in found:
            cand.append((h, r, br, place, rs))
            titles.setdefault(_words(r[2]), set()).add(h)
            places.setdefault(_words(r[2]), set()).add((r[0].get("href") or "").strip())
    done, n = set(), 0
    for h, r, br, place, rs in cand:
        if (h, place) in done:
            continue
        w, href = _words(r[2]), (r[0].get("href") or "").strip()
        here = href.startswith("#")
        again = len(titles[w]) > 1 and (here or len(places[w]) > 1)
        edit = bool(_EDIT.search(href)) + bool(_EDIT.search(_names(r[0], h)))
        if br + again + here + edit < 2 or (place != "end" and not edit) or w.replace(" ", "").isdigit() or _file_href(r[0]):
            done.add((h, place))
            continue
        _tr.fire("headctl", (" ".join("".join(h.itertext()).split()) + " | " + r[2].strip())[:80])
        _cut(rs, r)
        n += 1
    return n


def cut_short(root):
    n = 1
    while len(root):
        root, n = root[-1], n + 1
    return n >= 250


class _Shallow:
    def __init__(self, parser):
        from lxml import etree
        self.tree, self.tags, self.open = etree.TreeBuilder(parser=parser), [], []

    def _shut(self):
        t = self.open.pop()
        t[2] = False
        self.tree.end(t[0])

    def start(self, tag, attrib):
        t = [tag, attrib.get("class"), True]
        if len(self.open) >= 60:
            for _ in range(next((k for k in range(1, 9) if self.open[-k][:2] == t[:2]), int(len(self.open) >= 200))):
                self._shut()
        self.tags.append(t)
        self.open.append(t)
        self.tree.start(tag, attrib)

    def end(self, tag):
        if self.tags.pop()[2]:
            self._shut()

    def data(self, text):
        self.tree.data(text)

    def comment(self, text):
        self.tree.comment(text)

    def close(self):
        while self.open:
            self._shut()
        return self.tree.close()


def read_shallow(text):
    import lxml.html as LH
    from lxml import etree
    return etree.fromstring(text, LH.HTMLParser(target=_Shallow(LH.html_parser)))


_LANDMARK = {"navigation": "nav", "banner": "header", "contentinfo": "footer", "complementary": "aside"}
_NOPRINT = re.compile(r"(^|\s)(no-?print|not?-?printable|d-print-none|hidden-print|print[-_]?(?:hidden|hide|none)|hide[-_](?:on[-_]|for[-_])?print|screen[-_]only)(\s|$)", re.I)
_PAPER = re.compile(r"(^|\s)(print-?only|only-?print|visible-print(?:-\w+)?|print-?(?:footer|header))(\s|$)", re.I)
_HASTEXT = ("h1", "h2", "h3", "h4", "h5", "h6", "table", "pre", "blockquote", "dl")


def _txt(x):
    return " ".join("".join(x.itertext()).split())


def _linktext(x):
    return sum(len(_txt(a)) for a in x.iter("a"))


def landmarks(body):
    for x in body.xpath(".//*[@role]"):
        if not isinstance(x.tag, str) or x.tag not in ("div", "section", "ul", "ol", "p", "span", "center", "form"):
            continue
        r = (x.get("role") or "").lower().split()[:1]
        if r == ["search"] and x.getparent() is not None and not any(True for _ in x.iter(*_HASTEXT)):
            x.drop_tree()
            continue
        new = _LANDMARK.get(r[0]) if r else None
        if new and x.tag != "form" and (new != "nav" or 2 * _linktext(x) >= len(_txt(x)) > 0):
            x.tag = new


def prune_noprint(root):
    from .html import _file_href
    for x in root.xpath(".//*[@class]"):
        if x is root or x.getparent() is None or not isinstance(x.tag, str) or x.tag in ("td", "th", "tr", "tbody"):
            continue
        c = x.get("class")
        if _PAPER.search(c) or "d-none" in c.split() and "d-print-" in c:
            if 3 * len(_txt(x)) < len(_txt(root)):
                x.drop_tree()
        elif _NOPRINT.search(c) and x.tag not in _HASTEXT and len(_txt(x)) <= 300 and not any(True for _ in x.iter(*_HASTEXT)) and not any(_file_href(a) for a in x.iter("a")):
            x.drop_tree()


def _skip(x):
    from .html import DROP, _content_aside, _content_footer, _hidden
    return not isinstance(x.tag, str) or x.tag in DROP or x.tag == "nav" or _hidden(x) or x.tag == "footer" and not _content_footer(x) or \
        x.tag == "aside" and x.getparent() is not None and not _content_aside(x, x.getparent())


def _inner(x, last):
    if x.tag == "img":
        return x
    if not last and (x.text or "").strip():
        return x
    for c in reversed(x) if last else x:
        if last and (c.tail or "").strip():
            return x
        if not _skip(c):
            r = _inner(c, last)
            if r is not None:
                return r
        if not last and (c.tail or "").strip():
            return x
    return x if last and (x.text or "").strip() else None


def _near(x, root, back):
    while x is not None and x is not root:
        par = x.getparent()
        if par is None:
            return None
        n = x
        while True:
            if not back and (n.tail or "").strip():
                return par
            n = n.getprevious() if back else n.getnext()
            if n is None:
                break
            if back and (n.tail or "").strip():
                return par
            r = None if _skip(n) else _inner(n, back)
            if r is not None:
                return r
        if back and (par.text or "").strip():
            return par
        x = par
    return None


def _title_of(x):
    return next((a for a in [x] + list(x.iterancestors()) if a.tag in HEADS), None) if x is not None else None


def orphan_title(root, x):
    h = _title_of(_near(x, root, True))
    if h is None or h.tag == "h1" or root not in h.iterancestors() or len(_txt(h)) > 120:
        return None
    n = _near(x, root, False)
    if n is not None:
        g = _title_of(n)
        if g is None or g.tag > h.tag:
            return None
    to = [(a.get("href") or "").strip() for a in x.iter("a")]
    if next(root.iter(*HEADS), None) is h and not (to and all(t.startswith("#") for t in to)):
        return None
    return h


def emptied_by_nav(root):
    for x in list(root.iter("nav")):
        h = orphan_title(root, x) if x.getparent() is not None else None
        if h is not None:
            h.drop_tree()


_SITE_LINK = re.compile(r"(?!(?:[a-z][a-z0-9+.-]*:|//|#))\S", re.I)
_LINKBOX = re.compile(r"(^|[\s_-])[a-z]*links($|[\s_-])", re.I)
_DIGITS = re.compile(r"\d+")


def _apart(a, b):
    if _DIGITS.sub("0", a) != _DIGITS.sub("0", b):
        return False
    d = [abs(int(p) - int(q)) for p, q in zip(_DIGITS.findall(a), _DIGITS.findall(b)) if p != q]
    return len(d) == 1 and d[0] >= 2


def _pager(links, x):
    if len(links) > 2:
        return False
    if all(set((a.get("rel") or "").lower().split()) & {"prev", "previous", "next"} for a in links):
        return True
    to = [(a.get("href") or "").strip() for a in links]
    if len(to) == 2 and not _apart(*to) or len(to) == 1 and not (to[0].startswith("?") and _DIGITS.search(to[0])):
        return False
    lab = 0
    for a in links:
        row = next((p for p in a.iterancestors() if p is x or p.tag in ("li", "tr", "p", "div")), x)
        t = _txt(row)
        k = t.find(_txt(a))
        lab += 0 < k <= 16 and _alnum(t[:k]) and len([b for b in row.iter("a") if b.get("href")]) == 1
    return lab == len(links)


_NAV_REL = {"prev", "previous", "next", "up", "start", "first", "last", "contents", "toc", "index", "top", "home"}


def rel_bars(root):
    from .. import trace as _tr
    for a in list(root.iter("a")):
        if not set((a.get("rel") or "").lower().split()) & _NAV_REL or root not in a.iterancestors():
            continue
        best = None
        for x in a.iterancestors():
            if x is root or x.tag in ("body", "html", "tr", "tbody", "thead", "table") + HEADS:
                break
            links = [e for e in x.iter("a") if e.get("href")]
            if not all(set((e.get("rel") or "").lower().split()) & _NAV_REL for e in links) or len(_txt(x)) - sum(len(_txt(e)) for e in links) > 16 * len(links) or \
                    any(True for _ in x.iter(*(HEADS + ("pre", "blockquote", "dl", "table")))):
                break
            if x.tag in ("div", "p", "ul", "ol", "center", "td", "nav"):
                best = x
        if best is not None:
            _tr.fire("relbar", _txt(best)[:80])
            best.drop_tree()


def prune_tail(root):
    from .html import _file_href
    from .. import trace as _tr
    total = len(_txt(root))
    for _ in range(3):
        x, best = _inner(root, True), None
        while x is not None and x is not root:
            t = _txt(x)
            if len(t) > 400 or any(True for _ in x.iter(*(HEADS + ("dl", "dt", "pre", "blockquote")))):
                break
            links = [a for a in x.iter("a") if a.get("href") and _alnum(_txt(a))]
            if x.tag in ("ul", "ol", "div", "p", "table", "section", "nav") and links and len(t) - sum(len(_txt(a)) for a in links) <= 16 * len(links) and \
                    all(_SITE_LINK.match((a.get("href") or "").strip()) and not _file_href(a) for a in links) and \
                    (_pager(links, x) or len(links) >= 2 and _LINKBOX.search((x.get("class") or "") + " " + (x.get("id") or ""))):
                best = x
            x = x.getparent()
        if best is None or total < 200 + len(_txt(best)) or _title_of(_near(best, root, True)) is not None:
            return
        _tr.fire("webtail", _txt(best)[:80])
        best.drop_tree()


def prune_smallform(root):
    for f in list(root.iter("form")):
        if f is root or f.getparent() is None or any(True for _ in f.iter("table", "pre", "blockquote", "dl", "ul", "ol", "img")):
            continue
        hs = sum(1 for _ in f.iter(*HEADS))
        ctl = [c for c in f.iter("input", "select", "textarea") if (c.get("type") or "").lower() not in ("hidden", "submit", "button", "image", "reset")]
        send = any(True for _ in f.iter("button")) or any((c.get("type") or "").lower() in ("submit", "image", "button") for c in f.iter("input"))
        words = " ".join(_words(getattr(e, k)) for e, k, _l in _all_pieces(f))
        if hs <= 1 and len(ctl) <= 3 and send and len(words) <= (60 if hs else 40):
            h = orphan_title(root, f) if not hs else None
            f.drop_tree()
            if h is not None:
                h.drop_tree()
    for b in root.iter("label"):
        if not b.tail and b.getnext() is not None:
            b.tail = " "


def _all_pieces(x):
    ps = []
    _pieces(x, None, ps, _skip)
    return ps


def prune_toplinks(root, body):
    lines, start, place = [], {"#top": True}, {}
    for a in root.iter("a"):
        t, w = (a.get("href") or "").strip().lower(), _txt(a)
        if not t.startswith("#") or not _alnum(w):
            continue
        x = a
        while x.getparent() is not root and x.getparent() is not None and x.getparent().tag not in ("td", "th", "li", "body", "nav") + HEADS and _txt(x.getparent()) == w:
            x = x.getparent()
        if x is a and (any((s or "").strip() for s in (a.tail, a.getparent().text if a.getprevious() is None else a.getprevious().tail)) or
                       any(n is not None and (not isinstance(n.tag, str) or n.tag in _INLINE) for n in (a.getprevious(), a.getnext()))):
            continue
        if x.tag in _INLINE or x.tag in ("p", "div", "center"):
            lines.append((a, x, t, w))
    if any(t not in start and t != "#" for _a, _x, t, _w in lines):
        for e in body.iterdescendants():
            for k in ("id", "name"):
                if isinstance(e.tag, str) and e.get(k):
                    place.setdefault(e.get(k), e)
    for a, x, t, w in lines:
        if t not in start and t != "#":
            y = place.get((a.get("href") or "").strip()[1:])
            start[t] = y is not None and _near(y, body, True) is None and y not in a.iterancestors()
        if start.get(t) or t == "#" and sum(1 for o in lines if o[2] == "#" and o[3] == w) >= 2:
            if x.getparent() is not None:
                x.drop_tree()


_MARK = re.compile(r"[\[(]?\s*(?:\d{1,3}|[a-z]{1,2}|[ivx]{1,5}|[*\u2020\u2021\u00a7\u203b#]{1,3})\s*[\])]?", re.I)


def _letters(t):
    return "".join(ch for ch in t if ch.isalnum()).lower()


def _mark_of(a):
    w = _txt(a)
    x = a
    while x.getparent() is not None and x.tag != "sup" and x.getparent().tag in _INLINE and _MARK.fullmatch(_txt(x.getparent()) or "-"):
        x = x.getparent()
    if not w or not _MARK.fullmatch(_txt(x)):
        return None
    return x if x.tag == "sup" or any(e.tag == "sup" for e in x.iter()) or _txt(x)[0] in "[(" or "noteref" in (a.get("role") or "") else None


def _word_of_its_own(x):
    if x.tag == "sup" or any(e.tag == "sup" for e in list(x.iter()) + list(x.iterancestors())[:2]):
        return False
    p = x.getprevious()
    t = ((p.tail or "") or "".join(p.itertext())) if p is not None else (x.getparent().text or "")
    return not t or t[-1].isspace() or t[-1] in "(\u00a0"


def note_marks(body):
    links = [a for a in body.iter("a") if (a.get("href") or "").startswith("#") and len(a.get("href")) > 1]
    if not links:
        return
    from urllib.parse import unquote
    place = {}
    for e in body.iter():
        if isinstance(e.tag, str):
            for k in ("id", "name"):
                if e.get(k):
                    place.setdefault(e.get(k), e)
    marks, dead = [], []
    for a in links:
        x = _mark_of(a)
        if x is not None:
            n = place.get(a.get("href")[1:])
            n = place.get(unquote(a.get("href")[1:])) if n is None else n
            (marks if n is not None else dead).append((a, x, n))
    if dead:
        first = {_txt(b)[:8].replace(" ", "") for b in body.iter("p", "li", "div", "td", "dd", "dt", "small") if _txt(b)}
        for a, x, _n in dead:
            w = _txt(x).replace(" ", "")
            if x.getparent() is not None and not any(f.startswith(w) for f in first) and not _word_of_its_own(x):
                x.drop_tree()
    for a, x, n in marks:
        if "noteref" in (x.get("role") or "") and not a.get("role"):
            a.set("role", x.get("role"))
        near = [x, a, x.getprevious(), x.getnext(), x.getparent()] + list(x.iter())
        here = {e.get(k) for e in near for k in ("id", "name") if e is not None and isinstance(e.tag, str) and e.get(k)}
        box = n
        while not _alnum(_txt(box)) and box.getparent() is not None and box.getparent() is not body or box.tag in _INLINE and box.getparent() is not None:
            box = box.getparent()
        for b in [b for b in box.iter("a") if (b.get("href") or "")[1:] in here and (b.get("href") or "").startswith("#")]:
            w, lab = _letters(_txt(b)), _letters(_txt(x))
            if b.getparent() is None or w and w == lab or len(_txt(b)) > 20 or len(_letters(_txt(box))) <= len(w) + len(lab):
                continue
            p = b.getparent()
            b.drop_tree()
            while p is not None and p is not box and p.tag in _INLINE and not _alnum(_txt(p)) and not any(True for _ in p.iter("img", "a")):
                q = p.getparent()
                p.drop_tree()
                p = q


_FONT_PT = {1: 7.5, 2: 10.0, 3: 12.0, 4: 13.5, 5: 18.0, 6: 24.0, 7: 36.0}
_COUNTED = re.compile(r"\s*(?:[\[(\u3010]?\s*(?:\d{1,3}|[A-Za-z]|[IVX]{1,5}|[\u4e00\u4e8c\u4e09\u56db\u4e94\u516d\u4e03\u516b\u4e5d\u5341]{1,3}|[\uac00-\ud558])\s*[.)\]\u3011\u3001:]|\d+(?:\.\d+)+\s|\u7b2c|\uc81c\s*\d|[\u2460-\u2473\u2160-\u217f])")


def font_size(e):
    m = re.fullmatch(r"\s*([+-]?)(\d)\s*", e.get("size") or "") if e.tag == "font" else None
    if m is None:
        return 0.0
    n = int(m.group(2))
    return _FONT_PT[min(7, max(1, 3 + n if m.group(1) == "+" else 3 - n if m.group(1) else n))]


_GROUND = re.compile(r"background(?:-color)?\s*:\s*([^;]+)", re.I)


def _ground(el):
    for x in (el, el.getparent()) if el.tag in ("td", "th") else (el,):
        m = _GROUND.search(x.get("style") or "")
        c = (x.get("bgcolor") or (m.group(1) if m else "")).strip().lower()
        if c and c not in ("transparent", "none", "inherit"):
            return "ground " + c
    return ""


def line_face(w, el):
    size, colour, bold, n = set(), set(), True, 0
    for e in el.iter():
        for s, x in ((e.text if isinstance(e.tag, str) else None, e), (e.tail if e is not el else None, e.getparent())):
            if not (s or "").strip():
                continue
            n += 1
            up = [x] + [a for a in x.iterancestors()]
            up = up[:up.index(el) + 1] if el in up else [el]
            size.add(next((font_size(a) for a in up if font_size(a)), 0.0))
            colour.add(next((a.get("color") for a in up if a.tag == "font" and a.get("color")), ""))
            bold = bold and any(a.tag in ("b", "strong") or w._own_style(a).get("bold") for a in up)
    if not n:
        return None
    return " ".join((el.get("class") or "").split()) or _ground(el), size.pop() if len(size) == 1 else 0.0, colour.pop() if len(colour) == 1 else "", bold


def section_lines(blocks):
    from .. import trace as _tr
    text = [b for b in blocks if b.get("t") == "p" and b.get("role") in (None, "paragraph") and not b.get("list")]
    if any((b.get("outline") or 0) >= 2 for b in blocks):
        return
    fam = {}
    for b in text:
        f = b.get("_face")
        if f and f[3] and not b.get("outline"):
            fam.setdefault(f[:3], []).append(b)
    for f, m in fam.items():
        ids = {id(b) for b in m}
        rest = [b for b in text if id(b) not in ids and not b.get("outline")]
        own = f[1] > 12.0 or f[0] and not any((b.get("_face") or ("",))[0] == f[0] for b in rest)
        if len(m) < 3 or not own or len({b["text"] for b in m}) < len(m):
            continue
        if any(b.get("links") or b.get("pre") or b.get("quoted") or len(b["text"]) > 80 for b in m) or sum(_COUNTED.match(b["text"]) is not None for b in m) * 2 > len(m) or \
                sum(b["text"].rstrip()[-1:] in ".\u3002:\uff1a;,!" for b in m) * 2 > len(m):
            continue
        at = [i for i, b in enumerate(blocks) if id(b) in ids]
        size = lambda b: 200 if b.get("t") != "p" else len(b.get("text") or "") + _wide(b.get("text") or "")  # noqa: E731
        under = sum(size(b) for b in blocks[at[0]:] if id(b) not in ids)
        if any(i + 1 >= len(blocks) or id(blocks[i + 1]) in ids or blocks[i + 1].get("role") in ("header", "footer") for i in at) or \
                under < max(60 * len(m), 2 * sum(size(b) for b in m)):
            continue
        for b in m:
            _tr.fire("headfam", b["text"][:60])
            b["outline"] = 2
        return


_LISTS = ("ul", "ol", "menu", "dir")
_UNSEEN = ("script", "style", "template", "noscript", "link", "meta")


def _put_text(el, k, text):
    if k:
        el[k - 1].tail = (el[k - 1].tail or "") + text
    else:
        el.text = (el.text or "") + text


_PARTS = ("main", "article", "h1", "header", "footer")


def _part(c, el):
    for a in c.iterancestors():
        if a is el:
            return bool(_txt(c))
        if a.tag == "li" and c.tag != "main":
            return False
    return False


def _items_in(c):
    out = []
    for li in c.iter("li"):
        a = li.getparent()
        while a is not c and a.tag not in _LISTS:
            a = a.getparent()
        if a is c:
            out.append(li)
    return out


def loose_lists(root):
    for x in list(root.iter("dt", "dd")):
        p = x.getparent()
        if p is not None and p.tag in ("dt", "dd"):
            for y in reversed([x] + list(x.itersiblings())):
                p.addnext(y)
    for el in list(root.iter(*_LISTS)):
        if el.getparent() is None:
            continue
        if any(_part(c, el) for c in el.iter(*_PARTS)):
            for li in el.findall("li"):
                li.tag = "div"
            el.tag = "div"
            continue
        if el.tag == "dir":
            el.tag = "ul"
        again = True
        while again:
            again = False
            for c in list(el):
                its = _items_in(c) if isinstance(c.tag, str) and c.tag != "li" and c.tag not in _LISTS else []
                if not its:
                    continue
                for li in its if c.tag == "a" and c.get("href") else ():
                    if li.find(".//a") is None:
                        w = li.makeelement("a", dict(c.attrib))
                        w.text, li.text = li.text, None
                        for x in list(li):
                            w.append(x)
                        li.append(w)
                c.drop_tag()
                again = True
        loose = (el.text or "").strip() or any(isinstance(c.tag, str) and c.tag not in ("li",) + _LISTS + _UNSEEN and (_txt(c) or c.tag == "img" or c.find(".//img") is not None)
                                               or (c.tail or "").strip() for c in el)
        if not loose:
            continue
        if el.find("li") is None:
            el.tag = "div"
            continue
        k = next(i for i, c in enumerate(el) if c.tag == "li")
        if (el.text or "").strip() or any(isinstance(c.tag, str) and c.tag not in _UNSEEN for c in el[:k]):
            box = el.makeelement("div")
            box.text, el.text = el.text, None
            for c in list(el)[:k]:
                box.append(c)
            el.addprevious(box)
        item, cur, n = None, el, 0
        for c in list(el):
            if c.tag == "li":
                if cur is not el:
                    t, c.tail = c.tail, None
                    cur.append(c)
                    c.tail = t
                item, n = c, n + 1
            elif isinstance(c.tag, str) and c.tag in HEADS and _txt(c):
                new = el.makeelement(el.tag, dict(el.attrib))
                if el.tag == "ol":
                    new.set("start", str(int(el.get("start") or 1) + n) if (el.get("start") or "1").lstrip("-").isdigit() else "1")
                tail, end = c.tail, cur.tail
                c.tail, cur.tail = None, None
                cur.addnext(c)
                c.addnext(new)
                new.tail, new.text = end, None
                cur, item = new, None
                if (tail or "").strip():
                    p = el.makeelement("p")
                    p.text = tail
                    c.addnext(p)
                continue
            elif c.tag in _LISTS or not isinstance(c.tag, str) or c.tag in _UNSEEN or item is None:
                if cur is not el:
                    cur.append(c)
            else:
                t, c.tail = c.tail, None
                item.append(c)
                item.tail = (item.tail or "") + (t or "")
            if item is not None and (item.tail or "").strip():
                d = el.makeelement("div")
                d.text, item.tail = item.tail, None
                item.append(d)
    for el in list(root.iter("dl")):
        d = None
        for c in list(el):
            if c.tag in ("dt", "dd"):
                d = c if c.tag == "dd" else None
            elif d is not None and d.get("data-atparser-dd") and isinstance(c.tag, str) and c.tag not in ("div", "p", "ul", "ol", "table", "blockquote", "pre") + HEADS + _UNSEEN:
                t, c.tail = c.tail, None
                d.append(c)
                _put_text(d, len(d), t or "")
                continue
            else:
                continue
            if c.tag == "dt" and (c.tail or "").strip():
                d = el.makeelement("dd", {"data-atparser-dd": "1"})
                d.text, c.tail = c.tail, None
                c.addnext(d)
            elif c.tag == "dd" and (c.tail or "").strip():
                _put_text(c, len(c), " " + c.tail)
                c.tail = None


_ROWS = ("thead", "tbody", "tfoot", "tr")


def loose_cells(root):
    def walk(p, t, front):
        row = None
        if _alnum(p.text or ""):
            _put_text(front, len(front), p.text)
            p.text = None
        for c in list(p):
            tail = c.tail if _alnum(c.tail or "") else None
            if tail:
                c.tail = None
            if not isinstance(c.tag, str) or c.tag in ("caption", "colgroup", "col", "table") + _UNSEEN:
                pass
            elif c.tag in ("td", "th"):
                if p.tag != "tr":
                    if row is None:
                        row = p.makeelement("tr")
                        c.addprevious(row)
                    row.append(c)
            else:
                row = None
                if c.tag in _ROWS or any(next(x.iterancestors("table"), None) is t for x in c.iter("tr", "td", "th")):
                    walk(c, t, front)
                elif _txt(c) or c.tag == "img" or c.find(".//img") is not None:
                    front.append(c)
            if tail:
                _put_text(front, len(front), tail)

    for t in list(root.iter("table")):
        front = t.makeelement("div")
        walk(t, t, front)
        if (len(front) or front.text) and t.getparent() is not None:
            t.addprevious(front)


def quotes(root):
    for q in list(root.iter("q")):
        if _txt(q) and next(q.iter(*_BLOCKS), None) is None:
            q.text = "\u201c" + (q.text or "")
            _put_text(q, len(q), "\u201d")
            q.tag = "span"


_WRAP = _INLINE - {"sup", "sub"} | {"tt", "s", "strike", "nobr", "ins"}
_BLOCKS = {"p", "div", "ul", "ol", "dl", "table", "blockquote", "pre", "figure", "section", "article", "center", "hr", "form", "address", "fieldset", "details"} | set(HEADS)


def _shell(x, tag=None):
    return x.makeelement(tag or x.tag, {k: v for k, v in x.attrib.items() if k != "id"})


def _wrapper(x):
    return x.tag in _WRAP and not (x.tag == "a" and x.get("href")) and next(x.iter(*_BLOCKS), None) is None


def lift_breaks(body):
    todo, typed = {}, {}
    for br in body.iter("br"):
        chain, p = [], br.getparent()
        while p is not None and p is not body and p not in todo and _wrapper(p):
            chain.append(p)
            p = p.getparent()
        for x in chain:
            if x not in typed:
                typed[x] = _typed(x)
        if any(typed[x] for x in chain):
            continue
        if p is not None and p.tag not in HEADS + ("a", "pre", "label", "button", "caption", "summary", "option", "sup", "sub"):
            todo.update((x, 1) for x in chain)
    for w in sorted(todo, key=lambda x: -sum(1 for _ in x.iterancestors())):
        end, w.tail = w.tail, None
        at = cur = w
        for c in list(w):
            if c.tag == "br":
                t, c.tail = c.tail, None
                at.addnext(c)
                cur = _shell(w)
                cur.text = t
                c.addnext(cur)
                at = cur
            elif cur is not w:
                cur.append(c)
        at.tail = end
        x = w
        while x is not None:
            n = None if x is at else x.getnext()
            if x.tag != "br" and not len(x) and not (x.text or "").strip():
                x.drop_tag()
            x = n


_BOLD = re.compile(r"font-weight\s*:\s*(?:bold|[6-9]00)", re.I)


def _set_off(els):
    n = 0
    for x in els:
        for e in x.iter():
            for t, o in ((e.text if isinstance(e.tag, str) else None, e), (e.tail if e is not x else None, e.getparent())):
                if not _alnum(t or ""):
                    continue
                up = [a for a in [o] + list(o.iterancestors()) if a is x or x in a.iterancestors()]
                if not any(a.tag in ("b", "strong") or font_size(a) >= 13.5 or _BOLD.search(a.get("style") or "") for a in up):
                    return False
                n += sum(ch.isalpha() for ch in t)
    return n >= 2


def title_lines(body):
    for x in list(body.iter("div", "td", "body", "center", "blockquote", "section", "article", "main", "dd", "li", "p")):
        rows, row, loose = [], [], _alnum(x.text or "")
        for c in x:
            end = not isinstance(c.tag, str) or c.tag == "br" or c.tag in _BLOCKS or any(True for _ in c.iter(*_BLOCKS))
            if not end:
                row.append(c)
                loose = loose or _alnum(c.tail or "")
            elif isinstance(c.tag, str):
                rows.append((row, loose, c))
                row, loose = [], _alnum(c.tail or "")
        rows.append((row, loose, None))
        whole = x.tag in ("p", "li")
        if whole and any(r[2] is not None and r[2].tag != "br" for r in rows):
            continue
        for k, (els, loose, end) in enumerate(rows[:-1]):
            below, text, _end = rows[k + 1]
            if loose or not els or end.tag == "br" and (not (text or any(_alnum(_txt(e)) for e in below)) or not text and _set_off(below)):
                continue
            t = " ".join(" ".join(_txt(e) for e in els).split())
            if len(t) > 80 or not _set_off(els) or sum(_own(e) for e in els) < 2 or t[-1] in ",;\u3001":
                continue
            if whole:
                for br in (rows[k - 1][2] if k else None, end):
                    if br is not None and br.tag == "br":
                        more = x.makeelement("br")
                        more.tail, br.tail = br.tail, None
                        br.addnext(more)
                continue
            box = x.makeelement("p")
            els[0].addprevious(box)
            for e in els:
                box.append(e)
            if end.tag == "br":
                keep_tail(end)
                x.remove(end)


def divide_paragraphs(body):
    for x in list(body.iter("p", "li")):
        kids = list(x)
        gaps = {i for i, c in enumerate(kids[:-1]) if c.tag == "br" and kids[i + 1].tag == "br" and not (c.tail or "").strip()}
        if not gaps or any(e.tag in _BLOCKS for c in kids for e in c.iter()):
            continue
        parts, i = [[x.text, []]], 0
        while i < len(kids):
            if i in gaps:
                while i in gaps:
                    i += 1
                parts.append([kids[i].tail, []])
            else:
                parts[-1][1].append(kids[i])
            i += 1
        x.text = None
        for c in kids:
            x.remove(c)
        parts = [q for q in parts if (q[0] or "").strip() or any(c.tag != "br" or (c.tail or "").strip() for c in q[1])]
        at = x
        for k, (text, els) in enumerate(parts):
            if x.tag == "li":
                at = x.makeelement("p")
                x.append(at)
            elif k:
                end, at.tail = at.tail, None
                new = _shell(x)
                at.addnext(new)
                new.tail, at = end, new
            at.text = text
            at.extend(els)


_SIDE = re.compile(r"(?:^|[;\s])(?:max-)?(?:width|height)\s*:([^;!]+)", re.I)
_LEN = re.compile(r"\s*(\d+(?:\.\d+)?|\.\d+)\s*(px|em|rem|ex|pt)?\s*", re.I)
_UNIT = {"": 1.0, "px": 1.0, "em": 16.0, "rem": 16.0, "ex": 8.0, "pt": 1.34}
_IMGFILE = re.compile(r"\.(?:png|jpe?g|gif|webp|bmp|svg|tiff?)(?:[?#].*)?$", re.I)


def _px(im):
    said = [im.get("width") or "", im.get("height") or ""] + _SIDE.findall(im.get("style") or "")
    v = [float(m.group(1)) * _UNIT[(m.group(2) or "").lower()] for m in map(_LEN.fullmatch, said) if m]
    return min(v) if v else None


def _icon(im):
    px, alt = _px(im), (im.get("alt") or "").strip()
    return px is not None and px <= 24 or 0 < len(alt) <= 3 and not _alnum(alt)


def late_pictures(root):
    ims = list(root.iter("img"))
    n = {}
    for im in ims:
        n[im.get("src")] = n.get(im.get("src"), 0) + 1
    for im in ims:
        twin = im.getnext()
        twin = twin.findall(".//img") if twin is not None and twin.tag == "noscript" and not (im.tail or "").strip() else []
        if len(twin) == 1 and twin[0].get("src") and not _alnum(_txt(im.getnext())):
            im.set("src", twin[0].get("src"))
            continue
        src = (im.get("src") or "").strip()
        if src and not (src.startswith("data:") and len(src) < 2000) and n[im.get("src")] < 3:
            continue
        for k, v in im.attrib.items():
            v = (v or "").strip()
            if k.startswith("data-") and v and " " not in v and not v.startswith("data:") and _IMGFILE.search(v):
                im.set("src", v)
                break


def inline_icons(root):
    for im in list(root.iter("img")):
        p = im.getparent()
        while p is not None and p.tag in _INLINE:
            p = p.getparent()
        if p is not None and p.tag in ("p", "li", "td", "th", "dd", "dt", "div") + HEADS and _icon(im) and _alnum(_txt(p)):
            alt = (im.get("alt") or "").strip()
            alt = "" if len(alt) > 40 or _IMGFILE.search(alt) else alt
            im.tail = (" %s " % alt if _alnum(alt) else alt) + (im.tail or "")
            im.drop_tree()


def open_boxes(li):
    for x in list(li):
        if isinstance(x.tag, str) and x.tag in ("dl", "section", "article", "address", "center", "details", "fieldset") and x.find(".//ul") is None and x.find(".//ol") is None \
                and x.find(".//table") is None:
            for c in x.iter("dt", "dd", "summary", "legend", "section", "article", "address", "center"):
                c.tag = "div"
            if any(isinstance(c.tag, str) and c.tag in ("div", "p") for c in x) and not (x.text or "").strip() and not any((c.tail or "").strip() for c in x):
                x.drop_tag()
            else:
                x.tag = "div"


def item_pictures(li):
    out = []
    for e in li.iter("figure", "img"):
        up = []
        for a in e.iterancestors():
            if a is li:
                break
            up.append(a)
        if any(a.tag in ("ul", "ol", "table", "figure") for a in up) or any(a.tag == "a" and not _IMGFILE.search(a.get("href") or "") for a in up):
            continue
        ims = [e] if e.tag == "img" else list(e.iter("img"))
        if ims and not all(_icon(im) for im in ims) and all(im.get("src") for im in ims):
            out.append(e)
    return out


ADDRESS = "data-atparser-address"


def _opens(x):
    h = e = next(x.iter(*HEADS), None)
    while e is not None and e is not x:
        p = e.getparent()
        if (p.text or "").strip() or any((q.tail or "").strip() or isinstance(q.tag, str) and _txt(q) for q in e.itersiblings(preceding=True)):
            return None
        e = p
    return h


def section_addresses(body):
    out = []
    for x in body.iter("section", "div", "article"):
        i = x.get("id")
        h = _opens(x) if i else None
        if h is None:
            continue
        k, w = re.sub(r"\d+$", "", _key(i)), re.sub(r"\d+$", "", _key(_txt(h)))
        if k and w and (w == k or w.endswith(k) and w[:-len(k)].isdigit()) or any(a.get("href") == "#" + i for a in h.iter("a")):
            out.append(x)
    if len(out) < 3:
        return 0
    for x in out:
        x.set(ADDRESS, "1")
    return len(out)


_RIGHTS = re.compile(r"\u00a9|\u24d2|\(c\)|all\s+rights\s+reserved|(?:19|20)\d\d|\ubaa8\ub4e0\s*\uad8c\ub9ac|\uc800\uc791\uad8c", re.I)


def rights_line(x, t):
    return _RIGHTS.search(t) is not None or t.lower().startswith("copyright") and len(t) <= 60 and not any(a.tag == "a" for a in [x] + list(x.iterancestors()))


def _own(x):
    return sum(ch.isalpha() for ch in _txt(x)) - sum(ch.isalpha() for a in x.iter("a") for ch in _txt(a))


def of_one_kind(s, root):
    c = " ".join((root.get("class") or "").split())
    return bool(c) and s.tag == root.tag and " ".join((s.get("class") or "").split()) == c


def _plain_text(x):
    return _own(x) >= max(2, 0.5 * sum(ch.isalpha() for ch in _txt(x))) and next(x.iter("button", "input", "select", "textarea", "iframe"), None) is None


def _sentences(x):
    t = _txt(x)
    return (len(t.split()) >= 10 or _wide(t) >= 25) and _plain_text(x)


def table_region(root, body, cas, chrome, rights):
    from .html import _layout_table, _own_cells
    cell = next((a for a in [root] + list(root.iterancestors()) if a.tag in ("td", "th") or a is body), None)
    while cell is not None and cell is not body:
        t = next((a for a in cell.iterancestors() if a.tag == "table" or a is body), body)
        if t is body:
            return root
        cells, col = _own_cells(t), lambda c: sum(1 for _ in c.itersiblings("td", "th", preceding=True))  # noqa: E731
        if any(c is not cell and (col(c) == col(cell) or _own(c) >= 0.3 * _own(cell)) and _sentences(c) and not chrome(c) and not rights(_txt(c)) for c in cells):
            from .. import trace as _tr
            _tr.fire("celljoin", _txt(cell)[:80])
            wrap = t.makeelement("div")
            t.addprevious(wrap)
            if not _layout_table(t, cas):
                wrap.append(t)
                wrap.tail, t.tail = t.tail, None
                return wrap
            for c in cells:
                if c is cell or not chrome(c) and not rights(_txt(c)) and 2 * _linktext(c) <= len(_txt(c)):
                    c.tag, c.tail = "div", None
                    wrap.append(c)
            t.drop_tree()
            return wrap
        cell = next((a for a in t.iterancestors() if a.tag in ("td", "th") or a is body), None)
    return root


def stacked_cells(t, cas):
    from .html import _own_cells, _ruled
    full = [c for c in _own_cells(t) if _txt(c) or next(c.iter("img", "svg", "picture", "video", "iframe", "input", "select", "textarea"), None) is not None]
    if not full or len(full) > 1 and any(c.tag == "th" for c in full) or t.find("caption") is not None or len({c.getparent() for c in full}) < len(full) or len(full) > 1 and _ruled(t, cas):
        return None
    return full


def _has_section(s, chrome):
    for e in s.iter():
        if e is s or not isinstance(e.tag, str):
            continue
        if any(chrome(a) for a in [e] + [b for b in e.iterancestors() if b is not s and s in b.iterancestors()]):
            continue
        if e.tag in HEADS:
            return _own(e) >= 2 and _sentences(s)
        if (e.text or "").strip():
            return False
    return False


_CAMEL = re.compile(r"(?<!\S)(?:[a-z]{3,}|[A-Z][a-z]{2,})(?:[A-Z][a-z]{2,})+\d*(?!\S)")


def name_words(hint):
    return _CAMEL.sub(lambda m: re.sub(r"(?<=[a-z])(?=[A-Z])", "-", m.group(0)), hint)


def _titled(t):
    rows = (tr for tr in t.iter("tr") if next(tr.iterancestors("table"), None) is t and _txt(tr))
    first, below = next(rows, None), next(rows, None)
    one = [c for c in first if c.tag in ("td", "th") and _txt(c)] if below is not None else []
    if len(one) != 1 or not 2 <= len(_txt(one[0])) <= 80 or 2 * _linktext(one[0]) > len(_txt(one[0])):
        return None
    c = one[0]
    return c if c.tag == "th" or c.get("bgcolor") or first.get("bgcolor") or next(c.iter("b", "strong", "big"), None) is not None or c.find(".//font[@size]") is not None else None


def text_beside(root, body, chrome, rights):
    before, after, like, node, size = [], [], [], root, sum(ch.isalpha() for ch in _txt(root))

    def kind(s, box):
        if chrome(s) or rights(_txt(s)):
            return ""
        if s.tag == "table":
            return "like" if box is not None and s.attrib and dict(s.attrib) == box and _titled(s) is not None else ""
        if s.tag in HEADS:
            return "title" if _own(s) >= 2 else ""
        if s.tag in ("p", "blockquote") and _plain_text(s):
            return "text" if _sentences(s) else "line"
        return "text" if s.tag in ("div", "section", "article") and s.tag == root.tag and s.attrib and set(s.attrib) == set(root.attrib) and _has_section(s, chrome) else ""
    while node is not body and node.getparent() is not None:
        par = node.getparent()
        if par.tag not in ("table", "thead", "tbody", "tfoot", "tr"):
            row = [s for s in par if s is node or isinstance(s.tag, str) and _txt(s)]
            own = _titled(node) if node.tag == "table" and len(row) > 1 else None
            what = ["region" if s is node else kind(s, dict(node.attrib) if own is not None else None) for s in row]
            at = what.index("region")
            take = [k in ("text", "like") for k in what]
            if "like" in what:
                like += [s for s, k in zip(row, what) if k == "like"]
                if own is not root and own not in root.iterancestors():
                    before.insert(0, own)
                if len(like) > 1 and next((h for s in like + [root] for h in s.iter(*HEADS)), None) is None:
                    for c in [own] + [_titled(s) for s in like]:
                        h = c.makeelement("h2")
                        h.text, c.text = c.text, None
                        for x in list(c):
                            h.append(x)
                        c.append(h)
            for i in range(1, len(row)):
                take[i] = take[i] or what[i] == "line" and take[i - 1]
            for i in range(len(row) - 2, -1, -1):
                take[i] = take[i] or what[i] in ("line", "title") and take[i + 1] or what[i] == "title" and any(take[i + 1:at])
            before, after = [s for s, k in zip(row[:at], take) if k] + before, after + [s for s, k in zip(row[at + 1:], take[at + 1:]) if k]
        node = par
    add = before + after
    if not add or sum(ch.isalpha() for x in add if x not in like for ch in _txt(x)) > size:
        return root
    from .. import trace as _tr
    _tr.fire("rootwide", _txt(add[0])[:80])
    wrap = root.makeelement("div")
    root.addprevious(wrap)
    for x in before + [root] + after:
        x.tail = None
        wrap.append(x)
    return wrap


_FUNCTION = re.compile(r"(^|[\s_-])(nav|navi|menu|gnb|lnb|snb|breadcrumb|share|sns|login|cookie|popup|modal|skip|search|advert|survey|feedback)($|[\s_-]|\d)", re.I)


def in_line(x, hint):
    if x.tag not in ("span", "a") or _FUNCTION.search(hint) or any(True for _ in x.iter("button", "input", "select", "img", "svg", "ul", "ol", "table")):
        return False
    t, links = _txt(x), list(x.iter("a"))
    if not _alnum(t) or len(links) > 1:
        return False
    p = x.getprevious()
    before, after = _alnum((p.tail if p is not None else x.getparent().text) or ""), _alnum(x.tail or "")
    if links:
        return before and after
    return after or before and any(ch.isalpha() for ch in t)


def keep_tail(x):
    t, x.tail = x.tail or "", None
    p = x.getprevious()
    if p is not None:
        p.tail = (p.tail or "") + t
    else:
        p = x.getparent()
        p.text = (p.text or "") + t
    return len(t.strip())


_PIECE = ("span", "a", "strong", "b", "em", "i", "time", "label", "small", "abbr", "data", "cite")
_NAMED = re.compile(r"(?!Mso|Apple-|SpellE|GramE)[A-Za-z][A-Za-z_-]{2,}")
_SETAPART = re.compile(r"(?:^|;)\s*(?:display|float|width|min-width|margin|padding|position)[\w-]*\s*:", re.I)
_JOSA = re.compile("(?:\uc740|\ub294|\uc774|\uac00|\uc744|\ub97c|\uc758|\uc5d0|\uc640|\uacfc|\ub3c4|\ub85c|\uc73c\ub85c|\uc5d0\uc11c|\uc5d0\uac8c|\ucc98\ub7fc|\ubcf4\ub2e4|\uae4c\uc9c0|\ubd80\ud130|\ub9cc|\ub780|\uc774\ub780|"
                   "\ub77c\ub294|\uc774\ub77c\ub294|\uc785\ub2c8\ub2e4|\uc774\uba70|\uba70|\ud558\uace0|\uc774\ub098|\ub9c8\ub2e4|\ubc16\uc5d0)(?=[\\s,.)]|$)")


def label_gaps(body):
    skip = set()
    for x in body.iter():
        if isinstance(x.tag, str) and (x.tag in ("pre", "code", "kbd", "samp", "tt", "var", "math", "svg", "ruby", "sup", "sub") or re.search("katex|mathjax|MathJax|hljs", x.get("class") or "")):
            skip.update(x.iter())
    edge = lambda t: t[:1].isalnum()  # noqa: E731
    unit = lambda t, u: t[-1].isdigit() and "\u3040" <= u[0] <= "\ud7a3" and t.strip()[0] != "0"  # noqa: E731
    rows, prose = {}, {}

    def running(box):
        if box not in prose:
            prose[box] = _alnum((box.text or "") + "".join(c.tail or "" for c in box))
        return prose[box]

    for e in body.iter(*_PIECE):
        t, box = "".join(e.itertext()), e.getparent()
        if not t or not edge(t[-1]) or e in skip or box is None:
            continue
        n = e.getnext() if not e.tail else None
        if n is not None:
            u = "".join(n.itertext()) if n.tag in _PIECE else ""
            if not edge(u) or n in skip or len(t.strip()) < 2 and (u[0].islower() or len(u.strip()) < 2):
                continue
            style = [x.get("style") or "" for x in (e, n)]
            if any((s or x.get("lang")) and not _SETAPART.search(s) for s, x in zip(style, (e, n))):
                continue
            if unit(t, u) and len(u.strip()) <= 3 or running(box) and not u[0].isupper() and not any(_SETAPART.search(s) for s in style):
                continue
            named = [any(_NAMED.fullmatch(c) for c in (x.get("class") or "").split()) for x in (e, n)]
            if any(named) or any(style) or {e.tag, n.tag} & {"time", "label"} or e.tag == n.tag == "a" and e.get("href") != n.get("href"):
                e.tail = " "
                continue
            u += n.tail or ""
        else:
            u = e.tail or ""
            if not edge(u) or e.tag not in ("span", "strong", "b", "em") or e.get("style") or e.get("lang") or len(t.strip()) < 2:
                continue
        if e.getprevious() is not None or (box.text or "").strip() or box.tag in _PIECE:
            continue
        whole = _txt(box)
        if len(whole) > 80 or unit(t, u) or _JOSA.match(u) or t[-1].isascii() and t[-1].isalpha() and u[0].islower() and u[0].isascii() and n is None:
            whole = None
        number = bool(whole) and e.tag == "span" and t[-1].isdigit() != u[0].isdigit() and len(whole) <= 60
        rows.setdefault((box.getparent(), box.tag), []).append((e, whole, number))
    for r in rows.values():
        label = len(r) > 1 and all(w for _e, w, _n in r)
        for e, _w, number in r:
            if label or number:
                e.tail = " " + (e.tail or "")


_TABWORD = re.compile(r"(?:^|[\s_-])tab(?!l(?:e|et)|ul)", re.I)
_OPENS = ("aria-controls", "data-bs-target", "data-target", "data-tab", "href")


def _size(x):
    return len(_letters("".join(x.itertext())))


def _tab_rows(body):
    aria = body.xpath(".//*[@role='tablist']")
    loose = [a for a in body.iter("a") if a.get("data-tab") or (a.get("href") or "")[:1] == "#" and len(a.get("href")) > 1]
    radio = [x for x in body.iter("label") if x.get("for")] if next((x for x in body.iter("input") if (x.get("type") or "").lower() == "radio"), None) is not None else []
    if not aria and not loose and not radio:
        return []
    order, ids, by = {}, {}, {}
    for i, x in enumerate(body.iter()):
        if isinstance(x.tag, str):
            order[x] = i
            if x.get("id"):
                ids.setdefault(x.get("id"), x)
            if x.get("aria-labelledby") and x.get("role") == "tabpanel":
                by.setdefault(x.get("aria-labelledby"), x)

    def opens(tab):
        for y in [tab] + list(tab.iter("a", "button")):
            for k in _OPENS:
                box = ids.get((y.get(k) or "").strip().lstrip("#"))
                if box is not None and box is not y:
                    return box
        return by.get(tab.get("id") or "")

    out, seen = [], set()
    panels = body.xpath(".//*[@role='tabpanel']") if aria else []
    at = [order[b] for b in panels]
    for row, end in zip(aria, [order[r] for r in aria[1:]] + [float("inf")]):
        tabs = [t for t in row.xpath(".//*[@role='tab']") if next((a for a in t.iterancestors() if a is row or a.get("role") == "tab"), row) is row]
        got = [(t, opens(t)) for t in tabs]
        if all(b is None for _t, b in got):
            boxes = panels[bisect_right(at, order[row]):bisect_left(at, end)][:len(tabs) + 1]
            near = [a for a, _ in zip(row.iterancestors(), range(3))]
            if len(boxes) == len(tabs) and all(any(a in near for a in b.iterancestors()) for b in boxes):
                got = list(zip(tabs, boxes))
        out.append((row, got))
        seen.update(row.iter())
    rows = {}
    for t in loose:
        up = t.getparent()
        while up is not None and up is not body and len(up) == 1 and not (up.text or "").strip():
            up = up.getparent()
        if t not in seen and up is not None and up is not body:
            rows.setdefault(up, []).append(t)
    for row, tabs in rows.items():
        if 2 <= len(tabs) <= 12 and _size(row) == sum(_size(t) for t in tabs):
            got = [(t, opens(t)) for t in tabs]
            said = " ".join((x.get("class") or "") + " " + (x.get("id") or "") for x in [row, row.getparent(), tabs[0]] + [b for _t, b in got if b is not None])
            if _TABWORD.search(name_words(said)):
                out.append((row, got))
    rows = {}
    for t in radio:
        rows.setdefault(t.getparent(), []).append(t)
    for row, tabs in rows.items():
        n = row.getnext()
        keys = [ids.get(t.get("for")) for t in tabs]
        if 2 <= len(tabs) == len(row) and n is not None and len(n) == len(tabs) and all(isinstance(c.tag, str) for c in n) and not (n.text or "").strip() and \
                all(k is not None and k.tag == "input" and k.getparent() is row.getparent() for k in keys):
            out.append((row, list(zip(tabs, n))))
    return [(row, got) for row, got in out if all(b is None or order[b] > order[row] for _t, b in got)]


def tab_labels(body, menuish, hid):
    from .. import trace as _tr
    for row, got in _tab_rows(body):
        got = [(t, b) for t, b in got if b is not None and body in t.iterancestors() and body in b.iterancestors()]
        boxes = [b for _t, b in got]
        if not got or len(set(boxes)) < len(boxes) or any(not 0 < _size(t) <= 60 for t, _b in got):
            continue
        around = {a for b in boxes for a in [b] + list(b.iterancestors())}
        if any(a.tag in ("nav", "footer", "aside", "form") or a.tag not in ("body", "html") and a not in boxes and menuish.search(name_words((a.get("class") or "") + " " + (a.get("id") or ""))) for a in around):
            continue
        if any(a in boxes for b in boxes for a in b.iterancestors()):
            continue
        text = sum(_size(b) for b in boxes)
        if text < 8 or 2 * sum(_size(a) for b in boxes for a in b.iter("a")) > text:
            continue
        for t, b in got:
            label = _txt(t)
            first = next((s for s in b.itertext() if _alnum(s)), "")
            for k in ("hidden", "aria-hidden"):
                b.attrib.pop(k, None)
            b.set("style", re.sub(r"(?:display|visibility)\s*:[^;]*;?", "", b.get("style") or "", flags=re.I).strip() + ";display:block" if b.tag != "table" else "")
            if b.get("class"):
                b.set("class", " ".join(c for c in b.get("class").split() if not hid.search(c)))
            if _words(first) != _words(label) and _size(b):
                p = b.makeelement("p")
                p.text = label
                if b.tag in ("div", "section", "article", "li", "dd", "td"):
                    p.tail, b.text = b.text, None
                    b.insert(0, p)
                else:
                    b.addprevious(p)
            _tr.fire("tablabel", label)
            keep_tail(t)
            t.getparent().remove(t)
        if not _alnum(_txt(row)):
            keep_tail(row)
            row.getparent().remove(row)


def spoken_words(body, hidden):
    def say(x, t):
        x.tail = " %s %s" % (t, x.tail or "")
        x.drop_tree()
    for x in body.xpath(".//*[@role='img' and @aria-label]"):
        t = " ".join(x.get("aria-label").split())
        if x.tag in ("div", "span", "i", "p", "b", "em") and 2 <= len(t) <= 60 and _alnum(t) and not _txt(x) and next(x.iter("img", "svg", "canvas"), None) is None:
            say(x, t)
    for c in list(body.iter("td", "th")):
        if next(c.iterdescendants("table", "input", "select", "textarea", "video", "iframe", "a", "button"), None) is not None or len(c) == 0 or len(c) > 6 or (c.text or "").strip():
            continue
        els = [x for x in c.iterdescendants() if isinstance(x.tag, str)]
        off = [x for x in els if hidden(x)]
        under = {y for x in off for y in x.iter()}
        if any((x.text or "").strip() and x not in under and x.tag not in ("svg", "title", "desc") or (x.tail or "").strip() and x.getparent() not in under for x in els):
            continue
        told = [x for x in off if x.get("style") is None and x.get("hidden") is None and 2 <= len(_txt(x)) <= 40]
        if len(told) == 1 and next(c.iter("img"), None) is None:
            for x in told[0].iter():
                x.attrib.pop("class", None)
            continue
        for x in els:
            if x in under:
                continue
            t = " ".join((x.get("aria-label") or x.get("title") or (x.get("alt") if x.tag == "img" else "") or (x.findtext("title") if x.tag == "svg" else "") or "").split())
            if len(t) <= 40 and sum(ch.isalnum() for ch in t) > 1 and not _IMGFILE.search(t) and (x.tag in ("i", "span", "svg", "em", "b") or x.tag == "img" and _icon(x)) and next(c.iter("img"), x) is x:
                say(x, t)
                break


def letter_runs(blocks):
    runs, last = [], {}
    left = [round(b["_gc"]["vl"][0], 1) if b.get("_gc") else None for b in blocks]
    for i, b in enumerate(blocks):
        last = {k: v for k, v in last.items() if left[i] is not None and k <= left[i]}
        if left[i] is not None and b["_gc"].get("letter"):
            if left[i] not in last:
                last[left[i]] = []
                runs.append(last[left[i]])
            last[left[i]].append(i)
    names = set()
    for run in runs:
        n = [blocks[i]["_gc"]["letter"] for i in run]
        next_to = [y == x + 1 for x, y in zip(n, n[1:])]
        name = not any(next_to) and (len(set(n)) > 1 or len(n) > 1 < n[0] or run[0] - 1 in names)
        for i, k, before, behind in zip(run, n, [False] + next_to, next_to + [False]):
            first = k == 1 and any(0 <= j < len(blocks) and left[j] is not None and (left[j] < left[i] if j < i else left[j] > left[i]) for j in (i - 1, i + 1))
            if name or not (before or behind or first or blocks[i]["_gc"]["sure"]):
                names.add(i)
    for i in names:
        blocks[i].pop("_gc")


def declared_titles(root):
    for x in list(root.xpath(".//*[@role]")):
        if (x.get("role") or "").strip().lower() == "heading" and x.tag in ("div", "p", "span", "strong", "b") and 2 <= len(_txt(x)) <= 200 and next(x.iterdescendants(*_BLOCKS), None) is None \
                and next((a for a in x.iterancestors() if a.tag in HEADS + ("a", "button", "label", "p", "pre")), None) is None and (x.tag in ("div", "p") or _own_lines(x)):
            n = x.get("aria-level") or "2"
            x.tag = "h%d" % min(6, max(1, int(n))) if n.strip().isdigit() else "h2"


_OPEN_END = re.compile(r"[:;,\uff1a\uff1b\uff0c\u3001]\s*$")
_SIGNATURE = re.compile(r"\w\([^)]*\)|[^\W\d]\w*_\w|::|\s=\s|\w=\S|^\S{30}")


def long_term(dt, t):
    if _OPEN_END.search(t) or _SIGNATURE.search(t):
        return True
    par = dt.getparent()
    if par.get("data-atparser-terms") is None:
        size = [len(_txt(x)) > 40 for x in par if x.tag == "dt"]
        par.set("data-atparser-terms", "short" if 2 * sum(size) < len(size) else "long")
    return par.get("data-atparser-terms") == "short"


def size_in_cells(blocks):
    for c in [c for b in blocks if b.get("t") == "table" for r in b.get("rows") or [] for c in r]:
        for k in c.get("kids") or []:
            if k.get("t") == "p" and k.get("role", "paragraph") == "paragraph" and not k.get("outline") and not (k.get("style") or {}).get("size"):
                k["style"] = dict(k.get("style") or {}, size=12.0)
        size_in_cells(c.get("kids") or [])


SIGNWORD = re.compile(r"\s*(?:[-\u2013\u2014]{2}|[-\u2013\u2014](?=[a-z0-9])(?!.*[\u3040-\u9fff\uac00-\ud7a3])|\+(?=\d)|\*(?=[.*\w]))")
NUMBER_SIGN = re.compile(r"\s{0,3}#{1,6}(?:\s(?=.{120}|.*\s#{1,6}(?:\s|$))|\s*$)", re.S)


def sign_words(blocks):
    t = [b.get("text") or "" if b.get("t") == "p" and not b.get("list") else "" for b in blocks]
    dash = [x.lstrip()[:1] in ("-", "\u2013", "\u2014", "\u2015") for x in t]
    for i, b in enumerate(blocks):
        x = t[i].strip()
        alone = not (i and dash[i - 1] or i + 1 < len(t) and dash[i + 1])
        if x and (b.pop("_term", None) and dash[i] and x[1:2].strip() or SIGNWORD.match(x) and (not dash[i] or alone or x[1:2] in ("-", "\u2013", "\u2014")) or
                  alone and re.match(r"[\u2014\u2015]\s", x)):
            b["mail_nolist"] = True


class Trail:
    def __init__(self, body):
        from lxml import etree
        out, self.links, n, inside = [], [], 0, None
        for ev, e in etree.iterwalk(body, events=("start", "end")):
            t = e.text if ev == "start" and isinstance(e.tag, str) and e.tag not in ("script", "style") else e.tail if ev == "end" and e is not body else None
            if ev == "end" and e is inside:
                self.links[-1][1], inside = n, None
            if ev == "start" and inside is None and e.tag == "a" and e.get("href"):
                im = next(e.iter("img"), None)
                self.links.append([n, n, (e.get("href") or "").strip(), im.get("src") if im is not None else None])
                inside = e
            if t:
                out.append(_key(t))
                n += len(out[-1])
        self.page, self.at = "".join(out), [x[0] for x in self.links]

    def bar(self, p, n):
        from .html import FILE_LINK
        near = [x for x in self.links[bisect_left(self.at, p):bisect_right(self.at, p + n)] if x[1] <= p + n]
        row = [x for x in near if x[1] > x[0]] or [x for x in near if x[3]]
        if not row or n - sum(x[1] - x[0] for x in row) > 16 * len(near) or len(near) < 2 and row[0][0] - p < 3 or \
                not all(x[2][:1] == "#" or _SITE_LINK.match(x[2]) and not FILE_LINK.search(re.split("[?#]", x[2])[0]) for x in row) or all(x[2][:1] == "#" for x in row):
            return None
        return [x[2] for x in row]

    def plain(self, p, q):
        return q - p - sum(min(x[1], q) - max(x[0], p) for x in self.links if x[1] > p and x[0] < q)

    def twin(self, k):
        i, j = self.page.find(k), self.page.rfind(k)
        to = self.bar(i, len(k)) if 3 <= len(k) <= 600 and 0 <= i < j else None
        return to if to and to == self.bar(j, len(k)) and self.plain(0, i) <= 300 and self.plain(i + len(k), j) >= 100 else None


def twin_tables(body, trail):
    from .. import trace as _tr
    if len(trail.links) < 4:
        return
    tabs = [t for t in body.iter("table") if next(t.iterancestors("table"), None) is None and next(t.iter("a"), None) is not None]
    for t in tabs[:8] + tabs[8:][-8:]:
        if len(trail.twin(_key("".join(t.xpath(".//text()[not(parent::script or parent::style)]")))) or ()) >= 2:
            _tr.fire("twinbar", _txt(t)[:80])
            t.drop_tree()


def twin_bars(blocks, trail):
    from .. import trace as _tr
    if len(trail.links) < 4:
        return
    gone, to = set(), set()
    for way in (range(len(blocks))[:40], range(len(blocks))[:-41:-1]):
        run = []
        for i in way:
            b = blocks[i]
            k = _key(b.get("text") or "") if b.get("t") == "p" else ""
            t = trail.twin(k) if k and not b.get("outline") and not b.get("pre") else None
            if t:
                run.append((i, t))
                continue
            if sum(len(x) for _i, x in run) >= 2:
                gone.update(i for i, _x in run)
                to.update(h for _i, x in run for h in x)
            run = []
            if b.get("t") not in ("p", "figure") or b.get("pre") or len(k) >= 60 and not b.get("outline"):
                break
        if sum(len(x) for _i, x in run) >= 2:
            gone.update(i for i, _x in run)
            to.update(h for _i, x in run for h in x)
    if not gone:
        return
    icons = {x[3] for x in trail.links if x[3] and x[0] == x[1] and x[2] in to}
    for i in sorted(gone):
        for step in (-1, 1):
            j = i + step
            while 0 <= j < len(blocks) and (j in gone or blocks[j].get("t") == "figure" and blocks[j].get("src") in icons):
                gone.add(j)
                j += step
    _tr.fire("twinbar", (blocks[min(gone)].get("text") or "")[:80])
    blocks[:] = [b for i, b in enumerate(blocks) if i not in gone]


def links_over_lines(blocks):
    for b in blocks:
        for row in b.get("rows") or ():
            for c in row:
                links_over_lines(c.get("kids") or ())
        if b.get("links") and b.get("text"):
            b["links"] = [(" ".join(x[0].split()),) + tuple(x[1:]) if x[0] and x[0] not in b["text"] and " ".join(x[0].split()) in b["text"] else x for x in b["links"]]


def self_marks(body):
    for a in list(body.iter("a")):
        to = (a.get("href") or "").strip()
        if len(to) < 2 or to[0] != "#" or a.getparent() is None or _alnum(_txt(a)) or a.find(".//img") is not None and not _txt(a):
            continue
        box = a.getparent()
        while box.tag in _INLINE or box.tag == "code":
            box = box.getparent()
        if any(x.get("id") == to[1:] or x.get("name") == to[1:] for x in list(a.iterancestors()) + (list(box.iter()) if len(box) < 60 else [])):
            a.drop_tree()


_KEY = re.compile(r"[\W_]+")


def _key(s):
    return _KEY.sub("", s).lower()


def _address(u):
    return re.sub(r"^(?:[a-z][a-z0-9+.-]*:)?//[^/?#]*", "", (u or "").strip(), flags=re.I).split("#")[0].rstrip("/")


def own_title(root, body, sep):
    t = root.find(".//title")
    parts = [_key(x) for x in sep.split(_txt(t)) if x and _key(x)] if t is not None else []
    if not parts:
        return False
    own = {_address(e.get("href") or e.get("content")) for q in (".//link[@rel='canonical']", ".//meta[@property='og:url']") for e in root.findall(q)} - {""}
    heads = [(h, _key(_txt(h))) for h in body.iter(*HEADS)]
    said = {k for _, k in heads}
    for h, k in heads:
        links = list(h.iter("a"))
        if len(k) < 2 or k not in parts or len(links) != 1 or _key(_txt(links[0])) != k:
            continue
        to = _address(links[0].get("href"))
        if not to or not (to in own or _DIGITS.search(to) or _key(to.split("?")[0].split("/")[-1].rsplit(".", 1)[0]) == k) or \
                k == parts[-1] and len(parts) > 1 and any(q in said for q in parts[:-1]):
            continue
        links[0].drop_tag()
        return True
    return False


def _is_head(b):
    return b.get("t") == "p" and bool(b.get("outline")) and b.get("role") not in ("header", "footer")


_LINES = set(HEADS) | {"div", "p", "td", "th", "li", "dt", "dd", "header", "section", "center", "caption"}


def header_titles(body, sep, header):
    t = body.getroottree().find(".//title")
    names = [_words(p) for p in sep.split(_txt(t)) if p and _key(p)] if t is not None else []
    n = len(names)
    if n < 2 or next(body.iter("h1"), None) is not None:
        return False
    ways = sorted([(" ".join(names[k:]), names[:k], True) for k in range(1, n)] + [(" ".join(names[:k]), names[k:], False) for k in range(1, n)], key=lambda w: -len(w[0]))

    def same(e, w, last):
        t, k = _words(_txt(e)), _key(w)
        return _key(t) == k or len(k) >= 8 and ((" " + t).endswith(" " + w) or (t + " ").startswith(w + " ")) or len(k) >= 15 and _key(t).startswith(k) or \
            last and len(_key(t)) >= 5 and (w + " ").startswith(t + " ")

    def said(x, axis):
        return {_key(_txt(q)) for q in x.xpath(axis + "::*") if q.tag in _LINES} | {_key(q.text) for q in x.xpath(axis + "::*") if q.tag in _LINES and len(q) and q.text}
    for x in body.iter("div", "header", "section"):
        if not header(x) or any(True for _ in x.iter(*HEADS)) or not 2 <= len(_txt(x)) <= 400:
            continue
        way = next(((w, es) for w in ways for es in ([e for e in x.iter() if isinstance(e.tag, str) and same(e, w[0], w[2])],) if es), None)
        if way is None:
            continue
        (w, rest, last), es = way
        e, rest = es[-1], {_key(p) for p in rest}
        inner = [c for c in e if c.tag in ("div", "p", "ul", "table")]
        if e.tag == "a" or any(not any(c in a.iterancestors() for c in inner) for a in e.iter("a")) or rest & said(x, "following") or last and not rest & said(x, "preceding"):
            continue
        for c in list(x):
            if isinstance(c.tag, str) and e not in c.iter() and sum(len(_txt(a)) for a in c.iter("a")) > 0.5 * len(_txt(c)):
                c.drop_tree()
        for c in reversed(inner):
            e.addnext(c)
        e.tag = "h1"
        return True
    return False


def lift_title(blocks, title, sep):
    hd = [b for b in blocks if _is_head(b)]
    if not hd or min(b["outline"] for b in hd) <= 1:
        return False
    parts = [_key(x) for x in sep.split(" ".join((title or "").split())) if x]
    parts = [x for x in parts if x]
    k = _key(hd[0].get("text", ""))
    front = {"".join(parts[:i]) for i in range(1, len(parts) + 1)}
    if len(k) < 2 or k not in front and (k not in {"".join(parts[i:]) for i in range(1, len(parts))} | set(parts) or min(b["outline"] for b in hd) < hd[0]["outline"]
                                         or any(_key(b.get("text", "")) == parts[0] for b in hd[1:])):
        return False
    from .. import trace as _tr
    _tr.fire("titletop", hd[0].get("text", "")[:80])
    hd[0]["outline"] = 1
    hd[0]["style"] = dict(hd[0].get("style") or {}, size=max(24.0, (hd[0].get("style") or {}).get("size") or 0), bold=True)
    return True


def _all_text(t):
    return " ".join(_all_text(k) if k.get("t") == "table" else k.get("text") or "" for r in t.get("rows") or [] for c in r for k in c.get("kids") or [])


def title_line(blocks, title, sep):
    if any(_is_head(b) for b in blocks):
        return False
    parts = [_key(x) for x in sep.split(" ".join((title or "").split())) if x]
    parts = [x for x in parts if x]
    names = {"".join(parts), parts[0], parts[-1]} if parts else set()
    best = None
    for b in blocks[:12]:
        t = b.get("text") or ""
        if b.get("t") == "figure" or b.get("t") == "table" and len(_all_text(b)) <= 160:
            continue
        if b.get("t") != "p" or b.get("list") or b.get("pre") or b.get("role") not in (None, "paragraph") or len(t) > 160:
            break
        k = _key(t)
        if len(k) >= 2 and k in names and not any(_key(x[0] or "") == k for x in b.get("links") or []):
            best = b
        elif len(t) > 100:
            break
    if best is None:
        return False
    from .. import trace as _tr
    _tr.fire("titleline", best["text"][:80])
    best["outline"] = 1
    best["style"] = dict(best.get("style") or {}, size=24.0, bold=True)
    return True


def pictures_below_title(blocks):
    i = next((k for k, b in enumerate(blocks) if _is_head(b)), None)
    if i is None or blocks[i]["outline"] != 1:
        return False
    j = i
    while j and (blocks[j - 1].get("t") == "figure" or blocks[j - 1].get("role") == "caption" and j > 1 and blocks[j - 2].get("t") == "figure"):
        j -= 1
    if j == i:
        return False
    blocks[j:i + 1] = [blocks[i]] + blocks[j:i]
    return True


_CODE_CLS = re.compile(r"(^|[\s_-])(code|codeblock|sourcecode|highlight|hljs|prettyprint|syntax|syntaxhighlighter|brush:?|programlisting|console|terminal|shell|literal-block|language|lang)($|[\s_-])", re.I)
_LANG = re.compile(r"(?:^|\s)(?:language|lang)-([A-Za-z0-9+#.-]+)")
_NO_LANG = {"text", "plain", "plaintext", "txt", "none", "default", "nohighlight", "auto", "unknown"}
_PLAIN = re.compile(r"(?:^|\s)(?:(?:highlight|language|lang)-(?:none|text|plain|plaintext|txt)|nohighlight)(?:$|\s)", re.I)
_TONGUE = re.compile(r"(?:^|\s)(?:language|lang)-(?:ko|en|ja|zh|de|fr|es|it|pt|ru|vi|th|id|ar|nl|pl|tr|kr|cn|jp|kor|eng|jpn)(?:-\w+)?(?=$|\s)", re.I)
_CODE_LINE = re.compile(r"""\s*(?:\#[\s!]|\#$|\#[a-z]+\s+[\x21-\x7e]|//|/\*|--\s|<!--|\$\s|>>>|\./|%\w)                 # a comment, a prompt, a command of this folder
    |.*(?:(?<!\S)--?[a-z][\w-]*(?=[\s=]|$)|\w\([^\s()]*\)?\s*[;{,)]?\s*$|[;{}]\s*$|=>|->|::|&&|\|\||[A-Za-z_]\s?\*{1,2}[a-z_])   # an option, a call, the end of a statement, a pointer
    |\s*[A-Za-z_][\w.\-\[\]"']*\s*[:+-]?=\s*\S                                     # name = value
    |\s*["']?[a-z_][\w.-]*["']?:(?:\s|$)                                           # name: value (small letters: a heading of a letter begins with a capital)
    |\s*[a-z_][\x20-\x7e]*[^\s.,;:!?]$|\s*[a-z_]\w*\s[\x20-\x7e]*:$                       # a line of Latin text that begins small and has no full stop
    |\s*[-=+|_*\s\u2500-\u257f]{4,}$|.*[\u2500-\u257f]|.*\S(?:\ {3,}|\t)\S                 # rules and columns drawn with blanks""", re.X)
_SIGNS = re.compile(r"[{}\[\]<>=;|\\_/&^%$#@~]")


_LINE_NO = re.compile(r"(^|[\s_-])(lnt?|lineno|linenos|line-?numbers?|gutter|gl)($|[\s_-])", re.I)


def _count(t):
    w = t.split()
    return bool(w) and all(x.isdigit() and len(x) < 6 for x in w) and all(int(b) == int(a) + 1 for a, b in zip(w, w[1:]))


_BOXES = ("main", "article", "section", "nav", "header", "footer", "aside", "figure", "blockquote", "ul", "ol", "dl", "table")


def divide_listings(root):
    for pre in list(root.iter("pre")):
        for x in list(pre.iter("dt", "dd")):
            if next((a for a in x.iterancestors() if a.tag == "dl" or a is pre), pre) is pre:
                x.text = "\n" + (x.text or "")
                x.drop_tag()
        whole = _txt(pre)
        parts = [x for x in pre.iterdescendants(*(HEADS + _BOXES + ("p",)))
                 if _txt(x) and (x.tag in HEADS or _txt(x) != whole) and (x.tag != "p" or _sentence_line(_txt(x)))]
        if not parts or pre.getparent() is None:
            continue
        own = set(parts)
        parts = [x for x in parts if not any(a in own for a in x.iterancestors())]
        for x in {a: 1 for p in parts for a in _until(p, pre)}:
            if x.tag in _BLOCKS:
                x.text, x.tail = "\n" + (x.text or ""), "\n" + (x.tail or "")
            x.drop_tag()
        own, cur = set(parts), pre
        for c in list(pre):
            if c in own:
                t, c.tail = c.tail, None
                end, cur.tail = cur.tail, None
                cur.addnext(c)
                cur = pre.makeelement("pre", dict(pre.attrib))
                cur.attrib.pop("id", None)
                cur.text, cur.tail = t, end
                c.addnext(cur)
            elif cur is not pre:
                cur.append(c)


def _until(x, top):
    for a in x.iterancestors():
        if a is top:
            return
        yield a


def pre_text(pre):
    out = []

    def rec(e):
        if e.tag == "br":
            out.append("\n")
            return
        if e is not pre and (_skip(e) or _LINE_NO.search(e.get("class") or "") and (_count(_txt(e)) or not _txt(e))):
            return
        out.append(e.text or "")
        for c in e:
            if isinstance(c.tag, str):
                rec(c)
                if c.tag in ("div", "p", "li", "tr", "dt", "dd") and not (c.tail or "").lstrip(" \t").startswith("\n") and not next((t for t in reversed(out) if t), "\n").endswith("\n"):
                    out.append("\n")
            out.append(c.tail or "")
    rec(pre)
    return "".join(out)


_LINE_BOX = re.compile(r"(^|[\s_-])line($|\s)", re.I)
_LISTING = re.compile(r"(^|[\s_-])(code|codeblock|sourcecode|fragment|highlight|hljs|prettyprint|syntaxhighlighter|programlisting|listing)($|[\s_-])", re.I)
_COLOUR = re.compile(r"(^|[\s_-])(comment|keyword|string|stringliteral|preprocessor|operator|punctuation|function|literal|built_?in)($|[\s_-])", re.I)


def _line_boxes(x):
    out = []
    if (x.text or "").strip() or next(x.iter("img", "table", "ul", "ol", "p", "h1", "h2", "h3", "h4", "h5", "h6"), None) is not None:
        return None
    for c in x:
        if (c.tail or "").strip():
            return None
        if c.tag != "div":
            if isinstance(c.tag, str) and _txt(c):
                return None
        elif _LINE_BOX.search(c.get("class") or "") and not any(_LINE_BOX.search(d.get("class") or "") for d in c.iterdescendants("div")):
            out.append(c)
        elif any(_LINE_BOX.search(d.get("class") or "") for d in c.iterdescendants("div")):
            got = _line_boxes(c)
            if got is None:
                return None
            out += got
        elif not out and _txt(c):
            return None
    return out


def line_listings(body):
    done = set()
    for x in list(body.iter("div")):
        if x.getparent() is None or any(a in done for a in x.iterancestors()) or not any(c.tag == "div" for c in x):
            continue
        if next((d for d in x.iterdescendants("div") if _LINE_BOX.search(d.get("class") or "")), None) is None or _LINE_BOX.search(x.get("class") or ""):
            continue
        lines = _line_boxes(x)
        if not lines:
            continue
        if not (_LISTING.search(x.get("class") or "") or any(_LINE_NO.search(e.get("class") or "") and _count(_txt(e)) or e.tag == "span" and _COLOUR.search(e.get("class") or "")
                                                             for c in lines for e in c.iterdescendants() if isinstance(e.tag, str))):
            continue
        text = [pre_text(c).strip("\n").replace("\u00a0", " ").rstrip() for c in lines]
        cut = min((len(ln) - len(ln.lstrip()) for ln in text if ln), default=0)
        text = "\n".join(ln[cut:] for ln in text)
        code, prose, latin = _code_share(text)
        if prose < 0.6 and code >= (0.34 if latin else 0.6):
            for c in list(x):
                x.remove(c)
            p = x.makeelement("pre", {"class": "code"})
            p.text = text
            x.append(p)
            done.add(x)
    return len(done)


def shown_lines(x):
    out = [""]

    def add(t, asis):
        t = (t or "").replace("\r\n", "\n")
        if not asis:
            t = re.sub(r"[ \t\n\r\f]+", " ", t)
            if not out[-1] or out[-1].endswith(" "):
                t = t.lstrip(" ")
        a, *more = t.split("\n")
        out[-1] += a
        out.extend(more)

    def rec(e, asis):
        if e.tag == "br":
            out.append("")
            return
        asis = asis or e.tag == "pre" or _ASIS.search(e.get("style") or "") is not None
        box = e is not x and e.tag in _BLOCKS | {"li", "tr"}
        if box and out[-1].strip():
            out.append("")
        add(e.text, asis)
        for c in e:
            if isinstance(c.tag, str) and not _skip(c):
                rec(c, asis)
            add(c.tail, asis)
        if box and out[-1].strip():
            out.append("")
    rec(x, False)
    while out and not out[-1].strip():
        out.pop()
    return [ln.replace("\u00a0", " ").rstrip() for ln in out]


_ASIS = re.compile(r"white-space\s*:\s*(?:pre|break-spaces)", re.I)
_MONO = re.compile(r"font(?:-family)?\s*:[^;]*(?:mono|consolas|courier|menlo)", re.I)


def _put_listing(x, lines, cls):
    p = x.makeelement("pre", {"class": cls})
    p.text, p.tail = "\n".join(lines), x.tail
    x.getparent().replace(x, p)
    up = p.getparent()
    if up.tag == "code" and _txt(up) == _txt(p):
        up.drop_tag()
    return p


def _like_code(lines):
    share, prose, latin = _code_share("\n".join(lines))
    return prose < 0.6 and share >= (0.34 if latin else 0.6)


def _typed(x):
    return x.tag in ("code", "tt", "samp") and next(x.iterdescendants(*_BLOCKS), None) is None and next(x.iter("img", "a", "input"), None) is None and _own_lines(x) and \
        _like_code(shown_lines(x))


def bare_listings(body):
    code = _like_code
    for t in list(body.iter("table")):
        if t.getparent() is None or next(t.iter("img", "caption", "th", "input"), None) is not None or next(t.iterdescendants("table"), None) is not None:
            continue
        rows = [[c for c in tr if c.tag == "td"] for tr in t.iter("tr")]
        if not rows or any(len(r) != 2 for r in rows):
            continue
        if len(rows) == 1:
            (a, b), = rows
            n = _txt_lines(a)
            p = next(b.iter("pre"), None)
            lines = pre_text(p).strip("\n").replace("\u00a0", " ").split("\n") if p is not None and _txt(p) == _txt(b) else shown_lines(b)
            if not n or not _count(" ".join(n)) or not _txt(b):
                continue
            named = p is not None and (next(a.iter("pre"), None) is not None or _LINE_NO.search(a.get("class") or ""))
            if not named and not (len(n) > 1 and len(n) == len(lines) and code(lines)):
                continue
            if p is not None and _txt(p) == _txt(b):
                p.tail = t.tail
                t.getparent().replace(t, p)
                up = p.getparent()
                if up.tag == "code" and _txt(up) == _txt(p):
                    up.drop_tag()
                continue
        else:
            n = [_txt(a) or a.get("data-line-number") or "" for a, _b in rows]
            if not _count(" ".join(n)) or not all(n) or not any(_LINE_NO.search(a.get("class") or "") or a.get("data-line-number") for a, _b in rows):
                continue
            lines = [pre_text(b).strip("\n").replace("\u00a0", " ").rstrip() for _a, b in rows]
            if any("\n" in ln for ln in lines) or not code(lines):
                continue
        _put_listing(t, lines, "code " + (t.get("class") or ""))
    for x in list(body.iter("code", "tt", "samp", "div", "p", "td")):
        if x.getparent() is None or next(x.iter("br"), None) is None or not _txt(x) or next(x.iterdescendants(*_BLOCKS), None) is not None or next(x.iter("img", "a", "input"), None) is not None:
            continue
        if next((a for a in x.iterancestors() if a.tag in ("pre", "code", "tt", "samp")), None) is not None:
            continue
        cls, st = x.get("class") or "", x.get("style") or ""
        tint = sum(1 for e in x.iter("span") if _COLOUR.search(e.get("class") or ""))
        if not (_typed(x) or _LANG.search(_TONGUE.sub(" ", cls)) or tint > 1 or _MONO.search(st)):
            continue
        lines = shown_lines(x)
        if len(lines) > 1 and code(lines):
            if x.tag == "td":
                p = x.makeelement("div")
                p.text, x.text = x.text, None
                for c in list(x):
                    p.append(c)
                x.append(p)
                x = p
            _put_listing(x, lines, "code " + cls)


def _own_lines(x):
    p, n = x.getprevious(), x.getnext()
    while p is not None and p.tag != "br" and not _txt(p) and not (p.tail or "").strip():
        p = p.getprevious()
    before = ((p.tail or "") if p is not None else (x.getparent().text or "")).strip()
    return not before and (p is None or p.tag == "br" or p.tag in _BLOCKS) and not (x.tail or "").strip() and (n is None or n.tag == "br" or n.tag in _BLOCKS or not _txt(n))


def _txt_lines(a):
    out = []
    for ln in shown_lines(a):
        out += ln.split()
    return out


def _wide(s):
    return sum("\u3040" <= ch <= "\u9fff" or "\uac00" <= ch <= "\ud7a3" for ch in s)


def _sentence_line(ln):
    s = "".join(ln.split())
    if not s or re.match(r"\s*(?:#|//|/\*|\*|--|;|%|\$|>|<!--)", ln):
        return False
    return (len(ln.split()) >= 5 or _wide(s) >= 12) and sum(ch.isalpha() for ch in s) >= 0.8 * len(s) and \
        sum(ch.isalpha() or ch in ".,;:!?'\"()-\u2013\u2014\u2018\u2019\u201c\u201d\u3001\u3002\uff0c" for ch in s) >= 0.95 * len(s)


def _code_share(text):
    lines = [ln[:400] for ln in text.split("\n") if ln.strip()]
    hit = [_CODE_LINE.match(ln) is not None or len(_SIGNS.findall(ln)) >= 0.08 * len("".join(ln.split())) for ln in lines]
    size = [len("".join(ln.split())) for ln in lines]
    rest = "".join(ln for ln, h in zip(lines, hit) if not h)
    return sum(hit) / max(1, len(lines)), sum(n for ln, n, h in zip(lines, size, hit) if not h and _sentence_line(ln)) / max(1, sum(size)), _wide(rest) <= 0.3 * max(1, sum(ch.isalpha() for ch in rest))


def _language(x):
    cls = _TONGUE.sub(" ", x.get("class") or "")
    m = _LANG.search(cls) or _BRUSH.search(cls) or _HL.search(cls) and any(_HLBOX.search(e.get("class") or "") for e in [x] + [c for c in x if isinstance(c.tag, str)]) and _HL.search(cls)
    m = m.group(1) if m else next((v.strip() for k, v in x.attrib.items() if _DATALANG.fullmatch(k) and _ONEWORD.fullmatch(v.strip()) and not _TONGUE.search("lang-" + v.strip())), "")
    return "" if m.lower() in _NO_LANG else m


_BRUSH = re.compile(r"(?:^|\s)brush:\s*([a-z][a-z0-9+#]*)", re.I)
_HL = re.compile(r"(?:^|\s)highlight-(?:source-|text-)?([a-z][a-z0-9+#]*)(?=$|\s)", re.I)
_HLBOX = re.compile(r"(?:^|\s)highlight(?:$|\s)", re.I)
_DATALANG = re.compile(r"data-(?:[a-z]+-)?lang(?:uage)?")
_ONEWORD = re.compile(r"[A-Za-z][A-Za-z0-9+#.]*")


def code_language(pre):
    near = [pre] + [a for k, a in enumerate(pre.iterancestors()) if k < 2 and a.tag in ("div", "figure", "section", "td")] + [c for c in pre if isinstance(c.tag, str)]
    cls = _TONGUE.sub(" ", " ".join(x.get("class") or "" for x in near))
    text = pre_text(pre)
    if any(isinstance(c.tag, str) and c.tag in ("code", "samp", "kbd", "tt", "var") for c in pre.iter()) or _CODE_CLS.search(cls):
        if _PLAIN.search(cls) and _code_share(text)[1] >= 0.6:
            return None
        return next((g for g in map(_language, near) if g), "")
    code, prose, latin = _code_share(text)
    return next((g for g in map(_language, near) if g), "") if prose < 0.6 and code >= (0.34 if latin else 0.6) else None


def only_code(x):
    p = x if x.tag == "pre" else x.find(".//pre")
    return p if p is not None and (p is x or _txt(p) == _txt(x)) and _txt(p) else None
