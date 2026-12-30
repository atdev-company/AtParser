"""Reads binary Word files and builds the equivalent OOXML package."""
import bisect
import copy
import io
import os
import re
import struct
import tempfile
import zipfile
from xml.sax.saxutils import escape as _esc

from .doc_cfb import Unsupported
from . import doc_escher, doc_mtef, doc_ms
from .doc_ms import parse_sprms

_U16 = struct.Struct("<H").unpack_from
_I16 = struct.Struct("<h").unpack_from
_U32 = struct.Struct("<I").unpack_from

W_NS = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
R_NS = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
NSDECL = ('xmlns:w="%s" xmlns:r="%s" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math" xmlns:v="urn:schemas-microsoft-com:vml" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" '
          'xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture" '
          'xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape"' % (W_NS, R_NS))
_PBCH = re.compile("[\x0c\x0e]")
_TERM = re.compile("[\r\x07\x0c]")
_CTRL = re.compile("[\x00-\x08\x0a-\x1f\ufffe\uffff\ud800-\udfff]|\t")
_HYP = re.compile(r'\s*HYPERLINK\s+(?:"([^"]+)"|([^\s\\"][^\s"]*))?(?:.*?\\l\s+"([^"]*)")?', re.I)
_ASIAN = "\u1100-\u11ff\u2e80-\u303f\u3040-\u30ff\u3100-\u318f\u31a0-\u9fff\ua960-\ua97f\uac00-\ud7ff\uf900-\ufaff\uff00-\uffef\U00020000-\U0003ffff"
_CPLX = "\u0590-\u08ff\u0e00-\u0e7f"
_WS = " \u00a0\u3000"
_SCRIPT_RUNS = re.compile("[%(w)s]*[%(a)s](?:[%(a)s%(w)s])*|[%(w)s]*[%(c)s](?:[%(c)s%(w)s])*|[%(w)s]*[^%(a)s%(c)s%(w)s](?:[^%(a)s%(c)s])*"
                          % {"a": _ASIAN, "c": _CPLX, "w": _WS})
_NONLATIN = re.compile("[%s%s]" % (_ASIAN, _CPLX))


def script_pieces(t):
    if not t:
        return []
    if _NONLATIN.search(t) is None:
        return [t]
    out = _SCRIPT_RUNS.findall(t)
    return out if "".join(out) == t else [t]


STAT = {}
_EDGE_TOL = 12
_PUA = re.compile("[\uf020-\uf0ff]")
_BARE_URL = re.compile(r"^[A-Za-z][A-Za-z0-9+.-]*://[^/?#]+$")
_URL_MONIKER = bytes.fromhex("e0c9ea79f9bace118c8200aa004ba90b")
_BAD_XML = re.compile("[\x00-\x08\x0b\x0c\x0e-\x1f￾￿\ud800-\udfff]")


def _x(s):
    return _esc(s, {'"': "&quot;"})


IGNORE_C = {0x4A57, 0x486D, 0x486E, 0x4873, 0x4874, 0x484B, 0x4888, 0x4889, 0x6815, 0x6816, 0x0868, 0x2A3E, 0x2A0C, 0x0837,
            0x2A53, 0x0838, 0x0839, 0x0854, 0x4A61, 0x085C, 0x085D, 0x2A34, 0x8840, 0x2859, 0x2A0F, 0x0875, 0x4852, 0x4A62,
            0x0840, 0x0841, 0x2A3F, 0x6865, 0x485F, 0x286F, 0x4866, 0xCA71, 0xCA72, 0x0855, 0x6A03, 0x6816, 0x6815}
IGNORE_P = {0x2405, 0x2406, 0x240C, 0x2431, 0x242A, 0x2433, 0x2434, 0x2435, 0x2436, 0x2437, 0x2438, 0x4439, 0x246D, 0xA413,
            0xA414, 0x6412, 0x6467, 0xC60D, 0xC615, 0x6424, 0x6425, 0x6426, 0x6427, 0xC64E, 0xC64F, 0xC650, 0xC651, 0x6428,
            0xC652, 0x6629, 0xC653, 0x442D, 0xC64D, 0x2448, 0x2447, 0xC66C}


STI_NAMES = ["Normal"] + ["heading %d" % i for i in range(1, 10)] + ["index %d" % i for i in range(1, 10)] + \
    ["toc %d" % i for i in range(1, 10)] + ["Normal Indent", "footnote text", "annotation text", "header", "footer", "index heading",
    "caption", "table of figures", "envelope address", "envelope return", "footnote reference", "annotation reference", "line number",
    "page number", "endnote reference", "endnote text", "table of authorities", "macro", "toa heading", "List", "List Bullet",
    "List Number", "List 2", "List 3", "List 4", "List 5", "List Bullet 2", "List Bullet 3", "List Bullet 4", "List Bullet 5",
    "List Number 2", "List Number 3", "List Number 4", "List Number 5", "Title", "Closing", "Signature", "Default Paragraph Font",
    "Body Text", "Body Text Indent", "List Continue", "List Continue 2", "List Continue 3", "List Continue 4", "List Continue 5",
    "Message Header", "Subtitle", "Salutation", "Date", "Body Text First Indent", "Body Text First Indent 2", "Note Heading",
    "Body Text 2", "Body Text 3", "Body Text Indent 2", "Body Text Indent 3", "Block Text", "Hyperlink", "FollowedHyperlink",
    "Strong", "Emphasis", "Document Map", "Plain Text", "E-mail Signature"]


ICO = {0: "000000", 1: "000000", 2: "0000FF", 3: "00FFFF", 4: "00FF00", 5: "FF00FF", 6: "FF0000", 7: "FFFF00", 8: "FFFFFF",
       9: "000080", 10: "008080", 11: "008000", 12: "800080", 13: "800000", 14: "808000", 15: "808080", 16: "C0C0C0"}
BOOLS = ("b", "i", "caps", "smallcaps", "vanish")


class Props:
    __slots__ = ("b", "i", "caps", "smallcaps", "vanish", "sz", "color", "f0", "f1", "f2", "fbi", "iss", "pos", "istd",
                 "spec", "data", "ole2", "picloc", "sym", "rdel", "fldvan", "obj")

    def __init__(self):
        for k in self.__slots__:
            setattr(self, k, None)


def _toggle(val, base):
    if val == 0:
        return False
    if val == 1:
        return True
    if val == 0x80:
        return base
    if val == 0x81:
        return not base
    raise Unsupported("toggle value %x" % val)


def char_props(grpprl, base=None, bld=None, direct=False):
    p = Props()
    base = base or {}
    sprms = parse_sprms(grpprl)
    if bld is not None:
        for op, v in sprms:
            if op == 0x4A30:
                cs = _U16(v, 0)[0]
                if cs in bld.sty and bld.sty[cs].kind == 2:
                    base = dict(base)
                    base.update(bld.eff_bools(cs))
    for op, v in sprms:
        if op == 0x0835:
            p.b = _toggle(v[0], base.get("b", False))
        elif op == 0x0836:
            p.i = _toggle(v[0], base.get("i", False))
        elif op == 0x083B:
            p.caps = _toggle(v[0], base.get("caps", False))
        elif op == 0x083A:
            p.smallcaps = _toggle(v[0], base.get("smallcaps", False))
        elif op == 0x083C:
            p.vanish = _toggle(v[0], base.get("vanish", False))
        elif op == 0x4A43:
            p.sz = _U16(v, 0)[0]
        elif op == 0x2A42:
            p.color = ("ico", v[0])
        elif op == 0x6870:
            c = struct.unpack("<4B", v)
            if c[3] != 0xFF:
                p.color = ("rgb", "%02X%02X%02X" % c[:3])
        elif op == 0x4A4F:
            p.f0 = _U16(v, 0)[0]
        elif op == 0x4A51:
            p.f2 = _U16(v, 0)[0]
        elif op == 0x4A50:
            p.f1 = _U16(v, 0)[0]
        elif op == 0x4A5E:
            p.fbi = _U16(v, 0)[0]
        elif op == 0x2A48:
            if v[0] not in (0, 1, 2):
                raise Unsupported("iss")
            p.iss = v[0]
        elif op == 0x4845:
            p.pos = _I16(v, 0)[0]
        elif op == 0x4A30:
            p.istd = _U16(v, 0)[0]
        elif op == 0x0855:
            p.spec = bool(v[0] & 1)
        elif op == 0x0806:
            p.data = bool(v[0] & 1)
        elif op == 0x080A:
            p.ole2 = bool(v[0] & 1)
        elif op == 0x0856:
            p.obj = bool(v[0] & 1)
        elif op == 0x6A03:
            p.picloc = _U32(v, 0)[0]
        elif op == 0x6A09:
            p.sym = (_U16(v, 0)[0], _U16(v, 2)[0])
        elif op == 0x0800:
            p.rdel = bool(v[0] & 1)
        elif op == 0x0802:
            p.fldvan = bool(v[0] & 1)
        else:
            pass
    return p


def _color_val(c):
    if c is None:
        return None
    if c[0] == "auto":
        return "auto"
    if c[0] == "rgb":
        return c[1]
    return ICO.get(c[1], "auto") if c[1] <= 16 else "auto"


IGNORE_S = {0x9021, 0x9022, 0x9023, 0x9024, 0xB025, 0xB017, 0xB018, 0x5007, 0x900C, 0x3005, 0x3009, 0x5033, 0x3228, 0x3006,
            0x5032, 0x3011, 0x7030, 0xB02A, 0x3000, 0x3001, 0x3002, 0x3003, 0x3004, 0x500B, 0x5008, 0x5009, 0x3007, 0x3008,
            0xB00F, 0x3012, 0x9031, 0x5015, 0x303E, 0x3228, 0x5042, 0x7044, 0x702C, 0x702D, 0x702E, 0xB021, 0xB022, 0x703A, 0x303C, 0x5026, 0x501C, 0x522F, 0x3014, 0xD202, 0x702B, 0x303B, 0x300E, 0x3013, 0x5040}


_PAGE_STYLE_SPRMS = {0xB01F, 0xB020, 0x301D}
_DIGITS = re.compile(r"\d+")
_PAPERS = ((16838, 23811), (8391, 11906), (5940, 8391), (12240, 15840), (12240, 20160), (10440, 15120), (10318, 14570), (9979, 14173))


def _snap_page(w, h):
    for sw, sh in ((11906, 16838), (16838, 11906)):
        if abs(w - sw) <= 20 and abs(h - sh) <= 25:
            return sw, sh
    for pw, ph in _PAPERS:
        for sw, sh in ((pw, ph), (ph, pw)):
            if abs(w - sw) <= 16 and abs(h - sh) <= 14:
                return sw, sh
    return w, h


_SHADE_PCT = {2: 5, 3: 10, 4: 20, 5: 25, 6: 30, 7: 40, 8: 50, 9: 60, 10: 70, 11: 75, 12: 80, 13: 90}


def _shade(cf, cb, ipat):
    def rgb(c):
        return None if c[3] == 0xFF else tuple(c[:3])
    fore, back = rgb(cf), rgb(cb)
    if ipat == 0xFFFF or ipat == 0x0000:
        return "%02X%02X%02X" % back if back else None
    if ipat == 1:
        return "%02X%02X%02X" % fore if fore else None
    pct = _SHADE_PCT.get(ipat, 50 if ipat < 0x40 else None)
    if pct is None:
        return "%02X%02X%02X" % back if back else None
    f = fore or (0, 0, 0)
    b = back or (255, 255, 255)
    return "%02X%02X%02X" % tuple(int(round(f[i] * pct / 100.0 + b[i] * (100 - pct) / 100.0)) for i in range(3))


class _All:
    def __contains__(self, x):
        return True


_DEVIGN = _All() if os.environ.get("ATPARSER_DOC_DEVIGN") == "all" else \
    {int(x, 16) for x in os.environ.get("ATPARSER_DOC_DEVIGN", "").split(",") if x}


NAMED_STI = set(range(0, 10)) | set(range(19, 28)) | {31, 32, 43, 66, 67, 74}
LO_COLLIDE = {"body text", "default paragraph font", "header and footer", "heading", "index", "list", "normal", "table contents",
              "table heading", "caption", "footer", "header", "text body", "standard", "title", "subtitle", "footnote", "endnote",
              "table", "text", "frame contents", "quotations", "preformatted text", "horizontal line", "first line indent",
              "hanging indent", "text body indent", "list heading", "list contents", "signature", "addressee", "sender",
              "marginalia", "drawing", "illustration", "contents heading", "user index heading", "numbering 1", "bullet",
              "text body first line indent", "text body indent", "table heading", "lines", "footnote text", "endnote text",
              "page number", "line number", "hyperlink", "followedhyperlink", "strong", "emphasis", "internet link",
              "visited internet link", "source text", "example", "citation", "teletype", "definition", "emphasis",
              "strong emphasis", "footnote anchor", "endnote anchor", "character style", "no list", "default style",
              "default", "list bullet", "list number", "label", "envelope address", "envelope return", "salutation",
              "closing", "date", "message header", "note heading", "block text", "macro text", "toc heading",
              "index heading", "annotation text", "annotation reference", "comment text", "table of figures", "balloon text"}


IGNORE_T = {0x3403, 0x3466, 0x3615, 0xD609, 0xD670, 0xD634, 0xD62F, 0x9407, 0xF614, 0xF617, 0xF618, 0xF661, 0x9601,
            0x9602, 0x740A, 0x7479, 0x646B, 0xD61A, 0xD61B, 0xD61C, 0xD61D}


SEEN = set()


def _dev(op):
    if op in _DEVIGN:
        SEEN.add(op)
        return True
    return False


_ODD_CHARS = set("\u00ad\u2011\u2028\u2029\u200b\u200c\u200d\u200e\u200f\u202a\u202b\u202c\u202d\u202e\u2060\ufeff\u2066\u2067\u2068\u2069") \
    | {chr(c) for c in range(0x7f, 0xa0)} | {chr(c) for c in range(0xf000, 0xf900)}


class Para:
    __slots__ = ("cp0", "cp1", "term", "istd", "sprms", "intable", "ttp", "itap", "icell", "ittp", "pbb")


def _header_pictures():
    from . import docx
    return docx._all_pictures()


class Story:
    __slots__ = ("kind", "fstack", "draw")

    def __init__(self, kind):
        self.kind = kind
        self.fstack = []
        self.draw = kind != "hdr" or _header_pictures()


class Builder:
    def __init__(self, doc):
        self.d = doc
        self.warnings = []
        self._pcs0 = [p[0] for p in doc.pieces]
        self.sty = {s.istd: s for s in doc.styles if s is not None}
        self._ids = {}
        self._eff = {}
        self._flat = {}
        self._istd = 0
        self._cp_cache = {}
        self.outline_num = False
        self.used = set()
        self._numids, self._numxml, self._nlevels, self._lists_parsed, self._lvleft = {}, [], {}, False, {}
        self._rid = 1
        self.rels = []
        self.media = {}
        self.nmedia = self.ndraw = 0
        self._dgg = None
        self.notes = {"ftn": [], "edn": []}
        self.comments = []
        self.sect_xml = []
        self.refcps = set(doc.fnd_ref[:-1]) | set(doc.edn_ref[:-1])

    def fc_of(self, cp):
        i = bisect.bisect_right(self._pcs0, cp) - 1
        c0, c1, fc, w = self.d.pieces[i]
        return fc + (cp - c0) * (2 if w else 1)

    def papx_at(self, cp):
        d = self.d
        fc = self.fc_of(cp)
        i = bisect.bisect_right(d.papx_fc, fc) - 1
        istd, g = 0, b""
        if i >= 0:
            r = d.papx[i]
            if fc < r[1]:
                istd, g = r[2], r[3]
        extra = d.pprc[bisect.bisect_right(self._pcs0, cp) - 1]
        if extra:
            g = g + extra
            for op, v in parse_sprms(extra):
                if op == 0x4600:
                    istd = _U16(v, 0)[0]
        return istd, g

    def chpx_runs(self, cp0, cp1):
        d = self.d
        out = []
        cp = cp0
        while cp < cp1:
            i = bisect.bisect_right(self._pcs0, cp) - 1
            c0, c1, fc0, w = d.pieces[i]
            extra = d.pprc[i]
            ce = min(cp1, c1)
            cw = 2 if w else 1
            fc = fc0 + (cp - c0) * cw
            while cp < ce:
                j = bisect.bisect_right(d.chpx_fc, fc) - 1
                if j >= 0 and fc < d.chpx[j][1]:
                    r = d.chpx[j]
                    fcend, g = r[1], r[2]
                else:
                    fcend = d.chpx[j + 1][0] if j + 1 < len(d.chpx) else fc + (ce - cp) * cw
                    g = b""
                if extra:
                    g = g + extra
                n = min(ce - cp, max(1, -(-(fcend - fc) // cw)))
                if n <= 0:
                    raise Unsupported("character positions outside the pieces")
                out.append((cp, cp + n, g))
                cp += n
                fc += n * cw
        return out

    def lo_name(self, s):
        if s.sti in NAMED_STI:
            return STI_NAMES[s.sti]
        if s.sti == 62:
            if any(x is not None and x is not s and x.name.strip().lower() == "heading" for x in self.d.styles):
                return "Title"
            return "Heading"
        return s.name.strip() or "Style%d" % s.istd

    def style_id(self, istd):
        self.used.add(istd)
        if istd in self._ids:
            return self._ids[istd]
        s = self.sty.get(istd)
        if s is None:
            raise Unsupported("unknown style %s" % istd)
        self._ids[istd] = "S%d" % istd
        return self._ids[istd]

    def eff_bools(self, istd, seen=()):
        if istd in self._eff:
            return self._eff[istd]
        s = self.sty.get(istd)
        if s is None or istd in seen:
            return {}
        base = {}
        if s.base != 0xFFF:
            base = dict(self.eff_bools(s.base, seen + (istd,)))
        pr = char_props(s.chpx, base)
        for k in BOOLS:
            v = getattr(pr, k)
            if v is not None:
                base[k] = v
        self._eff[istd] = base
        return base

    _FLAT = ("b", "i", "caps", "smallcaps", "vanish", "sz", "color", "f0", "f1", "f2", "fbi", "iss", "pos")

    def flat_props(self, istd):
        c = self._flat.get(istd)
        if c is not None:
            return c
        chain = []
        i = istd
        seen = set()
        while i in self.sty and i not in seen:
            seen.add(i)
            chain.append(self.sty[i])
            i = self.sty[i].base if self.sty[i].base != 0xFFF else -1
        acc = Props()
        ftc = self.d.stshi["ftc"]
        acc.sz = 20
        acc.f0, acc.f1, acc.fbi = ftc[0], ftc[1], ftc[3]
        base = {}
        for st in reversed(chain):
            pr = char_props(st.chpx, base)
            for k in BOOLS:
                v = getattr(pr, k)
                if v is not None:
                    base[k] = v
            for k in self._FLAT:
                v = getattr(pr, k)
                if v is not None:
                    setattr(acc, k, v)
            if pr.f2 is not None and pr.f0 is None:
                acc.f0 = None
        self._flat[istd] = acc
        return acc

    def overlay(self, flat, pr):
        q = copy.copy(pr)
        for k in self._FLAT:
            if getattr(q, k) is None:
                setattr(q, k, getattr(flat, k))
        return q

    def fontname(self, ftc):
        if ftc is None:
            return None
        if ftc >= len(self.d.ffn):
            raise Unsupported("font index")
        main, alt, chs, _p, _w = self.d.ffn[ftc]
        return main + (";" + alt if alt else "")

    def rpr_xml(self, p):
        o = []
        if p.istd is not None:
            o.append('<w:rStyle w:val="%s"/>' % self.style_id(p.istd))
        fa = []
        lat = p.f2 if p.f2 is not None else p.f0
        if p.f0 is not None and p.f2 is not None and p.f0 != p.f2:
            lat = p.f2
        if lat is not None:
            n = self.fontname(lat)
            fa.append('w:ascii="%s" w:hAnsi="%s"' % (_x(n), _x(n)))
        if p.f1 is not None:
            fa.append('w:eastAsia="%s"' % _x(self.fontname(p.f1)))
        if p.fbi is not None:
            fa.append('w:cs="%s"' % _x(self.fontname(p.fbi)))
        if fa:
            o.append("<w:rFonts %s/>" % " ".join(fa))
        for k, tag in (("b", "b"), ("i", "i"), ("caps", "caps"), ("smallcaps", "smallCaps"), ("vanish", "vanish")):
            v = getattr(p, k)
            if v is not None:
                o.append("<w:%s/>" % tag if v else '<w:%s w:val="false"/>' % tag)
        c = _color_val(p.color)
        if c is not None:
            o.append('<w:color w:val="%s"/>' % c)
        if p.sz is not None:
            o.append('<w:sz w:val="%d"/>' % p.sz)
        if p.iss:
            o.append('<w:vertAlign w:val="%s"/>' % ("superscript" if p.iss == 1 else "subscript"))
        elif p.iss == 0:
            pass
        if p.pos is not None:
            o.append('<w:position w:val="%d"/>' % p.pos)
        return "".join(o)

    def styles_xml(self):
        out = ['<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<w:styles xmlns:w="%s">' % W_NS,
               '<w:docDefaults><w:rPrDefault><w:rPr><w:rFonts w:ascii="Liberation Serif" w:hAnsi="Liberation Serif" '
               'w:eastAsia="Noto Serif CJK SC" w:cs="Noto Sans"/><w:sz w:val="24"/><w:szCs w:val="24"/></w:rPr></w:rPrDefault>'
               '</w:docDefaults>']
        need = set()
        stack = list(self.used)
        while stack:
            i = stack.pop()
            if i in need or i not in self.sty:
                continue
            need.add(i)
            if self.sty[i].base != 0xFFF:
                stack.append(self.sty[i].base)
        for istd in sorted(need):
            s = self.sty[istd]
            if s.kind not in (1, 2):
                raise Unsupported("style kind")
            typ = "paragraph" if s.kind == 1 else "character"
            x = ['<w:style w:type="%s" w:styleId="%s"><w:name w:val="%s"/>' % (typ, self.style_id(istd), _x(self.lo_name(s)))]
            flat = 19 <= s.sti <= 27 and s.kind == 1
            if s.base != 0xFFF and s.base in self.sty and not flat:
                x.append('<w:basedOn w:val="S%d"/>' % s.base)
            if s.kind == 1 and not flat:
                ppr = self.style_ppr(s)
                if ppr:
                    x.append("<w:pPr>%s</w:pPr>" % ppr)
            base = self.eff_bools(s.base) if s.base != 0xFFF else {}
            pr = char_props(s.chpx, base)
            if flat:
                pr = self.overlay(self.flat_props(s.istd), pr)
            if s.kind == 1 and s.base == 0xFFF:
                if pr.sz is None:
                    pr.sz = 20
                ftc = self.d.stshi["ftc"]
                if pr.f0 is None and pr.f2 is None:
                    pr.f0 = ftc[0]
                if pr.f1 is None:
                    pr.f1 = ftc[1]
                if pr.fbi is None:
                    pr.fbi = ftc[3]
            x.append("<w:rPr>%s</w:rPr>" % self.rpr_xml(pr))
            x.append("</w:style>")
            out.append("".join(x))
        out.append("</w:styles>")
        return "".join(out)

    def style_ppr(self, s):
        o = []
        for op, v in parse_sprms(s.papx):
            if op == 0x2640:
                if v[0] < 9:
                    o.append('<w:numPr><w:ilvl w:val="%d"/><w:numId w:val="1"/></w:numPr><w:outlineLvl w:val="%d"/>' % (v[0], v[0]))
                    self.outline_num = True
        return "".join(o)

    NFC = {0: "decimal", 1: "upperRoman", 2: "lowerRoman", 3: "upperLetter", 4: "lowerLetter", 10: "ideographDigital",
           18: "decimalEnclosedCircle", 22: "decimalZero", 23: "bullet", 24: "ganada", 25: "chosung", 40: "koreanDigital",
           41: "koreanCounting", 42: "koreanLegal", 43: "koreanDigital2", 255: "none"}

    def numid(self, ilfo):
        if ilfo in self._numids:
            return self._numids[ilfo]
        d = self.d
        if not self._lists_parsed:
            doc_ms.parse_lists(d)
            self._lists_parsed = True
        if ilfo < 1 or ilfo > len(d.lfo):
            self._numids[ilfo] = None
            return None
        lsid, ov = d.lfo[ilfo - 1]
        lv = d.lst.get(lsid)
        if lv is None:
            self._numids[ilfo] = None
            return None
        lv = [dict(L) for L in lv]
        for ilvl, sa, lvl in ov:
            if ilvl < len(lv):
                if lvl is not None:
                    lv[ilvl] = dict(lvl)
                elif sa is not None:
                    lv[ilvl]["start"] = sa
        nid = len([v for v in self._numids.values() if v]) + 2
        x = []
        for i, L in enumerate(lv):
            fmt = self.NFC.get(L["nfc"], "decimal")
            xst = L["xst"]
            if fmt == "bullet":
                txt = xst[:1] or "\u2022"
            else:
                txt = "".join("%%%d" % (ord(c) + 1) if ord(c) < 9 else c for c in xst)
            txt = _BAD_XML.sub("", txt)
            x.append('<w:lvl w:ilvl="%d"><w:start w:val="%d"/><w:numFmt w:val="%s"/><w:lvlText w:val="%s"/><w:lvlJc w:val="left"/></w:lvl>'
                     % (i, L["start"], fmt, _x(txt)))
        self._numids[ilfo] = nid
        self._numxml.append('<w:abstractNum w:abstractNumId="%d">%s</w:abstractNum><w:num w:numId="%d"><w:abstractNumId w:val="%d"/></w:num>'
                            % (nid, "".join(x), nid, nid))
        self._nlevels[nid] = len(lv)
        self._lvleft[nid] = []
        for L in lv:
            left = 0
            for op, v in parse_sprms(L["papx"]):
                if op == 0x840F and left == 0:
                    left = _I16(v, 0)[0]
                elif op == 0x845E:
                    left = _I16(v, 0)[0]
            self._lvleft[nid].append(left)
        return nid

    def style_left(self, istd):
        seen = set()
        while istd in self.sty and istd not in seen:
            seen.add(istd)
            st = self.sty[istd]
            v = None
            for op, x in parse_sprms(st.papx):
                if op == 0x840F and v is None:
                    v = _I16(x, 0)[0]
                elif op == 0x845E:
                    v = _I16(x, 0)[0]
            if v is not None:
                return v
            istd = st.base if st.base != 0xFFF else -1
        return None

    def para_list(self, p):
        ilfo = ilvl = None
        for op, v in p.sprms:
            if op == 0x460B:
                ilfo = _U16(v, 0)[0]
            elif op == 0x260A:
                ilvl = v[0]
        if ilfo is None or ilvl is None:
            seen = set()
            i = p.istd
            while i in self.sty and i not in seen:
                seen.add(i)
                st = self.sty[i]
                for op, v in parse_sprms(st.papx):
                    if op == 0x460B and ilfo is None:
                        ilfo = _U16(v, 0)[0]
                    elif op == 0x260A and ilvl is None:
                        ilvl = v[0]
                i = st.base if st.base != 0xFFF else -1
        if not ilfo:
            return None
        if ilfo >= 0xF000:
            return None
        return ilfo, (ilvl or 0)

    def paragraphs(self, cp0, cp1, secends=()):
        txt = self.d.text
        out = []
        cp = cp0
        if cp1 > len(txt) or cp0 < 0 or cp1 < cp0:
            raise Unsupported("story outside the text")
        while cp < cp1:
            pos = cp
            e = -1
            while True:
                m = _TERM.search(txt, pos, cp1)
                if m is None:
                    break
                if txt[m.start()] == "\x0c" and (m.start() + 1) not in secends:
                    pos = m.end()
                    continue
                e = m.start()
                break
            p = Para()
            if e < 0:
                e = cp1 - 1 if cp1 - 1 > cp else cp
                p.cp0, p.cp1, p.term = cp, cp1, ""
                nxt = cp1
            else:
                p.cp0, p.cp1, p.term = cp, e, txt[e]
                nxt = e + 1
            p.istd, g = self.papx_at(e)
            p.sprms = parse_sprms(g)
            if any(op == 0x6646 for op, v in p.sprms):
                sp2 = []
                for op, v in p.sprms:
                    if op == 0x6646:
                        off = _U32(v, 0)[0]
                        dd = self.d.data
                        if dd is None or off + 2 > len(dd):
                            raise Unsupported("huge PAPX outside the Data stream")
                        cb = _U16(dd, off)[0]
                        if off + 2 + cb > len(dd):
                            raise Unsupported("huge PAPX outside the Data stream")
                        sp2.extend(parse_sprms(dd, off + 2, off + 2 + cb))
                    else:
                        sp2.append((op, v))
                p.sprms = sp2
            p.intable = p.ttp = p.icell = p.ittp = p.pbb = False
            p.itap = 0
            for op, v in p.sprms:
                if op == 0x2416:
                    p.intable = bool(v[0])
                elif op == 0x2417:
                    p.ttp = bool(v[0])
                elif op == 0x6649:
                    p.itap = _U32(v, 0)[0]
                elif op == 0x244B:
                    p.icell = bool(v[0])
                elif op == 0x244C:
                    p.ittp = bool(v[0])
                elif op == 0x2407:
                    p.pbb = bool(v[0])
            if p.intable and p.itap < 1:
                p.itap = 1
            if p.itap > 1:
                p.intable = True
            if not p.intable:
                p.itap = 0
            out.append(p)
            cp = nxt
        return out

    def para_xml(self, p, story):
        if p.istd not in self.sty or self.sty[p.istd].kind != 1:
            if 0 not in self.sty or self.sty[0].kind != 1:
                raise Unsupported("paragraph style %s" % p.istd)
            p.istd = 0
        if story.kind == "hdr" and not p.intable and any(op in (0x8418, 0x8419) for op, v in p.sprms):
            return ""
        boxed = story.kind == "shape"
        ppr = [] if boxed else ['<w:pStyle w:val="%s"/>' % self.style_id(p.istd)]
        if boxed:
            self.used.add(p.istd)
        dleft = None
        has_ind = False
        for op, v in p.sprms:
            if op in (0x845E, 0x840F, 0x840E, 0x845D, 0x8460, 0x8411):
                has_ind = True
            if op in (0x845E, 0x840F):
                dleft = _I16(v, 0)[0]
            elif op in (0x2461, 0x2403):
                if v[0] <= 3:
                    ppr.append('<w:jc w:val="%s"/>' % ("left", "center", "right", "both")[v[0]])
            elif op == 0x2640:
                if v[0] < 9 and not boxed:
                    ppr.append('<w:outlineLvl w:val="%d"/>' % v[0])
        lst = self.para_list(p) if story.kind != "atn" else None
        nid = None
        if lst is not None:
            nid = self.numid(lst[0])
            if nid is not None:
                lvl = min(lst[1], self._nlevels[nid] - 1)
                if not boxed:
                    ppr.append('<w:numPr><w:ilvl w:val="%d"/><w:numId w:val="%d"/></w:numPr>' % (lvl, nid))
                elif dleft is None:
                    has_ind = True
        if has_ind:
            if dleft is not None:
                ll = dleft
            elif nid is not None:
                ll = self._lvleft[nid][lvl]
            else:
                ll = 0
            ppr.append('<w:ind w:left="%d"/>' % ll)
        if p.term == "\x0c":
            ppr.append(self.sect_for(p.cp1 + 1))
        return "<w:p><w:pPr>%s</w:pPr>%s</w:p>" % ("".join(ppr), self.runs_xml(p, story))

    def runs_xml(self, p, story):
        self._istd = p.istd
        base = self.eff_bools(p.istd)
        items = []
        for f_ in story.fstack:
            if f_[0] == "res" and f_[2] == "url" and f_[5]:
                items.append(("", "X", '<w:fldChar w:fldCharType="begin"/>'))
                items.append(("", "X", f_[5]))
                items.append(("", "X", '<w:fldChar w:fldCharType="separate"/>'))
        for c0, c1, g in self.chpx_runs(p.cp0, p.cp1):
            pr = char_props(g, base, self, True)
            if pr.rdel:
                continue
            if story.kind == "shape":
                pr = self.overlay(self.flat_props(p.istd), pr)
            self.seg_xml(c0, self.d.text[c0:c1], pr, self.rpr_xml(pr), items, story)
        for f_ in reversed(story.fstack):
            if f_[0] == "res" and f_[2] == "url" and f_[5]:
                items.append(("", "X", '<w:fldChar w:fldCharType="end"/>'))
        maths = [it for it in items if it[1] == "M"]
        if maths:
            alone = len(maths) == 1 and not any(it[1] == "T" and "".join(t for k, t in it[2] if k == "t").strip() for it in items)
            items = [(it[0], "R", ("<m:oMathPara>%s</m:oMathPara>" if alone else "%s") % it[2]) if it[1] == "M" else it for it in items]
        out = []
        i = 0
        n = len(items)
        if any(it[1] == "S" and it[2][2] for it in items):
            STAT["para_anchor"] = 1
        if any(it[1] == "S" and it[2][2] for it in items):
            items = [it for it in items if not (it[1] == "S" and it[2][2])] + [it for it in items if it[1] == "S" and it[2][2]]
        if any(it[1] == "S" for it in items):
            new = []
            k = 0
            while k < n:
                if items[k][1] == "S":
                    j = k
                    while j < n and items[j][1] == "S":
                        j += 1
                    for it in sorted(items[k:j], key=lambda t: t[2][0]):
                        new.append((it[0], "R", it[2][1]))
                    k = j
                else:
                    new.append(items[k])
                    k += 1
            items = new
            n = len(items)
        while i < n:
            rx, kind, pay = items[i]
            if kind == "R":
                out.append(pay)
                i += 1
                continue
            if kind == "T":
                toks = list(pay)
                j = i + 1
                while j < n and items[j][0] == rx and items[j][1] == "T":
                    toks.extend(items[j][2])
                    j += 1
                i = j
                parts = []
                buf = []
                for k, t in toks:
                    if k == "t":
                        buf.append(t)
                        continue
                    if buf:
                        parts.extend('<w:t xml:space="preserve">%s</w:t>' % _x(q) for q in script_pieces("".join(buf)))
                        buf = []
                    parts.append(t)
                if buf:
                    parts.extend('<w:t xml:space="preserve">%s</w:t>' % _x(q) for q in script_pieces("".join(buf)))
            else:
                parts = [pay]
                i += 1
            out.append("<w:r><w:rPr>%s</w:rPr>%s</w:r>" % (rx, "".join(parts)))
        return "".join(out)

    def seg_xml(self, c0, seg, pr, rx, items, story):
        if story.kind == "main" and self.refcps:
            hits = [cp for cp in range(c0, c0 + len(seg)) if cp in self.refcps and seg[cp - c0] >= " "]
            if hits:
                pos = 0
                for cp in hits:
                    i = cp - c0
                    if i > pos:
                        self.seg_xml(c0 + pos, seg[pos:i], pr, rx, items, story)
                    x = self.note_ref(cp)
                    if x:
                        items.append((rx, "X", x))
                    pos = i + 1
                if pos < len(seg):
                    self.seg_xml(c0 + pos, seg[pos:], pr, rx, items, story)
                return
        last = 0
        cur = []
        if pr.sym is not None and seg == "(":
            items.append((rx, "X", self.sym_run(pr.sym)))
            return

        symfont = self._symbol_font(pr)

        def text(t):
            if not t:
                return
            if symfont is not None and _PUA.search(t):
                STAT["sym"] = 1
                k = 0
                for m_ in _PUA.finditer(t):
                    if m_.start() > k:
                        cur.append(("t", t[k:m_.start()]))
                    cur.append(("x", '<w:sym w:font="%s" w:char="%04X"/>' % (_x(symfont), ord(m_.group(0)))))
                    k = m_.end()
                if k < len(t):
                    cur.append(("t", t[k:]))
                return
            cur.append(("t", t))

        fs = story.fstack
        rxl = {}

        def curx():
            lk = None
            for f_ in reversed(fs):
                if f_[0] == "res" and f_[2]:
                    lk = f_[2]
                    break
            if lk is None:
                return rx
            r_ = rxl.get(lk)
            if r_ is None:
                r_ = rxl[lk] = self.link_rx(pr, lk, rx)
            return r_

        def flush():
            if cur:
                items.append((curx(), "T", list(cur)))
                del cur[:]

        def special(xml):
            flush()
            if xml:
                items.append((curx(), "X", xml))
        for m in _CTRL.finditer(seg):
            i = m.start()
            t = seg[last:i]
            last = i + 1
            ch = seg[i]
            if fs and fs[-1][0] == "instr":
                f = fs[-1]
                f[1].append(t)
                if ch == "\x14":
                    special(self.field_instr(f))
                    f[0] = "res"
                    special('<w:fldChar w:fldCharType="separate"/>')
                    if pr.ole2 and pr.picloc is not None and f[6].upper().startswith("EMBED"):
                        eq = self.d.eqs.get("_%d" % pr.picloc)
                        if eq is not None:
                            flush()
                            items.append((curx(), "M", doc_mtef.to_omml(eq)))
                            f[7] = True
                elif ch == "\x15":
                    special(self.field_instr(f))
                    fs.pop()
                    special('<w:fldChar w:fldCharType="end"/>')
                elif ch == "\x01":
                    if pr.data and pr.picloc is not None:
                        ins = f[1][-1] if False else "".join(f[1])
                        if "FORM" in ins and f[4] is not None:
                            ffx = self.ffdata(pr.picloc)
                            if ffx:
                                items[f[4]] = (items[f[4]][0], "X", '<w:fldChar w:fldCharType="begin">%s</w:fldChar>' % ffx)
                        elif f[3] is None:
                            f[3] = self.hyperlink_data(pr.picloc)
                elif ch == "\x13":
                    special(self.field_instr(f))
                    f[1] = []
                    special('<w:fldChar w:fldCharType="begin"/>')
                    fs.append(["instr", [], None, None, len(items) - 1, None, "", False])
                continue
            if not pr.fldvan:
                text(t)
            if ch == "\t":
                if not pr.fldvan:
                    cur.append(("x", "<w:tab/>"))
            elif ch == "\x0b":
                if not pr.fldvan:
                    cur.append(("t", " ") if story.kind == "atn" else ("x", "<w:br/>"))
            elif ch == "\x1e":
                cur.append(("x", "<w:noBreakHyphen/>"))
            elif ch == "\x1f":
                cur.append(("x", "<w:softHyphen/>"))
            elif ch == "\x13":
                ff = ""
                if pr.data and pr.picloc is not None:
                    ff = self.ffdata(pr.picloc)
                special('<w:fldChar w:fldCharType="begin">%s</w:fldChar>' % ff)
                fs.append(["instr", [], None, None, len(items) - 1, None, "", False])
            elif ch == "\x14":
                pass
            elif ch == "\x15":
                if fs:
                    fs.pop()
                    special('<w:fldChar w:fldCharType="end"/>')
            elif ch == "\x01":
                if pr.spec and not pr.data and pr.picloc is not None and story.draw and not any(f_[7] for f_ in fs):
                    obj = any(f_[6].upper().startswith(("EMBED", "LINK ", "OLE")) for f_ in fs if f_[0] == "res")
                    special(self.pic_run(pr, obj))
            elif ch == "\x08":
                if pr.spec and story.kind in ("main", "hdr") and not any(f_[7] for f_ in fs):
                    r_ = self.shape_run(c0 + i)
                    if r_:
                        flush()
                        items.append((rx, "S", r_))
            elif ch == "\x02":
                if pr.spec and story.kind == "main":
                    special(self.note_ref(c0 + i))
            elif ch == "\x05":
                if pr.spec and story.kind == "main":
                    special(self.comment_ref(c0 + i))
        t = seg[last:]
        if fs and fs[-1][0] == "instr":
            fs[-1][1].append(t)
        elif not pr.fldvan:
            text(t)
        flush()

    def field_instr(self, f):
        s = "".join(f[1])
        s = re.sub(r"\s+", " ", _BAD_XML.sub("", s))
        f[1] = []
        f[6] = s.strip()
        if not s.strip():
            return ""
        mm = _HYP.match(s)
        if mm:
            url, frag = mm.group(1) or mm.group(2), mm.group(3)
            if f[3]:
                url, frag = f[3]
            if url and _BARE_URL.match(url):
                url += "/"
            if url is None:
                s = "HYPERLINK"
                f[2] = "anchor"
            else:
                s = 'HYPERLINK "%s"' % url
                f[2] = "url"
        x = '<w:instrText xml:space="preserve">%s</w:instrText>' % _x(s)
        if f[2] == "url":
            f[5] = x
        return x

    def hyperlink_data(self, off):
        dd = self.d.data
        try:
            if dd is None or off + 100 > len(dd):
                return None
            lcb, cbh = _U32(dd, off)[0], _U16(dd, off + 4)[0]
            end = min(len(dd), off + lcb)
            q = off + cbh + 1 + 16
            ver, flags = struct.unpack_from("<II", dd, q)
            q += 8
            if flags & 0x10:
                n = _U32(dd, q)[0]
                q += 4 + 2 * n
            if flags & 0x80:
                n = _U32(dd, q)[0]
                q += 4 + 2 * n
            url = loc = None
            if flags & 0x1:
                if flags & 0x100:
                    n = _U32(dd, q)[0]
                    url = dd[q + 4:q + 4 + 2 * n].decode("utf-16-le", "replace").split("\x00")[0]
                    q += 4 + 2 * n
                else:
                    guid = bytes(dd[q:q + 16])
                    q += 16
                    if guid != _URL_MONIKER:
                        return None
                    n = _U32(dd, q)[0]
                    url = dd[q + 4:q + 4 + n].decode("utf-16-le", "replace").split("\x00")[0]
                    q += 4 + n
            if flags & 0x8 and q + 4 <= end:
                n = _U32(dd, q)[0]
                loc = dd[q + 4:q + 4 + 2 * n].decode("utf-16-le", "replace").split("\x00")[0]
            if not url and not loc:
                return None
            return (url or None, loc or None)
        except (struct.error, IndexError):
            return None

    def style_has_color(self, istd):
        seen = set()
        while istd is not None and istd in self.sty and istd not in seen:
            seen.add(istd)
            st = self.sty[istd]
            for op, v in parse_sprms(st.chpx):
                if (op == 0x2A42 and v[0]) or (op == 0x6870 and v[3] != 0xFF):
                    return True
            istd = st.base if st.base != 0xFFF else None
        return False

    def _symbol_font(self, pr):
        ftc = pr.f2 if pr.f2 is not None else pr.f0
        if ftc is None:
            fl = self._flat.get(self._istd)
            if fl is None and self._istd in self.sty:
                fl = self.flat_props(self._istd)
            ftc = (fl.f2 if fl.f2 is not None else fl.f0) if fl is not None else None
        if ftc is None or ftc >= len(self.d.ffn):
            return None
        f = self.d.ffn[ftc]
        return f[0] if f[2] == 2 else None

    def link_rx(self, pr, lk, rx):
        q = copy.copy(pr)
        if lk == "url":
            if q.color is None and not self.style_has_color(q.istd):
                q.color = ("rgb", "0000FF")
        elif q.istd is not None and q.istd in self.sty and self.sty[q.istd].sti in (85, 86):
            q.istd = None
        else:
            return rx
        return self.rpr_xml(q)

    def ffdata(self, off):
        dd = self.d.data
        try:
            if dd is None or off + 80 > len(dd):
                return ""
            q = off + _U16(dd, off + 4)[0]
            if _U32(dd, q)[0] != 0xFFFFFFFF:
                return ""
            bits = _U16(dd, q + 4)[0]
            if bits & 3 != 1:
                return ""
            ires = (bits >> 2) & 0x1F
            n = _U16(dd, q + 10)[0]
            wdef = _U16(dd, q + 10 + 2 + 2 * n + 2)[0]
            chk = (ires == 1) or (ires == 25 and wdef == 1)
            return '<w:ffData><w:checkBox><w:default w:val="%d"/><w:checked w:val="%d"/></w:checkBox></w:ffData>' % (wdef & 1, 1 if chk else 0)
        except (struct.error, IndexError):
            return ""

    def add_media(self, ext, blob):
        self.nmedia += 1
        name = "media/image%d.%s" % (self.nmedia, ext)
        self.media["word/" + name] = blob
        rid = "rId%d" % self.next_rid()
        self.rels.append('<Relationship Id="%s" Type="%s/image" Target="%s"/>' % (rid, R_NS, name))
        return rid

    def next_rid(self):
        self._rid += 1
        return self._rid

    def pic_xml(self, cx, cy, alt, ext, blob):
        rid = self.add_media(ext, blob)
        self.ndraw += 1
        return ('<w:drawing><wp:inline><wp:extent cx="%d" cy="%d"/><wp:docPr id="%d" name="Image%d" descr="%s"/><a:graphic>'
                '<a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic><pic:blipFill>'
                '<a:blip r:embed="%s"/></pic:blipFill></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing>'
                % (max(cx, 0), max(cy, 0), self.ndraw, self.ndraw, _x(_BAD_XML.sub("", alt)), rid))

    def pic_run(self, pr, obj=False):
        try:
            info = doc_escher.parse_inline_pic(self.d.data or b"", pr.picloc)
        except Unsupported:
            return ""
        if info["blob"] is None:
            return ""
        if pr.ole2 or obj:
            rid = self.add_media(info["ext"], info["blob"])
            return '<w:object><v:shape><v:imagedata r:id="%s"/></v:shape></w:object>' % rid
        return self.pic_xml(info["w"] * 635, info["h"] * 635, "", info["ext"], info["blob"])

    def dgg(self):
        if self._dgg is None:
            fc, lcb = self.d.fl(doc_ms.F_DGGINFO)
            try:
                self._dgg = doc_escher.parse_dgg(self.d.tb, fc, lcb)
            except (Unsupported, struct.error, IndexError):
                self._dgg = ([], {})
        return self._dgg

    def shape_run(self, cp):
        d = self.d
        spa = d.spa.get(cp)
        if spa is None:
            return self.header_picture(cp)
        bstore, shapes = self.dgg()
        sh = shapes.get(spa["spid"])
        if sh is None:
            return None
        order = self._zorder(shapes)
        z = order.get(spa["spid"], 0)
        if isinstance(sh["props"].get(0x00C0), bytes) and sh["props"].get(0x00C0):
            z -= 1000000
        members = [sh]
        for k in sh.get("kids", ()):
            members.append(k)
        flat = not any(m.get("kids") for m in members[1:])
        out = []
        for m in members:
            x = self.shape_one(m, spa, bstore, shapes, m.get("at") if flat and m is not sh else None)
            if x:
                out.append(x)
        if not out:
            return None
        return (z, "".join(out), ((spa["flags"] >> 3) & 3) == 2 and spa["spid"] in d.txbx)

    def header_picture(self, cp):
        d = self.d
        spa = d.spa_hdr.get(cp - d.base["hdd"]) if cp >= d.base["hdd"] and _header_pictures() else None
        bstore, shapes = self.dgg() if spa else ((), {})
        sh = shapes.get(spa["spid"]) if spa else None
        out = [self.shape_one(m, spa, bstore, shapes) for m in (sh, *sh.get("kids", ())) if isinstance(m["props"].get(0x0104), int) and not m["props"].get(0x00C0)] if sh else []
        return (self._zorder(shapes).get(spa["spid"], 0), "".join(out), False) if any(out) else None

    def _zorder(self, shapes):
        o = getattr(self, "_zo", None)
        if o is None:
            o = self._zo = {k: i for i, k in enumerate(shapes)}
        return o

    def shape_one(self, sh, spa, bstore, shapes, at=None):
        d = self.d
        spid = sh["spid"]
        cx = max(0, (spa["r"] - spa["x"]) * 635)
        cy = max(0, (spa["b"] - spa["y"]) * 635)
        tbx = d.txbx.get(spid)
        wa = sh["props"].get(0x00C0)
        if tbx is None and isinstance(wa, bytes) and wa:
            txt = _BAD_XML.sub("", doc_escher.wz(wa))
            if txt.strip():
                sid = self.style_id(0 if 0 in self.sty else min(self.sty))
                inner = "".join('<w:p><w:pPr><w:pStyle w:val="%s"/></w:pPr><w:r><w:rPr></w:rPr><w:t xml:space="preserve">%s</w:t></w:r></w:p>'
                                % (sid, _x(line)) for line in txt.replace("\r", "\n").split("\n") if line.strip())
                self.ndraw += 1
                return ('<w:r><w:drawing><wp:anchor><wp:extent cx="%d" cy="%d"/><wp:docPr id="%d" name="Shape%d"/><a:graphic>'
                        '<a:graphicData uri="http://schemas.microsoft.com/office/word/2010/wordprocessingShape"><wps:wsp><wps:txbx>'
                        '<w:txbxContent>%s</w:txbxContent></wps:txbx></wps:wsp></a:graphicData></a:graphic></wp:anchor></w:drawing></w:r>'
                        % (cx, cy, self.ndraw, self.ndraw, inner))
        if tbx is not None:
            c0, c1 = d.base["txbx"] + tbx[0], d.base["txbx"] + tbx[1]
            if c1 > c0 + 1:
                sub = Story("txbx" if sh["type"] == 202 else "shape")
                inner = self.body_xml(self.paragraphs(c0, c1), sub)
                by = (spa["flags"] >> 3) & 3
                rel = ("margin", "page", "paragraph")[by] if by < 3 else "paragraph"
                self.ndraw += 1
                return ('<w:r><w:drawing><wp:anchor%s><wp:positionH relativeFrom="%s"><wp:posOffset>%d</wp:posOffset></wp:positionH>'
                        '<wp:positionV relativeFrom="%s"><wp:posOffset>%d</wp:posOffset></wp:positionV>'
                        '<wp:extent cx="%d" cy="%d"/><wp:docPr id="%d" name="Shape%d"/><a:graphic>'
                        '<a:graphicData uri="http://schemas.microsoft.com/office/word/2010/wordprocessingShape"><wps:wsp><wps:txbx>'
                        '<w:txbxContent>%s</w:txbxContent></wps:txbx></wps:wsp></a:graphicData></a:graphic></wp:anchor></w:drawing></w:r>'
                        % (' at="%d %d %d %d %d"' % (spa["spid"], *at) if at else "", ("margin", "page", "column", "column")[(spa["flags"] >> 1) & 3], spa["x"] * 635, rel, spa["y"] * 635, cx, cy, self.ndraw, self.ndraw, inner))
            return ""
        pib = sh["props"].get(0x0104)
        if isinstance(pib, int) and 1 <= pib <= len(bstore):
            fo, size, emb = bstore[pib - 1]
            if emb is None and fo is not None and fo != 0xFFFFFFFF:
                try:
                    emb = doc_escher.parse_blip(d.wd, fo)
                except (struct.error, IndexError):
                    emb = None
            if emb is not None:
                return "<w:r>%s</w:r>" % self.pic_xml(cx, cy, "", emb[0], emb[1])
        return ""

    def note_ref(self, cp):
        d = self.d
        for kind, refs, txts, base in (("ftn", d.fnd_ref, d.fnd_txt, d.base["ftn"]), ("edn", d.edn_ref, d.edn_txt, d.base["edn"])):
            if cp in refs:
                k = refs.index(cp)
                if k + 1 >= len(txts) or k >= len(refs) - 1:
                    return ""
                nid = len(self.notes[kind]) + 1
                c0, c1 = base + txts[k], base + txts[k + 1]
                self.notes[kind].append(None)
                inner = self.body_xml(self.paragraphs(c0, c1), Story(kind)) if c1 > c0 else ""
                self.notes[kind][nid - 1] = '<w:%s w:id="%d">%s</w:%s>' % (kind == "ftn" and "footnote" or "endnote", nid, inner,
                                                                            kind == "ftn" and "footnote" or "endnote")
                return '<w:%sReference w:id="%d"/>' % (kind == "ftn" and "footnote" or "endnote", nid)
        return ""

    def comment_ref(self, cp):
        d = self.d
        for k, (rcp, ibst) in enumerate(d.atn_ref):
            if rcp == cp and k + 1 < len(d.atn_txt):
                c0, c1 = d.base["atn"] + d.atn_txt[k], d.base["atn"] + d.atn_txt[k + 1]
                cid = len(self.comments) + 1
                self.comments.append(None)
                inner = self.body_xml(self.paragraphs(c0, c1), Story("atn")) if c1 > c0 else ""
                au = d.atn_owners[ibst] if ibst < len(d.atn_owners) else ""
                self.comments[cid - 1] = '<w:comment w:id="%d" w:author="%s">%s</w:comment>' % (cid, _x(_BAD_XML.sub("", au)), inner)
                return '<w:commentReference w:id="%d"/>' % cid
        return ""

    def sym_run(self, sym):
        ftc, ch = sym
        name = self.d.ffn[ftc][0] if ftc < len(self.d.ffn) else ""
        if ch < 0x100 and name.lower().startswith(("symbol", "wingdings", "webdings")):
            ch |= 0xF000
        return '<w:sym w:font="%s" w:char="%04X"/>' % (_x(name), ch)

    def body_xml(self, paras, story, tables=True):
        out = []
        i = 0
        paras = self.expand(paras)
        n = len(paras)
        while i < n:
            p = paras[i]
            if p.intable:
                j = i
                while j < n and paras[j].intable:
                    j += 1
                if story.kind == "shape":
                    STAT["shape_table"] = 1
                    grp = [q for q in paras[i:j] if not (q.ttp or q.ittp)]
                    if grp:
                        px = self.para_xml(grp[0], story)
                        rest = "".join(self.runs_xml(q, story) for q in grp[1:])
                        out.append(px[:-len("</w:p>")] + rest + "</w:p>")
                else:
                    out.append(self.table_xml(paras[i:j], story, 1))
                i = j
            else:
                if p.pbb and out:
                    if out[-1].startswith("<w:p>"):
                        out[-1] = out[-1][:-len("</w:p>")] + '<w:r><w:br w:type="page"/></w:r></w:p>'
                    else:
                        out.append('<w:p><w:r><w:br w:type="page"/></w:r></w:p>')
                elif p.pbb == 2:
                    out.append('<w:p><w:r><w:br w:type="page"/></w:r></w:p>')
                out.append(self.para_xml(p, story))
                i += 1
        return "".join(out)

    def expand(self, paras):
        txt = self.d.text
        out = []
        for p in paras:
            if p.intable or not _PBCH.search(txt, p.cp0, p.cp1):
                out.append(p)
                continue
            a = p.cp0
            first = True
            while True:
                b = -1
                m = _PBCH.search(txt, a, p.cp1)
                while m is not None:
                    if txt[m.start()] == "\x0c" or self.sect_cols(m.start()) <= 1:
                        b = m.start()
                        break
                    m = _PBCH.search(txt, m.end(), p.cp1)
                q = copy.copy(p)
                q.cp0 = a
                q.cp1 = b if b >= 0 else p.cp1
                if b >= 0:
                    q.term = ""
                if not first:
                    q.pbb = 2
                if not (first and q.cp1 == q.cp0 and b >= 0 and out):
                    out.append(q)
                if b < 0:
                    break
                first = False
                a = b + 1
        return out

    def sect_cols(self, cp):
        i = bisect.bisect_right(self.d.sect_cps, cp) - 1
        i = min(max(i, 0), len(self.d.sects) - 1)
        for op, v in parse_sprms(self.d.sects[i]):
            if op == 0x500B:
                return v[0] + 1 if len(v) == 1 else _U16(v, 0)[0] + 1
        return 1

    def table_xml(self, grp, story, depth):
        rows = []
        cells, cur = [], []
        i = 0
        n = len(grp)
        while i < n:
            p = grp[i]
            if p.itap > depth:
                j = i
                while j < n and grp[j].itap > depth:
                    j += 1
                cur.append(grp[i:j])
                i = j
                continue
            isttp = p.ttp if depth == 1 else p.ittp
            iscell = (p.term == "\x07") if depth == 1 else p.icell
            if isttp:
                rows.append((cells, p))
                cells, cur = [], []
            elif iscell:
                cur.append(p)
                cells.append(cur)
                cur = []
            else:
                cur.append(p)
            i += 1
        if cur or cells:
            raise Unsupported("table without row end")
        defs = [self.row_def(ttp, len(cs)) for cs, ttp in rows]
        base = defs[0]["edges"][0]
        for r in defs:
            sh = r["edges"][0] - base
            if sh and abs(sh) <= _EDGE_TOL:
                r["edges"] = [e - sh for e in r["edges"]]
                STAT["grid_merge"] = 1
        edges = sorted({e for r in defs for e in r["edges"]})
        pos = {e: i for i, e in enumerate(edges)}
        out = ['<w:tbl><w:tblPr><w:tblW w:w="%d" w:type="dxa"/></w:tblPr><w:tblGrid>%s</w:tblGrid>'
               % (edges[-1] - edges[0], "".join('<w:gridCol w:w="%d"/>' % (b - a) for a, b in zip(edges, edges[1:])))]
        nrow = len(rows)
        for ri, ((cs, ttp), r) in enumerate(zip(rows, defs)):
            trpr = ""
            if r["header"] and all(x["header"] for x in defs[:ri]):
                trpr += '<w:tblHeader w:val="true"/>'
            out.append("<w:tr><w:trPr>%s</w:trPr>" % trpr)
            if r["edges"][0] > edges[0]:
                out.append(self._pad_cell(edges[0], r["edges"][0], pos))
            ncell = len(cs)
            carry = []
            for k, content in enumerate(cs):
                tc = r["tcs"][k]
                if tc["merged"]:
                    continue
                right = tc["right"]
                span = pos[r["edges"][right]] - pos[r["edges"][k]]
                if span == 0:
                    carry.extend(content)
                    continue
                if carry:
                    content = carry + list(content)
                    carry = []
                tcpr = ['<w:tcW w:w="%d" w:type="dxa"/>' % (r["edges"][right] - r["edges"][k])]
                if span > 1:
                    tcpr.append('<w:gridSpan w:val="%d"/>' % span)
                brc = list(tc["brc"])
                tbl = r["tblb"]
                if tbl is not None:
                    want = (tbl[0] if ri == 0 else tbl[4], tbl[1] if k == 0 else tbl[5],
                            tbl[2] if ri == nrow - 1 else tbl[4], tbl[3] if right == ncell else tbl[5])
                    brc = [a if a == "none" else (a or b) for a, b in zip(brc, want)]
                sides = [x for x, vis in zip(("top", "left", "bottom", "right"), brc) if vis is True]
                tcpr.append("<w:tcBorders>%s</w:tcBorders>" % "".join('<w:%s w:val="single" w:sz="4" w:space="0" w:color="000000"/>' % x for x in sides))
                if tc["fill"]:
                    tcpr.append('<w:shd w:fill="%s" w:val="clear"/>' % tc["fill"])
                if tc["vm"] == "restart":
                    tcpr.append('<w:vMerge w:val="restart"/>')
                elif tc["vm"] == "continue":
                    tcpr.append("<w:vMerge/>")
                body = []
                for it in content:
                    if isinstance(it, list):
                        body.append(self.table_xml(it, story, depth + 1))
                        body.append("<w:p/>")
                    else:
                        body.append(self.para_xml(it, story))
                out.append("<w:tc><w:tcPr>%s</w:tcPr>%s</w:tc>" % ("".join(tcpr), "".join(body)))
            if r["edges"][-1] < edges[-1]:
                out.append(self._pad_cell(r["edges"][-1], edges[-1], pos))
            out.append("</w:tr>")
        out.append("</w:tbl>")
        return "".join(out)

    def _pad_cell(self, a, b, pos):
        span = pos[b] - pos[a]
        return '<w:tc><w:tcPr><w:tcW w:w="%d" w:type="dxa"/>%s</w:tcPr><w:p/></w:tc>' % (b - a, '<w:gridSpan w:val="%d"/>' % span if span > 1 else "")

    def row_def(self, ttp, ncell):
        r = {"header": False, "edges": None, "tcs": None}
        deft = shd = tb = tb80 = None
        for op, v in ttp.sprms:
            if op == 0xD608:
                deft = v
            elif op == 0x3404:
                r["header"] = bool(v[0])
            elif op == 0xD612:
                shd = v
            elif op == 0xD605:
                tb80 = v
            elif op == 0xD613:
                tb = v
        if deft is None:
            raise Unsupported("row without TDefTable")
        itc = deft[0]
        if itc != ncell or itc < 1:
            raise Unsupported("cell count")
        if len(deft) < 1 + 2 * (itc + 1):
            raise Unsupported("TDefTable size")
        edges = list(struct.unpack_from("<%dh" % (itc + 1), deft, 1))
        if any(b < a for a, b in zip(edges, edges[1:])):
            raise Unsupported("cell boundaries")
        tcs = []
        o = 1 + 2 * (itc + 1)
        ntc = (len(deft) - o) // 20
        for k in range(itc):
            if k < ntc:
                tcgrf, wwidth = struct.unpack_from("<HH", deft, o)
                brcs = []
                for q in range(4):
                    bw, bt, bi, bf = deft[o + 4 + 4 * q: o + 8 + 4 * q]
                    if bt == 0xFF or bw == 0xFF:
                        brcs.append("none")
                    else:
                        brcs.append(bt != 0 and bw != 0)
                o += 20
            else:
                tcgrf, brcs = 0, [False] * 4
            vm = None
            if tcgrf & 0x0040:
                vm = "restart"
            elif tcgrf & 0x0020:
                vm = "continue"
            fill = None
            if shd is not None and 10 * k + 10 <= len(shd):
                cf, cb, ipat = bytes(shd[10 * k:10 * k + 4]), bytes(shd[10 * k + 4:10 * k + 8]), _U16(shd, 10 * k + 8)[0]
                fill = _shade(cf, cb, ipat)
            tcs.append({"brc": brcs, "vm": vm, "fill": fill, "merged": bool(tcgrf & 0x0002), "right": k + 1, "first": bool(tcgrf & 0x0001)})
        for k in range(itc):
            if tcs[k]["merged"] and k > 0:
                g = k - 1
                while g > 0 and tcs[g]["merged"]:
                    g -= 1
                tcs[g]["right"] = k + 1
        r["edges"], r["tcs"] = edges, tcs
        tbl = None
        if tb80 is not None and len(tb80) >= 24:
            tbl = [tb80[4 * q + 1] not in (0, 0xFF) and tb80[4 * q] not in (0, 0xFF) for q in range(6)]
        elif tb is not None and len(tb) >= 48:
            tbl = [tb[8 * q + 5] not in (0, 0xFF) and tb[8 * q + 4] not in (0, 0xFF) for q in range(6)]
        r["tblb"] = tbl
        return r

    def sect_props(self, g):
        sp = {"w": 12240, "h": 15840, "title": False, "orient": 1}
        for op, v in parse_sprms(g):
            if op == 0xB01F:
                sp["w"] = _U16(v, 0)[0]
            elif op == 0xB020:
                sp["h"] = _U16(v, 0)[0]
            elif op == 0x301D:
                sp["orient"] = v[0]
            elif op == 0x300A:
                sp["title"] = bool(v[0])
        sp["w"], sp["h"] = _snap_page(sp["w"], sp["h"])
        return sp

    def hdd_story(self, k):
        d = self.d
        h = d.hdd
        if k + 1 >= len(h):
            return None
        base = d.base["hdd"]
        return base + h[k], base + h[k + 1]

    def sect_for(self, cp):
        i = bisect.bisect_left(self.d.sect_cps, cp) - 1
        i = min(max(i, 0), len(self.sect_xml) - 1)
        return self.sect_xml[i]

    def build_sections(self, parts, rels, nid):
        d = self.d
        facing = bool(d.dop and d.dop[0] & 1)
        self.sect_xml = []
        last = {}
        lastkey = {}
        prev_sig = None
        for si, g in enumerate(d.sects):
            sp = self.sect_props(g)
            sig = tuple(sorted((op, bytes(v)) for op, v in parse_sprms(g) if op in _PAGE_STYLE_SPRMS))
            newstyle = si > 0 and sig != prev_sig
            prev_sig = sig
            refs = {"header": [], "footer": []}
            if d.hdd:
                idx = {("header", "even"): 6, ("header", "default"): 7, ("footer", "even"): 8, ("footer", "default"): 9,
                       ("header", "first"): 10, ("footer", "first"): 11}
                kinds = ["default"]
                if facing:
                    kinds.insert(0, "even")
                if sp["title"]:
                    kinds.append("first")
                for part in ("header", "footer"):
                    for kd in kinds:
                        rng = self.hdd_story(idx[(part, kd)] + 6 * si)
                        if rng and rng[1] - rng[0] == 1:
                            last[(part, kd)] = None
                            continue
                        if not rng or rng[1] - rng[0] < 2:
                            x = last.get((part, kd))
                            if x is None or not newstyle:
                                if x is not None:
                                    STAT["hdr_dedup"] = 1
                                continue
                        else:
                            x = self.body_xml(self.paragraphs(*rng), Story("hdr"))
                            key = _DIGITS.sub("", d.text[rng[0]:rng[1]])
                            same = key == lastkey.get((part, kd))
                            lastkey[(part, kd)] = key
                            last[(part, kd)] = x
                            if same and not newstyle:
                                STAT["hdr_dedup"] = 1
                                continue
                        name = "%s%d.xml" % (part, len(parts) + 1)
                        tag = "hdr" if part == "header" else "ftr"
                        parts["word/" + name] = ('<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<w:%s %s>%s</w:%s>'
                                               % (tag, NSDECL, x, tag))
                        rid = "rId%d" % self.next_rid()
                        rels.append('<Relationship Id="%s" Type="%s/%s" Target="%s"/>' % (rid, R_NS, part, name))
                        refs[part].append('<w:%sReference w:type="%s" r:id="%s"/>' % (part, kd, rid))
            self.sect_xml.append('<w:sectPr>%s%s<w:pgSz w:w="%d" w:h="%d"/>%s</w:sectPr>'
                                 % ("".join(refs["header"]), "".join(refs["footer"]), sp["w"], sp["h"],
                                    "<w:titlePg/>" if sp["title"] else ""))
        return self.sect_xml

    def build(self):
        d = self.d
        if len(d.styles) == 0:
            raise Unsupported("no styles")
        if len(d.sects) < 1 or len(d.sect_cps) != len(d.sects) + 1:
            raise Unsupported("sections")
        parts = {}
        rels = ['<Relationship Id="rId1" Type="%s/styles" Target="styles.xml"/>' % R_NS]
        self._rid = 1
        self.rels = rels
        self.media = {}
        self.nmedia = 0
        self.ndraw = 0
        self._dgg = None
        self.notes = {"ftn": [], "edn": []}
        self.comments = []
        secends = {c for c in d.sect_cps[1:]}
        self.build_sections(parts, rels, None)
        paras = self.paragraphs(0, d.ccp["text"], secends)
        story = Story("main")
        body = self.body_xml(paras, story)
        last = self.sect_xml[-1]
        pg = re.search(r"<w:pgSz[^>]*/>", last).group(0)
        body_sect = last
        styles_xml = self.styles_xml()
        doc = ('<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<w:document %s><w:body>%s%s</w:body></w:document>'
               % (NSDECL, body, body_sect))
        summ = doc_ms.parse_summary(d.summary)
        for v in summ.values():
            if isinstance(v, str) and _BAD_XML.search(v):
                raise Unsupported("control character in summary")
        parts["docProps/core.xml"] = core_xml(summ)
        parts["word/document.xml"] = doc
        parts["word/styles.xml"] = styles_xml
        for kind, tag, fname in (("ftn", "footnotes", "footnotes.xml"), ("edn", "endnotes", "endnotes.xml")):
            if self.notes[kind]:
                parts["word/" + fname] = ('<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<w:%s %s>%s</w:%s>'
                                        % (tag, NSDECL, "".join(self.notes[kind]), tag))
                rels.append('<Relationship Id="rId%d" Type="%s/%s" Target="%s"/>' % (self.next_rid(), R_NS, tag, fname))
        if self.comments:
            parts["word/comments.xml"] = ('<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<w:comments %s>%s</w:comments>'
                                         % (NSDECL, "".join(self.comments)))
            rels.append('<Relationship Id="rId%d" Type="%s/comments" Target="comments.xml"/>' % (self.next_rid(), R_NS))
        if self.outline_num or self._numxml:
            lv = "".join('<w:lvl w:ilvl="%d"><w:start w:val="1"/><w:numFmt w:val="none"/><w:suff w:val="nothing"/><w:lvlText w:val=""/>'
                         '<w:lvlJc w:val="left"/><w:pPr><w:ind w:left="0" w:hanging="0"/></w:pPr></w:lvl>' % i for i in range(9))
            parts["word/numbering.xml"] = ('<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<w:numbering xmlns:w="%s">'
                                           '<w:abstractNum w:abstractNumId="1">%s</w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="1"/></w:num>'
                                           '%s</w:numbering>' % (W_NS, lv, "".join(self._numxml)))
            rels.append('<Relationship Id="rId%d" Type="%s/numbering" Target="numbering.xml"/>' % (self.next_rid(), R_NS))
        parts["word/_rels/document.xml.rels"] = ('<?xml version="1.0" encoding="UTF-8"?>\n<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">%s</Relationships>' % "".join(rels))
        parts.update(self.media)
        return parts


def _iso(ft):
    import time
    if ft == 0:
        return None
    ts = ft // 10000000 - 11644473600
    if 315532800 <= ts <= 4102444800:
        return time.strftime("%Y-%m-%dT%H:%M:%SZ", time.localtime(ts))
    import datetime
    try:
        return (datetime.datetime(1601, 1, 1) + datetime.timedelta(seconds=ft // 10000000)).strftime("%Y-%m-%dT%H:%M:%SZ")
    except OverflowError:
        raise Unsupported("timestamp range")


def core_xml(summ):
    o = ['<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<cp:coreProperties '
         'xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" '
         'xmlns:dcterms="http://purl.org/dc/terms/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">']
    c, m = summ.get(12), summ.get(13)
    if c is not None and _iso(c):
        o.append('<dcterms:created xsi:type="dcterms:W3CDTF">%s</dcterms:created>' % _iso(c))
    if summ.get(4):
        o.append("<dc:creator>%s</dc:creator>" % _x(summ[4]))
    if m is not None and _iso(m):
        o.append('<dcterms:modified xsi:type="dcterms:W3CDTF">%s</dcterms:modified>' % _iso(m))
    if summ.get(2):
        o.append("<dc:title>%s</dc:title>" % _x(summ[2]))
    o.append("</cp:coreProperties>")
    return "".join(o)


def package(parts):
    ct = ('<?xml version="1.0" encoding="UTF-8"?>\n<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">'
          '<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
          '<Default Extension="xml" ContentType="application/xml"/>'
          '<Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>'
          '<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>'
          '</Types>')
    rels = ('<?xml version="1.0" encoding="UTF-8"?>\n<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
            '<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>'
            '<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>'
            '</Relationships>')
    bio = io.BytesIO()
    with zipfile.ZipFile(bio, "w", zipfile.ZIP_STORED) as z:
        z.writestr("[Content_Types].xml", ct)
        z.writestr("_rels/.rels", rels)
        for n, x in parts.items():
            z.writestr(n, x if isinstance(x, bytes) else x.encode("utf-8"))
    return bio.getvalue()


def to_docx_bytes(path):
    d = doc_ms.parse(path)
    b = Builder(d)
    return package(b.build()), b


def has_button(path):
    from .docx import _BTN
    from ..structure import hconv
    try:
        with open(path, "rb") as fh:
            d = fh.read()
    except (OSError, TypeError):
        return False
    return any(x in d for x in _BTN) and hconv(None, "fldbutton") or hconv(None, "hfpage") and _hf_page(path, d)


def _hf_page(path, raw):
    i = raw.find(b"\xec\xa5", 512)
    while 0 < i and i % 512:
        i = raw.find(b"\xec\xa5", i + 1)
    if i < 0 or i + 0x58 > len(raw) or doc_ms._I32(raw, i + 0x54)[0] < 300:
        return False
    try:
        d = doc_ms.parse(path)
        h, base = d.hdd or [], d.base["hdd"]
        c = [min(x, d.ccp["text"]) for x in d.sect_cps]
        for k in range(6, len(h) - 1):
            t, s = d.text[base + h[k]:base + h[k + 1]], (k - 6) // 6
            if s + 1 < len(c) and len(t) > c[s + 1] - c[s] and sum(len(x.split()) >= 12 for x in _TERM.split(t)) >= 3:
                return True
    except Exception:  # noqa: BLE001
        pass
    return False


def has_hf_text(path):
    import olefile
    from ..structure import hconv
    try:
        with olefile.OleFileIO(path) as ole:
            return struct.unpack_from("<I", ole.openstream("WordDocument").read(0x58), 0x54)[0] >= 200 and hconv(None, "hftab")
    except (OSError, struct.error):
        return False


def read(path, py=False):
    from . import docx
    data, b = to_docx_bytes(path)
    run = docx.read_py if py or has_button(path) or docx._all_pictures() and docx._more_pictures(io.BytesIO(data)) else docx.read
    from .. import figvlm as _fv
    if _fv.media.get() is not None:
        fd, tmp = tempfile.mkstemp(suffix=".docx", prefix="atparser_dn_", dir=os.environ.get("TMPDIR"))
        try:
            with os.fdopen(fd, "wb") as fh:
                fh.write(data)
            _fv.harvest_legacy_zip(tmp)
            docx._LEGACY_DOC[0] = True
            try:
                r = run(tmp)
            finally:
                docx._LEGACY_DOC[0] = False
        finally:
            try:
                os.unlink(tmp)
            except OSError:
                pass
    else:
        docx._LEGACY_DOC[0] = True
        try:
            r = run(io.BytesIO(data))
        finally:
            docx._LEGACY_DOC[0] = False
    r.setdefault("warnings", []).append("native Word reader (doc)")
    return r


read_py = read


def _rs_install_docbuild():
    global read
    from .. import _nat
    from .. import trace as _tr
    from . import docx as _docx
    rs = _nat.rs
    if rs is None or "docx" in _nat.RS_OFF or "doclegacy" in _nat.RS_OFF or "docbuild" in _nat.RS_OFF or not hasattr(rs, "doc_native_install"):
        return
    try:
        read = rs.doc_native_install(read, (_docx._structure_hconv, _docx._RS_FLAGS, _tr))
    except Exception:  # noqa: BLE001
        pass


_rs_install_docbuild()
