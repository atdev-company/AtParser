"""Turns chart parts into data tables."""
from lxml import etree
import re as _re_hoist
_rx1 = _re_hoist.compile('"[^"]*"|\\[[^\\]]*\\]|\\\\.|_.|\\*.')
_rx2 = _re_hoist.compile('[0#]')
_rx3 = _re_hoist.compile('"([^"]*)"|\\\\(.)')
_rx4 = _re_hoist.compile('[0#?]')
_rx5 = _re_hoist.compile('[dmyhs]', 2)
_rx6 = _re_hoist.compile('\\[\\$([^\\]-]*)[^\\]]*\\]')
_rx7 = _re_hoist.compile('\\.([0#?]+)')
_rx8 = _re_hoist.compile('(\\d)\\.(\\d+)')

PARSER = etree.XMLParser(resolve_entities=False, no_network=True, huge_tree=True, recover=True)


def ln(el):
    return el.tag.rsplit("}", 1)[-1] if isinstance(el.tag, str) else ""


def _multi_level(el):
    lvls = [x for x in el.iter() if ln(x) == "lvl"]
    if len(lvls) < 2:
        return None
    cols = []
    for lv in lvls:
        d = {}
        for pt in lv:
            if ln(pt) == "pt":
                try:
                    i = int(pt.get("idx", "0"))
                except ValueError:
                    continue
                if 0 <= i < 100000:
                    d[i] = next((x.text for x in pt if ln(x) == "v"), "") or ""
        cols.append(d)
    n = max((max(d) + 1 for d in cols if d), default=0)
    out, last = [], [""] * len(cols)
    for i in range(n):
        for k in range(len(cols) - 1, -1, -1):
            if i in cols[k]:
                last[k] = cols[k][i]
            elif k == 0:
                last[0] = ""
        out.append(" ".join(x for x in last[::-1] if x))
    return out


def _cache(el, fmt=False):
    if el is None:
        return ([], []) if fmt else []
    if ln(el) == "cat" and _hc("chartmulti"):
        ml = _multi_level(el)
        if ml:
            return (ml, [""] * len(ml)) if fmt else ml
    pts = {}
    pfc = {}
    code = ""
    for c in el.iter():
        if ln(c) == "formatCode" and not code:
            code = (c.text or "").strip()
        if ln(c) == "pt":
            try:
                idx = int(c.get("idx", "0"))
            except ValueError:
                if _hc("robust97"):
                    continue
                raise
            if _hc("robust97") and not 0 <= idx < 100000:
                continue
            v = next((x.text for x in c if ln(x) == "v"), "") or ""
            pts[idx] = v
            if c.get("formatCode"):
                pfc[idx] = c.get("formatCode")
    if not pts:
        return ([], []) if fmt else []
    vals = [pts.get(i, "") for i in range(max(pts) + 1)]
    if not fmt:
        return vals
    return vals, [pfc.get(i, code) for i in range(len(vals))]


def _short(f):
    if f == int(f) and abs(f) < 1e15:
        return str(int(f))
    return repr(f)


def _disp(v, code):
    s = _disp0(v, code)
    if isinstance(s, str) and not s.strip() and str(v or "").strip():
        try:
            return _short(float(v))
        except (ValueError, OverflowError):
            return v
    return s


def _disp0(v, code):
    import re
    try:
        x = float(v)
    except (TypeError, ValueError):
        return v
    if x != x or x in (float("inf"), float("-inf")):
        return v
    code = (code or "").strip()
    secs = code.split(";")
    if x < 0 and len(secs) > 1 and secs[1].strip():
        f, x = secs[1], abs(x)
    elif x == 0 and len(secs) > 2 and secs[2].strip():
        f = secs[2]
        if not _rx2.search(_rx1.sub("", f)):
            lit = "".join(a or b for a, b in _rx3.findall(f)).strip()
            if lit:
                return lit
    else:
        f = secs[0]
    core = _rx1.sub("", f)
    if f.strip() in ("", "General", "@") or not _rx4.search(core) and not _rx5.search(core):
        if not _rx4.search(core) and f.strip() not in ("", "General", "@"):
            lit = "".join(a or b for a, b in _rx3.findall(f)).strip()
            if lit:
                return lit
        y = -x if float(v) < 0 < x else x
        if f.strip() == "General":
            y = float("%.15g" % y)
        return _short(y)
    from .xlsx import fmt_number, is_date_fmt
    cur = _rx6.search(f)
    if cur and not is_date_fmt(f):
        d0 = _rx4.search(f)
        f2 = f[:cur.start()] + f[cur.end():]
        s = fmt_number(x, f2)
        s = (cur.group(1) + s) if d0 and cur.start() < d0.start() else (s + cur.group(1))
    else:
        s = fmt_number(x, f)
    if is_date_fmt(f):
        return s
    m = _rx7.search(core)
    if m:
        req = len(m.group(1).rstrip("#?"))
        mm = _rx8.search(s)
        if mm:
            dec = mm.group(2)
            keep = dec.rstrip("0")
            keep = keep if len(keep) >= req else dec[:req]
            s = s[:mm.start(2) - 1] + ("." + keep if keep else "") + s[mm.end(2):]
    return s.strip()


def _hc(name):
    from ..structure import hconv
    return hconv(None, name)


def _num(v, code=None):
    if code is not None and _hc("chartfmt"):
        return _disp(v, code)
    raw = _hc("chartraw")
    try:
        f = float(v)
    except (TypeError, ValueError):
        return v
    if f != f or f in (float("inf"), float("-inf")):
        return v
    if f == int(f) and abs(f) < 1e15:
        return str(int(f))
    return repr(f) if raw else ("%.6g" % f)


def _child(el, name):
    for c in el:
        if ln(c) == name:
            return c
    return None


def chart_xml_to_table(data, display=False):
    disp = display and _hc("chartfmt")
    root = etree.fromstring(data, PARSER)
    title = ""
    for t in root.iter():
        if ln(t) == "title":
            title = " ".join(x.text for x in t.iter() if ln(x) == "t" and x.text).strip()
            break
    series = []
    cats = []
    for s in root.iter():
        if ln(s) != "ser":
            continue
        name = " ".join(_cache(_child(s, "tx"))) if _child(s, "tx") is not None else ""
        if not name:
            tx = _child(s, "tx")
            if tx is not None:
                name = " ".join(x.text for x in tx.iter() if ln(x) == "v" and x.text)
        cat, cfc = _cache(_child(s, "cat"), True)
        if not cat:
            cat, cfc = _cache(_child(s, "xVal"), True)
        if disp and any(cfc):
            cat = [_num(c, f) if f else c for c, f in zip(cat, cfc)]
        val, vfc = _cache(_child(s, "val"), True)
        if not val:
            val, vfc = _cache(_child(s, "yVal"), True)
        val = list(zip(val, vfc))
        if len(cat) > len(cats):
            cats = cat
        series.append((name or ("" if _hc("chartcat") else "계열%d" % (len(series) + 1)), val))
    if not series:
        return None, title
    n = max(len(cats), max(len(v) for _, v in series))
    rows = [[{"r": 0, "c": 0, "rs": 1, "cs": 1, "header": True, "kids": []}] +
            [{"r": 0, "c": j + 1, "rs": 1, "cs": 1, "header": True,
              "kids": [{"t": "p", "text": nm, "role": "paragraph"}]} for j, (nm, _) in enumerate(series)]]
    for i in range(n):
        row = [{"r": i + 1, "c": 0, "rs": 1, "cs": 1, "header": False,
                "kids": [{"t": "p", "text": cats[i] if i < len(cats) else ("" if _hc("chartcat") else str(i + 1)), "role": "paragraph"}]}]
        for j, (_, v) in enumerate(series):
            row.append({"r": i + 1, "c": j + 1, "rs": 1, "cs": 1, "header": False,
                        "kids": [{"t": "p", "text": _num(v[i][0], v[i][1] if disp else None) if i < len(v) else "", "role": "paragraph"}]})
        rows.append(row)
    return {"t": "table", "rows": rows, "ncols": len(series) + 1, "kind": "chart data"}, title


def _ttext(t):
    rich = [x.text for x in t.iter() if ln(x) == "t" and x.text]
    if rich:
        out, cur = [], []
        for p in t.iter():
            if ln(p) == "p":
                cur = "".join(x.text or "" for x in p.iter() if ln(x) == "t").strip()
                if cur:
                    out.append(cur)
        return " ".join(out).strip()
    return " ".join(x.text for x in t.iter() if ln(x) == "v" and x.text).strip()


def label_blocks(labels, data, **at):
    from .. import figvlm
    from ..structure import hconv
    if figvlm.media.get() is None or not hconv(None, "charttlocr"):
        return []
    return [{"t": "p", "text": x, "role": "paragraph", "in_diagram": True, "chart_lbl": True, **at} for x in labels(data)]


def chart_label_lines(data):
    root = etree.fromstring(data, PARSER)
    ch = next((c for c in root.iter() if ln(c) == "chart"), None)
    if ch is None:
        return []
    out = []
    t = _child(ch, "title")
    if t is not None:
        x = _ttext(t)
        if x:
            out.append(x)
    pa = _child(ch, "plotArea")
    for ax in (pa if pa is not None else []):
        if ln(ax) not in ("catAx", "valAx", "dateAx", "serAx"):
            continue
        dl = _child(ax, "delete")
        if dl is not None and dl.get("val", "1") in ("1", "true"):
            continue
        at = _child(ax, "title")
        if at is not None:
            x = _ttext(at)
            if x and x not in out:
                out.append(x)
    return out
