"""Reader for PPTX files."""
import os
import re
import zipfile
from .. import zipsalv

from .. import figvlm, numfmt
from ..figvlm import mark_small
from ..omml import omml_to_latex
from ..xmlutil import adict, attr, child, children, desc, ln, parse_xml, rels, rid
from .hwpx import _clean
from ..structure import hconv as _structure_hconv  # noqa: E402
import re as _re_hoist
_rx1 = _re_hoist.compile('[ \\u00a0\\u3000\\t]*')
_rx2 = _re_hoist.compile('(?:[-\\u2013\\u2014\\u2022\\u00b7\\u25cb\\u25aa\\u25ab\\u25a0\\u25a1\\u25e6\\u25cf\\u25ce\\u25c7\\u25c6\\u25b6\\u25b7\\u2192\\u21d2\\u27a2\\u2713]|\\d{1,2}[.)]|[\\u2460-\\u2473]|\\(\\d{1,2}\\)|[\\uac00-\\ud7a3]\\.)[ \\t\\u00a0\\u3000]*')
_rx3 = _re_hoist.compile('(?:[-\\u2013\\u2014\\u2022\\u00b7\\u25aa]|\\d{1,2}[.)]|[\\u2460-\\u2473]|\\(\\d{1,2}\\)|[\\uac00-\\ud7a3]\\.)[ \\t\\u00a0\\u3000]*\\S')
_rx4 = _re_hoist.compile('(?:\\*(?!\\*)|\\u203b)[ \\t\\u00a0\\u3000]*\\S')
_rx5 = _re_hoist.compile('[ \\u00a0\\u3000]*')
_rx6 = _re_hoist.compile('[\uf000-\uf0ff]')
_rx7 = _re_hoist.compile('\\s*(?:\\*{1,3}|[\\u2020\\u2021\\u00a7])\\s*')
_rx8 = _re_hoist.compile('\\*[ \\t\\u00a0]+[^\\s*]')
_rx9 = _re_hoist.compile('\\n\\s*\\*\\s')
_rx10 = _re_hoist.compile('[-–—•·○▪▫■□◦*]')
_rx11 = _re_hoist.compile('[-–—•·○▪▫■□◦*①-⑳⑴-⒇㉠-㉿❶-❿⇒▶▷◆◇●◎※→]|\\d+[.)]\\s|[(（]?\\d+[)）]')
_rx12 = _re_hoist.compile('\\t+')
_rx13 = _re_hoist.compile('[^\\w\\s(\\[$]')
_rx14 = _re_hoist.compile('[ \\t\\u00a0\\u3000]*\\n[ \\t\\u00a0\\u3000]*')
_rx15 = _re_hoist.compile('\\s*\\d{1,2}[.)][^\\s\\d.)°%]')
_rx16 = _re_hoist.compile('^(\\s*\\d{1,2}[.)])')
_rx17 = _re_hoist.compile('[\\W_]+')
_rx18 = _re_hoist.compile('(?i)^(title|제목)( placeholder)?\\s*\\d*$')
_rx19 = _re_hoist.compile('\\n[ \\t]*\\n')
_rx20 = _re_hoist.compile('\\s+')
_rx21 = _re_hoist.compile('[.。?？!,，;；:]\\s*$')
_rx22 = _re_hoist.compile('[^\\W\\d_]')
_rx23 = _re_hoist.compile('[\\d\\s.,%:/()-]+')
_rx24 = _re_hoist.compile('\\s*(?:figure|fig\\.|table|chart)\\s*\\d+\\b', 2)
_rx25 = _re_hoist.compile('\\s*\\$[^$]+\\$\\s*')
_rx26 = _re_hoist.compile('[.。?？!,，;；]\\s*$')
_rx27 = _re_hoist.compile('[^\\W\\d_]{2}')
_rx28 = _re_hoist.compile('\\s*[\\d(\\[]')
_rx29 = _re_hoist.compile('[.。?？!,，;；:：]\\s*$')
_rx30 = _re_hoist.compile('@|://|www\\.')
_rx31 = _re_hoist.compile('[.。!,，;；]\\s*$')
_rx32 = _re_hoist.compile('[.?!]\\s+\\S')
_rx33 = _re_hoist.compile('\\$[^$]+\\$')
_rx34 = _re_hoist.compile('[?？]\\s*$')
_rx35 = _re_hoist.compile('\\W*[^\\W\\d_]{2,}\\W*')
_rx36 = _re_hoist.compile('0?[1-9]|1[0-2]')
_rx37 = _re_hoist.compile('(\\d+|[a-zA-Z]|[ivxIVX]+)[.)]\\s')
_rx38 = _re_hoist.compile('[\\d\\W_]+')
_rx39 = _re_hoist.compile('[.。!?？,，;；:：]\\s*$')
_rx40 = _re_hoist.compile('[\\d\\s.,%:/()~-]+')
_rx41 = _re_hoist.compile('[.。?？!:;]\\s*$')
_rx42 = _re_hoist.compile('@|https?:|www\\.')

def _r199(name):
    hconv = _structure_hconv
    return hconv(None, name)


def _tabws(raw):
    m = _rx1.match(raw).group(0)
    return " " * (m.count("\t") * 4 + len(m) - m.count("\t"))


_LEGACY_PPT = [False]

EMU = 12700.0
AUTO = {"arabicPeriod": ("DIGIT", "%s."), "arabicParenR": ("DIGIT", "%s)"), "arabicParenBoth": ("DIGIT", "(%s)"),
        "arabicPlain": ("DIGIT", "%s"), "romanUcPeriod": ("ROMAN_CAPITAL", "%s."), "romanLcPeriod": ("ROMAN_SMALL", "%s."),
        "alphaUcPeriod": ("LATIN_CAPITAL", "%s."), "alphaLcPeriod": ("LATIN_SMALL", "%s."),
        "alphaLcParenR": ("LATIN_SMALL", "%s)"), "alphaUcParenR": ("LATIN_CAPITAL", "%s)"),
        "circleNumDbPlain": ("CIRCLED_DIGIT", "%s"), "ea1JpnKorPeriod": ("HANGUL_SYLLABLE", "%s."),
        "hangulKoreanPeriod": ("HANGUL_SYLLABLE", "%s.")}
TITLE_PH = {"title", "ctrTitle"}


_NEST_MARK = _rx2
_NEST_LI = _rx3
_NEST_NOTE = _rx4


class _CharW(dict):
    def __missing__(self, ch):
        import unicodedata
        if ch in " \u00a0" or ch in ".,)(":
            w = 0.3
        elif ch == "\u3000":
            w = 1.0
        elif ch == "-":
            w = 0.33
        elif ch in "\u2022\u00b7*":
            w = 0.42
        elif ch.isdigit():
            w = 0.55
        else:
            w = 1.0 if unicodedata.east_asian_width(ch) in "WFA" else 0.5
        self[ch] = w
        return w


_CHARW = _CharW()


def _gw(s, sz):
    return sum(map(_CHARW.__getitem__, s)) * sz


def _pgeo(ppr, lvl, ph_type, lstmar, texts, sz):
    if lstmar:
        return None
    ml = attr(ppr, "marL") if ppr is not None else None
    ind = attr(ppr, "indent") if ppr is not None else None
    if ph_type is not None and (ml is None or ind is None):
        return None
    if ml is None and lvl:
        return None
    try:
        m = int(ml or 0) / EMU
        i = int(ind or 0) / EMU
    except ValueError:
        return None
    ws = _rx5.match(texts).group(0)
    return (m + i + _gw(ws, sz), m, _gw(ws, sz))


_R6OFF = {}


def _r6(name):
    v = os.environ.get("ATPARSER_PPTX_OFF", "")
    s = _R6OFF.get(v)
    if s is None:
        s = _R6OFF[v] = v.split(",")
    return name not in s


_PUA_SYM = {0xF0A8: "☐", 0xF06F: "☐", 0xF071: "❑", 0xF0FE: "☑", 0xF0FD: "☒", 0xF078: "☒", 0xF0FC: "✓",
            0xF0FB: "✗", 0xF0A7: "▪", 0xF0B7: "•", 0xF06E: "●", 0xF076: "❖", 0xF0D8: "➢", 0xF0E0: "→",
            0xF0DE: "→", 0xF0A1: "○", 0xF06C: "●"}


_PUA_RANGE = _rx6


def _pua(t):
    if not t or not _PUA_RANGE.search(t):
        return t
    hconv = _structure_hconv
    if not hconv(None, "puasym"):
        return t
    return "".join(_PUA_SYM.get(ord(c), c) if "\uf000" <= c <= "\uf0ff" else c for c in t)


def _xfrm(sp):
    x = desc(sp, "xfrm")
    if x is None:
        return None
    off, ext = child(x, "off"), child(x, "ext")
    if off is None or ext is None:
        return None
    try:
        return [int(attr(off, "x", 0)), int(attr(off, "y", 0)), int(attr(ext, "cx", 0)), int(attr(ext, "cy", 0))]
    except ValueError:
        return None


def ph_tbl_ok(sp):
    return desc(child(sp, "nvGraphicFramePr"), "ph") is not None


_VALUE = re.compile(r"[+\-\u2212\u00b1\u25b2\u25bc\u2191\u2193~\u2248<>\u2264\u2265]*\s*(?:\uc57d\s*)?[$\u20ac\u00a3\u00a5\u20a9]?\s*\d[\d,.]*(?:\s*/\s*\d[\d,.]*)?"
                    r"(?:\s*[^\d\sA-Za-z.)]{1,4}(?:\s[\uac00-\ud7a3\u4e00-\u9fff]){0,2}|(?!\s[A-Z][a-z]{2})\s?[A-Za-z%\u00b0/]{1,5}[23\u00b2\u00b3]?(?:/[A-Za-z]{1,5}[23\u00b2\u00b3]?)?|\s[a-z]{1,12}(?:\s[a-z]{1,8}){0,2})?\s*[+\u25b2\u25bc\u2191\u2193]?")
_STEPLBL = re.compile(r"(?:step|phase|stage|week|day|\ub2e8\uacc4|\uc81c)\s*\d{1,2}(?:\ub2e8\uacc4|\ucc28|\uae30)?|\d{1,2}\s*(?:\ub2e8\uacc4|\ucc28|\uc8fc\ucc28|\uc6d4)|(?:19|20)\d\d(?:\s*[.\-/\ub144]\s*\d{0,2}\s*(?:\uc6d4|[.])?)?|Q[1-4](?:\s*\d{4})?|\d{1,2}", re.I)


_QUOTED = re.compile(r"[\"\u201c\u2018\u300c\u300e\u00ab][^\"\u201d\u300d\u300f\u00bb]+[\"\u201d\u2019\u300d\u300f\u00bb]\s*[.,]?", re.S)


def _minl(t):
    return 2 if _structure_hconv(None, "boxtitles") and len(t) == 2 and all("\u3040" <= c <= "\u9fff" or "\uac00" <= c <= "\ud7a3" for c in t) else 3


_ARROW = re.compile(r"arrow|chevron|callout|homeplate|pentagon", re.I)
_LEADIN = re.compile(r"(?:\b(?:about|of|to|for|with|by|in|on|at|from|and|or|the|a|an|is|are|be|include|includes|including|that|which|following|as|"
                     r"\u00fcber|von|zu|f\u00fcr|mit|bei|und|oder|ist|sind|die|der|das|dass|sur|de|des|pour|avec|et|est|sont|sobre|para|con|por|y|que|com|e)|[,:;])\s*$", re.I)


def is_value(t):
    t = " ".join((t or "").split())
    m = _VALUE.fullmatch(t)
    return bool(m) and not re.match(r"(?:19|20)\d\d(?:\s|\ub144|[.\-/]\d)|\d{1,2}[.)]\s", t)


class PptxReader:
    _tblgeo = {}

    def __init__(self, path):
        self.z = path if hasattr(path, "namelist") else zipsalv.open_zip(path)
        self.names = set(self.z.namelist())
        self.pres = "ppt/presentation.xml"
        root = parse_xml(self.z.read(self.pres))
        self.prels = rels(self.z, self.pres)
        sz = desc(root, "sldSz")
        self.W = int(attr(sz, "cx", 9144000)) / EMU if sz is not None else 720.0
        self.H = int(attr(sz, "cy", 6858000)) / EMU if sz is not None else 540.0
        self.slides = []
        lst = desc(root, "sldIdLst")
        self.notes = []
        self.comments = []
        self.warnings = []
        hidden = 0
        for s in children(lst, "sldId"):
            tgt = self.prels.get(rid(s))
            if not tgt or tgt[0] not in self.names:
                continue
            m = re.search(rb"<(?:\w+:)?sld\b[^>]*?\sshow=\"(0|false)\"", self.z.read(tgt[0])[:4096])
            if m:
                hidden += 1
                continue
            self.slides.append(tgt[0])
        if hidden:
            self.warnings.append("%d hidden slide(s) skipped" % hidden)

    def _mark_unseen(self, part, items):
        raw = self.z.read(part)
        if b' rot="' not in raw and b"solidFill" not in raw:
            return
        root, gone = parse_xml(raw), set()
        W, H = self.W * EMU, self.H * EMU
        back = None
        for sp in root.iter("{*}sp") if root is not None else ():
            tb = child(sp, "txBody")
            if tb is None:
                continue
            xf = child(child(sp, "spPr"), "xfrm")
            turned = xf is not None and 5 < int(attr(xf, "rot", "0") or 0) / 60000.0 % 180 < 175
            for p in tb.iter("{*}p"):
                t = "".join(x.text or "" for x in p.iter("{*}t")).strip()
                if not t:
                    continue
                if not turned:
                    cols = {self._rgb(child(child(r, "rPr"), "solidFill")) for r in p.iter("{*}r") if "".join(x.text or "" for x in r.iter("{*}t")).strip()}
                    if len(cols) != 1 or None in cols or xf is None:
                        continue
                    if back is None:
                        back = self._back(root)
                    if back[0] is None or cols != {back[0]} or any(child(child(sp, "spPr"), f) is not None for f in ("solidFill", "gradFill", "blipFill", "pattFill")):
                        continue
                    x = _xfrm(sp)
                    if x is None or any(o is not sp and min(x[0] + x[2], b[0] + b[2]) > max(x[0], b[0]) and min(x[1] + x[3], b[1] + b[3]) > max(x[1], b[1]) for o, b in back[1]):
                        continue
                gone.add(" ".join(t.split()))
        if gone:
            for _, kind, bl in items:
                for b in bl:
                    if kind == "text" and " ".join((b.get("text") or "").split()) in gone:
                        b["_unseen"] = True

    def _rgb(self, fill):
        for c in children(fill):
            if any(True for _ in children(c)):
                return None
            if ln(c) == "srgbClr":
                return (attr(c, "val") or "").upper()
            if ln(c) == "schemeClr":
                mas = getattr(self, "_master_part", None)
                m = desc(self._part_root(mas), "clrMap") if mas else None
                n = attr(c, "val")
                n = (attr(m, n) or n) if m is not None else n
                th = next((t for t, ty, e in rels(self.z, mas).values() if ty == "theme" and t in self.names), None) if mas else None
                cs = desc(self._part_root(th), "clrScheme") if th else None
                v = next((x for x in children(cs) if ln(x) == n), None)
                v = next(iter(children(v)), None)
                return ((attr(v, "lastClr") or attr(v, "val") or "").upper() or None) if v is not None else None
        return None

    def _back(self, root):
        col, got, over = None, False, []
        for r in (root, self._part_root(getattr(self, "_layout_part", None)), self._part_root(getattr(self, "_master_part", None))):
            if r is None:
                continue
            bg = desc(r, "bg")
            if bg is not None and not got:
                got, col = True, self._rgb(child(child(bg, "bgPr"), "solidFill")) if child(bg, "bgPr") is not None else None
            for o in r.iter("{*}pic", "{*}sp"):
                sppr = child(o, "spPr")
                if ln(o) == "pic" or any(child(sppr, f) is not None for f in ("solidFill", "gradFill", "blipFill", "pattFill")) or desc(child(o, "style"), "fillRef") is not None:
                    b = _xfrm(o)
                    if b:
                        over.append((o, b))
        return (col if got else "FFFFFF"), over

    def _part_root(self, part):
        c = self.__dict__.setdefault("_proots", {})
        if part not in c:
            c[part] = parse_xml(self.z.read(part)) if part and part in self.names else None
        return c[part]

    @staticmethod
    def _lst(lst):
        out = {}
        for el in children(lst):
            n = ln(el)
            if not (n.startswith("lvl") and n.endswith("pPr") and n[3:4].isdigit()):
                continue
            d = {}
            dr = child(el, "defRPr")
            if dr is not None:
                if attr(dr, "sz"):
                    try:
                        d["sz"] = int(attr(dr, "sz")) / 100.0
                    except ValueError:
                        pass
                if attr(dr, "b") is not None:
                    d["b"] = attr(dr, "b") in ("1", "true")
                if attr(dr, "cap") is not None:
                    d["cap"] = attr(dr, "cap")
            if attr(el, "marL") is not None:
                try:
                    d["marL"] = int(attr(el, "marL"))
                except ValueError:
                    pass
            if child(el, "buNone") is not None:
                d["bu"] = "none"
            elif child(el, "buAutoNum") is not None:
                d["bu"] = ("auto", attr(child(el, "buAutoNum"), "type", "arabicPeriod"),
                           int(attr(child(el, "buAutoNum"), "startAt", "1") or 1))
            elif child(el, "buChar") is not None:
                d["bu"] = ("char", attr(child(el, "buChar"), "char", "\u2022"))
            out[int(n[3]) - 1] = d
        return out

    def _tb_styles(self, tb):
        own = self._lst(child(tb, "lstStyle"))
        _hco = _structure_hconv
        if not _hco(None, "otherbu"):
            return own or None
        mas = getattr(self, "_master_part", None)
        oc = self.__dict__.setdefault("_otherbase", {})
        if mas not in oc:
            root = self._part_root(mas)
            ost = desc(root, "otherStyle") if root is not None else None
            oc[mas] = self._lst(ost) if ost is not None else None
        base = oc[mas]
        if base is None:
            return own or None
        out = dict(own)
        for lv, d in base.items():
            if isinstance(d.get("bu"), tuple) or d.get("bu") == "none":
                dd = dict(out.get(lv, {}))
                if "bu" not in dd:
                    dd["bu"] = d["bu"]
                out[lv] = dd
            if "marL" in d:
                out.setdefault(lv, {}).setdefault("marL", d["marL"])
        return out or None

    def _ph_styles(self, ph, tb):
        typ, idx = attr(ph, "type", "body"), attr(ph, "idx")
        is_t = typ in TITLE_PH
        chain = [self._lst(child(tb, "lstStyle"))]
        lay, mas = getattr(self, "_layout_part", None), getattr(self, "_master_part", None)
        for part, use_idx in ((lay, True), (mas, False)):
            root = self._part_root(part)
            for s in (root.iter("{*}sp") if root is not None else []):
                p2 = desc(child(s, "nvSpPr"), "ph")
                if p2 is None:
                    continue
                t2, i2 = attr(p2, "type", "body"), attr(p2, "idx")
                if use_idx and idx is not None and i2 == idx:
                    ok = True
                elif use_idx and idx is not None and i2 is not None and typ == "body":
                    ok = False
                else:
                    ok = (t2 in TITLE_PH) == is_t and (is_t or t2 in ("body", "obj", "subTitle") or t2 == typ)
                if ok:
                    chain.append(self._lst(child(child(s, "txBody"), "lstStyle")))
                    break
        mroot = self._part_root(mas)
        tag = "titleStyle" if is_t else ("bodyStyle" if typ in ("body", "obj", "subTitle") else "otherStyle")
        chain.append(self._lst(desc(mroot, tag)) if mroot is not None else {})
        out = {}
        for d in chain:
            for lv, dd in d.items():
                for k, v in dd.items():
                    out.setdefault(lv, {}).setdefault(k, v)
        return out

    def paragraphs(self, txBody, srels, ph_type, base_size=None, styles=None, cell=False):
        out = []
        star_idx = []
        counters = {}
        _hcz = _structure_hconv
        _nest_n = _hcz(None, "pptnestnote" if _LEGACY_PPT[0] else "pptxnestnote")
        _nest_i = not cell and _hcz(None, "pptnestind" if _LEGACY_PPT[0] else "pptxnestind")
        _nest_on = _nest_n or _nest_i
        _lstmar = False
        if _nest_on:
            _ls = child(txBody, "lstStyle")
            _lstmar = any(attr(x, "marL") is not None for x in (_ls.iter() if _ls is not None else []))
        anchor = None
        for p in children(txBody, "p"):
            ppr = child(p, "pPr")
            lvl = int(attr(ppr, "lvl", "0") or 0) if ppr is not None else 0
            sty = (styles or {}).get(lvl, {})
            texts, sizes, links = [], {}, []
            uline = False
            for r in p:
                n = ln(r)
                if n in ("r", "fld"):
                    t = _pua("".join(x.text or "" for x in r if ln(x) == "t"))
                    rpr = child(r, "rPr")
                    ra = adict(rpr) if rpr is not None else None
                    if rpr is not None and t.strip() and _rx7.fullmatch(t) and \
                            int(ra.get("baseline", "0") or 0) > 0:
                        _hcm = _structure_hconv
                        if _hcm(None, "starfn"):
                            t = "\ufff9" + t.strip() + "\ufffb"
                    cap = ra.get("cap") if rpr is not None and ra.get("cap") is not None else sty.get("cap")
                    if cap in ("all", "small") and t != t.upper():
                        hconv = _structure_hconv
                        if hconv(None, "caps"):
                            t = t.upper()
                    sz = int(ra.get("sz", "0") or 0) / 100.0 if rpr is not None else 0
                    b = ra.get("b") in ("1", "true") if rpr is not None and ra.get("b") is not None else sty.get("b", False)
                    key = (sz or sty.get("sz") or base_size or 18.0, b)
                    sizes[key] = sizes.get(key, 0) + len(t.strip())
                    if t.strip() and rpr is not None and ra.get("u") not in (None, "none"):
                        uline = True
                    texts.append(t)
                    h = desc(rpr, "hlinkClick") if rpr is not None else None
                    if h is not None and rid(h) in srels and srels[rid(h)][2] and t.strip():
                        links.append((t.strip(), srels[rid(h)][0]))
                elif n == "br":
                    texts.append("\n")
                elif n == "tab" and not _LEGACY_PPT[0] and _r199("pptxleadtab"):
                    texts.append("\t")
                elif n == "AlternateContent":
                    m = desc(r, "oMath")
                    if m is not None:
                        texts.append(" $%s$ " % omml_to_latex(m))
                elif n == "m":
                    m = desc(r, "oMath")
                    if m is not None:
                        texts.append(" $%s$ " % omml_to_latex(m))
            text = _clean("".join(texts))
            if not text.strip():
                continue
            (sz, bold) = max(sizes, key=sizes.get) if sizes else (sty.get("sz") or base_size or 18.0, sty.get("b", False))
            bu = None
            own_bu = ppr is not None and any(child(ppr, x) is not None for x in ("buChar", "buAutoNum"))
            if ppr is not None:
                if child(ppr, "buNone") is not None:
                    bu = "none"
                elif child(ppr, "buAutoNum") is not None:
                    bu = ("auto", attr(child(ppr, "buAutoNum"), "type", "arabicPeriod"),
                          int(attr(child(ppr, "buAutoNum"), "startAt", "1") or 1))
                elif child(ppr, "buChar") is not None:
                    bu = ("char", attr(child(ppr, "buChar"), "char", "•"))
            if bu is None and styles:
                bu = sty.get("bu")
            if bu is None and ph_type == "body" and not styles:
                bu = ("char", "•")
            if not isinstance(bu, tuple):
                _hcn = _structure_hconv
                if _hcn(None, "starnote") and not ((not _LEGACY_PPT[0] and _hcn(None, "pptxstarsp")) or (_LEGACY_PPT[0] and _hcn(None, "pptstarsp"))) and _rx8.match(text) and not _rx9.search(text):
                    star_idx.append(len(out))
            blk = {"t": "p", "text": text, "style": {"size": sz, "bold": bold}, "role": "paragraph",
                   "links": links or None, "pinfo": {"left": lvl * 100, "align": attr(ppr, "algn", "") if ppr is not None else ""}}
            if bu == "none" and out and out[-1].get("list") and (not _LEGACY_PPT[0] or _r199("pptlead")):
                _hcl = _structure_hconv
                _ws = _rx5.match("".join(texts)).group(0)
                if (_LEGACY_PPT[0] and _r199("pptleadtab")) or (not _LEGACY_PPT[0] and _r199("pptxleadtab")):
                    _ws = _tabws("".join(texts))
                if _hcl(None, "pptlead" if _LEGACY_PPT[0] else "pptxlead") and len(_ws) >= 2 and _rx10.match(text):
                    blk["pinfo"]["left"] = lvl * 100 + len(_ws) * 10
            elif not isinstance(bu, tuple) and (not _LEGACY_PPT[0] or _r199("pptlead2")):
                _hcl2 = _structure_hconv
                _ws2 = _rx5.match("".join(texts)).group(0)
                if (_LEGACY_PPT[0] and _r199("pptleadtab")) or (not _LEGACY_PPT[0] and _r199("pptxleadtab")):
                    _ws2 = _tabws("".join(texts))
                if _hcl2(None, "pptlead2" if _LEGACY_PPT[0] else "pptxlead2") and _rx11.match(text):
                    blk["_ws2"] = (lvl * 100, len(_ws2))
            if uline:
                blk["style"]["uline"] = True
            if bold and any(not k[1] and n > 0 for k, n in sizes.items()):
                blk["bmix"] = True
            raw = "".join(texts)
            if "\t" in raw.strip("\t \n") and not isinstance(bu, tuple):
                blk["cols"] = [_clean(x) for x in _rx12.split(raw.strip())]
            if isinstance(bu, tuple):
                if bu[0] == "auto":
                    fmt, pat = AUTO.get(bu[1], ("DIGIT", "%s."))
                    k = (lvl, bu[1])
                    counters[k] = counters.get(k, bu[2] - 1) + 1
                    for kk in list(counters):
                        if kk[0] > lvl:
                            del counters[kk]
                    lab = pat % numfmt.fmt(counters[k], fmt)
                    blk["text"] = lab + " " + text
                    blk["list"] = {"level": lvl, "ordered": True, "marker": lab, "explicit": True}
                else:
                    ch = bu[1] if bu[1] and ord(bu[1][0]) < 0xF000 else "•"
                    blk["list"] = {"level": lvl, "ordered": False, "marker": ch, "explicit": True}
            if blk.get("list") and own_bu:
                blk["list"]["own"] = True
            if _nest_on:
                _raw = "".join(texts)
                _geo = _pgeo(ppr, lvl, ph_type, _lstmar, _raw, sz)
                _t0 = text.lstrip(" \u00a0\u3000")
                _mk = None if isinstance(bu, tuple) or _NEST_NOTE.match(_t0) else _NEST_MARK.match(_t0)
                if isinstance(bu, tuple):
                    _ml = attr(ppr, "marL") if ppr is not None else None
                    _ind = attr(ppr, "indent") if ppr is not None else None
                    anchor = None
                    if _geo is not None and _ml is not None and int(_ind or 0) <= 0 and len(_t0) > 0:
                        anchor = {"blk": blk, "first": _geo[1], "ts": _geo[1], "typed": False, "mpos": _geo[0] - _geo[2]}
                elif _mk is not None and len(_t0) > len(_mk.group(0)) and _nest_i and anchor is not None and anchor["typed"] and anchor.get("li", True) \
                        and len(anchor.get("stk", ())) > 1 and _geo is not None and out and out[-1].get("t") == "p" \
                        and any(abs(_e[0] - _geo[0]) <= 0.3 * sz for _e in anchor["stk"][1:]):
                    _stk = anchor["stk"]
                    _si = next(j for j in range(1, len(_stk)) if abs(_stk[j][0] - _geo[0]) <= 0.3 * sz)
                    del _stk[_si + 1:]
                    blk["_nestref"] = (anchor, _stk[_si][1])
                    blk.pop("_ws2", None)
                elif _mk is not None and len(_t0) > len(_mk.group(0)):
                    anchor = {"blk": blk, "first": _geo[0], "ts": _geo[0] + _gw(_mk.group(0), sz), "typed": True, "mpos": _geo[0], "li": bool(_NEST_LI.match(_t0))} if _geo is not None else None
                elif anchor is not None and _geo is not None and out and out[-1].get("t") == "p":
                    _tol = 0.3 * sz
                    _fs, _ts = _geo[0], anchor["ts"]
                    _isn = bool(_NEST_NOTE.match(_t0))
                    _en = _nest_n if _isn else _nest_i
                    _sym = bool(_rx13.match(_t0)) and not _isn
                    if _isn:
                        _nest = _fs >= _ts - _tol
                        _join = False
                    else:
                        _nest = _fs - anchor["mpos"] > _tol and anchor.get("li", True)
                        _join = False
                    if not _en:
                        anchor = None
                    elif _nest:
                        if not _isn and "\n" in text:
                            text = _rx14.sub(" ", text).strip()
                            blk["text"] = text
                        _stk = anchor.setdefault("stk", [(anchor["mpos"], 0)])
                        _si = next((j for j in range(1, len(_stk)) if abs(_stk[j][0] - _fs) <= _tol), None)
                        if _si is not None:
                            del _stk[_si + 1:]
                            _dp = _stk[_si][1]
                        else:
                            while len(_stk) > 1 and _stk[-1][0] > _fs:
                                _stk.pop()
                            _dp = _stk[-1][1] + 1
                            _stk.append((_fs, _dp))
                        if anchor["typed"]:
                            blk["text"] = "- " + text.lstrip(" \u00a0\u3000")
                            blk["_nestref"] = (anchor, _dp)
                        else:
                            blk["list"] = {"level": anchor["blk"]["list"]["level"] + (1 if _isn else _dp), "ordered": False, "marker": "\u2022", "explicit": True}
                            blk["_nestc"] = True
                            if _isn:
                                blk["text"] = "\u2022 " + text.lstrip(" \u00a0\u3000")
                        blk.pop("_ws2", None)
                    elif _join:
                        out[-1]["text"] = out[-1]["text"].rstrip() + " " + text.strip()
                        continue
                    elif _isn:
                        blk["flatnote"] = True
                        anchor = None
                    else:
                        anchor = None
                else:
                    anchor = None
            if ppr is not None and bu == "none" and out and out[-1].get("list") and out[-1].get("_bumar") is not None and not blk.get("_nestc"):
                _hcb = _structure_hconv
                _ml = int(attr(ppr, "marL", "0") or 0)
                if _hcb(None, "bucont") and _ml > 0 and int(attr(ppr, "indent", "0") or 0) == 0 and _ml == out[-1]["_bumar"] \
                        and lvl == out[-1]["list"]["level"]:
                    out[-1]["text"] = out[-1]["text"].rstrip() + " " + text
                    continue
            if blk.get("list") and _hcz(None, "slideedge"):
                _em = attr(ppr, "marL") if ppr is not None else None
                try:
                    blk["_eff"] = int(_em) if _em is not None else int(sty["marL"]) if "marL" in sty else lvl * 457200
                except ValueError:
                    pass
            if blk.get("list") and ppr is not None:
                blk["_bumar"] = int(attr(ppr, "marL", "0") or 0)
                blk["_marx"] = attr(ppr, "marL") is not None and not blk.get("_nestc")
            out.append(blk)
        for i in star_idx:
            if i < len(out) and not out[i].get("list") and not (i > 0 and out[i - 1].get("list")) \
                    and not (i + 1 < len(out) and out[i + 1].get("list")) and out[i]["text"].startswith("*"):
                out[i]["text"] = "*" + out[i]["text"][1:].lstrip(" \t\u00a0")
        _w2 = [b for b in out if "_ws2" in b]
        _on = sum(1 for b in _w2 if b["_ws2"][1] >= 2) >= 2 and not any(b["_ws2"][1] == 1 for b in _w2)
        for b in _w2:
            if _on and b["_ws2"][1] >= 2:
                b["pinfo"]["left"] = b["_ws2"][0] + b["_ws2"][1] * 10
            del b["_ws2"]
        for b in out:
            if "_nestref" in b:
                a, cells = b.pop("_nestref")
                b["_nestpar"] = (a["blk"], cells)
                b["pinfo"]["left"] = a["blk"]["pinfo"]["left"] + cells
        if _r6("numsp"):
            _nm = [b for b in out if not b.get("list") and _rx15.match(b["text"])]
            if len(_nm) >= 2:
                for b in _nm:
                    b["text"] = _rx16.sub(r"\1 ", b["text"], count=1)
        _hcr = _structure_hconv
        if _hcr(None, "pptxrank"):
            i = 0
            while i < len(out):
                if not out[i].get("list"):
                    i += 1
                    continue
                j = i
                while j < len(out) and out[j].get("list"):
                    j += 1
                run = out[i:j]
                if _hcr(None, "slideedge") and all("_eff" in bk for bk in run):
                    from .cssbox import rank_levels
                    for bk, r_ in zip(run, rank_levels([(bk["_eff"] / 12700.0, 0) for bk in run], tol=1.0)):
                        bk["list"]["level"] = r_
                    i = j
                    continue
                lv = sorted({bk["list"]["level"] for bk in run})
                mk = [bk.get("_bumar") if bk.get("_marx") else None for bk in run]
                use_m = all(m is not None for m in mk)
                rank, prev = {}, None
                for L in lv:
                    ms = [m for bk, m in zip(run, mk) if bk["list"]["level"] == L] if use_m else []
                    mean = sum(ms) / len(ms) if ms else None
                    if prev is not None and mean is not None and prev[1] is not None and mean <= prev[1] + 20000:
                        rank[L] = rank[prev[0]]
                    else:
                        rank[L] = (rank[prev[0]] + 1) if prev is not None else 0
                    prev = (L, mean)
                base = 0 if all(bk["list"].get("own") for bk in run) else lv[0]
                for bk in run:
                    bk["list"]["level"] = rank[bk["list"]["level"]] + base
                i = j
        _hcs = _structure_hconv
        if _hcs(None, "pptx_spacecols"):
            i = 0
            while i < len(out):
                tk = lambda b: b["text"].split() if not b.get("list") and not b.get("cols") and chr(10) not in b["text"] else []
                n = len(tk(out[i]))
                j = i
                while n >= 3 and j < len(out) and len(tk(out[j])) == n and all(len(x) <= 3 for x in tk(out[j])):
                    j += 1
                if j - i >= 3:
                    rws = [[{"r": r, "c": c, "rs": 1, "cs": 1, "header": False,
                             "kids": [{"t": "p", "text": x, "role": "paragraph", "style": dict(b.get("style") or {})}]}
                            for c, x in enumerate(b["text"].split())] for r, b in enumerate(out[i:j])]
                    out[i:j] = [{"t": "table", "rows": rws, "ncols": n, "kind": "native"}]
                    i += 1
                    continue
                i = max(j, i + 1)
        return out

    def _title_tail(self, tb, bl):
        ps = [p for p in children(tb, "p")]
        if len(bl) != 1 or len(ps) != 1:
            return None
        rs = []
        _hct = _structure_hconv
        t2 = _hct(None, "titletail2")
        for r in (children(ps[0]) if t2 else children(ps[0], "r")):
            if t2 and ln(r) == "br":
                if rs:
                    rs[-1] = (rs[-1][0], rs[-1][1] + " ", rs[-1][2])
                continue
            if t2 and ln(r) not in ("r", "fld"):
                continue
            t = _pua("".join(x.text or "" for x in r.iter("{*}t")))
            if t2 and rs and (not t.strip() or _rx17.fullmatch(t.strip())):
                rs[-1] = (rs[-1][0], rs[-1][1] + t, rs[-1][2])
                continue
            if not t.strip():
                continue
            rp = child(r, "rPr")
            sz = attr(rp, "sz") if rp is not None else None
            rs.append((int(sz) if sz and sz.isdigit() else None, t, attr(rp, "b") if rp is not None else None))
        if len(rs) < 2 or not rs[0][0]:
            return None
        k = 1
        while k < len(rs) and rs[k][0] == rs[0][0]:
            k += 1
        if k >= len(rs) or any(not z or z > 0.9 * rs[0][0] or b in ("1", "true") for z, _, b in rs[k:]) or \
                not all(b in ("1", "true") for _, _, b in rs[:k]):
            return None
        head, rest = "".join(t for _, t, _ in rs[:k]).strip(), "".join(t for _, t, _ in rs[k:]).strip()
        return (head, rest) if head and len(rest) >= 3 else None

    @staticmethod
    def _idget(d, obj):
        v = d.get(id(obj))
        return v[1] if v is not None and v[0] is obj else None

    def _shp(self, bl):
        return self._idget(self.__dict__.get("_shpinfo") or {}, bl)

    def _named_title(self, sp, tree):
        cn = desc(sp, "cNvPr")
        nm = (attr(cn, "name") or "").strip() if cn is not None else ""
        if not _rx18.match(nm):
            return None
        c = self.__dict__.setdefault("_ntc", {})
        key = id(tree)
        if key not in c or c[key][2] is not tree:
            if any(attr(p, "type") in TITLE_PH for p in tree.iter("{*}ph")):
                c[key] = ({}, None, tree, [])
            else:
                cand = []
                for e in children(tree, "sp"):
                    cn2 = desc(e, "cNvPr")
                    n2 = (attr(cn2, "name") or "").strip() if cn2 is not None else ""
                    tb2 = child(e, "txBody")
                    if desc(e, "ph") is not None or tb2 is None or not _rx18.match(n2):
                        continue
                    tx = " ".join("".join(x.text or "" for x in p.iter("{*}t")) for p in children(tb2, "p")).strip()
                    bb2 = self._box(e, (0, 0), (1.0, 1.0))
                    if tx and len(tx) <= 150 and bb2:
                        cand.append((bb2[1], len(cand), e))
                cand.sort(key=lambda x: (x[0], x[1]))
                top = cand[0][2] if cand and cand[0][0] <= 0.45 * self.H * EMU else None
                c[key] = ({id(e): ("title" if e is top else "sub") for _, _, e in cand} if top is not None else {}, top, tree,
                          [e for _, _, e in cand])
        r = c[key][0].get(id(sp))
        return r if r is not None and any(e is sp for e in c[key][3]) else None

    def _note_container(self, sp, tb, off, scale):
        hconv = _structure_hconv
        if not hconv(None, "cardhead"):
            return
        if tb is not None and any("".join(x.text or "" for x in p.iter("{*}t")).strip() for p in children(tb, "p")):
            return
        sppr = child(sp, "spPr")
        g = child(sppr, "prstGeom") if sppr is not None else None
        if g is None or attr(g, "prst", "") not in ("rect", "roundRect", "round2SameRect", "round1Rect", "snip1Rect"):
            return
        fill = any(child(sppr, k) is not None for k in ("solidFill", "gradFill"))
        lnn = child(sppr, "ln")
        line = lnn is not None and child(lnn, "solidFill") is not None
        if not (fill or line):
            return
        bb = self._box(sp, off, scale)
        if bb:
            self.__dict__.setdefault("_conts", []).append(bb)

    def shapes(self, tree, srels, off=(0, 0), scale=(1.0, 1.0)):
        items = []
        hconv = _structure_hconv
        pend = None
        for sp in children(tree):
            n = ln(sp)
            if hconv(None, "hidshape") and n in ("sp", "cxnSp", "graphicFrame", "pic", "grpSp"):
                _cn = desc(sp, "cNvPr")
                if _cn is not None and attr(_cn, "hidden", "0") in ("1", "true"):
                    continue
            if n in ("sp", "cxnSp"):
                ph = desc(child(sp, "nvSpPr"), "ph")
                ph_type = attr(ph, "type", "body") if ph is not None else None
                if ph_type in ("dt", "sldNum"):
                    continue
                _nt = self._named_title(sp, tree) if ph is None and n == "sp" and hconv(None, "namedtitle") and (_LEGACY_PPT[0] or hconv(None, "namedtitlepptx")) and not off[0] and not off[1] else None
                if _nt == "title":
                    ph_type = "title"
                if ph_type in ("ftr", "hdr"):
                    ft = child(sp, "txBody")
                    key = " ".join("".join(x.text or "" for x in t.iter("{*}t")).strip() for t in children(ft, "p")).strip() \
                        if ft is not None and desc(ft, "fld") is None else ""
                    if getattr(self, "_pre", False):
                        self._ftr_cnt[key] = self._ftr_cnt.get(key, 0) + 1
                        continue
                    if not key or len(key) < 40 or self._ftr_cnt.get(key, 0) != 1:
                        if key:
                            from .. import chromecap as _cc
                            _cc.add("header" if ph_type == "hdr" else "footer", key)
                        continue
                    ph_type = None
                tb = child(sp, "txBody")
                if n == "sp" and ph is None and desc(sp, "ph") is None:
                    self._note_container(sp, tb, off, scale)
                if tb is None:
                    self._note_empty(sp, off, scale)
                    continue
                bl = self.paragraphs(tb, srels, ph_type, styles=self._ph_styles(ph, tb) if ph is not None else self._tb_styles(tb))
                if not bl:
                    self._note_empty(sp, off, scale)
                    continue
                if _nt == "sub":
                    for b in bl:
                        if b.get("t") == "p" and not b.get("list"):
                            b["outline"] = 2
                if ph_type in TITLE_PH:
                    parts = [x for x in _rx19.split("\n".join(b["text"] for b in bl)) if x.strip()]
                    lvl0 = 1
                    _hcv = _structure_hconv
                    tail = self._title_tail(tb, bl) if _hcv(None, "titletail") else None
                    if tail:
                        st0 = bl[0]["style"]
                        bl = [{"t": "p", "text": " ".join(tail[0].split()), "style": st0, "role": "paragraph",
                               "outline": lvl0, "slide_title": True, "pinfo": {"left": 0, "align": ""}},
                              {"t": "p", "text": " ".join(tail[1].split()), "style": st0, "role": "paragraph",
                               "pinfo": {"left": 0, "align": ""}}]
                        items.append((self._box(sp, off, scale), "title", bl))
                        continue
                    if _hcv(None, "tjoin2") and len(parts) > 1:
                        parts = [" ".join(parts)]
                    bl = [{"t": "p", "text": " ".join(x.split()), "style": bl[0]["style"], "role": "paragraph",
                           "outline": lvl0 + min(i, 1), "slide_title": i == 0, "pinfo": {"left": 0, "align": ""}}
                          for i, x in enumerate(parts[:2] if len(parts) > 2 else parts)]
                elif ph is not None and attr(ph, "type") in (None, "obj", "body"):
                    _hcl = _structure_hconv
                    if _hcl(None, "phlabel"):
                        tl = sum(len(b.get("text", "")) for b in bl if b["t"] == "p")
                        if pend is not None and not pend.get("_tblpend") and tl > len(pend["text"]) and (len([b for b in bl if b["t"] == "p"]) >= 2 or tl >= 30):
                            pend["_phlab"] = True
                        pend = None
                        if attr(ph, "type") == "body" and attr(ph, "idx") is not None and len(bl) == 1 and bl[0]["t"] == "p" and \
                                not bl[0].get("list"):
                            pend = bl[0]
                            pend["_phgx"] = self._ph_geom(sp) if not _xfrm(sp) else _xfrm(sp)
                        elif _hcl(None, "cltbl") and attr(ph, "type") in (None, "obj") and attr(ph, "idx") is not None and len(bl) == 1 and \
                                bl[0]["t"] == "p" and not bl[0].get("list"):
                            pend = bl[0]
                            pend["_tblpend"] = True
                            pend["_phgx"] = self._ph_geom(sp) if not _xfrm(sp) else _xfrm(sp)
                if ph_type == "subTitle":
                    for b in bl:
                        b["_subph"] = True
                        if not (b.get("list") or {}).get("own"):
                            b.pop("list", None)
                items.append((self._box(sp, off, scale), "title" if ph_type in TITLE_PH else "text", bl))
                try:
                    _spp = child(sp, "spPr")
                    _g = child(_spp, "prstGeom") if _spp is not None else None
                    _ll = child(_spp, "ln") if _spp is not None else None
                    self.__dict__.setdefault("_shpinfo", {})[id(bl)] = (bl, {
                        "fill": _spp is not None and any(child(_spp, k) is not None for k in ("solidFill", "gradFill")),
                        "line": _ll is not None and child(_ll, "solidFill") is not None,
                        "prst": attr(_g, "prst", "") if _g is not None else ""})
                except Exception:
                    pass
            elif n == "pic":
                cnv = desc(sp, "cNvPr")
                alt = ((attr(cnv, "descr") or "") + (" " + attr(cnv, "title") if attr(cnv, "title") else "")).strip()
                blip = desc(sp, "blip")
                src = srels.get(rid(blip, "embed"), ("", "", False))[0] if blip is not None else None
                items.append((self._box(sp, off, scale), "figure",
                              [{"t": "figure", "kind": "image", "alt": alt, "src": src or None}]))
            elif n == "graphicFrame":
                gd = desc(sp, "graphicData")
                uri = attr(gd, "uri", "") if gd is not None else ""
                bb = self._box(sp, off, scale)
                if desc(gd, "tbl") is not None:
                    t = self.table(desc(gd, "tbl"), srels)
                    if hconv(None, "tblover2") and bb:
                        _tg = desc(gd, "tbl")
                        _gc = [int(attr(g, "w", 0) or 0) for g in children(child(_tg, "tblGrid"), "gridCol")]
                        _rh = [int(attr(tr, "h", 0) or 0) for tr in children(_tg, "tr")]
                        _tt = t.get("tbl") if t and t.get("t") in ("empty", "unwrap") else t
                        if _tt is not None and sum(_gc) > 0 and sum(_rh) > 0:
                            self._tblgeo[id(_tt)] = (_tt, (bb, _gc, _rh))
                    if t and t.get("t") == "empty":
                        items.append((bb, "_tblay_empty", [t["tbl"]]))
                        t = None
                    if t and t.get("t") == "unwrap":
                        prevt = next((it for it in reversed(items) if it[1] in ("table", "text", "figure")), None)
                        if prevt and prevt[1] == "table" and prevt[2][0].get("ncols") == t["tbl"]["ncols"] and t["tbl"]["ncols"] > 1:
                            t = t["tbl"]
                        else:
                            from ..trace import fire
                            fire("s-tblay", "unwrap")
                            items.append((bb, "text", t["kids"]))
                            t = None
                    if t:
                        if pend is not None and (pend.get("_tblpend") or hconv(None, "cltbl")):
                            if ph_tbl_ok(sp):
                                pend["_phlab"] = True
                            pend = None
                        items.append((bb, "table", [t]))
                elif uri.endswith("/chart"):
                    c = desc(gd, "chart")
                    tgt = srels.get(rid(c), ("", "", False))[0]
                    b = {"t": "figure", "kind": "chart", "alt": attr(desc(sp, "cNvPr"), "descr", "") or "", "src": tgt or None}
                    if tgt in self.names:
                        from .ooxml_chart import chart_xml_to_table
                        try:
                            tab, title = chart_xml_to_table(self.z.read(tgt), display=True)
                        except Exception:  # noqa: BLE001
                            tab, title = None, ""
                        if tab:
                            b["data"] = tab
                            b["alt"] = b["alt"] or ("" if hconv(None, "charttl") else title)
                    lbl = []
                    if hconv(None, "charttl") and tgt in self.names:
                        from .ooxml_chart import chart_label_lines
                        try:
                            lbl = [{"t": "p", "text": x, "role": "paragraph", "in_diagram": True, "chart_lbl": True}
                                   for x in chart_label_lines(self.z.read(tgt))]
                        except Exception:  # noqa: BLE001
                            lbl = []
                    items.append((bb, "figure", lbl + [b]))
                elif uri.endswith("/diagram"):
                    sa = self.smartart(gd, srels)
                    for b in sa:
                        b["in_diagram"] = True
                    items.append((bb, "text", sa))
                else:
                    emb = self._embedded(gd, srels)
                    if emb:
                        items.extend((bb, kind, bl) for kind, bl in emb)
                    else:
                        items.append((bb, "figure", [{"t": "figure", "kind": "ole", "alt": attr(desc(sp, "cNvPr"), "descr", "") or "", "src": None}]))
            elif n == "grpSp":
                gx = desc(child(sp, "grpSpPr"), "xfrm")
                o2, s2 = off, scale
                if gx is not None:
                    o, e, co, ce = child(gx, "off"), child(gx, "ext"), child(gx, "chOff"), child(gx, "chExt")
                    if None not in (o, e, co, ce):
                        sx = int(attr(e, "cx", 1)) / max(1, int(attr(ce, "cx", 1)))
                        sy = int(attr(e, "cy", 1)) / max(1, int(attr(ce, "cy", 1)))
                        o2 = (off[0] + scale[0] * (int(attr(o, "x", 0)) - sx * int(attr(co, "x", 0))),
                              off[1] + scale[1] * (int(attr(o, "y", 0)) - sy * int(attr(co, "y", 0))))
                        s2 = (scale[0] * sx, scale[1] * sy)
                items.extend(self.shapes(sp, srels, o2, s2))
            elif n == "AlternateContent":
                ch = child(sp, "Choice")
                use = ch if ch is not None and len(ch) else child(sp, "Fallback")
                if use is not None:
                    items.extend(self.shapes(use, srels, off, scale))
        if any(it[1] == "_tblay_empty" for it in items):
            def _inside(b, tb):
                if not b or not tb:
                    return False
                cx, cy = b[0] + b[2] / 2, b[1] + b[3] / 2
                return tb[0] <= cx <= tb[0] + tb[2] and tb[1] <= cy <= tb[1] + tb[3]
            from ..trace import fire
            out = []
            for it in items:
                if it[1] == "_tblay_empty":
                    if any(o[1] == "text" and _inside(o[0], it[0]) for o in items):
                        out.append((it[0], "table", it[2]))
                    else:
                        fire("s-tblay", "empty")
                    continue
                out.append(it)
            items = out
        if hconv(None, "ragchart") and any(it[1] == "figure" and it[2][0].get("data") for it in items):
            def _txt(c):
                o = []
                for k in c.get("kids", []):
                    if k.get("t") == "p":
                        o.append(k.get("text", ""))
                t = _rx20.sub("", "".join(o))
                try:
                    return "#%g" % round(float(t.replace("%", "").replace(",", "")), 2)
                except ValueError:
                    return t
            def _cells(t):
                return {x for r in t["rows"] for x in (_txt(c) for c in r) if x}
            vis = set()
            for it in items:
                if it[1] == "table" and it[2][0].get("rows"):
                    vis |= _cells(it[2][0])
            if vis:
                for it in items:
                    if it[1] == "figure" and it[2][0].get("data"):
                        cc = _cells(it[2][0]["data"])
                        if len(cc) >= 3 and len(cc & vis) >= 0.6 * len(cc):
                            it[2][0]["_dupvis"] = True
                items = [it for it in items if not (it[1] == "figure" and it[2][0].get("_dupvis"))]
        return items

    EMB_EXT = (("PowerPoint.Slide", "ppt", "pptx"), ("PowerPoint.Show", "ppt", "pptx"), ("Excel.Sheet", "xls", "xlsx"),
               ("Excel.Chart", "xls", "xlsx"), ("Word.Document", "doc", "docx"))

    def _embedded(self, gd, srels):
        import os
        import shutil
        import tempfile
        ole = desc(gd, "oleObj")
        if ole is None or getattr(self, "_depth", 0) >= 1:
            return None
        prog = attr(ole, "progId", "") or ""
        spec = next((x for x in self.EMB_EXT if prog.startswith(x[0])), None)
        tgt = srels.get(rid(ole), ("", "", False))[0]
        if not spec or tgt not in self.names:
            return None
        data = self.z.read(tgt)
        ext = spec[2] if data[:2] == b"PK" else spec[1]
        if data[:8] == b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1":
            try:
                import io
                import olefile
                o = olefile.OleFileIO(io.BytesIO(data))
                if o.exists("Package"):
                    data, ext = o.openstream("Package").read(), spec[2]
            except Exception:  # noqa: BLE001
                pass
        hconv = _structure_hconv
        if hconv(None, "olevalid") and ext in ("xls", "doc", "ppt"):
            ok = False
            try:
                import io
                import olefile
                if data[:8] == b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1":
                    o = olefile.OleFileIO(io.BytesIO(data))
                    ok = any(o.exists(n) for n in {"xls": ("Workbook", "Book"), "doc": ("WordDocument",), "ppt": ("PowerPoint Document",)}[ext])
            except Exception:  # noqa: BLE001
                ok = False
            if not ok:
                return None
        d = tempfile.mkdtemp(prefix="atparser_emb_")
        from . import xlsx as _xl
        _old = dict(_xl.EMB)
        if spec[1] == "xls":
            _g = hconv(None, "olegrid") and prog.startswith("Excel.Sheet")
            _xl.EMB.update(grid=_g, disp=hconv(None, "olechart"), nosheetname=_g)
        try:
            path = os.path.join(d, "emb." + ext)
            with open(path, "wb") as f:
                f.write(data)
            from ..convert import read_any
            r = read_any(path, ext, 1)
            blocks = (r or {}).get("blocks") or []
            if spec[1] == "ppt":
                blocks = [b for b in blocks if b.get("page", 1) == 1]
        except Exception:  # noqa: BLE001
            return None
        finally:
            _xl.EMB.update(_old)
            shutil.rmtree(d, ignore_errors=True)
        if hconv(None, "olechart") and prog.startswith("Excel.Chart") and any(b["t"] == "figure" and b.get("data") for b in blocks):
            blocks = [b for b in blocks if not b.get("sheet_name") and not (b["t"] == "table" and b.get("kind") == "sheet") and not b.get("sheet_title")]
        if hconv(None, "olechart"):
            blocks = [dict(b, kind="image", src=None) if b["t"] == "figure" and b.get("data") else b for b in blocks]
        out = []
        for b in blocks:
            if b["t"] == "table":
                out.append(("table", [b]))
            elif b["t"] == "p" and b.get("text", "").strip() and b.get("role", "paragraph") not in ("header", "footer"):
                nb = {k: v for k, v in b.items() if k not in ("outline", "slide_title", "page")}
                out.append(("text", [nb]))
            elif b["t"] == "figure":
                out.append(("figure", [b]))
        from ..trace import fire
        if out:
            fire("r-oleembed", prog, blocks=len(out))
        return out or None

    def _ph_geom(self, sp):
        ph = desc(child(sp, "nvSpPr"), "ph") if ln(sp) == "sp" else None
        if ph is None:
            return None
        typ, idx = attr(ph, "type", "body"), attr(ph, "idx")
        is_t = typ in TITLE_PH
        lay, mas = getattr(self, "_layout_part", None), getattr(self, "_master_part", None)
        for part, use_idx in ((lay, True), (mas, False)):
            root = self._part_root(part)
            for s in (root.iter("{*}sp") if root is not None else []):
                p2 = desc(child(s, "nvSpPr"), "ph")
                if p2 is None:
                    continue
                t2, i2 = attr(p2, "type", "body"), attr(p2, "idx")
                if typ in ("ftr", "dt", "sldNum", "hdr") or t2 in ("ftr", "dt", "sldNum", "hdr"):
                    ok = t2 == typ
                elif use_idx and idx is not None and i2 == idx:
                    ok = True
                elif use_idx and idx is not None and i2 is not None and typ == "body":
                    ok = False
                else:
                    ok = (t2 in TITLE_PH) == is_t and (is_t or t2 in ("body", "obj", "subTitle") or t2 == typ)
                if ok:
                    x = _xfrm(s)
                    if x:
                        return x
                    break
        return None

    def _box(self, sp, off, scale):
        x = _xfrm(sp)
        if not x:
            _hcg = _structure_hconv
            if _hcg(None, "phgeom"):
                x = self._ph_geom(sp)
        if not x:
            return None
        return [off[0] + scale[0] * x[0], off[1] + scale[1] * x[1], scale[0] * x[2], scale[1] * x[3]]

    def smartart(self, gd, srels):
        dm = rid(desc(gd, "relIds"), "dm")
        tgt = srels.get(dm, ("", "", False))[0] if dm else ""
        out = []
        if tgt not in self.names:
            return out
        root = parse_xml(self.z.read(tgt))
        if root is None:
            return out
        ext = next((x for x in root.iter() if ln(x) == "dataModelExt"), None)
        drw = srels.get(attr(ext, "relId"), ("", "", False))[0] if ext is not None else ""
        if drw in self.names:
            droot = parse_xml(self.z.read(drw))
            blocks = []
            _hc = _structure_hconv
            if droot is not None and _hc(None, "smartgrid"):
                tab = self._smart_grid(droot, srels)
                if tab is not None:
                    return [tab]
            for sp in (droot.iter() if droot is not None else []):
                if ln(sp) == "sp":
                    tb = child(sp, "txBody")
                    if tb is not None:
                        bl_ = self.paragraphs(tb, srels, None, styles=self._lst(child(tb, "lstStyle")) or None)
                        if _hc(None, "dgmlead"):
                            self._dgm_lead(bl_)
                        blocks += bl_
            if any(b.get("text", "").strip() for b in blocks):
                return blocks
        text, typ, bold_ = {}, {}, {}
        for pt in root.iter():
            if ln(pt) == "pt":
                mid = attr(pt, "modelId")
                typ[mid] = attr(pt, "type", "node")
                tb = child(pt, "t")
                bold_[mid] = bool(tb is not None and any(ln(x) == "rPr" and attr(x, "b") in ("1", "true") for x in tb.iter())) and \
                    not any(ln(x) == "rPr" and attr(x, "b") in ("0", "false") for x in tb.iter() if x.getparent() is not None and ln(x.getparent()) == "r") if hasattr(tb, "iter") else False
                text[mid] = " ".join(" ".join(x.text or "" for x in p_.iter("{*}t")).strip()
                                     for p_ in (children(tb, "p") if tb is not None else [])).strip()
        kids = {}
        for c in root.iter():
            if ln(c) == "cxn" and attr(c, "type", "parOf") == "parOf":
                kids.setdefault(attr(c, "srcId"), []).append((int(attr(c, "srcOrd", "0") or 0), attr(c, "destId")))
        docs = [m for m, t in typ.items() if t == "doc"]
        if not docs:
            for mid, t in typ.items():
                if t == "node" and text.get(mid):
                    out.append({"t": "p", "text": text[mid], "role": "paragraph", "style": {}})
            return out
        seen = set()
        presof = {}
        for c in root.iter():
            if ln(c) == "cxn" and attr(c, "type") == "presOf":
                presof.setdefault(attr(c, "srcId"), set()).add(attr(c, "destId"))
        _hc3 = _structure_hconv
        dgmbul = _hc3(None, "dgmbul")
        if dgmbul:
            lo_ = rid(desc(gd, "relIds"), "lo")
            lot_ = srels.get(lo_, ("", "", False))[0] if lo_ else ""
            if lot_ in self.names:
                lr_ = parse_xml(self.z.read(lot_))
                if lr_ is not None and any(ln(x) == "param" and attr(x, "type") == "stBulletLvl" for x in lr_.iter()):
                    dgmbul = False

        def walk(mid, depth):
            for _, d in sorted(kids.get(mid, [])):
                bul_ok = not (dgmbul and presof.get(d) and not any(sum(1 for v in presof.values() if q in v) >= 2 for q in presof[d]))
                if d in seen or typ.get(d) not in ("node", None):
                    continue
                seen.add(d)
                if text.get(d):
                    b = {"t": "p", "text": text[d], "role": "paragraph", "style": {}}
                    if depth >= 2 and bul_ok:
                        b["list"] = {"level": min(depth - 2, 5), "ordered": False, "marker": "\u2022", "explicit": True}
                    _hc2 = _structure_hconv
                    if depth == 1 and _hc2(None, "dgmlead") and bold_.get(d) and kids.get(d) and len(text[d]) <= 45 and \
                            all(bold_.get(k) is not True for _, k in kids[d]) and len(text[d].split()) <= 7 and \
                            not _rx21.search(text[d]):
                        b["outline"] = 2
                        b["lead_label"] = True
                    out.append(b)
                walk(d, depth + 1)
        walk(docs[0], 1)
        return out

    def _dgm_lead(self, bl):
        ps = [b for b in bl if b["t"] != "p" or b.get("text", "").strip()]
        if len(ps) < 2:
            return
        b, nx = ps[0], ps[1]
        if b["t"] != "p" or nx["t"] != "p" or b.get("list") or not nx.get("list") or not (b.get("style") or {}).get("bold"):
            return
        if (nx.get("style") or {}).get("bold") or b.get("bmix"):
            return
        t = " ".join(b["text"].split())
        if not (_minl(t) <= len(t) <= 45) or len(t.split()) > 7 or "\n" in b["text"].strip() or not _rx22.search(t):
            return
        if t[0].islower() or _rx21.search(t) or _rx23.fullmatch(t):
            return
        b["outline"] = 2
        b["lead_label"] = True
        from ..trace import fire
        fire("s-dgmlead", t)

    def _smart_grid(self, droot, srels):
        cells = []
        for sp in droot.iter():
            if ln(sp) != "sp":
                continue
            xf = next((x for x in sp.iter() if ln(x) == "xfrm"), None)
            off = child(xf, "off") if xf is not None else None
            ext = child(xf, "ext") if xf is not None else None
            if off is None or ext is None:
                continue
            x, y, w, h = (int(attr(off, "x", "0") or 0), int(attr(off, "y", "0") or 0),
                          int(attr(ext, "cx", "0") or 0), int(attr(ext, "cy", "0") or 0))
            if w <= 0 or h <= 0:
                continue
            tb = child(sp, "txBody")
            kids = self.paragraphs(tb, srels, None) if tb is not None else []
            kids = [k for k in kids if k.get("text", "").strip()]
            if kids:
                if len(kids) > 3 or any(k.get("list") for k in kids) or sum(len(k["text"]) for k in kids) > 90:
                    return None
                for k in kids:
                    k.pop("list", None)
            elif any(ln(x) == "blip" for x in sp.iter()):
                kids = [{"t": "figure", "kind": "image", "alt": "", "src": None}]
            else:
                continue
            cells.append((x + w / 2, y + h / 2, h, x, kids))
        if len(cells) < 6:
            return None
        cells.sort(key=lambda c: (c[1], c[3]))
        rows = []
        for c in cells:
            if rows and abs(c[1] - rows[-1][0][1]) <= 0.25 * min(c[2], rows[-1][0][2]):
                rows[-1].append(c)
            else:
                rows.append([c])
        n = len(rows[0])
        if n < 2 or len(rows) < 3 or any(len(r) != n for r in rows):
            return None
        for r in rows:
            r.sort(key=lambda c: c[3])
        tol = 0.05 * max(c[3] + c[0] for c in cells)
        if any(abs(r[k][3] - rows[0][k][3]) > tol for r in rows for k in range(n)):
            return None
        if not any(c[4][0].get("t") == "p" for c in cells):
            return None
        trows = [[{"r": i, "c": k, "rs": 1, "cs": 1, "header": False, "kids": [dict(b) for b in c[4]]}
                  for k, c in enumerate(r)] for i, r in enumerate(rows)]
        return {"t": "table", "rows": trows, "ncols": n, "kind": "native"}

    def table(self, tbl, srels):
        rows = []
        for r, tr in enumerate(children(tbl, "tr")):
            row, col = [], 0
            for tc in children(tr, "tc"):
                if attr(tc, "hMerge") in ("1", "true") or attr(tc, "vMerge") in ("1", "true"):
                    col += 1
                    continue
                tb = child(tc, "txBody")
                kids = self.paragraphs(tb, srels, None, cell=True) if tb is not None else []
                for k in kids:
                    _l = k.pop("list", None)
                    if _l and _l.get("own"):
                        k["_cellist"] = _l
                row.append({"r": r, "c": col, "rs": int(attr(tc, "rowSpan", "1") or 1), "cs": int(attr(tc, "gridSpan", "1") or 1),
                            "header": False, "kids": kids})
                col += 1
            rows.append(row)
        rows = [rw for rw in rows if rw] or rows
        ncols = len(list(children(child(tbl, "tblGrid"), "gridCol"))) or max((c["c"] + c["cs"] for rw in rows for c in rw), default=0)
        _hc = _structure_hconv
        if _hc(None, "tblay"):
            from ..trace import fire
            kids = [k for rw in rows for c in rw for k in c["kids"]]
            full = [k for k in kids if k.get("t") != "p" or (k.get("text") or "").strip()]
            if _r6("tblrow1") and len(rows) == 1 and ncols >= 2 and sum(len(rw) for rw in rows) >= 2 and not any(k.get("_cellist") for k in full):
                return {"t": "table", "rows": rows, "ncols": ncols, "kind": "native", "slide_grid": True}
            if not full:
                return {"t": "empty", "tbl": {"t": "table", "rows": rows, "ncols": ncols, "kind": "native", "slide_grid": True}}
            if len(rows) == 1 or ncols == 1:
                if _hc(None, "tblbul"):
                    for k in full:
                        if k.get("_cellist"):
                            k["list"] = k["_cellist"]
                return {"t": "unwrap", "kids": full, "tbl": {"t": "table", "rows": rows, "ncols": ncols, "kind": "native", "slide_grid": True}}
        return {"t": "table", "rows": rows, "ncols": ncols, "kind": "native", "slide_grid": True}

    def _subtitle_title(self, items, nsl):
        hconv = _structure_hconv
        if not hconv(None, "subtitleph") or nsl > 1:
            return
        subs = [k for k, (_, kind, bl) in enumerate(items) if any(b.get("_subph") for b in bl)]
        if len(subs) != 1:
            return
        bl = [b for b in items[subs[0]][2] if b["t"] == "p" and (b.get("text") or "").strip()]
        if len(bl) != 1 or len(bl[0]["text"]) > 100 or bl[0].get("list") or "\n" in bl[0]["text"].strip():
            return
        from ..trace import fire
        b = bl[0]
        b["text"] = " ".join(b["text"].split())
        b["outline"] = 1
        b["slide_title"] = True
        b["implicit_title"] = True
        items.insert(0, items.pop(subs[0]))
        fire("s-subtitleph", b["text"])

    def _implicit_title(self, items, extra=(), foot=()):
        allp = [(b, k) for k, (_, kind, bl) in enumerate(items) if kind == "text" for b in bl
                if b["t"] == "p" and b.get("style") and not b.get("in_diagram")]
        paras = [(b, k) for b, k in allp if not b.get("list")]
        _hg = _structure_hconv
        if _hg(None, "glyphtop"):
            paras = [(b, k) for b, k in paras if not (len(b["text"].strip()) <= 4 and len(_rx22.findall(b["text"])) < 2)]
        if _hg(None, "valuehead"):
            paras = [(b, k) for b, k in paras if not is_value(b["text"])]
        if _hg(None, "capnotitle"):
            paras = [(b, k) for b, k in paras if not _rx24.match(b["text"])]
        if _hg(None, "mathnotitle"):
            paras = [(b, k) for b, k in paras if not _rx25.fullmatch(b["text"])]
        if not paras or _hg(None, "lonesize") and len(allp) == 1 and allp[0][0].get("_subph") and allp[0][0]["style"].get("size", 0) < 0.074 * self.H and \
                not any(kind != "text" and (bb is None or bb[2] * bb[3] < 0.8 * self.W * self.H * EMU * EMU) for bb, kind, _ in items):
            return
        top = max(b["style"].get("size", 0) for b, _ in paras)
        if foot:
            _same = [(b, k) for b, k in allp if b["style"].get("size", 0) == top]
            if len({k for _, k in _same}) == 1 and len(_same) <= 3 and sum(len(b["text"]) for b, _ in _same) <= 100 and \
                    (len(_same) < len(allp) or top >= 0.036 * self.H or not _structure_hconv(None, "lonesize")):
                extra = list(extra) + list(foot)
        others = sorted([b["style"].get("size", 0) for b, _ in allp if b["style"].get("size", 0) < top] +
                        [b["style"].get("size", 0) for _, kind, bl in extra if kind == "text" for b in bl
                         if b["t"] == "p" and b.get("style") and b["style"].get("size", 0) < top])
        med = others[len(others) // 2] if others else getattr(self, "_deck_ref", 0)
        _hl = _structure_hconv
        _cov = _hl(None, "covtitle") and getattr(self, "_cur_slide", 0) == 0 and len(self.slides) >= 3 and getattr(self, "_deck_ref", 0) and top >= 2.0 * self._deck_ref
        if not med or (top < 1.15 * med and not _cov):
            return
        _tb = 1.2 if _hl(None, "titlebold") else 1.3
        from ..trace import fire
        _QUO = "\"\u201c\u2018'"
        _mx = 170 if _hl(None, "longtitle") else 100
        _tl = [x for x in paras if x[0]["style"].get("size", 0) == top]
        if _hl(None, "longtitle") and any(len(x[0]["text"]) <= 100 for x in _tl):
            _mx = 100
        if _hl(None, "toptitle") and not _cov:
            _ok = [x for x in _tl if items[x[1]][0] and items[x[1]][0][1] <= 0.2 * self.H * EMU]
            if not _ok:
                _cand = [(b, k) for b, k in paras if items[k][0] and items[k][0][1] <= 0.12 * self.H * EMU and b["style"].get("size", 0) >= 0.8 * top and
                         b["style"].get("size", 0) >= 1.15 * med and len(b["text"]) <= 100 and "\n" not in b["text"].strip()]
                if _cand:
                    top = max(b["style"].get("size", 0) for b, _ in _cand)
                    fire("s-toptitle", _cand[0][0]["text"])
        for b, k in paras:
            if b["style"].get("size", 0) == top and len(b["text"]) <= _mx and "\n\n" not in b["text"] and not (len(b["text"]) > 100 and (b["text"].rstrip()[-1:] in ".:;" or b["text"].lstrip()[:1] in _QUO)):
                bb = items[k][0]
                top_band = bool(bb) and bb[1] <= 0.2 * self.H * EMU
                if _hl(None, "fillnot"):
                    _fi = self._shp(items[k][2]) or {}
                    if _fi.get("prst") not in ("", "rect", None) or (_fi.get("fill") and not top_band and getattr(self, "_cur_slide", 0) > 0):
                        fire("s-fillnot", b["text"])
                        continue
                if top < (1.15 if top_band else (_tb if (_tb < 1.3 and b["style"].get("bold") and b is items[k][2][0] and k == min(kk for _, kk in allp)) else 1.3)) * med and not _cov:
                    break
                if _hl(None, "colonlead") and not (_hl(None, "colontitle") and self._colon_slide_title(items, items[k][2], b)) and not (getattr(self, "_cur_slide", 0) == 1 and len(self.slides) >= 3) and b["text"].rstrip().endswith(":") and items[k][2].index(b) + 1 < len(items[k][2]) and                         items[k][2][items[k][2].index(b) + 1]["t"] == "p" and items[k][2][items[k][2].index(b) + 1].get("text", "").strip() and \
                        items[k][2][items[k][2].index(b) + 1].get("style") != b["style"]:
                    fire("s-colonlead", b["text"])
                    break
                grp = items[k][2]
                j = grp.index(b)
                while not _hl(None, "titlepar") and j + 1 < len(grp) and grp[j + 1]["t"] == "p" and not grp[j + 1].get("list") and \
                        grp[j + 1].get("style") == b["style"] and len(b["text"]) + len(grp[j + 1]["text"]) <= 120:
                    b["text"] = b["text"].rstrip() + " " + grp[j + 1]["text"].lstrip()
                    del grp[j + 1]
                b["text"] = " ".join(b["text"].split())
                b["outline"] = 1
                b["slide_title"] = True
                b["implicit_title"] = True
                fire("s-slidetitle", b["text"])
                if _hl(None, "twintitle") and bb:
                    for b2, k2 in paras:
                        bb2 = items[k2][0]
                        if k2 == k or b2 is b or not bb2 or b2.get("outline") or b2["style"].get("size", 0) != top or \
                                bool(b2["style"].get("bold")) != bool(b["style"].get("bold")) or len(b2["text"]) > 100 or len(" ".join(b2["text"].split())) > (45 if len(items[k2][2]) == 1 else 100) or \
                                "\n" in b2["text"].strip() or abs(bb2[1] - bb[1]) > 0.03 * self.H * EMU or \
                                b2 is not items[k2][2][0]:
                            continue
                        g2 = items[k2][2]
                        while len(g2) > 1 and g2[1]["t"] == "p" and not g2[1].get("list") and g2[1].get("style") == b2["style"] and \
                                len(b2["text"]) + len(g2[1]["text"]) <= 120:
                            b2["text"] = b2["text"].rstrip() + " " + g2[1]["text"].lstrip()
                            del g2[1]
                        b2["text"] = " ".join(b2["text"].split())
                        b2["outline"] = 1
                        b2["slide_title"] = True
                        b2["implicit_title"] = True
                        fire("s-twintitle", b2["text"])
                break

    def _lead_slide(self, items):
        hconv = _structure_hconv
        if not hconv(None, "leadslide") or any(b.get("slide_title") for _, _, bl in items for b in bl):
            return
        first = next(((bb, kind, bl) for bb, kind, bl in items if kind == "text" and any(
            b["t"] != "p" or (b.get("text") or "").strip() for b in bl)), None)
        if not first:
            return
        b = next((x for x in first[2] if x["t"] != "p" or (x.get("text") or "").strip()), None)
        if b is None or b["t"] != "p" or not b.get("lead_label"):
            return
        if sum(1 for _, _, bl in items for x in bl if x.get("lead_label") or x.get("outline")) != 1:
            return
        from ..trace import fire
        b["outline"] = 1
        b["slide_title"] = True
        b["implicit_title"] = True
        b.pop("lead_label", None)
        fire("s-leadslide", b["text"])

    def _colon_slide_title(self, items, bl, b):
        if any(b2.get("slide_title") or b2.get("outline") for _, _, x in items for b2 in x) or any(kind == "title" for _, kind, _ in items):
            return False
        first = next((x for bb, kind, x in items if kind == "text" and any(z["t"] != "p" or (z.get("text") or "").strip() for z in x)), None)
        if first is not bl:
            return False
        f = next((z for z in bl if z["t"] != "p" or (z.get("text") or "").strip()), None)
        return f is b and not b.get("list") and not b.get("in_cell") and not b.get("in_diagram")

    def _parallel_lead(self, items, bl, b):
        if not bl or bl[0] is not b:
            return False
        me = next((bb for bb, kind, x in items if x is bl), None)
        if not me:
            return False
        st = b.get("style") or {}
        for bb, kind, x in items:
            if x is bl or kind != "text" or not bb or not x:
                continue
            f = next((z for z in x if z["t"] == "p" and (z.get("text") or "").strip()), None)
            if f is None or f.get("list") or f.get("in_cell"):
                continue
            fs = f.get("style") or {}
            if abs(fs.get("size", 0) - st.get("size", 0)) > 0.1 or bool(fs.get("bold")) != bool(st.get("bold")):
                continue
            if abs(bb[2] - me[2]) <= 0.1 * max(me[2], 1) or abs(bb[1] - me[1]) <= 0.03 * self.H * EMU:
                return True
        return False

    @staticmethod
    def _frame_labels(bl):
        labs = [b for b, n in zip(bl, bl[1:]) if b["t"] == "p" and not b.get("list") and (b.get("text") or "").strip() and n["t"] == "p" and n.get("list")]
        for b in labs:
            t = " ".join(b["text"].split())
            n = bl[next(i for i, x in enumerate(bl) if x is b) + 1]
            if n["list"].get("ordered") or not t[0].isalpha() or t[0].islower() or not (_minl(t) <= len(t) <= 45) or len(t.split()) > 7 or "\n" in b["text"].strip() or \
                    _rx26.search(t) or _LEADIN.search(t) or b.get("outline"):
                return []
        return labs

    def _bullet_off(self, b):
        if "_body" in b:
            return b["_body"]
        part = getattr(self, "_cur_part", None)
        if part is None:
            return False
        t = " ".join(b["text"].split())
        root = parse_xml(self.z.read(part))
        for sp in root.iter("{*}sp") if root is not None else ():
            ph = desc(child(sp, "nvSpPr"), "ph")
            if ph is not None and attr(ph, "type", "body") not in ("body", "obj"):
                continue
            ps = [(p, " ".join("".join(x.text or "" for x in p.iter("{*}t")).split())) for p in children(child(sp, "txBody"), "p")]
            ps = [(p, x) for p, x in ps if x]
            if len(ps) >= 2 and ps[0][1] == t:
                a, n = child(ps[0][0], "pPr"), child(ps[1][0], "pPr")
                if ph is not None and child(a, "buNone") is not None:
                    return True
                bul = [c for c in children(a) if ln(c).startswith("bu") and ln(c) not in ("buNone", "buClr", "buSzPct", "buSzPts", "buFont", "buClrTx", "buSzTx", "buFontTx")]
                pr, x = child(sp, "spPr"), _xfrm(sp)
                plain = x is not None and x[2] >= 0.6 * self.W * EMU and not any(child(pr, k) is not None for k in ("solidFill", "gradFill", "ln"))
                return plain and not bul and (attr(a, "indent") or "").startswith("-") and attr(a, "indent") == attr(n, "indent") and attr(a, "marL") == attr(n, "marL")
        return False

    def _no_diagram_labels(self, items):
        if not _structure_hconv(None, "arrowlabel"):
            return
        from ..trace import fire
        for _, kind, bl in items:
            for i, b in enumerate(bl):
                if kind != "text" or not b.get("_arrow") or b.get("outline") != 2 or b.get("slide_title"):
                    continue
                und = []
                for x in bl[i + 1:]:
                    if x.get("outline") or x["t"] != "p":
                        break
                    und.append(x)
                if und and not und[0].get("_arrow"):
                    continue
                wide = [sum(2 if ord(c) > 0x2E7F else 1 for c in x["text"].strip()) for x in und]
                if sum(1 for x in und if x.get("list")) >= 2 or any(w >= 60 for w in wide) or len(und) >= 3 and sum(wide) >= 100:
                    continue
                b.pop("outline", None)
                b.pop("lead_label", None)
                fire("s-arrowlabel", b["text"])

    def _lead_labels(self, items):
        import os
        hconv = _structure_hconv
        V = "1"
        if not hconv(None, "leadlabel"):
            return
        from ..trace import fire
        for bb, kind, bl in items:
            if kind != "text" or len(bl) < 2:
                continue
            if bb and bb[2] < 0.2 * self.W * EMU:
                continue
            b, nx = bl[0], bl[1]
            if b["t"] != "p" or nx["t"] != "p" or b.get("list") or b.get("slide_title") or b.get("in_diagram") or b.get("in_cell"):
                continue
            bold_lead = hconv(None, "boldlead") and (b.get("style") or {}).get("bold") and not (nx.get("style") or {}).get("bold") and \
                len(nx.get("text", "").strip()) >= 25 and not nx.get("in_cell") and bool(bb) and bb[1] <= 0.5 * self.H * EMU
            if not (nx.get("list") or bold_lead or (V == "2" and nx.get("text", "").strip())):
                continue
            t = " ".join(b["text"].split())
            if not (_minl(t) <= len(t) <= 45) or len(t.split()) > 7 or "\n" in b["text"].strip() or not _rx22.search(t):
                continue
            if t[0].islower() or _rx26.search(t) or _rx23.fullmatch(t):
                continue
            if hconv(None, "colonlead") and t.endswith(":") and not self._parallel_lead(items, bl, b) and not (hconv(None, "colontitle") and self._colon_slide_title(items, bl, b)):
                fire("s-colonlead", t)
                continue
            if hconv(None, "leadplain"):
                bs, ns0 = b.get("style") or {}, nx.get("style") or {}
                if not bs.get("bold") and not bs.get("uline") and bs.get("size", 0) <= ns0.get("size", 0) and not bb is None:
                    labs = self._frame_labels(bl) if hconv(None, "leadbullet") else ()
                    if labs and self._bullet_off(b):
                        for x in labs:
                            x["outline"] = 2
                            x["lead_label"] = True
                            fire("s-leadbullet", x["text"])
                    else:
                        fire("s-leadplain", t)
                    continue
            b["outline"] = 2
            b["lead_label"] = True
            fire("s-leadlabel", t)
        if hconv(None, "boldpara"):
            self._bold_paras(items)

    def _box_titles(self, items):
        if not _structure_hconv(None, "boxtitles"):
            return
        if getattr(self, "_cur_slide", 0) == 1 and len(self.slides) >= 3:
            return
        W, H = self.W * EMU, self.H * EMU
        boxes = []
        for bb, kind, bl in items:
            ps = [b for b in bl if b["t"] == "p" and (b.get("text") or "").strip()]
            if kind == "text" and bb and len(ps) >= 2 and len(ps) == len([b for b in bl if b["t"] != "p" or (b.get("text") or "").strip()]) and \
                    bb[2] >= 0.08 * W and not any(b.get("slide_title") or b.get("in_diagram") or b.get("in_cell") for b in ps):
                boxes.append((bb, ps))
        left = list(boxes)
        from ..trace import fire

        def mates(x, y):
            (a, p), (b, q) = x, y
            if abs(a[1] - b[1]) > 0.02 * H and abs(a[0] - b[0]) > 0.02 * W:
                return False
            f, g = p[0].get("style") or {}, q[0].get("style") or {}
            return abs(a[2] - b[2]) <= 0.02 * W or \
                min(a[2], b[2]) >= 0.6 * max(a[2], b[2]) and f.get("size") == g.get("size") and bool(f.get("bold")) == bool(g.get("bold"))
        while len(left) >= 2:
            grp, left = [left[0]], left[1:]
            k = 0
            while k < len(grp):
                new = [x for x in left if mates(grp[k], x)]
                left = [x for x in left if not any(x is n for n in new)]
                grp += new
                k += 1
            if len(grp) < 2:
                continue
            ok, wide = True, []
            if all(len(ps) >= 3 and _STEPLBL.fullmatch(" ".join(ps[0]["text"].split())) for _, ps in grp):
                grp = [(bb_, ps[1:]) for bb_, ps in grp]
            for _, ps in grp:
                b, t = ps[0], " ".join(ps[0]["text"].split())
                st, rs = b.get("style") or {}, [x.get("style") or {} for x in ps[1:]]
                if b.get("list") or b.get("bmix") or "\n" in b["text"].strip() or not (2 <= len(t) <= 45) or len(t.split()) > 7 or not _rx22.search(t) or \
                        _rx26.search(t) or t[0].islower() or is_value(t):
                    ok = False
                    break
                if not all((st.get("bold") and not r.get("bold") and st.get("size", 0) >= r.get("size", 0)) or
                           (st.get("size", 0) >= 1.15 * r.get("size", 0) > 0 and bool(st.get("bold")) >= bool(r.get("bold"))) for r in rs):
                    ok = False
                    break
                wide.append(sum(2 if ord(c) > 0x2E7F else 1 for x in ps[1:] for c in x["text"]))
            if not ok or sorted(wide)[len(wide) // 2] < 20:
                continue
            for _, ps in grp:
                if not ps[0].get("outline"):
                    ps[0]["outline"] = 2
                    ps[0]["lead_label"] = True
                    fire("s-boxtitles", ps[0]["text"])

    def _no_value_heads(self, items):
        if not _structure_hconv(None, "valuehead"):
            return
        from ..trace import fire
        flat = [(b, n) for n, (_, kind, bl) in enumerate(items) for b in bl if not (b["t"] == "p" and not (b.get("text") or "").strip())]

        def under(n, m):
            a, b = items[n][0], items[m][0]
            if not a or not b:
                return False
            gap = b[1] - a[1] - a[3]
            return -0.5 * a[3] <= gap <= 0.04 * self.H * EMU and b[1] > a[1] and \
                min(a[0] + a[2], b[0] + b[2]) - max(a[0], b[0]) >= 0.5 * min(a[2], b[2])
        for i, (b, n) in enumerate(flat):
            if b["t"] != "p" or not b.get("lead_label") or b.get("slide_title"):
                continue
            nx, nn = flat[i + 1] if i + 1 < len(flat) else (None, None)
            pv, pn = flat[i - 1] if i else (None, None)
            if pv is not None and pv["t"] == "p" and not pv.get("slide_title") and is_value(pv["text"]) and not _STEPLBL.fullmatch(pv["text"].strip()):
                own = nx is not None and nn == n and nx.get("_it") == b.get("_it")
                if pn == n and not (own and (nx["t"] != "p" or nx.get("list") or len(nx["text"]) > 60)) or pn != n and not own and under(pn, n):
                    b.pop("outline", None)
                    b.pop("lead_label", None)
                    fire("s-valuehead", b["text"])
                    continue
            if is_value(b["text"]) or _QUOTED.fullmatch(b["text"].strip()) or _STEPLBL.fullmatch(b["text"].strip()) and nx is not None and nx["t"] == "p" and nx.get("outline"):
                b.pop("outline", None)
                b.pop("lead_label", None)
                fire("s-valuehead", b["text"])

    def _tbl_labels(self, items):
        hconv = _structure_hconv
        if not hconv(None, "tbllabel"):
            return
        if not (any(kind == "title" for _, kind, _ in items) or any(b.get("slide_title") for _, _, bl in items for b in bl)):
            return
        tbls = [bb for bb, kind, bl in items if kind == "table" and bb]
        if len(tbls) < 2:
            return
        from ..trace import fire
        H = self.H * EMU
        cand = []
        for bb, kind, bl in items:
            if kind != "text" or not bb or len(bl) != 1:
                continue
            b = bl[0]
            if b["t"] != "p" or b.get("list") or b.get("outline") or b.get("slide_title") or b.get("in_cell") or b.get("in_diagram"):
                continue
            t = " ".join(b["text"].split())
            if not (4 <= len(t) <= 60) or len(t.split()) > 8 or "\n" in b["text"].strip() or not _rx27.search(t):
                continue
            if _rx28.match(t) or _rx29.search(t) or _rx30.search(t) or t[0].islower():
                continue
            below = [tb for tb in tbls if 0 <= tb[1] - (bb[1] + bb[3]) <= 0.12 * H + 0 and min(bb[0] + bb[2], tb[0] + tb[2]) - max(bb[0], tb[0]) > 0.3 * min(bb[2], tb[2])]
            if not below:
                continue
            tb = min(below, key=lambda x: x[1])
            if bb[3] > 0.1 * H:
                continue
            cand.append((b, t, tb))
        if len({id(c[2]) for c in cand}) < 2 or len(cand) < 2:
            return
        for b, t, _ in cand:
            b["outline"] = 2
            b["lead_label"] = True
            fire("s-tbllabel", t)

    def _ph_labels(self, items):
        hconv = _structure_hconv
        if not hconv(None, "phlabel"):
            return
        if getattr(self, "_cur_slide", 0) == 1 and len(self.slides) >= 3:
            return
        if not any(b.get("slide_title") for _, _, bl in items for b in bl):
            return
        from ..trace import fire
        for bb, kind, bl in items:
            for b in bl:
                if not b.get("_phlab") or b["t"] != "p" or b.get("list") or b.get("outline") or b.get("slide_title") or b.get("in_cell"):
                    continue
                g = b.get("_phgx")
                if g and g[1] > 0.7 * self.H * EMU:
                    continue
                t = " ".join(b["text"].split())
                if not (_minl(t) <= len(t) <= 45) or len(t.split()) > 7 or "\n" in b["text"].strip() or not _rx22.search(t) or \
                        _rx30.search(t):
                    continue
                if (t[0].islower() and len(t.split()) > 3) or _rx21.search(t) or _rx23.fullmatch(t):
                    continue
                b["outline"] = 2
                b["lead_label"] = True
                fire("s-phlabel", t)

    def _bold_labels2(self, items):
        hconv = _structure_hconv
        c1, c2 = hconv(None, "boldcolon"), hconv(None, "boldover")
        if not (c1 or c2):
            return
        if getattr(self, "_cur_slide", 0) == 1 and len(self.slides) >= 3:
            return
        if not any(b.get("slide_title") for _, _, bl in items for b in bl):
            return
        from ..trace import fire
        flat = [(bb, kind, b) for bb, kind, bl in items for b in bl]
        _frame = {id(b): bl for bb, kind, bl in items for b in bl}
        for j, (bb, kind, b) in enumerate(flat):
            if kind != "text" or b["t"] != "p" or b.get("list") or b.get("outline") or b.get("slide_title") or b.get("in_cell") or \
                    b.get("in_diagram") or not (b.get("style") or {}).get("bold"):
                continue
            t = " ".join(b["text"].split())
            if "\n" in b["text"].strip() or not _rx22.search(t) or t[0].islower() or not t[0].isalnum():
                continue
            if bb and bb[2] < 0.1 * self.W * EMU:
                continue
            if c1 and t.endswith(":") and len(t.split()) <= 3 and len(t) <= 30:
                if hconv(None, "colonlead") and not self._parallel_lead(items, _frame[id(b)], b) and j + 1 < len(flat) and flat[j + 1][2] is not b and id(flat[j + 1][2]) in _frame and                         _frame[id(flat[j + 1][2])] is _frame[id(b)] and flat[j + 1][2]["t"] == "p" and flat[j + 1][2].get("text", "").strip():
                    fire("s-colonlead", t)
                    continue
                b["outline"] = 2
                b["lead_label"] = True
                fire("s-boldcolon", t)
                continue
            if c2 and not b.get("bmix") and 2 <= len(t.split()) <= 12 and len(t) <= 60 and bb and not _rx21.search(t) and j + 1 < len(flat):
                nb, nk, nx = flat[j + 1]
                ns = nx.get("style") or {}
                if nk == "text" and nb and nx["t"] == "p" and not ns.get("bold") and not nx.get("list") and not nx.get("outline") and \
                        len(nx.get("text", "").strip()) >= 40 and (b.get("style") or {}).get("size", 0) > ns.get("size", 0) and \
                        abs(nb[0] - bb[0]) < 0.12 * self.W * EMU:
                    b["outline"] = 2
                    b["lead_label"] = True
                    fire("s-boldover", t)

    def _bold_paras(self, items):
        from ..trace import fire
        hconv = _structure_hconv
        if getattr(self, "_cur_slide", 0) == 1 and len(self.slides) >= 3:
            return
        for bb, kind, bl in items:
            if kind != "text" or len(bl) < 2:
                continue
            if bb and bb[2] < 0.2 * self.W * EMU:
                continue
            ps = [b for b in bl if b["t"] == "p" and b.get("style")]
            nb = sum(len(b["text"]) for b in ps if b["style"].get("bold"))
            if nb * 2 > sum(len(b["text"]) for b in ps):
                continue
            for j, b in enumerate(bl[:-1]):
                nx = bl[j + 1]
                if b["t"] != "p" or nx["t"] != "p" or b.get("list") or b.get("slide_title") or b.get("outline") or \
                        b.get("in_diagram") or b.get("in_cell") or nx.get("outline"):
                    continue
                st, ns = b.get("style") or {}, nx.get("style") or {}
                if not st.get("bold") or ns.get("bold") or st.get("size", 0) < ns.get("size", 0):
                    continue
                t = " ".join(b["text"].split())
                if not (3 <= len(t) <= 60) or len(t.split()) > 9 or "\n" in b["text"].strip() or not _rx22.search(t):
                    continue
                if t[0].islower() or _rx31.search(t) or _rx23.fullmatch(t):
                    continue
                if b.get("bmix") or _rx32.search(t):
                    continue
                nt = nx.get("text", "").strip()
                if hconv(None, "colonlead") and t.endswith(":") and not self._parallel_lead(items, bl, b) and (hconv(None, "colonlead2") or not any(z.get("slide_title") or z.get("outline") for z in bl[:j])):
                    fire("s-colonlead", t)
                    continue
                if t.endswith(":") and nt[:1].islower():
                    continue
                body, has_list = 0, False
                for z in bl[j + 1:]:
                    if z["t"] != "p" or ((z.get("style") or {}).get("bold") and not z.get("list")):
                        break
                    body += len(z.get("text", "").strip())
                    has_list = has_list or bool(z.get("list"))
                if not has_list and body < 30:
                    continue
                b["outline"] = 2
                b["lead_label"] = True
                fire("s-boldpara", t)

    def _card_labels(self, items, slide=0):
        hconv = _structure_hconv
        if not hconv(None, "cardlabel"):
            return items
        from ..trace import fire
        W, H = self.W * EMU, self.H * EMU
        if slide == 1 and len(self.slides) >= 3:
            return items
        boxes = [(bb, bl) for bb, kind, bl in items if kind == "text" and bb and bl]
        icon_ok = hconv(None, "clicon")
        used, pairs = set(), []
        for bb, bl in boxes:
            if len(bl) != 1 or id(bl) in used:
                continue
            b = bl[0]
            if b["t"] != "p" or b.get("list") or b.get("slide_title") or b.get("in_diagram") or b.get("in_cell") or b.get("outline"):
                continue
            t = " ".join(b["text"].split())
            loose = False
            if hconv(None, "mathnotitle") and _rx33.fullmatch(t):
                continue
            if not (_minl(t) <= len(t) <= 45) or len(t.split()) > 7 or "\n" in b["text"].strip() or not _rx22.search(t):
                if not (_r6("labelq") and 3 <= len(t) <= 80 and len(t.split()) <= 12 and "\n" not in b["text"].strip() and
                        _rx22.search(t) and (b.get("style") or {}).get("bold")):
                    continue
                loose = True
            if t[0].islower() or _rx31.search(t) or _rx23.fullmatch(t):
                continue
            if _rx34.search(t):
                if not (_r6("labelq") and (b.get("style") or {}).get("bold") and len(t.split()) <= 12):
                    continue
                loose = True
            x, y, w, h = bb
            if w < 0.1 * W:
                continue
            best = None
            for bb2, bl2 in boxes:
                if bb2 is bb:
                    continue
                x2, y2, w2, h2 = bb2
                gap = y2 - (y + h)
                if gap < -0.25 * h or gap > max(h, 0.04 * H):
                    continue
                if abs(x2 - x) > 0.02 * W:
                    if not (icon_ok and -0.01 * W <= x - x2 <= 0.1 * W and any(
                            ib and ib is not bb and ib[0] + ib[2] <= x + 0.01 * W and ib[0] >= x2 - 0.02 * W and ib[0] + ib[2] >= x - 0.1 * W
                            and ib[1] < y + h and ib[1] + ib[3] > y and (ik == "figure" or (ik == "text" and ib[2] < 0.03 * W))
                            for ib, ik, _ in items)):
                        continue
                if best is None or gap < best[0]:
                    best = (gap, bb2, bl2)
            if best is None:
                continue
            if id(best[2]) in used:
                continue
            n = best[2][0]
            if n["t"] != "p" or n.get("slide_title") or n.get("outline") or n.get("in_diagram"):
                continue
            st, ns = b.get("style") or {}, n.get("style") or {}
            if ns.get("bold") or st.get("size", 0) < ns.get("size", 0):
                continue
            if not (st.get("bold") or st.get("size", 0) >= 1.15 * ns.get("size", 0)):
                continue
            if loose and not (st.get("bold") and st.get("size", 0) >= 1.5 * ns.get("size", 0) > 0):
                continue
            b["outline"] = 2
            b["lead_label"] = True
            fire("s-cardlabel", t)
            used.add(id(best[2]))
            pairs.append((bb, bl, best[1], best[2]))
        for x in [x for x in pairs if id(x[1]) in used]:
            x[1][0].pop("outline", None)
            x[1][0].pop("lead_label", None)
            used.discard(id(x[3]))
            pairs.remove(x)
        if not pairs:
            return items
        drop = {id(x[3]) for x in pairs}
        card = {id(x[1]): x for x in pairs}
        out = []
        for it in items:
            if id(it[2]) in drop:
                continue
            if id(it[2]) in card:
                (x, y, w, h), bl, (x2, y2, w2, h2), bl2 = card[id(it[2])]
                X0, Y0 = min(x, x2), min(y, y2)
                it = ([X0, Y0, max(x + w, x2 + w2) - X0, max(y + h, y2 + h2) - Y0], "text", bl + bl2)
            out.append(it)
        if getattr(self, "_units", None) is not None:
            return out
        return self.order(out)

    def _card_heads(self, items, slide=0):
        hconv = _structure_hconv
        conts = getattr(self, "_conts", None)
        if not hconv(None, "cardhead") or not conts or len(conts) < 2:
            return
        from ..trace import fire
        W, H = self.W * EMU, self.H * EMU
        if slide == 1 and len(self.slides) >= 3:
            return
        cards = [c for c in conts if 0.12 * W <= c[2] <= 0.7 * W and 0.08 * H <= c[3] <= 0.85 * H]
        done = set()
        hits = []
        for c in sorted(cards, key=lambda c: -c[2] * c[3]):
            cx0, cy0, cx1, cy1 = c[0], c[1], c[0] + c[2], c[1] + c[3]
            inside = []
            for it in items:
                bb, kind, bl = it
                if kind != "text" or not bb or not bl:
                    continue
                mx, my = bb[0] + bb[2] / 2, bb[1] + bb[3] / 2
                if cx0 <= mx <= cx1 and cy0 <= my <= cy1 and bb[2] <= c[2] * 1.02:
                    inside.append(it)
            if len(inside) < 3 or any(id(it[2]) in done for it in inside):
                continue
            inside.sort(key=lambda it: (it[0][1], it[0][0]))
            top = inside[0]
            if inside[1][0][1] < top[0][1] + 0.5 * top[0][3] or top[0][1] > cy0 + 0.4 * c[3]:
                continue
            if len(top[2]) != 1:
                continue
            b = top[2][0]
            if b["t"] != "p" or b.get("list") or b.get("slide_title") or b.get("in_diagram") or b.get("outline") or "\n" in b["text"].strip():
                continue
            t = " ".join(b["text"].split())
            if not (_minl(t) <= len(t) <= 45) or len(t.split()) > 6 or not _rx22.search(t) or t[0].islower() or \
                    _rx21.search(t) or _rx23.fullmatch(t):
                continue
            others = [bb2 for it in inside[1:] for bb2 in it[2] if bb2["t"] == "p"]
            if not others or any((o.get("style") or {}).get("bold") for o in others):
                continue
            st = b.get("style") or {}
            osz = max((o.get("style") or {}).get("size", 0) for o in others)
            if not (st.get("size", 0) >= 1.15 * osz or (st.get("bold") and st.get("size", 0) >= osz)):
                continue
            hits.append(b)
            for it in inside:
                done.add(id(it[2]))
        if len(hits) < 2:
            return
        for b in hits:
            b["outline"] = 2
            b["lead_label"] = True
            fire("s-cardhead", b["text"])

    def _card_groups(self, items, slide=0):
        if not self._card_groups1(items, slide, False) and _r6("cllong"):
            self._card_groups1(items, slide, True)

    def _card_groups1(self, items, slide=0, long_pass=False):
        hconv = _structure_hconv
        if not hconv(None, "clgrp"):
            return
        if slide == 1 and len(self.slides) >= 3:
            return
        if not any(b.get("slide_title") for _, _, bl in items for b in bl):
            return
        from ..trace import fire
        W, H = self.W * EMU, self.H * EMU
        boxes = [(bb, bl) for bb, kind, bl in items if kind == "text" and bb and bl]
        cands = []
        for bb, bl in boxes:
            if len(bl) != 1:
                continue
            b = bl[0]
            if b["t"] != "p" or b.get("list") or b.get("slide_title") or b.get("in_diagram") or b.get("in_cell") or b.get("outline") or \
                    b.get("lead_label"):
                continue
            t = " ".join(b["text"].split())
            if not (_minl(t) <= len(t) <= 45) or len(t.split()) > 7 or "\n" in b["text"].strip() or not _rx22.search(t):
                if not (long_pass and 3 <= len(t) <= 120 and len(t.split()) <= 20 and "\n" not in b["text"].strip() and _rx22.search(t)):
                    continue
            if t[0].islower() or _rx21.search(t) or _rx23.fullmatch(t) or ":" in t:
                continue
            x, y, w, h = bb
            if w < 0.05 * W or y > 0.7 * H:
                continue
            cands.append((bb, b, t))
        if len(cands) < 2:
            return
        def face(b):
            st = b.get("style") or {}
            return (round(st.get("size", 0)), bool(st.get("bold")))
        def own(bb2, bl2):
            return [z for z in bl2 if z["t"] == "p"]
        gov = {id(c[1]): [] for c in cands}
        par_row = False
        if _r6("clshort"):
            for c in cands:
                row = [c2 for c2 in cands if abs(c2[0][1] - c[0][1]) <= 0.02 * H and face(c2[1]) == face(c[1])]
                if len(row) >= 3:
                    par_row = True
        for bb2, bl2 in boxes:
            if any(bl2[0] is c[1] for c in cands) and len(bl2) == 1:
                continue
            ps = own(bb2, bl2)
            txt2 = " ".join(z.get("text", "") for z in ps).strip()
            if sum(len(z.get("text", "")) for z in ps if (z.get("style") or {}).get("bold")) * 2 > len(txt2):
                continue
            if len(txt2) < 40 or len(txt2.split()) < 6:
                if not (_r6("clshort") and par_row and len(txt2) >= 15 and sum(1 for w_ in txt2.split() if _rx35.fullmatch(w_)) >= 3):
                    continue
            cx = bb2[0] + bb2[2] / 2
            best = None
            for bb, b, t in cands:
                if bb[1] + bb[3] > bb2[1] + 0.5 * bb[3] or bb2[1] - (bb[1] + bb[3]) > 0.6 * H:
                    continue
                d = abs(bb[0] + bb[2] / 2 - cx)
                ov = min(bb[0] + bb[2], bb2[0] + bb2[2]) - max(bb[0], bb2[0])
                if d > 0.3 * W or ov < 0.2 * min(bb[2], bb2[2]):
                    continue
                key = (round((bb2[1] - (bb[1] + bb[3])) / (0.02 * H)), d)
                if best is None or key < best[0]:
                    best = (key, bb, b)
            if best is not None and bb2[1] <= 0.85 * H:
                gov[id(best[2])].append((bb2, ps))
        good = []
        for bb, b, t in cands:
            g = gov[id(b)]
            if not g:
                continue
            gs = [z.get("style") or {} for _, ps in g for z in ps]
            st = b.get("style") or {}
            gmax = max(s.get("size", 0) for s in gs)
            caps = t.isupper() and len(_rx22.findall(t)) >= 3 and not all(" ".join(z["text"].split()).isupper() for _, ps in g for z in ps)
            if any(s.get("bold") for s in gs) and not st.get("bold"):
                continue
            if not (st.get("bold") or caps or st.get("size", 0) >= 1.15 * gmax):
                continue
            if st.get("size", 0) < 0.7 * gmax:
                continue
            good.append((bb, b, t))
        if len(good) < 2 or len({face(b) for _, b, _ in good}) > 1:
            return False
        if long_pass:
            good = [x for x in good if sum(1 for y in good if abs(y[0][1] - x[0][1]) <= 0.03 * H) >= 2]
            if len(good) < 2:
                return False
        for bb, b, t in good:
            b["outline"] = 2
            b["lead_label"] = True
            fire("s-clgrp", t)
        return True

    def _step_nums(self, items, slide=0):
        hconv = _structure_hconv
        if not hconv(None, "stepnum"):
            return
        if slide == 1 and len(self.slides) >= 3:
            return
        if any(kind == "table" for _, kind, _ in items):
            return
        W, H = self.W * EMU, self.H * EMU
        boxes = [(bb, kind, bl) for bb, kind, bl in items if kind == "text" and bb and bl]
        nums, heads, other = [], [], []
        for it in boxes:
            bb, kind, bl = it
            if bl[0]["t"] == "p" and not bl[0].get("list") and (not bl[0].get("slide_title") or bl[0].get("implicit_title")) \
                    and not bl[0].get("in_diagram") and not bl[0].get("in_cell"):
                t = " ".join(bl[0]["text"].split())
                if len(bl) == 1 and _rx36.fullmatch(t) and bb[2] <= 0.2 * W and bb[1] <= 0.7 * H:
                    nums.append((int(t), it, bl[0], t))
                    continue
                st = bl[0].get("style") or {}
                if 3 <= len(t) <= 60 and len(t.split()) <= 8 and "\n" not in bl[0]["text"].strip() and _rx22.search(t) and \
                        not _rx26.search(t) and bl[0].get("outline") != 1 and \
                        (st.get("bold") or bl[0].get("lead_label")) and all(z["t"] == "p" for z in bl[1:]):
                    heads.append((it, bl[0], t))
                    continue
            other.append(it)
        if len(nums) < 2:
            return
        order = None
        for kf in ((lambda n: (n[1][0][0], n[1][0][1])), (lambda n: (n[1][0][1], n[1][0][0]))):
            o = sorted(nums, key=kf)
            if [n[0] for n in o] == list(range(1, len(o) + 1)):
                order = o
                break
        if order is None:
            return
        used, pairs = set(), []
        for nv, nit, nb, nt in order:
            nbb = nit[0]
            best = None
            for hit, hb, ht in heads:
                if id(hb) in used:
                    continue
                hbb = hit[0]
                ncx, hcx = nbb[0] + nbb[2] / 2, hbb[0] + hbb[2] / 2
                below = -0.1 * nbb[3] <= hbb[1] - (nbb[1] + nbb[3]) <= 0.12 * H and abs(ncx - hcx) <= 0.6 * max(nbb[2], hbb[2]) \
                    and min(nbb[0] + nbb[2], hbb[0] + hbb[2]) - max(nbb[0], hbb[0]) > 0
                left = 0 <= hbb[0] - (nbb[0] + nbb[2]) <= 0.08 * W and abs((nbb[1] + nbb[3] / 2) - (hbb[1] + hbb[3] / 2)) <= 0.5 * max(nbb[3], hbb[3])
                if not (below or left):
                    continue
                d = abs(hbb[1] - (nbb[1] + nbb[3])) + abs(ncx - hcx)
                if best is None or d < best[0]:
                    best = (d, hit, hb, ht)
            if best is None:
                return
            used.add(id(best[2]))
            pairs.append((nit, nb, nt, best[1], best[2], best[3]))
        for nit, nb, nt, hit, hb, ht in pairs:
            hbb = hit[0]
            if len(hit[2]) >= 2 and sum(len(z.get("text", "")) for z in hit[2][1:]) >= 8:
                continue
            if not any(o[0][1] >= hbb[1] + 0.5 * hbb[3] and o[0][1] - (hbb[1] + hbb[3]) <= 0.5 * H and
                       min(o[0][0] + o[0][2], hbb[0] + hbb[2]) - max(o[0][0], hbb[0]) > 0.3 * min(o[0][2], hbb[2]) and
                       any(len(" ".join(z.get("text", "").split())) >= 8 for z in o[2] if z["t"] == "p") for o in other):
                return
        from ..trace import fire
        for nit, nb, nt, hit, hb, ht in pairs:
            hb["text"] = nt + " " + ht
            hb["outline"] = 2
            hb["lead_label"] = True
            nit[2].clear()
            for k_ in ("slide_title", "implicit_title"):
                nb.pop(k_, None)
            fire("s-stepnum", hb["text"])

    def _card_rowcol(self, items, slide=0):
        hconv = _structure_hconv
        c1, c2 = hconv(None, "clrow"), hconv(None, "clcol")
        if not (c1 or c2):
            return
        if slide == 1 and len(self.slides) >= 3:
            return
        from ..trace import fire
        W, H = self.W * EMU, self.H * EMU
        boxes = [(bb, bl) for bb, kind, bl in items if kind == "text" and bb and bl]
        cands = []
        for bb, bl in boxes:
            if len(bl) != 1:
                continue
            b = bl[0]
            if b["t"] != "p" or b.get("list") or b.get("slide_title") or b.get("in_diagram") or b.get("in_cell") or b.get("outline") or \
                    b.get("lead_label"):
                continue
            t = " ".join(b["text"].split())
            if not (_minl(t) <= len(t) <= 45) or len(t.split()) > 7 or "\n" in b["text"].strip() or not _rx22.search(t):
                continue
            if t[0].islower() or _rx21.search(t) or _rx23.fullmatch(t) or ":" in t or \
                    _rx37.match(t):
                continue
            st = b.get("style") or {}
            caps = t.isupper() and len(_rx22.findall(t)) >= 5
            if not (st.get("bold") or caps):
                continue
            if bb[2] < 0.04 * W or bb[2] > 0.5 * W:
                continue
            cands.append((bb, b, t, (round(st.get("size", 0)), bool(st.get("bold")), caps)))
        if len(cands) < 3:
            return
        cid = {id(c[1]) for c in cands}
        def content(bb2, bl2):
            return not (len(bl2) == 1 and id(bl2[0]) in cid)
        hits = []
        for fc in {c[3] for c in cands}:
            grp = [c for c in cands if c[3] == fc]
            if len(grp) < 3:
                continue
            if c1:
                grp.sort(key=lambda c: c[0][1])
                rows, cur = [], [grp[0]]
                for c in grp[1:]:
                    if abs(c[0][1] - cur[0][0][1]) <= 0.015 * H:
                        cur.append(c)
                    else:
                        rows.append(cur)
                        cur = [c]
                rows.append(cur)
                for row in rows:
                    if len(row) < 3:
                        continue
                    row.sort(key=lambda c: c[0][0])
                    if any(row[i][0][0] + row[i][0][2] > row[i + 1][0][0] for i in range(len(row) - 1)):
                        continue
                    cx = [c[0][0] + c[0][2] / 2 for c in row]
                    cuts = [-1e18] + [(cx[i] + cx[i + 1]) / 2 for i in range(len(cx) - 1)] + [1e18]
                    ok = 0
                    for i, c in enumerate(row):
                        bb = c[0]
                        near = None
                        for bb2, kind2, bl2 in items:
                            if not bb2 or bb2 is bb or (kind2 == "text" and not content(bb2, bl2)):
                                continue
                            m = bb2[0] + bb2[2] / 2
                            if cuts[i] <= m < cuts[i + 1] and 0 <= bb2[1] - (bb[1] + bb[3]) <= 0.3 * H and bb2[1] > bb[1] + 0.5 * bb[3]:
                                if near is None or bb2[1] < near[0]:
                                    near = (bb2[1], kind2)
                        if near is not None and near[1] == "text":
                            ok += 1
                    if ok == len(row):
                        hits.extend(row)
            if c2:
                grp.sort(key=lambda c: c[0][1])
                cols = []
                for c in grp:
                    for col in cols:
                        if abs(col[0][0][0] - c[0][0]) <= 0.03 * W:
                            col.append(c)
                            break
                    else:
                        cols.append([c])
                for col in cols:
                    if len(col) < 3:
                        continue
                    if any(col[i][0][1] + col[i][0][3] > col[i + 1][0][1] + 0.3 * col[i][0][3] for i in range(len(col) - 1)):
                        continue
                    ok = 0
                    for c in col:
                        bb = c[0]
                        for bb2, bl2 in boxes:
                            if bb2 is bb or not content(bb2, bl2):
                                continue
                            my = bb2[1] + bb2[3] / 2
                            if bb[1] - 0.3 * bb[3] <= my <= bb[1] + 1.3 * bb[3] and 0 <= bb2[0] - (bb[0] + bb[2]) <= 0.3 * W:
                                ok += 1
                                break
                    if ok == len(col):
                        hits.extend(col)
        seen = set()
        for bb, b, t, f in hits:
            if id(b) in seen:
                continue
            seen.add(id(b))
            b["outline"] = 2
            b["lead_label"] = True
            fire("s-clrowcol", t)

    @staticmethod
    def _repeat_header(a, b):
        def row0(t):
            r = t["rows"][0] if t.get("rows") else []
            return [_rx38.sub("", " ".join(k.get("text", "") for k in c["kids"] if k.get("t") == "p").lower()) for c in r]
        ra, rb = row0(a), row0(b)
        nb = [x for x in rb if x]
        if len(nb) < 3 or len(ra) != len(rb):
            return False
        same = sum(1 for x, y in zip(ra, rb) if y and x == y)
        return same >= 0.6 * len(nb)

    def _glyph_bullets(self, items):
        import unicodedata
        W, H = self.W * EMU, self.H * EMU
        def glyph(it):
            bb, kind, bl = it
            if kind != "text" or not bb or len(bl) != 1 or bl[0].get("t") != "p" or bl[0].get("list") or bl[0].get("slide_title") or bl[0].get("outline"):
                return None
            t = (bl[0].get("text") or "").strip()
            if not (1 <= len(t) <= 2) or any(c in "\u203b*#@%&\"'\u201c\u201d\u2018\u2019()[]{}<>\u300c\u300d" for c in t):
                return None
            if all(unicodedata.category(c) in ("So", "Sm", "Po", "Pd", "Sk", "Co") for c in t):
                return t
            return None
        gl = [(it, glyph(it)) for it in items]
        gl = [(it, g) for it, g in gl if g]
        if len(gl) < 2:
            return items
        hits = []
        taken = set()
        for it, g in gl:
            bb = it[0]
            gr, gc = bb[0] + bb[2], bb[1] + bb[3] / 2
            best = None
            for t_ in items:
                tb, kind, bl = t_
                if t_ is it or kind != "text" or not tb or id(t_) in taken or any(t_ is x[0] for x in gl):
                    continue
                if any(b.get("t") != "p" or b.get("list") or b.get("slide_title") or b.get("outline") or b.get("in_diagram") or b.get("in_cell") for b in bl) or len(bl) > 3:
                    continue
                gap = tb[0] - gr
                if gap < -0.02 * W or gap > 0.05 * W:
                    continue
                if not (tb[1] - 0.02 * H <= gc <= tb[1] + max(0.5 * tb[3], 0.04 * H)):
                    continue
                if best is None or abs(gap) < best[0]:
                    best = (abs(gap), t_)
            if best is not None:
                taken.add(id(best[1]))
                hits.append((it, g, best[1]))
        by = {}
        for h in hits:
            by.setdefault(h[1], []).append(h)
        drop, ok = set(), []
        for g, hs in by.items():
            if len(hs) >= 2:
                ok += hs
        if not ok:
            return items
        from ..trace import fire
        for git, g, t_ in ok:
            bl = t_[2]
            b0 = bl[0]
            if len(bl) > 1:
                b0["text"] = " ".join(" ".join(b["text"].split()) for b in bl)
                del bl[1:]
            b0["list"] = {"level": 0, "ordered": False, "marker": g[0], "explicit": True, "own": True}
            drop.add(id(git))
            fire("s-glyphbul", b0["text"])
        return [it for it in items if id(it) not in drop]

    def _stack_lists(self, items):
        W, H = self.W * EMU, self.H * EMU
        cand = []
        for it in items:
            bb, kind, bl = it
            if kind != "text" or not bb or len(bl) != 1 or bl[0].get("t") != "p":
                continue
            b = bl[0]
            if b.get("list") or b.get("slide_title") or b.get("outline") or b.get("in_diagram") or b.get("in_cell") or b.get("lead_label") or not b.get("style"):
                continue
            t = " ".join(b["text"].split())
            if not (3 <= len(t) <= 50) or len(t.split()) > 8 or "\n" in b["text"].strip() or not _rx22.search(t):
                continue
            if _rx39.search(t) or _rx40.fullmatch(t):
                continue
            if bb[3] > 0.08 * H or bb[2] < 0.04 * W or bb[1] > 0.9 * H:
                continue
            if not any(ik == "figure" and ib and ib[2] <= 0.035 * W and ib[3] <= 0.06 * H and -0.01 * W <= bb[0] - (ib[0] + ib[2]) <= 0.04 * W and
                       bb[1] - 0.5 * ib[3] <= ib[1] + ib[3] / 2 <= bb[1] + bb[3] + 0.5 * ib[3] for ib, ik, _ in items):
                continue
            cand.append((it, b, bb))
        groups = {}
        for it, b, bb in cand:
            st = b["style"]
            groups.setdefault((round(bb[0] / (0.01 * W)), round(st.get("size", 0)), bool(st.get("bold"))), []).append((it, b, bb))
        keys = sorted(groups)
        merged = {}
        for k in keys:
            for k2 in (k, (k[0] - 1,) + k[1:]):
                if k2 in merged:
                    merged[k2] += groups[k]
                    break
            else:
                merged[k] = list(groups[k])
        from ..trace import fire
        hits = 0
        for k, g in merged.items():
            g.sort(key=lambda x: x[2][1])
            run = [g[0]]
            runs = []
            for x in g[1:]:
                pr = run[-1][2]
                if x[2][1] >= pr[1] + 0.8 * pr[3] and x[2][1] - pr[1] <= 3.0 * max(pr[3], x[2][3]) + 0.02 * H and \
                        (len(run) < 2 or 0.7 <= (x[2][1] - pr[1]) / max(1, (pr[1] - run[-2][2][1])) <= 1.43):
                    run.append(x)
                else:
                    runs.append(run)
                    run = [x]
            runs.append(run)
            for run in runs:
                if len(run) >= 3 and not any("slide_title" in x[1] for x in run):
                    for it, b, bb in run:
                        b["list"] = {"level": 0, "ordered": False, "marker": "-", "explicit": True, "own": True}
                        fire("s-stacklist", b["text"])
                        hits += 1
        return items

    def _stack_tables(self, items):
        tol = 0.01 * self.W * EMU
        out = []
        for it in items:
            bb, kind, bl = it
            prev = out[-1] if out else None
            if kind == "table" and prev is not None and prev[1] == "table" and bb and prev[0] and \
                    bl[0].get("kind") == "native" and prev[2][0].get("kind") == "native" and bl[0]["ncols"] == prev[2][0]["ncols"] and \
                    abs(bb[0] - prev[0][0]) <= tol and abs(bb[2] - prev[0][2]) <= tol and \
                    -0.5 * prev[0][3] <= bb[1] - (prev[0][1] + prev[0][3]) <= 0.02 * self.H * EMU:
                a = prev[2][0]
                if _r6("stackhdr") and self._repeat_header(a, bl[0]):
                    out.append(it)
                    continue
                n0 = len(a["rows"])
                rows = [[dict(c, r=c["r"] + n0) for c in rw] for rw in bl[0]["rows"]]
                m = dict(a, rows=a["rows"] + rows)
                out[-1] = ([prev[0][0], prev[0][1], prev[0][2], bb[1] + bb[3] - prev[0][1]], "table", [m])
                continue
            out.append(it)
        return out

    def _grid_tables(self, items):
        from ..shapegrid import grid_table
        _hc = _structure_hconv
        if _hc(None, "tablestack"):
            items = self._stack_tables(items)
        if _hc(None, "slidegrid2"):
            from ..shapegrid import join_heads, slide_table
            made = []
            for _ in range(8):
                res = slide_table(items, getattr(self, "_empties", None), self.W * EMU, _hc(None, "gridlong"), _hc(None, "slidetile"),
                                  self._shp if _hc(None, "gridvis") else None)
                if res is None:
                    break
                kind_, tab, used, bb = res
                made.append(tab)
                new, put = [], False
                for it in items:
                    if id(it) in used:
                        if not put:
                            new.append((bb, "table", [tab]) if kind_ == "table" else (bb, "grp", [it for r in tab for it in r]))
                            put = True
                        continue
                    new.append(it)
                items = self.order(new)
                if kind_ == "cards":
                    out = []
                    for it in items:
                        out.extend(it[2] if it[1] == "grp" else [it])
                    return out
            return join_heads(items, self.W * EMU, made) if len(made) > 1 else items
        _cells = []
        res = grid_table(items, 0.05 * self.W * EMU, long_pairs=_hc(None, "gridlong"), cells=_cells)
        if res is None and _hc(None, "slidetile"):
            from ..shapegrid import tile_table
            res = tile_table(items, getattr(self, "_empties", None), 0.012 * self.W * EMU)
            if res is not None:
                tab, used, bb = res
                new, put = [], False
                for it in items:
                    if id(it) in used:
                        if not put:
                            new.append((bb, "table", [tab]))
                            put = True
                        continue
                    new.append(it)
                return self.order(new)
        if res is None:
            return items
        tab, used, bb = res
        if _hc(None, "gridvis"):
            _inf = [self._shp(it[2]) for r in _cells for it in r]
            if any(i is not None and not (i.get("fill") or i.get("line")) for i in _inf):
                grp = [it for r in _cells for it in r]
                new, put = [], False
                for it in items:
                    if id(it) in used:
                        if not put:
                            new.append((bb, "grp", grp))
                            put = True
                        continue
                    new.append(it)
                out = []
                for it in self.order(new):
                    out.extend(it[2] if it[1] == "grp" else [it])
                return out
        new, put = [], False
        for it in items:
            if id(it) in used:
                if not put:
                    new.append((bb, "table", [tab]))
                    put = True
                continue
            new.append(it)
        return self.order(new)

    def _xycut(self, its, tol=45720, ov=0.15):
        if len(its) <= 1:
            return list(its)
        for ax in (1, 0):
            srt = sorted(its, key=lambda i: (i[0][ax], i[0][1 - ax]))
            groups, cur, end, esz = [], [], None, 0
            for it in srt:
                a0, a1 = it[0][ax], it[0][ax] + it[0][ax + 2]
                if cur and a0 >= end + tol - ov * max(it[0][ax + 2], esz):
                    groups.append(cur)
                    cur, end, esz = [], None, 0
                cur.append(it)
                if end is None or a1 > end:
                    end, esz = a1, it[0][ax + 2]
            groups.append(cur)
            if ax == 0 and len(groups) > 1 and getattr(self, "_units", None) is not None:
                from ..shapegrid import side_labels
                groups = side_labels(groups, self.W * EMU)
            if len(groups) > 1:
                if ax == 1 and _structure_hconv(None, "cardcols"):
                    from ..shapegrid import card_bands
                    groups = card_bands(groups, self.W * EMU, self.H * EMU, headcols=getattr(self, "_headcols", False))
                out = []
                for g in groups:
                    out.extend(self._xycut(g, tol, ov))
                return out
        x0 = min(i[0][0] for i in its)
        x1 = max(i[0][0] + i[0][2] for i in its)
        wide = [i for i in its if i[0][2] >= 0.6 * (x1 - x0) and i[0][2] > 0]
        if wide and len(its) >= 4 and len(its) - len(wide) >= 2:
            y0_ = min(i[0][1] for i in its)
            y1_ = max(i[0][1] + i[0][3] for i in its)
            bg = [w for w in wide if w[0][3] >= 0.6 * (y1_ - y0_)]
            wide = [w for w in wide if not any(w is b for b in bg)]
            out = self._xycut([i for i in its if not any(i is w for w in wide + bg)], tol, ov)
            if bg and getattr(self, "_units", None) is not None:
                y_ = min(i[0][1] for i in bg)
                up = [i for i in out if i[0][1] + i[0][3] / 2.0 < y_]
                out = up + sorted(bg, key=lambda i: (i[0][1], i[0][0])) + [i for i in out if not any(i is u for u in up)]
            else:
                out = sorted(bg, key=lambda i: (i[0][1], i[0][0])) + out
            for w in sorted(wide, key=lambda i: i[0][1]):
                cy = w[0][1] + w[0][3] / 2.0
                pos = next((k for k, i in enumerate(out) if i[0][1] >= cy), len(out))
                out.insert(pos, w)
            return out
        if len(its) >= 4:
            ext = x1 - x0
            base = [i for i in its if i[0][2] < 0.45 * ext]
            cross = [i for i in its if i[0][2] >= 0.45 * ext]
            if cross and len(base) >= 2:
                groups, cur, end, esz = [], [], None, 0
                for it in sorted(base, key=lambda i: (i[0][0], i[0][1])):
                    if cur and it[0][0] >= end + tol - ov * max(it[0][2], esz):
                        groups.append(cur)
                        cur, end, esz = [], None, 0
                    cur.append(it)
                    if end is None or it[0][0] + it[0][2] > end:
                        end, esz = it[0][0] + it[0][2], it[0][2]
                groups.append(cur)
                if len(groups) > 1:
                    starts = [min(i[0][0] for i in g) for g in groups]
                    for w in cross:
                        groups[max([j for j, st in enumerate(starts) if st <= w[0][0] + tol] or [0])].append(w)
                    out = []
                    for g in groups:
                        out.extend(self._xycut(g, tol, ov))
                    return out
        rows = []
        for it in sorted(its, key=lambda i: (i[0][1], i[0][0])):
            y0, y1 = it[0][1], it[0][1] + it[0][3]
            if rows and y0 < rows[-1]["y1"] - 0.3 * min(it[0][3], rows[-1]["h"]) and it[0][3] > 0:
                rows[-1]["items"].append(it)
            else:
                rows.append({"items": [it], "y1": y1, "h": max(1, it[0][3])})
        out = []
        for r in rows:
            line = sorted(r["items"], key=lambda i: i[0][0])
            if getattr(self, "_units", None) is not None:
                for k in range(1, len(line)):
                    b, m = line[k][0], k
                    while m and b[1] + b[3] <= line[m - 1][0][1] + 0.25 * b[3] and \
                            min(b[0] + b[2], line[m - 1][0][0] + line[m - 1][0][2]) - max(b[0], line[m - 1][0][0]) >= 0.5 * min(b[2], line[m - 1][0][2]):
                        line[m - 1], line[m] = line[m], line[m - 1]
                        m -= 1
            out.extend(line)
        return out

    def order(self, items):
        if getattr(self, "_units", None) is not None:
            from ..slidectx import _around, unit_order
            path, box = self._units
            on = next((box[id(b)][2] for it in items for b in it[2] if id(b) in box), ())
            if on is None:
                return [i for i in items if i[1] == "title"] + [i for i in items if i[1] != "title"]

            def seen(it):
                two = [box[id(b)][1] for b in it[2] if id(b) in box]
                if len(two) < len(it[2]):
                    return list(it[0]), list(it[0])
                return tuple(_around([t[k] for t in two]) for k in (0, 1))
            return unit_order(items, self._order1, lambda bl: path.get(id(bl[0]), (None, ()))[1], seen, on)
        return PptxReader._order1(self, items)

    def _order1(self, items):
        titles = [i for i in items if i[1] == "title"]
        rest = [i for i in items if i[1] != "title"]
        nobox = [i for i in rest if not i[0]]
        rest = sorted([i for i in rest if i[0]], key=lambda i: (i[0][1], i[0][0]))
        if getattr(self, "_row_top", False):
            return list(titles) + self._xycut(rest) + nobox
        rows = []
        for it in rest:
            y0, y1 = it[0][1], it[0][1] + it[0][3]
            if rows and y0 < rows[-1]["y1"] - 0.3 * min(it[0][3], rows[-1]["h"]) and it[0][3] > 0:
                rows[-1]["items"].append(it)
                rows[-1]["y1"] = max(rows[-1]["y1"], y1)
            else:
                rows.append({"items": [it], "y1": y1, "h": max(1, it[0][3])})
        out = list(titles)
        for r in rows:
            out.extend(sorted(r["items"], key=lambda i: i[0][0]))
        return out + nobox

    def read(self):
        blocks = self._read()
        hconv = _structure_hconv
        if hconv(None, "decktitle"):
            self._deck_titles(blocks)
        if hconv(None, "solotitle"):
            self._solo_titles(blocks)
        lv = [b["outline"] for b in blocks if b.get("slide_title") and not b.get("implicit_title")]
        if lv:
            top = max(set(lv), key=lv.count)
            for b in blocks:
                if b.get("implicit_title"):
                    b["outline"] = top
        if not any(b.get("outline") == 1 for b in blocks if b.get("slide_title")):
            for b in blocks:
                if b.get("slide_title"):
                    b["outline"] = 1
        from .. import slidectx as _sx
        return _sx.title_first(blocks, self.H) if hconv(None, "titlefirst") else _sx.clean(blocks)

    def _solo_titles(self, blocks):
        from ..trace import fire
        if len(self.slides) >= 3:
            return
        hconv = _structure_hconv
        notab = hconv(None, "solonotab")
        pages = {}
        for b in blocks:
            pages.setdefault(b.get("page"), []).append(b)
        for pg, bl in pages.items():
            if any(b.get("slide_title") or b.get("outline") for b in bl):
                continue
            ps, wide = [], {}
            for b in bl:
                if b["t"] == "p":
                    ps.append(b)
                    bb = b.get("bbox")
                    wide[id(b)] = bool(bb) and (bb[2] - bb[0]) >= 0.6 * self.W
                elif b["t"] == "table" and not notab:
                    for rw in b["rows"]:
                        for c in rw:
                            for k in c["kids"]:
                                if k.get("t") == "p":
                                    ps.append(k)
                                    wide[id(k)] = True
            ps = [x for x in ps if x.get("text", "").strip()]
            if len(ps) != 1 or ps[0].get("list") or len(ps[0]["text"]) > 100 or "\n" in ps[0]["text"].strip():
                continue
            if (ps[0].get("style") or {}).get("size", 0) >= 24 and wide[id(ps[0])]:
                b = ps[0]
                t = " ".join(b["text"].split())
                if not _rx22.search(t):
                    continue
                b["text"] = t
                b["outline"] = 1
                b["slide_title"] = True
                b["implicit_title"] = True
                fire("s-solotitle", t)

    def _deck_titles(self, blocks):
        from ..trace import fire
        H = self.H
        def top_of(b):
            bb = b.get("bbox")
            return (H - bb[3]) / H if bb else None
        def collect():
            faces, slots = {}, {}
            for b in blocks:
                if b.get("slide_title") and b.get("style"):
                    k = (b["style"].get("size"), bool(b["style"].get("bold")))
                    faces.setdefault(k, set()).add(b.get("page"))
                    tp = top_of(b)
                    if tp is not None:
                        slots.setdefault(k, []).append((b.get("page"), tp))
            return faces, slots
        pages = {}
        for b in blocks:
            pages.setdefault(b.get("page"), []).append(b)
        _slot, _lone, _find = _r6("slotttl"), _r6("lonettl"), _r6("slotfind")
        nsl = len(self.slides)
        SENT = _rx41

        def grand(b):
            if not _structure_hconv(None, "lonesize"):
                return True
            z = (b.get("style") or {}).get("size") or 0
            return z >= 0.074 * H or not b.get("_subph") and (z >= 0.036 * H or z >= 1.3 * (getattr(self, "_deck_ref", 0) or 1e9))

        def short_ok(b):
            t = b.get("text", "")
            return bool(b.get("style")) and b["t"] == "p" and not b.get("list") and b.get("outline") in (None, 2) and not b.get("in_cell") and \
                not b.get("in_diagram") and 2 <= len(t.strip()) <= 100 and "\n" not in t.strip()

        def deco(x):
            if x["t"] != "figure" or not x.get("bbox"):
                return False
            ar = (x["bbox"][2] - x["bbox"][0]) * (x["bbox"][3] - x["bbox"][1]) / (self.W * H)
            return ar <= 0.04 or ar >= 0.8

        def make(b, rule):
            b["text"] = " ".join(b["text"].split())
            b["outline"] = 1
            b["slide_title"] = True
            b["implicit_title"] = True
            b["_slottl"] = True
            fire(rule, b["text"])

        def face_pass(second):
            faces, slots = collect()
            for pg, bl in pages.items():
                if any(b.get("slide_title") for b in bl):
                    continue
                ps = [b for b in bl if b["t"] == "p" and b.get("style")]
                if len(ps) < (1 if _slot else 2):
                    continue
                b = ps[0]
                k = (b["style"].get("size"), bool(b["style"].get("bold")))
                if len(faces.get(k, set()) - {pg}) < 2 or b.get("list") or b.get("outline") not in (None, 2) or b.get("in_cell") or \
                        b.get("in_diagram") or len(b["text"]) > 100 or "\n" in b["text"].strip():
                    continue
                tp = top_of(b)
                slot_hit = _slot and tp is not None and tp <= 0.25 and \
                    sum(1 for q, y in slots.get(k, []) if q != pg and abs(y - tp) <= 0.04) >= 2
                if second and not slot_hit:
                    continue
                if any((z["style"].get("size") or 0) >= (k[0] or 0) for z in ps[1:]) and not slot_hit:
                    continue
                if len(ps) == 1 and not slot_hit:
                    continue
                make(b, "s-slotttl" if slot_hit else "s-decktitle")

        face_pass(False)
        if nsl < 3:
            return
        for pg, bl in pages.items():
            if any(b.get("slide_title") or b.get("outline") == 1 for b in bl):
                continue
            ps = [b for b in bl if b["t"] == "p" and b.get("style") and not b.get("in_cell") and (b.get("text") or "").strip()]
            if not ps or not short_ok(ps[0]):
                continue
            b = ps[0]
            tp = top_of(b)
            if tp is not None and pg == 1 and len(ps) == 1 and _lone and grand(b) and (b["style"].get("size") or 0) >= getattr(self, "_deck_ref", 0) > 0 and \
                    not SENT.search(b["text"].strip()) and _rx22.search(b["text"]) and tp <= 0.7 and \
                    not any(x["t"] == "table" for x in bl):
                make(b, "s-lonecover")
                continue
            if tp is not None and tp <= 0.7 and _lone and grand(b) and len(ps) == 1 and not [x for x in bl if x is not b and not (x["t"] == "p" and not (x.get("text") or "").strip()) and not deco(x)] and len(b["text"].strip()) <= 60 and not SENT.search(b["text"].strip()) and \
                    _rx27.search(b["text"]) and not _rx42.search(b["text"]):
                make(b, "s-lonetext")
                continue
            if tp is None or tp > 0.2 or SENT.search(b["text"].strip()) or not _rx22.search(b["text"]):
                continue
            below = [x for x in bl if x["t"] in ("table", "figure", "chart") and x.get("bbox") and (H - x["bbox"][3]) / H >= tp + 0.02]
            if _lone and len(ps) == 1 and below:
                make(b, "s-lonettl")
        if _slot:
            face_pass(True)
        if _find:
            slots = {}
            for b in blocks:
                if b.get("slide_title") and b.get("style") and top_of(b) is not None:
                    slots.setdefault((b["style"].get("size"), bool(b["style"].get("bold"))), []).append((b.get("page"), top_of(b)))
            cand = []
            for pg, bl in pages.items():
                if any(b.get("slide_title") or b.get("outline") == 1 for b in bl):
                    continue
                ps = [b for b in bl if b["t"] == "p" and b.get("style") and not b.get("in_cell") and (b.get("text") or "").strip()]
                if not ps or not short_ok(ps[0]):
                    continue
                b = ps[0]
                tp = top_of(b)
                if tp is None or tp > 0.18 or SENT.search(b["text"].strip()) or not _rx27.search(b["text"]):
                    continue
                cand.append(((b["style"].get("size"), bool(b["style"].get("bold"))), tp, b))
            for k, tp, b in cand:
                mates = [x for kk, t2, x in cand if kk == k and abs(t2 - tp) <= 0.03]
                titled = sum(1 for q, y in slots.get(k, []) if abs(y - tp) <= 0.03)
                if len(mates) >= 3 and len(mates) + titled >= max(4, 0.25 * nsl) and \
                        (len({" ".join(x["text"].split()).lower() for x in mates}) >= 2 or _structure_hconv(None, "slotsame") and len(mates) + titled <= 0.6 * nsl):
                    b["_slotfind"] = True
            for k, tp, b in cand:
                if b.get("_slotfind"):
                    make(b, "s-slotfind")

    def _slide_items(self, part):
        root = parse_xml(self.z.read(part))
        srels = rels(self.z, part)
        tree = desc(root, "spTree")
        self._layout_part = next((t for r_, (t, ty, e) in srels.items() if ty == "slideLayout" and t in self.names), None)
        self._master_part = next((t for r_, (t, ty, e) in rels(self.z, self._layout_part).items()
                                  if ty == "slideMaster" and t in self.names), None) if self._layout_part else None
        inh = []
        if self._layout_part:
            lay_items, lay_show = self._inherited_pics(self._layout_part)
            inh += lay_items
            if self._master_part and lay_show and attr(root, "showMasterSp") not in ("0", "false"):
                inh += self._inherited_pics(self._master_part)[0]
        seen, uniq = set(), []
        for it in inh:
            key = (tuple(round(v / 1e4) for v in it[0]) if it[0] else None, it[2][0].get("src"))
            if key not in seen:
                seen.add(key)
                uniq.append(it)
        self._conts = []
        self._empties = []
        self._tblgeo = {}
        self._shpinfo = {}
        _hco = _structure_hconv
        self._row_top = bool(_hco(None, "pptxxy"))
        shp = self.shapes(tree, srels)
        if _hco(None, "tblover2") and self._tblgeo:
            shp = self._tbl_over(shp)
        W, H = self.W * EMU, self.H * EMU
        shp = [it for it in shp if not (it[0] and (it[0][0] + it[0][2] <= 0 or it[0][1] + it[0][3] <= 0 or
                                                   it[0][0] >= W or it[0][1] >= H))]
        return srels, self.order(uniq + shp)

    def _note_empty(self, sp, off, scale):
        try:
            if desc(sp, "ph") is not None or not _structure_hconv(None, "slidetile"):
                return
            spp = child(sp, "spPr")
            if spp is None:
                return
            g = child(spp, "prstGeom")
            if g is not None and attr(g, "prst", "rect") not in ("rect", "roundRect", "snip1Rect", "flowChartProcess"):
                return
            ln_ = child(spp, "ln")
            if not (any(child(spp, k) is not None for k in ("solidFill", "gradFill")) or (ln_ is not None and child(ln_, "solidFill") is not None)):
                return
            bb = self._box(sp, off, scale)
            if bb:
                self.__dict__.setdefault("_empties", []).append(bb)
        except Exception:  # noqa: BLE001
            pass

    def _tbl_over(self, items):
        out = list(items)
        for it in items:
            bb, kind, bl = it
            if kind != "text" or not bb or bb[2] <= 0 or bb[3] <= 0 or not bl or any(b.get("t") != "p" for b in bl):
                continue
            if not any((b.get("text") or "").strip() for b in bl):
                continue
            for tit in items:
                tb_ = self._idget(self._tblgeo, tit[2][0]) if tit[1] == "table" and tit[2] else None
                if not tb_:
                    continue
                fb, gc, rh = tb_
                sx, sy = fb[2] / sum(gc), fb[3] / sum(rh)
                xs, ys = [fb[0]], [fb[1]]
                for w in gc:
                    xs.append(xs[-1] + w * sx)
                for h in rh:
                    ys.append(ys[-1] + h * sy)
                area = bb[2] * bb[3]
                hit = None
                for row in tit[2][0]["rows"]:
                    for c in row:
                        c0, c1 = c["c"], min(c["c"] + c["cs"], len(gc))
                        r0, r1 = c["r"], min(c["r"] + c["rs"], len(rh))
                        if c0 >= len(gc) or r0 >= len(rh):
                            continue
                        ix = min(bb[0] + bb[2], xs[c1]) - max(bb[0], xs[c0])
                        iy = min(bb[1] + bb[3], ys[r1]) - max(bb[1], ys[r0])
                        if ix > 0 and iy > 0 and ix * iy >= 0.8 * area:
                            hit = c
                if hit is not None and not any(k.get("t") != "p" or (k.get("text") or "").strip() for k in hit["kids"]):
                    from ..trace import fire
                    fire("s-tblover", "cell")
                    hit["kids"] = [dict(b) for b in bl]
                    out.remove(it)
                    break
        return out

    def _inherited_pics(self, part):
        cache = self.__dict__.setdefault("_inh_cache", {})
        if part not in cache:
            root = parse_xml(self.z.read(part))
            prels = rels(self.z, part)
            out = []
            full = 0.9 * (self.W * EMU) * (self.H * EMU)
            for sp in desc(root, "spTree").iter() if desc(root, "spTree") is not None else []:
                if not isinstance(sp.tag, str) or ln(sp) != "pic" or desc(sp, "ph") is not None:
                    continue
                bb = self._box(sp, (0, 0), (1.0, 1.0))
                if bb and bb[2] * bb[3] >= full:
                    continue
                if bb and bb[2] * bb[3] < 0.001 * (self.W * EMU) * (self.H * EMU):
                    continue
                blip = desc(sp, "blip")
                src = prels.get(rid(blip, "embed"), ("", "", False))[0] if blip is not None else None
                cnv = desc(sp, "cNvPr")
                out.append((bb, "figure", [{"t": "figure", "kind": "image", "alt": (attr(cnv, "descr") or "").strip(),
                                            "src": src or None, "inherited": True}]))
            cache[part] = (out, attr(root, "showMasterSp") not in ("0", "false"))
        return [(bb, k, [dict(b) for b in bl]) for bb, k, bl in cache[part][0]], cache[part][1]

    def _foot_sig(self, bb, kind, bl):
        if kind != "text" or not bb or len(bl) != 1 or bl[0].get("t") != "p" or bl[0].get("list"):
            return None
        if len(bl[0].get("text", "")) > 60 or bb[1] < 0.91 * self.H * EMU:
            return None
        return tuple(round(v / (d * EMU) * 100) for v, d in ((bb[0], self.W), (bb[1], self.H), (bb[2], self.W)))

    def _cap_chrome(self, its):
        from .. import chromecap as _cc
        for bb, kind, bl in its:
            if not bb:
                continue
            kd = "header" if (bb[1] + bb[3] / 2) < self.H * EMU / 2 else "footer"
            for b in bl:
                if b.get("t") == "p":
                    _cc.add(kd, b.get("text", ""))

    def _rep_sig(self, bb, kind, bl):
        _hcv = _structure_hconv
        _r2 = _hcv(None, "repband2")
        if kind != "text" or not bb or not (1 <= len(bl) <= (3 if _r2 else 1)):
            return None
        if any(b.get("t") != "p" or b.get("list") or b.get("outline") for b in bl):
            return None
        tx = " ".join(" ".join(b.get("text", "").split()) for b in bl).strip()
        if not (3 <= len(tx) <= (400 if _r2 else 90)):
            return None
        _tb, _bb = (0.2, 0.8) if _r2 else (0.15, 0.85)
        if bb[3] <= 0.2 * self.H * EMU and (bb[1] + bb[3] <= _tb * self.H * EMU or bb[1] >= _bb * self.H * EMU):
            return tx.lower()
        return None

    def _read(self):
        blocks = []
        _sz = []
        self._pre, self._ftr_cnt = True, {}
        band = {}
        _few = [] if _structure_hconv(None, "footfew") else None
        for part in self.slides:
            _, its = self._slide_items(part)
            if _few is not None:
                _few.append(its)
            for sg in {sig for sig in (self._foot_sig(bb, kind, bl) for bb, kind, bl in its) if sig}:
                band[sg] = band.get(sg, 0) + 1
            _sz += [(b["style"].get("size", 0), len(b.get("text", ""))) for _, kind, bl in its if kind == "text"
                    for b in bl if b["t"] == "p" and b.get("style")]
        _sz.sort()
        tot, acc, self._deck_ref = sum(n for _, n in _sz), 0, 0
        for size, n in _sz:
            acc += n
            if acc * 2 >= tot:
                self._deck_ref = size
                break
        self._pre = False
        nsl = len(self.slides)
        _hcv = _structure_hconv
        hconv_ = _hcv
        _fr = 0.4 if _hcv(None, "footlow") else 0.6
        foot = {sg[1] for sg, c in band.items() if nsl >= 3 and c >= max(3, _fr * nsl)}
        rep = set()
        if _hcv(None, "repband") and nsl >= 6:
            _rc = {}
            for part in self.slides:
                _, its = self._slide_items(part)
                for sg in {s for s in (self._rep_sig(*it) for it in its) if s}:
                    _rc[sg] = _rc.get(sg, 0) + 1
            rep = {s for s, c in _rc.items() if c >= max(5, 0.6 * nsl)}
        from .. import slidectx as _sx
        if _few is not None:
            _few = _sx.footers(_few, self.H * EMU)
        dates = self._typed_date() if _hcv(None, "pptxdate") else {}
        for k, part in enumerate(self.slides, 1):
            srels, items = self._slide_items(part)
            if self._row_top and _hcv(None, "cardcols"):
                items = self.order(items)
            _foot = []
            if _few is not None:
                _fd = _foot = [it for it in items if _sx.is_footer(it, k, self.H * EMU, _few)]
                if _fd:
                    self._cap_chrome(_fd)
                    items = [it for it in items if not any(it is z for z in _fd)]
                for it in items:
                    _sx.strip_field(it, self.H * EMU, _few)
            if foot:
                self._cap_chrome([it for it in items if self._foot_sig(*it) and self._foot_sig(*it)[1] in foot])
                items = [it for it in items if not (self._foot_sig(*it) and self._foot_sig(*it)[1] in foot)]
            _dropped = []
            if rep:
                _dropped = [it for it in items if self._rep_sig(*it) in rep]
                self._cap_chrome(_dropped)
                items = [it for it in items if self._rep_sig(*it) not in rep]
            items = self._grid_tables(items)
            _sx.number_boxes(items)
            self._cur_part = part
            for _, _, bl in items:
                if _ARROW.search((self._shp(bl) or {}).get("prst") or ""):
                    for b in bl:
                        b["_arrow"] = True
            if k == 1 and len(self.slides) >= 3 and _hcv(None, "context_marks"):
                self._mark_unseen(part, items)
            if _r6("glyphbul"):
                items = self._glyph_bullets(items)
            if not any(kind == "title" for _, kind, _ in items):
                self._subtitle_title(items, nsl)
            if not any(kind == "title" for _, kind, _ in items) and not any(b.get("slide_title") for _, _, bl in items for b in bl):
                self._implicit_title(items, _dropped if _hcv(None, "repband2") else (), _foot)
            self._cur_slide = k
            self._ph_labels(items)
            self._lead_labels(items)
            self._box_titles(items)
            self._tbl_labels(items)
            self._bold_labels2(items)
            self._lead_slide(items)
            items = self._card_labels(items, k)
            self._card_heads(items, k)
            self._card_groups(items, k)
            self._card_rowcol(items, k)
            self._step_nums(items, k)
            self._no_value_heads(items)
            self._no_diagram_labels(items)
            if _r6("stacklist"):
                self._stack_lists(items)
            for bb, kind, bl in items + dates.get(part, []) + self._fills(part, srels):
                for b in bl:
                    b["page"] = k
                    if bb:
                        x, y, w, h = [v / EMU for v in bb]
                        b["bbox"] = [round(x, 2), round(self.H - y - h, 2), round(x + w, 2), round(self.H - y, 2)]
                blocks.extend(bl)
            for rid, (tgt, typ, ext) in srels.items():
                if typ == "notesSlide" and tgt in self.names:
                    nr = parse_xml(self.z.read(tgt))
                    texts = []
                    for sp in nr.iter() if nr is not None else []:
                        if ln(sp) == "sp":
                            ph = desc(sp, "ph")
                            if ph is not None and attr(ph, "type") == "body":
                                texts.extend(" ".join(x.text or "" for x in p.iter("{*}t"))
                                             for p in sp.iter("{*}p"))
                    t = "\n".join(x for x in texts if x.strip())
                    if t:
                        self.notes.append({"page": k, "text": t})
        if hconv_(None, "repfig"):
            blocks = self._rep_figs(blocks, nsl)
        return blocks

    def _typed_date(self):
        found = []
        for part in self.slides:
            if b'"dt"' not in self.z.read(part):
                continue
            tree = desc(parse_xml(self.z.read(part)), "spTree")
            for sp in children(tree) if tree is not None else []:
                ph = desc(child(sp, "nvSpPr"), "ph") if ln(sp) == "sp" else None
                tb = child(sp, "txBody") if ph is not None and attr(ph, "type") == "dt" else None
                if tb is None or desc(tb, "fld") is not None:
                    continue
                cnv = desc(sp, "cNvPr")
                if cnv is not None and attr(cnv, "hidden", "0") in ("1", "true"):
                    continue
                text = _clean(" ".join("".join(x.text or "" for x in p.iter("{*}t")) for p in children(tb, "p"))).strip()
                if text:
                    found.append((part, text))
        if len(found) != 1:
            return {}
        part, text = found[0]
        blk = {"t": "p", "text": text, "role": "paragraph", "style": {"size": self._deck_ref or 12.0, "bold": False}, "links": None,
               "pinfo": {"left": 0, "align": ""}}
        return {part: [(None, "text", [blk])]}

    def _fills(self, part, srels):
        raw, out = self.z.read(part), []
        for fill in parse_xml(raw).iter("{*}blipFill") if re.search(rb"<(?!p:)(?:\w+:)?blipFill\b", raw) else []:
            above = [ln(a) for a in fill.iterancestors()]
            if above[0] not in ("spPr", "bgPr", "tcPr") or "Fallback" in above:
                continue
            blip, sp = desc(fill, "blip"), next((a for a in fill.iterancestors() if ln(a) == "sp"), None)
            name = desc(sp, "cNvPr") if sp is not None else None
            src = srels.get(rid(blip, "embed"), ("", "", False))[0] if blip is not None else None
            if not src or name is not None and attr(name, "hidden", "0") in ("1", "true"):
                continue
            box = (0, 0, self.W * EMU, self.H * EMU) if above[0] == "bgPr" else self._box(sp, (0, 0), (1.0, 1.0)) if sp is not None and "grpSp" not in above else None
            out.append((box, "figure", [{"t": "figure", "kind": "image", "alt": (attr(name, "descr") or "").strip() if name is not None else "", "src": src}]))
        return out

    def _rep_figs(self, blocks, nsl):
        pages = {}
        for b in blocks:
            if b.get("t") == "figure" and b.get("kind") == "image" and b.get("src"):
                pages.setdefault(b["src"], set()).add(b.get("page"))
        from ..trace import fire
        run, again = {s for s, pg in pages.items() if len(pg) >= max(4, 0.5 * nsl)}, set()
        area = self.W * self.H
        out = []
        read = figvlm.media.get() is not None and _structure_hconv(None, "repfigread")
        for b in blocks:
            if b.get("t") == "figure" and b.get("kind") == "image":
                bb = b.get("bbox")
                tiny = bool(bb) and (bb[2] - bb[0]) * (bb[3] - bb[1]) < 0.01 * area
                if read and bb:
                    tiny = min(bb[2] - bb[0], bb[3] - bb[1]) < figvlm.LINE
                    if b.get("src") in run and not tiny and (bb[2] - bb[0]) * (bb[3] - bb[1]) < 0.8 * area:
                        run.discard(b["src"])
                        again.add(b["src"])
                        out.append(b)
                        continue
                if b.get("src") in run or b.get("src") in again or tiny:
                    fire("s-repfig", b.get("src") or "")
                    if b.get("src") in run or b.get("src") in again or not mark_small():
                        continue
                    b["minor"] = True
            out.append(b)
        return out

    def meta(self):
        out = {"title": None, "author": None, "creation date": None, "modification date": None}
        if "docProps/core.xml" in self.names:
            r = parse_xml(self.z.read("docProps/core.xml"))
            for c in r if r is not None else []:
                n = ln(c)
                if n == "title" and c.text:
                    out["title"] = c.text.strip()
                elif n == "creator" and c.text:
                    out["author"] = c.text.strip()
        return out


def read(path):
    r = PptxReader(path)
    blocks = r.read()
    return {"blocks": blocks, "meta": r.meta(), "n_pages": max(1, len(r.slides)), "page_wh": (r.W, r.H),
            "comments": r.comments, "warnings": r.warnings, "notes": r.notes, "cfg": {"implicit_headings": False,
                                                                                       "slides": True}}


def _rs_install():
    from .. import _nat
    from .. import chromecap as _cc
    from .. import trace as _tr
    rs = _nat.rs
    if rs is None or "pptx" in _nat.RS_OFF or not hasattr(rs, "pptx_install"):
        return
    if (_structure_hconv(None, "slideedge") or _structure_hconv(None, "slidetile")) and not getattr(rs, "slide_rs", 0):
        return
    try:
        rs.pptx_install(PptxReader, (_structure_hconv, _r6, _tr, _cc, _LEGACY_PPT, __name__.rpartition(".")[0] + ".ooxml_chart", __name__.partition(".")[0]))
    except Exception:  # noqa: BLE001
        pass


_rs_install()
