"""Finds section titles of HTML mail by their look."""
import re
from collections import Counter

from lxml import etree, html as LH

from .html import parse_css, _inline_css

_BLOCK = frozenset("p div td th li h1 h2 h3 h4 h5 h6 table tr ul ol blockquote center pre br hr".split())
_LINE = frozenset("p div td center".split())
_SKIP = frozenset("style script head title noscript".split())
_HIDDEN = re.compile(r"display\s*:\s*none|visibility\s*:\s*hidden", re.I)
_NO_TITLE_END = re.compile("[.,:;!\\u3002\\u3001\\uff0c\\uff1a\\uff01\\u2026]$")
_PRICE = re.compile("[$\\u20ac\\u00a3\\u00a5\\u20a9]\\s?\\d|\\d\\s?(?:\\uc6d0|\\u5186|\\u5143|USD|EUR|KRW)")
_FONT_SIZE = {"1": 7.5, "2": 10.0, "3": 12.0, "4": 13.5, "5": 18.0, "6": 24.0, "7": 36.0}
_BASE = 12.0
_LARGER = 1.15
_MAX = 80
_BELOW = 20


def _norm(t):
    return " ".join((t or "").split())


def _size(el, css):
    size = _FONT_SIZE.get(el.get("size")) if el.tag == "font" else None
    for c in (el.get("class") or "").split():
        size = css.get(el.tag + "." + c, {}).get("size") or css.get("." + c, {}).get("size") or size
    return _inline_css(el.get("style") or "").get("size") or size


def _data_table(tbl):
    if (tbl.get("role") or "").lower() == "presentation":
        return False
    wide = 0
    for tr in tbl.xpath("./tr|./tbody/tr|./thead/tr"):
        if tr.xpath("./th"):
            return True
        wide += sum(1 for c in tr.xpath("./td") if _norm(c.text_content())) >= 2
    return wide >= 2


def titles(html, subject=""):
    try:
        root = LH.document_fromstring(re.sub(r"^\s*<\?xml[^>]*>", "", html))
    except (etree.ParserError, ValueError):
        return []
    if any(_norm(h.text_content()) for h in root.iter("h1", "h2", "h3", "h4", "h5", "h6")):
        return []
    css = parse_css(" ".join(s.text or "" for s in root.iter("style")))
    runs = []

    def walk(el, size, link):
        if not isinstance(el.tag, str) or el.tag in _SKIP or _HIDDEN.search(el.get("style") or ""):
            return
        size, link = _size(el, css) or size, link or el.tag == "a"
        if _norm(el.text):
            runs.append((el, _norm(el.text), size, link))
        for c in el:
            walk(c, size, link)
            if _norm(c.tail):
                runs.append((el, _norm(c.tail), size, link))

    walk(root, _BASE, False)
    if not runs:
        return []
    sizes = Counter()
    for r in runs:
        sizes[r[2]] += len(r[1])
    body = sizes.most_common(1)[0][0]
    lines, plain = {}, []
    for k, r in enumerate(runs):
        el = r[0]
        while el is not None and el.tag not in _BLOCK:
            el = el.getparent()
        if el is not None and el.tag in _LINE and not any(x.tag in _BLOCK for x in el.iterdescendants() if isinstance(x.tag, str)):
            lines.setdefault(el, []).append(k)
    found = []
    for el, ks in lines.items():
        text = _norm(el.text_content())
        if not 2 <= len(text) <= _MAX or _NO_TITLE_END.search(text) or _PRICE.search(text) or not any(c.isalpha() for c in text):
            continue
        rs = [runs[k] for k in ks]
        if all(r[3] for r in rs) or any(a.tag in ("blockquote", "li") or (a.tag == "table" and _data_table(a)) for a in el.iterancestors()):
            continue
        if min(r[2] for r in rs) >= body * _LARGER:
            found.append((ks[0], ks[-1], text))
    found.sort()
    out, subj = [], _norm(subject).casefold()
    starts = [f[0] for f in found] + [len(runs)]
    for n, (i, j, text) in enumerate(found):
        below = sum(len(r[1]) for r in runs[j + 1:starts[n + 1]] if not r[3])
        if below >= _BELOW and text.casefold() != subj:
            out.append(text)
    return out


def mark(blocks, html, subject=""):
    want = titles(html, subject)
    k = 0
    for b in blocks:
        if k >= len(want):
            break
        if b.get("t") != "p" or b.get("list") or b.get("quoted") or b.get("outline") or b.get("role", "paragraph") != "paragraph":
            continue
        t = _norm(b.get("text"))
        for n in range(k, min(k + 4, len(want))):
            if t == want[n]:
                b["outline"], b["mail_head"] = 2, True
                k = n + 1
                break
    return blocks
