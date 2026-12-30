"""Estimates font weight from font descriptors."""
import re

from pdfminer.pdftypes import resolve1
from pdfminer.psparser import PSLiteral

NAME_WEIGHTS = [
    (re.compile(r'(thin|hairline)', re.I), 100), (re.compile(r'(extralight|ultralight)', re.I), 200),
    (re.compile(r'light', re.I), 300), (re.compile(r'(extrabold|ultrabold|heavy|black)', re.I), 850),
    (re.compile(r'(semibold|demibold|demi|medi(?!um))', re.I), 600), (re.compile(r'bold|[-,_ ](bd|b)$', re.I), 700),
    (re.compile(r'medium', re.I), 500),
]


def _name(x):
    x = resolve1(x)
    if isinstance(x, PSLiteral):
        x = x.name
    if isinstance(x, bytes):
        x = x.decode('latin-1', 'replace')
    return str(x) if x is not None else ''


ABBR_WEIGHTS = {
    'th': 100, 't': 100, 'thin': 100, 'el': 200, 'exlt': 200, 'xlt': 200, 'ul': 200,
    'l': 300, 'lt': 300, 'light': 300, 'dl': 300,
    'r': 400, 'rg': 400, 'reg': 400, 'regu': 400, 'regular': 400, 'roman': 400, 'rm': 400, 'bk': 400, 'book': 400, 'normal': 400,
    'm': 500, 'md': 500, 'med': 500, 'medium': 500,
    'sm': 600, 'sb': 600, 'smbd': 600, 'semibold': 600, 'demibold': 600, 'demi': 600, 'medi': 600,
    'b': 700, 'bd': 700, 'bold': 700, 'bx': 700,
    'eb': 800, 'exbd': 800, 'xbd': 800, 'extrabold': 800, 'ultrabold': 800, 'hv': 850, 'heavy': 850, 'black': 850, 'blk': 850,
}
_FOUNDRY = re.compile(r'^[A-Z]{6}\+')
_TAIL = re.compile(r'(OTF|TTF|PS|MT|Std|Pro|CID|Identity-?H|Identity)+$', re.I)
_CM_BOLD = re.compile(r'^(CM(BX|B|MIB|BSY|BXTI|SSBX)|(LM|SF)\w*?(BX|BOLD))\d*$', re.I)


def name_style(fontname):
    n = _FOUNDRY.sub('', fontname or '')
    n = re.sub(r'[\x80-\uffff]', '', n)
    for rx, w in NAME_WEIGHTS:
        if rx.search(n):
            return w
    if _CM_BOLD.match(n.split('-')[0]):
        return 700
    base = _TAIL.sub('', n)
    tok = re.split(r'[-,_ ]', base)[-1] if re.search(r'[-,_ ]', base) else ''
    cands = []
    if tok:
        cands.append(re.sub(r'^[a-z](?=[A-Z])', '', tok))
    m = re.search(r'(?<=[a-z])(EB|EL|[BLRT])$', base)
    if not m:
        m = re.search(r'(?:OTF|TTF)(EB|EL|[BLRT])$', n)
    if m:
        cands.append(m.group(1))
    for c in cands:
        w = ABBR_WEIGHTS.get(c.lower())
        if w is not None:
            return w
    return None


_NW = {}


def name_weight(fontname):
    if type(fontname) is str:
        r = _NW.get(fontname)
        if r is not None:
            return r
    w = name_style(fontname)
    r = 400 if w is None else w
    if type(fontname) is str and len(_NW) < 5000:
        _NW[fontname] = r
    return r


def _desc_weight(fd):
    fd = resolve1(fd)
    if not isinstance(fd, dict):
        return None
    w = resolve1(fd.get('FontWeight'))
    if isinstance(w, (int, float)) and 100 <= w <= 1000:
        return float(w)
    flags = resolve1(fd.get('Flags')) or 0
    if isinstance(flags, int) and flags & (1 << 18):
        return 700.0
    return None


STEMV_BOLD = 120


def _desc_stemv(fd):
    fd = resolve1(fd)
    if not isinstance(fd, dict):
        return None
    v = resolve1(fd.get('StemV'))
    return float(v) if isinstance(v, (int, float)) and v > 0 else None


def _is_italic(fd):
    fd = resolve1(fd)
    return isinstance(fd, dict) and bool(resolve1(fd.get('Flags')) or 0) & (1 << 6)


_STEM_ON = []


def _stem_on():
    if not _STEM_ON:
        try:
            from ... import structure as _st
            _STEM_ON.append(_st.hconv({}, 'pdfstemv'))
        except Exception:  # noqa: BLE001
            _STEM_ON.append(True)
    return _STEM_ON[0]


def _stem_guess(fd, sv):
    bb = resolve1(resolve1(fd).get('FontBBox'))
    try:
        w = float(resolve1(bb[2])) - float(resolve1(bb[0]))
    except Exception:  # noqa: BLE001
        return False
    return w > 0 and abs(sv - 0.15 * w) <= 1.0


def page_font_weights(pg):
    out = {}
    stem = []
    try:
        res = resolve1(pg.page_obj.resources) or {}
        fonts = resolve1(res.get('Font')) or {}
        todo = [fonts]
        xo = resolve1(res.get('XObject')) or {}
        for v in xo.values():
            try:
                st = resolve1(v)
                r = resolve1(st.attrs.get('Resources')) if hasattr(st, 'attrs') else None
                if r and resolve1(r.get('Font')):
                    todo.append(resolve1(r.get('Font')))
            except Exception:
                pass
        for fdict in todo:
            for _, ref in fdict.items():
                f = resolve1(ref)
                if not isinstance(f, dict):
                    continue
                base = _name(f.get('BaseFont'))
                w = None
                fd = f.get('FontDescriptor')
                if fd is None and f.get('DescendantFonts'):
                    df = resolve1(f.get('DescendantFonts'))
                    if df:
                        fd = resolve1(df[0]).get('FontDescriptor')
                if fd is not None:
                    w = _desc_weight(fd)
                nw = name_style(base)
                if nw is None and w is None and fd is not None:
                    sv = _desc_stemv(fd)
                    if sv is not None and sv >= STEMV_BOLD and not _is_italic(fd) and not (_stem_on() and _stem_guess(fd, sv)):
                        w = 700.0
                        stem.append(base)
                out[base] = float(nw) if nw is not None else (w if w is not None else 400.0)
    except Exception:
        pass
    if stem and _stem_on():
        clean = {b: _FOUNDRY.sub('', b) for b in out}
        for b in stem:
            if any(o != b and len(clean[o]) > len(clean[b]) and clean[o].startswith(clean[b]) and (name_style(o) or 0) >= 600 for o in out):
                out[b] = 400.0
    return out
