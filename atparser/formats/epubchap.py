"""Finds chapter openings that are set as plain lines."""
import posixpath
import re
import unicodedata
from collections import Counter

from lxml import etree

_HEADS = ("h1", "h2", "h3", "h4", "h5", "h6")
_LINES = {"p", "div", "center", "blockquote", "address", "header", *_HEADS}
_BLOCK = {"pre", "li", "dt", "dd", "td", "th", "caption", "figcaption", "summary", "section", "article", "main", "aside", "footer", "body", *_LINES}
_HOLDERS = {"li", "dt", "dd", "td", "th", "caption", "figcaption", "figure", "table", "nav", "aside", "ul", "ol", "dl"}
LINE = 80
ABOVE = 6
FEW = 3
_TOKEN = re.compile(r"[\u3040-\u30ff\u3400-\u9fff\uf900-\ufaff]|\d+|[^\W\d_]+")
_MARK = re.compile(r"\[\^\w+\]")
_END = re.compile(r"[.!?\u2026\u3002\uff01\uff1f\uff0e][\"'\u201d\u2019\u300d\u300f)\]]*\s*$")
_ROMAN = re.compile(r"(?=[ivxl])(x[cl]|l?x{0,3})(ix|iv|v?i{0,3})")
_WORDS = {w: str(n) for n, w in enumerate("one two three four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty".split(), 1)}
_HAN = set("\u3007\u4e00\u4e8c\u4e09\u56db\u4e94\u516d\u4e03\u516b\u4e5d\u5341\u767e")
_PAGE = re.compile(r"\W*(?:p(?:a?ge?)?|s(?:eite)?)\W*(?:\d{1,4}|[ivxlc]{1,8})\W*", re.I)


def _roman(w):
    m = _ROMAN.fullmatch(w)
    v = {"i": 1, "v": 5, "x": 10, "l": 50, "c": 100}
    return str(sum(-v[a] if v[a] < v.get(b, 0) else v[a] for a, b in zip(w, w[1:] + " "))) if m else w


def words(t):
    return [_WORDS.get(w) or _roman(w) for w in _TOKEN.findall(unicodedata.normalize("NFKC", _MARK.sub("", t or "")).casefold())]


def _said(e):
    return "".join(e.itertext())


def _spoken(t):
    return any(map(str.isalnum, t))


def _bare(ws):
    names = [w for w in ws if not w.isdigit() and w not in _HAN]
    return len(names) < len(ws) and (len(names) <= 2 if all(len(w) == 1 for w in names) else len(names) == 1 and ws[-1].isdigit())


def _core(ws):
    return ws[next((i for i in range(min(8, len(ws) - 1), 0, -1) if _bare(ws[:i])), 0):]


def uncount(doc):
    def shape(ws):
        return ["#" if w.isdigit() or w in _HAN else w for w in ws]

    for nav in doc.iter("nav"):
        lists = list(nav.iter("ol"))
        for ol in lists:
            titles = [words(_said(next(li.iter("a", "span"), li))) for li in ol.iterchildren("li")]
            fronts = [ws[:len(ws) - len(_core(ws))] or ws for ws in titles]
            if any(a != b and "#" in shape(a) and shape(a) == shape(b) for a, b in zip(fronts, fronts[1:])):
                for each in lists:
                    each.tag = "ul"
                break


def _run(a, b):
    return bool(a) and any(b[i:i + len(a)] == a for i in range(len(b) - len(a) + 1))


def _says(ws, want, lines):
    if ws == want:
        return 9
    if _bare(ws):
        return 2 if _run(ws, want) else 0
    if _core(ws) == _core(want):
        return 8
    if _run(ws, want) and 2 * len(ws) >= len(_core(want)):
        return 4 + len(ws) / len(want)
    return 3 if lines == 1 and _run(want, ws) and 2 * len(want) >= len(ws) else 0


class _Page:
    def __init__(self, doc):
        body = doc.find("body")
        self.lines, self.ids, self.count = [], {}, {}
        for e in (body if body is not None else doc).iter(etree.Element):
            self.count[e] = len(self.lines)
            for key in (e.get("id"), e.get("name") if e.tag == "a" else None):
                if key:
                    self.ids.setdefault(key, e)
            if e.tag in _BLOCK and not any(c.tag in _BLOCK for c in e.iterdescendants(etree.Element)) and (_spoken(_said(e)) or next(e.iter("img"), None) is not None) and not _bar(e):
                self.lines.append(e)

    def place(self, anchor):
        if not anchor:
            return 0
        x = self.ids.get(anchor)
        if x is None:
            return None
        n = self.count[x]
        block = next((e for e in [x, *x.iterancestors()] if e.tag in _BLOCK), None)
        if n and self.lines[n - 1] is block and x is not block:
            front, up = [], x
            while up is not block:
                for s in up.itersiblings(preceding=True):
                    front += [s.tail or "", _said(s) if isinstance(s.tag, str) else ""]
                up = up.getparent()
                front.append(up.text or "")
            front = sum(map(str.isalnum, "".join(front)))
            if not front:
                return n - 1
            if front < sum(map(str.isalnum, _said(block))):
                return None
        return n


def _opening(lines, want):
    near = []
    for e in lines[:ABOVE]:
        text = _said(e).strip()
        near.append((e, text, words(text) if len(text) <= 4 * LINE else []))
        if len(text) > LINE:
            break
    room = max(LINE, 2 * sum(map(len, want)))
    best, take = 0, None
    for i in range(len(near)):
        for j in range(i + 1, min(len(near), i + 4) + 1):
            if not near[j - 1][2] or len(near[j - 1][1]) > room:
                break
            good = _says([w for _, _, ws in near[i:j] for w in ws], want, j - i)
            if good > best:
                best, take = good, [e for e, _, _ in near[i:j]]
    if take:
        return "says", take
    for e, text, _ in near:
        if e.tag in _HEADS:
            return "other", [e]
        if not text:
            if any(_says(words(i.get("alt")), want, 1) for i in e.iter("img")):
                return "picture", [e]
        elif len(text) > LINE or _END.search(text):
            return "starts" if words(text[:4 * LINE])[:len(want)] == want else "bare", [e]
        else:
            return "other", [e]
    return ("image", [near[0][0]]) if near else ("empty", [])


def _bar(e):
    return any(a.tag == "li" for a in [e, *e.iterancestors()]) and _spoken(_said(e)) and \
        sum(map(str.isalnum, "".join(_said(a) for a in e.iter("a") if a.get("href")))) == sum(map(str.isalnum, _said(e)))


def _look(e):
    return e.tag, " ".join(sorted((e.get("class") or "").split()))


def _short(e):
    text = _said(e).strip()
    return _spoken(text) and len(text) <= LINE and not _END.search(text)


def _heading(lines, level, label, want, twice=False):
    first, *more = lines
    ws = [w for e in lines for w in words(_said(e))]
    plain = not any(x.tag in ("img", "sup") or x.tag == "a" and x.get("href") for e in lines for x in e.iter(etree.Element))
    if plain and (more and ws == want or (_bare(ws) or twice) and len(ws) < len(want)):
        for x in list(first):
            first.remove(x)
        first.text = label
    else:
        for e in more:
            last = first[-1] if len(first) else None
            if last is None:
                first.text = (first.text or "").rstrip() + " " + (e.text or "").lstrip()
            else:
                last.tail = (last.tail or "").rstrip() + " " + (e.text or "").lstrip()
            first.extend(list(e))
    first.tag = "h%d" % level
    for e in more:
        e.drop_tree()


def _above(line, level, label):
    h = etree.Element("h%d" % level)
    h.text = label
    if line.tag in _LINES or line.tag == "pre":
        line.addprevious(h)
    else:
        h.tail, line.text = line.text, None
        line.insert(0, h)


def openings(docs, entries, skip=(), titles=()):
    pages, todo = {}, []
    titles = [words(t) for t in titles]
    for name, anchor, label, depth in entries:
        want = words(label)
        if want and name in docs and name not in skip:
            if name not in pages:
                pages[name] = _Page(docs[name])
            at = pages[name].place(anchor)
            if at is not None:
                todo.append((name, at, label, want, depth))
    starts = {}
    for name, at, *_ in todo:
        starts.setdefault(name, set()).add(at)
    found, seen, levels, looks, tops = [], Counter(), {}, Counter(), set()
    for name, at, label, want, depth in todo:
        first = pages[name].lines[at:min((s for s in starts[name] if s > at), default=None)][:ABOVE]
        tops.update(first)
        kind, lines = _opening(first, want)
        heads = [int(e.tag[1]) for e in lines if e.tag in _HEADS]
        if kind == "says" and heads:
            levels.setdefault(depth, Counter())[heads[0]] += 1
            if len(heads) > 1 or len(lines) == 1 or [w for e in lines for w in words(_said(e))] != want:
                kind = "head"
        elif kind != "empty" and any(a.tag in _HOLDERS for a in [lines[0], *lines[0].iterancestors()]) or kind == "says" and any(e.tag not in _LINES for e in lines):
            kind = "held"
        elif kind == "says" and len(lines) == 1:
            looks[_look(lines[0])] += 1
        seen[kind] += 1
        found.append((kind, lines, label, want, depth, name, heads, first))
    every = Counter(_look(e) for p in pages.values() for e in p.lines) if looks else ()
    above = Counter(_look(e) for e in tops if _short(e))
    usual = {k for k, n in looks.items() if every and k[1] and n >= FEW and 5 * above[k] >= 4 * every[k]}
    bare = seen["bare"] >= FEW and 2 * seen["bare"] > sum(seen.values()) - seen["empty"] - seen["image"]
    known = {d: c.most_common(1)[0][0] for d, c in levels.items()}
    done = set()
    printed = Counter(" ".join(words(_said(x[1][0]))) for x in found if x[0] == "says" and len(x[1]) == 1)
    for kind, lines, label, want, depth, name, heads, first in found:
        if kind == "other" or kind == "says" and len(lines) == 1 and _bare(words(_said(lines[0]))):
            title = next((e for e in first if e.tag in _HEADS or _look(e) in usual and _short(e)), None)
            if title is not None and title.tag not in _HEADS:
                kind, lines = "says", [title]
        near = min(known, key=lambda d: (abs(d - depth), d), default=depth)
        level = heads[0] if heads else max(1, min(6, known.get(near, near) + depth - near))
        if kind == "says" and not done & set(lines):
            _heading(lines, level, label, want, len(lines) == 1 and printed[" ".join(words(_said(lines[0])))] > 1)
            done.update(lines)
        elif (kind == "image" if want in titles else kind == "picture" or kind == "bare" and bare) and not _PAGE.fullmatch(label) and \
                label.strip().casefold() != posixpath.basename(name).rsplit(".", 1)[0].casefold():
            _above(lines[0], level, label)
            for i in lines[0].iter("img") if kind == "picture" else ():
                if _run(words(i.get("alt")), want):
                    i.set("alt", "")
