"""Finds headings of Markdown files that the parser does not read as headings."""
import re
from collections import Counter
from html import unescape

_NUM = re.compile(r" {0,3}(\d{1,9})[.)][ \t]+(?=\S)")
_UNDER = re.compile(r" {0,3}(?:(-{3,})|={3,})[ \t]*")
_MAYBE_NUM = re.compile(r"^ {0,3}\d{1,9}[.)][ \t]+\S.*\n {0,3}(?:-{3,}|={3,})[ \t]*$", re.M)
_MAYBE_BOLD = re.compile(r"^ {0,3}(?:\*\*|__)\S.*(?:\*\*|__)\\?[ \t]*$", re.M)
_HTML_HEAD = re.compile(r"<h([1-6])\b", re.I)
_TIGHT = re.compile(r" {0,3}(#{1,6})(?=[^\W_]|[\[(*`\"'])")
_MAYBE_TIGHT = re.compile(r"^ {0,3}#{1,6}[^#\s]", re.M)
_MAXLEN = 100


def _tops(toks):
    return [(t.type[:-5] if t.type.endswith("_open") else t.type, t.map[0], t.map[1], i) for i, t in enumerate(toks) if t.level == 0 and t.map]


def _numbered(lines, toks):
    tops, out, last = _tops(toks), {}, 0
    for k, (kind, a, b, i) in enumerate(tops):
        if kind != "ordered_list":
            continue
        items = [t.map[0] for t in toks[i + 1:] if t.level == 1 and t.type == "list_item_open" and t.map and t.map[0] < b]
        n = items[-1]
        m, u = _NUM.match(lines[n]), _UNDER.fullmatch(lines[n + 1]) if n + 1 < len(lines) else None
        if not m or not u or n and lines[n - 1].strip() and not _UNDER.fullmatch(lines[n - 1]):
            continue
        if u.group(1) and not (k + 1 < len(tops) and tops[k + 1][0] == "hr" and tops[k + 1][1] == n + 1):
            continue
        num = int(m.group(1))
        if num != last + 1 and (len(items) > 1 or last and num != 1 or num != 1 and any(x[0] == "ordered_list" for x in tops[:k])):
            continue
        out[n] = 2 if u.group(1) else 1
        last = num
    if len(out) == 1:
        n = next(iter(out))
        nxt = next((x for x in tops if x[1] > n + 1), None)
        if out[n] == 2 and (nxt is None or nxt[0] in ("heading", "hr")):
            return {}
    return out


_TAG = re.compile(r"<!--.*?-->|<(/?)([A-Za-z][A-Za-z0-9-]*)\b[^<>]*>", re.S)
_WRAPS = {"div", "center", "p", "section", "header", "article", "main", "a", "span", "font"}
_VOID = {"img", "br", "hr", "input", "source", "wbr", "col", "meta", "link"}
_RAW = re.compile(r"\s*<(?:pre|script|style|textarea|!|\?)", re.I)
_PIC = re.compile(r"<a\b[^>]*>\s*(?:<img\b[^>]*>\s*)+</a\s*>|<img\b[^>]*>", re.I)
_LINK = re.compile(r"<a\b[^>]*?\bhref\s*=\s*(?:\"([^\"]*)\"|'([^']*)'|([^\s>]+))[^>]*>(.*?)</a\s*>", re.I)
_PLAIN = re.compile(r"</?(?:a|b|strong|i|em|u|span|font|big|small|tt|samp|kbd|ins|div|p|center)\b[^>]*>", re.I)


def _html_title(level, inner):
    pics = [(m.start(), m.group(0)) for m in _PIC.finditer(inner)]
    first = re.search(r"\w", _TAG.sub(lambda m: " " * len(m.group(0)), inner))
    t = re.sub(r"<br\s*/?>", " ", re.sub(r"\s+", " ", _TAG.sub(lambda m: "" if m.group(0)[1] == "!" else m.group(0), _PIC.sub(" ", inner))), flags=re.I)
    t = re.sub(r"<code\b[^>]*>(.*?)</code\s*>", lambda m: "`" + unescape(m.group(1)) + "`", t, flags=re.I)
    t = _LINK.sub(lambda m: "[%s](%s)" % (m.group(4).strip(), m.group(1) or m.group(2) or m.group(3) or "") if re.search(r"\w", m.group(4)) else m.group(4), t)
    t = re.sub(r" {2,}", " ", _PLAIN.sub("", t)).strip()
    if not first or re.search(r"<(?!/?su[bp]>)[/A-Za-z]", re.sub(r"`[^`]*`", "", t)):
        return None
    return [x for at, x in pics if at < first.start()] + ["", "#" * level + " " + t, ""] + [x for at, x in pics if at > first.start()]


def _html(lines, toks):
    out, around = [], []
    for kind, a, b, i in _tops(toks):
        s = toks[i].content if kind == "html_block" else ""
        if not s or _RAW.match(s) and not s.lstrip().startswith("<!--"):
            continue
        new, at, skip = [], 0, 0
        for m in _TAG.finditer(s):
            tag = (m.group(2) or "").lower()
            if not tag or m.start() < skip or tag in _VOID or m.group(0).endswith("/>"):
                continue
            if m.group(1):
                if tag in around:
                    del around[len(around) - 1 - around[::-1].index(tag):]
                continue
            end = re.compile(r"</%s\s*>" % tag, re.I).search(s, m.end()) if re.fullmatch("h[1-6]", tag) else None
            if end:
                t = _html_title(int(tag[1]), s[m.end():end.start()]) if set(around) <= _WRAPS else None
                if t:
                    new += [s[at:m.start()].strip("\n").rstrip()] + t
                    at = end.end()
                skip = end.end()
                continue
            around.append(tag)
        if at:
            new = "\n".join(x for x in new + [s[at:].strip("\n")]).strip("\n")
            out.append((a, b, re.sub(r"\n[ \t]*\n(?:[ \t]*\n)+", "\n\n", new).split("\n") + ([""] if b <= len(lines) and b and not lines[b - 1].strip() else [])))
    return out


_TARGET = r"(?:\((?:[^()\\]|\\.|\([^()]*\))*\)|\[[^\[\]]*\])"
_PICTURE = r"(?:!\[(?:[^\[\]\\]|\\.|\[[^\[\]]*\])*\]%s?|<img\b[^<>]*>)" % _TARGET
_BADGE = r"(?:\[\s*%s(?:\s*%s)*\s*\]%s|<a\b[^<>]*>\s*(?:%s\s*)+</a\s*>|%s)" % (_PICTURE, _PICTURE, _TARGET, _PICTURE, _PICTURE)
_BADGES = re.compile(r"<(su[bp]|small|span)\b[^<>]*>\s*%s(?:(?:\s|&nbsp;)*%s)*\s*</\1\s*>|%s" % (_BADGE, _BADGE, _BADGE), re.I)
_MAYBE_MORE = re.compile(r"^ {0,3}(?:#{1,6}[ \t].*(?:!\[|<img\b|\{[#.-])|\S.*(?:!\[|<img\b|\{[#.-]).*\n {0,3}(?:=+|-{2,})[ \t]*$)", re.M | re.I)
_MAYBE_NOTE = re.compile(r"\s*[^\s:\uff1a#|<>`*-][^:\uff1a\n]{0,24}[:\uff1a][^\n]*\n[^\n:\uff1a]{1,25}[:\uff1a]")
_ID = re.compile(r"[ \t]*\{(?:#[\w:.\-]+|\.[\w\-]+|-)(?:[ \t]+[#.]?[\w:\-]+(?:=(?:\"[^\"]*\"|[^\s{}]+))?)*[ \t]*\}$")


def _more(lines, toks):
    out = []
    for kind, a, b, i in _tops(toks):
        c = toks[i + 1].content.strip() if kind == "heading" else ""
        if not c or "\n" in c:
            continue
        cuts = [m.span() for m in _BADGES.finditer(c)] if "![" in c or "<img" in c.lower() else []
        text = [(x, y) for x, y in zip([0] + [e for _, e in cuts], [x for x, _ in cuts] + [len(c)]) if re.search(r"\w", re.sub(r"&\w+;|<[^<>]*>", "", c[x:y]))]
        if not text:
            continue
        gap = r"(?:\s|&nbsp;|<br\s*/?>)+"
        first, words, last = (re.sub(r"^%s|%s$" % (gap, gap), "", x) for x in (c[:text[0][0]], c[text[0][0]:text[-1][1]], c[text[-1][1]:]))
        words = _ID.sub("", re.sub(r"\s+[-|\u00b7\u2022\u2013\u2014]+$", "", words) if last else words)
        if first or last or words != c:
            out.append((a, b, (([""] if a and lines[a - 1].strip() else []) + [first, ""] if first else []) + ["#" * int(toks[i].tag[1]) + " " + words]
                        + (["", last] + ([""] if b < len(lines) and lines[b].strip() else []) if last else [])))
    return out


def _tight(lines, toks):
    tops, one, more = _tops(toks), [], []
    for k, (kind, a, b, i) in enumerate(tops):
        for n in range(a, b) if kind == "paragraph" else ():
            m = _TIGHT.match(lines[n])
            if not m:
                break
            if len(m.group(1)) > 1:
                more.append(n)
            elif b - a == 1 and lines[n].count("#") == 1 and lines[n].strip()[1].isalpha() and k + 1 < len(tops):
                one.append((k, n))
    title = any(t.type == "heading_open" and t.tag == "h1" and t.level == 0 for t in toks)
    return more + [n for k, n in one if more or k == 0 and not title]


def _bold_line(inline):
    ch = [c for c in inline.children or [] if not (c.type == "text" and not c.content)]
    end = next((n for n, c in enumerate(ch) if c.type == "strong_close" and c.level == ch[0].level), 0) if ch and ch[0].type == "strong_open" else 0
    if not end or end + 1 < len(ch) and ch[end + 1].type not in ("softbreak", "hardbreak"):
        return None
    m = re.fullmatch(r"(\*\*|__)(.*)\1\\?", inline.content.split("\n")[0].strip())
    ok = m and any(c.type in ("text", "code_inline") and re.search(r"\w", c.content) for c in ch[:end])
    return (m.group(2).strip(), end + 1 == len(ch)) if ok else None


def _picture(inline):
    return all(c.type in ("image", "softbreak", "hardbreak") or c.type == "text" and not c.content.strip() for c in inline.children or [])


def _bold(toks, titled):
    from .txtstruct import dw, head_key
    tops = _tops(toks)
    heads = sorted([(k, int(toks[x[3]].tag[1])) for k, x in enumerate(tops) if x[0] == "heading"]
                   + [(k, int(n)) for k, x in enumerate(tops) if x[0] == "html_block" for n in _HTML_HEAD.findall(toks[x[3]].content)])
    text = {k: _bold_line(toks[x[3] + 1]) for k, x in enumerate(tops) if x[0] == "paragraph"}
    text = {k: t for k, t in text.items() if t and dw(t[0]) <= _MAXLEN}
    if heads and not titled and heads[0][0] > 0 and min(n for _, n in heads) > 1:
        t = text.get(0)
        return {tops[0][1]: (1, t[0])} if t and t[1] and t[0][-1] not in ".!?:：,;。" and len(heads) > 1 else {}
    if len(heads) + bool(titled) > 1:
        return {}
    plain = {k: re.sub(r"\W+", " ", t[0]).strip().lower() for k, t in text.items()}
    times = Counter(plain.values())
    bold = {k: t for k, (t, _) in text.items() if t[-1] not in ":：,;" and times[plain[k]] == 1}
    if len(bold) < 2 or heads and heads[0][0] > min(bold):
        return {}
    alone = {k for k, t in text.items() if t[1]}
    nxt = {k: "paragraph" if k not in alone else tops[k + 1][0] if k + 1 < len(tops) else None for k in bold}
    prose = [k for k in bold if k not in alone or nxt[k] == "paragraph" and k + 1 not in text and not _picture(toks[tops[k + 1][3] + 1])]
    if len(prose) < 2:
        return {}
    keys = {k: (head_key(t) or [(None,)])[0] for k, t in bold.items()}
    fam = [keys[k][0] for k in prose]
    out, depth = {}, [key[1] for key in keys.values() if key[0] == "dec"]
    for k, t in bold.items():
        if nxt[k] in (None, "hr", "heading") or nxt[k] == "table" and (keys[k][0] is None or fam.count(keys[k][0]) < 2):
            continue
        run = 1
        while k + run - 1 in alone and k + run in text:
            run += 1
        if run > 2 or run == 2 and k - 1 in alone:
            continue
        lv = 2 + (keys[k][1] - min(depth) if keys[k][0] == "dec" else 0)
        if k == 0 and run == 2 and not heads and not titled and keys[k][0] is None:
            lv = 1
        out[tops[k][1]] = (min(lv, 6), t)
    return out if len(out) > 1 else {}


def own_title(toks, title):
    hs = [(t.tag, re.sub(r"[\W_]+", "", toks[i + 1].content).lower()) for i, t in enumerate(toks) if t.type == "heading_open" and t.level == 0]
    one, name = [x for tag, x in hs if tag == "h1"], re.sub(r"[\W_]+", "", title).lower()
    return len(one) == 1 and hs[0][0] == "h1" or name in one or bool(one) and hs[0][0] == "h1" and len(one[0]) > 2 and (one[0] in name or name in one[0])


def _note(lines, toks):
    from .txtstruct import SUBJ_KEYS, TITLE_KEYS, mail_header_len, note_header
    if not toks or toks[0].type != "paragraph_open":
        return []
    a, b = toks[0].map
    mail = mail_header_len(lines[a:b]) == b - a
    if b - a < 2 or not mail and not note_header(lines[a:b]):
        return []
    for n in range(a, b):
        k, v = (re.split("[:\uff1a]", lines[n], maxsplit=1) + [""])[:2]
        if k.strip().lower() in (SUBJ_KEYS if mail else TITLE_KEYS) and v.strip() and not own_title(toks, v.strip()):
            return [(n, n + 1, [""] * (n > a) + ["# " + v.strip()] + [""] * (n + 1 < b))]
    return []


def headings(src, md, title=None, on=lambda flag: True):
    html, tight = _HTML_HEAD.search(src) and on("mdheadhtml"), _MAYBE_TIGHT.search(src) and on("mdheadtight")
    num, bold = _MAYBE_NUM.search(src) and on("mdheadnum"), _MAYBE_BOLD.search(src) and on("mdheadbold")
    more, note = _MAYBE_MORE.search(src) and on("mdheadmore"), not title and _MAYBE_NOTE.match(src) and on("mdheadnote")
    if not (html or tight or num or bold or more or note or title):
        return src, title
    lines, toks = src.split("\n"), md.parse(src)
    edits = _html(lines, toks) if html else []
    if more:
        edits += _more(lines, toks)
    if note:
        edits += _note(lines, toks)
    if tight:
        edits += [(n, n + 1, [_TIGHT.sub(r"\1 ", lines[n], count=1)]) for n in _tight(lines, toks)]
    if num:
        edits += [(n, n + 2, ["#" * lv + " " + lines[n].strip()]) for n, lv in _numbered(lines, toks).items()]
    for a, b, new in sorted(edits, reverse=True):
        lines[a:b] = new
    if edits:
        src = "\n".join(lines)
        toks = md.parse(src)
    if title and own_title(toks, title):
        title = None
    if bold:
        for n, (lv, t) in _bold(toks, title).items():
            lines[n] = "#" * lv + " " + t
    return "\n".join(lines), title
