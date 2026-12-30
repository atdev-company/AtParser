"""Reader for binary PowerPoint files."""
import math
import os
import re
import struct
from xml.sax.saxutils import escape

from .ppt_biff import Unsupported
from . import ppt_model as M

_TABFLAG = re.compile(rb"\x9f\x03[\x01\x03\x05\x07]\x00[\x00-\x07]\x00", re.S)
_CIRC_SP9 = re.compile(rb"\x00\x00\x00\x03\x01\x00[\x12-\x14]\x00", re.S)

NS = ('xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
      'xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" '
      'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"')


def _hc_ppt(name):
    from ..structure import hconv
    return hconv(None, name)


def mu(v):
    if isinstance(v, float):
        return int(math.floor(v * 2540 * 2 / 1152 + 0.5))
    return (v * 2540 * 2 + 576) // 1152


class DictZip:
    _share = None

    def __init__(self, parts):
        self.parts = parts

    def namelist(self):
        return list(self.parts)

    def read(self, name, pwd=None):
        return self.parts[name]


_BAD = re.compile("[\x00-\x08\x0b\x0c\x0e-\x1f\ud800-\udfff\ufffe\uffff]")


def esc(s, attr=True):
    if _BAD.search(s):
        s = _BAD.sub("", s)
    return escape(s, {'"': "&quot;", "\n": "&#10;", "\r": "&#13;", "\t": "&#9;"}) if attr else escape(s)


def merge_pf(base, add):
    m = add.get("m")
    for k, v in add.items():
        if k == "m":
            continue
        if k == "bflags":
            bm = (m & 0xF) if m is not None else add.get("bm", 0xF)
            base["bflags"] = (base.get("bflags", 0) & ~bm) | (v & bm)
            base["bm"] = base.get("bm", 0) | bm
        elif k == "bm":
            continue
        else:
            base[k] = v
    return base


def merge_cf(base, add):
    m = add.get("m")
    for k, v in add.items():
        if k == "m":
            continue
        if k == "style":
            sm = (m & 0xFFFF) if m is not None else add.get("sm", 0xFFFF)
            base["style"] = (base.get("style", 0) & ~sm) | (v & sm)
            base["sm"] = base.get("sm", 0) | sm
        elif k == "sm":
            continue
        else:
            base[k] = v
    return base


TTYPE_INST = {0: 0, 1: 1, 2: 2, 4: 4, 5: 5, 6: 6, 7: 7, 8: 8}


class Styles:
    def __init__(self, model, master):
        self.sty = {}
        rec, _ = master
        for k in rec.children():
            if k.type == 4003:
                self.sty[k.inst] = M.parse_master_style(k)
        self.env = model.env_styles

    FALLBACK = {5: 1, 6: 0, 7: 1, 8: 1}

    def _cum(self, tt, lvl):
        lv = (self.env.get(tt) if tt == 4 and 4 in self.env else None) or self.sty.get(tt)
        pf, cf = {}, {}
        if lv is None:
            return pf, cf
        for i in range(min(lvl, len(lv) - 1) + 1):
            merge_pf(pf, lv[i][0])
            merge_cf(cf, lv[i][1])
        return pf, cf

    def level(self, ttype, lvl):
        if ttype not in TTYPE_INST:
            ttype = 4
        pf, cf = {}, {}
        if ttype in self.FALLBACK:
            pf, cf = self._cum(self.FALLBACK[ttype], lvl)
        elif ttype not in self.sty and not (ttype == 4 and 4 in self.env):
            for alt in (4, 1, 0):
                if alt in self.sty or (alt == 4 and 4 in self.env):
                    ttype = alt
                    break
        p2, c2 = self._cum(ttype, lvl)
        merge_pf(pf, p2)
        merge_cf(cf, c2)
        return pf, cf


PH_TYPE = {13: "title", 15: "title", 16: "subTitle", 14: "", 19: ""}
PH_FOOT = {7: "dt", 8: "sldNum", 9: "ftr", 10: "hdr"}
AUTONUM = {0: "alphaLcPeriod", 1: "alphaUcPeriod", 2: "arabicParenR", 3: "arabicPeriod", 4: "romanLcParenR", 5: "romanLcParenR",
           6: "romanLcPeriod", 7: "romanUcPeriod", 8: "alphaLcParenR", 9: "alphaLcParenR", 10: "alphaUcParenR", 11: "alphaUcParenR",
           12: "arabicParenR", 13: "arabicPlain", 18: "circleNumDbPlain", 19: "circleNumDbPlain", 20: "circleNumDbPlain"}
ALGN = {0: "l", 1: "ctr", 2: "r", 3: "just"}
REL = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/"


def split_paras(text):
    return text.split("\r")


def run_xml(txt, rpr):
    return '<a:r>%s<a:t>%s</a:t></a:r>' % (rpr, esc(txt, False))


def _symbol_font(fonts, fi):
    return fi is not None and 0 <= fi < len(fonts) and len(fonts[fi].data) >= 65 and fonts[fi].data[64] == 2


class SlideCtx:
    def __init__(self, pkg):
        self.pkg = pkg
        self.rels = []
        self.n = 0
        self._links = {}
        self._media = {}

    def _rid(self):
        self.n += 1
        return "rId%d" % self.n

    def link(self, url):
        if url not in self._links:
            r = self._rid()
            self._links[url] = r
            self.rels.append('<Relationship Id="%s" Type="%shyperlink" Target="%s" TargetMode="External"/>' % (r, REL, esc(url)))
        return self._links[url]

    def media(self, target):
        if target not in self._media:
            r = self._rid()
            self._media[target] = r
            self.rels.append('<Relationship Id="%s" Type="%simage" Target="../media/%s"/>' % (r, REL, target.rsplit("/", 1)[-1]))
        return self._media[target]

    def rel(self, typ, target):
        r = self._rid()
        self.rels.append('<Relationship Id="%s" Type="%s%s" Target="%s"/>' % (r, REL, typ, target))
        return r


class Pkg:
    def __init__(self, model):
        self.model = model
        self.parts = {}
        self.media = {}
        self.nmedia = 0

    def media_name(self, pib):
        bl = self.model.blips
        if not (0 < pib <= len(bl)) or bl[pib - 1] is None:
            return None
        ext, uid = bl[pib - 1]
        key = (uid, ext)
        if key not in self.media:
            self.nmedia += 1
            self.media[key] = "ppt/media/image%d.%s" % (self.nmedia, ext)
            self.parts[self.media[key]] = b""
        return self.media[key]


def _link_ranges(model, t):
    out = []
    if not t.ilinks or len(t.ilinks) != len(t.iranges):
        return out
    for hid, rg in zip(t.ilinks, t.iranges):
        if hid is None or rg is None:
            continue
        strs = model.hlinks.get(hid)
        if not strs:
            continue
        tgt = strs.get(1) or ""
        if not tgt and re.match(r"(?i)(www\.|https?://|mailto:|ftp://)", strs.get(0) or ""):
            tgt = strs[0]
        if not tgt or re.fullmatch(r"-?\d+,-?\d+(,.*)?", tgt, re.S):
            continue
        if re.match(r"(?i)www\.[^/]*$", tgt):
            tgt = "http://" + tgt.lower() + "/"
        elif re.match(r"(?i)www\.", tgt):
            tgt = "http://" + tgt
        seg = t.text[rg[0]:rg[1]]
        if seg.endswith("\r"):
            seg = seg[:-1]
            rg = (rg[0], rg[1] - 1)
        if "\r" in seg or rg[0] >= rg[1]:
            continue
        out.append((rg[0], rg[1], tgt))
    return out


def paragraph_xml(model, styles, t, p_text, p_start, p_pf, lvl, cfruns, fonts, presobj, ruler, auto, sctx, links, fpos, slideno):
    pf0, _ = styles.level(t.ttype if t.ttype is not None else 4, lvl)
    pf = dict(pf0)
    merge_pf(pf, p_pf)
    left = pf.get("left", 0)
    ind = pf.get("indent", 0)
    if ruler:
        _own = _hc_ppt("pptown")
        if not (_own and "left" in p_pf):
            left = ruler["left"].get(lvl, left)
        if not (_own and "indent" in p_pf):
            ind = ruler["indent"].get(lvl, ind)
    bullet = bool(pf.get("bflags", 0) & 1)
    if bullet and left == 0 and ind == 0:
        left = 216
    marL = mu(left)
    indent = mu(ind) - mu(left)
    attrs = []
    if marL:
        attrs.append('marL="%d"' % (marL * 360))
    if lvl:
        attrs.append('lvl="%d"' % lvl)
    if presobj or indent:
        attrs.append('indent="%d"' % (indent * 360))
    al = pf.get("align", 0)
    if presobj or al:
        attrs.append('algn="%s"' % ALGN.get(al, "l"))
    ppr_kids = ""
    if bullet and auto and auto.get("auto") is not None:
        ty = AUTONUM.get(auto["auto"])
        if ty is None:
            ty = "arabicPeriod"
        ppr_kids += '<a:buAutoNum type="%s"%s/>' % (ty, ' startAt="%d"' % auto["start"] if auto["start"] != 1 else "")
    elif bullet and auto and auto.get("noscheme"):
        ppr_kids += '<a:buAutoNum type="arabicPeriod"/>'
    elif bullet:
        ch = pf.get("bchar", 0x2022)
        fi = pf.get("bfont")
        if _symbol_font(fonts, fi) and ch < 0x100:
            ch += 0xF000
        ppr_kids += '<a:buChar char="%s"/>' % esc(chr(ch))
    elif presobj:
        ppr_kids += "<a:buNone/>"
    out = ['<a:p><a:pPr %s>%s</a:pPr>' % (" ".join(attrs), ppr_kids)]
    p_end = p_start + len(p_text)
    for s, e, cf in cfruns:
        if s >= e:
            continue
        size = cf.get("size")
        st = cf.get("style", 0)
        sym = _symbol_font(fonts, cf.get("font"))
        cuts = {s, e}
        for ls, le, _u in links:
            for c in (ls, le):
                if s < c < e:
                    cuts.add(c)
        for fp in fpos:
            for c in (fp, fp + 1):
                if s < c < e:
                    cuts.add(c)
        cuts = sorted(cuts)
        for a, b in zip(cuts, cuts[1:]):
            seg = p_text[a - p_start:b - p_start]
            if not seg:
                continue
            url = next((u for ls, le, u in links if ls <= a and b <= le), None)
            inner = ""
            if url:
                inner = '<a:hlinkClick r:id="%s"/>' % sctx.link(url)
            rpr = '<a:rPr sz="%d" b="%d"%s%s>%s</a:rPr>' % (size * 100 if size else 1800, 1 if st & 1 else 0,
                                                           ' u="sng"' if st & 4 else ' u="none"',
                                                           ' baseline="%d"' % (cf["pos"] * 1000) if cf.get("pos") else "", inner) if inner else \
                  '<a:rPr sz="%d" b="%d"%s%s/>' % (size * 100 if size else 1800, 1 if st & 1 else 0,
                                                  ' u="sng"' if st & 4 else ' u="none"',
                                                  ' baseline="%d"' % (cf["pos"] * 1000) if cf.get("pos") else "")
            if b - a == 1 and a in fpos:
                if fpos[a] == 4056:
                    out.append('<a:fld id="{00000000-0000-0000-0000-000000000000}" type="slidenum">%s<a:t>&lt;number&gt;</a:t></a:fld>' % rpr)
                continue
            if sym:
                seg = "".join(chr(0xF000 + ord(c)) if 0x20 <= ord(c) < 0x100 else c for c in seg)
            for piece in re.split(r"(\t|\x0b)", seg):
                if piece == "":
                    continue
                if piece == "\x0b":
                    out.append("<a:br/>")
                else:
                    out.append(run_xml(piece, rpr))
    out.append("</a:p>")
    return "".join(out)


def text_xml(model, styles, t, fonts, presobj, ruler, pf9, sctx, slideno, wordart=None):
    text = t.text
    n = len(text)
    if t.pf is None:
        pfruns = [(n + 1, 0, {})]
        cfruns_all = [(n + 1, {})]
    else:
        pfruns, cfruns_all = t.pf, t.cf
    paras = []
    pos = 0
    for para in split_paras(text):
        paras.append((pos, pos + len(para)))
        pos += len(para) + 1
    if pf9 and all(e.get("auto") is None and not e.get("noscheme") for e in pf9):
        pf9 = None
    if pf9 and len(pf9) != len(pfruns):
        E = [e for e in pf9 if e.get("auto") is not None or e.get("noscheme")]
        R = [k for k, (_c, _l, d) in enumerate(pfruns) if d.get("bflags", 0) & 1]
        new = [None] * len(pfruns)
        for j, k in enumerate(R):
            if E:
                new[k] = E[j] if j < len(E) else E[-1]
        pf9 = new
    links = _link_ranges(model, t)
    fpos = {p: ty for ty, p in t.fields if 0 <= p < n}

    def pf_at(i):
        a = 0
        for k, (cnt, lvl, d) in enumerate(pfruns):
            if a <= i < a + cnt:
                return lvl, d, (pf9[k] if pf9 and k < len(pf9) else None)
            a += cnt
        return pfruns[-1][1], pfruns[-1][2], None

    def cf_ranges(s, e):
        out, a = [], 0
        for cnt, d in cfruns_all:
            lo, hi = max(a, s), min(a + cnt, e)
            if lo < hi:
                out.append((lo, hi, d))
            a += cnt
        return out
    body = []
    for (s, e), para in zip(paras, split_paras(text)):
        lvl, pfd, auto = pf_at(s)
        pf0, cf0 = styles.level(t.ttype if t.ttype is not None else 4, lvl)
        runs = []
        for lo, hi, d in cf_ranges(s, e):
            cf = dict(cf0)
            merge_cf(cf, d)
            runs.append((lo, hi, cf))
        body.append(paragraph_xml(model, styles, t, para, s, pfd, lvl, runs, fonts, presobj, ruler, auto, sctx, links, fpos, slideno))
    return "<p:txBody><a:bodyPr/>%s</p:txBody>" % "".join(body)


def shape_name(sh):
    b = sh.cplx.get(0x380)
    if b is None:
        return ""
    return b.decode("utf-16-le", "replace").rstrip("\x00")


def shape_descr(sh):
    b = sh.cplx.get(0x381)
    if b is None:
        return ""
    return b.decode("utf-16-le", "replace").split("\x00")[0]


def _half(v):
    return -((-v) // 2) if v < 0 else v // 2


def is_rotated(sh):
    r = sh.props.get(4)
    return isinstance(r, int) and (r & 0xFFFFFFFF) % (360 << 16) != 0


def anchor_emu(anchor, presobj, rotated=False):
    l, t, r, b = (mu(v) for v in anchor)
    w, h = r - l, b - t
    if presobj:
        x, y = _half(l + r) - (w + 1) // 2, _half(t + b) - (h + 1) // 2
    elif rotated:
        x, y = mu((anchor[0] + anchor[2]) / 2) - (w + 1) // 2, mu((anchor[1] + anchor[3]) / 2) - (h + 1) // 2
    else:
        x, y = l, t
    return (x * 360, y * 360, w * 360, h * 360)


SPT = {1: "rect", 2: "roundRect", 3: "ellipse", 4: "diamond", 5: "triangle", 6: "rtTriangle", 7: "parallelogram", 9: "hexagon", 10: "octagon",
       11: "plus", 12: "star5", 13: "rightArrow", 16: "cube", 20: "line", 22: "can", 23: "donut", 47: "borderCallout1", 56: "pentagon",
       61: "wedgeRectCallout", 62: "wedgeRoundRectCallout", 63: "wedgeEllipseCallout", 66: "leftArrow", 67: "downArrow", 68: "upArrow",
       69: "leftRightArrow", 70: "upDownArrow", 71: "irregularSeal1", 72: "irregularSeal2", 73: "lightningBolt", 77: "leftArrowCallout",
       78: "rightArrowCallout", 79: "upArrowCallout", 84: "bevel", 95: "blockArc", 96: "smileyFace", 97: "verticalScroll",
       98: "horizontalScroll", 106: "cloudCallout", 109: "flowChartProcess", 110: "flowChartDecision", 111: "flowChartInputOutput",
       112: "flowChartPredefinedProcess", 114: "flowChartDocument", 115: "flowChartMultidocument", 116: "flowChartTerminator",
       117: "flowChartPreparation", 120: "flowChartConnector", 125: "flowChartCollate", 128: "flowChartMerge", 132: "flowChartMagneticDisk",
       134: "flowChartDisplay", 136: "rect", 144: "rect", 145: "rect", 152: "rect", 154: "rect", 156: "rect", 158: "rect", 161: "rect",
       172: "rect", 173: "rect", 176: "flowChartAlternateProcess", 202: "rect", 4095: "rect"}
CONNECTORS = frozenset(range(32, 42))


def _fill_line(sh):
    p = sh.props
    ft = p.get(0x180, 0)
    solid = not isinstance(ft, tuple) and ft in (0, 4, 5, 6, 7)
    bf = p.get(0x1BF)
    fill = bool(solid and bf is not None and not isinstance(bf, tuple) and (bf & 0x10) and (bf >> 16) & 0x10)
    lf = p.get(0x1FF)
    line = bool(lf is not None and not isinstance(lf, tuple) and (lf & 0x08) and (lf >> 16) & 0x08)
    return fill, line


def _xform(T, a):
    ax, bx, ay, by = T
    if T == IDENT:
        return a
    return (ax + bx * a[0], ay + by * a[1], ax + bx * a[2], ay + by * a[3])


IDENT = (0, 1, 0, 1)


def pic_xml(model, sh, sid, pk, sctx, T):
    anchor = sh.anchor if sh.anchor is not None else sh.child_anchor
    if anchor is None:
        raise Unsupported("shape without anchor")
    pib = sh.props.get(0x104)
    if isinstance(pib, tuple) and pib[0] == "b":
        pib = pib[1]
    if pib is None or isinstance(pib, tuple):
        return None
    name = pk.media_name(pib)
    if name is None:
        return None
    rid = sctx.media(name)
    x, y, cx, cy = anchor_emu(_xform(T, anchor), False, is_rotated(sh))
    alt = shape_descr(sh)
    hidden = False
    sb = sh.props.get(0x3BF)
    if sb is not None and not isinstance(sb, tuple) and (sb & 0x2) and (sb >> 16) & 0x2:
        hidden = True
    return ('<p:pic><p:nvPicPr><p:cNvPr id="%d" name="%s"%s%s/><p:cNvPicPr/><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed="%s"/><a:stretch/></p:blipFill>'
            '<p:spPr><a:xfrm><a:off x="%d" y="%d"/><a:ext cx="%d" cy="%d"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></p:spPr></p:pic>'
            % (sid, esc(shape_name(sh)), ' descr="%s"' % esc(alt) if alt else "", ' hidden="1"' if hidden else "", rid, x, y, cx, cy))


def shape_text(model, slide, sh):
    if sh.text is None:
        return None, None, None
    pf9 = None
    recs = sh.text.children()
    ref = next((r for r in recs if r.type == 3998), None)
    if ref is not None:
        idx = M.U32(ref.buf, ref.body)[0]
        if idx >= len(slide.texts):
            raise Unsupported("outline ref")
        t = slide.texts[idx]
    else:
        t = M.parse_text(recs)
        M.parse_styletext(t)
    rr = next((x for x in recs if x.type == 4006), None)
    ruler = M.parse_ruler(rr) if rr is not None else (M.parse_ruler(t.ruler) if t.ruler is not None else None)
    for c in sh.clientdata:
        if c.type == 5000:
            sps = M.tagged_records(c, 4012)
            if sps:
                try:
                    pf9 = M.parse_sp9(sps[0])
                except Unsupported:
                    pf9 = None
    if ref is not None:
        pf9 = model.pf9.get((slide.slide_id, t.ttype))
    return t, ruler, pf9


def autofit_height(styles, t, w_emu):
    text = t.text
    n = len(text)
    pfr = t.pf or [(n + 1, 0, {})]
    cfr = t.cf or [(n + 1, {})]

    def at(runs, i):
        a = 0
        for r in runs:
            if a <= i < a + r[0]:
                return r
            a += r[0]
        return runs[-1]
    total = 0.0
    pos = 0
    avail0 = w_emu / 12700.0 - 14.4
    for para in text.split("\r"):
        pr = at(pfr, pos)
        pf0, cf0 = styles.level(t.ttype if t.ttype is not None else 4, pr[1] if t.pf else 0)
        pf = dict(pf0)
        merge_pf(pf, pr[2] if t.pf else {})
        cf = dict(cf0)
        if t.cf:
            merge_cf(cf, at(cfr, pos)[1])
        size = cf.get("size") or 18
        avail = max(avail0 - pf.get("left", 0) / 8.0, 10.0)
        wd = sum((0.4 if ord(c) < 0x250 else 0.8) for c in para) * size
        lines = max(1, int(math.ceil(wd / avail)))
        sp = pf.get("lsp", 100)
        total += lines * size * 1.2 * (sp / 100.0 if sp > 0 else 1.0) + (pf.get("spb", 0) / 100.0 * size if pf.get("spb", 0) > 0 else 0)
        pos += len(para) + 1
    return int(total * 35.28 + 254)


AF_TOL = float(os.environ.get("ATPARSER_PPT_AF_TOL", "0.25"))


def autofit_risk(model, slide, root, styles):
    items = []
    for sh in root.kids[1:]:
        if sh.kind == "grp" or not sh.hasfsp or sh.sptype in CONNECTORS:
            continue
        a = sh.anchor if sh.anchor is not None else sh.child_anchor
        if a is None:
            continue
        bf = sh.props.get(0xBF)
        af = sh.text is not None and isinstance(bf, int) and bool(bf & 2) and bool((bf >> 16) & 2) and not any(c.type == 3011 for c in sh.clientdata)
        items.append((sh, a, af, sh.text is not None or sh.sptype == 75))
    for sh, a, af, _txt in items:
        if not af:
            continue
        try:
            t, _r, _p = shape_text(model, slide, sh)
            if t is None:
                continue
            e = anchor_emu(a, False)
            est = autofit_height(styles, t, e[2])
        except Exception:  # noqa: BLE001
            continue
        st = e[3] / 360.0
        if abs(est - st) <= AF_TOL * max(st, 1):
            continue
        lo, hi = a[1], a[1] + max(a[3] - a[1], (est * 576 / 2540))
        for sh2, b, _af2, txt2 in items:
            if sh2 is sh or not txt2:
                continue
            hov = min(a[2], b[2]) - max(a[0], b[0])
            if hov <= 0 and lo <= b[1] <= hi and b[1] != a[1]:
                return True
    return False


def shape_xml(model, styles, slide, sh, sid, fonts, pk, sctx, T, slideno):
    if sh.kind == "grp":
        return group_xml(model, styles, slide, sh, sid, fonts, pk, sctx, T, slideno)
    if not sh.hasfsp:
        raise Unsupported("shape without Fsp")
    if sh.sptype in CONNECTORS:
        return ""
    ph = None
    exref = None
    for c in sh.clientdata:
        if c.type == 3011:
            ph = c.data
        elif c.type == 3009:
            exref = c
    if 0x39F in sh.props or 0x3A0 in sh.props:
        raise Unsupported("table shape")
    if sh.sptype == 75:
        if exref is not None:
            ref = M.U32(exref.buf, exref.body)[0] if exref.len >= 4 else None
            if model.exobjs.get(ref) is not None or 0x104 not in sh.props:
                return ole_xml(model, sh, sid, pk, sctx, T, exref)
        return pic_xml(model, sh, sid, pk, sctx, T) or ""
    hidden = False
    sb = sh.props.get(0x3BF)
    if sb is not None and not isinstance(sb, tuple) and (sb & 0x2) and (sb >> 16) & 0x2:
        hidden = True
    t, ruler, pf9 = shape_text(model, slide, sh)
    if t is None and 0xC0 in sh.cplx and sh.cplx[0xC0]:
        t = M.TextObj()
        t.ttype = 4
        t.text = sh.cplx[0xC0].decode("utf-16-le", "replace").split("\x00")[0]
        gs = sh.props.get(0xC3)
        if isinstance(gs, int) and (gs >> 16) > 0:
            t.pf = [(len(t.text) + 1, 0, {})]
            t.cf = [(len(t.text) + 1, {"size": min(gs >> 16, 999)})]
    anchor = sh.anchor if sh.anchor is not None else sh.child_anchor
    if anchor is None:
        raise Unsupported("shape without anchor")
    anchor = _xform(T, anchor)
    name = shape_name(sh)
    phx = ""
    presobj = False
    center = ph is not None and t is not None
    cls = SPT.get(sh.sptype, "cust")
    if sh.sptype == 0:
        cls = "cust"
    if ph is not None:
        pid = ph[4]
        if pid in (13, 14, 15, 16):
            if t is None:
                ph = None
            elif cls != "rect":
                ph = None
                name = ""
                cls = "rect"
            else:
                phx = '<p:ph type="%s"/>' % PH_TYPE[pid] if PH_TYPE[pid] else "<p:ph/>"
                presobj = True
                name = "PlaceHolder %d" % sid
        elif pid == 19:
            ph = None
            if t is not None and not (sh.text is not None and any(r.type == 3998 for r in sh.text.children())):
                name = ""
        elif pid in PH_FOOT:
            if t is None:
                ph = None
            else:
                phx = '<p:ph type="%s" idx="%d"/>' % (PH_FOOT[pid], pid - 6)
                name = "PlaceHolder %d" % sid
        else:
            ph = None
    x, y, cx, cy = anchor_emu(anchor, center, is_rotated(sh) and not center)
    fill, line = _fill_line(sh)
    if presobj:
        fill = line = False
    geom = '<a:custGeom/>' if cls == "cust" else '<a:prstGeom prst="%s"><a:avLst/></a:prstGeom>' % cls
    spp = '<a:xfrm><a:off x="%d" y="%d"/><a:ext cx="%d" cy="%d"/></a:xfrm>%s' % (x, y, cx, cy, geom)
    if fill:
        spp += '<a:solidFill><a:srgbClr val="000000"/></a:solidFill>'
    if line:
        spp += '<a:ln><a:solidFill><a:srgbClr val="000000"/></a:solidFill></a:ln>'
    sp = ['<p:sp><p:nvSpPr><p:cNvPr id="%d" name="%s"%s/><p:cNvSpPr/><p:nvPr>%s</p:nvPr></p:nvSpPr><p:spPr>%s</p:spPr>' % (sid, esc(name), ' hidden="1"' if hidden else "", phx, spp)]
    if t is not None:
        sp.append(text_xml(model, styles, t, fonts, presobj, ruler, pf9, sctx, slideno))
    else:
        sp.append("<p:txBody><a:bodyPr/><a:p/></p:txBody>")
    sp.append("</p:sp>")
    return "".join(sp)


def _edges(vals, tol=3):
    out = []
    for v in sorted(vals):
        if out and v - out[-1][-1] <= tol:
            out[-1].append(v)
        else:
            out.append([v])
    return [sum(x) / len(x) for x in out], out


def _snap(edges, v, tol=3):
    best = min(range(len(edges)), key=lambda i: abs(edges[i] - v))
    return best if abs(edges[best] - v) <= tol else None


def table_cells(g):
    kids = g.kids[1:]
    cells, lines = [], 0
    for k in kids:
        if k.kind == "grp" or not k.hasfsp:
            return None
        if k.sptype == 1:
            if any(c.type in (3011, 3009) for c in k.clientdata):
                return None
            cells.append(k)
        elif k.sptype == 20:
            lines += 1
        else:
            return None
    if len(cells) < 2 or (lines < 2 and not (g.kids[0].tabflag and _hc_ppt("ppttabflag"))):
        return None
    return cells


def table_xml(model, styles, slide, g, cells, sid, fonts, pk, sctx, T, slideno):
    gs = g.kids[0]
    rect = gs.anchor if gs.anchor is not None else gs.child_anchor
    if rect is None:
        raise Unsupported("group without anchor")
    import struct
    F = struct.unpack("<iiii", gs.grp)
    fw, fh = F[2] - F[0], F[3] - F[1]
    rw, rh = rect[2] - rect[0], rect[3] - rect[1]
    sx = rw / fw if fw else 1.0
    sy = rh / fh if fh else 1.0

    def to_parent(a):
        return (rect[0] + (a[0] - F[0]) * sx, rect[1] + (a[1] - F[1]) * sy, rect[0] + (a[2] - F[0]) * sx, rect[1] + (a[3] - F[1]) * sy)
    rects = []
    for c in cells:
        a = c.anchor if c.anchor is not None else c.child_anchor
        if a is None:
            raise Unsupported("cell without anchor")
        rects.append(_xform(T, to_parent(a)))
    xe, _ = _edges([r[0] for r in rects] + [r[2] for r in rects])
    ye, _ = _edges([r[1] for r in rects] + [r[3] for r in rects])
    nr, nc = len(ye) - 1, len(xe) - 1
    if nr < 1 or nc < 1 or nr * nc > 4000:
        return None
    grid = [[None] * nc for _ in range(nr)]
    placed = []
    for c, r in zip(cells, rects):
        c0, c1, r0, r1 = _snap(xe, r[0]), _snap(xe, r[2]), _snap(ye, r[1]), _snap(ye, r[3])
        if None in (c0, c1, r0, r1) or c1 <= c0 or r1 <= r0:
            return None
        for i in range(r0, r1):
            for j in range(c0, c1):
                if grid[i][j] is not None:
                    return None
        for i in range(r0, r1):
            for j in range(c0, c1):
                grid[i][j] = (c, r0, c0, r1, c1)
        placed.append((c, r0, c0, r1, c1))
    cols = [(mu(xe[i + 1]) - mu(xe[i])) * 360 for i in range(nc)]
    rows_h = [(mu(ye[i + 1]) - mu(ye[i])) * 360 for i in range(nr)]
    trs = []
    for i in range(nr):
        tcs = []
        for j in range(nc):
            cell = grid[i][j]
            if cell is None:
                tcs.append('<a:tc><a:txBody><a:bodyPr/><a:p/></a:txBody><a:tcPr/></a:tc>')
                continue
            c, r0, c0, r1, c1 = cell
            if (i, j) == (r0, c0):
                t, ruler, pf9 = shape_text(model, slide, c)
                body = text_xml(model, styles, t, fonts, False, ruler, pf9, sctx, slideno) if t is not None else "<p:txBody><a:bodyPr/><a:p/></p:txBody>"
                body = body.replace("<p:txBody>", "<a:txBody>").replace("</p:txBody>", "</a:txBody>")
                at = (' gridSpan="%d"' % (c1 - c0) if c1 - c0 > 1 else "") + (' rowSpan="%d"' % (r1 - r0) if r1 - r0 > 1 else "")
                tcs.append('<a:tc%s>%s<a:tcPr/></a:tc>' % (at, body))
            else:
                at = (' hMerge="1"' if j > c0 else "") + (' vMerge="1"' if i > r0 else "")
                tcs.append('<a:tc%s><a:txBody><a:bodyPr/><a:p/></a:txBody><a:tcPr/></a:tc>' % at)
        trs.append('<a:tr h="%d">%s</a:tr>' % (rows_h[i], "".join(tcs)))
    l, t_, r_, b_ = (mu(v) for v in _xform(T, to_parent(F) if False else rect))
    x0, y0 = mu(xe[0]), mu(ye[0])
    x1, y1 = mu(xe[-1]), mu(ye[-1])
    return ('<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="%d" name=""/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr>'
            '<p:xfrm><a:off x="%d" y="%d"/><a:ext cx="%d" cy="%d"/></p:xfrm><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/table">'
            '<a:tbl><a:tblPr/><a:tblGrid>%s</a:tblGrid>%s</a:tbl></a:graphicData></a:graphic></p:graphicFrame>'
            % (sid, x0 * 360, y0 * 360, (x1 - x0) * 360, (y1 - y0) * 360, "".join('<a:gridCol w="%d"/>' % w for w in cols), "".join(trs)))


def group_transform(g, rect, T):
    import struct
    from fractions import Fraction
    gs = g.kids[0]
    F = struct.unpack("<iiii", gs.grp)
    fw, fh = F[2] - F[0], F[3] - F[1]
    rw, rh = rect[2] - rect[0], rect[3] - rect[1]
    sx = 1 if (fw == rw or fw == 0) else Fraction(rw, fw)
    sy = 1 if (fh == rh or fh == 0) else Fraction(rh, fh)
    ax = rect[0] - F[0] * sx
    ay = rect[1] - F[1] * sy
    A, B, C, D = T
    Tc = (A + B * ax, B * sx, C + D * ay, D * sy)
    if Tc[1] == 1 and Tc[3] == 1 and Tc[0] == int(Tc[0]) and Tc[2] == int(Tc[2]):
        Tc = (int(Tc[0]), 1, int(Tc[2]), 1)
    return Tc


def group_xml(model, styles, slide, g, sid, fonts, pk, sctx, T, slideno):
    if not g.kids or g.kids[0].grp is None or len(g.kids[0].grp) != 16:
        raise Unsupported("group without Fspgr")
    gs = g.kids[0]
    rect = gs.anchor if gs.anchor is not None else gs.child_anchor
    if rect is None:
        raise Unsupported("group without anchor")
    cells = table_cells(g)
    if cells is not None:
        tx = table_xml(model, styles, slide, g, cells, sid, fonts, pk, sctx, T, slideno)
        if tx is not None:
            return tx
    Tc = group_transform(g, rect, T)
    l, t, r, b = (mu(v) for v in _xform(T, rect))
    off, ext = (l * 360, t * 360), ((r - l) * 360, (b - t) * 360)
    xf = ('<a:xfrm><a:off x="%d" y="%d"/><a:ext cx="%d" cy="%d"/><a:chOff x="%d" y="%d"/><a:chExt cx="%d" cy="%d"/></a:xfrm>'
          % (off + ext + off + ext))
    kids = []
    for k in g.kids[1:]:
        sid += 1
        kids.append(shape_xml(model, styles, slide, k, sid, fonts, pk, sctx, Tc, slideno))
    return ('<p:grpSp><p:nvGrpSpPr><p:cNvPr id="%d" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr>%s</p:grpSpPr>%s</p:grpSp>'
            % (sid, xf, "".join(kids)))


_ODF = {"chart": "urn:oasis:names:tc:opendocument:xmlns:chart:1.0", "table": "urn:oasis:names:tc:opendocument:xmlns:table:1.0",
        "text": "urn:oasis:names:tc:opendocument:xmlns:text:1.0", "office": "urn:oasis:names:tc:opendocument:xmlns:office:1.0"}
C_NS = ('xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" '
        'xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"')


def _ole_storage(model, ex):
    import io
    import zlib
    try:
        r = model.deck.record_at_persist(ex["persist"])
    except Unsupported:
        return None
    if r.type != 4113:
        return None
    d = r.data
    if r.inst == 1:
        if len(d) < 4:
            return None
        try:
            dz = zlib.decompressobj()
            d = dz.decompress(d[4:], 256 << 20)
            if dz.unconsumed_tail:
                return None
        except zlib.error:
            return None
    if d[:8] != b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1":
        return None
    try:
        import olefile
        return olefile.OleFileIO(io.BytesIO(d)), d
    except Exception:  # noqa: BLE001
        return None


def _cell_range(addr):
    m = re.findall(r"\$?([A-Z]+)\$?(\d+)", addr or "")
    if not m:
        return []
    pts = []
    for col, row in m:
        c = 0
        for ch in col:
            c = c * 26 + ord(ch) - 64
        pts.append((int(row) - 1, c - 1))
    if len(pts) == 1:
        return pts
    (r0, c0), (r1, c1) = pts[0], pts[-1]
    return [(r, c) for r in range(r0, r1 + 1) for c in range(c0, c1 + 1)]


def _odf_num_code(root, q):
    N = "{urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0}"
    S = "{urn:oasis:names:tc:opendocument:xmlns:style:1.0}"
    codes = {}
    for st in root.iter():
        if not isinstance(st.tag, str) or not st.tag.startswith(N) or not st.tag.endswith("-style") or not st.get(S + "name"):
            continue
        out, general, date = [], True, st.tag in (N + "date-style", N + "time-style")
        for x in st:
            n = x.tag[len(N):] if isinstance(x.tag, str) and x.tag.startswith(N) else ""
            if n == "number":
                d = x.get(N + "decimal-places")
                grp = x.get(N + "grouping") == "true"
                if d is None and not grp:
                    out.append("General")
                else:
                    dmin = x.get(N + "min-decimal-places")
                    k = int(d or 0)
                    m = k if dmin is None else min(k, int(dmin or 0))
                    out.append(("#,##0" if grp else "0") + ("." + "0" * m + "#" * (k - m) if k else ""))
                    general = False
            elif n == "text" and x.text:
                out.append(x.text if x.text.strip() in ("%", "-", "/", ".", ":", "") else '"%s"' % x.text.replace('"', ""))
                general = general and date
            elif n == "currency-symbol" and x.text:
                out.append('"%s"' % x.text.replace('"', ""))
                general = False
            elif date and n in ("year", "month", "day", "hours", "minutes", "seconds"):
                long_ = x.get(N + "style") == "long"
                out.append({"year": "yyyy" if long_ else "yy", "month": ("mmmm" if long_ else "mmm") if x.get(N + "textual") == "true" else ("mm" if long_ else "m"),
                            "day": "dd" if long_ else "d", "hours": "hh" if long_ else "h", "minutes": "mm" if long_ else "m", "seconds": "ss" if long_ else "s"}[n])
                general = False
        codes[st.get(S + "name")] = "" if general else "".join(out)
    res = {}
    for st in root.iter(S + "style"):
        ds = st.get(S + "data-style-name")
        if ds and st.get(S + "name"):
            res[st.get(S + "name")] = codes.get(ds, "")
    return res


def _float0(v):
    try:
        return float(v)
    except (TypeError, ValueError):
        return 0.0


def odf_chart_to_ooxml(content):
    from lxml import etree
    root = etree.fromstring(content, etree.XMLParser(resolve_entities=False, no_network=True, huge_tree=True))
    q = lambda p, n: "{%s}%s" % (_ODF[p], n)  # noqa: E731
    ch = next(root.iter(q("chart", "chart")), None)
    if ch is None:
        raise Unsupported("no ODF chart")

    def txt(el):
        return " ".join("".join(x.itertext()).strip() for x in el.iter(q("text", "p")) if "".join(x.itertext()).strip())
    fmt_ = _hc_ppt("odfchartfmt")
    codes = _odf_num_code(root, q) if fmt_ else {}
    title = ""
    t = next((c for c in ch if c.tag == q("chart", "title")), None)
    if t is not None:
        title = txt(t)
    tbl = next(ch.iter(q("table", "table")), None)
    grid = []
    if tbl is not None:
        for row in tbl.iter(q("table", "table-row")):
            r = []
            for cell in row:
                if cell.tag != q("table", "table-cell"):
                    continue
                vt = cell.get(q("office", "value-type"))
                v = cell.get(q("office", "value")) if vt in ("float", "percentage", "currency") else txt(cell)
                if fmt_ and vt in ("float", "percentage", "currency") and (v or "").lower() in ("nan", "inf", "-inf", "1.#nan"):
                    v = ""
                elif fmt_ and vt not in ("float", "percentage", "currency"):
                    own = next((x for x in cell if x.tag == q("text", "p")), None)
                    if own is not None and any(x.tag == q("text", "list") for x in cell):
                        v = "".join(own.itertext()).strip()
                rep = int(cell.get(q("table", "number-columns-repeated"), "1") or 1)
                r.extend([(vt, v or "")] * min(rep, 1000))
            rep = int(row.get(q("table", "number-rows-repeated"), "1") or 1)
            grid.extend([r] * min(rep, 1000))

    def cells(addr):
        out = []
        for r, c in _cell_range(addr):
            out.append(grid[r][c] if r < len(grid) and c < len(grid[r]) else ("string", ""))
        return out
    cats = []
    cat_code = ""
    axt = {}
    for ax in ch.iter(q("chart", "axis")):
        cr = next(ax.iter(q("chart", "categories")), None)
        if cr is not None and not cats:
            cv = cells(cr.get(q("table", "cell-range-address")))
            cats = [v for _t, v in cv]
            if any(k.endswith("}axis-type") and v == "date" for k, v in ax.attrib.items()) and cv and all(t_ == "float" for t_, _v in cv):
                cat_code = codes.get(ax.get(q("chart", "style-name")), "")
        at = next((c for c in ax if c.tag == q("chart", "title")), None)
        if at is not None and txt(at):
            axt[ax.get(q("chart", "dimension"))] = txt(at)
    sers = []
    scode = []
    for s in ch.iter(q("chart", "series")):
        lab = cells(s.get(q("chart", "label-cell-address")))
        name = lab[0][1] if lab else ""
        vals = cells(s.get(q("chart", "values-cell-range-address")))
        if fmt_:
            cls = s.get(q("chart", "class")) or ch.get(q("chart", "class")) or ""
            dom = [cells(x.get(q("table", "cell-range-address"))) for x in s if x.tag == q("chart", "domain")]
            if cls.endswith((":scatter", ":bubble")) and dom and dom[-1]:
                if cls.endswith(":bubble") and len(dom) >= 2:
                    vals = dom[0]
                if not cats:
                    cats = [v for _t, v in dom[-1]]
        sers.append((name, vals))
        code = codes.get(s.get(q("chart", "style-name")), "")
        if "%" in code and any(abs(x) > 1 for x in map(_float0, (v for _t, v in vals))):
            code = ""
        scode.append(code)
    if not sers:
        raise Unsupported("chart without series")

    def pts(vals, num):
        return "".join('<c:pt idx="%d"><c:v>%s</c:v></c:pt>' % (i, esc(v, False)) for i, v in enumerate(vals) if (v != "" or not num))
    body = []
    for i, (name, vals) in enumerate(sers):
        sc = ""
        if cats:
            sc = '<c:cat><c:strRef><c:f>categories</c:f><c:strCache><c:ptCount val="%d"/>%s</c:strCache></c:strRef></c:cat>' % (len(cats), pts(cats, False))
            if cat_code:
                sc = '<c:cat><c:numRef><c:f>categories</c:f><c:numCache><c:formatCode>%s</c:formatCode><c:ptCount val="%d"/>%s</c:numCache></c:numRef></c:cat>' % (esc(cat_code, False), len(cats), pts(cats, False))
        body.append('<c:ser><c:idx val="%d"/><c:order val="%d"/><c:tx><c:strRef><c:f>label %d</c:f><c:strCache><c:ptCount val="1"/><c:pt idx="0"><c:v>%s</c:v></c:pt></c:strCache></c:strRef></c:tx>%s'
                    '<c:val><c:numRef><c:f>%d</c:f><c:numCache><c:formatCode>%s</c:formatCode><c:ptCount val="%d"/>%s</c:numCache></c:numRef></c:val></c:ser>'
                    % (i, i, i, esc(name, False), sc, i, esc(scode[i] or "General", False), len(vals), pts([v for _t, v in vals], True)))

    def title_xml(x):
        return '<c:title><c:tx><c:rich><a:bodyPr/><a:p><a:r><a:t>%s</a:t></a:r></a:p></c:rich></c:tx></c:title>' % esc(x, False)
    axes = ""
    if axt.get("x"):
        axes += '<c:catAx><c:delete val="0"/>%s</c:catAx>' % title_xml(axt["x"])
    if axt.get("y"):
        axes += '<c:valAx><c:delete val="0"/>%s</c:valAx>' % title_xml(axt["y"])
    return ('<?xml version="1.0" encoding="UTF-8" standalone="yes"?><c:chartSpace %s><c:chart>%s<c:plotArea><c:barChart>%s</c:barChart>%s</c:plotArea></c:chart></c:chartSpace>'
            % (C_NS, title_xml(title) if title else "", "".join(body), axes)).encode("utf-8")


EMB_PROG = (("Workbook", "Excel.Sheet.8"), ("Book", "Excel.Sheet.5"), ("1Table", "Word.Document.8"), ("0Table", "Word.Document.8"), ("WordDocument", "Word.Document.8"),
            ("PowerPoint Document", "PowerPoint.Show.8"))


def _embedded_readable(prog, raw):
    import shutil
    import tempfile
    if prog.startswith("Word"):
        raise Unsupported("embedded Word document")
    d = tempfile.mkdtemp(prefix="atparser_embp_")
    try:
        if prog.startswith("Excel"):
            from . import xls_native
            path = os.path.join(d, "e.xls")
            with open(path, "wb") as f:
                f.write(raw)
            try:
                xls_native.read(path)
            except Exception as e:  # noqa: BLE001
                raise Unsupported("embedded workbook needs LibreOffice: %s" % str(e)[:60])
        elif prog.startswith("PowerPoint"):
            raise Unsupported("embedded presentation")
    finally:
        shutil.rmtree(d, ignore_errors=True)


def ole_xml(model, sh, sid, pk, sctx, T, exref):
    anchor = sh.anchor if sh.anchor is not None else sh.child_anchor
    if anchor is None:
        raise Unsupported("shape without anchor")
    x, y, cx, cy = anchor_emu(_xform(T, anchor), False)
    frame = ('<p:graphicFrame><p:nvGraphicFramePr><p:cNvPr id="%d" name="%s"/><p:cNvGraphicFramePr/><p:nvPr/></p:nvGraphicFramePr>'
             '<p:xfrm><a:off x="%d" y="%d"/><a:ext cx="%d" cy="%d"/></p:xfrm><a:graphic><a:graphicData uri="%%s">%%s</a:graphicData></a:graphic></p:graphicFrame>'
             % (sid, esc(shape_name(sh)), x, y, cx, cy))
    ref = M.U32(exref.buf, exref.body)[0] if exref.len >= 4 else None
    ex = model.exobjs.get(ref)
    cache = model.__dict__.setdefault("_ole_cache", {})
    if ref not in cache:
        cache[ref] = _ole_storage(model, ex) if ex is not None and ex["kind"] == 4044 else None
    st = cache[ref]
    if ex is not None and ex.get("sub") == 6:
        raise Unsupported("equation object: LibreOffice turns it into a formula")
    if st is not None:
        ole, raw = st
        names = {"/".join(n) for n in ole.listdir()}
        cd = b""
        try:
            if ole.exists("\x01CompObj"):
                cd = ole.openstream("\x01CompObj").read().lower()
        except Exception:  # noqa: BLE001
            pass
        if "Equation Native" in names or b"equation" in cd or b"mathtype" in cd or b"math" in cd or str(ole.root.clsid).upper()[:8] in ("0002CE02", "0003000B", "0003000C", "00021A14X"):
            raise Unsupported("equation object: LibreOffice turns it into a formula")
        if "package_stream" in names:
            try:
                import zipfile
                import io
                z = zipfile.ZipFile(io.BytesIO(ole.openstream("package_stream").read()))
                mime = z.read("mimetype") if "mimetype" in z.namelist() else b""
                if b"formula" in mime or b"math" in mime:
                    raise Unsupported("ODF formula object: LibreOffice turns it into a formula")
                if b"chart" in mime:
                    part = "ppt/charts/chart%d.xml" % (len([p for p in pk.parts if p.startswith("ppt/charts/chart")]) + 1)
                    pk.parts[part] = odf_chart_to_ooxml(z.read("content.xml"))
                    rid = sctx.rel("chart", "../charts/" + part.rsplit("/", 1)[-1])
                    return frame % ("http://schemas.openxmlformats.org/drawingml/2006/chart", '<c:chart xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" r:id="%s"/>' % rid)
            except Unsupported:
                raise
            except Exception:  # noqa: BLE001
                pass
        prog = None
        for stream, p in EMB_PROG:
            if stream in names:
                prog = p
                break
        if prog and prog.startswith("Excel.Sheet") and ex.get("sub") in (4, 14):
            prog = prog.replace("Sheet", "Chart")
        if prog is None and ex.get("sub") == 1 and 0x104 in sh.props:
            px = pic_xml(model, sh, sid, pk, sctx, T)
            if px:
                return px
        if "Package" in names:
            prog = "Excel.Sheet.12"
            raw_main = ole.openstream("Package").read()
            if raw_main[:4] == b"PK\x03\x04":
                pass
        if prog:
            try:
                _embedded_readable(prog, raw)
            except Unsupported:
                if os.environ.get("ATPARSER_PPT_EMB") != "skip":
                    raise
                return frame % ("http://schemas.openxmlformats.org/presentationml/2006/ole", "<p:oleObj/>")
            part = "ppt/embeddings/oleObject%d.bin" % (len([p for p in pk.parts if p.startswith("ppt/embeddings/")]) + 1)
            pk.parts[part] = raw
            rid = sctx.rel("oleObject", "../embeddings/" + part.rsplit("/", 1)[-1])
            return frame % ("http://schemas.openxmlformats.org/presentationml/2006/ole", '<p:oleObj progId="%s" r:id="%s"/>' % (prog, rid))
    return frame % ("http://schemas.openxmlformats.org/presentationml/2006/ole", "<p:oleObj/>")


def notes_text(model, slide):
    rec_texts = model.notes.get(slide.notes_ref)
    if rec_texts is None:
        return []
    rec, texts = rec_texts
    dr = [k for k in rec.children() if k.type == 1036]
    if not dr:
        return []
    root, _ = M.parse_drawing(dr[0])
    out = []

    def walk(sh):
        if sh.kind == "grp":
            for k in sh.kids:
                walk(k)
            return
        for c in sh.clientdata:
            if c.type == 3011 and c.data[4] == 12 and sh.text is not None:
                recs = sh.text.children()
                ref = next((r for r in recs if r.type == 3998), None)
                if ref is not None:
                    idx = M.U32(ref.buf, ref.body)[0]
                    if idx >= len(texts):
                        continue
                    t = texts[idx]
                else:
                    t = M.parse_text(recs)
                for para in t.text.split("\r"):
                    para = "".join(ch for ch in para if ch == "\x0b" or ch >= " ")
                    if para.strip():
                        out.append(para)
    walk(root)
    return out


def summary_info(model):
    d = model.deck.streams.get("\x05SummaryInformation")
    if d is None:
        return None, None
    import struct
    if len(d) < 48 or d[:2] != b"\xfe\xff":
        raise Unsupported("SummaryInformation header")
    nsets = struct.unpack_from("<I", d, 24)[0]
    if nsets != 1 or d[2:4] != b"\x00\x00" or d[28:44] != bytes.fromhex("e0859ff2f94f6810ab9108002b27b3d9"):
        raise Unsupported("SummaryInformation header")
    off = struct.unpack_from("<I", d, 44)[0]
    if off + 8 > len(d):
        raise Unsupported("SummaryInformation offset")
    size, nprops = struct.unpack_from("<II", d, off)
    if off + size > len(d) or nprops > 64:
        raise Unsupported("SummaryInformation size")
    props = {}
    for i in range(nprops):
        pid, po = struct.unpack_from("<II", d, off + 8 + 8 * i)
        props[pid] = off + po
    cp = 1252
    if 1 in props:
        t, v = struct.unpack_from("<Hxxh", d, props[1])
        if t != 2:
            raise Unsupported("codepage property type")
        cp = v & 0xFFFF
    def text(pid):
        if pid not in props:
            return None
        o = props[pid]
        t = struct.unpack_from("<H", d, o)[0]
        n = struct.unpack_from("<I", d, o + 4)[0]
        if t == 0x1E:
            raw = d[o + 8:o + 8 + n]
            if len(raw) != n:
                raise Unsupported("SummaryInformation string")
            raw = raw.split(b"\x00")[0]
            if cp == 65001:
                enc = "utf-8"
            elif cp in (1252, 949, 936, 950, 932, 1250, 1251, 1253, 1254, 1255, 1256, 1257, 1258, 874, 1361):
                enc = "cp%d" % cp
            elif cp == 10000:
                enc = "mac_roman"
            elif cp in (10001, 10002, 10003, 10008, 10029, 10079, 10081, 10082):
                enc = {10001: "mac_roman", 10002: "big5", 10003: "euc_kr", 10008: "gb2312", 10029: "mac_latin2", 10079: "mac_iceland", 10081: "mac_turkish", 10082: "mac_croatian"}[cp]
            else:
                enc = "cp1252"
            try:
                return raw.decode(enc)
            except UnicodeDecodeError:
                raise Unsupported("SummaryInformation text")
        if t == 0x1F:
            raw = d[o + 8:o + 8 + 2 * n]
            if len(raw) != 2 * n:
                raise Unsupported("SummaryInformation string")
            return raw.decode("utf-16-le").split("\x00")[0]
        raise Unsupported("SummaryInformation property type %x" % t)
    return text(2), text(4)


def _hf_info(h):
    at = [y for y in h.children() if y.type == 4058]
    if len(at) != 1 or at[0].len != 4:
        raise Unsupported("header / footer settings")
    texts = {}
    for y in h.children():
        if y.type == 4026:
            texts[y.inst] = y.data.decode("utf-16-le", "replace")
    return M.U16(at[0].buf, at[0].body + 2)[0], texts


def _footer_text(model, slide, master):
    doc = model.deck.record_at_persist(model.deck.doc_ref)
    src = [x for x in slide.rec.children() if x.type == 4057] or [x for x in master[0].children() if x.type == 4057] \
        or [x for x in doc.children() if x.type == 4057 and x.inst == 3]
    for h in src:
        try:
            flags, texts = _hf_info(h)
        except Unsupported:
            continue
        if flags & 0x20:
            ft = texts.get(2, "").strip("\x00 ")
            if ft:
                return texts.get(2, "").split("\x00")[0]
    return None


def _master_shapes(model, master, pk, lctx):
    rec = master[0]
    dr = [k for k in rec.children() if k.type == 1036]
    if not dr:
        return []
    root, _ = M.parse_drawing(dr[0])
    out = []
    sid = [100]

    def walk(sh, T):
        if sh.kind == "grp":
            if not sh.kids or sh.kids[0].grp is None or len(sh.kids[0].grp) != 16:
                return
            gs = sh.kids[0]
            rect = gs.anchor if gs.anchor is not None else gs.child_anchor
            if rect is None:
                return
            Tc = group_transform(sh, rect, T)
            for k in sh.kids[1:]:
                walk(k, Tc)
            return
        if sh.sptype == 75 and sh.hasfsp and not any(c.type in (3011, 3009) for c in sh.clientdata):
            sid[0] += 1
            x = pic_xml(model, sh, sid[0], pk, lctx, T)
            if x:
                out.append(x)
    for k in root.kids[1:]:
        walk(k, IDENT)
    return out


def build_package(model):
    pk = Pkg(model)
    parts = pk.parts
    sx, sy = model.slide_size
    slides = []
    rels = []
    fonts = model.fonts
    layouts = {}
    for k, s in enumerate(model.slides, 1):
        master = model.masters.get(s.master_ref)
        if master is None:
            raise Unsupported("slide master missing")
        mrec = master[0]
        mfull = master
        if mrec.type == 1006:
            mref = next((M.struct.unpack_from("<I", x.buf, x.body + 12)[0] for x in mrec.children() if x.type == 1007), None)
            mm = model.masters.get(mref)
            if mm is not None and mm[0].type == 1016:
                master = mm
        styles = Styles(model, master)
        sctx = SlideCtx(pk)
        root, other = M.parse_drawing(s.drawing)
        if autofit_risk(model, s, root, styles):
            raise Unsupported("auto-fit text box next to another box: reading order depends on LibreOffice's font metrics")
        body = []
        sid = 1
        ft = _footer_text(model, s, mfull)
        if ft:
            sid += 1
            body.append('<p:sp><p:nvSpPr><p:cNvPr id="%d" name="PlaceHolder %d"/><p:cNvSpPr/><p:nvPr><p:ph type="ftr" idx="2"/></p:nvPr></p:nvSpPr><p:spPr/>'
                        '<p:txBody><a:bodyPr/><a:p><a:r><a:t>%s</a:t></a:r></a:p></p:txBody></p:sp>' % (sid, sid - 1, esc(ft, False)))
        for sh in root.kids[1:]:
            sid += 1
            body.append(shape_xml(model, styles, s, sh, sid, fonts, pk, sctx, IDENT, k))
        if s.satflags & 1 if hasattr(s, "satflags") else True:
            lk = s.master_ref
            if lk not in layouts:
                lctx = SlideCtx(pk)
                shapes = _master_shapes(model, mfull, pk, lctx)
                if mfull is not master:
                    sa = next((x for x in mfull[0].children() if x.type == 1007), None)
                    if sa is not None and sa.len >= 22 and M.U16(sa.buf, sa.body + 20)[0] & 1:
                        shapes = _master_shapes(model, master, pk, lctx) + shapes
                if shapes:
                    ln_ = len(layouts) + 1
                    parts["ppt/slideLayouts/slideLayout%d.xml" % ln_] = (
                        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:sldLayout %s><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>'
                        '<p:grpSpPr/>%s</p:spTree></p:cSld></p:sldLayout>' % (NS, "".join(shapes))).encode("utf-8")
                    lrels = lctx.rels + ['<Relationship Id="rId%d" Type="%sslideMaster" Target="../slideMasters/slideMaster1.xml"/>' % (lctx.n + 1, REL)]
                    parts["ppt/slideLayouts/_rels/slideLayout%d.xml.rels" % ln_] = ('<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">%s</Relationships>' % "".join(lrels)).encode("utf-8")
                    layouts[lk] = "slideLayout%d.xml" % ln_
                else:
                    layouts[lk] = None
            if layouts[lk]:
                sctx.rels.append('<Relationship Id="rId%d" Type="%sslideLayout" Target="../slideLayouts/%s"/>' % (sctx.n + 1, REL, layouts[lk]))
                sctx.n += 1
        xml = ('<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:sld %s%s><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>'
               '<p:grpSpPr/>%s</p:spTree></p:cSld></p:sld>') % (NS, ' show="0"' if s.hidden else "", "".join(body))
        parts["ppt/slides/slide%d.xml" % k] = xml.encode("utf-8")
        try:
            nt = notes_text(model, s) if s.notes_ref else []
        except Unsupported:
            nt = []
        if nt:
            def _para(x):
                return "<a:p>%s</a:p>" % "<a:br/>".join("<a:r><a:t>%s</a:t></a:r>" % esc(y, False) for y in x.split("\x0b") if y)
            nx = ('<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:notes %s><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/>'
                  '<p:sp><p:nvSpPr><p:cNvPr id="3" name="PlaceHolder 2"/><p:cNvSpPr/><p:nvPr><p:ph type="body"/></p:nvPr></p:nvSpPr><p:spPr/><p:txBody><a:bodyPr/>%s</p:txBody></p:sp>'
                  '</p:spTree></p:cSld></p:notes>') % (NS, "".join(_para(x) for x in nt))
            parts["ppt/notesSlides/notesSlide%d.xml" % k] = nx.encode("utf-8")
            sctx.rels.append('<Relationship Id="rId9" Type="%snotesSlide" Target="../notesSlides/notesSlide%d.xml"/>' % (REL, k))
        if sctx.rels:
            parts["ppt/slides/_rels/slide%d.xml.rels" % k] = ('<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">%s</Relationships>' % "".join(sctx.rels)).encode("utf-8")
        rels.append('<Relationship Id="rId%d" Type="%sslide" Target="slides/slide%d.xml"/>' % (k + 10, REL, k))
        slides.append('<p:sldId id="%d" r:id="rId%d"/>' % (255 + k, k + 10))
    if layouts and any(layouts.values()):
        parts["ppt/slideMasters/slideMaster1.xml"] = ('<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:sldMaster %s><p:cSld><p:spTree><p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr><p:grpSpPr/></p:spTree></p:cSld></p:sldMaster>' % NS).encode("utf-8")
    try:
        title, author = summary_info(model)
    except (Unsupported, struct.error):
        title = author = None
    core = []
    if title:
        core.append("<dc:title>%s</dc:title>" % esc(title, False))
    if author:
        core.append("<dc:creator>%s</dc:creator>" % esc(author, False))
    if core:
        parts["docProps/core.xml"] = ('<?xml version="1.0" encoding="UTF-8" standalone="yes"?><cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" '
                                      'xmlns:dc="http://purl.org/dc/elements/1.1/">%s</cp:coreProperties>' % "".join(core)).encode("utf-8")
    if sx <= 0 or sy <= 0 or sx > 100000 or sy > 100000:
        raise Unsupported("slide size %dx%d" % (sx, sy))
    parts["ppt/presentation.xml"] = ('<?xml version="1.0" encoding="UTF-8" standalone="yes"?><p:presentation %s><p:sldIdLst>%s</p:sldIdLst><p:sldSz cx="%d" cy="%d"/></p:presentation>'
                                     % (NS, "".join(slides), sx * 1587 + sx // 2, sy * 1587 + sy // 2)).encode("utf-8")
    parts["ppt/_rels/presentation.xml.rels"] = ('<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">%s</Relationships>' % "".join(rels)).encode("utf-8")
    return parts


def read(path):
    from . import pptx as P
    with open(path, "rb") as fh:
        raw = fh.read()
    model = M.build_model(raw)
    parts = build_package(model)
    from .. import chromecap as _cc, trace as _tr
    snap = ({k: list(v) for k, v in _cc._d().items()}, {k: set(v) for k, v in _cc._TL.seen.items()}, len(_tr.FIRES))
    old = P._LEGACY_PPT[0]
    P._LEGACY_PPT[0] = True
    try:
        r = P.read(DictZip(parts))
    except BaseException:
        _cc._TL.d, _cc._TL.seen = snap[0], snap[1]
        del _tr.FIRES[snap[2]:]
        raise
    finally:
        P._LEGACY_PPT[0] = old
    r.setdefault("warnings", []).append("native PowerPoint reader (ppt)")
    return r


_REDO = [None]


def _rs_finish_ppt(parts):
    if _REDO[0] is not None:
        n = sum(parts[k].count(b"<a:tbl>") for k in parts if k.startswith("ppt/slides/slide"))
        if n < _REDO[0][0] or any(k.startswith("ppt/charts/") for k in parts):
            _REDO[0][1] = True
            return None
    from . import pptx as P
    from .. import chromecap as _cc, trace as _tr
    snap = ({k: list(v) for k, v in _cc._d().items()}, {k: set(v) for k, v in _cc._TL.seen.items()}, len(_tr.FIRES))
    old = P._LEGACY_PPT[0]
    P._LEGACY_PPT[0] = True
    try:
        r = P.read(DictZip(parts))
    except BaseException:
        _cc._TL.d, _cc._TL.seen = snap[0], snap[1]
        del _tr.FIRES[snap[2]:]
        raise
    finally:
        P._LEGACY_PPT[0] = old
    r.setdefault("warnings", []).append("native PowerPoint reader (ppt)")
    return r


def _rs_install_pptbuild():
    global read
    from .. import _nat
    from .. import trace as _tr
    rs = _nat.rs
    if rs is None or "pptbuild" in _nat.RS_OFF or not hasattr(rs, "ppt_native_install"):
        return
    if bool(getattr(rs, "slide_rs", 0)) != bool(_hc_ppt("pptown")):
        return
    py_read = read
    try:
        rs_read = rs.ppt_native_install(read, (_rs_finish_ppt, _tr, _embedded_readable))
    except Exception:  # noqa: BLE001
        return
    if not (_hc_ppt("odfchartfmt") or _hc_ppt("ppttabflag")):
        read = rs_read
        return

    def read(path):
        try:
            with open(path, "rb") as fh:
                raw = fh.read()
        except OSError:
            return rs_read(path)
        if _CIRC_SP9.search(raw):
            return py_read(path)
        old, _REDO[0] = _REDO[0], [len(_TABFLAG.findall(raw)), False]
        try:
            r = rs_read(path)
            redo = _REDO[0][1]
        finally:
            _REDO[0] = old
        return py_read(path) if redo else r
    read.__doc__ = py_read.__doc__


_rs_install_pptbuild()
