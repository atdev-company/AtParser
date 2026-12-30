"""Reader for DOCX files."""
import posixpath
import re
import zipfile
from .. import zipsalv

from .. import docmark, drawlabels, figvlm, numfmt
from ..omml import omml_to_latex
from ..trace import fire
from ..xmlutil import _LN, _lname, attr, child, children, desc, ln, parse_xml, rels
from .hwpx import _clean
from ..structure import hconv as _structure_hconv  # noqa: E402
import re as _re_hoist
_rx1 = _re_hoist.compile('^(?:toc|contents?|table of contents|목차|目次)\\s*([1-9])$', 2)
_rx2 = _re_hoist.compile('^(\\d{1,3})\\.\\s+(?=\\S)')
_rx3 = _re_hoist.compile('(?:\\d{1,4}|[ivxlcdm]{1,6})', 2)
_rx4 = _re_hoist.compile('\\s*[.\\u2026\\u00b7]{3,}\\s*(?:\\d{1,4}|[ivxlcdm]{1,6})?\\s*$', 2)
_rx5 = _re_hoist.compile('^(?:heading|제목|titre|überschrift|encabezado|见出し)\\s*(\\d)$', 2)
_rx6 = _re_hoist.compile('[.。]\\s*$')
_rx7 = _re_hoist.compile('(?i)©|copyright|\x08page\x08|\\d+\\s*(?:/|of)\\s*\\d+|\x08all rights\x08|confidential|페이지')
_rx8 = _re_hoist.compile('%(\\d)')
_rx9 = _re_hoist.compile('[^\\W\\d_]')
_rx10 = _re_hoist.compile('\\t+')
_rx11 = _re_hoist.compile('HYPERLINK\\s+"([^"]+)"')
_rx12 = _re_hoist.compile('[\\d*†‡]+')
_rx13 = _re_hoist.compile('\\d{1,3}')

TOC_NAME = _rx1
TOC_ORD = _rx2
TOC_PAGE = _rx3
TOC_LEADER = _rx4


def _toc_clean(body):
    t = body.strip()
    if "\t" in t:
        parts = [x.strip() for x in t.split("\t")]
        while len(parts) > 1 and (not parts[-1] or TOC_PAGE.fullmatch(parts[-1].strip(" .\u2026\u00b7"))):
            parts.pop()
        t = " ".join(x for x in parts if x)
    return TOC_LEADER.sub("", t).strip()


HEADING_NAME = _rx5
NUMFMT = {"decimal": "DIGIT", "upperRoman": "ROMAN_CAPITAL", "lowerRoman": "ROMAN_SMALL", "upperLetter": "LATIN_CAPITAL",
          "lowerLetter": "LATIN_SMALL", "ganada": "HANGUL_SYLLABLE", "chosung": "HANGUL_JAMO",
          "decimalEnclosedCircle": "CIRCLED_DIGIT", "koreanDigital": "KOREAN_DIGITAL", "koreanCounting": "KOREAN_COUNTING",
          "koreanLegal": "KOREAN_COUNTING", "koreanDigital2": "KOREAN_DIGITAL",
          "ideographDigital": "IDEOGRAPH", "decimalZero": "DIGIT", "none": "NONE", "bullet": "BULLET"}


SYM = {0xF0A8: "☐", 0xF06F: "☐", 0xF071: "❑", 0xF0FE: "☑", 0xF0FD: "☒", 0xF078: "☒", 0xF0FC: "✓", 0xF0FB: "✗",
       0xF0A7: "▪", 0xF0B7: "•", 0xF06E: "■", 0xF076: "❖", 0xF0D8: "➢", 0xF0E0: "→", 0xF0A1: "○", 0xF06C: "●"}


def _unwrap(el, name):
    for c in children(el):
        n = ln(c)
        if n == name:
            yield c
        elif n == "sdt":
            yield from _unwrap(child(c, "sdtContent"), name)
        elif n in ("customXml", "sdtContent"):
            yield from _unwrap(c, name)


def _on(el, default=False):
    if el is None:
        return default
    v = attr(el, "val")
    return v not in ("0", "false", "off")


def _n(x, d=0):
    try:
        return int(x)
    except (ValueError, TypeError):
        hconv = _structure_hconv
        if not hconv(None, "docxfloat"):
            raise
        try:
            return int(float(x))
        except (ValueError, TypeError, OverflowError):
            return d


def _caps_on(st):
    hconv = _structure_hconv
    if st.get("smallCaps") and not st.get("caps") and hconv(None, "docxscaps"):
        return False
    return (st.get("caps") and hconv(None, "caps")) or (st.get("smallCaps") and hconv(None, "smallcaps"))


def _placeholder(sdt):
    pr = child(sdt, "sdtPr")
    return pr is not None and _on(child(pr, "showingPlcHdr"))


_HCONV = []


def _hc_dx(name):
    if not _HCONV:
        hconv = _structure_hconv
        _HCONV.append(hconv)
        globals()['_hc_dx'] = __import__("functools").partial(hconv, None)
    return _HCONV[0](None, name)


def _drop_slivers(grid, widths, ncols):
    if not widths or len(widths) != ncols or sum(widths) <= 0:
        return grid, ncols
    tot = sum(widths)
    alone = {c["c"] for g in grid for c in g if c["cs"] == 1}
    drop = {j for j, w in enumerate(widths) if w < (0.01 if _hc_dx("sliver24") else 0.03 if _hc_dx("sliver3") else 0.015) * tot and j not in alone}
    if not drop:
        return grid, ncols
    newc = {}
    k = 0
    for j in range(ncols):
        newc[j] = k
        if j not in drop:
            k += 1
    for g in grid:
        for c in g:
            end = c["c"] + c["cs"]
            covered = [j for j in range(c["c"], end) if j not in drop]
            c["cs"] = max(1, len(covered))
            c["c"] = newc[covered[0]] if covered else newc[c["c"]]
    fire("r-sliver", "", dropped=len(drop))
    return grid, ncols - len(drop)


def _cell_empty(c):
    return not any((k.get("t") != "p") or (k.get("text") or "").strip() for k in c.get("kids") or [])


def _drop_empty_last_col(grid, ncols):
    if ncols < 2 or not grid:
        return grid, ncols
    last = []
    for row in grid:
        cs = [c for c in row if c["c"] + c["cs"] == ncols]
        if not cs:
            continue
        c = cs[0]
        if c["cs"] != 1 or not _cell_empty(c):
            return grid, ncols
        last.append(c)
    if not last:
        return grid, ncols
    ids = {id(c) for c in last}
    grid = [[c for c in row if id(c) not in ids] for row in grid]
    return grid, ncols - 1


def _fw_cell(row, ncols):
    full = [c for c in row if not _cell_empty(c)]
    if len(full) != 1 or full[0]["rs"] != 1:
        return None
    c = full[0]
    if c["cs"] < max(2, ncols - 1) or any(x["rs"] != 1 for x in row):
        return None
    return c


def _split_fullwidth_tail(grid, ncols):
    if ncols < 2 or len(grid) < 4:
        return None
    fw = [_fw_cell(row, ncols) for row in grid]
    runs, k = [], 0
    while k < len(grid):
        if fw[k] is not None:
            j = k
            while j < len(grid) and fw[j] is not None:
                j += 1
            txt = sum(len(x.get("text") or "") for i in range(k, j) for x in fw[i].get("kids") or [] if x.get("t") == "p")
            if j - k >= 2 and txt >= 60:
                runs.append((k, j))
            k = j
        else:
            k += 1
    if not runs:
        return None
    multi = sum(1 for i, row in enumerate(grid) if fw[i] is None and sum(1 for c in row if not _cell_empty(c)) >= 2)
    if multi < 2:
        return None
    for a, b in runs:
        for cut in (a, b):
            if any(c["r"] < cut < c["r"] + c["rs"] for row in grid for c in row):
                return None
    items, last = [], 0
    for a, b in runs + [(len(grid), len(grid))]:
        seg = grid[last:a]
        if seg:
            seg = [[dict(c) for c in g] for g in seg]
            for ri, g in enumerate(seg):
                for c in g:
                    c["r"] = ri
            seg, nc2 = _min_grid(seg, ncols)
            if _hc_dx("dxemptycol"):
                seg, nc2 = _drop_empty_last_col(seg, nc2)
                seg, nc2 = _min_grid(seg, nc2)
            items.append({"t": "table", "rows": seg, "ncols": nc2, "kind": "native"})
        for i in range(a, b):
            for x in fw[i].get("kids") or []:
                x.pop("in_cell", None)
                items.append(x)
        last = b
    return None, items

def _min_grid(grid, ncols):
    cells = [c for g in grid for c in g]
    if not cells:
        return grid, ncols
    used = sorted({c["c"] for c in cells} | {c["c"] + c["cs"] for c in cells})
    if len(used) - 1 == ncols and used[0] == 0:
        return grid, ncols
    idx = {b: i for i, b in enumerate(used)}
    for c in cells:
        a, b = idx[c["c"]], idx[c["c"] + c["cs"]]
        c["c"], c["cs"] = a, b - a
    fire("r-gridmin", "", dropped=ncols - (len(used) - 1))
    return grid, len(used) - 1


def _drop_spacer_rows(grid):
    out = []
    for g in grid:
        empty = all(not any(k.get("text", "").strip() or k["t"] != "p" for k in c["kids"]) for c in g)
        borderless = all(c.get("bv") is not None and not c["bv"][2] and not c["bv"][3] for c in g)
        if g and empty and borderless and len(grid) > 2 and not any(c["rs"] > 1 for c in g):
            fire("r-spacer", "")
            continue
        out.append(g)
    for i, g in enumerate(out):
        for c in g:
            c["r"] = i
    return out


_LEGACY_DOC = [False]
_HF_SENT = _rx6
_HF_FURN = _rx7


def _all_pictures():
    return figvlm.media.get() is not None and _hc_dx("docxpics")


def _more_pictures(path):
    try:
        with zipfile.ZipFile(path) as z:
            names = z.namelist()
            return any("/diagrams/data" in n for n in names) or any(re.search(rb":(?:blip|imagedata) ", z.read(n)) for n in names if re.search(r"(?:header|footer)\d*\.xml$", n)) or \
                any(d.count(b":blip ") > 1 or b":blip " in d and b"txbxContent" in d for d in re.findall(rb"<w:drawing\b.*?</w:drawing>", z.read("word/document.xml"), re.S))
    except (KeyError, OSError, RuntimeError, ValueError, zipfile.BadZipFile):
        return False


def _hf_table(path):
    try:
        with zipfile.ZipFile(path) as z:
            return any(re.search(rb"<w:tbl[ >]", z.read(n)) for n in z.namelist() if re.search(r"(?:header|footer)\d*\.xml$", n))
    except (OSError, RuntimeError, ValueError, zipfile.BadZipFile):
        return False


_BTN = (b"MACROBUTTON", "MACROBUTTON".encode("utf-16-le"))
_BUTTON = re.compile(r"^\s*(?:MACROBUTTON|GOTOBUTTON)\s+\S+\s+(\S.*?)\s*$", re.S)


def button_text(instr):
    from ..structure import hconv
    m = _BUTTON.match(instr or "")
    if m is None or not hconv(None, "fldbutton"):
        return ""
    t = m.group(1)
    return t[1:-1] if len(t) > 2 and t[0] == t[-1] == '"' else t


_rxwt = re.compile(rb"<w:t(?:\s[^>]*)?>([^<]*)<")


def _hf_prose(d):
    return len(d) > 300 and sum(len(b"".join(_rxwt.findall(p)).split()) >= 12 for p in d.split(b"</w:p>")) >= 3


class Styles:
    def __init__(self, root):
        self.st = {}
        self.default_r = {"size": 10.0, "bold": False, "italic": False, "color": "#000000", "font": ""}
        self.default_para = None
        self._cache = {}
        if root is None:
            return
        dd = desc(root, "docDefaults")
        if dd is not None:
            rpr = desc(dd, "rPr")
            self.default_r = self._rpr(rpr, dict(self.default_r))
        for s in children(root, "style"):
            sid = attr(s, "styleId")
            nm = child(s, "name")
            d = {"type": attr(s, "type"), "name": attr(nm, "val", sid) if nm is not None else sid,
                 "based": attr(child(s, "basedOn"), "val"), "rpr": child(s, "rPr"), "ppr": child(s, "pPr"),
                 "tblBorders": desc(child(s, "tblPr"), "tblBorders") if child(s, "tblPr") is not None else None}
            self.st[sid] = d
            if d["type"] == "paragraph" and attr(s, "default") in ("1", "true"):
                self.default_para = sid
        self._cache = {}

    @staticmethod
    def _rpr(rpr, base):
        if rpr is None:
            return base
        kd = {}
        for c in rpr:
            t = c.tag
            try:
                nm = _LN[t]
            except KeyError:
                nm = _lname(t)
            if nm not in kd:
                kd[nm] = c
        if not kd:
            return base
        sz = kd.get("sz")
        if sz is not None:
            v = attr(sz, "val")
            if v:
                try:
                    base["size"] = int(v) / 2.0
                except ValueError:
                    pass
        b = kd.get("b")
        if b is not None:
            base["bold"] = _on(b)
        i = kd.get("i")
        if i is not None:
            base["italic"] = _on(i)
        c = kd.get("color")
        if c is not None:
            v = attr(c, "val")
            if v and v != "auto":
                base["color"] = "#" + v
        f = kd.get("rFonts")
        if f is not None:
            base["font"] = attr(f, "eastAsia") or attr(f, "ascii") or attr(f, "hAnsi") or base.get("font", "")
        va = kd.get("vertAlign")
        if va is not None:
            base["valign"] = attr(va, "val")
        pos = kd.get("position")
        if pos is not None and attr(pos, "val", "0").lstrip("-").isdigit():
            base["raise"] = int(attr(pos, "val", "0"))
        vanish = kd.get("vanish")
        if vanish is not None:
            base["hidden"] = _on(vanish)
        for tag in ("caps", "smallCaps"):
            e = kd.get(tag)
            if e is not None:
                base[tag] = _on(e)
        return base

    def chain(self, sid):
        out, seen = [], set()
        while sid and sid in self.st and sid not in seen:
            seen.add(sid)
            out.append(self.st[sid])
            sid = self.st[sid]["based"]
        return out[::-1]

    def run_style(self, psid, rsid):
        key = (psid, rsid)
        if key in self._cache:
            return dict(self._cache[key])
        d = dict(self.default_r)
        for s in self.chain(psid):
            d = self._rpr(s["rpr"], d)
        for s in self.chain(rsid):
            d = self._rpr(s["rpr"], d)
        self._cache[key] = dict(d)
        return d

    def para_prop(self, psid, name):
        for s in self.chain(psid)[::-1]:
            if s["ppr"] is not None:
                c = child(s["ppr"], name)
                if c is not None:
                    return c
        return None

    def table_borders(self, sid):
        for st in self.chain(sid)[::-1]:
            if st.get("tblBorders") is not None:
                return st["tblBorders"]
        return None

    def name(self, sid):
        return (self.st.get(sid) or {}).get("name", "") or ""


class Numbering:
    def __init__(self, root):
        self.abs, self.num = {}, {}
        if root is None:
            return
        for a in children(root, "abstractNum"):
            lv = {}
            link = attr(child(a, "numStyleLink"), "val")
            for l in children(a, "lvl"):
                il = _n(attr(l, "ilvl", "0"))
                ind = desc(child(l, "pPr"), "ind")
                lv[il] = {"fmt": attr(child(l, "numFmt"), "val", "decimal"), "text": attr(child(l, "lvlText"), "val", ""),
                          "start": _n(attr(child(l, "start"), "val", "1") or 1, 1),
                          "left": _n(attr(ind, "left", attr(ind, "start", "0")) or 0) if ind is not None else 0}
            self.abs[attr(a, "abstractNumId")] = {"lvls": lv, "link": link}
        for n in children(root, "num"):
            ov = {}
            for o in children(n, "lvlOverride"):
                so = child(o, "startOverride")
                if so is not None:
                    ov[_n(attr(o, "ilvl", "0"))] = _n(attr(so, "val", "1"), 1)
            self.num[attr(n, "numId")] = {"abs": attr(child(n, "abstractNumId"), "val"), "ov": ov}
        self.cnt = {}
        self.last_num = {}

    def level(self, numId, ilvl):
        n = self.num.get(numId)
        if not n:
            return None
        a = self.abs.get(n["abs"])
        if not a:
            return None
        return a["lvls"].get(ilvl)

    def label(self, numId, ilvl):
        n = self.num.get(numId)
        lv = self.level(numId, ilvl)
        if not n or not lv:
            return "", False, 0
        absid = n["abs"]
        cnt = self.cnt.setdefault(absid, {})
        last = self.last_num.get(absid)
        if last != numId:
            self.last_num[absid] = numId
            if last is not None and n["ov"]:
                for k, v in n["ov"].items():
                    cnt[k] = v - 1
                    for k2 in list(cnt):
                        if k2 > k:
                            del cnt[k2]
        if ilvl not in cnt:
            cnt[ilvl] = n["ov"].get(ilvl, lv["start"]) - 1
        cnt[ilvl] += 1
        for k in list(cnt):
            if k > ilvl:
                del cnt[k]
        if lv["fmt"] == "bullet":
            ch = lv["text"] or "•"
            return ("•" if (not ch.strip() or ord(ch[0]) >= 0xF000) else ch), True, lv["left"]
        a = self.abs[absid]["lvls"]

        def rep(m):
            k = int(m.group(1)) - 1
            l2 = a.get(k, lv)
            v = cnt.get(k, l2["start"])
            return numfmt.fmt(v, NUMFMT.get(l2["fmt"], "DIGIT"))
        return _rx8.sub(rep, lv["text"]), False, lv["left"]


class Ctx:
    def __init__(self):
        self.page = 1
        self.notes = []
        self.endnotes = []
        self.fn = 0
        self.en = 0


class DocxReader:
    _npara = _ndraw = 0

    def __init__(self, path):
        self.z = zipsalv.open_zip(path)
        self.names = set(self.z.namelist())
        ct = parse_xml(self.z.read("[Content_Types].xml")) if "[Content_Types].xml" in self.names else None
        main = "word/document.xml"
        if ct is not None:
            for o in ct:
                if (o.get("ContentType") or "").endswith("document.main+xml"):
                    main = o.get("PartName", "/word/document.xml").lstrip("/")
        self.main = main
        self.rels = rels(self.z, main)
        self.styles = Styles(self._part_by_type("styles"))
        self.numbering = Numbering(self._part_by_type("numbering"))
        self.fn_parts = self._notes("footnotes", "footnote")
        self.en_parts = self._notes("endnotes", "endnote")
        self.comment_parts = self._notes("comments", "comment")
        self.comments = []
        self.warnings = []
        self.page_wh = None
        self.has_lrpb = b"lastRenderedPageBreak" in self.z.read(self.main)

    def _part_by_type(self, typ):
        for rid, (tgt, t, ext) in self.rels.items():
            if t == typ and not ext and tgt in self.names:
                return parse_xml(self.z.read(tgt))
        return None

    def _notes(self, typ, tag):
        root = self._part_by_type(typ)
        out = {}
        if root is not None:
            for n in children(root, tag):
                out[attr(n, "id")] = n
        return out

    def read(self):
        root = parse_xml(self.z.read(self.main))
        body = desc(root, "body")
        ctx = Ctx()
        blocks = []
        sp = child(body, "sectPr") if body is not None else None
        pg = child(sp, "pgSz")
        if pg is not None and attr(pg, "w"):
            self.page_wh = (_n(attr(pg, "w")) / 20.0, _n(attr(pg, "h", "16838"), 16838) / 20.0)
        self.header_titles = []
        self.footer_keep = []
        self._hf_said = set()
        self._sectail = {}
        self._chrome(body, ctx, blocks)
        if body is not None and _all_pictures():
            self._hf_pictures(body, blocks)
        blocks.extend(self.header_titles)
        self.container(body, ctx, blocks, top=True)
        blocks.extend(ctx.endnotes)
        for v in self._sectail.values():
            self.footer_keep.extend(v)
        if self.footer_keep:
            for b in self.footer_keep:
                b["page"] = ctx.page
            blocks.extend(self.footer_keep)
        return blocks, ctx

    def _hf_pages(self, body):
        sps = list(body.iter("{*}sectPr")) if body is not None else []
        if len(sps) < 2 or not _hc_dx("hfpage"):
            return {}
        parts = [{(ln(r), attr(r, "type", "default")): self.rels[attr(r, "id")][0] for r in sp if ln(r) in ("headerReference", "footerReference") and
                  attr(r, "id") in self.rels} for sp in sps]
        used = [n for q in parts for n in q.values()]
        own, k = [0] * len(sps), 0
        for c in body:
            own[min(k, len(sps) - 1)] += sum(len((x.text or "").split()) for x in c.iter("{*}t"))
            k += sum(1 for _ in c.iter("{*}sectPr"))
        out, said = {}, []
        for i, q in enumerate(parts):
            for key in sorted(q, key=lambda x: (x[0], x[1] == "even")):
                n = q[key]
                if n in out or used.count(n) > 1 or n not in self.names or not _hf_prose(self.z.read(n)):
                    continue
                t = [" ".join("".join(x.text or "" for x in p.iter("{*}t")).split()) for p in parse_xml(self.z.read(n)).iter("{*}p") if not any(ln(a) == "Fallback" for a in p.iterancestors())]
                e = next((j for j in range(i + 1, len(sps)) if key in parts[j]), len(sps))
                if sum(len(x.split()) >= 12 for x in t) < 3 or sum(own[i:e]) >= sum(len(x.split()) for x in t):
                    continue
                if sum(x in said for x in t) * 2 < len(t):
                    out[n] = sps[i]
                    said += t
        return out

    def _chrome(self, body, ctx, blocks):
        seen = set()
        pages = self._hf_pages(body)
        first_sp = next(body.iter("{*}sectPr"), None) if body is not None else None
        for sp in body.iter("{*}sectPr") if body is not None else []:
            for ref in sp:
                if ln(ref) in ("headerReference", "footerReference"):
                    tgt = self.rels.get(attr(ref, "id"))
                    if not tgt or tgt[0] not in self.names or tgt[0] in seen:
                        continue
                    seen.add(tgt[0])
                    root = parse_xml(self.z.read(tgt[0]))
                    tmp = []
                    cand = ln(ref) == "headerReference" and attr(ref, "type") == "first" and _hc_dx("fhdr") and \
                        any(ln(x) == "titlePg" for x in sp) and sp is first_sp
                    keep = self.rels
                    if cand:
                        try:
                            self.rels = rels(self.z, tgt[0])
                        except Exception:  # noqa: BLE001
                            self.rels = keep
                    try:
                        self.container(root, ctx, tmp, top=False)
                    finally:
                        self.rels = keep
                    if tgt[0] in pages:
                        self._sectail.setdefault(pages[tgt[0]], []).extend(b for b in tmp if b["t"] != "p" or b.get("text", "").strip())
                        fire("r-hfpage", next((b["text"] for b in tmp if b["t"] == "p"), "table"))
                        continue
                    if _LEGACY_DOC[0] and _hc_dx("hftab"):
                        self._hf_tables(tmp, blocks if ln(ref) == "headerReference" else self.footer_keep)
                    txt = "\n".join(b.get("text", "") for b in tmp if b["t"] == "p")
                    if ln(ref) == "headerReference" and not self.header_titles:
                        body = self.styles.run_style(self.styles.default_para, None).get("size", 11.0)
                        for b in tmp:
                            if b["t"] == "p" and (b.get("style") or {}).get("size", 0) >= 1.5 * body and \
                                    len(b.get("text", "")) <= 150 and b.get("text", "").strip():
                                self.header_titles.append(dict(b, outline=1, page=1, role="paragraph", hdrtitle=True))
                                fire("r-headtitle", b["text"])
                    if cand:
                        paras = [b for b in tmp if b["t"] == "p" and b.get("text", "").strip()]
                        if len(paras) >= 3:
                            for b in tmp:
                                if b["t"] == "p" and not b.get("text", "").strip():
                                    continue
                                blocks.append(dict(b, role="paragraph", page=1, fhdr=True))
                            fire("r-fhdr", txt[:60])
                            continue
                    if _LEGACY_DOC[0] and _hc_dx("dochf"):
                        _keep = [b for b in tmp if b["t"] == "p" and _HF_SENT.search(b.get("text", "").strip()) and
                                 len(_rx9.findall(b.get("text", ""))) >= 12 and not _HF_FURN.search(b.get("text", ""))]
                        if _keep:
                            for b in _keep:
                                if ln(ref) == "footerReference" and _hc_dx("dochfend"):
                                    self.footer_keep.append(dict(b, role="paragraph", page=1, hfsent=True))
                                else:
                                    blocks.append(dict(b, role="paragraph", page=1, hfsent=True))
                            fire("r-dochf", _keep[0].get("text", "")[:60])
                            tmp = [b for b in tmp if b not in _keep]
                            txt = "\n".join(b.get("text", "") for b in tmp if b["t"] == "p")
                    if txt.strip():
                        blocks.append({"t": "p", "text": txt.strip(), "role": "header" if ln(ref) == "headerReference" else "footer",
                                       "style": {}, "page": 1})

    def _hf_tables(self, tmp, out):
        for b in tmp:
            lines = [k for row in b["rows"] for c in row for k in c["kids"] if k.get("t") == "p" and k.get("text", "").strip()] if b["t"] == "table" else []
            says = next((k["text"] for k in lines if docmark._says(k["text"].strip()) and not _HF_FURN.search(k["text"])), None)
            if says and 2 * sum(k["text"] in self._hf_said for k in lines) < len(lines):
                self._hf_said.update(k["text"] for k in lines)
                out.extend(dict(k, role="paragraph", page=1, hfsent=True, aside="tail" if out is self.footer_keep else "head") for k in lines)
                fire("r-hftab", says[:60])

    def _hf_pictures(self, body, out):
        same = lambda src: (self.z.getinfo(src).CRC, self.z.getinfo(src).file_size)  # noqa: E731
        ids = {attr(b, "embed") or attr(b, "id") for b in body.iter("{*}blip", "{*}imagedata")}
        said = {same(self.rels[i][0]) for i in ids if i in self.rels and self.rels[i][0] in self.names}
        even = b"evenAndOddHeaders" in (self.z.read("word/settings.xml") if "word/settings.xml" in self.names else b"")
        refs = [(attr(ref, "type") != "first", n, ref) for n, sp in enumerate(body.iter("{*}sectPr")) for ref in sp if ln(ref) in ("headerReference", "footerReference")
                and (attr(ref, "type") == "default" or _LEGACY_DOC[0] or (even if attr(ref, "type") == "even" else child(sp, "titlePg") is not None))]
        for _, _, ref in sorted(refs, key=lambda x: x[:2]):
            part, keep, found = (self.rels.get(attr(ref, "id")) or ("",))[0], self.rels, []
            if part not in self.names:
                continue
            own = posixpath.join(posixpath.dirname(part), "_rels", posixpath.basename(part) + ".rels")
            self.rels = rels(self.z, part) if own in self.names else keep
            try:
                for el in parse_xml(self.z.read(part)).iter("{*}drawing", "{*}pict"):
                    if not any(ln(a) in ("Fallback", "txbxContent") for a in el.iterancestors()):
                        found += self.drawing(el, Ctx()) if ln(el) == "drawing" else self.vml(el, Ctx())
            finally:
                self.rels = keep
            for b in found:
                g = b.get("geom")
                if b["t"] == "figure" and b["kind"] == "image" and b["src"] in self.names and same(b["src"]) not in said and not (g and min(g["w_pt"], g["h_pt"]) < figvlm.LINE):
                    said.add(same(b["src"]))
                    head = ln(ref) == "headerReference"
                    (out if head else self.footer_keep).append(dict(b, page=1, aside="head" if head else "tail"))
                    fire("r-hfpics", b["src"])

    def container(self, el, ctx, out, top=False):
        for c in children(el):
            n = ln(c)
            if n == "p":
                start = ctx.page
                res = self.para(c, ctx, top)
                for b in res:
                    b.setdefault("page", start)
                if top and _hc_dx("tabsep24"):
                    if res:
                        self._gap = [0, False]
                    else:
                        g = getattr(self, "_gap", None) or [0, False]
                        self._gap = [g[0] + 1, g[1] or ctx.page > start]
                out.extend(res)
                if top and ctx.notes:
                    for nb in ctx.notes:
                        nb["page"] = ctx.page
                    out.extend(ctx.notes)
                    ctx.notes = []
                if top and self._sectail:
                    for sp in c.iter("{*}sectPr"):
                        out.extend(dict(b, page=ctx.page) for b in self._sectail.pop(sp, ()))
            elif n == "tbl":
                t = self.table(c, ctx)
                if t:
                    for x in (t["items"] if t["t"] == "multi" else [t]):
                        x["page"] = ctx.page
                        if top and _hc_dx("tabsep24"):
                            g = getattr(self, "_gap", None) or [0, False]
                            x["gapn"], x["gappb"] = g
                            self._gap = [0, False]
                        out.append(x)
            elif n == "sdt":
                if _placeholder(c):
                    fire("r-placeholder", "".join(x.text or "" for x in c.iter("{*}t")))
                    continue
                self.container(child(c, "sdtContent"), ctx, out, top)
            elif n in ("customXml", "smartTag", "ins", "moveTo"):
                self.container(c, ctx, out, top)
            elif n == "sectPr":
                pass
            elif n in ("oMathPara",):
                out.append({"t": "eq", "latex": omml_to_latex(c), "display": True, "page": ctx.page})

    def para(self, p, ctx, top=False):
        ppr = child(p, "pPr")
        psid = attr(child(ppr, "pStyle"), "val") or self.styles.default_para
        sname = self.styles.name(psid)
        out_objs = []
        self._npara += 1
        buf = []
        sizes = {}
        links = []
        state = {"field": None, "fstack": [], "page_breaks": 0}
        self._runs(p, ctx, psid, buf, sizes, links, out_objs, state)
        links.extend(state.get("flinks", []))
        text = "".join(buf)
        outline = None
        olv = child(ppr, "outlineLvl") if ppr is not None else None
        if olv is None:
            olv = self.styles.para_prop(psid, "outlineLvl")
        mh = HEADING_NAME.match(sname or "")
        if mh:
            outline = int(mh.group(1))
        elif olv is not None and attr(olv, "val", "9").isdigit() and int(attr(olv, "val")) < 9:
            outline = int(attr(olv, "val")) + 1
        is_title = (sname or "").lower() in ("title", "제목") and outline is None
        npr = child(ppr, "numPr") if ppr is not None else None
        if npr is None:
            npr = self.styles.para_prop(psid, "numPr")
        prefix, lst = "", None
        if npr is not None:
            numId = attr(child(npr, "numId"), "val")
            ilvl = _n(attr(child(npr, "ilvl"), "val", "0") or 0)
            if numId and numId != "0":
                lab, bullet, left = self.numbering.label(numId, ilvl)
                prefix = lab
                if outline is None:
                    lst = {"level": ilvl, "ordered": not bullet, "marker": lab, "explicit": True}
        ind = child(ppr, "ind") if ppr is not None else None
        left = _n(attr(ind, "left", attr(ind, "start", "0")) or 0) if ind is not None else 0
        jc = attr(child(ppr, "jc"), "val", "") if ppr is not None else ""
        st = self.styles.run_style(psid, None)
        if sizes:
            k = max(sizes, key=sizes.get)
            st = dict(k)
        style = {"size": st.get("size", 10.0), "bold": st.get("bold", False), "italic": st.get("italic", False),
                 "font": st.get("font", ""), "color": st.get("color", "#000000")}
        res = []
        body = text.strip("\r\n")
        if lst is None and outline is None and not is_title and not prefix.strip() and body.strip() and _hc_dx("docxtoclist"):
            mt = TOC_NAME.match(sname or "")
            if mt:
                tb_ = _toc_clean(body)
                if tb_:
                    fire("r180-docxtoclist", tb_[:40])
                    body = tb_
                    mo = TOC_ORD.match(tb_)
                    lst = {"level": int(mt.group(1)) - 1, "ordered": bool(mo), "marker": (mo.group(1) + ".") if mo else "\u2022", "explicit": True}
                    prefix = lst["marker"]
                    if mo:
                        body = tb_[mo.end():]
                    npr = None
        if body.strip() or (prefix.strip() and not lst):
            full = (prefix + " " + body.lstrip()) if prefix.strip() and body.strip() else body
            blk = {"t": "p", "text": _clean(full), "style": style, "role": "paragraph", "links": links or None,
                   "pinfo": {"left": left, "align": {"center": "CENTER", "both": "JUSTIFY", "right": "RIGHT"}.get(jc, jc.upper()),
                             "style_name": sname, "nchars": len(body.strip())}}
            if "\t" in body.strip("\t ") and outline is None and lst is None:
                blk["cols"] = [_clean(x) for x in _rx10.split(body.strip())]
            if outline is not None:
                blk["outline"] = min(outline, 6)
                blk["_authlv"] = min(outline, 6)
            if is_title:
                blk["outline"] = 1
                blk["is_title"] = True
            if lst is not None:
                blk["list"] = lst
            if npr is not None and numId and numId != "0":
                blk["nkey"] = (numId, ilvl)
            _pcs = None
            if _hc_dx("lnsplitx") and outline is None and lst is None and not is_title and "cols" not in blk and "\n" in text.strip() \
                    and not prefix.strip() and not out_objs:
                rl = text.split("\n")
                lbs = state.get("lb") or []
                if len(rl) == len(lbs):
                    n_ = len(rl)
                    cand = []
                    for k in range(n_):
                        t_ = rl[k].strip()
                        lbk = lbs[k]
                        if not (lbk[0] > 0 and lbk[1] == 0 and 2 <= len(t_) <= 80 and len(t_.split()) <= 12
                                and not t_.endswith((".", ",", ";", ":")) and not t_[:1].islower()):
                            continue
                        if k == 0 or rl[k - 1].strip() or not any(x.strip() for x in rl[:k]):
                            continue
                        if k + 1 < n_ and rl[k + 1].strip() and lbs[k + 1][0] > 0:
                            continue
                        cand.append(k)
                    if cand:
                        _pcs, a = [], 0
                        for k in cand + [n_]:
                            if k > a:
                                bd = "\n".join(x.strip() for x in rl[a:k]).strip()
                                if bd:
                                    _pcs.append(dict(blk, text=_clean(bd), style=dict(style, bold=False)))
                            if k < n_:
                                _pcs.append(dict(blk, text=_clean(rl[k].strip()), style=dict(style, bold=True)))
                            a = k + 1
                        fire("s-lnsplitx", text[:60])
            if _pcs:
                res.extend(_pcs)
            else:
                res.append(blk)
        pre = [o for pos, o in out_objs if pos == 0 or o.get("above")]
        post = [o for pos, o in out_objs if pos > 0 and not o.get("above")]
        res = pre + res + post
        if state["page_breaks"] and top:
            ctx.page += state["page_breaks"]
        return res

    def _runs(self, el, ctx, psid, buf, sizes, links, objs, state, deleted=False):
        for r in children(el):
            n = ln(r)
            if n == "r":
                self._run(r, ctx, psid, buf, sizes, objs, state, deleted)
            elif n == "hyperlink":
                start = len("".join(buf))
                self._runs(r, ctx, psid, buf, sizes, links, objs, state, deleted)
                rid = attr(r, "id")
                url = self.rels.get(rid, ("", "", False))[0] if rid else ""
                if not url and attr(r, "anchor"):
                    url = ""
                lt = "".join(buf)[start:].strip()
                if url and lt:
                    links.append((lt, url))
            elif n in ("ins", "moveTo", "smartTag", "customXml", "sdt", "fldSimple", "sdtContent", "dir", "bdo"):
                if n == "sdt":
                    if _placeholder(r):
                        fire("r-placeholder", "".join(x.text or "" for x in r.iter("{*}t")))
                        continue
                    self._runs(child(r, "sdtContent"), ctx, psid, buf, sizes, links, objs, state, deleted)
                    continue
                start = len("".join(buf))
                self._runs(r, ctx, psid, buf, sizes, links, objs, state, deleted)
                if n == "fldSimple":
                    m = _rx11.search(attr(r, "instr", "") or "")
                    lt = "".join(buf)[start:].strip()
                    if m and lt:
                        links.append((lt, m.group(1)))
            elif n in ("del", "moveFrom"):
                fire("r-trackdel", "".join(x.text or "" for x in r.iter("{*}delText", "{*}t")))
            elif n == "oMath":
                buf.append(" $%s$ " % omml_to_latex(r))
            elif n == "oMathPara":
                objs.append((len("".join(buf)), {"t": "eq", "latex": omml_to_latex(r), "display": True}))
            elif n == "commentRangeStart" or n == "commentRangeEnd" or n == "bookmarkStart" or n == "bookmarkEnd":
                pass

    def _run(self, r, ctx, psid, buf, sizes, objs, state, deleted):
        rpr = child(r, "rPr")
        rsid = attr(child(rpr, "rStyle"), "val") if rpr is not None else None
        st = self.styles._rpr(rpr, self.styles.run_style(psid, rsid))
        if st.get("hidden"):
            return
        key = (("size", st.get("size", 10.0)), ("bold", st.get("bold", False)), ("italic", st.get("italic", False)),
               ("font", st.get("font", "")), ("color", st.get("color", "#000000")))

        def add(s):
            if state["field"] == "instr":
                return
            buf.append(s)
            sizes[key] = sizes.get(key, 0) + len(s.strip())
            _lb = state.setdefault("lb", [[0, 0]])
            if s == "\n":
                _lb.append([0, 0])
            else:
                _lb[-1][0 if st.get("bold") else 1] += len(s.strip())
        up = _caps_on(st)
        for c in r:
            n = ln(c)
            if n == "t":
                t = c.text or ""
                if up:
                    t = t.upper()
                    fire("s-caps", t)
                if (st.get("valign") == "superscript" or (st.get("raise", 0) > 0 and _hc_dx("pseudoraise"))) and \
                        _rx12.fullmatch(t.strip() or "x"):
                    from ..structure import hconv, sup_wrap
                    if hconv(None, "pseudofn") and _rx13.fullmatch(t.strip()):
                        add(sup_wrap(t))
                    else:
                        add(t)
                else:
                    add(t)
            elif n == "tab" or n == "ptab":
                add("\t")
            elif n == "br":
                if attr(c, "type") == "page":
                    if not self.has_lrpb:
                        state["page_breaks"] += 1
                    fire("r-page", "", how="br")
                elif attr(c, "type") == "column":
                    pass
                else:
                    add("\n")
            elif n == "cr":
                add("\n")
            elif n == "lastRenderedPageBreak":
                state["page_breaks"] += 1
            elif n == "noBreakHyphen":
                add("-")
            elif n == "sym":
                ch = attr(c, "char", "")
                try:
                    v = int(ch, 16)
                    add(SYM.get(v | 0xF000, "•") if v >= 0xF000 or (attr(c, "font", "") or "").lower().startswith(("wingdings", "symbol"))
                        else chr(v))
                except ValueError:
                    pass
            elif n == "fldChar":
                t = attr(c, "fldCharType")
                if t == "begin":
                    state["fstack"].append({"instr": "", "start": None})
                    state["field"] = "instr"
                    cb = desc(child(c, "ffData"), "checkBox")
                    if cb is not None:
                        chk = child(cb, "checked")
                        on = (chk is not None and attr(chk, "val", "1") not in ("0", "false")) or \
                            (chk is None and attr(child(cb, "default"), "val", "0") in ("1", "true"))
                        state["field"] = None
                        add("☒" if on else "☐")
                        state["field"] = "instr"
                elif t == "separate":
                    if state["fstack"]:
                        state["fstack"][-1]["start"] = len("".join(buf))
                    state["field"] = None
                elif t == "end":
                    if state["fstack"]:
                        f = state["fstack"].pop()
                        m = _rx11.search(f["instr"])
                        if m and f["start"] is not None:
                            lt = "".join(buf)[f["start"]:].strip()
                            if lt:
                                state.setdefault("flinks", []).append((lt, m.group(1)))
                    else:
                        f = None
                    state["field"] = "instr" if state["fstack"] and state["fstack"][-1]["start"] is None else None
                    if f is not None and f["start"] is None:
                        add(button_text(f["instr"]))
            elif n == "instrText":
                if state["fstack"]:
                    state["fstack"][-1]["instr"] += c.text or ""
            elif n in ("footnoteReference", "endnoteReference"):
                fn = n == "footnoteReference"
                nid = attr(c, "id")
                part = (self.fn_parts if fn else self.en_parts).get(nid)
                if fn:
                    ctx.fn += 1
                    mark = "[^%d]" % ctx.fn
                else:
                    ctx.en += 1
                    mark = "[^e%d]" % ctx.en
                add(mark)
                txt = ""
                if part is not None:
                    tmp = []
                    self.container(part, Ctx(), tmp)
                    txt = " ".join(b.get("text", "") for b in tmp if b["t"] == "p").strip()
                nb = {"t": "p", "text": "%s: %s" % (mark, txt), "role": "footnote" if fn else "endnote", "style": {}}
                (ctx.notes if fn else ctx.endnotes).append(nb)
            elif n in ("footnoteRef", "endnoteRef", "separator", "continuationSeparator", "annotationRef"):
                pass
            elif n == "commentReference":
                cid = attr(c, "id")
                part = self.comment_parts.get(cid)
                if part is not None:
                    tmp = []
                    self.container(part, Ctx(), tmp)
                    txt = " ".join(b.get("text", "") for b in tmp if b["t"] == "p").strip()
                    if txt:
                        self.comments.append({"author": attr(part, "author", ""), "text": txt, "page": ctx.page})
            elif n == "drawing":
                for b in self.drawing(c, ctx):
                    objs.append((len("".join(buf)), b))
            elif n == "pict" or n == "object":
                for b in self.vml(c, ctx):
                    objs.append((len("".join(buf)), b))
            elif n == "AlternateContent":
                ch = child(c, "Choice")
                fb = child(c, "Fallback")
                use = ch if ch is not None and desc(ch, "drawing") is not None else fb
                if use is not None:
                    fake = use
                    for x in fake:
                        if ln(x) == "drawing":
                            for b in self.drawing(x, ctx):
                                objs.append((len("".join(buf)), b))
                        elif ln(x) in ("pict", "object"):
                            for b in self.vml(x, ctx):
                                objs.append((len("".join(buf)), b))
            elif n == "delText":
                pass

    def drawing(self, d, ctx):
        out = self._drawing(d, ctx)
        if _all_pictures():
            have, more = {b["src"] for b in out if b["t"] == "figure"}, []
            for pic in d.iter("{*}blip"):
                src = self.rels.get(attr(pic, "embed") or attr(pic, "link"), ("", "", False))[0]
                if src and src not in have and next(a for a in pic.iterancestors() if a is d or ln(a) == "txbxContent") is d:
                    have.add(src)
                    pr = next((desc(a, "cNvPr") for a in pic.iterancestors() if ln(a) == "pic"), None)
                    more.append({"t": "figure", "kind": "image", "alt": (attr(pr, "descr", "") or "").strip() if pr is not None else "", "src": src, "geom": None})
            at = max((n for n, b in enumerate(out, 1) if b["t"] == "figure"), default=0)
            out[at:at] = more
            if desc(d, "relIds") is not None:
                out += self._smartart(desc(d, "relIds"))
        return out

    def _smartart(self, ids):
        part = lambda rid: self.z.read(self.rels[rid][0]) if rid in self.rels and self.rels[rid][0] in self.names else None  # noqa: E731
        model = part(attr(ids, "dm"))
        if model is None:
            return []
        model = parse_xml(model)
        self._ndraw += 1
        ext = desc(model, "dataModelExt")
        shapes = part(attr(ext, "relId")) if ext is not None else None
        words = lambda el: [t for t in (" ".join("".join(x.text or "" for x in p.iter("{*}t")).split()) for p in el.iter("{*}p")) if t]  # noqa: E731
        out = []
        for sp in parse_xml(shapes).iter("{*}sp") if shapes else []:
            tb, at = child(sp, "txBody"), None
            if tb is None or not words(tb):
                continue
            try:
                at = (("smartart", self._ndraw), *_xfrm(child(sp, "spPr"), "off", "ext"))
            except (AttributeError, TypeError, ValueError):
                pass
            out.append((words(tb), at))
        if not out:
            out = [(words(pt), None) for pt in model.iter("{*}pt") if attr(pt, "type", "node") == "node" and words(pt)]
        return [{"t": "box", "shape": "textbox", "kids": [{"t": "p", "text": t, "style": {}} for t in w], **({"at": at} if at else {})} for w, at in out]

    def _drawing(self, d, ctx):
        out = []
        dp = desc(d, "docPr")
        alt = ((attr(dp, "descr") or "") + (" " + attr(dp, "title") if attr(dp, "title") else "")).strip() if dp is not None else ""
        ext = desc(d, "extent")
        geom = None
        if ext is not None and attr(ext, "cx"):
            geom = {"w_pt": int(attr(ext, "cx")) / 12700.0, "h_pt": int(attr(ext, "cy", "0")) / 12700.0}
        txbx = list(d.iter("{*}txbxContent"))
        grp = desc(d, "wgp")
        if grp is not None and len(txbx) >= 6:
            items = []
            for sp in list(grp.iter("{*}wsp")):
                tb = desc(sp, "txbxContent")
                off, ex = desc(sp, "off"), desc(sp, "ext")
                if tb is None or off is None or ex is None:
                    continue
                kids = []
                self.container(tb, ctx, kids)
                items.append(([int(attr(off, "x", "0")), int(attr(off, "y", "0")), int(attr(ex, "cx", "0")), int(attr(ex, "cy", "0"))],
                              "text", kids))
            gx = desc(grp, "ext")
            from ..shapegrid import grid_table
            res = grid_table(items, 0.05 * int(attr(gx, "cx", "0") or 0)) if gx is not None and items else None
            if res is not None:
                tab, used, _ = res
                fire("r-shapegrid", "", shape="%dx%d" % (len(tab["rows"]), tab["ncols"]))
                for it in sorted(items, key=lambda i: (i[0][1], i[0][0])):
                    if id(it) in used:
                        if tab is not None:
                            out.append(tab)
                            tab = None
                    elif it[2]:
                        out.append({"t": "box", "kids": it[2], "shape": "textbox"})
                return out
        if txbx:
            above = False
            if _hc_dx("anchorabove"):
                an = child(d, "anchor")
                pv = child(an, "positionV") if an is not None else None
                po = child(pv, "posOffset") if pv is not None else None
                if pv is not None and po is not None and attr(pv, "relativeFrom") in ("paragraph", "line"):
                    try:
                        above = int(po.text) <= -0.5 * int(attr(ext, "cy", "0") or 0) and int(po.text) < 0
                    except (TypeError, ValueError):
                        above = False
            here = self._npara
            self._ndraw += 1
            ndraw = self._ndraw
            for tb in txbx:
                kids = []
                self.container(tb, ctx, kids)
                self._npara = here
                if kids:
                    at = _shape_at(d, tb, here, ndraw)
                    out.append({"t": "box", "kids": kids, "shape": "textbox", **({"above": True} if above else {}), **({"at": at} if at else {})})
            return out
        gd = desc(d, "graphicData")
        uri = attr(gd, "uri", "") if gd is not None else ""
        if uri.endswith("/chart"):
            hconv = _structure_hconv
            c = desc(gd, "chart")
            tgt = self.rels.get(attr(c, "id"), ("", "", False))[0]
            b = {"t": "figure", "kind": "chart", "alt": alt, "src": tgt or None, "geom": geom}
            if tgt in self.names:
                from .ooxml_chart import chart_xml_to_table
                try:
                    tab, title = chart_xml_to_table(self.z.read(tgt), display=True)
                except Exception:  # noqa: BLE001
                    tab, title = None, ""
                if tab:
                    b["data"] = tab
                    b["alt"] = alt or ("" if hconv(None, "charttl") else title)
                if hconv(None, "charttl"):
                    from .ooxml_chart import chart_label_lines
                    try:
                        out.extend({"t": "p", "text": x, "role": "paragraph", "chart_lbl": True}
                                   for x in chart_label_lines(self.z.read(tgt)))
                    except Exception:  # noqa: BLE001
                        pass
            out.append(b)
            return out
        blips = list(d.iter("{*}blip"))
        if blips:
            src = self.rels.get(attr(blips[0], "embed") or attr(blips[0], "link"), ("", "", False))[0]
            out.append({"t": "figure", "kind": "image", "alt": alt, "src": src or None, "geom": geom})
            return out
        if uri.endswith("/diagram"):
            out.append({"t": "figure", "kind": "diagram", "alt": alt, "src": None, "geom": geom})
        return out

    def vml(self, p, ctx):
        out = []
        tb = list(p.iter("{*}txbxContent"))
        here = self._npara
        for t in tb:
            kids = []
            self.container(t, ctx, kids)
            self._npara = here
            if kids:
                at = _vml_at(p, t, here)
                out.append({"t": "box", "kids": kids, "shape": "vml-textbox", **({"at": at} if at else {})})
        if tb:
            return out
        im = desc(p, "imagedata")
        if im is not None:
            src = self.rels.get(attr(im, "id"), ("", "", False))[0]
            shape = desc(p, "shape")
            alt = attr(shape, "alt", "") if shape is not None else ""
            out.append({"t": "figure", "kind": "image" if ln(p) == "pict" else "ole", "alt": alt or "", "src": src or None})
        return out

    def _toc_table(self, tbl, ctx):
        if sum(1 for x in tbl.iter("{*}tbl")) != 1:
            return None
        n_toc = 0
        for p in tbl.iter("{*}p"):
            t = "".join(x.text or "" for x in p.iter("{*}t")).strip()
            if not t:
                continue
            ppr = child(p, "pPr")
            nm = self.styles.name(attr(child(ppr, "pStyle"), "val") or self.styles.default_para)
            if TOC_NAME.match(nm or ""):
                n_toc += 1
            elif not TOC_PAGE.fullmatch(t):
                return None
        if n_toc < 2:
            return None
        out = []
        for tr in _unwrap(tbl, "tr"):
            for tc in _unwrap(tr, "tc"):
                self.container(tc, ctx, out)
        out = [b for b in out if b.get("list") or not TOC_PAGE.fullmatch((b.get("text") or "").strip())]
        return {"t": "multi", "items": out} if out else None

    def table(self, tbl, ctx):
        if _hc_dx("docxtoclist"):
            tt = self._toc_table(tbl, ctx)
            if tt:
                return tt
        tblpr = child(tbl, "tblPr")
        tb = child(tblpr, "tblBorders") if tblpr is not None else None
        if tb is None and tblpr is not None:
            tb = self.styles.table_borders(attr(child(tblpr, "tblStyle"), "val"))

        def vis(el, side):
            if el is None:
                return None
            e = child(el, side)
            if e is None and side in ("left", "right"):
                e = child(el, {"left": "start", "right": "end"}[side])
            if e is None:
                return None
            return attr(e, "val", "nil") not in ("nil", "none")
        grid_rows = []
        trs = list(_unwrap(tbl, "tr"))
        if _hc_dx("hiderow"):
            trs = [tr for tr in trs if not _no_height(tr)] or trs
        page_rows = []
        for tr in trs:
            row = []
            col = 0
            trpr0 = child(tr, "trPr")
            gb = attr(child(trpr0, "gridBefore"), "val") if trpr0 is not None else None
            col = int(gb) if gb and gb.isdigit() else 0
            for tc in _unwrap(tr, "tc"):
                tcpr = child(tc, "tcPr")
                span = int(attr(child(tcpr, "gridSpan"), "val", "1") or 1) if tcpr is not None else 1
                vm = child(tcpr, "vMerge") if tcpr is not None else None
                vmode = None if vm is None else (attr(vm, "val") or "continue")
                kids = []
                self.container(tc, ctx, kids)
                tcb = child(tcpr, "tcBorders") if tcpr is not None else None
                bv = []
                for side, inner in (("left", "insideV"), ("right", "insideV"), ("top", "insideH"), ("bottom", "insideH")):
                    v = vis(tcb, side)
                    if v is None and tb is not None:
                        v = vis(tb, inner)
                        if v is None:
                            v = vis(tb, side)
                        if v is None:
                            v = False
                    bv.append(v)
                shd = child(tcpr, "shd") if tcpr is not None else None
                fill = attr(shd, "fill") if shd is not None else None
                fill = None if (fill or "auto").lower() in ("auto", "ffffff") else fill.lower()
                row.append({"c": col, "cs": span, "vm": vmode, "kids": kids, "fill": fill,
                            "bv": tuple(bv) if all(x is not None for x in bv) else None})
                col += span
            grid_rows.append(row)
            first_tc = next(_unwrap(tr, "tc"), None)
            fp = desc(first_tc, "p") if first_tc is not None else None
            page_rows.append(fp is not None and next(fp.iter("{*}lastRenderedPageBreak"), None) is not None)
        if not grid_rows:
            return None
        widths = [_n(attr(g, "w", "0") or 0) for g in children(child(tbl, "tblGrid"), "gridCol")]
        cells = []
        open_at = {}
        for r, row in enumerate(grid_rows):
            for c in row:
                if c["vm"] == "continue" and c["c"] in open_at:
                    top = open_at[c["c"]]
                    top["rs"] += 1
                    top["kids"].extend(k for k in c["kids"] if not (k["t"] == "p" and not k.get("text", "").strip()))
                    continue
                cell = {"r": r, "c": c["c"], "rs": 1, "cs": c["cs"], "header": False, "kids": c["kids"], "bv": c["bv"],
                        "fill": c.get("fill"), "shade": c.get("fill")}
                cells.append(cell)
                if c["vm"] == "restart":
                    open_at[c["c"]] = cell
                else:
                    open_at.pop(c["c"], None)
        rows = {}
        for c in cells:
            rows.setdefault(c["r"], []).append(c)
        grid = [sorted(rows.get(r, []), key=lambda x: x["c"]) for r in range(len(grid_rows))]
        for i, tr in enumerate(trs):
            trpr = child(tr, "trPr")
            if trpr is not None and child(trpr, "tblHeader") is not None and i < len(grid):
                for c in grid[i]:
                    c["header"] = True
        ncols = max((c["c"] + c["cs"] for c in cells), default=0)
        grid, ncols = _drop_slivers(grid, widths, ncols)
        grid = _drop_spacer_rows(grid)
        cuts = [k for k, pr in enumerate(page_rows) if pr and 0 < k < len(grid)
                and not any(c["r"] < k < c["r"] + c["rs"] for g in grid for c in g)]
        if cuts and _hc_dx("pgcut25"):
            from ..structure import HEADSTYLE_RE

            def _degen_tail(k):
                j = k - 1
                while j >= 0:
                    row = grid[j]
                    if len(row) != 1 or row[0]["cs"] < ncols or row[0]["rs"] != 1:
                        return False
                    ks = [x for x in row[0]["kids"] if x["t"] != "p" or x.get("text", "").strip()]
                    if len(ks) == 1 and ks[0]["t"] == "p" and (ks[0].get("outline") or row[0].get("shade") or
                                                               HEADSTYLE_RE.search((ks[0].get("pinfo") or {}).get("style_name") or "")):
                        return True
                    j -= 1
                return True
            cuts = [k for k in cuts if _degen_tail(k)]
        if cuts:
            from ..structure import page_cut_keep
            cuts = page_cut_keep(grid, cuts)
        if cuts:
            nh = 0
            while nh < len(grid) and grid[nh] and all(c["header"] for c in grid[nh]):
                nh += 1
            parts, last = [], 0
            for k in cuts + [len(grid)]:
                seg = grid[last:k]
                if last and nh and not _hc_dx("tabhdr24"):
                    seg = [[dict(c) for c in g] for g in grid[:nh]] + seg
                for ri, g in enumerate(seg):
                    for c in g:
                        c["r"] = ri
                seg, nc_part = _min_grid(seg, ncols)
                parts.append({"t": "table", "rows": seg, "ncols": nc_part, "kind": "native"})
                last = k
            fire("r-docxpagebreak", "", parts=len(parts))
            return {"t": "multi", "items": parts}
        if _hc_dx("dxemptycol"):
            grid, ncols = _drop_empty_last_col(grid, ncols)
        if _hc_dx("dxtail"):
            sp = _split_fullwidth_tail(grid, ncols)
            if sp is not None:
                fire("r16-dxtail", "", items=len(sp[1]))
                return {"t": "multi", "items": sp[1]}
        return {"t": "table", "rows": grid, "ncols": ncols, "kind": "native"}

    def meta(self):
        out = {"title": None, "author": None, "creation date": None, "modification date": None}
        if "docProps/core.xml" in self.names:
            r = parse_xml(self.z.read("docProps/core.xml"))
            if r is not None:
                for c in r:
                    n = ln(c)
                    if n == "title" and c.text:
                        out["title"] = c.text.strip()
                    elif n == "creator" and c.text:
                        out["author"] = c.text.strip()
                    elif n == "created" and c.text:
                        out["creation date"] = c.text.strip()
                    elif n == "modified" and c.text:
                        out["modification date"] = c.text.strip()
        return out


def _xfrm(e, *names):
    xf = child(e, "xfrm")
    return [int(attr(child(xf, n), a)) for n in names for a in (("x", "y") if n.lower().endswith("off") else ("cx", "cy"))]


def _shape_at(d, tb, npara, ndraw):
    try:
        if desc(d, "wgp") is not None or desc(d, "wpc") is not None:
            sp = next(tb.iterancestors("{*}wsp"))
            x, y, w, h = _xfrm(child(sp, "spPr"), "off", "ext")
            for g in sp.iterancestors("{*}grpSp"):
                X, Y, W, H, x0, y0, w0, h0 = _xfrm(child(g, "grpSpPr"), "off", "ext", "chOff", "chExt")
                kx, ky = W / (w0 or 1), H / (h0 or 1)
                x, y, w, h = X + (x - x0) * kx, Y + (y - y0) * ky, w * kx, h * ky
            return ("group", ndraw), x, y, w, h
        an = child(d, "anchor")
        if attr(an, "at"):
            g, x, y, r, b = map(int, attr(an, "at").split())
            return ("group", npara, g), x, y, r - x, b - y
        ph, pv, ext = (child(an, n) for n in ("positionH", "positionV", "extent"))
        return ("anchor", npara, attr(ph, "relativeFrom"), attr(pv, "relativeFrom")), int(child(ph, "posOffset").text), int(child(pv, "posOffset").text), int(attr(ext, "cx")), int(attr(ext, "cy"))
    except (AttributeError, StopIteration, TypeError, ValueError):
        return None


_VML_AT = re.compile(r"(?:^|;)\s*(margin-left|margin-top|left|top|width|height)\s*:\s*(-?[\d.]+)\s*(pt|in|cm|mm|px|)\s*(?=;|$)")
_VML_PT = {"pt": 1, "in": 72, "cm": 28.35, "mm": 2.835, "px": .75, "": 1}


def _vml_at(p, tb, npara):
    sp = next((x for x in tb.iterancestors() if ln(x) in ("shape", "rect", "roundrect", "oval")), None)
    if sp is None:
        return None
    s = {k: float(v) * _VML_PT[u] for k, v, u in _VML_AT.findall(attr(sp, "style", "") or "")}
    groups = [x for x in sp.iterancestors() if ln(x) == "group"]
    v = [s.get("left", s.get("margin-left")), s.get("top", s.get("margin-top")), s.get("width"), s.get("height")]
    return None if None in v or len(groups) > 1 else (("vml", npara, len(groups)), *v)


_RS_FLAGS = ("anchorabove", "caps", "charttl", "dochf", "dochfend", "docxfloat", "docxscaps", "docxtoclist", "dxemptycol", "dxtail", "fhdr", "lnsplitx",
             "pgcut25", "pseudofn", "pseudoraise", "sliver24", "sliver3", "smallcaps", "tabhdr24", "tabsep24", "pgmerge")


_rxrow = re.compile(rb"<w:tr[ >].*?</w:tr>", re.S)
_rxtxt = re.compile(rb"<w:t(?:\s[^>]*)?>\s*[^<\s]")
_rxhf = re.compile(r"word/(?:header|footer)\d*\.xml$")
_rxplc = re.compile(rb"<w:showingPlcHdr\s+[^>]*w:val\s*=\s*[\"'](?:0|false|off)[\"']")


def _no_height(tr):
    tcs = list(_unwrap(tr, "tc"))
    if not tcs or child(child(tr, "trPr"), "trHeight") is not None:
        return False
    for tc in tcs:
        pr = child(tc, "tcPr")
        if not _on(child(pr, "hideMark")) or child(pr, "vMerge") is not None or \
                any(ln(x) in ("drawing", "pict", "object", "sym", "tbl", "numPr", "fldChar", "footnoteReference", "endnoteReference") or ln(x) == "t" and (x.text or "").strip() for x in tc.iter()):
            return False
    return True


def _plc_off(path):
    try:
        import zipfile
        with zipfile.ZipFile(path) as z:
            d = z.read("word/document.xml")
            if d.count(b"<w:sectPr") > 1 and _hc_dx("hfpage") and any(_rxhf.match(n) and _hf_prose(z.read(n)) for n in z.namelist()):
                return True
        if b"<w:hideMark" in d and _hc_dx("hiderow") and any(b"<w:hideMark" in r and b"<w:trHeight" not in r and not _rxtxt.search(r) for r in _rxrow.findall(d)):
            return True
        return b"showingPlcHdr" in d and _hc_dx("dxplc") and _rxplc.search(d) is not None or _BTN[0] in d and _hc_dx("fldbutton")
    except Exception:  # noqa: BLE001
        return False


def _read_rs(path):
    from .. import _nat
    from .. import structure as _st
    from .. import trace as _tr
    rs = _nat.rs
    if rs is None or "docx" in _nat.RS_OFF or _LEGACY_DOC[0] or _tr.ON or not _st._RFMT or _st._RFMT[-1] != "docx":
        return None
    if (_hc_dx("dxplc") or _hc_dx("fldbutton") or _hc_dx("hfpage") or _hc_dx("hiderow")) and _plc_off(path):
        return None
    try:
        return rs.read_docx(path, tuple(bool(_hc_dx(n)) for n in _RS_FLAGS))
    except Exception:  # noqa: BLE001
        return None


def read(path):
    rr = _read_rs(path)
    if rr is not None and not (_hc_dx("drawlabels") and drawlabels.found(rr["blocks"])) and not (_LEGACY_DOC[0] and _hc_dx("hftab") and _hf_table(path)) and \
            not (_all_pictures() and _more_pictures(path)):
        return rr
    return read_py(path)


def read_py(path):
    r = DocxReader(path)
    blocks, ctx = r.read()
    return {"blocks": blocks, "meta": r.meta(), "n_pages": ctx.page, "page_wh": r.page_wh,
            "comments": r.comments, "warnings": r.warnings}


def marks(path):
    out = {}
    try:
        with zipfile.ZipFile(path) as z:
            body = desc(parse_xml(z.read("word/document.xml")), "body")
            sty = {attr(s, "styleId"): child(child(s, "rPr"), "u") is not None for s in parse_xml(z.read("word/styles.xml")).iter("{*}style")} if "word/styles.xml" in z.namelist() else {}
        for p in body.iter("{*}p"):
            t = "".join(x.text or "" for x in p.iter("{*}t")).strip()
            if not t or len(t) > 200 or t in out:
                continue
            ppr = child(p, "pPr")
            ind = child(ppr, "ind")
            u = [(attr(child(child(r, "rPr"), "u"), "val") or ("single" if sty.get(attr(child(ppr, "pStyle"), "val")) else "none")) != "none"
                 for r in p.iter("{*}r") if any((x.text or "").strip() for x in children(r, "t"))]
            out[t] = (bool(u) and all(u), sum(_n(attr(ind, k)) for k in ("left", "start", "firstLine") if attr(ind, k)) >= 1440 if ind is not None else False)
    except Exception:
        pass
    return out


def _rs_install_legacy():
    global read
    from .. import _nat
    from .. import trace as _tr
    rs = _nat.rs
    if rs is None or "docx" in _nat.RS_OFF or "doclegacy" in _nat.RS_OFF or not hasattr(rs, "docx_legacy_install"):
        return
    try:
        read = rs.docx_legacy_install(read, (_structure_hconv, _RS_FLAGS, _LEGACY_DOC, _tr))
    except Exception:  # noqa: BLE001
        pass


_rs_install_legacy()
