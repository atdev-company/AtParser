"""Reader for binary Excel files."""
import re

from . import xlsx as X
from .xls_biff import Unsupported, parse
from .hwpx import _clean
import re as _re_hoist
_rx1 = _re_hoist.compile('"([^"]*)"|\\\\(.)|(\\[[^\\]]*\\])|(_.|\\*.)|(.)', 16)
_rx2 = _re_hoist.compile('\\?/\\?{8,}')
_rx3 = _re_hoist.compile('[#0?]*')
_rx4 = _re_hoist.compile('^[a-zA-Z][a-zA-Z0-9+.\\-]*://[^/?#]+$')
_rx5 = _re_hoist.compile('%(?![0-9A-Fa-f]{2})')
_rx6 = _re_hoist.compile('[\x00-\x08\x0b\x0c\x0e-\x1f]')
_rx7 = _re_hoist.compile('-?\\d+\\.\\d{7,}')
_rx8 = _re_hoist.compile('\\W+')

_ERR = {0x00: "#NULL!", 0x07: "#DIV/0!", 0x0F: "#VALUE!", 0x17: "#REF!", 0x1D: "#NAME?", 0x24: "#NUM!", 0x2A: "#N/A"}

_LO_BUILTIN = {1: "0", 2: "0.00", 3: "#,##0", 4: "#,##0.00", 9: "0%", 10: "0.00%", 11: "0.00E+00",
               12: "# ?/?", 13: "# ??/??", 14: "[$-409]m/d/yyyy", 15: "[$-409]d\\-mmm\\-yy", 16: "[$-409]d\\-mmm",
               17: "[$-409]mmm\\-yy", 18: "[$-409]h:mm\\ AM/PM", 19: "[$-409]h:mm:ss\\ AM/PM", 20: "[$-409]h:mm",
               21: "[$-409]h:mm:ss", 22: "[$-409]m/d/yyyy\\ h:mm", 27: "[$-409]m/d/yyyy", 28: "[$-409]m/d/yyyy",
               29: "[$-409]m/d/yyyy", 30: "[$-409]m/d/yyyy", 31: "[$-409]m/d/yyyy", 32: "[$-409]h:mm:ss",
               33: "[$-409]h:mm:ss", 34: "[$-409]h:mm:ss", 35: "[$-409]h:mm:ss", 36: "[$-409]m/d/yyyy",
               37: "[$-409]#,##0_);\\(#,##0\\)", 38: "[$-409]#,##0_);[RED]\\(#,##0\\)",
               39: "[$-409]#,##0.00_);\\(#,##0.00\\)", 40: "[$-409]#,##0.00_);[RED]\\(#,##0.00\\)",
               45: "mm:ss", 46: "[h]:mm:ss", 47: "mm:ss.0", 48: "##0.0E+0", 49: "@",
               50: "[$-409]m/d/yyyy", 51: "[$-409]m/d/yyyy", 52: "[$-409]m/d/yyyy", 53: "[$-409]m/d/yyyy",
               54: "[$-409]m/d/yyyy", 55: "[$-409]m/d/yyyy", 56: "[$-409]m/d/yyyy", 57: "[$-409]m/d/yyyy",
               58: "[$-409]m/d/yyyy", 59: "0", 60: "0.00", 61: "#,##0", 62: "#,##0.00",
               63: "[$-409]\\$#,##0_);\"($\"#,##0\\)"}

_COLORS = {"black", "blue", "cyan", "green", "magenta", "red", "white", "yellow"}
_FMT_TOK = _rx1
_NORM = {}
_BIGFRAC = _rx2.search
_PLACEHOLDERS = _rx3


def _norm_format(f):
    r = _NORM.get(f)
    if r is not None:
        return r
    if f.upper() == "GENERAL":
        return "General"
    out, lit = [], []

    def flush():
        if lit:
            t = "".join(lit)
            out.append("\\" + t if len(t) == 1 else '"' + t + '"')
            del lit[:]
    for m in _FMT_TOK.finditer(f):
        q, e, br, sp, ch = m.groups()
        if q is not None:
            lit.append(q)
        elif e is not None:
            lit.append(e)
        elif ch is not None and (ord(ch) > 127 or (ch == " " and lit)):
            lit.append(ch)
        elif ch == "," and out and out[-1][-1:] in ("#", "0", "?") and not lit and \
                1 <= len(_PLACEHOLDERS.match(f, m.end()).group()) <= 2:
            continue
        else:
            flush()
            if br is not None:
                out.append("[" + br[1:-1].upper() + "]" if br[1:-1].lower() in _COLORS else br)
            else:
                out.append(sp or ch)
    flush()
    r = "".join(out)
    if len(_NORM) < 4096:
        _NORM[f] = r
    return r


def lo_format(fid, formats):
    if fid in formats:
        f = formats[fid]
        if _BIGFRAC(f):
            return "General"
        if ";" in f and "[$-F400]" in f:
            return "General"
        return _norm_format(f)
    return _LO_BUILTIN.get(fid, "General")


_HOSTONLY = _rx4.match
_BADPCT = _rx5


def _lo_url(u):
    if any(ch.isspace() for ch in u) or (not u.startswith("mailto:") and any(ord(ch) > 126 for ch in u)):
        return None
    u = _BADPCT.sub("%25", u)
    if _HOSTONLY(u):
        u += "/"
    return u


def _col_letters(c):
    s = ""
    c += 1
    while c:
        c, m = divmod(c - 1, 26)
        s = chr(65 + m) + s
    return s


_CTRL = _rx6
_CTRL_ANY = _CTRL.search


def _ctrl_esc(m):
    if m.group() == "\x00":
        raise Unsupported("NUL character in a string")
    return "_x%04X_" % ord(m.group())


_FITRE = _rx7.fullmatch
_DEC15 = None


def _raised_runs(t, runs, raised):
    if not raised.intersection(runs[1::2]):
        return t
    at = [min(p, len(t)) for p in runs[::2]] + [len(t)]
    return t[:at[0]] + "".join(X._sf.raised(t[a:b]) if f in raised else t[a:b] for a, b, f in zip(at, at[1:], runs[1::2]))


def _num_str(x):
    r = repr(x)
    if "e" in r or "n" in r:
        return "%.15g" % x
    digs = len(r.replace("-", "").replace(".", "").lstrip("0"))
    if digs <= 15:
        return r
    global _DEC15
    if _DEC15 is None:
        import decimal
        _DEC15 = decimal
    D = _DEC15
    d = D.Decimal(r)
    q = D.Decimal(1).scaleb(d.adjusted() - 14)
    return str(d.quantize(q, rounding=D.ROUND_HALF_UP))


class XlsNativeReader(X.XlsxReader):
    def __init__(self, bk):
        self._from_xls = True
        self.figs = {}
        self.bk = bk
        self.sheets = []
        self.warnings = []
        self.comments = []
        self._sheethead = True
        self.date1904 = bk.date1904
        X._sf.LANG[0] = X._sf.script_of(v[1] for sh in bk.sheets for v in sh.cells.values() if v[0] == "s")
        show = self.show = X._hcv_(None, "sheetshow")
        if show:
            X._sf.LANG[0] = X._nf.edition(bk.formats.values(), [bk.charset], X._sf.LANG[0])
        for k, sh in enumerate(bk.sheets):
            if sh.visible != 0:
                self.warnings.append("hidden sheet skipped: %s" % sh.name)
                continue
            self.sheets.append((sh.name, sh))
        self.xf_fmt, self.xf_bold, self.xf_bord, self.xf_bord4 = [], [], [], []
        self.xf_ca = []
        for (font, fmt, bd, wrap, used, is_style, halign, parent) in bk.xfs:
            self.xf_ca.append(halign in (4, 6))
            self.xf_fmt.append(show and fmt not in bk.formats and (X._sf.LANG[0] or fmt in X._nf._IDS) and X._nf.of_id(fmt, X._sf.LANG[0]) or lo_format(fmt, bk.formats))
            fh, wt = bk.fonts[font] if font < len(bk.fonts) else (0, 400)
            self.xf_bold.append(X._szbold(wt >= 600, fh / 20.0 if fh else None))
            l, r, t, b = bd & 15, (bd >> 4) & 15, (bd >> 8) & 15, (bd >> 12) & 15
            self.xf_bord.append((bool(l or r), bool(t or b)))
            self.xf_bord4.append((bool(l), bool(r), bool(t), bool(b)))

    def sheet(self, name, sh, page):
        bk = self.bk
        cells, bold, ghost = {}, {}, set()
        self._bordered = None
        if X._hcv_(None, "sheetspacer"):
            ruled = {i for i, b in enumerate(self.xf_bord) if any(b)}
            self._bordered = {p for p, v in sh.cells.items() if v[2] in ruled} if ruled else set()
        xf_fmt, xf_bold, xf_bord = self.xf_fmt, self.xf_bold, self.xf_bord
        nxf = len(xf_fmt)
        colw = {}
        if X._hcv_(None, "fmtgenfit"):
            for (c0, c1, w, xf, fl) in sh.cols:
                if w > 0:
                    cw = int((w / 256.0 - 1.0 / 256) * 100) / 100.0
                    for q in range(c0, min(c1, 255) + 1):
                        colw[q] = cw
        dcw = (sh.defcolw or 8) + 0.96
        for (r, c), cv in sh.cells.items():
            kind, val, xf = cv[0], cv[1], cv[2]
            if kind == "n":
                f = xf_fmt[xf] if xf < nxf else "General"
                txt = X.fmt_number(_num_str(val), f, bk.date1904)
                k = "d" if X.is_date_fmt(f) else "n"
            elif kind == "s":
                if len(cv) > 3 and bk.raised and X._hcv_(None, "sheetraise"):
                    val = _raised_runs(val, bk.sst_runs.get(cv[3]) or (), bk.raised)
                txt, k = (_CTRL.sub(_ctrl_esc, val) if _CTRL_ANY(val) else val), "s"
                if len(txt) > 32767:
                    txt = txt[:32767]
                if "\r" in txt:
                    txt = txt.replace("\r\n", "\n").replace("\r", "\n")
                a = X._nf.around(xf_fmt[xf]) if self.show and txt and xf < nxf else None
                if a:
                    txt = a[0] + txt + a[1]
            elif kind == "b":
                txt, k = ("TRUE" if val else "FALSE"), "b"
            elif kind == "e":
                txt, k = _ERR.get(val, "#VALUE!"), "e"
            else:
                txt, k = "", "n"
            txt = _clean(txt.replace("\r", "")) if txt else ""
            if k == "n" and colw is not None and kind == "n" and _FITRE(txt or "") and X._hcv_(None, "fmtgenfit"):
                if (xf_fmt[xf] if xf < nxf else "General") in ("General", "GENERAL", ""):
                    _mc = int(colw.get(c, dcw)) - 1
                    _ip = len(txt.split(".")[0])
                    if _mc >= 4 and len(txt) > _mc and _mc > _ip:
                        txt = ("%." + str(_mc - _ip - 1) + "f") % float(txt)
                        txt = txt.rstrip("0").rstrip(".")
            if txt.strip():
                cells[(r, c)] = (txt, k)
                bold[(r, c)] = xf_bold[xf] if xf < nxf else False
                if len(cv) > 3:
                    runs = bk.sst_runs.get(cv[3])
                    if runs and runs[0] == 0 and runs[1] < len(bk.fonts):
                        fh, wt = bk.fonts[runs[1]]
                        bold[(r, c)] = X._szbold(wt >= 600, fh / 20.0 if fh else None)
            elif xf < nxf and all(xf_bord[xf]):
                ghost.add((r, c))
        if cells:
            lim_r = max(k[0] for k in cells) + 30
            lim_c = max(k[1] for k in cells) + 2
            for r, (h, fl) in sh.rows.items():
                if fl & 0x80 and r <= lim_r:
                    rx = (fl >> 16) & 0xFFF
                    if rx < nxf and all(xf_bord[rx]):
                        for c in range(lim_c + 1):
                            if (r, c) not in sh.cells:
                                ghost.add((r, c))
        for (r, c, oid) in sorted(sh.notes, key=lambda n: (n[1], n[0])):
            t = sh.txo.get(oid, "").strip()
            if t:
                self.comments.append({"sheet": name, "cell": _col_letters(c) + str(r + 1), "text": t, "page": page})
        merges = []
        for m in sh.merges:
            if (m[0] != m[2] or m[1] != m[3]) and m not in merges:
                merges.append(m)
        xca = self.xf_ca
        runs = {}
        run = None
        for (r, c) in sorted(k for k, v in sh.cells.items() if v[2] < nxf and xca[v[2]]):
            kind = sh.cells[(r, c)][0]
            if kind != "z":
                run = (r, c)
                runs[run] = c
            elif run is not None and run[0] == r and runs[run] == c - 1:
                runs[run] = c
            else:
                run = None
        for (r, c0), c1 in runs.items():
            if c1 > c0 and (r, c0, r, c1) not in merges:
                merges.append((r, c0, r, c1))
        xb4 = self.xf_bord4
        if merges and cells:
            lim_r = max(k[0] for k in cells) + 30
            lim_c = max(k[1] for k in cells) + 2
            nb = (False, False, False, False)

            def sides(pos):
                e = sh.cells.get(pos)
                return xb4[e[2]] if e is not None and e[2] < nxf else nb
            for (r0, c0, r1, c1) in merges:
                if r0 > lim_r or c0 > lim_c:
                    continue
                box = (sides((r0, c0))[0], sides((r0, c1))[1], sides((r0, c0))[2], sides((r1, c0))[3])
                on = (box[0] or box[1]) and (box[2] or box[3])
                for rr in range(r0, min(r1, lim_r) + 1):
                    for cc in range(c0, min(c1, lim_c) + 1):
                        if (rr, cc) in cells:
                            continue
                        if on:
                            ghost.add((rr, cc))
                        else:
                            ghost.discard((rr, cc))
        hidden_rows = {r for r, (h, fl) in sh.rows.items() if fl & 0x20}
        hidden_cols = set()
        for (c0, c1, w, xf, fl) in sh.cols:
            if fl & 1 or w == 0:
                hidden_cols.update(range(c0, min(c1, 255) + 1))
        dflt_h = (sh.default_row_h or 256) / 20.0
        rowh = {}
        crow = {}
        for (r, c) in sh.cells:
            crow[r] = 1
        for r in set(crow) | set(sh.rows):
            rec = sh.rows.get(r)
            if rec is not None and rec[1] & 0x20:
                continue
            if rec is None:
                rowh[r] = dflt_h
            else:
                h = (rec[0] & 0x7FFF) / 20.0
                if r in crow or rec[1] & 0x40 or abs(h - dflt_h) > 0.01:
                    rowh[r] = h
        links = {}
        for (r0, r1, c0, c1), u in sh.links.items():
            u = _lo_url(u)
            if not u:
                continue
            if (r1 - r0 + 1) * (c1 - c0 + 1) <= len(cells):
                cand = ((rr, cc) for rr in range(r0, r1 + 1) for cc in range(c0, c1 + 1))
            else:
                cand = (p for p in cells if r0 <= p[0] <= r1 and c0 <= p[1] <= c1)
            for p in cand:
                v = sh.cells.get(p)
                if v is not None and v[0] == "s" and p in cells and p not in sh.fcells:
                    links[p] = u
        blocks = [{"t": "p", "text": name, "role": "paragraph", "outline": 1, "style": {"bold": True},
                   "page": page, "sheet_name": True}]
        gaps = X.spacer_rows(rowh, cells, dflt_h)
        blocks.extend(self.regions(cells, merges, bold, links, page, hidden_rows, hidden_cols, gaps, ghost))
        if X._hcv_(None, "sheethead") and blocks and blocks[0].get("sheet_name"):
            _nn = _rx8.sub("", blocks[0].get("text", "")).lower()
            for _b in blocks[1:]:
                if _b.get("sheet_head") and len(_nn) >= 3 and _rx8.sub("", _b.get("text", "")).lower() in (_nn, ):
                    for _k in ("outline", "sheet_head"):
                        _b.pop(_k, None)
        items = self.figs.get(id(sh))
        if items:
            tb, figs = [], []
            for it in items:
                if it[0] == "t":
                    if not X.EMB["grid"] and X._hcv_(None, "sheettextbox"):
                        for t in it[2].split("\n"):
                            t = _clean(t).strip()
                            if t:
                                tb.append({"t": "p", "text": t, "role": "paragraph", "page": page, "style": {"bold": False},
                                           "row0": it[1], "textbox": True})
                else:
                    figs.append({"t": "figure", "kind": "image", "alt": it[3] or "", "page": page, "src": "xl/media/image%d.%s" % (it[1], it[2])})
            for b in tb:
                at = len(blocks)
                for i, x in enumerate(blocks):
                    if i and x.get("row0", 10 ** 9) is not None and x.get("row0", 10 ** 9) > b["row0"] and not x.get("textbox"):
                        at = i
                        break
                blocks.insert(at, b)
            blocks.extend(figs)
        return blocks

    def read(self):
        blocks = []
        per = [self.sheet(name, sh, k) for k, (name, sh) in enumerate(self.sheets, 1)]
        for bl in X.generic_sheet_title(X.drop_blank_sheets(per), True):
            blocks.extend(bl)
        return blocks


def apply_formulas(bk):
    from . import xls_formula as F
    ev = F.Evaluator(bk)
    bad = []
    for si, sh in enumerate(bk.sheets):
        if not sh.fcells or sh.stype != 0:
            continue
        for (r, c) in sh.fcells:
            cv = sh.cells[(r, c)]
            try:
                v = ev.formula_cell(si, r, c)
            except F.NoEval as e:
                bad.append((si, r, c, str(e)))
                continue
            except (RecursionError, ArithmeticError, ValueError, IndexError, TypeError, KeyError) as e:
                bad.append((si, r, c, "eval error " + type(e).__name__))
                continue
            xf = cv[2]
            if isinstance(v, bool):
                sh.cells[(r, c)] = ("b", v, xf)
            elif isinstance(v, float):
                sh.cells[(r, c)] = ("n", v, xf)
            elif isinstance(v, str):
                sh.cells[(r, c)] = ("s", v, xf)
            elif isinstance(v, F.Err):
                sh.cells[(r, c)] = ("e", v.code, xf)
            else:
                sh.cells[(r, c)] = ("n", 0.0, xf)
    return bad


_HARD_FIDS = {74, 221, 78, 148, 63, 141, 140,
              60, 61, 62,
              49, 50, 51, 52, 83, 164, 165, 252,
              255, 121, 163, 358,
              14, 353}
_SOFT_PREFIX = ("formula continues", "criterion", "text ordering criterion", "shared formula master missing")
_RFID = re.compile(r"^(?:volatile )?function (\d+)$")


def _soft(reason):
    m = _RFID.match(reason)
    if m:
        return reason[0] == "f" and int(m.group(1)) not in _HARD_FIDS
    return reason.startswith(_SOFT_PREFIX)


def read(path):
    bk = parse(path)
    figs = {}
    if any(sh.has_drawing or sh.stype != 0 for sh in bk.sheets):
        from . import xls_draw
        figs = xls_draw.figures(bk)
    if any(sh.fcells for sh in bk.sheets):
        bad = apply_formulas(bk)
        for b in bad:
            if not _soft(b[3]):
                raise Unsupported("formula not evaluated: %s" % (b[3],))
    r = XlsNativeReader(bk)
    r.figs = {id(bk.sheets[si]): v for si, v in figs.items()}
    try:
        blocks = X.sheet_post(r.read())
    finally:
        X._sf.LANG[0] = None
    return {"blocks": blocks, "meta": {"title": None, "author": None, "creation date": None, "modification date": None},
            "n_pages": max(1, len(r.sheets)), "page_wh": None, "comments": r.comments, "warnings": r.warnings + ["native BIFF reader (xls)"],
            "cfg": X.sheet_cfg()}


def _rs_install():
    global read
    from .. import _nat
    from .. import trace as _tr
    rs = _nat.rs
    if rs is None or "xls" in _nat.RS_OFF or not hasattr(rs, "xls_install"):
        return
    if X._hcv_(None, "sheetpy"):
        return
    try:
        read = rs.xls_install(read, (X._hcv_, _tr, X.EMB))
    except Exception:  # noqa: BLE001
        pass


_rs_install()


read = X._post_wrap(read)
