"""Writes figures in a standard markup."""
import re
import re as _re_hoist
_rx1 = _re_hoist.compile('<figure\\b([^<>]{0,3000})>', 2)
_rx2 = _re_hoist.compile('\\bdata-kind="([^"]*)"')
_rx3 = _re_hoist.compile('\\bdata-src="')
_rx4 = _re_hoist.compile('&(?:[A-Za-z][A-Za-z0-9]*|#\\d+|#[xX][0-9A-Fa-f]+);')
_rx5 = _re_hoist.compile('\\bdata-src="(?:word|xl|ppt)/(?:media|charts|embeddings|drawings)/[^"]*"')
_rx6 = _re_hoist.compile('^ {0,3}\\[([^\\]]+)\\]:\\s*<?(\\S+?)>?(?:\\s+.*)?$', 8)
_rx7 = _re_hoist.compile('^(?: {0,3})(`{3,}|~{3,})')
_rx8 = _re_hoist.compile('\\s+')
_rx9 = _re_hoist.compile('<img\\b([^>]*?)/?>', 2)
_rx10 = _re_hoist.compile('<[^>]+>')

_FIG = _rx1
_KIND = _rx2
_SRC = _rx3
_ENT = _rx4


def _qattr(v):
    out, pos = [], 0
    for m in _ENT.finditer(v):
        out.append(v[pos:m.start()].replace("&", "&amp;"))
        out.append(m.group(0))
        pos = m.end()
    out.append(v[pos:].replace("&", "&amp;"))
    return "".join(out).replace('"', "&quot;").replace("<", "&lt;").replace(">", "&gt;")


_LO_PATH = _rx5


def add_ids(text, fmt, counters, legacy_ids=False):
    def rep(m):
        a = m.group(1)
        km = _KIND.search(a)
        kind = km.group(1) if km else "image"
        counters[kind] = counters.get(kind, 0) + 1
        if not km:
            a = ' data-kind="image"' + a
        if legacy_ids and fmt in ("doc", "xls", "ppt") and _LO_PATH.search(a):
            from . import figvlm as _fv
            if _fv.media.get() is not None:
                _pm = _LO_PATH.search(a)
                _fv.note_legacy_path(fmt, kind, counters[kind], _pm.group(0)[len('data-src="'):-1])
            a = _LO_PATH.sub("", a).rstrip()
        if _SRC.search(a) or (fmt == "pdf" and "data-bbox" in a):
            return "<figure%s>" % a
        return '<figure%s data-src="%s:%s/%d">' % (a.rstrip(), fmt, kind, counters[kind])
    return _FIG.sub(rep, text)


_DATA_SRC = re.compile(r'(\bdata-src=")data:[^"]*(?=")', re.I)
_FIG_ANY = re.compile(r"<figure\b([^<>]*)>", re.I)
INLINE = frozenset(("html", "md", "epub", "eml", "msg"))


def short_sources(text, fmt, counters=None):
    if 'data-src="data:' not in text:
        return text
    n = {} if counters is None else counters

    def rep(m):
        a = m.group(1)
        km = _KIND.search(a)
        kind = km.group(1) if km else "image"
        n[kind] = n.get(kind, 0) + 1
        return "<figure%s>" % _DATA_SRC.sub(lambda d: "%s%s:%s/%d" % (d.group(1), fmt, kind, n[kind]), a)
    return _FIG_ANY.sub(rep, text)


_CODE_SPAN = r"(?P<cs>(?<!\\)(`+)(?!`)(?:[^\n]|\n(?![ \t]*\n)){1,300}?(?<!`)\2(?!`))"
_IMG_MD = (r"(?P<md>!\[(?P<malt>(?:[^\[\]\\]|\\.|\[[^\]]{0,200}\]){0,600})\]"
           r"(?:\(\s*(?P<mdest><[^>\n]*>|[^\s()]*(?:\([^\s()]*\)[^\s()]*)*)"
           r"(?:\s+(?:\"[^\"]*\"|'[^']*'|\([^)]*\)))?\s*\)|\[(?P<mref>[^\]]*)\]))")
_FIG_RAW = r"(?P<fg><figure\b(?P<fattr>[^<>]{0,2000})>(?P<finner>(?:(?!</figure>|<figure\b).){0,3000})</figure>)"
_IMG_HTML = r"(?P<im><img\b(?P<iattr>[^<>]{0,1500}?)/?>)"
_MASTER = re.compile(_CODE_SPAN + "|" + _FIG_RAW + "|" + _IMG_MD + "|" + _IMG_HTML, re.S | re.I)
_ATTR = lambda name: re.compile(r"\b%s\s*=\s*(?:\"([^\"]*)\"|'([^']*)'|([^\s\"'>]+))" % name, re.I)  # noqa: E731
_A_SRC, _A_ALT, _A_DS = _ATTR("src"), _ATTR("alt"), _ATTR("data-src")
_REFDEF = _rx6
_FENCE = _rx7


# in a Markdown file: comments, <pre>/<script>/<style>/<textarea> blocks and escaped characters stay as written
_MASTER_MD = re.compile(r"(?P<cs>(?<!\\)(`+)(?!`)(?:[^\n]|\n(?![ \t]*\n)){1,300}?(?<!`)\2(?!`))|(?P<raw><!--.*?-->|<(pre|script|style|textarea)\b[^<>]*>.*?</\4\s*>|\\[\\!<`])|"
                        + _FIG_RAW + "|" + _IMG_MD + "|" + _IMG_HTML, re.S | re.I)


def _av(rx, attrs):
    m = rx.search(attrs or "")
    if not m:
        return None
    return next((g for g in m.groups() if g is not None), None)


def route_md_image(src, alt):
    return None


def _figure(src, alt):
    route_md_image(src, alt)
    s = ' data-src="%s"' % _qattr(src) if src else ""
    return '<figure data-kind="image"%s>%s</figure>' % (s, _rx8.sub(" ", alt or "").strip())


def md_figures(md, master=_MASTER):
    low = md.lower()
    if "![" not in md and "<img" not in low and "<figure" not in low:
        return md
    refs = {m.group(1).strip().lower(): m.group(2) for m in _REFDEF.finditer(md)}

    def rep(m):
        if m.group("cs") or m.groupdict().get("raw"):
            return m.group(0)
        if m.group("fg"):
            attr = m.group("fattr") or ""
            if _KIND.search(attr):
                return m.group(0)
            inner = m.group("finner")
            im = _rx9.search(inner)
            src = _av(_A_SRC, im.group(1)) if im else _av(_A_DS, attr)
            alt = _rx8.sub(" ", _rx10.sub(" ", inner)).strip()
            return _figure(src, alt)
        if m.group("md"):
            dest = m.group("mdest")
            if dest is None:
                ref = (m.group("mref") or m.group("malt") or "").strip().lower()
                dest = refs.get(ref)
                if dest is None:
                    return m.group(0)
            elif dest.startswith("<") and dest.endswith(">"):
                dest = dest[1:-1]
            return _figure(dest, m.group("malt"))
        if m.group("im"):
            at = m.group("iattr")
            return _figure(_av(_A_SRC, at), _av(_A_ALT, at) or "")
        return m.group(0)

    out, buf, fence = [], [], None
    for line in md.split("\n"):
        fm = _FENCE.match(line)
        if fence is None and fm:
            out.append(master.sub(rep, "\n".join(buf)) if buf else None)
            buf = []
            fence = fm.group(1)[0] * len(fm.group(1))
            out.append(line)
            continue
        if fence is not None:
            out.append(line)
            if fm and fm.group(1).startswith(fence) and line.strip() == fm.group(1):
                fence = None
            continue
        buf.append(line)
    if buf:
        out.append(master.sub(rep, "\n".join(buf)))
    return "\n".join(x for x in _join(out))


def _join(parts):
    return [p for p in parts if p is not None]


def md_standard(md, fmt="md"):
    text = md_figures(md, _MASTER_MD if fmt == "md" else _MASTER)
    return _ids_outside_code(text, fmt)


def _ids_outside_code(text, fmt):
    counters, out, fence, buf = {}, [], None, []

    def flush():
        if buf:
            out.append(add_ids("\n".join(buf), fmt, counters))
            buf.clear()
    for line in text.split("\n"):
        fm = _FENCE.match(line)
        if fence is None and fm:
            flush()
            fence = fm.group(1)[0] * len(fm.group(1))
            out.append(line)
            continue
        if fence is not None:
            out.append(line)
            if fm and fm.group(1).startswith(fence) and line.strip() == fm.group(1):
                fence = None
            continue
        buf.append(line)
    flush()
    return "\n".join(out)
