"""Reader for XLSX files."""
import datetime
import os
import re
import zipfile
from decimal import Context as _Context

from .. import zipsalv

from ..xmlutil import adict, attr, child, children, desc, ln, parse_xml, rels, rid
from .hwpx import _clean
from . import numfmt as _nf
from . import sheetfmt as _sf
from . import sheetjoin as _sj
from . import sheetsect as _ss
from ..structure import hconv as _structure_hconv  # noqa: E402
import re as _re_hoist
_rx1 = _re_hoist.compile('([A-Z]+)(\\d+)')
_rx2 = _re_hoist.compile('"[^"]*"|\\[[^\\]]*\\]|\\\\.')
_rx3 = _re_hoist.compile('[ymdhs]', 2)
_rx4 = _re_hoist.compile('[0#?]')
_rx5 = _re_hoist.compile('\\[[^\\]]*\\]')
_rx6 = _re_hoist.compile('"([^"]*)"')
_rx7 = _re_hoist.compile('AM/PM|A/P', 2)
_rx8 = _re_hoist.compile('y+|m+|d+|h+|s+|\\x00|.', 2)
_rx9 = _re_hoist.compile('"([^"]*)"|\\\\(.)|_(.)|\\*(.)|\\[(\\$[^\\]-]*)[^\\]]*\\]|\\[[^\\]]*\\]|([0#?])|(.)', 16)
_rx10 = _re_hoist.compile('\\[[<>=]')
_rx11 = _re_hoist.compile('"[^"]*"|\\\\.')
_rx12 = _re_hoist.compile('[Ee][+-]')
_rx13 = _re_hoist.compile('"[^"]*"|\\\\.|\\[[^\\]]*\\]|_.')
_rx14 = _re_hoist.compile('[A-Za-z]')
_rx15 = _re_hoist.compile('"[^"]*"|\\\\.|_.|\\*.|\\[[^\\]]*\\]')
_rx16 = _re_hoist.compile('[0#]')
_rx17 = _re_hoist.compile('"[^"]*"|\\[[^\\]]*\\]|\\\\.|_.|\\*.')
_rx18 = _re_hoist.compile('\\.([0#?]+)')
_rx19 = _re_hoist.compile('\\[\\$([^\\]-]+)')
_rx20 = _re_hoist.compile('^\\s*(?:[\\u203b*\\u2020\\u2021\\uff0a\\u00b9\\u00b2\\u00b3\\u2074-\\u2079]|\\(?\\d{1,2}[.)]\\s|\\([\\da-z\\uac00-\\ud7a3]{1,2}\\)\\s|\\u00a0?\\uc8fc\\s*\\d{0,2}\\s*[):\\]]|\\[\\uc8fc\\d{0,2}\\]|[-\\u2013\\u2022\\u00b7\\u25cb\\u25cf\\u3147\\u25aa]\\s|(?:Notes?|NOTES?|Sources?|SOURCES?|\\ucd9c\\ucc98|\\uc790\\ub8cc|\\ube44\\uace0|\\ucc38\\uace0)\\s*[:\\uff1a.]|[a-z]\\)\\s)')
_rx21 = _re_hoist.compile('^(?:\\d{1,2}|[\\u203b*\\u2020\\u2021\\uff0a]+|\\(\\d{1,2}\\)|\\d\\)|[a-zA-Z]|[\\uac00-\\ud7a3]|\\uc8fc\\s*\\d{0,2}|[\\u2460-\\u2473\\u00b9\\u00b2\\u00b3])[.)]?$')
_rx22 = _re_hoist.compile('^(?:[\\u2460-\\u2473\\u203b\\u25b7\\u25b6\\u00b7\\u2022\\u25cb\\u25cf*-]\\s*|\\(?\\d{1,2}[.)]\\s)')
_rx23 = _re_hoist.compile('[a-zA-Z\\uac00-\\ud7a3]')
_rx24 = _re_hoist.compile('\\d{1,3}(?:,\\d{3})+|\\d+\\.\\d+|\\d\\s*%|[$\\u20a9\\u00a3\\u20ac\\uffe6\\xa5]\\s*\\d|\\d\\s*(?:\\uc6d0|USD|KRW)\\b')
_rx25 = _re_hoist.compile('^\\d{1,2}\\.\\s*\\S')
_rx26 = _re_hoist.compile('^[(\\[\\uff08]\\s*(?:\\ub2e8\\s*\\uc704|unit|units|currency)', 2)
_rx27 = _re_hoist.compile('^(?:sheet|worksheet|ark|blad|feuil|feuille|hoja|tabelle|folha|planilha|foglio|\\ud45c|\\uc2dc\\ud2b8|\\u30b7\\u30fc\\u30c8|\\u5de5\\u4f5c\\u8868|table|tab|page)\\s*\\d+(?:\\s*\\(\\d+\\))?$', 2)
_rx28 = _re_hoist.compile('^(?:list|h\\u00e1rok|harok|\\u043b\\u0438\\u0441\\u0442|\\u0430\\u0440\\u043a\\u0443\\u0448|arkusz|munkalap|sayfa|taulukko|taul|foaie|\\u03c6\\u03cd\\u03bb\\u03bb\\u03bf|\\u03c6\\u03c5\\u03bb\\u03bb\\u03bf|lembar|trang|\\u0648\\u0631\\u0642\\u0629)\\s*\\d+(?:\\s*\\(\\d+\\))?$', 2)
_rx29 = _re_hoist.compile('^[\\s(]*[-+−]?[\\d.,]+\\s*[%)]{0,2}\\s*$')
_rx30 = _re_hoist.compile('\\s+')
_rx31 = _re_hoist.compile('^[\\u25a0\\u25a1\\u25a3\\u25c6\\u25c7\\u25c8\\u2756]\\s*\\S')
_rx32 = _re_hoist.compile('^(?:[\\u2160-\\u216b]|[IVX]{1,4}(?=[.)\\-\\s]))\\s*[-.)\\u2013]?\\s*(\\d{1,2}\\s*[.)])?\\s*\\S')
_rx33 = _re_hoist.compile('^\\d{1,2}\\s*[.\\-]\\s*\\d{1,2}\\s*[.)]?\\s*\\S')
_rx34 = _re_hoist.compile('^\\d{1,2}\\s*[.)]\\s*\\S')
_rx35 = _re_hoist.compile('^(?:[\\uac00-\\ud7a3]|[a-zA-Z])\\s*[.)]\\s*\\S|^\\(\\s*(?:\\d{1,2}|[\\uac00-\\ud7a3]|[a-zA-Z])\\s*\\)\\s+\\S|^[\\u2460-\\u2473]')
_rx36 = _re_hoist.compile('^\\[\\s*(?:\\ud45c|\\uadf8\\ub9bc|Table|Figure)[^\\]]*\\]')
_rx37 = _re_hoist.compile('[:\\uff1a]\\s*\\S')
_rx38 = _re_hoist.compile('^\\s*(?:[\\u203b*\\u2020\\u2021\\uff0a]|\\u00a0?\\uc8fc\\s*\\d{0,2}\\s*[):\\]]|(?:Notes?|Sources?|\\ucd9c\\ucc98|\\ube44\\uace0|\\ucc38\\uace0)\\s*[:\\uff1a.])', 2)
_rx39 = _re_hoist.compile('[.:;,]\\s*$')
_rx40 = _re_hoist.compile('-?\\d+\\.\\d{7,}')
_rx41 = _re_hoist.compile('\\W+')

BUILTIN_FMT = {0: "General", 1: "0", 2: "0.00", 3: "#,##0", 4: "#,##0.00", 9: "0%", 10: "0.00%", 11: "0.00E+00",
               12: "# ?/?", 13: "# ??/??", 14: "yyyy-mm-dd", 15: "d-mmm-yy", 16: "d-mmm", 17: "mmm-yy",
               18: "h:mm AM/PM", 19: "h:mm:ss AM/PM", 20: "h:mm", 21: "h:mm:ss", 22: "yyyy-mm-dd h:mm", 37: "#,##0 ;(#,##0)",
               38: "#,##0 ;[Red](#,##0)", 39: "#,##0.00;(#,##0.00)", 40: "#,##0.00;[Red](#,##0.00)", 45: "mm:ss",
               46: "[h]:mm:ss", 47: "mm:ss.0", 48: "##0.0E+0", 49: "@"}


_hcv_ = _structure_hconv  # noqa: E402


_CELL_REF = _rx1
_COL_CACHE = {}


def col_index(ref):
    m = _CELL_REF.match(ref or "")
    if not m:
        return None, None
    letters = m.group(1)
    c = _COL_CACHE.get(letters)
    if c is None:
        c = 0
        for ch in letters:
            c = c * 26 + ord(ch) - 64
        _COL_CACHE[letters] = c
    return int(m.group(2)) - 1, c - 1


from .. import _nat as _NAT  # noqa: E402

if _NAT.engine is not None and "reader" not in _NAT.OFF and hasattr(_NAT.engine, "bind_col_index"):
    try:
        col_index = _NAT.engine.bind_col_index(col_index)
    except Exception:  # noqa: BLE001
        pass


_DATE_FMT_CACHE = {}


def is_date_fmt(f):
    if _structure_hconv(None, "sheetshow"):
        return _nf.is_date(f)
    r = _DATE_FMT_CACHE.get(f)
    if r is None:
        f2 = _rx2.sub("", f or "")
        r = bool(_rx3.search(f2)) and not _rx4.search(f2.replace("0.0", ""))
        if not r and "aaa" in f2.lower() and _structure_hconv(None, "sheetfmt2") and not _rx4.search(f2):
            r = _sf.has_weekday(f)
        elif not r and "[" in (f or "") and _structure_hconv(None, "sheetfmt2"):
            r = _sf._ELAP.search(f) is not None
        if len(_DATE_FMT_CACHE) > 4096:
            _DATE_FMT_CACHE.clear()
        _DATE_FMT_CACHE[f] = r
    return r


def excel_date(d, f):
    if _structure_hconv(None, "sheetfmt2"):
        return _excel_date2(d, f)
    f = _rx5.sub("", f)
    f = _rx6.sub(lambda m: m.group(1), f).replace("\\", "")
    ampm = bool(_rx7.search(f))
    f = _rx7.sub("\x00", f)
    toks = _rx8.findall(f)
    out = []
    for i, t in enumerate(toks):
        lt = t.lower()
        if lt.startswith("y"):
            out.append(d.strftime("%Y") if len(t) > 2 else d.strftime("%y"))
        elif lt.startswith("m"):
            prev = next((x.lower() for x in reversed(toks[:i]) if x.strip() and x not in ":/-. "), "")
            nxt = next((x.lower() for x in toks[i + 1:] if x.strip() and x not in ":/-. "), "")
            minute = len(t) <= 2 and (prev.startswith("h") or nxt.startswith("s"))
            if minute:
                out.append("%02d" % d.minute if len(t) == 2 else str(d.minute))
            elif len(t) >= 4:
                out.append(d.strftime("%B"))
            elif len(t) == 3:
                out.append(d.strftime("%b"))
            else:
                out.append("%02d" % d.month if len(t) == 2 else str(d.month))
        elif lt.startswith("d"):
            out.append(d.strftime("%A") if len(t) >= 4 else d.strftime("%a") if len(t) == 3 else
                       ("%02d" % d.day if len(t) == 2 else str(d.day)))
        elif lt.startswith("h"):
            h = d.hour % 12 or 12 if ampm else d.hour
            out.append("%02d" % h if len(t) >= 2 else str(h))
        elif lt.startswith("s"):
            out.append("%02d" % d.second if len(t) >= 2 else str(d.second))
        elif t == "\x00":
            out.append("AM" if d.hour < 12 else "PM")
        else:
            out.append(t)
    return "".join(out).strip()


_DTOK = re.compile(r'"([^"]*)"|\\(.)|\[[^\]]*\]|_.|\*.|(AM/PM|A/P)|(y+|m+|d+|h+|s+)|(0+)|(.)', re.I | re.S)


def _excel_date2(d, f):
    f = _sf.weekday(f, d) or f
    toks = [m.groups() for m in _DTOK.finditer(f)]
    codes = [(i, t[3].lower()) for i, t in enumerate(toks) if t[3]]
    ampm = any(t[2] for t in toks)
    out = []
    for i, (q, e, ap, code, zero, ch) in enumerate(toks):
        if q is not None or e is not None:
            out.append(q if q is not None else e)
        elif ap:
            out.append(("AM" if d.hour < 12 else "PM") if len(ap) > 3 else ("A" if d.hour < 12 else "P"))
        elif code:
            c, n = code.lower(), len(code)
            if c[0] == "y":
                out.append(d.strftime("%Y") if n > 2 else d.strftime("%y"))
            elif c[0] == "m":
                k = codes.index((i, c))
                if n <= 2 and (k and codes[k - 1][1][0] == "h" or k + 1 < len(codes) and codes[k + 1][1][0] == "s"):
                    out.append("%02d" % d.minute if n == 2 else str(d.minute))
                else:
                    out.append(d.strftime("%B")[0] if n == 5 else d.strftime("%B") if n >= 4 else d.strftime("%b") if n == 3 else "%02d" % d.month if n == 2 else str(d.month))
            elif c[0] == "d":
                out.append(d.strftime("%A") if n >= 4 else d.strftime("%a") if n == 3 else "%02d" % d.day if n == 2 else str(d.day))
            elif c[0] == "h":
                h = d.hour % 12 or 12 if ampm else d.hour
                out.append("%02d" % h if n >= 2 else str(h))
            else:
                out.append("%02d" % d.second if n >= 2 else str(d.second))
        elif zero:
            out.append(zero)
        elif ch is not None:
            out.append(ch)
    return "".join(out).strip()


_SECT_CACHE = {}


def _fmt_sections(f):
    r = _SECT_CACHE.get(f)
    if r is None:
        r = _fmt_sections0(f)
        if len(_SECT_CACHE) > 4096:
            _SECT_CACHE.clear()
        _SECT_CACHE[f] = tuple(r)
        return r
    return list(r)


def _fmt_sections0(f):
    out, cur, q, i = [], "", False, 0
    while i < len(f):
        ch = f[i]
        if ch == '"':
            q = not q
        elif ch == "\\" and not q and i + 1 < len(f):
            cur += ch + f[i + 1]
            i += 2
            continue
        if ch == ";" and not q:
            out.append(cur)
            cur = ""
        else:
            cur += ch
        i += 1
    out.append(cur)
    return out


_FMT_TOK = _rx9


_SEC_TOKS = {}


def _sec_toks(sec):
    if _rx10.search(sec) or "/" in _rx11.sub("", sec) or _rx12.search(sec) or _rx14.search(_rx13.sub("", sec)):
        return None
    toks = []
    for m in _FMT_TOK.finditer(sec):
        q, e, u, st, cu, ph, other = m.groups()
        if q is not None:
            toks.append(("l", q))
        elif e is not None:
            toks.append(("l", e))
        elif u is not None or st is not None:
            continue
        elif cu is not None:
            toks.append(("l", cu[1:]))
        elif ph is not None:
            toks.append(("p", ph))
        elif other is not None:
            toks.append(("d" if other == "." else "c" if other == "," else "%" if other == "%" else "l", other))
    if not any(t == "p" for t, _ in toks):
        return None
    return toks


def _raised_run(t):
    x = desc(child(t.getparent(), "rPr"), "vertAlign") if ln(t.getparent()) == "r" and child(t.getparent(), "rPr") is not None else None
    return _sf.raised(t.text or "") if x is not None and attr(x, "val") == "superscript" else t.text or ""


_WIDE = _Context(prec=400)


def fmt_number2(v, f, date1904=False):
    from decimal import Decimal, ROUND_HALF_UP
    try:
        x = float(v)
    except (TypeError, ValueError):
        return None
    secs = _fmt_sections(f or "General")
    if len(secs) == 1 or x >= 0:
        sec, neg = secs[0], x < 0 and len(secs) == 1
    elif x < 0:
        sec, neg = secs[1], False
    if x == 0 and len(secs) >= 3 and _rx16.search(_rx15.sub("", secs[2])):
        sec = secs[2]
    elif x == 0 and len(secs) >= 3:
        _hz = _structure_hconv
        if _hz(None, "fmtzero") and not _rx4.search(_rx15.sub("", secs[2])):
            lit = "".join((m.group(1) if m.group(1) is not None else m.group(2)) for m in _FMT_TOK.finditer(secs[2]) if m.group(1) is not None or m.group(2) is not None)
            if lit.strip():
                return lit.strip()
    toks = _SEC_TOKS.get(sec, 0)
    if toks == 0:
        toks = _sec_toks(sec)
        if len(_SEC_TOKS) < 4096:
            _SEC_TOKS[sec] = toks
    if toks is None:
        return None
    pct = any(t == "%" for t, _ in toks)
    ax = _sf.exact(abs(x)) * (100 if pct else 1)
    pidx = [i for i, (t, _) in enumerate(toks) if t == "p"]
    first, last = pidx[0], pidx[-1]
    dot = next((i for i in range(first, last + 1) if toks[i][0] == "d"), None)
    ints = [i for i in pidx if dot is None or i < dot]
    decs = [i for i in pidx if dot is not None and i > dot]
    if any(toks[i][0] == "c" for i in range(last + 1, len(toks)) if i == last + 1):
        return None
    comma = any(toks[i][0] == "c" for i in range(first, (dot if dot is not None else last) + 1))
    d = ax.quantize(Decimal(1).scaleb(-len(decs)), rounding=ROUND_HALF_UP, context=_WIDE)
    istr, _, dstr = ("{:f}".format(d)).partition(".")
    if dstr and len(decs):
        keep = len(dstr)
        while keep > 0 and toks[decs[keep - 1]][1] in "#?" and dstr[keep - 1] == "0":
            keep -= 1
        dstr = dstr[:keep]
    else:
        dstr = ""
    inter = any(toks[i][0] == "l" for i in range(first, (ints[-1] if ints else first) + 1))
    if inter and (dot is None) and not comma:
        digs = list(istr)
        out_i = {}
        for i in reversed(ints):
            if digs:
                out_i[i] = digs.pop()
            else:
                out_i[i] = "0" if toks[i][1] == "0" else (" " if toks[i][1] == "?" else "")
        if digs:
            out_i[ints[0]] = "".join(digs) + out_i[ints[0]]
        body = "".join(out_i[i] if toks[i][0] == "p" else toks[i][1] if toks[i][0] == "l" else "" for i in range(len(toks)) if i in out_i or toks[i][0] in ("l",))
        res = []
        for i, (t, c) in enumerate(toks):
            if t == "p":
                res.append(out_i.get(i, ""))
            elif t == "l":
                res.append(c)
            elif t == "%":
                res.append("%")
        r = "".join(res)
        return ("-" if neg else "") + r
    mn = sum(1 for i in ints if toks[i][1] == "0")
    istr = istr.lstrip("0") or ""
    istr = istr.rjust(mn, "0")
    if comma and istr:
        istr = "{:,}".format(int(istr))
    elif not istr and not dstr:
        istr = "0"
    res = []
    seen_int = False
    for i, (t, c) in enumerate(toks):
        if t == "p":
            if dot is not None and i > dot:
                continue
            if not seen_int:
                res.append(istr)
                seen_int = True
        elif t == "d":
            if dstr:
                res.append("." + dstr)
        elif t == "c":
            continue
        elif t == "l":
            res.append(c)
        elif t == "%":
            res.append("%")
    return ("-" if neg else "") + "".join(res).replace("\x00", "")


def fmt_number(v, f, date1904=False):
    try:
        x = float(v)
    except (TypeError, ValueError):
        return v or ""
    if x != x or x in (float("inf"), float("-inf")):
        return "#NUM!"
    _hc2 = _structure_hconv
    if _hc2(None, "sheetshow"):
        return _nf.show(x, f, date1904)
    if f and f not in ("General", "GENERAL", "@") and _hc2(None, "sheetfmt2"):
        r2 = _sf.extra(v, x, f, _fmt_sections(f), lambda a, b: fmt_number(a, b, date1904))
        if r2 is not None:
            return r2
    if _hc2(None, "fmtsect") and f and f not in ("General", "GENERAL", "@") and not is_date_fmt(_fmt_sections(f)[0] if x >= 0 or len(_fmt_sections(f)) < 2 else _fmt_sections(f)[1]):
        r2 = fmt_number2(v, f, date1904)
        if r2 is not None:
            return r2
    f = (f or "General").split(";")[0] if x >= 0 or ";" not in (f or "") else (f or "").split(";")[1]
    if f in ("General", "@", ""):
        if x == int(x) and abs(x) < 1e15:
            return str(int(x))
        return ("%.10g" % x).replace("e", "E")
    if is_date_fmt(f):
        base = datetime.datetime(1904, 1, 1) if date1904 else datetime.datetime(1899, 12, 30)
        try:
            d = base + datetime.timedelta(days=x)
        except OverflowError:
            return str(v)
        return excel_date(d, f)
    pct = "%" in f
    if pct:
        x *= 100
    core = _rx17.sub("", f)
    dec = 0
    m = _rx18.search(core)
    if m:
        dec = len(m.group(1))
    if "E+" in core.upper():
        s = ("%." + str(dec) + "E") % x
    else:
        s = ("{:,.%df}" % dec).format(abs(x)) if "," in core else ("{:.%df}" % dec).format(abs(x))
        if x < 0:
            s = "-" + s
    _hcv = _structure_hconv
    _esc = _hcv(None, "fmtesc")
    _lit = r'"([^"]*)"|\\(.)' if _esc else r'"([^"]*)"'
    _j = (lambda ms: "".join(a or b for a, b in ms)) if _esc else (lambda ms: "".join(ms))
    pre = _j(re.findall(_lit, f.split("0")[0] if "0" in f else ""))
    cur = _rx19.findall(f)
    if cur:
        pre = cur[0] + pre
    elif f.strip().startswith(("$", "£", "€", "₩", "¥")):
        pre = f.strip()[0] + pre
    suf = _j(re.findall(_lit, f.split("0")[-1])) if "0" in f else ""
    return pre + s + ("%" if pct else "") + suf


def _thin_ok(root, ra):
    hconv = _structure_hconv
    if not hconv(None, "olethin"):
        return False
    try:
        fp = desc(root, "sheetFormatPr")
        dflt = float(attr(fp, "defaultRowHeight", "15") or 15) if fp is not None else 15.0
        return float(ra.get("ht", "0") or 0) < 0.4 * dflt
    except ValueError:
        return False


def _rows_lxml(root, up=False):
    out = []
    for row in children(desc(root, "sheetData"), "row"):
        cs = []
        for c in children(row, "c"):
            ca = adict(c)
            v = child(c, "v")
            cs.append((ca, v.text if v is not None else None,
                       "".join(_raised_run(x) if up else x.text or "" for x in c.iter("{*}t")) if ca.get("t", "n") == "inlineStr" else None))
        out.append((adict(row), cs))
    return out


def spacer_rows(rowh, cells, dflt):
    hconv = _structure_hconv
    if not hconv(None, "spacerow"):
        return set()
    txt = {k[0] for k in cells}
    hs = sorted(h for r, h in rowh.items() if r in txt and h > 0)
    ref = hs[len(hs) // 2] if hs else dflt
    ref = min(ref, dflt) if ref and dflt and ref > dflt * 1.5 else ref
    return {r for r, h in rowh.items() if r not in txt and 0 < h < 0.55 * ref}


def squeeze_rows(gaps, cells, merges, bold, links, hidden_rows):
    gs = sorted(gaps)
    import bisect

    def sh(r):
        return r - bisect.bisect_left(gs, r)
    nc = {(sh(r), c): v for (r, c), v in cells.items()}
    nb = {(sh(r), c): v for (r, c), v in bold.items()}
    nl = {(sh(r), c): v for (r, c), v in links.items()}
    nm = [(sh(r0), c0, max(sh(r0), sh(r1) - (1 if r1 in gaps else 0)), c1) for (r0, c0, r1, c1) in merges]
    return nc, nm, nb, nl, {sh(r) for r in hidden_rows if r not in gaps}


_NOTE_LEAD = _rx20
_NOTE_MARK = _rx21


_LINE_MARK = _rx22


def note_tail(cells, used_rows, used_cols, page, bold, xls=False, any_one=False):
    if len(used_cols) < 3:
        return used_rows, []

    def kind(r):
        fc = [c for c in used_cols if (r, c) in cells]
        if len(fc) == 1:
            t = cells[(r, fc[0])][0].strip()
            if any_one:
                return ("one", t)
            if cells[(r, fc[0])][1] == "s" and not _NOTE_LEAD.match(t) and xls and _hcv_(None, "sheetnote2") and fc[0] == used_cols[0] \
                    and len(t) >= 20 and len(t.split()) >= 3:
                return ("one", t)
            return ("one", t) if _NOTE_LEAD.match(t) and cells[(r, fc[0])][1] == "s" else None
        if len(fc) == 2:
            a, b = cells[(r, fc[0])][0].strip(), cells[(r, fc[1])][0].strip()
            if _NOTE_MARK.match(a) and len(b) >= 12 and len(b) > len(a) and cells[(r, fc[1])][1] == "s":
                return ("two", a, b)
        return None
    ks = [kind(r) for r in used_rows]
    if not any_one and _hcv_(None, "notelabel"):
        _lab = False
        for i in range(len(ks)):
            if ks[i] and ks[i][0] == "one" and len(ks[i][1]) <= 12 and _NOTE_LEAD.match(ks[i][1]) and ks[i][1].rstrip().endswith((":", "：")):
                _lab = True
            elif _lab and ks[i] is None:
                fc = [c for c in used_cols if (used_rows[i], c) in cells]
                if len(fc) == 1 and fc[0] == used_cols[0] and cells[(used_rows[i], fc[0])][1] == "s":
                    t = cells[(used_rows[i], fc[0])][0].strip()
                    if len(t) >= 20 and len(t.split()) >= 3:
                        ks[i] = ("one", t)
                        continue
                _lab = False
            elif not ks[i]:
                _lab = False
    if sum(1 for k in ks if k) * 2 >= len(used_rows):
        return used_rows, []
    n = 0
    while n < len(ks) - 2 and ks[len(ks) - 1 - n]:
        n += 1
    if not n:
        return used_rows, []
    out = []
    for k in ks[len(ks) - n:]:
        if k[0] == "one":
            txt = k[1]
        else:
            m = k[1]
            txt = ("%s. %s" % (m, k[2])) if m.isdigit() or _rx23.fullmatch(m) else ("%s %s" % (m, k[2]))
        out.append({"t": "p", "text": txt, "role": "paragraph", "page": page, "style": {"bold": False}, "sheet_note": True})
    return used_rows[:len(used_rows) - n], out


_DATA_NUM = _rx24
_SEC_LABEL = _rx25


def wide_split(cells, merges, bold, rows, cols, multi=False, xg=False, sect=None):
    if len(cols) < 4:
        return [("t", rows)]
    mg = {(r0, c0): (r1, c1) for (r0, c0, r1, c1) in merges}
    brk = {}
    skip = set()
    top = 0
    for i, r in enumerate(rows):
        if r in skip:
            continue
        if i == 0:
            continue
        fc = [c for c in cols if (r, c) in cells]
        if len(fc) != 1:
            continue
        m = mg.get((r, fc[0]))
        if not m or (m[0] != r and not multi):
            continue
        if m[0] != r:
            cov = [x for x in rows if r < x <= m[0]]
            if any((x, c) in cells for x in cov for c in cols):
                continue
            skip.update(cov)
        span = sum(1 for c in cols if fc[0] <= c <= m[1])
        t = cells[(r, fc[0])][0].strip()
        if multi and i == len(rows) - 1 and m[0] == r and not any(_LINE_MARK.match(x.strip()) for x in t.split("\n")):
            continue
        if i == len(rows) - 1 and not multi:
            continue
        if xg and "\n" not in t and (m[0] != r or i == len(rows) - 1):
            _tt = _LINE_MARK.sub("", t, count=1) if not _SEC_LABEL.match(t) else t[t.index(".") + 1:]
            if _DATA_NUM.search(_tt):
                continue
            if _SEC_LABEL.match(t) and 0 < i < len(rows) - 1 \
                    and sum(1 for c in cols if (rows[i - 1], c) in cells) >= 2 and sum(1 for c in cols if (rows[i + 1], c) in cells) >= 2:
                continue
        if sect is not None and m[0] == r and 0 < i < len(rows) - 1 and span >= 0.9 * len(cols) and (
                _sj.section_row(rows[top:], i - top, cols, sect, cells, bold) or _sj.opens_series(r, rows[-1], cols, cells)):
            continue
        if span >= 0.9 * len(cols) and len(t) >= 12 and len(t.split()) >= 2:
            brk[r] = ((r, fc[0]), t)
            top = i + 1
    if not brk:
        return [("t", rows)]
    out, cur = [], []
    for r in rows:
        if r in skip:
            continue
        if r in brk:
            if cur:
                out.append(("t", cur))
                cur = []
            out.append(("p", brk[r]))
        else:
            cur.append(r)
    if cur:
        out.append(("t", cur))
    return out


_UNIT = _rx26


_DEFAULT_SHEET = _rx27


_LOC_SHEET = _rx28


def drop_blank_sheets(per, loc=False):
    if not _hcv_(None, "blanksheet"):
        return per
    def _dflt(t):
        return _DEFAULT_SHEET.match(t) is not None or (loc and _LOC_SHEET.match(t) is not None)
    blank = [len(bl) <= 1 and (not bl or _dflt(bl[0].get("text", "").strip())) for bl in per]
    if all(len(bl) <= 1 for bl in per):
        return per
    return [bl for bl, b in zip(per, blank) if not b]


def generic_sheet_title(per, from_xls=False):
    if not from_xls or not _hcv_(None, "sheetgeneric"):
        return per
    out = []
    for bl in per:
        if bl and bl[0].get("sheet_name") and _DEFAULT_SHEET.match(bl[0].get("text", "").strip()) is not None:
            rest = bl[1:]
            if rest and rest[0].get("t") == "p" and rest[0].get("sheet_title"):
                bl = [dict(rest[0], outline=1, sheet_name=True, role="paragraph", style={"bold": True})] + rest[1:]
        out.append(bl)
    return out


def shape_text(anchor, page):
    out = []
    fr = desc(anchor, "from")
    row0 = None
    if fr is not None:
        try:
            row0 = int(child(fr, "row").text)
        except (AttributeError, TypeError, ValueError):
            row0 = None

    def walk(el, skip=False):
        for x in el:
            if not isinstance(x.tag, str):
                continue
            n = ln(x)
            if n == "Fallback":
                continue
            if n == "txBody":
                for p in children(x, "p"):
                    t = ""
                    for r in p:
                        if ln(r) == "r":
                            t += "".join(y.text or "" for y in r if ln(y) == "t")
                        elif ln(r) == "br":
                            t += "\n"
                        elif ln(r) == "fld":
                            t += "".join(y.text or "" for y in r if ln(y) == "t")
                    t = _clean(t).strip()
                    if t:
                        out.append({"t": "p", "text": t, "role": "paragraph", "page": page, "style": {"bold": False},
                                    "row0": row0 if row0 is not None else 10 ** 9, "textbox": True})
            else:
                walk(x)
    walk(anchor)
    return out


def merge_bordered(boxes, bordered, max_cells=200000):
    if len(bordered) > max_cells:
        return boxes
    comp, cid = {}, 0
    for p in bordered:
        if p in comp:
            continue
        stack = [p]
        comp[p] = cid
        while stack:
            q = stack.pop()
            for n in ((q[0] + 1, q[1]), (q[0] - 1, q[1]), (q[0], q[1] + 1), (q[0], q[1] - 1)):
                if n in bordered and n not in comp:
                    comp[n] = cid
                    stack.append(n)
        cid += 1
    def ids(b):
        return {comp[(r, c)] for r in range(b[0], b[2] + 1) for c in range(b[1], b[3] + 1) if (r, c) in comp}
    boxes = [list(b) for b in boxes]
    changed = True
    while changed:
        changed = False
        bid = [ids(b) for b in boxes]
        for i in range(len(boxes)):
            for j in range(i + 1, len(boxes)):
                a, b = boxes[i], boxes[j]
                ov = min(a[3], b[3]) - max(a[1], b[1]) + 1
                narrow = min(a[3] - a[1], b[3] - b[1]) + 1
                stacked = (a[2] < b[0] or b[2] < a[0]) and ov >= 0.5 * narrow
                if bid[i] and bid[i] & bid[j] and stacked:
                    boxes[i] = [min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3])]
                    del boxes[j]
                    changed = True
                    break
            if changed:
                break
    return boxes


def _ruled_box(b, occupied, sides):
    r0, c0, r1, c1 = b
    if r1 - r0 > 2:
        return False
    cols = [c for c in range(c0, c1 + 1) if any((r, c) in occupied for r in range(r0, r1 + 1))]
    for r in range(r0, r1 + 1):
        if not (sides.get((r, c0), (0,) * 4)[0] and sides.get((r, c1), (0,) * 4)[1]):
            return False
    return all(sides.get((r0, c), (0,) * 4)[2] and sides.get((r1, c), (0,) * 4)[3] for c in cols)


def _own_box(a, b, occupied, sides, boxes=()):
    if b[0] <= a[2] + 1 or a[2] - a[0] < 1 or b[2] - b[0] != 1 or not _ruled_box(b, occupied, sides):
        return False
    if any(x is not b and x[0] <= b[2] and x[2] >= b[0] for x in boxes):
        return False
    if not all(any(str(occupied[(r, c)][0]).strip() for c in range(b[1], b[3] + 1) if (r, c) in occupied) for r in (b[0], b[2])):
        return False
    return not any((r, c) in sides for r in range(a[2] + 1, b[0]) for c in range(b[1], b[3] + 1))


def _isolated(boxes, i, j):
    a, b = boxes[i], boxes[j]
    r0, r1 = min(a[0], b[0]), max(a[2], b[2])
    c0, c1 = min(a[1], b[1]), max(a[3], b[3])
    for k, x in enumerate(boxes):
        if k in (i, j) or x[2] < r0 or x[0] > r1:
            continue
        if x[3] >= c0 - 5 and x[1] <= c1 + 5:
            return False
    return True


def merge_sparse_columns(boxes, occupied, pair=False, rb=None, cells=None, bordered=()):
    seen = {}

    def info(b):
        k = tuple(b)
        if k not in seen:
            seen[k] = _info(b)
        return seen[k]

    def _info(b):
        r0, c0, r1, c1 = b
        if (r1 - r0 + 1) * (c1 - c0 + 1) > 200000:
            return None
        rows = {r for r in range(r0, r1 + 1) if any((r, c) in occupied for c in range(c0, c1 + 1))}
        cols = {c for c in range(c0, c1 + 1) if any((r, c) in occupied for r in range(r0, r1 + 1))}
        return rows, cols
    changed = True
    while changed:
        changed = False
        boxes.sort(key=lambda b: (b[1], b[0]))
        for i in range(len(boxes)):
            for j in range(len(boxes)):
                if i == j:
                    continue
                a, b = boxes[i], boxes[j]
                gap = b[1] - a[3] - 1
                if not 1 <= gap <= 4:
                    continue
                ia, ib = info(a), info(b)
                if ia is None or ib is None:
                    continue
                if len(ia[1]) > 1 and len(ib[1]) > 1:
                    continue
                small = min(len(ia[0]), len(ib[0]))
                if (pair or (rb and _ruled_box([min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3])], occupied, rb))) \
                        and len(ia[1]) == 1 and len(ib[1]) == 1 and len(ia[0]) == 2 and ia[0] == ib[0] and gap <= 2 \
                        and max(ia[0]) - min(ia[0]) == 1 and _isolated(boxes, i, j):
                    pass
                elif small < 3:
                    sm, bg = (ia, ib) if len(ia[0]) <= len(ib[0]) else (ib, ia)
                    if not (len(sm[1]) <= 1 and sm[0] <= bg[0] and (len(bg[0]) >= 3 or len(bg[1]) >= 5)):
                        continue
                elif len(ia[0] & ib[0]) < 0.5 * small:
                    continue
                if cells is not None and len(ib[1]) == 1 and len(ia[1]) > 1 and not _sj.column_of(b, ib[0], a, ia[0], bordered) and _sj.note_strip(b, occupied, cells):
                    continue
                if cells is not None and len(ib[1]) == 1 < len(ia[1]) and not _sj.column_of(b, ib[0], a, ia[0], bordered, False) and _sj.own_label(a, b, occupied, cells):
                    continue
                if cells is not None and len(ia[1]) == 1 < len(ib[1]) and gap >= 2 and _sj.answered(a, b, ia[0], cells, bordered):
                    continue
                boxes[i] = [min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3])]
                del boxes[j]
                changed = True
                break
            if changed:
                break
    return boxes


_NUMV = _rx29


def _side_values(b, ib, occupied):
    c = min(ib[1])
    rows = sorted(r for r in ib[0] if (r, c) in occupied)[1:]
    vals = [occupied[(r, c)] for r in rows]
    vals = [v for v in vals if str(v[0]).strip()]
    if len(vals) < 4:
        return False
    num = sum(1 for v in vals if v[1] == "n" or _NUMV.match(str(v[0])))
    return num >= 0.8 * len(vals)


def _side_rephead(a, ia, b, ib, occupied):
    def heads(info):
        out = set()
        for r in sorted(info[0])[:2]:
            for c in info[1]:
                v = occupied.get((r, c))
                if v and v[1] != "n" and str(v[0]).strip() and not _NUMV.match(str(v[0])):
                    out.add(_rx30.sub(" ", str(v[0]).strip().lower()))
        return out
    def titled(info):
        rs = sorted(info[0])
        if len(rs) < 2:
            return False
        top = [c for c in info[1] if str((occupied.get((rs[0], c)) or ("",))[0]).strip()]
        nxt = [c for c in info[1] if str((occupied.get((rs[1], c)) or ("",))[0]).strip()]
        return len(top) == 1 and len(nxt) >= 2 and occupied[(rs[0], top[0])][1] != "n"
    if titled(ia) and titled(ib):
        return True
    ha, hb = heads(ia), heads(ib)
    sh = len(ha & hb)
    return sh >= 2 and sh >= 0.5 * min(len(ha), len(hb))


def merge_side_by_side(boxes, occupied):
    def info(b):
        r0, c0, r1, c1 = b
        if (r1 - r0 + 1) * (c1 - c0 + 1) > 200000:
            return None
        rows = {r for r in range(r0, r1 + 1) if any((r, c) in occupied for c in range(c0, c1 + 1))}
        cols = {c for c in range(c0, c1 + 1) if any((r, c) in occupied for r in range(r0, r1 + 1))}
        return rows, cols
    changed = True
    while changed:
        changed = False
        boxes.sort(key=lambda b: (b[1], b[0]))
        for i in range(len(boxes)):
            for j in range(len(boxes)):
                if i == j:
                    continue
                a, b = boxes[i], boxes[j]
                if not 1 <= b[1] - a[3] - 1 <= 4 or abs(a[0] - b[0]) > 1:
                    continue
                ia, ib = info(a), info(b)
                if ia is None or ib is None or len(ia[1]) < 2 or len(ib[1]) < 2:
                    continue
                small = min(len(ia[0]), len(ib[0]))
                if small < 5 or len(ia[0] & ib[0]) < 0.9 * len(ia[0] | ib[0]):
                    continue
                if not _side_values(b, ib, occupied):
                    continue
                if _side_rephead(a, ia, b, ib, occupied):
                    continue
                boxes[i] = [min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3])]
                del boxes[j]
                changed = True
                break
            if changed:
                break
    return boxes


def merge_rowspan_side(boxes, occupied, merges):
    def label_box(b):
        r0, c0, r1, c1 = b
        if r1 - r0 < 1:
            return False
        mm = [m for m in merges if m[0] == r0 and m[2] == r1 and c0 <= m[1] and m[3] <= c1]
        pos = [p for p in occupied if r0 <= p[0] <= r1 and c0 <= p[1] <= c1] if mm else ()
        if not pos:
            return False
        cov = {(r, c) for m in mm for r in range(m[0], m[2] + 1) for c in range(m[1], m[3] + 1)}
        return bool(mm) and all(p in cov for p in pos)
    def nrows(b):
        return len({p[0] for p in occupied if b[0] <= p[0] <= b[2] and b[1] <= p[1] <= b[3]})
    changed = True
    while changed:
        changed = False
        for i in range(len(boxes)):
            for j in range(len(boxes)):
                if i == j:
                    continue
                a, b = boxes[i], boxes[j]
                if not 1 <= b[1] - a[3] - 1 <= 2 or a[0] != b[0] or a[2] != b[2]:
                    continue
                if not (label_box(a) and nrows(b) >= 2 and not label_box(b)) and not (label_box(b) and nrows(a) >= 2 and not label_box(a)):
                    continue
                from ..trace import fire
                fire("r264-xlsrowspan", "", rows=a[2] - a[0] + 1)
                boxes[i] = [min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3])]
                del boxes[j]
                changed = True
                break
            if changed:
                break
    return boxes


def merge_airy_rows(boxes, occupied, two=False, rb=None, cells=None, at=None):
    def cols(b):
        r0, c0, r1, c1 = b
        return {c for c in range(c0, c1 + 1) if any((r, c) in occupied for r in range(r0, r1 + 1))}
    changed = True
    while changed:
        changed = False
        boxes.sort(key=lambda b: (b[0], b[1]))
        for i, a in enumerate(boxes):
            ca = cols(a)
            if len(ca) < 2:
                continue
            for j, b in enumerate(boxes):
                if i == j or b[2] - b[0] > 1 or b[0] != a[2] + 2:
                    continue
                cb = cols(b)
                if rb and _own_box(a, b, occupied, rb, boxes):
                    continue
                if len(cb) < 2 or len(ca & cb) < 0.75 * len(cb):
                    continue
                if cells is not None and _sj.shifted(at(a), at(b)):
                    continue
                if cells is not None and b[2] > b[0] and _sj.header_like(at(b), at(a)):
                    continue
                if a[2] - a[0] < 1 and len(ca & cb) < 0.5 * len(ca):
                    continue
                if a[2] - a[0] >= 1 and len(ca & cb) < 0.5 * len(ca) and len(cb) < 3:
                    continue
                if two and a[2] - a[0] >= 1 and b[2] - b[0] == 1 and len(ca & cb) <= 0.5 * len(ca) and len(cb) < 3:
                    continue
                boxes[i] = [a[0], min(a[1], b[1]), b[2], max(a[3], b[3])]
                del boxes[j]
                changed = True
                break
            if changed:
                break
    return boxes


def merge_grouped_rows(boxes, occupied, merges):
    def rows(b):
        return {r for r in range(b[0], b[2] + 1) if any((r, c) in occupied for c in range(b[1], b[3] + 1))}
    changed = True
    while changed:
        changed = False
        boxes.sort(key=lambda b: (b[0], b[1]))
        for i, a in enumerate(boxes):
            for j, b in enumerate(boxes):
                if i == j or not 1 <= b[1] - a[3] - 1 <= 2 or a[0] != b[0] or a[2] != b[2]:
                    continue
                if not any(m[0] > a[0] and m[2] <= a[2] and m[2] > m[0] and m[1] == a[1] and m[3] <= a[3] for m in merges):
                    continue
                if rows(a) != rows(b):
                    continue
                ma = {(m[0], m[2]) for m in merges if m[1] == a[1] and a[0] < m[0] and m[2] > m[0] and m[2] <= a[2]}
                if any((m[0], m[2]) in ma for m in merges if m[1] == b[1]):
                    continue
                boxes[i] = [a[0], a[1], a[2], b[3]]
                del boxes[j]
                changed = True
                break
            if changed:
                break
    return boxes


def merge_stacked(boxes, occupied, cells, gap_max=1, jac=0.75, min_cols=2):
    def cols(b):
        r0, c0, r1, c1 = b
        return {c for c in range(c0, c1 + 1) if any((r, c) in occupied for r in range(r0, r1 + 1))}
    changed = True
    while changed:
        changed = False
        boxes.sort(key=lambda b: (b[0], b[1]))
        for i, a in enumerate(boxes):
            ca = cols(a)
            if len(ca) < min_cols:
                continue
            for j, b in enumerate(boxes):
                if i == j or not (a[2] + 2 <= b[0] <= a[2] + 1 + gap_max):
                    continue
                cb = cols(b)
                if len(cb) < min_cols or len(ca & cb) < jac * len(ca | cb) or a[2] == a[0]:
                    continue
                fb = [cells[(b[0], c)][0].strip() for c in sorted(cb) if (b[0], c) in cells]
                if len(fb) <= 0.5 * len(cb):
                    continue
                fa = [cells[(a[0], c)][0].strip() for c in sorted(ca) if (a[0], c) in cells]
                if len(fb) >= 2 and fa == fb:
                    continue
                boxes[i] = [a[0], min(a[1], b[1]), b[2], max(a[3], b[3])]
                del boxes[j]
                changed = True
                break
            if changed:
                break
    return boxes


class SzBold(int):
    size = None


def _szbold(b, sz):
    v = SzBold(1 if b else 0)
    v.size = sz
    return v


EMB = {"grid": False, "disp": False, "nosheetname": False}


_SH_GLYPH = _rx31
_SH_ROMAN = _rx32
_SH_DEC2 = _rx33
_SH_DEC = _rx34
_SH_HAN = _rx35
_SH_TAB = _rx36
_SH_LABEL = _rx37
_SH_NOTE = _rx38


def _sh_depth(t):
    m = _SH_ROMAN.match(t)
    if m and m.group(1):
        return 1
    if _SH_GLYPH.match(t) or m or _SH_TAB.match(t):
        return 0
    if _SH_DEC2.match(t):
        return 1
    if _SH_DEC.match(t):
        return 0
    if _SH_HAN.match(t):
        return 1
    return None


def sheet_heads(out, cells, merges, bold):
    if not cells:
        return
    rows = {}
    for (r, c) in cells:
        rows.setdefault(r, []).append(c)
    szs = [getattr(bold.get(k), "size", None) for k in cells]
    szs = [x for x in szs if x]
    if not szs:
        return
    modal = max(set(szs), key=szs.count)
    first_row = min(rows)
    nonempty = sorted(rows)
    pos = {r: i for i, r in enumerate(nonempty)}
    mg = {(r0, c0): (r1, c1) for (r0, c0, r1, c1) in merges}
    width = max(max(v) for v in rows.values()) - min(min(v) for v in rows.values()) + 1

    def one(r):
        return r in rows and len(rows[r]) == 1

    def isbold(r):
        return one(r) and bool(bold.get((r, rows[r][0]), False))
    tstart = {}
    for i, b in enumerate(out):
        if b.get("t") == "table" and b.get("row0") is not None:
            tstart[b["row0"]] = True
    cand = []
    seen_title = False
    for i, b in enumerate(out):
        r = b.get("row0")
        if b.get("t") != "p" or r is None or b.get("sheet_note") or b.get("in_diagram") or b.get("textbox") or not one(r):
            continue
        t = b.get("text", "").strip()
        c = rows[r][0]
        if not t or len(t) > 60 or len(t.split()) > 9 or _SH_NOTE.match(t) or _UNIT.match(t) or _rx39.search(t):
            continue
        if sum(ch.isalpha() for ch in t) < 2:
            continue
        sz = getattr(bold.get((r, c)), "size", None) or modal
        bd = bool(bold.get((r, c), False))
        m = mg.get((r, c))
        span = (m[1] - c + 1) if m else 1
        k = pos[r]
        pr_bold = isbold(r - 1)
        nx_bold = isbold(r + 1)
        big = sz >= modal * 1.15 and sz >= modal + 1.5
        dep = _sh_depth(t)
        above_tab = any((r + d) in tstart for d in (1, 2, 3))
        title = (dep is None and k <= 2 and (big or (bd and sz > modal)) and not seen_title and not any(x < r for x in tstart))
        if title:
            seen_title = True
        sect = False
        if not title and dep is not None and not _SH_LABEL.search(t):
            wide = span >= max(3, 0.5 * width)
            if dep == 0 and (_SH_GLYPH.match(t) or _SH_ROMAN.match(t) or _SH_TAB.match(t)):
                sect = (bd or sz > modal or wide or above_tab) and not (pr_bold and nx_bold)
            else:
                sect = wide and (bd or sz > modal) and not (pr_bold and nx_bold)
        if title or sect:
            cand.append((i, title, dep or 0))
    if not cand or len(cand) > 40:
        return
    for i, title, dep in cand:
        b = out[i]
        if title:
            b["sheet_title"] = True
            continue
        b["outline"] = 2 + dep
        b["role"] = "paragraph"
        b["sheet_head"] = True
        b["style"] = dict(b.get("style") or {}, bold=True)


def _edge_cols(cols, rows, occupied, edges, bordered=()):
    full = [any((r, c) in occupied for r in rows) for c in cols]
    if not edges:
        return [c for c, f in zip(cols, full) if f]
    if not any(full):
        return []
    a, b = full.index(True), len(full) - 1 - full[::-1].index(True)
    return [c for k, c in enumerate(cols) if full[k] or a < k < b and bordered and 2 * sum(1 for r in rows if (r, c) in bordered) >= len(rows)]


def _edge_lines(cells, used_rows, used_cols, bordered, merges):
    if len(used_cols) < 2 or len(used_rows) < 3:
        return [], []
    c0 = used_cols[0]
    mg = {(a, b): (c, d) for a, b, c, d in merges}

    def one(r):
        fc = [c for c in used_cols if (r, c) in cells]
        if len(fc) != 1 or fc[0] != c0:
            return None
        t = cells[(r, c0)][0].strip()
        if not t or cells[(r, c0)][1] != "s" or not any(ch.isalpha() for ch in t) or _rx29.match(t):
            return None
        return t

    def multi(r):
        return sum(1 for c in used_cols if (r, c) in cells) >= 2
    body_b = 0
    body_n = 0
    if bordered:
        for r in used_rows:
            if multi(r):
                for c in used_cols:
                    if (r, c) in cells:
                        body_n += 1
                        body_b += 1 if (r, c) in bordered else 0
    ruled = body_n >= 4 and body_b * 2 >= body_n

    def is_line(r, rows_in):
        t = one(r)
        if t is None:
            return False
        if ruled:
            m = mg.get((r, c0))
            return not any((r, c) in bordered for c in range(c0, (m[1] if m else c0) + 1))
        others = [len(cells[(rr, c0)][0].strip()) for rr in used_rows if rr != r and multi(rr) and (rr, c0) in cells]
        return len(t) >= 8 and len(t) > 2 * max(others or [0])
    rows = list(used_rows)
    lead = []
    while len(rows) - len(lead) > 2 and is_line(rows[len(lead)], rows[len(lead):]) and not multi(rows[len(lead)]):
        lead.append(rows[len(lead)])
    rest = rows[len(lead):]
    if not rest or not multi(rest[0]):
        lead = []
        rest = rows
    trail = []
    while len(rest) - len(trail) > 2 and is_line(rest[-1 - len(trail)], rest[:len(rest) - len(trail)]):
        trail.append(rest[-1 - len(trail)])
    trail.reverse()
    if trail and not multi(rest[len(rest) - len(trail) - 1]):
        trail = []
    return lead, trail

class XlsxReader:
    def __init__(self, path):
        self._from_xls = os.path.basename(os.path.dirname(os.path.abspath(path))).startswith("atparser_lo_") and \
            os.path.basename(path).startswith("in.")
        self.z = zipsalv.open_zip(path)
        self.names = set(self.z.namelist())
        self.wb = "xl/workbook.xml"
        self.wrels = rels(self.z, self.wb)
        root = parse_xml(self.z.read(self.wb))
        pr = desc(root, "workbookPr")
        self.date1904 = attr(pr, "date1904") in ("1", "true")
        self.sheets = []
        self.warnings = []
        _act = None
        if EMB["grid"] and _hcv_(None, "oleview"):
            try:
                _act = int(attr(desc(root, "workbookView"), "activeTab", "0") or 0)
            except (TypeError, ValueError):
                _act = 0
        _all = list(children(desc(root, "sheets"), "sheet"))
        if _act is not None and not (0 <= _act < len(_all) and attr(_all[_act], "state", "visible") == "visible"):
            _act = None
        for _k, s in enumerate(_all):
            if _act is not None and _k != _act:
                continue
            tgt = self.wrels.get(rid(s))
            st = attr(s, "state", "visible")
            if st != "visible":
                self.warnings.append("hidden sheet skipped: %s" % attr(s, "name"))
                continue
            if tgt and tgt[0] in self.names:
                self.sheets.append((attr(s, "name", ""), tgt[0]))
        self.strings = []
        for tgt, typ, ext in self.wrels.values():
            if typ == "sharedStrings" and tgt in self.names:
                raw = self.z.read(tgt)
                up = b'"superscript"' in raw and _hcv_(None, "sheetraise")
                sr = parse_xml(raw)
                for si in children(sr, "si"):
                    self.strings.append("".join(_raised_run(t) if up else t.text or "" for t in si.iter() if ln(t) == "t" and
                                                ln(t.getparent()) != "rPh"))
        _sf.LANG[0] = _sf.script_of(self.strings)
        self.fmts, self.xf_fmt, self.xf_bold, self.xf_bord = {}, [], [], []
        self.xf_bord4 = []
        fonts_bold = []
        fonts_sz = []
        self._sheethead = True
        for tgt, typ, ext in self.wrels.values():
            if typ == "styles" and tgt in self.names:
                st = parse_xml(self.z.read(tgt))
                for nf in children(desc(st, "numFmts"), "numFmt"):
                    self.fmts[int(attr(nf, "numFmtId", "0"))] = attr(nf, "formatCode", "General")
                bord = []
                bord4 = []
                for bd in children(desc(st, "borders"), "border"):
                    sides = {}
                    for side in ("left", "right", "top", "bottom"):
                        e = child(bd, side)
                        sides[side] = e is not None and attr(e, "style", "") not in ("", "none")
                    bord.append((sides["left"] or sides["right"], sides["top"] or sides["bottom"]))
                    bord4.append((sides["left"], sides["right"], sides["top"], sides["bottom"]))
                for f in children(desc(st, "fonts"), "font"):
                    b = child(f, "b")
                    fonts_bold.append(b is not None and attr(b, "val", "1") not in ("0", "false"))
                    _sz = child(f, "sz")
                    try:
                        fonts_sz.append(float(attr(_sz, "val", "0")) if _sz is not None else None)
                    except ValueError:
                        fonts_sz.append(None)
                _show = _hcv_(None, "sheetshow")
                if _show:
                    _sf.LANG[0] = _nf.edition(self.fmts.values(), [int(attr(child(f, "charset"), "val", "0") or 0) for f in list(children(desc(st, "fonts"), "font"))[:1] if child(f, "charset") is not None], _sf.LANG[0])
                for xf in children(desc(st, "cellXfs"), "xf"):
                    nid = int(attr(xf, "numFmtId", "0") or 0)
                    self.xf_fmt.append(self.fmts.get(nid, BUILTIN_FMT.get(nid)) or _show and _nf.of_id(nid, _sf.LANG[0]) or "General")
                    fid = int(attr(xf, "fontId", "0") or 0)
                    self.xf_bold.append(_szbold(fonts_bold[fid], fonts_sz[fid]) if fid < len(fonts_bold) else False)
                    bid = int(attr(xf, "borderId", "0") or 0)
                    self.xf_bord.append(bord[bid] if bid < len(bord) else (False, False))
                    self.xf_bord4.append(bord4[bid] if bid < len(bord4) else (False, False, False, False))
        self.comments = []

    def cell_text(self, c, ca=None):
        if ca is None:
            ca = adict(c)
        v = child(c, "v")
        return self.cell_text2(ca, v.text if v is not None else None,
                               "".join(x.text or "" for x in c.iter("{*}t")) if ca.get("t", "n") == "inlineStr" else None)

    def cell_text2(self, ca, val, inl):
        t = ca.get("t", "n")
        s = int(ca.get("s", "0") or 0)
        if t in ("s", "inlineStr", "str"):
            try:
                x = self.strings[int(val)] if t == "s" else inl if t == "inlineStr" else val or ""
            except (TypeError, ValueError, IndexError):
                return "", "s"
            a = _nf.around(self.xf_fmt[s]) if s and s < len(self.xf_fmt) and x and _hcv_(None, "sheetshow") else None
            return (a[0] + x + a[1] if a else x), "s"
        if t == "b":
            return ("TRUE" if val == "1" else "FALSE"), "b"
        if t == "e":
            return val or "", "e"
        if val is None:
            return "", "n"
        f = self.xf_fmt[s] if s < len(self.xf_fmt) else "General"
        fm = self.__dict__.get("_fnm")
        if fm is None:
            fm = self._fnm = {}
        k = (val, f)
        r = fm.get(k)
        if r is None:
            r = fm[k] = fmt_number(val, f, self.date1904)
        return r, ("d" if is_date_fmt(f) else "n")

    def sheet(self, name, part, page):
        _raw = self.z.read(part)
        root = parse_xml(_raw)
        srels = rels(self.z, part)
        hidden_rows, hidden_cols = set(), set()
        thin_rows = set()
        colw = {}
        for col in children(desc(root, "cols"), "col"):
            try:
                _w = float(attr(col, "width", "0") or 0)
                if _w > 0 and _hcv_(None, "fmtgenfit"):
                    for k in range(int(attr(col, "min", "1")) - 1, min(int(attr(col, "max", "1")), 2000)):
                        colw[k] = _w
            except ValueError:
                pass
            if attr(col, "hidden") in ("1", "true"):
                for k in range(int(attr(col, "min", "1")) - 1, int(attr(col, "max", "1"))):
                    hidden_cols.add(k)
        cells = {}
        bold = {}
        rowh = {}
        ghost = set()
        self._bordered = set()
        self._sides = {}
        try:
            _fp = desc(root, "sheetFormatPr")
            dflt_h = float(attr(_fp, "defaultRowHeight", "15") or 15) if _fp is not None else 15.0
        except ValueError:
            dflt_h = 15.0
        _up = b'"superscript"' in _raw and _hcv_(None, "sheetraise")
        _rows = _NAT.engine.xlsx_rows(_raw) if not _up and _NAT.engine is not None and "xlsx" not in _NAT.OFF and hasattr(_NAT.engine, "xlsx_rows") else None
        if _rows is None:
            _rows = _rows_lxml(root, _up)
        r = -1
        for ra, _cells in _rows:
            if ra.get("r"):
                r = int(ra["r"]) - 1
            else:
                _r = next((x for x in (col_index(ca.get("r"))[0] for ca, _, _ in _cells[:1]) if x is not None), None)
                r = r + 1 if _r is None else _r
            try:
                if ra.get("ht") and ra.get("hidden") not in ("1", "true"):
                    rowh[r] = float(ra.get("ht"))
            except ValueError:
                pass
            if ra.get("hidden") in ("1", "true"):
                hidden_rows.add(r)
            elif EMB["grid"] and ra.get("customHeight") in ("1", "true") and _thin_ok(root, ra):
                thin_rows.add(r)
            ci = 0
            for ca, _val, _inl in _cells:
                rr, cc = col_index(ca.get("r"))
                if rr is None:
                    rr, cc = r, ci
                ci = cc + 1
                txt, kind = self.cell_text2(ca, _val, _inl)
                txt = _clean(txt.replace("\r", "")) if txt else ""
                if kind == "n" and colw and ca.get("t", "n") == "n" and _rx40.fullmatch(txt or ""):
                    _sx = int(ca.get("s", "0") or 0)
                    if (self.xf_fmt[_sx] if _sx < len(self.xf_fmt) else "General") in ("General", "GENERAL", ""):
                        _mc = int(colw.get(cc, 0)) - 1
                        _ip = len(txt.split(".")[0])
                        if _mc >= 4 and len(txt) > _mc and _mc > _ip:
                            txt = ("%." + str(_mc - _ip - 1) + "f") % float(txt)
                            txt = txt.rstrip("0").rstrip(".")
                _s = int(ca.get("s", "0") or 0)
                if _s < len(self.xf_bord) and any(self.xf_bord[_s]):
                    self._bordered.add((rr, cc))
                    if _s < len(self.xf_bord4):
                        self._sides[(rr, cc)] = self.xf_bord4[_s]
                if txt.strip():
                    cells[(rr, cc)] = (txt, kind)
                    s = int(ca.get("s", "0") or 0)
                    bold[(rr, cc)] = self.xf_bold[s] if s < len(self.xf_bold) else False
                else:
                    s = int(ca.get("s", "0") or 0)
                    if s < len(self.xf_bord) and all(self.xf_bord[s]):
                        ghost.add((rr, cc))
        if EMB["grid"] and _hcv_(None, "oleview") and cells:
            _tl = attr(desc(root, "sheetView"), "topLeftCell", "") if desc(root, "sheetView") is not None else ""
            _r0, _c0 = col_index(_tl) if _tl else (None, None)
            if _r0 is not None and (_r0 > 0 or _c0 > 0):
                _keep = {k: v for k, v in cells.items() if k[0] >= _r0 and k[1] >= _c0}
                if _keep:
                    cells = _keep
                    bold = {k: v for k, v in bold.items() if k in cells}
                    ghost = {g for g in ghost if g[0] >= _r0 and g[1] >= _c0}
                    self._bordered = {g for g in self._bordered if g[0] >= _r0 and g[1] >= _c0}
        merges = []
        for mc in children(desc(root, "mergeCells"), "mergeCell"):
            a, b = (attr(mc, "ref", "") + ":").split(":")[:2]
            r0, c0 = col_index(a)
            r1, c1 = col_index(b or a)
            if r0 is not None and r1 is not None:
                merges.append((r0, c0, r1, c1))
        links = {}
        for h in children(desc(root, "hyperlinks"), "hyperlink"):
            r0, c0 = col_index(attr(h, "ref", ""))
            tgt = srels.get(rid(h))
            if r0 is not None and tgt and tgt[2]:
                links[(r0, c0)] = tgt[0]
        blocks = [] if EMB["nosheetname"] else [{"t": "p", "text": name, "role": "paragraph", "outline": 1, "style": {"bold": True},
                   "page": page, "sheet_name": True}]
        thin_rows = {r for r in thin_rows if not any(k[0] == r and v and str(v[0]).strip() for k, v in cells.items())}
        gaps = spacer_rows(rowh, cells, dflt_h) if not EMB["grid"] else set()
        blocks.extend(self.regions(cells, merges, bold, links, page, hidden_rows | thin_rows, hidden_cols, gaps, ghost))
        if _hcv_(None, "sheethead") and blocks and blocks[0].get("sheet_name"):
            _nn = _rx41.sub("", blocks[0].get("text", "")).lower()
            for _b in blocks[1:]:
                if _b.get("sheet_head") and len(_nn) >= 3 and _rx41.sub("", _b.get("text", "")).lower() in (_nn, ):
                    for _k in ("outline", "sheet_head"):
                        _b.pop(_k, None)
        dr_blocks = self.drawings(srels, page)
        tb = [b for b in dr_blocks if b.get("textbox")]
        if tb:
            dr_blocks = [b for b in dr_blocks if not b.get("textbox")]
            reg = [b for b in blocks[1:] if b.get("t") != "figure"]
            for b in tb:
                at = len(blocks)
                for i, x in enumerate(blocks):
                    if i and x.get("row0", 10 ** 9) is not None and x.get("row0", 10 ** 9) > b["row0"] and not x.get("textbox"):
                        at = i
                        break
                blocks.insert(at, b)
        blocks.extend(dr_blocks)
        for tgt, typ, ext in srels.values():
            if typ == "comments" and tgt in self.names:
                cr = parse_xml(self.z.read(tgt))
                for cm in children(desc(cr, "commentList"), "comment"):
                    t = "".join(x.text or "" for x in cm.iter("{*}t")).strip()
                    if t:
                        self.comments.append({"sheet": name, "cell": attr(cm, "ref"), "text": t, "page": page})
        return blocks

    def _shown_cols(self, hidden, cells, merges, bold, links, ghost):
        import bisect
        hs = sorted(hidden)
        new = lambda c: c - bisect.bisect_left(hs, c)  # noqa: E731
        mg, moved = [], {}
        for r0, c0, r1, c1 in merges:
            vis = [c for c in range(c0, c1 + 1) if c not in hidden]
            if vis:
                if vis[0] != c0:
                    moved[(r0, c0)] = (r0, vis[0])
                if r1 > r0 or len(vis) > 1:
                    mg.append((r0, new(vis[0]), r1, new(vis[-1])))

        def shift(d):
            out = {}
            for k, v in d.items():
                r, c = moved.get(k, k)
                if c not in hidden:
                    out[(r, new(c))] = v
            return out
        for name in ("_sides", "_bordered"):
            v = getattr(self, name, None)
            if v:
                setattr(self, name, shift(v) if isinstance(v, dict) else {(r, new(c)) for r, c in v if c not in hidden})
        return shift(cells), mg, shift(bold), shift(links), {(r, new(c)) for r, c in ghost or () if c not in hidden}

    def regions(self, cells, merges, bold, links, page, hidden_rows=(), hidden_cols=(), gap_rows=(), ghost=()):
        if not EMB["grid"] and _hcv_(None, "sheettidy"):
            cells = _ss.tidy(cells)
        if hidden_cols and cells and not EMB["grid"] and _hcv_(None, "sheetspacer"):
            cells, merges, bold, links, ghost = self._shown_cols(set(hidden_cols), cells, merges, bold, links, ghost)
            hidden_cols = ()
        ghost = set(ghost) if ghost and cells and not EMB["grid"] and _hcv_(None, "sheetghost") else set()
        if ghost:
            _mr = max(k[0] for k in cells) + 30
            _mc = max(k[1] for k in cells) + 2
            ghost = {g for g in ghost if g[0] <= _mr and g[1] <= _mc and g not in cells}
        if gap_rows:
            cells, merges, bold, links, hidden_rows = squeeze_rows(gap_rows, cells, merges, bold, links, hidden_rows)
            if ghost:
                import bisect
                _gs = sorted(gap_rows)
                ghost = {(r - bisect.bisect_left(_gs, r), c) for (r, c) in ghost if r not in gap_rows}
        rb = None
        _sd = getattr(self, "_sides", None)
        if _sd and not EMB["grid"] and (_hcv_(None, "odsrulebox") if getattr(self, "_ods", False) else
                                        (_hcv_(None, "xlsxrulebox") and not getattr(self, "_from_xls", False))):
            if gap_rows:
                import bisect as _bs
                _gs2 = sorted(gap_rows)
                rb = {(r - _bs.bisect_left(_gs2, r), c): v for (r, c), v in _sd.items() if r not in gap_rows}
            else:
                rb = _sd
        occupied = dict(cells)
        mtop = {}
        for (r0, c0, r1, c1) in merges:
            for r in range(r0, r1 + 1):
                for c in range(c0, c1 + 1):
                    if (r, c) != (r0, c0):
                        mtop[(r, c)] = (r0, c0)
                        if (r0, c0) in cells:
                            occupied.setdefault((r, c), ("", "m"))
        boxes = _NAT.engine.cc_boxes(occupied) if _NAT.engine is not None and "cc" not in _NAT.OFF and hasattr(_NAT.engine, "cc_boxes") else None
        if boxes is None:
            seen, comps = set(), []
            for p in sorted(occupied):
                if p in seen:
                    continue
                stack, comp = [p], []
                seen.add(p)
                while stack:
                    q = stack.pop()
                    comp.append(q)
                    for dr in (-1, 0, 1):
                        for dc in (-1, 0, 1):
                            n = (q[0] + dr, q[1] + dc)
                            if n in occupied and n not in seen:
                                seen.add(n)
                                stack.append(n)
                comps.append(comp)
            boxes = []
            for comp in comps:
                rs = [p[0] for p in comp]
                cs = [p[1] for p in comp]
                boxes.append([min(rs), min(cs), max(rs), max(cs)])
        changed = True
        while changed:
            changed = False
            for i in range(len(boxes)):
                for j in range(i + 1, len(boxes)):
                    a, b = boxes[i], boxes[j]
                    if not (a[2] < b[0] or b[2] < a[0] or a[3] < b[1] or b[3] < a[1]):
                        boxes[i] = [min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3])]
                        del boxes[j]
                        changed = True
                        break
                if changed:
                    break
        if ghost:
            gr = {}
            for (r, c) in ghost:
                gr.setdefault(r, set()).add(c)
            textrows = {k[0] for k in cells}
            for b in sorted(boxes):
                bc = {c for c in range(b[1], b[3] + 1) if any((r, c) in occupied for r in range(b[0], b[2] + 1))}
                r = b[2] + 1
                r_end = b[2] + 31
                while r in gr and r not in textrows and r < r_end and len(gr[r] & bc) >= max(2, 0.6 * len(bc)):
                    for c in gr[r] & bc:
                        occupied[(r, c)] = ("", "g")
                    b[2] = r
                    r += 1
        _brd = getattr(self, "_bordered", None) or ()
        if _brd and gap_rows:
            import bisect as _bs2
            _gs3 = sorted(gap_rows)
            _brd = {(r - _bs2.bisect_left(_gs3, r), c) for (r, c) in _brd if r not in gap_rows}
        if not EMB["grid"] and len(boxes) > 1 and _hcv_(None, "sheetsection"):
            boxes = _ss.join_sparse(boxes, occupied, cells)
        if not EMB["grid"] and 1 < len(boxes) <= 400 and _hcv_(None, "sheetbox") and getattr(self, "_bordered", None) and not gap_rows \
                and not getattr(self, "_from_xls", False):
            boxes = merge_bordered(boxes, self._bordered)
        if not EMB["grid"] and 1 < len(boxes) <= 400 and _hcv_(None, "sheetsparse"):
            boxes = merge_sparse_columns(boxes, occupied, getattr(self, "_ods", False) and _hcv_(None, "odssparsepair"), rb, cells if _hcv_(None, "sheetspacer") else None, _brd)
        if not EMB["grid"] and 1 < len(boxes) <= 400 and getattr(self, "_from_xls", False) and _hcv_(None, "sheetside") and not _hcv_(None, "sheetspacer"):
            boxes = merge_side_by_side(boxes, occupied)
        if not EMB["grid"] and 1 < len(boxes) <= 400 and getattr(self, "_from_xls", False) and _hcv_(None, "xlsrowspan"):
            boxes = merge_rowspan_side(boxes, occupied, merges)
        if not EMB["grid"] and 1 < len(boxes) <= 400 and _hcv_(None, "sheetrowspan"):
            boxes = merge_grouped_rows(boxes, occupied, merges)
        _at = _sj.Blocks(occupied, cells, bold)
        if not EMB["grid"] and 1 < len(boxes) <= 400 and _hcv_(None, "sheetspacer"):
            boxes = _sj.merge_beside(_sj.merge_across(_sj.absorb(boxes), occupied, cells, bold, _at, _brd, merges), occupied, cells, bold, _brd, _at, merges)
        if not EMB["grid"] and 1 < len(boxes) <= _ss.MANY and _hcv_(None, "sheetsection"):
            boxes = _ss.join_headers(_sj.absorb(boxes), occupied, cells, bold, _at, merges)
        if not EMB["grid"] and 1 < len(boxes) <= 400 and _hcv_(None, "sheetcont"):
            boxes = _sj.merge_continued(_sj.absorb(boxes), occupied, cells, bold, _at)
        if not EMB["grid"] and 1 < len(boxes) <= 400 and _hcv_(None, "sheetspacer"):
            boxes = _sj.merge_beside(boxes, occupied, cells, bold, _brd, _at, merges)
        if not EMB["grid"] and 1 < len(boxes) <= 400 and _hcv_(None, "sheetcont"):
            boxes = _sj.merge_continued(boxes, occupied, cells, bold, _at)
        if not EMB["grid"] and 1 < len(boxes) <= 400 and _hcv_(None, "sheetairy"):
            boxes = merge_airy_rows(boxes, occupied, getattr(self, "_ods", False) and _hcv_(None, "odsairy2"), rb, *((cells, _at) if _hcv_(None, "sheetcont") else ()))
        if not EMB["grid"] and 1 < len(boxes) <= 400 and _hcv_(None, "sheetstack"):
            boxes = merge_stacked(boxes, occupied, cells)
        if not EMB["grid"] and 1 < len(boxes) <= _ss.MANY and _hcv_(None, "sheetsection"):
            boxes = _ss.join_sections(_sj.absorb(boxes), occupied, cells, bold, _at, merges)
        if not EMB["grid"] and len(boxes) <= 400 and _hcv_(None, "sheetsplit"):
            boxes = _sj.absorb(boxes)
            boxes = _sj.split_stacked(boxes, occupied, cells, bold, _brd, _at)
        if EMB["grid"] and boxes:
            boxes = [[min(b[0] for b in boxes), min(b[1] for b in boxes), max(b[2] for b in boxes), max(b[3] for b in boxes)]]
        out = []
        vis = {k: v for k, v in cells.items() if k[0] not in hidden_rows and k[1] not in hidden_cols}
        occ_vis = {k: v for k, v in occupied.items() if k[0] not in hidden_rows and k[1] not in hidden_cols}
        cells, occupied = vis, occ_vis
        _ord = [(b, None) for b in sorted(boxes)]
        if not EMB["grid"] and len(boxes) <= 400 and _hcv_(None, "sheetorder"):
            _ord = _sj.reading_order(boxes, occupied, cells)
        _modal = [] if not EMB["grid"] and _hcv_(None, "sheetstrip") else None
        for (r0, c0, r1, c1), _role in _ord:
            _n0 = len(out)
            def _nf(r, c0=c0, c1=c1):
                return sum(1 for c in range(c0, c1 + 1) if (r, c) in cells)

            def _lead(r0, r1=r1):
                if not _hcv_(None, "sheettitle"):
                    return _nf(r0 + 1) >= 2
                k = 0
                _lim = 9 if _hcv_(None, "sheetblock") else 7 if (getattr(self, "_from_xls", False) and _hcv_(None, "xlstitlerun")) else 4
                _far = 60 if _lim == 9 and not EMB["grid"] and _hcv_(None, "sheetintro") else 0
                for r in range(r0 + 1, r1 + 1):
                    n = _nf(r)
                    if n >= 2:
                        return k < _lim or _ss.records_from([_nf(q) for q in range(r, min(r + 12, r1 + 1))])
                    if n == 1:
                        k += 1
                        if k >= max(_lim, _far):
                            return False
                return False
            def _unit_row(r, c0=c0, c1=c1):
                if not _hcv_(None, "sheetunit") or _nf(r) != 2:
                    return _sj.meta_row(r, range(c0, c1 + 1), cells, _brd, r + 1) if _t2 and _nf(r) > 2 else None
                a, b = [cells[(r, c)][0].strip() for c in range(c0, c1 + 1) if (r, c) in cells]
                _mr = _sj.meta_row(r, range(c0, c1 + 1), cells, _brd, r + 1) if _t2 else None
                if _mr:
                    return _mr
                if _UNIT.match(b) and not _UNIT.match(a):
                    return a + " " + b
                return _ss.ends(r, r1, [c for c in range(c0, c1 + 1) if any((q, c) in occupied for q in range(r, min(r + 60, r1) + 1))], cells, _mg, _brd) if _t2 and _hcv_(None, "sheetsection") else None
            _t2 = not EMB["grid"] and _hcv_(None, "sheettitlerow")
            _mg = {(a, b): (c, d) for a, b, c, d in merges} if (_t2 or getattr(self, "_ods", False) and not EMB["grid"] and _hcv_(None, "odstitlerow")) else None

            def _group_head(r, c0=c0, c1=c1):
                if not _t2 or _nf(r) != 1:
                    return False
                c = next(c for c in range(c0, c1 + 1) if (r, c) in cells)
                m = _mg.get((r, c))
                return bool(m and m[1] > c and c > c0 and r < r1 and sum(1 for q in range(c, m[1] + 1) if (m[0] + 1, q) in cells) >= 2
                            and any((m[0] + 1, q) in cells for q in range(c0, c)))
            def _series(r, last, cc):
                return _sj.opens_series(r, last, cc, cells) or _hcv_(None, "sheetgroups") and _ss.opens_groups(r, last, cc, cells, bold, _mg)
            _only = _sj.only_cell((r0, c0, r1, c1), cells) if _mg is not None else None
            if _only:
                rr_, cc_ = _only
                out.append({"t": "p", "text": cells[(rr_, cc_)][0], "role": "paragraph", "page": page,
                            "style": {"bold": bool(bold.get((rr_, cc_), False))}, "row0": rr_, **({"sheet_note": True} if _role == "note" else {})})
                continue
            while not EMB["grid"] and r0 < r1 and (_nf(r0) == 1 or _unit_row(r0)) and _lead(r0) and not _group_head(r0) and not (_t2 and _series(r0, r1, range(c0, c1 + 1))):
                if _nf(r0) == 1:
                    c = next(c for c in range(c0, c1 + 1) if (r0, c) in cells)
                    ttxt = cells[(r0, c)][0]
                else:
                    c = next(c for c in range(c0, c1 + 1) if (r0, c) in cells)
                    ttxt = _unit_row(r0)
                out.append({"t": "p", "text": ttxt, "role": "paragraph", "page": page,
                            "style": {"bold": bool(bold.get((r0, c), False))}, "sheet_title": True, "row0": r0, **({"one_line": True} if _nf(r0) > 1 else {})})
                _jump = _mg is not None and (r0, c) in _mg and _nf(r0) == 1 and _mg[(r0, c)][0] > r0 and \
                    not any((q, d) in cells for q in range(r0 + 1, min(_mg[(r0, c)][0], r1) + 1) for d in range(c0, c1 + 1))
                r0 = max(r0 + 1, min(_mg[(r0, c)][0] + 1, r1)) if _jump else r0 + 1
                if _jump and not _t2:
                    break
            used_cols = [c for c in range(c0, c1 + 1) if any((r, c) in occupied for r in range(r0, r1 + 1))]
            used_rows = [r for r in range(r0, r1 + 1) if (EMB["grid"] and r not in hidden_rows) or any((r, c) in occupied for c in range(c0, c1 + 1))]
            if not used_rows or not used_cols:
                continue
            _ttail = []
            if _mg is not None and len(used_cols) >= 2 and len(used_rows) >= 3 and sum(1 for r in used_rows if _nf(r) >= 2) * 2 >= len(used_rows) - 1:
                def _wide(r):
                    fc = [c for c in used_cols if (r, c) in cells]
                    if len(fc) != 1 or fc[0] != used_cols[0]:
                        return None
                    m = _mg.get((r, fc[0]))
                    if not m or m[1] < used_cols[-1]:
                        return None
                    return m
                _m = None if _t2 and _series(used_rows[0], used_rows[-1], used_cols) else _wide(used_rows[0])
                if _m and len([r for r in used_rows if r > _m[0]]) >= 2:
                    _k = used_rows[0]
                    out.append({"t": "p", "text": cells[(_k, used_cols[0])][0], "role": "paragraph", "page": page,
                                "style": {"bold": bool(bold.get((_k, used_cols[0]), False))}, "sheet_title": True, "row0": _k})
                    used_rows = [r for r in used_rows if r > _m[0]]
                while len(used_rows) >= 3 and _wide(used_rows[-1]) and not (_t2 and (_rx29.match(cells[(used_rows[-1], used_cols[0])][0]) or cells[(used_rows[-1], used_cols[0])][1] != "s")):
                    _k = used_rows[-1]
                    _ttail.append({"t": "p", "text": cells[(_k, used_cols[0])][0], "role": "paragraph", "page": page,
                                   "style": {"bold": False}, "sheet_note": True, "nrow": _k})
                    used_rows = used_rows[:-1]
                    if not _t2:
                        break
            _lead_l, _trail_l = ([], [])
            if not EMB["grid"] and _hcv_(None, "sheetline"):
                _lead_l, _trail_l = _edge_lines(cells, used_rows, used_cols, getattr(self, "_bordered", None), merges)
                if _t2 and _lead_l:
                    _k = next((k for k, r in enumerate(_lead_l) if _series(r, used_rows[-1], used_cols)), None)
                    _lead_l = _lead_l[:_k]
                for _k in _lead_l:
                    out.append({"t": "p", "text": cells[(_k, used_cols[0])][0], "role": "paragraph", "page": page,
                                "style": {"bold": bool(bold.get((_k, used_cols[0]), False))}, "sheet_title": True, "row0": _k})
                for _k in _trail_l:
                    _ttail.append({"t": "p", "text": cells[(_k, used_cols[0])][0], "role": "paragraph", "page": page,
                                   "style": {"bold": False}, "sheet_note": True, "nrow": _k})
                if _lead_l or _trail_l:
                    used_rows = [r for r in used_rows if r not in _lead_l and r not in _trail_l]
                    used_cols = _edge_cols(used_cols, used_rows, occupied, _t2, _brd)
            _ttail.sort(key=lambda b: b.get("nrow", 0))
            _one = (getattr(self, "_from_xls", False) and _hcv_(None, "xlsonecell") or _hcv_(None, "sheetonecell")) and not EMB["grid"] and \
                all(_nf(r) <= 1 for r in used_rows) and \
                (len({c for r in used_rows for c in range(c0, c1 + 1) if (r, c) in cells}) <= 1 or
                 _hcv_(None, "sheetsplit") and not any((r, c) in _brd for r in used_rows for c in used_cols))
            _cards = _sj.number_strip(used_rows, used_cols, cells, bold, _modal) if _modal is not None else None
            if _cards:
                for _a in _cards:
                    out.append({"t": "p", "text": _a, "role": "paragraph", "page": page, "style": {"bold": False}, "row0": used_rows[0], "sheet_card": True})
                out.extend(_ttail)
            elif len(used_rows) >= 2 and len(used_cols) >= 2 and not _one:
                tail = []
                if not EMB["grid"] and _hcv_(None, "sheetnotes"):
                    used_rows, tail = note_tail(cells, used_rows, used_cols, page, bold, getattr(self, "_from_xls", False), any_one=getattr(self, "_csv", False))
                segs = [("t", used_rows)]
                _w2 = False
                if not EMB["grid"] and _hcv_(None, "sheetwide"):
                    _w2 = _hcv_(None, "sheetwide2") and (not getattr(self, "_from_xls", False) or _hcv_(None, "sheetwide2xls"))
                    segs = wide_split(cells, merges, bold, used_rows, used_cols, _w2, _w2 and getattr(self, "_from_xls", False), occupied if _hcv_(None, "sheetsplit") else None)
                for si, (sk, sr) in enumerate(segs):
                    if sk == "p":
                        _ls = [x.strip() for x in sr[1].split("\n") if x.strip()] if _w2 else [sr[1]]
                        if len(_ls) < 2 or sum(1 for x in _ls if _LINE_MARK.match(x)) * 2 < len(_ls):
                            _ls = [sr[1]]
                        elif getattr(self, "_from_xls", False):
                            _jl = []
                            for _x in _ls:
                                if _jl and not _LINE_MARK.match(_x):
                                    _jl[-1] += " " + _x
                                else:
                                    _jl.append(_x)
                            _ls = _jl
                        for _l in _ls:
                            out.append({"t": "p", "text": _l, "role": "paragraph", "page": page,
                                        "style": {"bold": bool(bold.get(sr[0], False))}, "row0": sr[0][0], "sheet_wide": True})
                        continue
                    scols = _edge_cols(used_cols, sr, occupied, _t2, _brd)
                    if len(sr) < 2 or len(scols) < 2:
                        for r in sr:
                            for c in scols:
                                if (r, c) in cells:
                                    out.append({"t": "p", "text": cells[(r, c)][0], "role": "paragraph", "page": page,
                                                "style": {"bold": bool(bold.get((r, c), False))}, "row0": r})
                        continue
                    tb_ = self.table(cells, merges, bold, links, sr, scols, page)
                    tb_["row0"], tb_["span"] = sr[0], (scols[0], scols[-1])
                    out.append(tb_)
                out.extend(tail)
                out.extend(_ttail)
            else:
                for r in used_rows:
                    for c in used_cols:
                        if (r, c) in cells:
                            out.append({"t": "p", "text": cells[(r, c)][0], "role": "paragraph", "page": page,
                                        "style": {"bold": bool(bold.get((r, c), False))}, "row0": r})
            if _role == "note":
                for _b in out[_n0:]:
                    if _b.get("t") == "p":
                        _b["sheet_note"] = True
        if getattr(self, "_sheethead", False) and not EMB["grid"] and _hcv_(None, "sheethead"):
            sheet_heads(out, cells, merges, bold)
        if not EMB["grid"]:
            _sj.captions(out, cells, merges, _brd, _hcv_(None, "sheetblock"))
            if _hcv_(None, "sheettidy"):
                _ss.numbered_lines(out)
                _ss.figures_stay(out)
        return out

    def table(self, cells, merges, bold, links, rows, cols, page):
        rix = {r: i for i, r in enumerate(rows)}
        cix = {c: i for i, c in enumerate(cols)}
        mstart, covered = {}, set()
        for (r0, c0, r1, c1) in merges:
            if r0 in rix and c0 in cix:
                rr = [r for r in rows if r0 <= r <= r1]
                cc = [c for c in cols if c0 <= c <= c1]
                mstart[(r0, c0)] = (len(rr), len(cc))
                for r in rr:
                    for c in cc:
                        if (r, c) != (r0, c0):
                            covered.add((r, c))
        grid = []
        for r in rows:
            row = []
            for c in cols:
                if (r, c) in covered:
                    continue
                rs, cs = mstart.get((r, c), (1, 1))
                txt = cells.get((r, c), ("", ""))[0]
                kids = [{"t": "p", "text": txt, "role": "paragraph", "page": page,
                         "links": [(txt, links[(r, c)])] if (r, c) in links and txt else None}] if txt else []
                row.append({"r": rix[r], "c": cix[c], "rs": rs, "cs": cs, "header": False, "kids": kids})
            grid.append(row)
        first = [cells.get((rows[0], c)) for c in cols]
        second = [cells.get((rows[1], c)) for c in cols] if len(rows) > 1 else []
        if (all(x is None or x[1] == "s" for x in first) and any(x and x[1] in ("n", "d") for x in second) or
                all(bold.get((rows[0], c), False) for c in cols if (rows[0], c) in cells)) and \
                (len(cols) < 2 or sum(1 for x in first if x and x[0].strip()) > 1 or any(x and x[0].strip() and mstart.get((rows[0], c), (1, 1))[1] > 1 for c, x in zip(cols, first)) or
                 EMB["grid"] or not _hcv_(None, "sheetth")):
            if EMB["grid"] or not _hcv_(None, "sheetspacer") or not _sj.value_row([x for x in first if x is not None]):
                for cell in grid[0]:
                    cell["header"] = True
        if not EMB["grid"] and len(rows) > 2 and _hcv_(None, "sheetth"):
            _nh = _ss.header_rows(rows, cols, cells, {p for p, s in mstart.items() if s[1] > 1})
            for row in grid[:_nh if mstart and _hcv_(None, "sheetthrows") else min(1, _nh)]:
                for cell in row:
                    cell["header"] = True
        return {"t": "table", "rows": grid, "ncols": len(cols), "kind": "sheet", "page": page}

    def drawings(self, srels, page):
        out = []
        for tgt, typ, ext in srels.values():
            if typ != "drawing" or tgt not in self.names:
                continue
            dr = parse_xml(self.z.read(tgt))
            drels = rels(self.z, tgt)
            for anchor in children(dr):
                if ln(anchor) in ("twoCellAnchor", "oneCellAnchor", "absoluteAnchor", "AlternateContent") and not EMB["grid"] and _hcv_(None, "sheettextbox"):
                    out.extend(shape_text(anchor, page))
                cnv = desc(anchor, "cNvPr")
                alt = ((attr(cnv, "descr") or "") + (" " + attr(cnv, "title") if attr(cnv, "title") else "")).strip()
                ch = desc(anchor, "chart")
                if ch is not None:
                    ctgt = drels.get(rid(ch), ("", "", False))[0]
                    b = {"t": "figure", "kind": "chart", "alt": alt, "src": ctgt or None, "page": page}
                    if ctgt in self.names:
                        from .ooxml_chart import chart_xml_to_table
                        try:
                            tab, title = chart_xml_to_table(self.z.read(ctgt), display=EMB["disp"])
                        except Exception:  # noqa: BLE001
                            tab, title = None, ""
                        if tab:
                            b["data"] = tab
                            b["alt"] = alt or ("" if EMB["disp"] else title)
                        if EMB["disp"]:
                            from .ooxml_chart import chart_label_lines
                            try:
                                out.extend({"t": "p", "text": x, "role": "paragraph", "page": page, "in_diagram": True, "chart_lbl": True}
                                           for x in chart_label_lines(self.z.read(ctgt)))
                            except Exception:  # noqa: BLE001
                                pass
                    out.append(b)
                    continue
                blip = desc(anchor, "blip")
                if blip is not None:
                    out.append({"t": "figure", "kind": "image", "alt": alt, "page": page,
                                "src": drels.get(rid(blip, "embed"), ("", "", False))[0] or None})
        return out

    def read(self):
        blocks = []
        per = [self.sheet(name, part, k) for k, (name, part) in enumerate(self.sheets, 1)]
        for bl in generic_sheet_title(drop_blank_sheets(per), getattr(self, "_from_xls", False)):
            blocks.extend(bl)
        return blocks


def read(path):
    r = XlsxReader(path)
    try:
        blocks = r.read()
    finally:
        _sf.LANG[0] = None
    return {"blocks": blocks, "meta": {"title": None, "author": None, "creation date": None, "modification date": None},
            "n_pages": max(1, len(r.sheets)), "page_wh": None, "comments": r.comments, "warnings": r.warnings,
            "cfg": sheet_cfg()}


def sheet_cfg():
    return {"implicit_headings": False, "no_degen": True, **({"hc_pseudofn": False} if _hcv_(None, "sheetraise") else {})}


def sheet_post(blocks):
    if blocks and _hcv_(None, "sheetnoterow"):
        _note_rows(blocks)
    return blocks


def _cell_text(cell):
    return "\n".join((k.get("text") or "") for k in cell.get("kids", []) if k.get("t") == "p").strip()


def _note_rows(blocks):
    i = 0
    while i < len(blocks):
        b = blocks[i]
        i += 1
        if b.get("t") != "table" or b.get("kind") != "sheet" or b.get("caption"):
            continue
        rows = b.get("rows") or []
        nc = b.get("ncols") or 0
        if nc < 2 or len(rows) < 3:
            continue
        last = rows[-1]
        if len(last) != 1 or last[0].get("cs", 1) < nc:
            continue
        txt = _cell_text(last[0])
        if not txt or "\n" in txt or _rx29.match(txt) or not any(ch.isalpha() for ch in txt):
            continue
        body = rows[:-1]
        if sum(1 for r in body if sum(1 for c in r if c.get("kids")) >= 2) * 2 < len(body):
            continue
        if sum(1 for r in body if len(r) == 1) * 2 >= len(body):
            continue
        b["rows"] = body
        blocks.insert(i, {"t": "p", "text": txt, "role": "paragraph", "page": b.get("page"), "style": {"bold": False}, "sheet_note": True})
        i += 1


def _rs_install():
    global read
    from .. import _nat
    from .. import trace as _tr
    rs = _nat.rs
    if rs is None or "xlsx" in _nat.RS_OFF or not hasattr(rs, "xlsx_install"):
        return
    if _hcv_(None, "sheetpy"):
        return
    try:
        read = rs.xlsx_install(read, (_structure_hconv, _tr, EMB, __name__.rpartition(".")[0] + ".ooxml_chart"))
    except Exception:  # noqa: BLE001
        pass


_rs_install()


def _post_wrap(fn):
    def read(path):
        r = fn(path)
        if isinstance(r, dict) and isinstance(r.get("blocks"), list):
            sheet_post(r["blocks"])
        return r
    return read


def _calc_wrap(fn):
    def read(path):
        if _hcv_(None, "sheetcalc"):
            try:
                from . import xlsx_calc
                data = xlsx_calc.fill(path)
            except Exception:  # noqa: BLE001
                data = None
            if data is not None:
                import os
                import tempfile
                fd, tmp = tempfile.mkstemp(suffix=".xlsx")
                try:
                    with os.fdopen(fd, "wb") as f:
                        f.write(data)
                    return fn(tmp)
                finally:
                    try:
                        os.unlink(tmp)
                    except OSError:
                        pass
        return fn(path)
    return read


read = _post_wrap(_calc_wrap(read))
