"""Reader for OpenDocument text, spreadsheet and presentation files."""
import os
import re
import zipfile
from .. import zipsalv

from .. import figvlm, numfmt
from .. import tabstops
from ..trace import fire
from ..trace import fire as _fire0
from ..xmlutil import adict, attr, child, children, desc, ln, parse_xml
from . import odfoutline
from .hwpx import _clean
from .sheetfmt import raised as _raised
import re as _re_hoist
_rx1 = _re_hoist.compile('\\s*(-?[\\d.]+)\\s*(cm|mm|in|pt|pc|px)?')
_rx2 = _re_hoist.compile('\\s*[\\d.]+\\s*(in|cm|mm|pc)')
_rx3 = _re_hoist.compile('\\d+(\\.\\d+)?%$')
_rx4 = _re_hoist.compile('\\s*0+(\\.0+)?(pt|cm|mm|in|px)?\\s')
_rx5 = _re_hoist.compile('\\d{1,3}')
_rx6 = _re_hoist.compile('[^\\W\\d_]')
_rx7 = _re_hoist.compile('\\t+')
_rx8 = _re_hoist.compile('[\\s_-]|20')
_rx9 = _re_hoist.compile('(official|sensitive|confidential|secret|restricted|internal|protect|classif|draft|unclassified|public)', 2)
_rx10 = _re_hoist.compile('(page|p\\.?|seite|\\ud398\\uc774\\uc9c0)?\\s*\\d+\\s*((of|/|\\u7684)\\s*\\d+)?\\s*', 2)
_rx11 = _re_hoist.compile('page\\s*\\d+\\s*of\\s*\\d+', 2)
_rx12 = _re_hoist.compile('[^\\W\\d_]{3}')
_rx13 = _re_hoist.compile('\\s+')

NUMFMT = {"1": "DIGIT", "a": "LATIN_SMALL", "A": "LATIN_CAPITAL", "i": "ROMAN_SMALL", "I": "ROMAN_CAPITAL",
          "가, 나, 다, ...": "HANGUL_SYLLABLE", "①, ②, ③, ...": "CIRCLED_DIGIT", "ㄱ, ㄴ, ㄷ, ...": "HANGUL_JAMO"}


_HCONV = []


def _caps_flag():
    return _hc_odf("caps")


def _chart_labels(sub):
    out = [" ".join("".join(p.itertext()).strip() for p in e.iter("{*}p")).strip() for e in sub.iter("{*}title", "{*}subtitle", "{*}footer") if ":chart:" in e.tag]
    return [x for x in dict.fromkeys(out) if x]


def _hc_odf(name):
    if not _HCONV:
        from ..structure import hconv
        _HCONV.append(hconv)
        globals()['_hc_odf'] = __import__("functools").partial(hconv, None)
    return _HCONV[0](None, name)


def _body_text(root):
    if _hc_odf("odtbodyns"):
        for b in (root.iter() if root is not None else []):
            if ln(b) == "body":
                for c in b:
                    if ln(c) == "text":
                        return c
                break
    return desc(root, "text")


def _drop_spacer_rows(grid):
    out = []
    for g in grid:
        empty = all(not any(k.get("text", "").strip() or k["t"] != "p" for k in c["kids"]) for c in g)
        borderless = all(c.get("bv") is not None and not c["bv"][2] and not c["bv"][3] for c in g)
        if g and empty and borderless and len(grid) > 2 and not any(c["rs"] > 1 for c in g):
            fire("r-spacer", "")
            continue
        out.append(g)
    return out


def _checkbox_shape(el):
    if any((x.text or "").strip() for x in el.iter()):
        return False
    w, h = length_pt(attr(el, "width", "")), length_pt(attr(el, "height", ""))
    return bool(w and h) and 6 <= w <= 30 and 6 <= h <= 30 and abs(w - h) <= 0.25 * max(w, h)


_LPT = _rx1
_LPU = {"cm": 28.3465, "mm": 2.83465, "in": 72.0, "pt": 1.0, "pc": 12.0, "px": 0.75}
_LPC = {}


def length_pt(v):
    r = _LPC.get(v)
    if r is None:
        r = length_pt0(v)
        if len(_LPC) > 20000:
            _LPC.clear()
        _LPC[v] = r
    return r


def length_pt0(v):
    m = _LPT.match(v or "")
    if not m:
        return 0.0
    x = float(m.group(1))
    return x * _LPU.get(m.group(2) or "pt", 1.0)


_CJK_CHAR = re.compile(r"[\u1100-\u11ff\u2e80-\u9fff\ua960-\ua97f\uac00-\ud7ff\uf900-\ufaff\uff00-\uffef]")
_ENUM_TAIL = re.compile(r"[;,]\s*(?:and/or|and|or)\s*$", re.I)

_BUILTIN = {"Title": (28.0, True), "Subtitle": (18.0, False)}


class Styles:
    def __init__(self, roots, units=False, builtin=False):
        self.units = units
        self.tab_every = 36.0
        self.st = {}
        self.lists = {}
        self.nofmt = set()
        self.nodigit = set()
        self.listedge = {}
        self.default_size = 12.0
        self.default_bold = False
        self.outline = {}
        self.lsn = set()
        for root in roots:
            if root is None:
                continue
            for o in root.iter("{*}outline-level-style", "{*}style"):
                if ln(o) == "outline-level-style":
                    _f = attr(o, "num-format")
                    if _f:
                        self.outline[int(attr(o, "level", "1") or 1)] = (_f, attr(o, "num-prefix", "") or "", attr(o, "num-suffix", "") or "",
                                                                          int(attr(o, "start-value", "1") or 1), int(attr(o, "display-levels", "1") or 1))
                elif ln(o) == "style" and attr(o, "list-style-name"):
                    self.lsn.add(attr(o, "name"))
            auto_ids = {x for a in root.iter("{*}automatic-styles") for x in a}
            for s in root.iter("{*}style", "{*}default-style", "{*}list-style"):
                n = ln(s)
                if n == "style":
                    sa = adict(s)
                    _ks = {}
                    for _c in s:
                        _ks.setdefault(ln(_c), _c)
                    tp = _ks.get("text-properties")
                    tpa = adict(tp) if tp is not None else None
                    pp = _ks.get("paragraph-properties")
                    ppa = adict(pp) if pp is not None else None
                    d = {"parent": sa.get("parent-style-name"), "name": sa.get("name"),
                         "display": sa.get("display-name") or sa.get("name"), "family": sa.get("family"),
                         "outline": sa.get("default-outline-level"),
                         "list": sa.get("list-style-name"), "auto": s in auto_ids}
                    if tp is not None:
                        if tpa.get("font-size") and tpa.get("font-size").endswith("pt"):
                            d["size"] = length_pt(tpa.get("font-size"))
                        elif self.units and _rx2.fullmatch(tpa.get("font-size") or ""):
                            d["size"] = round(length_pt(tpa.get("font-size")), 1)
                        elif tpa.get("font-size") and tpa.get("font-size").endswith("%"):
                            d["size_pct"] = float(tpa.get("font-size")[:-1])
                        if tpa.get("font-weight"):
                            d["bold"] = tpa.get("font-weight") in ("bold", "600", "700", "800", "900")
                        if tpa.get("font-style"):
                            d["italic"] = tpa.get("font-style") == "italic"
                        if tpa.get("text-underline-style"):
                            d["underline"] = tpa.get("text-underline-style") != "none"
                        if tpa.get("color"):
                            d["color"] = tpa.get("color")
                        if tpa.get("font-name"):
                            d["font"] = tpa.get("font-name")
                        if tpa.get("font-name-asian"):
                            d["fonta"] = tpa.get("font-name-asian")
                        if tpa.get("display") == "none":
                            d["hidden"] = True
                        tpos = (tpa.get("text-position") or "").split()
                        if tpos:
                            d["sup"] = tpos[0] == "super" or bool(_rx3.match(tpos[0]) and float(tpos[0][:-1]) > 0)
                        tt, fv = tpa.get("text-transform"), tpa.get("font-variant")
                        if (tt or fv) and _hc_odf("odtscaps"):
                            if tt:
                                d["caps"] = tt == "uppercase"
                        elif tt or fv:
                            d["caps"] = tt == "uppercase" or fv == "small-caps"
                    if pp is not None:
                        _ts = child(pp, "tab-stops")
                        if _ts is not None:
                            d["tabs"] = {(length_pt(attr(t, "position", "0")), {"center": "c", "right": "r", "char": "d"}.get(attr(t, "type"), "l")) for t in children(_ts)}
                        _ml = ppa.get("margin-left") or ppa.get("margin-start") or ppa.get("margin")
                        if _hc_odf("odtinherit"):
                            for _k, _v in (("left", _ml and length_pt(_ml)), ("align", ppa.get("text-align")), ("break", ppa.get("break-before") and ppa.get("break-before") == "page"),
                                           ("indent", ppa.get("text-indent") and length_pt(ppa.get("text-indent")))):
                                if _v is not None:
                                    d[_k] = _v
                        else:
                            d["left"] = length_pt(_ml or "0")
                            d["align"] = ppa.get("text-align", "")
                            d["break"] = ppa.get("break-before") == "page"
                            d["indent"] = length_pt(ppa.get("text-indent") or "0")
                        for _k, _v in (("above", ppa.get("margin-top") or ppa.get("margin")), ("below", ppa.get("margin-bottom") or ppa.get("margin"))):
                            if _v and not _v.endswith("%"):
                                d[_k] = length_pt(_v)
                    if sa.get("master-page-name"):
                        d["master"] = True
                    tcp = _ks.get("table-cell-properties")
                    tcpa = adict(tcp) if tcp is not None else None
                    if tcp is not None:
                        bv = []
                        for side in ("left", "right", "top", "bottom"):
                            b = tcpa.get("border-" + side) or tcpa.get("border")
                            bv.append(b is not None and "none" not in b and "hidden" not in b and
                                      not _rx4.match(b + " "))
                        d["bv"] = tuple(bv) if (tcpa.get("border") or tcpa.get("border-left")) else None
                        _bg = (tcpa.get("background-color") or "").lower()
                        if _bg and _bg not in ("transparent", "#ffffff", "#fff", "white"):
                            d["shade"] = _bg
                    grp_ = _ks.get("graphic-properties") if self.units else None
                    if grp_ is not None:
                        _ga = adict(grp_)
                        d["gfill"], d["gline"], d["ganchor"] = _ga.get("fill"), _ga.get("stroke"), _ga.get("textarea-vertical-align")
                    tcol = _ks.get("table-column-properties")
                    if tcol is not None and attr(tcol, "column-width"):
                        d["colw"] = length_pt(attr(tcol, "column-width"))
                    trp = _ks.get("table-row-properties")
                    if trp is not None and attr(trp, "row-height"):
                        d["rowh"] = length_pt(attr(trp, "row-height"))
                    tbp = _ks.get("table-properties")
                    if tbp is not None and attr(tbp, "display") == "false":
                        d["hidden_table"] = True
                    self.st[d["name"]] = d
                elif n == "default-style" and attr(s, "family") == "paragraph":
                    _dp = child(s, "paragraph-properties")
                    if _dp is not None and attr(_dp, "tab-stop-distance"):
                        self.tab_every = length_pt(attr(_dp, "tab-stop-distance")) or self.tab_every
                    tp = child(s, "text-properties")
                    if tp is not None and attr(tp, "font-size", "").endswith("pt"):
                        self.default_size = length_pt(attr(tp, "font-size"))
                    if tp is not None and _hc_odf("defbold") and attr(tp, "font-weight") in ("bold", "600", "700", "800", "900"):
                        self.default_bold = True
                elif n == "list-style":
                    lv = {}
                    for l in children(s):
                        k = int(attr(l, "level", "1") or 1)
                        if ln(l) == "list-level-style-number":
                            if attr(l, "num-format") == "" and not (attr(l, "num-prefix") or attr(l, "num-suffix")):
                                self.nofmt.add((attr(s, "name"), k))
                            if attr(l, "num-format") == "":
                                self.nodigit.add((attr(s, "name"), k))
                            lv[k] = ("num", attr(l, "num-format", "1") or "1", attr(l, "num-prefix", "") or "",
                                     attr(l, "num-suffix", "") or "", int(attr(l, "start-value", "1") or 1),
                                     int(attr(l, "display-levels", "1") or 1))
                        elif ln(l) == "list-level-style-bullet":
                            lv[k] = ("bullet", attr(l, "bullet-char", "•") or "•")
                        if ln(l) in ("list-level-style-number", "list-level-style-bullet", "list-level-style-image"):
                            lp = next((x for x in l if ln(x) == "list-level-properties"), None)
                            if lp is not None:
                                la = next((x for x in lp if ln(x) == "list-level-label-alignment"), None)
                                if la is not None and attr(la, "margin-left") is not None:
                                    self.listedge[(attr(s, "name"), k)] = length_pt(attr(la, "margin-left"))
                                elif attr(lp, "space-before") is not None or attr(lp, "min-label-width") is not None:
                                    self.listedge[(attr(s, "name"), k)] = length_pt(attr(lp, "space-before") or "0") + length_pt(attr(lp, "min-label-width") or "0")
                    self.lists[attr(s, "name")] = lv

        if builtin:
            for _name, (_size, _bold) in _BUILTIN.items():
                if _name not in self.st:
                    self.st[_name] = {"parent": None, "name": _name, "display": _name, "family": "paragraph", "outline": None, "list": None,
                                      "auto": False, "size": _size, "bold": _bold, "italic": False, "align": "center"}

    def resolve(self, name):
        rc = self.__dict__.setdefault("_rc", {})
        r = rc.get(name)
        if r is None:
            r = rc[name] = self._resolve(name)
        return dict(r)

    def _resolve(self, name):
        out = {"size": self.default_size, "bold": self.default_bold, "italic": False, "font": "", "color": "#000000", "underline": False}
        chain, seen = [], set()
        while name and name in self.st and name not in seen:
            seen.add(name)
            chain.append(self.st[name])
            name = self.st[name]["parent"]
        for s in chain[::-1]:
            for k in ("size", "bold", "italic", "font", "fonta", "color", "hidden", "underline", "caps", "sup"):
                if k in s:
                    out[k] = s[k]
            if "size_pct" in s:
                out["size"] = out["size"] * s["size_pct"] / 100.0
        return out

    def overlay(self, name):
        oc = self.__dict__.setdefault("_oc", {})
        r = oc.get(name)
        if r is None:
            r = oc[name] = self._overlay(name)
        return dict(r)

    def _overlay(self, name):
        out, chain, seen = {}, [], set()
        while name and name in self.st and name not in seen:
            seen.add(name)
            chain.append(self.st[name])
            name = self.st[name]["parent"]
        for s in chain[::-1]:
            for k in ("size", "bold", "italic", "font", "fonta", "hidden", "underline", "caps", "sup"):
                if k in s:
                    out[k] = s[k]
            if "size_pct" in s and "size" in out:
                out["size"] = out["size"] * s["size_pct"] / 100.0
        return out

    def prop(self, name, key):
        seen = set()
        while name and name in self.st and name not in seen:
            seen.add(name)
            if self.st[name].get(key) is not None:
                return self.st[name][key]
            name = self.st[name]["parent"]
        return None


def _unrepeat(tr):
    out = []
    for tc in children(tr):
        n = int(attr(tc, "number-columns-repeated", "1") or 1) if ln(tc) in ("table-cell", "covered-table-cell") else 1
        out.extend([tc] * max(1, min(200, n)))
    return out


class Ctx:
    def __init__(self):
        self.page = 1
        self.notes = []
        self.endnotes = []
        self.fn = 0
        self.en = 0
        self.counters = {}
        self.begun = False
        self.turned = set()

    def turn(self, kind):
        if not _hc_odf("odtturn"):
            self.page += 1
            return True
        new = self.begun and (not self.turned or kind in self.turned)
        if new:
            self.page += 1
            self.turned = {kind}
        elif self.begun:
            self.turned.add(kind)
        return new

    def printed(self):
        self.begun = True
        self.turned = set()


class OdfReader:
    def __init__(self, path):
        self.z = zipsalv.open_zip(path)
        self.names = set(self.z.namelist())
        self.content = parse_xml(self.z.read("content.xml"))
        self.styles_root = parse_xml(self.z.read("styles.xml")) if "styles.xml" in self.names else None
        _mime = ""
        try:
            _mime = self.z.read("mimetype").decode("ascii", "replace")
        except Exception:
            pass
        _pres = "presentation" in _mime
        self.st = Styles([self.styles_root, self.content], units=_pres and _hc_odf("odpsizeunit"),
                         builtin="opendocument.text" in _mime and _hc_odf("odtbuiltin"))
        self._outnum = None
        self.comments = []
        self.warnings = []
        self._lb = [[0, 0]]
        self._runs = []
        self._ul = [0, 0]
        self._chk = False
        self._fonts = {}
        self._rep_tb = set()
        self._filled = None

    def inline_span(self, el, ctx, buf, links, sizes, objs, pstyle, span_style):
        self.inline(el, ctx, buf, links, sizes, objs, pstyle, span_style)

    def inline(self, el, ctx, buf, links, sizes, objs, pstyle, span_style=None):
        def add(s, style_name=span_style):
            if not s:
                return
            buf.append(s)
            st = self.st.resolve(pstyle)
            for sn in (span_style if isinstance(span_style, tuple) else (span_style,)):
                if sn and sn != pstyle:
                    st = dict(st, **self.st.overlay(sn))
            if st.get("hidden"):
                buf.pop()
                return
            if st.get("sup") and _hc_odf("pseudofn") and _rx5.fullmatch(s.strip()):
                from ..structure import sup_wrap
                buf[-1] = s = sup_wrap(s)
            if st.get("caps") and _caps_flag() and s != s.upper() and not (getattr(self, "_odp", False) and _hc_odf("odpnocaps")):
                buf[-1] = s = s.upper()
                fire("s-caps", s)
            k = (st["size"], st["bold"])
            sizes[k] = sizes.get(k, 0) + len(s.strip())
            self._lb[-1][0 if st["bold"] else 1] += len(s.strip())
            if s.strip():
                self._runs.append((bool(st["bold"]), bool(_rx6.search(s))))
            f = (st.get("fonta") if 2 * len(_CJK_CHAR.findall(s)) >= len(s.strip()) else None) or st.get("font")
            self._fonts[f] = self._fonts.get(f, 0) + len(s.strip())
            self._ul[1] += len(s.strip())
            if st.get("underline"):
                self._ul[0] += len(s.strip())
        if el.text:
            add(el.text)
        for c in el:
            n = ln(c)
            if n == "span":
                sub = []
                sn = attr(c, "style-name")
                chain = (span_style if isinstance(span_style, tuple) else ((span_style,) if span_style else ())) + ((sn,) if sn else ())
                self.inline(c, ctx, sub, links, sizes, objs, pstyle, chain or None)
                buf.append("".join(sub))
            elif n == "a":
                sub = []
                self.inline(c, ctx, sub, links, sizes, objs, pstyle, span_style)
                t = "".join(sub)
                buf.append(t)
                href = attr(c, "href", "")
                if href.startswith(("http", "mailto")) and t.strip():
                    links.append((t.strip(), href))
            elif n == "s":
                add(" " * int(attr(c, "c", "1") or 1))
            elif n == "tab":
                add("\t")
            elif n == "line-break":
                add("\n")
                self._lb.append([0, 0])
            elif n == "soft-page-break":
                if any(self._runs):
                    ctx.printed()
                ctx.turn("soft")
            elif n == "note":
                cls = attr(c, "note-class", "footnote")
                if cls == "footnote":
                    ctx.fn += 1
                    mark = "[^%d]" % ctx.fn
                else:
                    ctx.en += 1
                    mark = "[^e%d]" % ctx.en
                buf.append(mark)
                tmp = []
                self.container(child(c, "note-body"), Ctx(), tmp)
                txt = " ".join(b.get("text", "") for b in tmp if b["t"] == "p").strip()
                nb = {"t": "p", "text": "%s: %s" % (mark, txt), "role": "footnote" if cls == "footnote" else "endnote",
                      "style": {}}
                (ctx.notes if cls == "footnote" else ctx.endnotes).append(nb)
            elif n == "annotation":
                t = " ".join(x.text or "" for x in c.iter() if ln(x) in ("p", "span") and x.text).strip()
                if t:
                    self.comments.append({"text": t, "page": ctx.page})
            elif n == "frame":
                for b in self.frame(c, ctx):
                    objs.append((len("".join(buf)), b))
            elif n in ("custom-shape", "rect") and os.environ.get("ATPARSER_ODF_CHK", "1") != "0" and self._ul[1] == 0 and _checkbox_shape(c):
                self._chk = True
            elif n in ("custom-shape", "rect", "ellipse", "polygon") and not getattr(self, "_odp", False) and getattr(ctx, "main", False) \
                    and _hc_odf("odtshapep") and any(ln(x) in ("p", "list") for x in c):
                kids, at, here = [], self._place(c), self._npara
                ctx.nonum = getattr(ctx, "nonum", 0) + 1
                self.container(c, ctx, kids)
                self._npara = here
                ctx.nonum -= 1
                if any((k.get("text") or "").strip() or k["t"] != "p" for k in kids):
                    _y = length_pt(attr(c, "y", "") or "")
                    _at = len("".join(buf))
                    if _at == 0 and _y is not None and _y >= 18:
                        _at = 1
                    objs.append((_at, {"t": "box", "kids": kids, "shape": "textbox", "page": ctx.page, **at}))
                    fire("odt-shapep", "")
            elif n == "drop-down" and any(ln(x) == "label" for x in c):
                labs = [x for x in c if ln(x) == "label"]
                sel = next((x for x in labs if attr(x, "current-selected") == "true"), labs[0])
                add(attr(sel, "value") or "")
            elif n in ("change", "change-start", "change-end", "bookmark", "bookmark-start", "bookmark-end",
                       "reference-mark", "annotation-end", "soft-page-break"):
                pass
            elif n in ("sequence", "date", "time", "page-number", "chapter", "file-name", "user-defined",
                       "variable-get", "bibliography-mark", "ruby", "ruby-base", "meta", "text-input", "drop-down"):
                sub = []
                self.inline(c, ctx, sub, links, sizes, objs, pstyle)
                buf.append("".join(sub))
            elif n == "ruby-text":
                pass
            else:
                sub = []
                self.inline(c, ctx, sub, links, sizes, objs, pstyle)
                buf.append("".join(sub))
            if c.tail:
                add(c.tail)

    _npara = 0

    def _place(self, sh):
        v = [attr(sh, k) for k in ("x", "y", "width", "height")]
        top = [g for g in sh.iterancestors() if ln(g) == "g"][-1:] or [sh]
        return {} if None in v else {"at": ((self._npara, attr(top[0], "anchor-type")), *map(length_pt, v))}

    def para(self, p, ctx, list_info=None):
        self._npara += 1
        sname = attr(p, "style-name")
        if self.st.prop(sname, "break") or (self.st.prop(sname, "master") and _hc_odf("odtturn")):
            if ctx.turn("hard") or ctx.begun:
                ctx.pbflag = True
        buf, links, sizes, objs = [], [], {}, []
        outer = self._ul, self._runs, self._lb, self._chk, self._fonts
        self._ul = [0, 0]
        self._runs = []
        self._lb = [[0, 0]]
        self._chk = False
        self._fonts = {}
        self.inline(p, ctx, buf, links, sizes, objs, sname)
        ctx.printed()
        if self._chk and not list_info and ln(p) != "h":
            list_info = {"level": 0, "ordered": False, "marker": "•", "explicit": True}
        raw = "".join(buf)
        text = _clean(raw)
        st = self.st.resolve(sname)
        if sizes:
            sz, b = max(sizes, key=sizes.get)
            if b and _hc_odf("odtmixbold") and ln(p) != "h":
                rb = [r for r in self._runs]
                fb = next((k for k, r in enumerate(rb) if r[0]), None)
                lb_ = next((k for k in range(len(rb) - 1, -1, -1) if rb[k][0]), None)
                if fb == 0 and lb_ == len(rb) - 1 and any((not r[0]) and r[1] for r in rb[fb:lb_ + 1]):
                    b = False
                    fire("odt-mixbold", text[:60])
            st = dict(st, size=sz, bold=b)
        if any(self._fonts.values()) and _hc_odf("odtrunfont"):
            st = dict(st, font=max(self._fonts, key=self._fonts.get) or "")
        res = []
        if ln(p) == "h" and not list_info and _hc_odf("odtoutl2") and getattr(ctx, "main", False):
            if self._outnum is None:
                self._outnum = odfoutline.OutlineNumbers(self.content, self.styles_root)
            _lab = self._outnum.label(p, text)
            if _lab:
                text = _lab + " " + text
        if text.strip():
            _enum, self._enum = getattr(self, "_enum", False), _ENUM_TAIL.search(text) is not None
            blk = {"t": "p", "text": text, "role": "paragraph", "page": ctx.page, "links": links or None,
                   "style": {"size": st["size"], "bold": st["bold"], "italic": st["italic"], "font": st["font"],
                             "underline": self._ul[1] > 0 and self._ul[0] >= 0.9 * self._ul[1]},
                   "pinfo": {"left": self._left(sname), "align": (self.st.prop(sname, "align") or "").upper(),
                             "style_name": (self._named_parent(sname) if _hc_odf("odtstyname") else self.st.prop(sname, "display")) or "",
                             "pstyle": self._named_parent(sname), "auto": self.st.prop(sname, "display") or ""}}
            if "\t" in raw.rstrip("\t ") and ln(p) != "h" and not list_info:
                if "\t" in raw.strip("\t "):
                    blk["cols"] = [_clean(x) for x in _rx7.split(raw.strip())]
                _f = self.st.prop(sname, "indent") or 0.0
                blk["tabs"] = tabstops.stated(raw, _rx7, self.st.prop(sname, "tabs") or set(), self.st.tab_every, _f, 0.0 if _f < 0 else None, st.get("font") or "")
            if ln(p) == "h" and not list_info and _hc_odf("odtoutl") and not _hc_odf("odtauth"):
                _lab = self._outline_label(p, sname, ctx)
                if _lab:
                    blk["text"] = text = _lab + " " + text
            if ln(p) == "h" and self._body_like(sname, text):
                blk["_hbody"] = min(6, int(attr(p, "outline-level", "1") or 1))
            if ln(p) == "h" and not self._body_like(sname, text):
                blk["outline"] = min(6, int(attr(p, "outline-level", "1") or 1))
                blk["_authlv"] = blk["outline"]
                parts = [x.strip() for x in text.split("\n")]
                if 1 < len(parts) <= 3 and all(parts) and not any(x[:1].islower() for x in parts[1:]):
                    if _hc_odf("lbjoin") and sum(len(x) for x in parts) <= 160 and all(len(x) <= 100 for x in parts):
                        blk["text"] = " ".join(" ".join(x.split()) for x in parts)
                    else:
                        res.extend(dict(blk, text=x) for x in parts)
                        blk = None
            elif list_info and list_info.get("ordered") and ln(p) == "p" and _hc_odf("odtlisth") and self._list_heading_lvl(sname, text) and not (_enum and _hc_odf("lbexpl2")):
                blk["outline"] = self._list_heading_lvl(sname, text)
                if list_info.get("ordered"):
                    blk["text"] = list_info["marker"] + " " + text
                fire("odt-listh", text[:60], level=blk["outline"])
            elif list_info:
                blk["list"] = list_info
                if list_info.get("ordered"):
                    blk["text"] = list_info["marker"] + " " + text
            elif ln(p) == "p" and _hc_odf("bflead") and "\n" in text.strip() and "cols" not in blk:
                lb = [x for x in self._lb if x[0] + x[1]]
                lines = [x.strip() for x in text.split("\n") if x.strip()]
                if len(lb) == len(lines) >= 2 and lb[0][0] and not lb[0][1] and not any(x[0] for x in lb[1:]) \
                        and len(lines[0]) <= 80 and not lines[0].endswith((".", ",", ";")):
                    fire("s-bflead", lines[0][:80])
                    head = dict(blk, text=lines[0], style=dict(blk["style"], bold=True))
                    blk = dict(blk, text="\n".join(lines[1:]), style=dict(blk["style"], bold=False))
                    res.append(head)
            if blk is not None and not res and _hc_odf("lnsplit") and ln(p) == "p" and "outline" not in blk and "list" not in blk \
                    and "cols" not in blk and "\n" in text.strip():
                rl = raw.split("\n")
                if len(rl) == len(self._lb):
                    n_ = len(rl)
                    cand = []
                    for k in range(n_):
                        t_ = rl[k].strip()
                        lbk = self._lb[k]
                        _own = _hc_odf("odtlongline") and k + 1 < n_ and not rl[k + 1].strip()
                        if not (lbk[0] > 0 and lbk[1] == 0 and 2 <= len(t_) <= (250 if _own else 80) and (_own or len(t_.split()) <= 12)
                                and not t_.endswith((".", ",", ";", ":")) and not t_[:1].islower()):
                            continue
                        if k > 0 and rl[k - 1].strip():
                            continue
                        if k + 1 < n_ and rl[k + 1].strip() and self._lb[k + 1][0] > 0:
                            continue
                        if k == 0 and not any(x.strip() for x in rl[1:]):
                            continue
                        cand.append(k)
                    if cand:
                        pieces, a = [], 0
                        for k in cand + [n_]:
                            if k > a:
                                body = "\n".join(x.strip() for x in rl[a:k]).strip()
                                if body:
                                    pieces.append(dict(blk, text=_clean(body), style=dict(blk["style"], bold=False)))
                            if k < n_:
                                pieces.append(dict(blk, text=_clean(rl[k]), style=dict(blk["style"], bold=True)))
                            a = k + 1
                        fire("s-lnsplit", text[:60])
                        res.extend(pieces)
                        blk = None
            if blk is not None and "outline" not in blk and ln(p) == "p" and sname in self.st.st and \
                    not self.st.st[sname].get("auto") and self.st.st[sname].get("outline") is None:
                io = self.st.prop(sname, "outline")
                if io is not None and str(io).isdigit() and 1 <= int(io) <= 6:
                    blk["inh_outline"] = int(io)
                    blk["_authlv"] = int(io)
            if blk is not None and ln(p) == "p" and "outline" not in blk and "inh_outline" not in blk and sname in self.st.st and self.st.st[sname].get("auto"):
                io = self.st.prop(sname, "outline")
                if io is not None and str(io).isdigit() and 1 <= int(io) <= 6:
                    blk["xf_outline"] = int(io)
                    blk["_authlv"] = int(io)
            if blk is not None and ln(p) == "p" and "_authlv" not in blk and sname in self.st.st:
                _io = self.st.prop(sname, "outline")
                if _io is not None and str(_io).isdigit() and 1 <= int(_io) <= 6:
                    blk["_authlv"] = int(_io)
            disp = (self.st.prop(sname, "display") or "").lower()
            if disp in ("title",) and "outline" not in blk:
                blk["outline"] = 1
                blk["_titled"] = True
            if blk is not None and ln(p) == "p" and "outline" not in blk and _hc_odf("odtuntitle"):
                _s, _seen = sname, set()
                while _s and _s in self.st.st and _s not in _seen:
                    _seen.add(_s)
                    _d = self.st.st[_s]
                    _nm = [_rx8.sub("", x).lower() for x in (_s, "" if _d.get("auto") else (_d.get("display") or ""))]
                    if any(x in ("title", "titletext") for x in _nm):
                        blk["title_style"] = True
                    if (_s or "").strip().lower() == "title" or (not _d.get("auto") and (_d.get("display") or "").strip().lower() == "title"):
                        blk["title_builtin"] = True
                        break
                    _s = _d.get("parent")
            if blk is not None:
                res.append(blk)
        pre = [o for pos, o in objs if pos == 0]
        post = [o for pos, o in objs if pos > 0]
        self._ul, self._runs, self._lb, self._chk, self._fonts = outer
        return pre + res + post

    def _left(self, sname):
        left = self.st.prop(sname, "left") or 0
        return left + min(0.0, self.st.prop(sname, "indent") or 0.0) if _hc_odf("odtfirstline") else left

    def _named_parent(self, sname):
        seen = set()
        while sname and sname in self.st.st and sname not in seen:
            seen.add(sname)
            d = self.st.st[sname]
            if not d.get("auto"):
                return (d.get("display") or "")
            sname = d.get("parent")
        return ""

    def _outline_label(self, p, sname, ctx):
        ol = self.st.outline
        if not ol or getattr(ctx, "nonum", 0) or not getattr(ctx, "main", False):
            return ""
        s, seen = sname, set()
        while s and s not in seen:
            if s in self.st.lsn:
                return ""
            seen.add(s)
            s = (self.st.st.get(s) or {}).get("parent")
        lvl = min(10, int(attr(p, "outline-level", "1") or 1))
        if lvl not in ol:
            return ""
        if attr(p, "is-list-header") == "true" or attr(p, "restart-numbering") == "true":
            pass
        cn = ctx.__dict__.setdefault("outl_cnt", {})
        cn[lvl] = cn.get(lvl, ol[lvl][3] - 1) + 1
        for k in list(cn):
            if k > lvl:
                del cn[k]
        nums = []
        for d in range(lvl - ol[lvl][4] + 1, lvl + 1):
            if d in ol:
                nums.append(numfmt.fmt(cn.get(d, ol[d][3]), NUMFMT.get(ol[d][0], "DIGIT")))
        return ol[lvl][1] + ".".join(nums) + ol[lvl][2] if nums else ""

    def _list_heading_lvl(self, sname, text):
        io = self.st.prop(sname, "outline")
        if io is not None and str(io).isdigit() and 1 <= int(io) <= 6 and len(text) <= 120 and not text.rstrip().endswith((".", ",", ";", ":")) and "\n" not in text.strip():
            if _ENUM_TAIL.search(text) and _hc_odf("lbexpl2"):
                return 0
            return int(io)
        return 0

    def _body_like(self, sname, text):
        st = self.st.resolve(sname)
        return (abs(st["size"] - self.st.default_size) < 0.6 and not st["bold"] and len(text) > 80)

    def list(self, el, ctx, out, level, lstyle, above=None):
        lstyle = attr(el, "style-name") or lstyle
        if level == 0 and attr(el, "continue-numbering") == "true" and attr(el, "continue-list") is None and lstyle:
            from ..structure import hconv
            lvs = self.st.lists.get(lstyle, {})
            def _depth(x, d=0):
                its = [c for c in children(x) if ln(c) in ("list-item", "list-header")]
                if not its or any(ln(c) in ("p", "h") for c in children(its[0])):
                    return d
                sub = [c for c in children(its[0]) if ln(c) == "list"]
                return _depth(sub[0], d + 1) if sub else d
            if hconv(None, "odfsig") and any(v[0] == "num" for v in lvs.values()):
                sig = tuple(sorted((k, v) for k, v in lvs.items() if v[0] == "num"))
                sm = ctx.__dict__.setdefault("sigmap", {})
                canon = sm.setdefault(sig, lstyle)
                if _depth(el) >= 1:
                    lstyle = canon
        lv = self.st.lists.get(lstyle, {}).get(level + 1, ("bullet", "•"))
        key = (lstyle, level)
        hide = _hc_odf("odtnofmt") and not getattr(self, "_odp", False)
        if attr(el, "continue-numbering") not in ("true",) and level == 0 and attr(el, "continue-list") is None:
            for k in list(ctx.counters):
                if k[0] == lstyle:
                    del ctx.counters[k]
        for item in children(el):
            if ln(item) not in ("list-item", "list-header"):
                continue
            sv = attr(item, "start-value")
            if sv and sv.isdigit() and lv[0] == "num" and not getattr(self, "_odp", False) and _hc_odf("odtstart"):
                own = any(ln(c) in ("p", "h") for c in children(item))
                ctx.counters = {k: v for k, v in ctx.counters.items() if k[0] != lstyle or k[1] <= level}
                ctx.counters[key] = (1 if sv == above else int(sv)) - (1 if own else 0)
            first = True
            for c in children(item):
                n = ln(c)
                if n in ("p", "h"):
                    info = run0 = None
                    if first and ln(item) == "list-item":
                        if lv[0] == "num" and getattr(self, "_odp", False) and _hc_odf("odpnumrun"):
                            run0 = (dict(ctx.__dict__.get("numrun", {})), dict(ctx.counters))
                        if lv[0] == "num" and getattr(self, "_odp", False) and _hc_odf("odpnofmt") and (lstyle, level + 1) in self.st.nofmt:
                            for k in list(ctx.counters):
                                if k[0] == lstyle and k[1] > level:
                                    del ctx.counters[k]
                            info = {"level": level, "ordered": False, "marker": "•", "explicit": True}
                        elif lv[0] == "num":
                            if getattr(self, "_odp", False) and _hc_odf("odpnumrun"):
                                self._num_run(ctx, key, lv, attr(item, "start-value"))
                            else:
                                ctx.counters[key] = ctx.counters.get(key, lv[4] - 1) + 1
                                for d in range(level if _hc_odf("odtstart") and not getattr(self, "_odp", False) else 0):
                                    lvd = self.st.lists.get(lstyle, {}).get(d + 1)
                                    if lvd and lvd[0] == "num":
                                        ctx.counters.setdefault((lstyle, d), lvd[4])
                            for k in list(ctx.counters):
                                if k[0] == lstyle and k[1] > level:
                                    del ctx.counters[k]
                            nums = []
                            for d in range(level - lv[5] + 1, level + 1):
                                if (lstyle, d + 1) in self.st.nodigit and hide:
                                    continue
                                lvd = self.st.lists.get(lstyle, {}).get(d + 1, lv)
                                f = NUMFMT.get(lvd[1] if lvd[0] == "num" else "1", "DIGIT")
                                nums.append(numfmt.fmt(ctx.counters.get((lstyle, d), 1), f))
                            mark = lv[2] + ".".join(nums) + lv[3]
                            info = {"level": level, "ordered": True, "marker": mark, "explicit": True} if mark or not hide else None
                        else:
                            info = {"level": level, "ordered": False, "marker": lv[1], "explicit": True}
                            if getattr(self, "_odp", False):
                                for d_ in [k for k in ctx.__dict__.get("numrun", {}) if k >= level]:
                                    del ctx.numrun[d_]
                    i0 = len(out)
                    out.extend(self.para(c, ctx, info))
                    if len(out) == i0 and run0 is not None:
                        ctx.numrun, ctx.counters = run0
                    if info is not None and getattr(self, "_odp", False) and _hc_odf("odpedge") and (lstyle, level + 1) in self.st.listedge:
                        _pl = self.st.prop(attr(c, "style-name"), "left") if attr(c, "style-name") else 0
                        for b_ in out[i0:]:
                            if b_.get("list") is not None and b_["list"] is not None and "_vl" not in b_:
                                b_["_vl"] = self.st.listedge[(lstyle, level + 1)] + (_pl or 0.0)
                                break
                    first = False
                elif n == "list":
                    self.list(c, ctx, out, level + 1, lstyle, sv)
                elif n == "table":
                    t = self.table(c, ctx)
                    if t:
                        out.extend(t["items"] if t["t"] == "multi" else [t])

    @staticmethod
    def _num_run(ctx, key, lv, start):
        level = key[1]
        run = ctx.__dict__.setdefault("numrun", {})
        for d in [d for d in run if d > level]:
            del run[d]
        sig = (lv[1], lv[2], lv[3], lv[5])
        st = int(start) if start and str(start).isdigit() else None
        cur = run.get(level)
        if cur is not None and cur[0] == sig and (st is None or st == cur[1]):
            n, first = cur[2] + 1, cur[1]
        else:
            n = first = st if st is not None else lv[4]
        run[level] = (sig, first, n)
        ctx.counters[key] = n

    def _gap(self, c, res, at, out, i0):
        sname = attr(c, "style-name")
        if not res:
            return [i0, at[1] + 1 if at[0] == i0 else 1, 0]
        if at[0] == i0:
            size = (res[0].get("style") or {}).get("size") or 12.0
            res[0]["gap"] = at[1] + int((max(0, at[2]) + max(0, self.st.prop(sname, "above") or 0)) / (0.9 * size))
        return [len(out), 0, self.st.prop(sname, "below") or 0]

    def container(self, el, ctx, out, top=False):
        if el is None:
            return
        gap = [len(out), 0, 0]
        for c in children(el):
            n = ln(c)
            if n in ("p", "h"):
                i0 = len(out)
                res_ = self.para(c, ctx)
                out.extend(res_)
                gap = self._gap(c, res_, gap, out, i0)
                if top and getattr(ctx, "pbflag", False):
                    for b in out[i0:]:
                        b["pbrk"] = True
                    if not res_ and _hc_odf("tabsep24"):
                        ctx.gappb = True
                    ctx.pbflag = False
                if top and _hc_odf("tabsep24"):
                    if res_:
                        ctx.gapn, ctx.gappb = 0, False
                    else:
                        ctx.gapn = getattr(ctx, "gapn", 0) + 1
                if top and ctx.notes:
                    for nb in ctx.notes:
                        nb["page"] = ctx.page
                    out.extend(ctx.notes)
                    ctx.notes = []
            elif n == "list":
                self.list(c, ctx, out, 0, None)
                ctx.pbflag = False
            elif n == "table":
                pb0 = getattr(ctx, "pbflag", False)
                ctx.pbflag = False
                t = self.table(c, ctx)
                if t:
                    if top and pb0:
                        (t["items"][0] if t["t"] == "multi" else t)["pbrk"] = True
                    if top and _hc_odf("tabsep24"):
                        (t["items"][0] if t["t"] == "multi" else t).update(gapn=getattr(ctx, "gapn", 0), gappb=getattr(ctx, "gappb", False))
                        ctx.gapn, ctx.gappb = 0, False
                    out.extend(t["items"] if t["t"] == "multi" else [t])
                ctx.pbflag = False
            elif n in ("section", "index-body", "table-of-content", "illustration-index", "alphabetical-index",
                       "user-index", "bibliography", "deletion"):
                if n == "deletion":
                    continue
                self.container(c, ctx, out, top)
            elif n == "soft-page-break":
                ctx.turn("soft")
                if top:
                    ctx.pbflag = True
            elif n == "frame":
                out.extend(self.frame(c, ctx))
            elif n == "tracked-changes":
                pass

    def _drop_slivers(self, tbl, grid, ncols):
        widths = []
        for el in tbl.iter("{*}table-column"):
            if ln(el) == "table-column":
                p = el.getparent()
                while p is not None and ln(p) != "table":
                    p = p.getparent()
                if p is tbl:
                    widths.extend([self.st.prop(attr(el, "style-name"), "colw") or 0.0]
                                  * min(int(attr(el, "number-columns-repeated", "1") or 1), 1024))
        if len(widths) != ncols or sum(widths) <= 0:
            return grid, ncols
        tot = sum(widths)
        full = {c["c"] for g in grid for c in g if c["cs"] == 1 and c["kids"]}
        drop = {j for j, w in enumerate(widths) if w < (0.01 if _hc_odf("sliver24o") else 0.015) * tot and j not in full}
        if not drop or len(drop) >= ncols:
            return grid, ncols
        newc, k = {}, 0
        for j in range(ncols):
            newc[j] = k
            if j not in drop:
                k += 1
        for g in grid:
            for c in g[:]:
                covered = [j for j in range(c["c"], c["c"] + c["cs"]) if j not in drop]
                if not covered:
                    g.remove(c)
                    continue
                c["cs"] = len(covered)
                c["c"] = newc[covered[0]]
        fire("r-sliver", "odf", dropped=len(drop))
        return grid, ncols - len(drop)

    def table(self, tbl, ctx):
        page0 = ctx.page
        rows = []
        for el in tbl.iter("{*}table-row"):
            if ln(el) == "table-row":
                p = el.getparent()
                while p is not None and ln(p) != "table":
                    p = p.getparent()
                if p is tbl:
                    rows.append(el)
        hdr, hdr_keep = set(), []
        for el in tbl.iter("{*}table-header-rows"):
            if ln(el) == "table-header-rows":
                for r in el:
                    hdr_keep.append(r)
                    hdr.add(id(r))
        _odpk = getattr(self, "_odp", False) and _hc_odf("odpgridkeep")
        if _odpk:
            rows = [tr for tr in rows for _ in range(max(1, min(200, int(attr(tr, "number-rows-repeated", "1") or 1))))]
        grid, occ = [], set()
        for r, tr in enumerate(rows):
            c = 0
            row = []
            for tc in (_unrepeat(tr) if _odpk else children(tr)):
                n = ln(tc)
                if n == "covered-table-cell":
                    continue
                if n != "table-cell":
                    continue
                while (r, c) in occ:
                    c += 1
                cs = int(attr(tc, "number-columns-spanned", "1") or 1)
                rs = int(attr(tc, "number-rows-spanned", "1") or 1)
                kids = []
                ctx.nonum = getattr(ctx, "nonum", 0) + 1
                nr_ = ctx.__dict__.pop("numrun", None)
                self.container(tc, ctx, kids)
                ctx.__dict__.pop("numrun", None)
                if nr_ is not None:
                    ctx.numrun = nr_
                ctx.nonum -= 1
                if not kids and _hc_odf("odfval"):
                    vt = attr(tc, "value-type", "") or ""
                    v = attr(tc, {"date": "date-value", "time": "time-value", "boolean": "boolean-value"}.get(vt, "value"), "")
                    if v:
                        kids = [{"t": "p", "text": v, "role": "paragraph", "page": ctx.page}]
                bv = self.st.prop(attr(tc, "style-name"), "bv")
                row.append({"r": r, "c": c, "rs": rs, "cs": cs, "header": id(tr) in hdr, "kids": kids, "bv": bv})
                _sh = self.st.prop(attr(tc, "style-name"), "shade")
                if _sh:
                    row[-1]["shade"] = _sh
                for a in range(rs):
                    for b in range(cs):
                        occ.add((r + a, c + b))
                c += cs
            grid.append(row)
        if not any(grid):
            return None
        ncols = max((x["c"] + x["cs"] for g in grid for x in g), default=0)
        if _hc_odf("odfsliver") and not _odpk:
            grid, ncols = self._drop_slivers(tbl, grid, ncols)
        if not _odpk and not any(c["rs"] > 1 for g in grid for c in g) and not any(ln(x) == "soft-page-break" for x in tbl.iter()):
            keep = _drop_spacer_rows(grid)
            if len(keep) != len(grid):
                grid = keep
                for ri, g in enumerate(grid):
                    for c in g:
                        c["r"] = ri
        if _hc_odf("odttailrows") and not _odpk and len(grid) > 2 and not any(c["rs"] > 1 for g in grid for c in g) and not any(ln(x) == "soft-page-break" for x in tbl.iter()):
            _e = lambda g: all(not any(k.get("text", "").strip() or k["t"] != "p" for k in c["kids"]) for c in g)
            _n = len(grid)
            while _n > 1 and _e(grid[_n - 1]):
                _n -= 1
            if _n < len(grid) and not _e(grid[0]):
                fire("r35-odttailrows", "", dropped=len(grid) - _n)
                grid = grid[:_n]
        breaks = [k for k, tr in enumerate(rows) if k and any(ln(x) == "soft-page-break" for x in
                  [tr.getprevious()] if tr.getprevious() is not None)]
        breaks = [k for k in breaks if not any(c["r"] < k < c["r"] + c["rs"] for g in grid for c in g)]
        if breaks:
            from ..structure import page_cut_keep
            breaks = page_cut_keep(grid, breaks)
        if breaks:
            nh = sum(1 for tr in rows if id(tr) in hdr)
            if _hc_odf("tbhdrall") and nh >= breaks[0]:
                nh = 0
            parts, last = [], 0
            for k in breaks + [len(grid)]:
                seg = grid[last:k]
                if last and nh and not _hc_odf("tabhdr24"):
                    seg = [[dict(c) for c in g] for g in grid[:nh]] + seg
                for ri, g in enumerate(seg):
                    for c in g:
                        c["r"] = ri
                parts.append({"t": "table", "rows": seg, "ncols": ncols, "kind": "native", "page": ctx.page, "cont": bool(last)})
                ctx.page += 1 if k < len(grid) else 0
                last = k
            fire("r-tablebreak", "", parts=len(parts))
            return {"t": "multi", "items": parts}
        if _hc_odf("odttitlebox") and len(grid) == 1 and len(grid[0]) == 1 and grid[0][0]["rs"] == 1 and grid[0][0]["cs"] == 1:
            _ne = [x for x in grid[0][0]["kids"] if x.get("t") == "p" and (x.get("text") or "").strip()]
            if len(_ne) == 1 and all(x is _ne[0] or (x.get("t") == "p" and not (x.get("text") or "").strip()) for x in grid[0][0]["kids"]):
                _ne[0]["_bxn"] = 1
        out_ = {"t": "table", "rows": grid, "ncols": ncols, "kind": "native",
                "page": page0 if _hc_odf("tabpage0") else ctx.page}
        if _odpk and len(grid) > 1 and ncols > 1:
            out_["slide_grid"] = True
        return out_

    def frame(self, fr, ctx):
        out = []
        title = " ".join(x.text or "" for x in fr if ln(x) in ("title", "desc") and x.text).strip()
        tb = child(fr, "text-box")
        if tb is not None and self._rep_tb and self._tb_sig(tb, fr) in self._rep_tb:
            from .. import chromecap as _cc
            _y, _ph = length_pt(attr(fr, "y")), self._page_h()
            _cc.add("footer" if (_ph and _y and _y >= _ph / 2) else "header", " ".join("".join(tb.itertext()).split()))
            return out
        if tb is not None:
            kids, at, here = [], self._place(fr), self._npara
            ctx.nonum = getattr(ctx, "nonum", 0) + 1
            _own = self._ul, self._runs, self._lb, self._chk
            self.container(tb, ctx, kids)
            self._npara = here
            self._ul, self._runs, self._lb, self._chk = _own
            ctx.nonum -= 1
            _ne = [x for x in kids if x.get("t") == "p" and (x.get("text") or "").strip()]
            if len(_ne) == 1 and all(x is _ne[0] or (x.get("t") == "p" and not (x.get("text") or "").strip()) for x in kids) and _hc_odf("odttitlebox"):
                _ne[0]["_bxn"] = 1
            if kids:
                out.append({"t": "box", "kids": kids, "shape": "textbox", "page": ctx.page, **at})
            return out
        obj = child(fr, "object")
        if obj is not None:
            href = (attr(obj, "href", "") or "").lstrip("./").rstrip("/")
            sub = parse_xml(self.z.read(href + "/content.xml")) if href + "/content.xml" in self.names else None
            if sub is not None and desc(sub, "chart") is not None:
                b = {"t": "figure", "kind": "chart", "alt": title, "src": href, "page": ctx.page}
                from .ooxml_chart import label_blocks
                lines = label_blocks(_chart_labels, sub, page=ctx.page)
                if getattr(self, "_odp", False) and _hc_odf("odpchart"):
                    try:
                        from .ooxml_chart import chart_label_lines, chart_xml_to_table
                        from .ppt_native import odf_chart_to_ooxml
                        cx = odf_chart_to_ooxml(self.z.read(href + "/content.xml"))
                        tab, _ttl = chart_xml_to_table(cx, display=True)
                        if tab:
                            b["data"] = tab
                            return (lines or [{"t": "p", "text": x, "role": "paragraph", "in_diagram": True, "chart_lbl": True, "page": ctx.page}
                                              for x in (chart_label_lines(cx) if _hc_odf("odpcharttl") else [])]) + [b]
                    except Exception:  # noqa: BLE001
                        b.pop("data", None)
                t = desc(sub, "table")
                if t is not None:
                    tab = self.table(t, Ctx())
                    if tab:
                        tab["kind"] = "chart data"
                        b["data"] = tab
                ttl = desc(sub, "title")
                if ttl is not None and not b["alt"] and not lines:
                    b["alt"] = " ".join(x.text or "" for x in ttl.iter() if x.text).strip()
                out += lines + [b]
            elif sub is not None and desc(sub, "math") is not None:
                from ..mathml import mathml_to_latex
                out.append({"t": "eq", "latex": mathml_to_latex(desc(sub, "math")), "display": True, "page": ctx.page})
            else:
                out.append({"t": "figure", "kind": "ole", "alt": title, "src": href or None, "page": ctx.page})
            return out
        img = child(fr, "image")
        if img is not None:
            out.append({"t": "figure", "kind": "image", "alt": title, "src": attr(img, "href"), "page": ctx.page})
            wh = [re.match(r"([\d.]+)\s*([a-z]+)", attr(fr, k) or "") for k in ("width", "height")]
            if all(wh) and wh[0].group(2) == wh[1].group(2) and 0 < 10 * float(wh[1].group(1)) <= float(wh[0].group(1)):
                out[-1]["_bar"] = True
        return out

    def _page_w(self):
        for root in (self.styles_root, self.content):
            for e in (root.iter("{*}page-layout-properties") if root is not None else ()):
                if ln(e) == "page-layout-properties" and attr(e, "page-width"):
                    return length_pt(attr(e, "page-width"))
        return 0.0

    def _page_h(self):
        for root in (self.styles_root, self.content):
            for e in (root.iter("{*}page-layout-properties") if root is not None else ()):
                if ln(e) == "page-layout-properties" and attr(e, "page-height"):
                    return length_pt(attr(e, "page-height"))
        return 0.0

    def _tb_sig(self, tb, fr=None):
        if fr is not None:
            w, h, x = (length_pt(attr(fr, k)) for k in ("width", "height", "x"))
            pw = self._page_w()
            if not w or not h or not pw or h < 3 * w or not (x >= 0.85 * pw or x + w <= 0.1 * pw):
                return None
        ps = [x for x in tb.iter() if ln(x) in ("p", "h")]
        if len(ps) != 1 or any(ln(x) in ("table", "frame", "list") for x in tb.iter() if x is not tb):
            return None
        tx = " ".join("".join(ps[0].itertext()).split())
        return tx.lower() if 3 <= len(tx) <= 90 else None

    def _scan_rep_tb(self, body):
        cnt, pg = {}, 1
        for fr in body.iter():
            n = ln(fr)
            if n == "soft-page-break" or (n in ("p", "h") and self.st.prop(attr(fr, "style-name"), "break")):
                pg += 1
            elif n == "frame":
                tb = child(fr, "text-box")
                sg = self._tb_sig(tb, fr) if tb is not None else None
                if sg:
                    cnt.setdefault(sg, set()).add(pg)
        self._rep_tb = {k for k, v in cnt.items() if len(v) >= 3}

    _MARK_RE = _rx9

    def _first_is_content(self, mp, part, txt):
        lines = [x for x in txt.split("\n") if x.strip()]
        if len(lines) <= 2 and self._MARK_RE.search(txt) and len(txt) < 60:
            return False
        if _rx10.fullmatch(txt) or _rx11.fullmatch(txt):
            return False
        if not _rx12.search(txt):
            return False
        base = ln(part).split("-")[0]
        for o in children(mp):
            if ln(o) == base:
                tmp = []
                self.container(o, Ctx(), tmp)
                t2 = "\n".join(b.get("text", "") for b in tmp if b["t"] == "p").strip()
                if t2 and (t2 == txt or _hc_odf("odtfirstnum") and re.sub(r"\d+", "0", t2) == re.sub(r"\d+", "0", txt)):
                    return False
        return True

    def _first_master(self, mps):
        if len(mps) < 2:
            return None
        names = {}
        for src in (self.content, self.styles_root):
            for st in (src.iter() if src is not None else []):
                if ln(st) == "style" and attr(st, "master-page-name"):
                    names[attr(st, "name")] = attr(st, "master-page-name")
        body = _body_text(self.content)
        for el in (body.iter() if body is not None else []):
            if ln(el) in ("p", "h", "table"):
                mn = names.get(attr(el, "style-name"))
                if mn:
                    for m in mps:
                        if attr(m, "name") == mn:
                            return m
                break
        return None

    def _mp_title_ok(self, mps, mp, txt):
        if len(txt) < 40 or self._MARK_RE.search(txt) or not _rx12.search(txt):
            return False
        norm = lambda t: _rx13.sub("", t).lower()
        for o in mps:
            if o is mp:
                continue
            h = child(o, "header")
            if h is None:
                continue
            tmp = []
            self.container(h, Ctx(), tmp)
            t2 = "".join(b.get("text", "") for b in tmp if b["t"] == "p")
            if norm(t2) == norm(txt):
                return False
        return True

    def chrome(self, ctx):
        out = []
        if self.styles_root is None:
            return out
        mps = [m for m in self.styles_root.iter("{*}master-page") if ln(m) == "master-page"]
        fmp = self._first_master(mps) if _hc_odf("odtmaster") else None
        for mp in mps:
            if fmp is not None:
                mp = fmp
            for part in children(mp):
                if ln(part) in ("header", "footer", "header-first", "footer-first"):
                    tmp = []
                    self.container(part, Ctx(), tmp)
                    txt = "\n".join(b.get("text", "") for b in tmp if b["t"] == "p").strip()
                    role = "header" if ln(part).startswith("header") else "footer"
                    if txt:
                        blk = {"t": "p", "text": txt, "role": role, "style": {}, "page": 1}
                        if _hc_odf("odtfirst") and ln(part).endswith("-first") and self._first_is_content(mp, part, txt):
                            blk["role"] = "paragraph"
                            blk["first_hf"] = role
                        if fmp is not None and ln(part) == "header" and not blk.get("first_hf") and self._mp_title_ok(mps, mp, txt):
                            blk["mp_cand"] = True
                        out.append(blk)
                    if self._hfpics():
                        continue
                    for fr in part.iter("{*}frame"):
                        if ln(fr) == "frame" and child(fr, "image") is not None and role == "header":
                            out.extend(dict(b, page=1, hdr_rep=(ln(part) == "header")) for b in self.frame(fr, Ctx()))
            break
        return out + (self._hf_pictures(mps) if mps and self._hfpics() else [])

    @staticmethod
    def _hfpics():
        return _hc_odf("docxpics") and figvlm.media.get() is not None

    def _hf_pictures(self, mps):
        named = {attr(m, "name"): m for m in mps}
        opens = {attr(s, "name"): attr(s, "master-page-name") for root in (self.content, self.styles_root) for s in root.iter("{*}style") if attr(s, "master-page-name")}
        same = lambda src: (self.z.getinfo(src).CRC, self.z.getinfo(src).file_size) if src in self.names else src  # noqa: E731
        body = _body_text(self.content)
        if body is None:
            return []
        todo = [named.get(opens.get(attr(e, "style-name"))) for e in body.iter("{*}p", "{*}h", "{*}table")]
        if todo and todo[0] is None:
            todo.insert(0, named.get("Standard", mps[0]))
        said, seen, out = {same(attr(e, "href")) for e in body.iter("{*}image")}, [], []
        for m in todo:
            while m is not None and not any(m is s for s in seen):
                seen.append(m)
                for part in children(m):
                    head = ln(part).startswith("header")
                    if not (head or ln(part).startswith("footer")) or attr(part, "display") == "false":
                        continue
                    for fr in part.iter("{*}frame"):
                        w, h = (length_pt(attr(fr, k)) for k in ("width", "height"))
                        for b in self.frame(fr, Ctx()) if child(fr, "image") is not None and not (w and h and min(w, h) < figvlm.LINE) else []:
                            if b["t"] == "figure" and b.get("src") and same(b["src"]) not in said:
                                said.add(same(b["src"]))
                                out.append(dict(b, page=1, aside="head" if head else "tail"))
                                fire("r-hfpics", b["src"])
                m = named.get(attr(m, "next-style-name"))
        return out

    def read_text(self):
        ctx = Ctx()
        ctx.main = True
        body = _body_text(self.content)
        if _hc_odf("odtrunhdr") and body is not None:
            self._scan_rep_tb(body)
        blocks = self.chrome(ctx)
        tail = [b for b in blocks if b.get("aside") == "tail"]
        blocks = [b for b in blocks if b.get("aside") != "tail"]
        ff = [b for b in blocks if b.get("first_hf") == "footer"]
        if ff:
            blocks = [b for b in blocks if b not in ff]
        n_chrome = len(blocks)
        self.container(body, ctx, blocks, top=True)
        for b in blocks[:n_chrome]:
            if b.get("mp_cand"):
                bt = _rx13.sub("", "".join(body.itertext())).lower()
                tt = _rx13.sub("", b["text"]).lower()
                if tt[len(tt) // 2:] not in bt and tt[:len(tt) // 2] not in bt:
                    b["role"], b["level"] = "heading", 1
                    b["first_hf"] = "header"
        for b in ff:
            at = next((i for i in range(n_chrome, len(blocks)) if blocks[i].get("page", 1) >= 2), len(blocks))
            blocks.insert(at, b)
        if _hc_odf("odtbrk0") and not _hc_odf("odtturn"):
            _body = blocks[n_chrome:]
            if _body and all(b.get("page", 1) >= 2 for b in _body):
                for b in _body:
                    b["page"] = b.get("page", 1) - 1
                ctx.page = max(1, ctx.page - 1)
                fire("odt-brk0", "")
        blocks.extend(ctx.endnotes)
        for hb in [b for b in blocks[:n_chrome] if b.get("hdr_rep")]:
            for pg in range(2, ctx.page + 1):
                at = next((i for i in range(n_chrome, len(blocks)) if blocks[i].get("page", 1) >= pg), len(blocks))
                blocks.insert(at, dict(hb, page=pg))
        blocks.extend(dict(b, page=ctx.page) for b in tail)
        return blocks, ctx.page

    def read_sheets(self):  # noqa: C901
        from .xlsx import XlsxReader, _szbold
        _p1sp = _hcv_ods("odscellbreak")
        _up = (lambda n: self.st.resolve(n).get("sup")) if _hcv_ods("sheetraise") else None
        lay = XlsxReader.__new__(XlsxReader)
        blocks = []
        per = []
        page = 0
        sp = desc(self.content, "spreadsheet")
        for tbl in (sp if sp is not None else []):
            if ln(tbl) != "table":
                continue
            if self.st.prop(attr(tbl, "style-name"), "hidden_table"):
                self.warnings.append("hidden sheet skipped: %s" % attr(tbl, "name"))
                continue
            page += 1
            cells, merges, bold, hrows, hcols = {}, [], {}, set(), set()
            ghost = set()
            sides = {}
            bordered = set()
            rowh = {}
            col = 0
            for cdef in tbl.iter("{*}table-column"):
                if ln(cdef) == "table-column":
                    n = min(int(attr(cdef, "number-columns-repeated", "1") or 1), 1024)
                    if attr(cdef, "visibility") in ("collapse", "filter"):
                        hcols.update(range(col, col + n))
                    col += n
            r = 0
            for row in tbl.iter("{*}table-row"):
                if ln(row) != "table-row":
                    continue
                rep = int(attr(row, "number-rows-repeated", "1") or 1)
                has = any(ln(x) == "p" for x in row.iter("{*}p"))
                full = min(rep, 10000 if has else 50)
                _rh = self.st.prop(attr(row, "style-name"), "rowh")
                if _rh and attr(row, "visibility") not in ("collapse", "filter"):
                    for _k in range(full):
                        rowh[r + _k] = _rh
                if attr(row, "visibility") in ("collapse", "filter"):
                    hrows.update(range(r, r + min(rep, 10000)))
                def _gb(cell):
                    bv = self.st.prop(attr(cell, "style-name"), "bv")
                    return bool(bv and (bv[0] or bv[1]) and (bv[2] or bv[3]))
                if not has and not any(ln(x) == "table-cell" and _gb(x) for x in children(row)):
                    r += min(rep, 100000)
                    continue
                for _ in range(full):
                    c = 0
                    for cell in children(row):
                        n = ln(cell)
                        crep = int(attr(cell, "number-columns-repeated", "1") or 1)
                        if n == "table-cell":
                            _bv = self.st.prop(attr(cell, "style-name"), "bv")
                            if _bv and any(_bv):
                                for k in range(min(crep, 100)):
                                    bordered.add((r, c + k))
                                    sides[(r, c + k)] = _bv
                            txt = "\n".join(_cell_par(p, _up) if _p1sp else "".join(p.itertext()) for p in children(cell, "p")).strip()
                            if not txt and _hcv_ods("odsvalue"):
                                txt = _cell_value(cell)
                            if txt:
                                kind = {"float": "n", "percentage": "n", "currency": "n", "date": "d", "time": "d",
                                        "boolean": "b"}.get(attr(cell, "value-type", "string"), "s")
                                for k in range(min(crep, 1024 if full <= 100 else 100)):
                                    cells[(r, c + k)] = (_clean(txt), kind)
                                    _rs = self.st.resolve(attr(cell, "style-name"))
                                    bold[(r, c + k)] = _szbold(_rs.get("bold", False), _rs.get("size"))
                            elif _gb(cell):
                                for k in range(min(crep, 100)):
                                    ghost.add((r, c + k))
                            cs = int(attr(cell, "number-columns-spanned", "1") or 1)
                            rs = int(attr(cell, "number-rows-spanned", "1") or 1)
                            if cs > 1 or rs > 1:
                                merges.append((r, c, r + rs - 1, c + cs - 1))
                        c += min(crep, 16384)
                    r += 1
                r += min(rep, 100000) - full
            from .xlsx import spacer_rows
            sb = [{"t": "p", "text": attr(tbl, "name", "Sheet%d" % page), "role": "paragraph", "outline": 1,
                   "style": {"bold": True}, "page": page, **({"sheet_name": True} if _hcv_ods("odssheetname") else {})}]
            from ..structure import hconv as _hcv
            lay._bordered = bordered if _hcv(None, "odsbox") else None
            lay._from_xls = False
            lay._ods = True
            lay._sides = sides if _hcv(None, "odsrulebox") else None
            sb.extend(lay.regions(cells, merges, bold, {}, page, hrows, hcols, spacer_rows(rowh, cells, 12.75), ghost))
            for fr in tbl.iter("{*}frame"):
                if ln(fr) == "frame":
                    sb.extend(dict(b, page=page) for b in self.frame(fr, Ctx()))
            if _hcv_ods("odsshapetext"):
                self._sheet_shapes(tbl, sb, rowh, page)
            per.append(sb)
        from .xlsx import drop_blank_sheets
        for sb in drop_blank_sheets(per, loc=_hcv_ods("odsdefsheet")):
            blocks.extend(sb)
        return blocks, max(1, page)

    def _sheet_shapes(self, tbl, sb, rowh, page):
        import re as _re
        for sh in tbl.iter():
            if not isinstance(sh.tag, str) or ln(sh) not in ("custom-shape", "rect", "ellipse", "polygon"):
                continue
            ps = [" ".join("".join(p.itertext()).split()) for p in sh.iter("{*}p")]
            ps = [_clean(p) for p in ps if p]
            if not ps:
                continue
            row0 = 10 ** 9
            m = _re.search(r"([A-Za-z]+)(\d+)$", attr(sh, "end-cell-address", "") or "")
            if m:
                er = int(m.group(2)) - 1
                hgt = length_pt(attr(sh, "height", "") or "") or 0
                ey = length_pt(attr(sh, "end-y", "") or "") or 0
                rows = 0
                left = max(0.0, hgt - ey)
                while left > 0 and er - rows - 1 >= 0:
                    rows += 1
                    left -= rowh.get(er - rows, 12.75) or 12.75
                row0 = max(0, er - rows)
            for t in ps:
                b = {"t": "p", "text": t, "role": "paragraph", "page": page, "style": {"bold": False}, "row0": row0, "textbox": True}
                at = len(sb)
                for i, x in enumerate(sb):
                    if i and x.get("row0", 10 ** 9) is not None and x.get("row0", 10 ** 9) > row0 and not x.get("textbox"):
                        at = i
                        break
                sb.insert(at, b)

    @staticmethod
    def _rank_edges(bl):
        from .cssbox import rank_levels
        i = 0
        while i < len(bl):
            if bl[i].get("t") == "table":
                for row in bl[i].get("rows", []):
                    for cell in row:
                        OdfReader._rank_edges(cell.get("kids", []))
            elif bl[i].get("t") == "multi":
                OdfReader._rank_edges(bl[i].get("items", []))
            if not (bl[i].get("t") == "p" and bl[i].get("list") and "_vl" in bl[i]):
                bl[i].pop("_vl", None)
                i += 1
                continue
            j = i
            while j < len(bl) and bl[j].get("t") == "p" and bl[j].get("list") and "_vl" in bl[j]:
                j += 1
            for b, r in zip(bl[i:j], rank_levels([(b["_vl"], 0) for b in bl[i:j]], tol=1.0)):
                b["list"]["level"] = r
                del b["_vl"]
            i = j

    def _grid_tables(self, items, empties=()):
        if _hc_odf("slidegrid2"):
            from ..shapegrid import join_heads, slide_table
            made = []
            info = lambda bl: self._oshp.get(id(bl), (None, None))[1] if _hc_odf("gridvis") else None  # noqa: E731
            for _ in range(8):
                res = slide_table(items, empties, (self._slide_w or 720.0) * 12700, _hc_odf("gridlong"), _hc_odf("slidetile"), info)
                if res is None:
                    break
                kind, tab, used, bb = res
                made.append(tab)
                order = [it for r in tab for it in r] if kind == "cards" else None
                new, put = [], False
                for it in items:
                    if id(it) in used:
                        if not put:
                            new.extend(order if order is not None else [(bb, "figure", [tab])])
                            put = True
                        continue
                    new.append(it)
                items = new
                if order is not None:
                    break
            return join_heads(items, (self._slide_w or 720.0) * 12700, [t for t in made if isinstance(t, dict)]) if len(made) > 1 else items
        from ..shapegrid import grid_table
        res = grid_table(items, 0.05 * (self._page_w() or 720.0) * 12700, long_pairs=_hc_odf("gridlong")) if len(items) >= 6 else None
        if res is None and _hc_odf("slidetile"):
            from ..shapegrid import tile_table
            res = tile_table(items, empties, 0.012 * (self._page_w() or 720.0) * 12700)
        if res is None:
            return items
        tab, used, bb = res
        new, put = [], False
        for it in items:
            if id(it) in used:
                if not put:
                    new.append((bb, "figure", [tab]))
                    put = True
                continue
            new.append(it)
        return new

    def _look(self, style):
        c = self.__dict__.setdefault("_lookc", {})
        r = c.get(style)
        if r is None:
            r = c[style] = tuple(self.st.prop(style, k_) for k_ in ("gfill", "gline", "ganchor"))
        return r

    def _fill(self, family, name):
        if self._filled is None:
            roots = [r for r in (self.styles_root, self.content) if r is not None]
            files = {attr(i, "name"): attr(i, "href") for r in roots for i in r.iter("{*}fill-image")}
            self._filled = {}
            for st in (st for r in roots if files for st in r.iter("{*}style")):
                kind = next((attr(x, "fill"), files.get(attr(x, "fill-image-name"))) for x in (*st, st) if x is st or ln(x) in ("graphic-properties", "drawing-page-properties"))
                self._filled[attr(st, "family"), attr(st, "name")] = (*kind, attr(st, "parent-style-name"))
        for _ in range(9):
            kind, file, parent = self._filled.get((family, name), ("none", None, None))
            if kind:
                return file if kind == "bitmap" else None
            name = parent

    def _fills(self, page, size):
        out = []
        for el in page.iter("{*}page", "{*}custom-shape", "{*}rect", "{*}ellipse", "{*}polygon", "{*}path", "{*}frame", "{*}table-cell"):
            typ = ln(el)
            families = {"page": ("drawing-page",), "table-cell": ("table-cell",)}.get(typ, ("graphic", "presentation"))
            src = next(filter(None, (self._fill(f, attr(el, "style-name")) for f in families)), None)
            if src and not any(ln(a) == "notes" for a in el.iterancestors()):
                box = (0, 0, *size) if typ == "page" else None if typ == "table-cell" else _place(el)[:4]
                alt = " ".join(x.text for x in el if ln(x) in ("title", "desc") and x.text).strip()
                out.append((box and [v * 12700 for v in box], "figure", [{"t": "figure", "kind": "image", "alt": alt, "src": src}]))
        return out

    def read_slides(self):
        from .pptx import _ARROW, PptxReader, _gw
        from ..slidectx import seen_box
        blocks = []
        k = 0
        pres = desc(self.content, "presentation")
        if self.content is None and _hc_odf("robust84"):
            return blocks, 0
        hid_st = {attr(st, "name") for st in self.content.iter("{*}style") if isinstance(st.tag, str) and ln(st) == "style"
                  and any(ln(x) == "drawing-page-properties" and attr(x, "visibility") == "hidden" for x in st)}
        hid_title = None
        self._odp = True
        self._slide_w = _page_wh(self, pres)[0]
        slide_items, filled = [], {}
        self._ounits = ({}, {})
        for pg in children(pres, "page"):
            if attr(pg, "style-name") in hid_st:
                self.warnings.append("hidden slide skipped: %s" % (attr(pg, "name") or ""))
                continue
            k += 1
            items = []
            shapes = []
            empties = []
            filled[k] = self._fills(pg, _page_wh(self, pres))
            drawn, unplaced = [], False
            self._oshp = {}

            grps, gno = {}, [0]

            def collect(parent, path=()):
                for x in children(parent):
                    if ln(x) == "g":
                        gno[0] += 1
                        collect(x, path + (gno[0],))
                    elif ln(x) in ("frame", "custom-shape", "rect", "ellipse", "polygon"):
                        shapes.append(x)
                        grps[len(shapes) - 1] = path
            collect(pg)
            for i_fr, fr in enumerate(shapes):
                if attr(fr, "class") in ("footer", "date-time", "page-number", "header", "notes", "handout"):
                    if attr(fr, "class") in ("footer", "header"):
                        from .. import chromecap as _cc
                        _cc.add(attr(fr, "class"), " ".join("".join(fr.itertext()).split()))
                    continue
                x, y, w, h, turned = _place(fr) if _hc_odf("odpxy") else (length_pt(attr(fr, "x")), length_pt(attr(fr, "y")), length_pt(attr(fr, "width")), length_pt(attr(fr, "height")), False)
                cls = attr(fr, "class")
                ctx = Ctx()
                bl = []
                tb = child(fr, "text-box")
                if ln(fr) == "frame" and tb is None:
                    bl = self.frame(fr, ctx)
                    tblc = child(fr, "table")
                    if tblc is not None:
                        t = self.table(tblc, ctx)
                        bl = [t] if t else []
                else:
                    ctx.nonum = getattr(ctx, "nonum", 0) + 1
                    self.container(tb if tb is not None else fr, ctx, bl)
                    ctx.nonum -= 1
                if not bl:
                    if ln(fr) in ("custom-shape", "rect") and w > 0 and h > 0 and _hc_odf("slidetile"):
                        empties.append([x * 12700, y * 12700, w * 12700, h * 12700])
                        if any(v not in (None, "none") for v in self._look(attr(fr, "style-name"))[:2]):
                            drawn.append((empties[-1], grps.get(i_fr, ())))
                    continue
                self._rank_edges(bl)
                if cls in ("title",):
                    t = " ".join(b.get("text", "").replace("\n", " ") for b in bl if b["t"] == "p")
                    bl = [{"t": "p", "text": t, "role": "paragraph", "outline": 1, "style": {}, "slide_title": True}]
                    kind = "title"
                elif cls in ("outline",):
                    if not _hc_odf("odpoutplain"):
                        for b in bl:
                            if b["t"] == "p" and not b.get("list"):
                                b["list"] = {"level": 0, "ordered": False, "marker": "•", "explicit": True}
                    else:
                        _fire0("s-odpoutplain", str(len([b for b in bl if b["t"] == "p" and not b.get("list")])))
                    kind = "text"
                else:
                    kind = "figure" if bl[0]["t"] in ("figure", "table") else "text"
                items.append(([x * 12700, y * 12700, w * 12700, h * 12700], kind, bl))
                if grps.get(i_fr):
                    self._ounits[0][id(bl[0])] = (bl[0], grps[i_fr])
                _gp = dict(zip(("gfill", "gline", "ganchor"), self._look(attr(fr, "style-name"))))
                if _gp["gfill"] is not None or _gp["gline"] is not None:
                    self._oshp[id(bl)] = (bl, {"fill": _gp["gfill"] != "none" and _gp["gfill"] is not None, "line": _gp["gline"] != "none" and _gp["gline"] is not None})
                _sb = seen_box(items[-1][0], kind, bl, turned or any((self._oshp.get(id(bl), (None, {}))[1] or {}).values()), _gw,
                               _gp["ganchor"] or ("top" if ln(fr) == "frame" else None))
                unplaced = unplaced or turned is None and kind == "text"
                for b in bl:
                    self._ounits[1][id(b)] = [b, _sb, drawn]
                _eg = child(fr, "enhanced-geometry")
                _arr = _eg is not None and _ARROW.search(attr(_eg, "type") or "")
                for b in bl:
                    b["_body"] = cls == "outline"
                    if _arr:
                        b["_arrow"] = True
                    if cls == "subtitle":
                        b["_subph"] = True
                if k == 1:
                    _fs = self.st.prop(attr(fr, "style-name"), "size") if cls in ("subtitle", "outline") else None
                    for b in bl:
                        if turned:
                            b["_unseen"] = True
                        if _fs and b.get("t") == "p" and (b.get("style") or {}).get("size") == self.st.default_size:
                            b["_vsize"] = _fs
            if unplaced:
                for _, _, bl in items:
                    for b in bl:
                        self._ounits[1][id(b)][2] = None
            if _hc_odf("odpgrid") and len(items) >= 4:
                items = self._grid_tables(items, empties)
            if k == 1:
                self.title_slide = any(attr(x, "class") == "subtitle" for x in shapes)
            if _hc_odf("odpxy"):
                _o = PptxReader.__new__(PptxReader)
                _o._row_top = True
                _o.W, _o.H = _page_wh(self, pres)
                _o._headcols, _o._units = True, self._ounits
                slide_items.append((k, _o.order(items)))
            elif _hc_odf("odpxmlorder"):
                slide_items.append((k, [i for i in items if i[1] == "title"] + [i for i in items if i[1] != "title"]))
            else:
                slide_items.append((k, PptxReader.order(None, items)))
        _hh = _page_wh(self, pres)[1] * 12700
        gone = {}
        if _hc_odf("footfew"):
            from .. import chromecap as _cc, slidectx as _sx
            run_ = _sx.footers([its for _, its in slide_items], _hh)
            gone = {}
            for n_, (k, its) in enumerate(slide_items):
                fd = [it for it in its if _sx.is_footer(it, k, _hh, run_)]
                if fd:
                    gone[k] = fd
                    for it in fd:
                        for b in it[2]:
                            _cc.add("footer", b.get("text", ""))
                    slide_items[n_] = (k, [it for it in its if not any(it is z for z in fd)])
                for it in slide_items[n_][1]:
                    _sx.strip_field(it, _hh, run_)
        from .. import slidectx as _sx
        for _, its in slide_items:
            _sx.number_boxes(its)
        _odp_passes(self, slide_items, pres, gone)
        for k, oitems in slide_items:
            for bb, kind, bl in oitems + filled[k]:
                _sig = None
                if _hc_odf("odprep") and kind != "title" and 1 <= len(bl) <= 2:
                    if all(b["t"] == "p" for b in bl):
                        _sg = " ".join(" ".join(b.get("text", "").split()).lower() for b in bl)
                        if 0 < len(_sg) <= 80 and not (hid_title and _sg == hid_title):
                            _sig = ("t", _sg)
                    elif len(bl) == 1 and bl[0]["t"] == "figure" and bl[0].get("kind") == "image" and bl[0].get("src"):
                        _sig = ("i", bl[0]["src"])
                for b in bl:
                    b["page"] = k
                    if b["t"] == "table":
                        for row in b["rows"]:
                            for c in row:
                                for x in c["kids"]:
                                    x["page"] = k
                    if _sig:
                        b["_rsig"] = _sig
                        b["_rpos"] = tuple(round(v / (_hh or 1) * 40) for v in bb[:2]) if bb else None
                    blocks.append(b)
        if _hc_odf("odprep"):
            _pg = {}
            for b in blocks:
                if b.get("_rsig"):
                    _pg.setdefault(b["_rsig"], set()).add(b["page"])
            _run = {sg for sg, pgs in _pg.items() if len(pgs) >= max(4, 0.5 * k)}
            if figvlm.media.get() is not None and _hc_odf("repfigread"):
                for sg in [x for x in _run if x[0] == "i"]:
                    next(b for b in blocks if b.get("_rsig") == sg).pop("_rsig")
            if _run:
                from ..trace import fire
                for b in blocks:
                    if b.get("_rsig") in _run:
                        fire("s-odprep", str(b["_rsig"][1])[:40])
                if _hc_odf("odprepkeep"):
                    _pos = {}
                    for b in blocks:
                        if b.get("_rsig") in _run:
                            _pos.setdefault((b["_rsig"], b.get("_rpos")), set()).add(b["page"])
                    blocks = [b for b in blocks if b.get("_rsig") not in _run or (b["_rsig"][0] == "t" and len(_pos[(b["_rsig"], b.get("_rpos"))]) < 2)]
                else:
                    blocks = [b for b in blocks if b.get("_rsig") not in _run]
            for b in blocks:
                b.pop("_rsig", None)
                b.pop("_rpos", None)
        from .. import slidectx as _sx
        blocks = _sx.title_first(blocks, _hh / 12700.0) if _hc_odf("titlefirst") else _sx.clean(blocks)
        return blocks, max(1, k)


def _page_wh(rd, pres):
    r = getattr(rd, "_pwh", None)
    if r is None:
        r = rd._pwh = _page_wh0(rd, pres)
    return r


def _page_wh0(rd, pres):
    pg = next(iter(children(pres, "page")), None)
    mn = attr(pg, "master-page-name") if pg is not None else None
    lay = None
    for root in (rd.styles_root, rd.content):
        for x in (root.iter("{*}master-page") if root is not None else []):
            if ln(x) == "master-page" and attr(x, "name") == mn:
                lay = attr(x, "page-layout-name")
    for root in (rd.styles_root, rd.content):
        for x in (root.iter("{*}page-layout") if root is not None else []):
            if ln(x) == "page-layout" and attr(x, "name") == lay:
                pp = child(x, "page-layout-properties")
                if pp is not None and attr(pp, "page-width") and attr(pp, "page-height"):
                    return length_pt(attr(pp, "page-width")), length_pt(attr(pp, "page-height"))
    return 720.0, 540.0


_TRF = re.compile(r"(rotate|translate|skewX|skewY|scale|matrix)\s*\(([^)]*)\)")


def _place(el):
    import math
    sx, sy, t = attr(el, "x"), attr(el, "y"), attr(el, "transform")
    x, y, w, h = length_pt(sx), length_pt(sy), length_pt(attr(el, "width")), length_pt(attr(el, "height"))
    if not t:
        return x, y, w, h, False if sx or sy else None
    pt = [(x, y), (x + w, y), (x, y + h), (x + w, y + h)]
    turned = False
    for op, arg in _TRF.findall(t):
        v = [a for a in re.split(r"[\s,]+", arg.strip()) if a]
        try:
            if op == "translate":
                dx, dy = length_pt(v[0]), length_pt(v[1]) if len(v) > 1 else 0.0
                pt = [(a + dx, b + dy) for a, b in pt]
                continue
            n = [float(re.match(r"[-+]?[\d.]+(?:[eE][-+]?\d+)?", a)[0]) for a in v[:4]] if op == "matrix" else [float(re.match(r"[-+]?[\d.]+(?:[eE][-+]?\d+)?", a)[0]) for a in v]
            if op in ("rotate", "skewX", "skewY"):
                a_ = math.radians(n[0]) if v[0].endswith("deg") else n[0]
            if op == "rotate":
                c, s = math.cos(a_), math.sin(a_)
                pt = [(a * c + b * s, b * c - a * s) for a, b in pt]
                turned = turned or abs(s) > 0.02 or c < 0
            elif op == "skewX":
                pt = [(a + b * math.tan(a_), b) for a, b in pt]
            elif op == "skewY":
                pt = [(a, b + a * math.tan(a_)) for a, b in pt]
            elif op == "scale":
                pt = [(a * n[0], b * n[-1]) for a, b in pt]
            else:
                e, f = length_pt(v[4]), length_pt(v[5])
                pt = [(a * n[0] + b * n[2] + e, a * n[1] + b * n[3] + f) for a, b in pt]
        except (ValueError, IndexError, TypeError):
            return x, y, w, h, None
    xs, ys = [a for a, _ in pt], [b for _, b in pt]
    return min(xs), min(ys), max(xs) - min(xs), max(ys) - min(ys), turned


def _odp_passes(rd, slide_items, pres, gone=()):
    if not _hc_odf("odpimpl") or not slide_items:
        return
    from .pptx import PptxReader
    R = PptxReader.__new__(PptxReader)
    R.W, R.H = _page_wh(rd, pres)
    R.slides = [None] * len(slide_items)
    R._shpinfo = {}
    R._row_top = bool(_hc_odf("odpxy"))
    if R._row_top:
        R._headcols, R._units = True, rd._ounits
    sz = []
    for k, its in slide_items:
        sz += [(b["style"].get("size", 0), len(b.get("text", ""))) for _, kind, bl in its if kind == "text"
               for b in bl if b["t"] == "p" and b.get("style")]
    sz.sort()
    tot, acc, R._deck_ref = sum(n for _, n in sz), 0, 0
    for size, n in sz:
        acc += n
        if acc * 2 >= tot:
            R._deck_ref = size
            break
    for k, its in slide_items:
        R._cur_slide = k - 1
        if not any(kind == "title" for _, kind, _ in its) and not any(b.get("slide_title") for _, _, bl in its for b in bl):
            R._implicit_title(R.order(list(its)) if _hc_odf("odpxmlorder") and not R._row_top else its, (), dict(gone).get(k, ()))
    if _hc_odf("odplabels"):
        for k, its in slide_items:
            R._cur_slide = k
            R._lead_labels(its)
            R._box_titles(its)
            R._tbl_labels(its)
            R._bold_labels2(its)
            R._lead_slide(its)
    if _hc_odf("odpcards"):
        for n, (k, its) in enumerate(slide_items):
            R._cur_slide = k
            its = R._card_labels(its, k)
            R._card_heads(its, k)
            R._card_groups(its, k)
            R._card_rowcol(its, k)
            R._step_nums(its, k)
            R._no_value_heads(its)
            R._no_diagram_labels(its)
            slide_items[n] = (k, its)
    blocks = []
    for k, its in slide_items:
        for bb, kind, bl in its:
            for b in bl:
                b["page"] = k
                if bb:
                    x, y, w, h = [v / 12700.0 for v in bb]
                    b["bbox"] = [round(x, 2), round(R.H - y - h, 2), round(x + w, 2), round(R.H - y, 2)]
                    b["_tmpbb"] = True
                blocks.append(b)
    if _hc_odf("odpdeck"):
        R._deck_titles(blocks)
    if _hc_odf("odpsolo"):
        R._solo_titles(blocks)
    for b in blocks:
        if b.pop("_tmpbb", None):
            b.pop("bbox", None)


def read(path):
    r = OdfReader(path)
    mt = r.z.read("mimetype").decode("ascii", "replace").strip() if "mimetype" in r.names else ""
    cfg = {}
    if "spreadsheet" in mt:
        blocks, n = r.read_sheets()
        from .xlsx import sheet_cfg, sheet_post
        sheet_post(blocks)
        cfg = sheet_cfg()
    elif "presentation" in mt:
        blocks, n = r.read_slides()
        cfg = {"implicit_headings": False}
    else:
        blocks, n = r.read_text()
    meta = {"title": None, "author": None, "creation date": None, "modification date": None}
    if "meta.xml" in r.names:
        m = parse_xml(r.z.read("meta.xml"))
        for x in m.iter() if m is not None else []:
            if ln(x) == "generator" and "implicit_headings" not in cfg and (x.text or "").strip().lower().startswith(("hwp", "hancom", "haansoft")):
                cfg["_writer"] = "hwp"
            if ln(x) == "title" and x.text:
                meta["title"] = x.text.strip()
            elif ln(x) in ("initial-creator", "creator") and x.text and not meta["author"]:
                meta["author"] = x.text.strip()
    if cfg.get("_writer") == "hwp":
        _weigh(blocks)
    return {"blocks": blocks, "meta": meta, "n_pages": n, "page_wh": None, "comments": r.comments,
            "warnings": r.warnings, "cfg": cfg}


def _weigh(blocks):
    from .. import hwplook
    from ..structure import hconv
    if not hconv(None, "odtheavy"):
        return
    for b in blocks:
        if b["t"] == "p" and b.get("style"):
            b["style"] = hwplook.weight(b["style"])
        elif b["t"] == "box":
            _weigh(b["kids"])
        elif b["t"] == "table":
            for row in b["rows"]:
                for c in row:
                    _weigh(c["kids"])


def _cell_par(p, up=None):
    out = [p.text or ""]
    for x in p:
        n = ln(x) if isinstance(x.tag, str) else ""
        if n == "line-break":
            out.append("\n")
        elif n == "tab":
            out.append(" ")
        elif n == "s":
            out.append(" " * min(int(attr(x, "c", "1") or 1), 50))
        elif n and n != "annotation":
            t = _cell_par(x, up)
            out.append(_raised(t) if up and n == "span" and t.strip()[:1] in "0123456789+-\u2212" and up(attr(x, "style-name")) else t)
        out.append(x.tail or "")
    return "".join(out)


def _hcv_ods(name):
    return _hc_odf(name)


def _cell_value(cell):
    vt = attr(cell, "value-type", "") or ""
    if vt in ("float", "percentage", "currency"):
        v = attr(cell, "value", "") or ""
        try:
            x = float(v)
        except ValueError:
            return v
        if vt == "percentage":
            return ("%.10g" % (x * 100)) + "%"
        return str(int(x)) if x == int(x) and abs(x) < 1e15 else ("%.15g" % x)
    if vt == "date":
        return (attr(cell, "date-value", "") or "").replace("T00:00:00", "")
    if vt == "time":
        return attr(cell, "time-value", "") or ""
    if vt == "boolean":
        return {"true": "TRUE", "false": "FALSE"}.get((attr(cell, "boolean-value", "") or "").lower(), "")
    if vt == "string":
        return attr(cell, "string-value", "") or ""
    return ""
