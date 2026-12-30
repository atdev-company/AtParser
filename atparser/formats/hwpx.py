# SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
# “본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.”
"""Reader for HWPX files."""
import posixpath
import re
import zipfile
from .. import zipsalv

from lxml import etree

from .. import cellgap, figvlm, hwplook, numfmt
from ..eqn import hwp_eqn_to_latex
from ..figvlm import mark_small
from ..trace import fire
import re as _re_hoist
_rx1 = _re_hoist.compile('^[\\s<〈\\[(]*(그림|사진|도표|차트|표|Figure|Fig\\.?|Image|Photo|Picture|Chart|Table)[\\s\\d.\\-:)>〉\\]]*$', 2)
_rx2 = _re_hoist.compile('^(?:개요|outline)\\s*(\\d+)$', 2)
_rx3 = _re_hoist.compile('^(?:heading|제목)\\s*(\\d+)$', 2)
_rx4 = _re_hoist.compile('section\\d+\\.xml$')
_rx5 = _re_hoist.compile('Contents/section\\d+\\.xml$')
_rx6 = _re_hoist.compile('\\d+')
_rx7 = _re_hoist.compile('\\^(\\d+)')
_rx8 = _re_hoist.compile('\\s*\\d{1,3}\\)?\\s*')
_rx9 = _re_hoist.compile('[\\x00-\\x08\\x0b\\x0c\\x0e-\\x1f\ufffe\uffff]')
_rx10 = _re_hoist.compile('[ \xa0]{2,}')
_rx11 = _re_hoist.compile('^(그림입니다\\.?|사각형입니다\\.?|수식입니다\\.?|표입니다\\.?|타원입니다\\.?|선입니다\\.?|원본 그림의 (이름|크기).*|묶음 개체입니다\\.?|글상자입니다\\.?|OLE 개체입니다\\.?|차트입니다\\.?)$')
_rx12 = _re_hoist.compile('^[^:]{1,20}\\s?:\\s?.*$')

HWPUNIT_PER_PT = 100.0
PARSER = etree.XMLParser(resolve_entities=False, no_network=True, huge_tree=True, recover=True)


from ..xmlutil import ln, _LN, _lname  # noqa: E402
from ..structure import hconv as _structure_hconv  # noqa: E402


def kids(el, name=None):
    for c in el:
        if name is None:
            yield c
            continue
        try:
            r = _LN[c.tag]
        except KeyError:
            r = _lname(c.tag)
        if r == name:
            yield c


def first(el, name):
    for c in el:
        try:
            r = _LN[c.tag]
        except KeyError:
            r = _lname(c.tag)
        if r == name:
            return c
    return None


def _first_kids(el):
    out = {}
    for c in el:
        try:
            r = _LN[c.tag]
        except KeyError:
            r = _lname(c.tag)
        if r not in out:
            out[r] = c
    return out


def find_desc(el, name):
    return next(el.iter("{*}" + name), None)


_AUTOCAP_RE = _rx1


class Header:
    def __init__(self, root):
        self.fonts = {}
        self.char = {}
        self.para = {}
        self.style = {}
        self.numbering = {}
        self.bullet = {}
        self.border = {}
        self.fill = {}
        self.tint = {}
        if root is None:
            return
        for ff in root.iter("{*}fontface", "{*}charPr", "{*}paraPr", "{*}style", "{*}numbering", "{*}bullet", "{*}borderFill"):
            n = ln(ff)
            if n == "fontface":
                lang = ff.get("lang", "")
                for f in kids(ff, "font"):
                    self.fonts[(lang, f.get("id"))] = f.get("face", "")
            elif n == "charPr":
                fc = _first_kids(ff)
                d = {"size": int(ff.get("height", "1000") or 1000) / 100.0, "color": ff.get("textColor", "#000000"),
                     "bold": "bold" in fc, "italic": "italic" in fc}
                fr = fc.get("fontRef")
                d["font"] = self.fonts.get(("HANGUL", fr.get("hangul"))) if fr is not None else ""
                ul = fc.get("underline")
                d["underline"] = ul is not None and ul.get("type", "NONE") != "NONE"
                d["sup"], d["sub"] = "supscript" in fc, "subscript" in fc
                for k, nm in (("ratio", "ratio"), ("spc", "spacing")):
                    e = fc.get(nm)
                    d[k] = int(e.get("hangul") or 0) if e is not None else 0
                d["ground"] = (ff.get("shadeColor") or "none").upper() not in ("NONE", "#FFFFFF") or bool(self.fill.get(ff.get("borderFillIDRef")))
                self.char[ff.get("id")] = d
            elif n == "paraPr":
                fc = _first_kids(ff)
                h = fc.get("heading")
                al = fc.get("align")
                left = 0
                right = 0
                indent = 0
                mg = find_desc(ff, "margin")
                if mg is not None:
                    for m in mg:
                        if ln(m) == "left":
                            left = int(float(m.get("value", "0") or 0))
                        elif ln(m) == "intent":
                            indent = int(float(m.get("value", "0") or 0))
                        elif ln(m) == "right":
                            right = int(float(m.get("value", "0") or 0))
                bs = fc.get("breakSetting")
                self.para[ff.get("id")] = {
                    "head": h.get("type", "NONE") if h is not None else "NONE",
                    "head_id": h.get("idRef") if h is not None else None,
                    "head_level": int(h.get("level", "0") or 0) if h is not None else 0,
                    "align": al.get("horizontal", "") if al is not None else "",
                    "left": left, "right": right, "indent": indent,
                    "page_break_before": bs is not None and bs.get("pageBreakBefore") == "1",
                    "ground": fc.get("border") is not None and bool(self.fill.get(fc["border"].get("borderFillIDRef")))}
            elif n == "style":
                self.style[ff.get("id")] = {"name": ff.get("name", ""), "eng": ff.get("engName", ""),
                                            "type": ff.get("type", "PARA"), "para": ff.get("paraPrIDRef"),
                                            "char": ff.get("charPrIDRef")}
            elif n == "numbering":
                lv = {}
                for ph in kids(ff, "paraHead"):
                    lv[int(ph.get("level", "1"))] = (ph.get("numFormat", "DIGIT"), ph.text or "",
                                                      int(ph.get("start", "1") or 1))
                self.numbering[ff.get("id")] = {"levels": lv, "start": int(ff.get("start", "0") or 0)}
            elif n == "bullet":
                self.bullet[ff.get("id")] = ff.get("char", "•")
            elif n == "borderFill":
                vis = []
                fc = _first_kids(ff)
                for side in ("leftBorder", "rightBorder", "topBorder", "bottomBorder"):
                    e = fc.get(side)
                    w = (e.get("width", "") if e is not None else "").split(" ")[0]
                    vis.append(e is not None and e.get("type", "NONE") != "NONE" and w not in ("0", "0.0"))
                self.border[ff.get("id")] = tuple(vis)
                filled, tint = False, None
                for x in ff.iter():
                    nx = ln(x)
                    if nx == "winBrush":
                        fcol = (x.get("faceColor") or "none").upper()
                        filled = fcol not in ("NONE", "#FFFFFF", "")
                        tint = fcol if filled else None
                    elif nx in ("imgBrush", "gradation"):
                        filled, tint = True, "*"
                self.fill[ff.get("id")] = filled
                self.tint[ff.get("id")] = tint


OUTLINE_STYLE_RE = _rx2
HEADING_STYLE_RE = _rx3


class Ctx:
    def __init__(self):
        self.page = 1
        self.last_vert = -1
        self.deleting = 0
        self.notes = []
        self.endnotes = []
        self.fn_no = 0
        self.en_no = 0
        self.counters = {}
        self.last_num_id = None
        self.fields = []
        self.fill_stack = [False]
        self.chrome_seen = set()


class HwpxReader:
    def __init__(self, path):
        self.path = path
        self.z = zipsalv.open_zip(path)
        self.names = set(self.z.namelist())
        hdr = self._xml("Contents/header.xml")
        self.h = Header(hdr)
        self.bin = self._bin_items()
        self.page_size = None
        self.sections = self._sections()
        self.outline_num = None
        self.comments = []
        self.warnings = []

    def _xml(self, name):
        if name not in self.names:
            return None
        if name == "Contents/content.hpf":
            c = self.__dict__.setdefault("_hpf_cache", {})
            if name not in c:
                c[name] = self._xml_parse(name)
            return c[name]
        return self._xml_parse(name)

    def _xml_parse(self, name):
        try:
            return etree.fromstring(self.z.read(name), PARSER)
        except etree.XMLSyntaxError:
            return None

    def _bin_items(self):
        out = {}
        hpf = self._xml("Contents/content.hpf")
        if hpf is not None:
            for it in hpf.iter():
                if ln(it) == "item" and it.get("href"):
                    out[it.get("id")] = it.get("href")
        for n in self.names:
            if n.startswith("BinData/"):
                out.setdefault(posixpath.splitext(posixpath.basename(n))[0], n)
        return out

    def _sections(self):
        hpf = self._xml("Contents/content.hpf")
        order = []
        if hpf is not None:
            items = {it.get("id"): it.get("href") for it in hpf.iter() if ln(it) == "item"}
            for ir in hpf.iter():
                if ln(ir) == "itemref":
                    h = items.get(ir.get("idref"))
                    if h and _rx4.search(h):
                        order.append(h if h.startswith("Contents/") else posixpath.join("Contents", h))
        if not order:
            order = sorted((n for n in self.names if _rx5.match(n)),
                           key=lambda n: int(_rx6.findall(n)[-1]))
        return [n for n in order if n in self.names]

    def meta(self):
        out = {"title": None, "author": None, "creation date": None, "modification date": None}
        hpf = self._xml("Contents/content.hpf")
        if hpf is not None:
            for m in hpf.iter():
                n = ln(m)
                if n == "title" and m.text:
                    out["title"] = m.text.strip() or None
                elif n == "meta":
                    k = (m.get("name") or "").lower()
                    if k in ("creator",) and m.text:
                        out["author"] = m.text.strip()
                    elif k == "createddate" and m.text:
                        out["creation date"] = m.text.strip()
                    elif k == "modifieddate" and m.text:
                        out["modification date"] = m.text.strip()
        return out

    def char_style(self, cid):
        c = self.h.char.get(cid) or {}
        return {"size": c.get("size", 10.0), "bold": c.get("bold", False), "italic": c.get("italic", False),
                "font": c.get("font") or "", "color": c.get("color", "#000000")}

    def para_info(self, p):
        pp = self.h.para.get(p.get("paraPrIDRef")) or {}
        st = self.h.style.get(p.get("styleIDRef")) or {}
        outline = None
        lst = None
        nm = st.get("name", "")
        m = OUTLINE_STYLE_RE.match(nm) or OUTLINE_STYLE_RE.match(st.get("eng", ""))
        mh = HEADING_STYLE_RE.match(nm) or HEADING_STYLE_RE.match(st.get("eng", ""))
        head = pp.get("head", "NONE")
        if head == "OUTLINE":
            outline = pp.get("head_level", 0) + 1
        elif mh:
            outline = int(mh.group(1))
        elif head in ("NUMBER", "BULLET"):
            lst = {"level": pp.get("head_level", 0), "ordered": head == "NUMBER", "head_id": pp.get("head_id"),
                   "kind": head}
        return pp, st, outline, lst, bool(m)

    def auto_number(self, num_id, level, ctx):
        nb = self.h.numbering.get(num_id)
        if not nb:
            return ""
        cnt = ctx.counters.setdefault(num_id, [0] * 11)
        level = max(1, min(10, level))
        lv = nb["levels"]
        if cnt[level] == 0:
            cnt[level] = lv.get(level, ("DIGIT", "", 1))[2] - 1
        cnt[level] += 1
        for k in range(level + 1, 11):
            cnt[k] = 0
        fmt, text, _ = lv.get(level, ("DIGIT", "^%d." % level, 1))

        def rep(mo):
            k = int(mo.group(1))
            f = lv.get(k, ("DIGIT", "", 1))[0]
            return numfmt.fmt(max(cnt[k], lv.get(k, ("", "", 1))[2]), f)
        return _rx7.sub(rep, text or "")

    def read(self):
        ctx = Ctx()
        blocks = []
        for si, sname in enumerate(self.sections):
            root = self._xml(sname)
            if root is None:
                self.warnings.append("unreadable " + sname)
                continue
            if si > 0:
                ctx.page += 1
                ctx.last_vert = -1
            else:
                self._sec0 = (sname, root)
            sp = find_desc(root, "secPr")
            if sp is not None and sp.get("outlineShapeIDRef"):
                self.outline_num = sp.get("outlineShapeIDRef")
            for p in kids(root, "p"):
                self._top_para(p, ctx, blocks)
        if ctx.endnotes:
            blocks.extend(ctx.endnotes)
        return blocks, ctx

    def _top_para(self, p, ctx, blocks):
        pp = self.h.para.get(p.get("paraPrIDRef")) or {}
        if p.get("pageBreak") == "1" or pp.get("page_break_before"):
            if blocks:
                ctx.page += 1
                ctx.last_vert = -1
        segs = [ls for ls in kids(first(p, "linesegarray"), "lineseg")] if first(p, "linesegarray") is not None else []
        if segs:
            v0 = int(segs[0].get("vertpos", "0") or 0)
            if ctx.last_vert >= 0 and v0 < ctx.last_vert - 100 and blocks:
                ctx.page += 1
                fire("r-page", "", page=ctx.page, how="vertpos")
            ctx.last_vert = v0
        start_page = ctx.page
        out = self.para(p, ctx, top=True)
        splits = []
        if segs:
            prev = None
            for ls in segs:
                v = int(ls.get("vertpos", "0") or 0)
                if prev is not None and v < prev - 100:
                    ctx.page += 1
                    splits.append(int(ls.get("textpos", "0") or 0))
                prev = v
            ctx.last_vert = prev if prev is not None else ctx.last_vert
        for b in out:
            b.setdefault("page", start_page)
        if splits:
            out = split_pages(out, splits, start_page, max(int(ls.get("textpos", "0") or 0) for ls in segs) + 1)
        if not out and blocks and blocks[-1].get("t") == "table":
            blocks[-1]["_gapafter"] = blocks[-1].get("_gapafter", 0) + 1
        blocks.extend(out)
        if ctx.notes:
            for n in ctx.notes:
                n["page"] = ctx.page
            blocks.extend(ctx.notes)
            ctx.notes = []

    def para(self, p, ctx, top=False, in_cell=False):
        pp, st, outline, lst, _ = self.para_info(p)
        out = []
        buf = []
        sizes = {}
        rsegs = []
        rcid = []
        links = []
        state = {"buf": buf}

        def add_text(s, cid):
            if not s:
                return
            if ctx.deleting:
                return
            col = (self.h.char.get(cid) or {}).get("color", "#000000")
            if col and col.upper() in ("#FFFFFF", "#FEFEFE") and not ctx.fill_stack[-1] and not self.h.char[cid].get("ground") and not pp.get("ground") and s.strip():
                fire("r-invisible", s)
                return
            if (self.h.char.get(cid) or {}).get("sup") and _rx8.fullmatch(s):
                from ..structure import hconv, sup_wrap
                if hconv(None, "pseudofn"):
                    s = sup_wrap(s)
            buf.append(s)
            _cc = self.h.char.get(cid) or {}
            rsegs.append((s, _cc.get('size'), _cc.get('bold')))
            rcid.append(cid)
            k = cid
            sizes[k] = sizes.get(k, 0) + len(s.strip())

        def flush():
            txt = "".join(buf)
            buf.clear()
            return txt

        pending_objs = []
        for run in kids(p):
            n = ln(run)
            if n != "run":
                continue
            cid = run.get("charPrIDRef")
            for el in run:
                en = ln(el)
                if en == "switch" and figvlm.media.get() is not None and _structure_hconv(None, "hwpxchart"):
                    el = next((c for c in el.iter() if ln(c) == "chart"), el)
                    en = ln(el)
                if en == "t":
                    self._text(el, cid, add_text, ctx)
                elif en == "ctrl":
                    self._ctrl(el, ctx, buf, links, out, cid)
                elif en == "tbl":
                    pending_objs.append(("obj", self.table(el, ctx)))
                    pending_objs[-1] = ("obj", pending_objs[-1][1], len("".join(buf)), el)
                elif en in ("pic", "ole", "chart"):
                    b = self.picture(el, ctx) if en == "pic" else self.ole(el, ctx, en)
                    if b:
                        pending_objs.append(("obj", b, len("".join(buf)), el))
                elif en == "equation":
                    b = self.equation(el)
                    if b:
                        inline = (find_desc(el, "pos") is not None and find_desc(el, "pos").get("treatAsChar") == "1")
                        if inline:
                            add_text(" $%s$ " % b["latex"] if b["latex"] else "", cid)
                        else:
                            pending_objs.append(("obj", b, len("".join(buf))))
                elif en in ("rect", "ellipse", "polygon", "curve", "arc", "line", "connectLine", "container",
                            "textart", "compose", "dutmal"):
                    if en == "compose":
                        add_text(el.get("composeText", ""), cid)
                        continue
                    if en == "dutmal":
                        add_text(el.get("mainText", "") or "".join(el.itertext()), cid)
                        continue
                    if en == "textart":
                        add_text(el.get("text", "") or "", cid)
                        continue
                    b = self.shape(el, ctx)
                    if b:
                        pending_objs.append(("obj", b, len("".join(buf)), el))
                    elif not "".join(buf).strip():
                        g = self._bullet_glyph(el)
                        if g:
                            add_text(g + " ", cid)
                            fire("r-shapebullet", g, shape=en)
                elif en in ("btn", "radioBtn", "checkBtn", "comboBox", "edit", "listBox", "scrollBar"):
                    cap = el.get("caption") or ""
                    _hf = _structure_hconv
                    if cap and _hf(None, "hwpxnoform"):
                        fire("r-hwpxnoform", cap, ctl=en)
                    elif cap:
                        add_text(cap, cid)
                elif en in ("insertBegin",):
                    pass
                elif en == "deleteBegin":
                    ctx.deleting += 1
                elif en == "deleteEnd":
                    ctx.deleting = max(0, ctx.deleting - 1)
        text, pending_objs = words_in_line("".join(buf), pending_objs, 2)
        style = hwplook.weight(self.char_style(hwplook.of_runs(rsegs, rcid)))
        _hc = _structure_hconv
        if sizes and _hc(None, "hwpxul"):
            tot = sum(sizes.values())
            if tot and sum(v for k, v in sizes.items() if (self.h.char.get(k) or {}).get("underline")) >= 0.9 * tot:
                style = dict(style, underline=True)
        prefix = ""
        if outline is not None and pp.get("head") == "OUTLINE":
            nid = pp.get("head_id") if pp.get("head_id") not in (None, "", "0") else self.outline_num
            if nid and nid != "0":
                prefix = self.auto_number(nid, outline, ctx)
        elif lst is not None:
            if lst["kind"] == "BULLET":
                prefix = self.h.bullet.get(lst["head_id"], "•")
            else:
                prefix = self.auto_number(lst["head_id"], lst["level"] + 1, ctx)
            lst["marker"] = prefix
        body = text.strip("\r\n")
        blk = None
        if body.strip() or prefix.strip():
            full = (prefix + " " + body.lstrip()) if prefix.strip() and body.strip() else (prefix + body)
            blk = {"t": "p", "text": _clean(full), "style": style, "role": "paragraph", "links": links or None,
                   "pinfo": {"left": pp.get("left", 0), "right": pp.get("right", 0), "indent": pp.get("indent", 0), "align": pp.get("align", ""),
                             "style_name": st.get("name", ""), "outline_style": outline,
                             "nchars": len(body.strip()), "rsegs": rsegs, "rcid": rcid}}
            if outline is not None:
                blk["outline"] = min(outline, 6) if outline <= 7 else None
                if outline <= 7:
                    blk["_authlv"] = blk["outline"]
                if outline > 7:
                    blk["list"] = {"level": outline - 8, "ordered": True, "marker": prefix}
            if lst is not None:
                blk["list"] = {"level": lst["level"], "ordered": lst["ordered"], "marker": prefix, "explicit": True}
            if in_cell:
                blk["in_cell"] = True
        def _below(o):
            if len(o) < 4 or not blk:
                return False
            _hcv = _structure_hconv
            if not _hcv(None, "floatbelow"):
                return False
            pos = next((c for c in o[3] if ln(c) == "pos"), None)
            if pos is None or pos.get("treatAsChar") == "1" or pos.get("vertRelTo") != "PARA":
                return False
            try:
                vo = int(pos.get("vertOffset", "0") or 0)
            except ValueError:
                return False
            lsa = next((c for c in p if ln(c) == "linesegarray"), None)
            ls = next((l for l in lsa if ln(l) == "lineseg"), None) if lsa is not None else None
            lh = int(ls.get("vertsize", "0") or 0) if ls is not None else 0
            return 0 < vo < 2 ** 31 and vo >= max(lh, 1000)
        before = [o[1] for o in pending_objs if o[2] == 0 and o[1] and not _below(o)]
        after = [o[1] for o in pending_objs if (o[2] > 0 or (o[2] == 0 and _below(o))) and o[1]]
        if before and blk and len(text.strip()) and all(o[2] == 0 for o in pending_objs):
            pass
        def _fl(xs):
            r = []
            for x in xs:
                r.extend(x["blocks"] if x.get("t") == "_flow" else [x])
            return r
        before, after = _fl(before), _fl(after)
        res = []
        res.extend(out)
        res.extend(before)
        if blk:
            res.append(blk)
        res.extend(after)
        return res

    def _text(self, t, cid, add_text, ctx):
        if t.text:
            add_text(t.text, cid)
        for c in t:
            n = ln(c)
            if n == "tab":
                add_text("\t", cid)
            elif n == "lineBreak":
                add_text("\n", cid)
            elif n in ("nbSpace", "fwSpace"):
                add_text(" ", cid)
            elif n == "hyphen":
                add_text("-", cid)
            elif n == "deleteBegin":
                ctx.deleting += 1
            elif n == "deleteEnd":
                ctx.deleting = max(0, ctx.deleting - 1)
            elif n in ("insertBegin", "insertEnd", "markpenBegin", "markpenEnd", "titleMark"):
                pass
            if c.tail:
                add_text(c.tail, cid)

    def _ctrl(self, ctrl, ctx, buf, links, out, cid):
        for c in ctrl:
            n = ln(c)
            if n in ("header", "footer"):
                sub = first(c, "subList")
                txt = self.sublist_text(sub, ctx)
                key = (n, txt)
                if txt.strip() and key not in ctx.chrome_seen:
                    ctx.chrome_seen.add(key)
                    out.append({"t": "p", "text": txt, "role": n, "style": {}, "page": ctx.page})
            elif n in ("footNote", "endNote"):
                if n == "footNote":
                    ctx.fn_no += 1
                    no = ctx.fn_no
                    mark = "[^%d]" % no
                else:
                    ctx.en_no += 1
                    no = ctx.en_no
                    mark = "[^e%d]" % no
                buf.append(mark)
                sub = first(c, "subList")
                txt = self.sublist_text(sub, ctx, skip_autonum=True).strip()
                nb = {"t": "p", "text": "%s: %s" % (mark, txt), "role": "footnote" if n == "footNote" else "endnote",
                      "style": {}, "note_no": no}
                (ctx.notes if n == "footNote" else ctx.endnotes).append(nb)
            elif n == "fieldBegin":
                ftype = c.get("type", "")
                if ftype == "HYPERLINK":
                    url = ""
                    for sp in c.iter():
                        if ln(sp) == "stringParam" and sp.get("name") == "Path":
                            url = (sp.text or "").strip()
                        elif ln(sp) == "stringParam" and sp.get("name") == "Command" and not url:
                            url = (sp.text or "").split(";")[0].replace("\\:", ":").strip()
                    ctx.fields.append((c.get("id"), ftype, url, len("".join(buf))))
                elif ftype == "MEMO":
                    sub = first(c, "subList")
                    txt = self.sublist_text(sub, ctx).strip()
                    author = ""
                    for sp in c.iter():
                        if ln(sp) == "stringParam" and sp.get("name") == "Author":
                            author = sp.text or ""
                    if txt:
                        self.comments.append({"author": author, "text": txt, "page": ctx.page})
                        out.append({"t": "p", "text": txt, "role": "comment", "style": {}, "author": author})
                    ctx.fields.append((c.get("id"), ftype, "", len("".join(buf))))
                else:
                    ctx.fields.append((c.get("id"), ftype, "", len("".join(buf))))
            elif n == "fieldEnd":
                bid = c.get("beginIDRef")
                for i in range(len(ctx.fields) - 1, -1, -1):
                    if ctx.fields[i][0] == bid:
                        fid, ftype, url, start = ctx.fields.pop(i)
                        if ftype == "HYPERLINK" and url:
                            lt = "".join(buf)[start:].strip()
                            if lt:
                                links.append((lt, url))
                        break
            elif n == "hiddenComment":
                txt = self.sublist_text(first(c, "subList"), ctx).strip()
                if txt:
                    self.comments.append({"author": "", "text": txt, "page": ctx.page, "hidden": True})
                    out.append({"t": "p", "text": txt, "role": "comment", "style": {}})
            elif n == "autoNum":
                pass
            elif n == "newNum":
                pass

    def sublist_text(self, sub, ctx, skip_autonum=False):
        if sub is None:
            return ""
        parts = []
        save = (ctx.notes, ctx.page)
        ctx.notes = []
        for p in kids(sub, "p"):
            for b in self.para(p, ctx, in_cell=True):
                parts.append(_block_text(b))
        ctx.notes = save[0] + ctx.notes
        return "\n".join(x for x in parts if x)

    def sublist_blocks(self, sub, ctx):
        if sub is None:
            return []
        out = []
        for p in kids(sub, "p"):
            out.extend(self.para(p, ctx, in_cell=True))
        if ctx.notes:
            out.extend(ctx.notes)
            ctx.notes = []
        return out

    def caption(self, obj, ctx, fig=False):
        cap = first(obj, "caption")
        if cap is None:
            return None
        t = self.sublist_text(first(cap, "subList"), ctx).strip()
        if t and fig:
            _hk = _structure_hconv
            if _hk(None, "hwpxautocap") and _AUTOCAP_RE.match(t) and (find_desc(cap, "autoNum") is not None or _hk(None, "hwpxautocaplit")):
                fire("r-hwpxautocap", t)
                return None
        return {"text": t, "side": cap.get("side", "BOTTOM")} if t else None

    def _pad(self, el):
        if el is None:
            return (0, 0)
        try:
            return (int(el.get("left", "0") or 0), int(el.get("right", "0") or 0))
        except ValueError:
            return (0, 0)

    def _segs(self, pinfo):
        out = []
        for (s, sz, _), cid in zip(pinfo.get("rsegs") or [], pinfo.get("rcid") or []):
            d = self.h.char.get(cid) or {}
            out.append((s, sz, d.get("ratio"), d.get("spc")))
        return out

    def table(self, tbl, ctx):
        rows = {}
        tpad = self._pad(first(tbl, "inMargin"))
        for tr in kids(tbl, "tr"):
            for tc in kids(tr, "tc"):
                ad = first(tc, "cellAddr")
                sp = first(tc, "cellSpan")
                r = int(ad.get("rowAddr", "0")) if ad is not None else len(rows)
                c = int(ad.get("colAddr", "0")) if ad is not None else 0
                rs = int(sp.get("rowSpan", "1")) if sp is not None else 1
                cs = int(sp.get("colSpan", "1")) if sp is not None else 1
                ctx.fill_stack.append(self.h.fill.get(tc.get("borderFillIDRef"), False) or ctx.fill_stack[-1])
                _sz = first(tc, "cellSz")
                try:
                    _cw = int(_sz.get("width")) if _sz is not None else None
                except (TypeError, ValueError):
                    _cw = None
                ctx._tdepth = getattr(ctx, "_tdepth", 0) + 1
                try:
                    _kids = self.sublist_blocks(first(tc, "subList"), ctx)
                finally:
                    ctx._tdepth -= 1
                cell = {"r": r, "c": c, "rs": max(1, rs), "cs": max(1, cs), "header": tc.get("header") == "1", "w": _cw,
                        "kids": _kids,
                        "bv": self.h.border.get(tc.get("borderFillIDRef")), "tint": self.h.tint.get(tc.get("borderFillIDRef")),
                        "pad": self._pad(first(tc, "cellMargin")) if tc.get("hasMargin") == "1" else tpad}
                ctx.fill_stack.pop()
                rows.setdefault(r, []).append(cell)
        if not rows:
            return None
        grid = [sorted(rows[r], key=lambda x: x["c"]) for r in sorted(rows)]
        rmap = {r: i for i, r in enumerate(sorted(rows))}
        for row in grid:
            for c in row:
                c["r"] = rmap[c["r"]]
        ncols = int(tbl.get("colCnt", "0") or 0) or max(c["c"] + c["cs"] for row in grid for c in row)
        _hs = _structure_hconv
        if _hs(None, "hwpslv26"):
            from ..tablegrid import drop_slivers_w
            _n0 = ncols
            grid, ncols = drop_slivers_w(grid, ncols, x0=_hs(None, "hwxsliv0"))
            if ncols != _n0:
                fire("r-hwpslv", "", dropped=_n0 - ncols)
        cellgap.share_edges(grid)
        cellgap.mark(grid, self._segs)
        if _hs(None, "hwlaytbl") and not getattr(ctx, "_tdepth", 0) and self._layout_table(tbl, grid):
            fire("r-hwlaytbl", "", cells=sum(len(r) for r in grid))
            return {"t": "_flow", "blocks": [k for row in grid for c in row for k in c["kids"]]}
        t = {"t": "table", "rows": grid, "ncols": ncols, "kind": "native"}
        if _hs(None, "hwpslv26") and _hs(None, "hwpslv26n") and ncols != _n0:
            t["_slv"] = True
        cap = self.caption(tbl, ctx)
        if cap:
            t["caption"] = cap
        return t

    def _layout_table(self, tbl, grid):
        cells = [c for row in grid for c in row]
        tb = self.h.border.get(tbl.get("borderFillIDRef"))
        if tb is None or any(tb) or any(c.get("bv") is None or any(c["bv"]) for c in cells):
            return False
        if first(tbl, "caption") is not None:
            return False
        ne = 0
        for c in cells:
            if not c["kids"]:
                continue
            if any(k.get("t") != "p" for k in c["kids"]):
                return False
            txs = [_block_text(k).strip() for k in c["kids"]]
            txs = [x for x in txs if x]
            if not txs:
                continue
            if any(len(x) < 20 or len(x.split()) < 4 for x in txs):
                return False
            ne += 1
        return ne >= 2

    def _pos_bbox(self, obj):
        sz = first(obj, "sz")
        if sz is None:
            sz = first(obj, "curSz")
        pos = first(obj, "pos")
        if sz is None:
            return None, None
        w, h = int(sz.get("width", "0") or 0), int(sz.get("height", "0") or 0)
        if (w <= 0 or h <= 0) and first(obj, "sz") is None:
            w, h = _group_child_size(obj, w, h)
        info = {"w_pt": w / HWPUNIT_PER_PT, "h_pt": h / HWPUNIT_PER_PT}
        if pos is not None:
            info.update({"inline": pos.get("treatAsChar") == "1", "vrel": pos.get("vertRelTo"),
                         "hrel": pos.get("horzRelTo"), "voff": int(pos.get("vertOffset", "0") or 0) / HWPUNIT_PER_PT,
                         "hoff": int(pos.get("horzOffset", "0") or 0) / HWPUNIT_PER_PT})
        return info, None

    def picture(self, pic, ctx):
        img = find_desc(pic, "img")
        ref = img.get("binaryItemIDRef") if img is not None else None
        src = self.bin.get(ref) if ref else None
        if src and not src.startswith("BinData/") and ("BinData/" + posixpath.basename(src)) in self.names:
            src = "BinData/" + posixpath.basename(src)
        sc = first(pic, "shapeComment")
        alt = (sc.text or "").strip() if sc is not None else ""
        if alt and _boilerplate_alt(alt):
            fire("r-altfilter", alt)
            alt = ""
        info, _ = self._pos_bbox(pic)
        b = {"t": "figure", "kind": "image", "alt": alt, "src": src, "geom": info}
        cap = self.caption(pic, ctx, fig=True)
        if cap:
            b["caption"] = cap
        elif not alt and info and _hwp_tinypic(info["w_pt"], info["h_pt"]):
            if _structure_hconv(None, "hwtinyread") and figvlm.media.get() is not None and figvlm.small.get() is None and min(info["w_pt"], info["h_pt"]) >= figvlm.LINE:
                b["small"] = True
                return b
            fire("r-hwtinypic", src or "", w=round(info["w_pt"]), h=round(info["h_pt"]))
            if not (src and min(info["w_pt"], info["h_pt"]) > 0 and mark_small()):
                return None
            b["minor"] = True
        return b

    def ole(self, el, ctx, en):
        info, _ = self._pos_bbox(el)
        b, lines = {"t": "figure", "kind": "chart" if en == "chart" else "ole", "alt": "", "src": None, "geom": info}, []
        ref = el.get("chartIDRef") or el.get("binaryItemIDRef")
        if ref:
            href = self.bin.get(ref, ref)
            cand = [n for n in (href, "Chart/" + posixpath.basename(href)) if n in self.names]
            if cand and cand[0].lower().endswith(".xml"):
                from .ooxml_chart import chart_label_lines, chart_xml_to_table, label_blocks
                try:
                    tab, title = chart_xml_to_table(self.z.read(cand[0]))
                    lines = label_blocks(chart_label_lines, self.z.read(cand[0]))
                except Exception:  # noqa: BLE001
                    tab, title = None, ""
                if tab:
                    b["kind"] = "chart"
                    b["data"] = tab
                    b["alt"] = "" if lines else title or ""
            b["src"] = cand[0] if cand else None
        sc = first(el, "shapeComment")
        if sc is not None and sc.text and not b["alt"] and not _boilerplate_alt(sc.text.strip()):
            b["alt"] = sc.text.strip()
        cap = self.caption(el, ctx, fig=True)
        if cap:
            b["caption"] = cap
        return {"t": "_flow", "blocks": lines + [b]} if lines else b

    def equation(self, el):
        sc = first(el, "script")
        script = "".join(sc.itertext()) if sc is not None else ""
        if not script.strip():
            return None
        try:
            latex = hwp_eqn_to_latex(script)
        except Exception:  # noqa: BLE001
            latex = script.strip()
        return {"t": "eq", "latex": latex, "script": script, "display": True}

    def _bullet_glyph(self, el):
        info, _ = self._pos_bbox(el)
        if not info or not info.get("inline") or info["w_pt"] > 24 or info["h_pt"] > 24 or info["w_pt"] <= 0:
            return None
        kinds = {ln(c) for c in el.iter()}
        if "ellipse" in kinds:
            return "○"
        if "rect" in kinds or "polygon" in kinds:
            return "□"
        return "•"

    def shape(self, el, ctx):
        en = ln(el)
        kids_out = []
        if en == "container":
            ctx.fill_stack.append(ctx.fill_stack[-1] or any(ln(c) == "pic" or _shape_ground(c, False) for c in el))
            for c in el:
                if ln(c) in ("rect", "ellipse", "polygon", "curve", "arc", "line", "connectLine", "container", "pic"):
                    b = self.picture(c, ctx) if ln(c) == "pic" else self.shape(c, ctx)
                    if b:
                        kids_out.append(b)
            ctx.fill_stack.pop()
        else:
            dt = first(el, "drawText")
            if dt is not None:
                ctx.fill_stack.append(_shape_ground(el, ctx.fill_stack[-1]))
                kids_out = self.sublist_blocks(first(dt, "subList"), ctx)
                ctx.fill_stack.pop()
        if not kids_out:
            return None
        info, _ = self._pos_bbox(el)
        return {"t": "box", "kids": kids_out, "geom": info, "shape": en, "_inline": bool(info and info.get("inline") and info["h_pt"] <= 24)}


def words_in_line(text, objs, at):
    if not text.strip():
        return text, objs
    left = []
    for o in reversed(objs):
        b = o[1]
        ks = b.get("kids") or [] if b and b.get("_inline") else []
        w = ks[0].get("text", "").strip() if len(ks) == 1 and ks[0]["t"] == "p" else ""
        if w and len(w) <= 20 and "\n" not in w:
            text = text[:o[at]] + w + " " + text[o[at]:].lstrip()
            fire("r-wordbox", w)
        else:
            left.append(o)
    return text, left[::-1]


def _shape_ground(el, around):
    fb = first(el, "fillBrush")
    for x in fb if fb is not None else ():
        if ln(x) != "winBrush":
            return True
        col = (x.get("faceColor") or "none").upper()
        if col not in ("NONE", ""):
            return col != "#FFFFFF"
    return around


def split_pages(out, splits, start_page, total):
    txt_blocks = [b for b in out if b["t"] == "p" and b.get("role", "paragraph") == "paragraph" and not b.get("outline")]
    if len(txt_blocks) != 1 or len(out) != 1:
        for b in out[1:]:
            b["page"] = start_page + len(splits)
        return out
    b = out[0]
    text = b["text"]
    n_last = len(text)
    parts, last = [], 0
    for k, tp in enumerate(splits):
        cut = int(round(len(text) * tp / max(total, n_last)))
        sp = text.rfind(" ", last, cut + 1)
        cut = sp if sp > last else cut
        parts.append(text[last:cut].strip())
        last = cut
    parts.append(text[last:].strip())
    res = []
    for k, t in enumerate(parts):
        if not t:
            continue
        nb = dict(b, text=t, page=start_page + k)
        if k > 0:
            nb["continued"] = True
            nb.pop("list", None)
        res.append(nb)
    fire("r-pagesplit", text, parts=len(res))
    return res or out


def _block_text(b):
    t = b.get("t")
    if t == "p":
        return b.get("text", "") if b.get("role") not in ("comment",) else ""
    if t == "table":
        return " ".join(_block_text(k) for row in b["rows"] for c in row for k in c["kids"])
    if t == "box":
        return "\n".join(_block_text(k) for k in b["kids"])
    if t == "eq":
        return "$%s$" % b.get("latex", "")
    if t == "figure":
        return b.get("alt", "")
    return ""


_CTRL_RE = _rx9


def _clean(s):
    s = _CTRL_RE.sub("", s)
    s = s.replace("\t", " ")
    s = _rx10.sub(" ", s)
    return s.strip(" ")


from .. import _nat as _NAT  # noqa: E402

if _NAT.engine is not None and "reader" not in _NAT.OFF and hasattr(_NAT.engine, "bind_clean"):
    try:
        _clean = _NAT.engine.bind_clean(_clean)
    except Exception:  # noqa: BLE001
        pass


_BOILER = _rx11


_PROP = _rx12


def _group_child_size(obj, w, h):
    org = first(obj, "orgSz")
    if org is None:
        return w, h
    ow, oh = int(org.get("width", "0") or 0), int(org.get("height", "0") or 0)
    sx = sy = 1.0
    ri = first(obj, "renderingInfo")
    if ri is not None:
        for m in ri:
            if ln(m) == "scaMatrix":
                try:
                    sx *= float(m.get("e1", "1"))
                    sy *= float(m.get("e5", "1"))
                except ValueError:
                    pass
    return int(round(ow * sx)), int(round(oh * sy))


def _hwp_tinypic(w_pt, h_pt):
    hconv = _structure_hconv
    return hconv(None, "hwtinypic") and (w_pt <= 0 or h_pt <= 0 or h_pt <= 40)


def _boilerplate_alt(s):
    lines = [x.strip() for x in s.splitlines() if x.strip()]
    if not lines:
        return True
    return bool(_BOILER.match(lines[0])) and all(_BOILER.match(x) or _PROP.match(x) for x in lines)


def read(path):
    r = HwpxReader(path)
    blocks, ctx = r.read()
    W = H = None
    for s in r.sections[:1]:
        sc = getattr(r, "_sec0", None)
        root = sc[1] if sc is not None and sc[0] == s else r._xml(s)
        pp = find_desc(root, "pagePr") if root is not None else None
        if pp is not None:
            W, H = int(pp.get("width", "59528")) / HWPUNIT_PER_PT, int(pp.get("height", "84186")) / HWPUNIT_PER_PT
            if pp.get("landscape") == "NARROWLY":
                W, H = H, W
    meta = r.meta()
    return {"blocks": blocks, "meta": meta, "n_pages": ctx.page, "page_wh": (W, H) if W else None,
            "comments": r.comments, "warnings": r.warnings, "zip": r.z, "bin": r.bin}
