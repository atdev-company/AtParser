# SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
# “본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.”
"""Reader for binary HWP files, implemented with reference to the format specification published by Hancom."""
import re
import struct
import zlib

import olefile

from .. import cellgap, hwplook, numfmt
from ..eqn import hwp_eqn_to_latex
from ..trace import fire
from .hwpx import _boilerplate_alt, _clean, OUTLINE_STYLE_RE, HEADING_STYLE_RE, split_pages  # noqa: F401
import re as _re_hoist
_rx1 = _re_hoist.compile('\\^(\\d+)')
_rx2 = _re_hoist.compile('\\d+')
_rx3 = _re_hoist.compile('\\s*\\d{1,3}\\)?\\s*')

T_DOC_PROPS, T_ID_MAP, T_BIN, T_FACE, T_BORDER, T_CHAR, T_TAB, T_NUMBERING, T_BULLET, T_PARA, T_STYLE = range(16, 27)
T_DISTRIBUTE = 28
T_PARA_HEADER, T_PARA_TEXT, T_PARA_CHAR, T_PARA_LINE, T_PARA_RANGE, T_CTRL_HEADER, T_LIST_HEADER, T_PAGE_DEF = range(66, 74)
T_SHAPE_COMP, T_TABLE = 76, 77
T_SC_LINE, T_SC_RECT, T_SC_ELLIPSE, T_SC_ARC, T_SC_POLYGON, T_SC_CURVE, T_SC_OLE, T_SC_PICTURE, T_SC_CONTAINER = range(78, 87)
T_CTRL_DATA, T_EQEDIT, T_SC_TEXTART = 87, 88, 90
T_CHART_DATA = 95

HEAD_TYPES = {0: "NONE", 1: "OUTLINE", 2: "NUMBER", 3: "BULLET"}
NUM_FORMATS = ["DIGIT", "CIRCLED_DIGIT", "ROMAN_CAPITAL", "ROMAN_SMALL", "LATIN_CAPITAL", "LATIN_SMALL",
               "CIRCLED_LATIN_CAPITAL", "CIRCLED_LATIN_SMALL", "HANGUL_SYLLABLE", "CIRCLED_HANGUL_SYLLABLE",
               "HANGUL_JAMO", "CIRCLED_HANGUL_JAMO", "HANGUL_PHONETIC", "IDEOGRAPH", "CIRCLED_IDEOGRAPH"]
INLINE = {4, 5, 6, 7, 8, 9, 19, 20}
EXTENDED = {1, 2, 3, 11, 12, 14, 15, 16, 17, 18, 21, 22, 23}


def ctrl_id(v):
    return struct.pack(">I", v).decode("latin-1")


def _float_vo(d):
    if len(d) < 12:
        return 0
    attr = struct.unpack_from("<I", d, 4)[0]
    if attr & 1 or ((attr >> 3) & 3) != 2:
        return 0
    vo = struct.unpack_from("<i", d, 8)[0]
    return vo if vo > 0 else 0


def _abs_geo(d):
    if len(d) < 16:
        return None
    attr = struct.unpack_from("<I", d, 4)[0]
    if attr & 1 or ((attr >> 3) & 3) > 1 or ((attr >> 8) & 3) > 1:
        return None
    return struct.unpack_from("<ii", d, 8)


def _float_sorted(pending):
    idx = [i for i, pe in enumerate(pending) if len(pe) > 3 and pe[3] is not None and pe[1]]
    if len(idx) < 2:
        return pending
    grp = {}
    for i in idx:
        grp.setdefault(pending[i][0], []).append(i)
    out = list(pending)
    for pos, ii in grp.items():
        if len(ii) < 2:
            continue
        srt = sorted(ii, key=lambda i: (round(pending[i][3][0] / 600.0), pending[i][3][1]))
        for slot, src in zip(ii, srt):
            out[slot] = pending[src]
    return out


class Rec:
    __slots__ = ("tag", "level", "data", "kids")

    def __init__(self, tag, level, data):
        self.tag, self.level, self.data, self.kids = tag, level, data, []


def records(buf):
    out = []
    i, n = 0, len(buf)
    while i + 4 <= n:
        h = struct.unpack_from("<I", buf, i)[0]
        i += 4
        tag, level, size = h & 0x3FF, (h >> 10) & 0x3FF, (h >> 20) & 0xFFF
        if size == 0xFFF:
            if i + 4 > n:
                break
            size = struct.unpack_from("<I", buf, i)[0]
            i += 4
        out.append(Rec(tag, level, buf[i:i + size]))
        i += size
    return out


def tree(recs):
    root = Rec(-1, -1, b"")
    stack = [root]
    for r in recs:
        while len(stack) > 1 and stack[-1].level >= r.level:
            stack.pop()
        stack[-1].kids.append(r)
        stack.append(r)
    return root


def hwpstr(b, off):
    if off + 2 > len(b):
        return "", off
    n = struct.unpack_from("<H", b, off)[0]
    s = b[off + 2: off + 2 + 2 * n].decode("utf-16-le", "replace")
    return s, off + 2 + 2 * n


def _msvc_rand(seed):
    s = seed & 0xFFFFFFFF
    while True:
        s = (s * 214013 + 2531011) & 0xFFFFFFFF
        yield (s >> 16) & 0x7FFF


def decrypt_view_text(raw):
    h = struct.unpack_from("<I", raw, 0)[0]
    size = (h >> 20) & 0xFFF
    off = 4
    if size == 0xFFF:
        size = struct.unpack_from("<I", raw, 4)[0]
        off = 8
    data = bytearray(raw[off:off + 256])
    seed = struct.unpack_from("<I", data, 0)[0]
    rnd = _msvc_rand(seed)
    i = 0
    while i < 256:
        val = next(rnd) & 0xFF
        cnt = (next(rnd) & 0x0F) + 1
        for _ in range(cnt):
            if i >= 256:
                break
            if i >= 4:
                data[i] ^= val
            i += 1
    k = 4 + (seed & 0x0F)
    key = bytes(data[k:k + 16])
    from .aes import aes128_ecb_decrypt
    body = raw[off + size:]
    body = body[: len(body) - len(body) % 16]
    return aes128_ecb_decrypt(key, body)


def _hc97():
    from ..structure import hconv
    return hconv(None, "robust97")


def _shape_ground(d):
    p = (8 if d[:4] == d[4:8] else 4) + 42
    if len(d) < p + 2:
        return None
    p += 2 + 48 + 96 * struct.unpack_from("<H", d, p)[0] + 13
    if len(d) < p + 8:
        return None
    kind, col = struct.unpack_from("<II", d, p)
    if kind & 6:
        return True
    return col & 0xFFFFFF != 0xFFFFFF if kind & 1 else None


def _strip(d, kids, page_w):
    p = 8 if d[:4] == d[4:8] else 4
    if len(d) < p + 28 or not page_w:
        return False
    w, h = (x / 100.0 for x in struct.unpack_from("<II", d, p + 20))
    lines = lambda bl: [y for b in bl for y in ([(b, bl)] if b["t"] == "p" and (b.get("text") or "").strip() else lines(b.get("kids") or []))]  # noqa: E731
    t = lines(kids)
    if w < 0.75 * page_w or h > 60 or not 1 <= len(t) <= 2 or any("\n" in b["text"].strip() for b, _ in t) or len(t) == 2 and len(t[0][0]["text"].strip()) > 6:
        return False
    if len(t) == 2:
        (a, around), (b, _) = t
        b["text"] = a["text"].strip() + " " + b["text"].strip()
        around[:] = [x for x in around if x is not a]
    return True


class Hwp5Reader:
    def __init__(self, path):
        self.ole = olefile.OleFileIO(path)
        fh = self.ole.openstream("FileHeader").read()
        if not fh.startswith(b"HWP Document File"):
            raise ValueError("not an HWP 5 file")
        self.version = struct.unpack_from("<I", fh, 32)[0]
        props = struct.unpack_from("<I", fh, 36)[0]
        self.compressed = bool(props & 1)
        self.password = bool(props & 2)
        self.distribution = bool(props & 4)
        if self.password:
            raise ValueError("password-protected HWP is not supported")
        self.warnings = []
        self.comments = []
        self.laid_out = False
        self._docinfo()

    def _stream(self, name, decrypt=False):
        raw = self.ole.openstream(name).read()
        if not raw and self.ole.get_size(name) > 0 and _hc97():
            raise ValueError("stream %s is cut off (file truncated)" % name)
        if decrypt:
            raw = decrypt_view_text(raw)
        if self.compressed:
            try:
                return zlib.decompress(raw, -15)
            except zlib.error:
                d = zlib.decompressobj(-15)
                return d.decompress(raw)
        return raw

    def _filled(self, bf):
        return 1 <= bf <= len(self.fills) and bool(self.fills[bf - 1])

    def _docinfo(self):
        recs = records(self._stream("DocInfo"))
        self.faces, self.chars, self.paras, self.styles, self.bins = [], [], [], [], []
        self.numberings, self.bullets, self.borders, self.fills, self.tints = [], [], [], [], []
        for r in recs:
            b = r.data
            if r.tag == T_FACE:
                name, _ = hwpstr(b, 1)
                self.faces.append(name)
            elif r.tag == T_CHAR and len(b) >= 56:
                face = struct.unpack_from("<H", b, 0)[0]
                size = struct.unpack_from("<i", b, 42)[0] / 100.0
                pr = struct.unpack_from("<I", b, 46)[0]
                color = struct.unpack_from("<I", b, 52)[0]
                self.chars.append({"size": size, "italic": bool(pr & 1), "bold": bool(pr & 2), "face": face,
                                   "sup": bool(pr & (1 << 15)), "sub": bool(pr & (1 << 16)),
                                   "ratio": b[14], "spc": struct.unpack_from("<b", b, 21)[0],
                                   "color": "#%02X%02X%02X" % (color & 0xFF, (color >> 8) & 0xFF, (color >> 16) & 0xFF),
                                   "ground": len(b) >= 64 and struct.unpack_from("<I", b, 60)[0] & 0xFFFFFF != 0xFFFFFF or len(b) >= 70 and self._filled(struct.unpack_from("<H", b, 68)[0])})
            elif r.tag == T_PARA and len(b) >= 42:
                p1 = struct.unpack_from("<I", b, 0)[0]
                left, right, indent = struct.unpack_from("<iii", b, 4)
                head_id = struct.unpack_from("<H", b, 30)[0]
                self.paras.append({"head": HEAD_TYPES.get((p1 >> 23) & 3, "NONE"), "head_level": (p1 >> 25) & 7,
                                   "head_id": head_id, "left": left, "right": right, "indent": indent,
                                   "align": ["JUSTIFY", "LEFT", "RIGHT", "CENTER", "DISTRIBUTE", "DIVIDE"][(p1 >> 2) & 7]
                                   if ((p1 >> 2) & 7) < 6 else "",
                                   "page_break_before": bool(p1 & (1 << 19)), "ground": self._filled(struct.unpack_from("<H", b, 32)[0])})
            elif r.tag == T_STYLE:
                name, o = hwpstr(b, 0)
                eng, o = hwpstr(b, o)
                para_id = struct.unpack_from("<H", b, o + 4)[0] if o + 6 <= len(b) else 0
                char_id = struct.unpack_from("<H", b, o + 6)[0] if o + 8 <= len(b) else 0
                self.styles.append({"name": name, "eng": eng, "para": para_id, "char": char_id})
            elif r.tag == T_NUMBERING:
                levels, o = {}, 0
                for lv in range(1, 8):
                    if o + 12 > len(b):
                        break
                    pr = struct.unpack_from("<I", b, o)[0]
                    o += 12
                    fmt_s, o = hwpstr(b, o)
                    nf = (pr >> 5) & 0x1F
                    levels[lv] = [NUM_FORMATS[nf] if nf < len(NUM_FORMATS) else "DIGIT", fmt_s, 1]
                start = struct.unpack_from("<H", b, o)[0] if o + 2 <= len(b) else 1
                o += 2
                for lv in range(1, 8):
                    if o + 4 <= len(b) and lv in levels:
                        levels[lv][2] = struct.unpack_from("<I", b, o)[0] or 1
                    o += 4
                self.numberings.append({"levels": {k: tuple(v) for k, v in levels.items()}, "start": start})
            elif r.tag == T_BORDER:
                vis = []
                for k in range(4):
                    o = 2 + 6 * k
                    vis.append(len(b) > o and b[o] != 0)
                self.borders.append(tuple(vis))
                filled, tint = False, None
                if len(b) >= 36:
                    ftype = struct.unpack_from("<I", b, 32)[0]
                    if ftype & 1 and len(b) >= 40:
                        col = struct.unpack_from("<I", b, 36)[0]
                        filled = (col & 0xFFFFFF) != 0xFFFFFF
                        tint = col & 0xFFFFFF if filled else None
                    elif ftype & 6:
                        filled, tint = True, "*"
                self.fills.append(filled)
                self.tints.append(tint)
            elif r.tag == T_BULLET:
                ch = b[12:14].decode("utf-16-le", "replace") if len(b) >= 14 else "•"
                self.bullets.append(ch)
            elif r.tag == T_BIN:
                pr = struct.unpack_from("<H", b, 0)[0]
                typ = pr & 0xF
                if typ == 0:
                    self.bins.append(None)
                else:
                    bid = struct.unpack_from("<H", b, 2)[0]
                    ext, _ = hwpstr(b, 4)
                    _nm = "BinData/BIN%04X.%s" % (bid, ext.lower())
                    from ..structure import hconv as _hcb
                    if _hcb(None, "figstd"):
                        if getattr(self, "_bincand", None) is None:
                            self._bincand = {"/".join(e).lower(): "/".join(e) for e in self.ole.listdir() if e and e[0] == "BinData"}
                        _cand = self._bincand
                        _nm = _cand.get(_nm.lower(), "BinData/BIN%04X.%s" % (bid, ext))
                    self.bins.append(_nm)

    def char_style(self, cid):
        c = self.chars[cid] if cid is not None and 0 <= cid < len(self.chars) else {}
        return {"size": c.get("size", 10.0), "bold": c.get("bold", False), "italic": c.get("italic", False),
                "font": self.faces[c["face"]] if c and c.get("face", 0) < len(self.faces) else "",
                "color": c.get("color", "#000000")}

    def auto_number(self, num_idx, level, ctx):
        if not (0 <= num_idx < len(self.numberings)):
            return ""
        nb = self.numberings[num_idx]
        cnt = ctx.counters.setdefault(num_idx, [0] * 11)
        level = max(1, min(7, level))
        lv = nb["levels"]
        cnt[level] += 1
        for k in range(level + 1, 11):
            cnt[k] = 0
        fmt, text, _ = lv.get(level, ("DIGIT", "^%d." % level, 1))

        def rep(mo):
            k = int(mo.group(1))
            f = lv.get(k, ("DIGIT", "", 1))
            return numfmt.fmt(max(cnt[k], 1) + (f[2] - 1), f[0])
        return _rx1.sub(rep, text or "")

    def sections(self):
        names = []
        storage = "ViewText" if self.distribution else "BodyText"
        for e in self.ole.listdir():
            if len(e) == 2 and e[0] == storage and e[1].startswith("Section"):
                names.append("/".join(e))
        names.sort(key=lambda n: int(_rx2.findall(n)[-1]))
        return names

    def read(self):
        from .hwpx import Ctx
        ctx = Ctx()
        blocks = []
        self.page_wh = None
        for si, name in enumerate(self.sections()):
            try:
                buf = self._stream(name, decrypt=self.distribution)
            except Exception as e:  # noqa: BLE001
                self.warnings.append("section %s: %s" % (name, e))
                continue
            root = tree(records(buf))
            if si > 0:
                ctx.page += 1
                ctx.last_vert = -1
            self.outline_num = None
            for r in root.kids:
                if r.tag == T_PARA_HEADER:
                    self._top_para(r, ctx, blocks)
        if ctx.endnotes:
            blocks.extend(ctx.endnotes)
        if not self.laid_out:
            for b in blocks:
                if b.get("role") in ("header", "footer"):
                    b["_nolayout"] = True
        if not blocks and self.warnings and _hc97() and any(w.startswith("section ") for w in self.warnings):
            raise ValueError("no section could be read: %s" % self.warnings[0][:80])
        return blocks, ctx

    def _top_para(self, ph, ctx, blocks):
        d = ph.data
        brk = d[11] if len(d) > 11 else 0
        pidx = struct.unpack_from("<H", d, 8)[0] if len(d) >= 10 else 0
        pp = self.paras[pidx] if pidx < len(self.paras) else {}
        if (brk & 0x04 or brk & 0x01 or pp.get("page_break_before")) and blocks:
            ctx.page += 1
            ctx.last_vert = -1
        segs, tps = [], []
        for k in ph.kids:
            if k.tag == T_PARA_LINE:
                self.laid_out = True
                for j in range(0, len(k.data) - 35, 36):
                    tps.append(struct.unpack_from("<I", k.data, j)[0])
                    segs.append(struct.unpack_from("<i", k.data, j + 4)[0])
        if segs:
            if ctx.last_vert >= 0 and segs[0] < ctx.last_vert - 100 and blocks:
                ctx.page += 1
            ctx.last_vert = segs[0]
        start = ctx.page
        out = self.para(ph, ctx)
        prev = None
        splits = []
        for v, tp in zip(segs, tps):
            if prev is not None and v < prev - 100:
                ctx.page += 1
                splits.append(tp)
            prev = v
        if prev is not None:
            ctx.last_vert = prev
        for b in out:
            b.setdefault("page", start)
        if splits:
            nchars = struct.unpack_from("<I", ph.data, 0)[0] & 0x7FFFFFFF if len(ph.data) >= 4 else max(tps) + 1
            out = split_pages(out, splits, start, max(nchars, max(tps) + 1))
        if not out and blocks and blocks[-1].get("t") == "table":
            blocks[-1]["_gapafter"] = blocks[-1].get("_gapafter", 0) + 1
        blocks.extend(out)
        if ctx.notes:
            for n in ctx.notes:
                n["page"] = ctx.page
            blocks.extend(ctx.notes)
            ctx.notes = []

    def para_info(self, ph):
        d = ph.data
        pidx = struct.unpack_from("<H", d, 8)[0] if len(d) >= 10 else 0
        sidx = d[10] if len(d) > 10 else 0
        pp = self.paras[pidx] if pidx < len(self.paras) else {}
        st = self.styles[sidx] if sidx < len(self.styles) else {}
        outline, lst = None, None
        mh = HEADING_STYLE_RE.match(st.get("name", "")) or HEADING_STYLE_RE.match(st.get("eng", ""))
        head = pp.get("head", "NONE")
        if head == "OUTLINE":
            outline = pp.get("head_level", 0) + 1
        elif mh:
            outline = int(mh.group(1))
        elif head in ("NUMBER", "BULLET"):
            lst = {"level": pp.get("head_level", 0), "ordered": head == "NUMBER", "head_id": pp.get("head_id", 0),
                   "kind": head}
        return pp, st, outline, lst

    def para(self, ph, ctx, in_cell=False):
        pp, st, outline, lst = self.para_info(ph)
        text_rec = next((k for k in ph.kids if k.tag == T_PARA_TEXT), None)
        char_rec = next((k for k in ph.kids if k.tag == T_PARA_CHAR), None)
        ctrls = [k for k in ph.kids if k.tag == T_CTRL_HEADER]
        runs = []
        if char_rec is not None:
            for j in range(0, len(char_rec.data) - 7, 8):
                runs.append(struct.unpack_from("<II", char_rec.data, j))
        buf, sizes, links, out, pending = [], {}, [], [], []
        rsegs = []
        rcid = []
        ci = 0
        field_stack = []
        if text_rec is not None:
            w = text_rec.data
            n = len(w) // 2
            i = 0
            ri = 0
            cur = runs[0][1] if runs else None
            while i < n:
                while ri + 1 < len(runs) and runs[ri + 1][0] <= i:
                    ri += 1
                    cur = runs[ri][1]
                c = struct.unpack_from("<H", w, 2 * i)[0]
                if c >= 32:
                    j = i
                    while j < n and struct.unpack_from("<H", w, 2 * j)[0] >= 32 and \
                            not (ri + 1 < len(runs) and runs[ri + 1][0] <= j):
                        j += 1
                    s = w[2 * i: 2 * j].decode("utf-16-le", "replace")
                    cc = self.chars[cur] if cur is not None and 0 <= cur < len(self.chars) else {}
                    if cc.get("color") in ("#FFFFFF", "#FEFEFE") and not ctx.fill_stack[-1] and not cc.get("ground") and not pp.get("ground") and s.strip():
                        fire("r-invisible", s)
                        i = j
                        continue
                    if cc.get("sup") and _rx3.fullmatch(s):
                        from ..structure import hconv, sup_wrap
                        if hconv(None, "pseudofn"):
                            s = sup_wrap(s)
                    buf.append(s)
                    rsegs.append((s, cc.get('size'), cc.get('bold')))
                    rcid.append(cur)
                    sizes[cur] = sizes.get(cur, 0) + len(s.strip())
                    i = j
                    continue
                if c in INLINE or c in EXTENDED:
                    if c == 9:
                        buf.append("\t")
                    elif c == 4:
                        if field_stack:
                            ftype, url, st0 = field_stack.pop()
                            if ftype == "%hlk" and url:
                                lt = "".join(buf)[st0:].strip()
                                if lt:
                                    links.append((lt, url))
                    elif c in EXTENDED:
                        if ci < len(ctrls):
                            self._control(ctrls[ci], ctx, buf, out, pending, field_stack)
                            ci += 1
                    i += 8
                    continue
                if c == 10:
                    buf.append("\n")
                elif c == 13:
                    pass
                elif c in (24,):
                    buf.append("-")
                elif c in (30, 31):
                    buf.append(" ")
                i += 1
        while ci < len(ctrls):
            self._control(ctrls[ci], ctx, buf, out, pending, field_stack)
            ci += 1
        from .hwpx import words_in_line
        text, pending = words_in_line("".join(buf), pending, 0)
        main = hwplook.of_runs(rsegs, rcid)
        style = hwplook.weight(self.char_style(main if main is not None else runs[0][1] if runs else None))
        prefix = ""
        if outline is not None and pp.get("head") == "OUTLINE":
            nid = (pp.get("head_id") or 0) - 1 if pp.get("head_id") else (self.outline_num or 0)
            prefix = self.auto_number(nid, outline, ctx)
        elif lst is not None:
            if lst["kind"] == "BULLET":
                bi = (lst["head_id"] or 1) - 1
                prefix = self.bullets[bi] if 0 <= bi < len(self.bullets) else "•"
            else:
                prefix = self.auto_number((lst["head_id"] or 1) - 1, lst["level"] + 1, ctx)
        body = text.strip("\r\n")
        blk = None
        if body.strip() or prefix.strip():
            full = (prefix + " " + body.lstrip()) if prefix.strip() and body.strip() else (prefix + body)
            blk = {"t": "p", "text": _clean(full), "style": style, "role": "paragraph", "links": links or None,
                   "pinfo": {"left": pp.get("left", 0), "right": pp.get("right", 0), "indent": pp.get("indent", 0), "align": pp.get("align", ""),
                             "style_name": st.get("name", ""), "outline_style": outline, "nchars": len(body.strip()), "rsegs": rsegs, "rcid": rcid}}
            if outline is not None:
                blk["outline"] = min(outline, 6) if outline <= 7 else None
                if outline <= 7:
                    blk["_authlv"] = blk["outline"]
            if lst is not None:
                blk["list"] = {"level": lst["level"], "ordered": lst["ordered"], "marker": prefix, "explicit": True}
            if in_cell:
                blk["in_cell"] = True
        lh = 0
        lrec = next((k for k in ph.kids if k.tag == T_PARA_LINE), None)
        if lrec is not None and len(lrec.data) >= 12:
            lh = struct.unpack_from("<i", lrec.data, 8)[0]

        def _below(pe):
            if len(pe) < 3 or not blk or not pe[2]:
                return False
            from ..structure import hconv as _hcv
            return bool(_hcv(None, "floatbelow")) and pe[2] >= max(lh, 1000)
        from ..structure import hconv as _hfs
        if _hfs(None, "hwfloatsort"):
            pending = _float_sorted(pending)
        before = [pe[1] for pe in pending if pe[0] == 0 and pe[1] and not _below(pe)]
        after = [pe[1] for pe in pending if (pe[0] > 0 or (pe[0] == 0 and _below(pe))) and pe[1]]
        res = list(out) + before + ([blk] if blk else []) + after
        return res

    def _list_paras(self, rec, ctx, in_cell=True):
        out = []
        for k in rec.kids:
            if k.tag == T_PARA_HEADER:
                out.extend(self.para(k, ctx, in_cell=in_cell))
        if ctx.notes and in_cell:
            out.extend(ctx.notes)
            ctx.notes = []
        return out

    def _text_of(self, blocks):
        from .hwpx import _block_text
        return "\n".join(x for x in (_block_text(b) for b in blocks) if x)

    def _control(self, ch, ctx, buf, out, pending, field_stack):
        d = ch.data
        if len(d) < 4:
            return
        cid = ctrl_id(struct.unpack_from("<I", d, 0)[0])
        pos = len("".join(buf))
        if cid == "secd":
            for k in ch.kids:
                if k.tag == T_PAGE_DEF and len(k.data) >= 8 and self.page_wh is None:
                    w, h = struct.unpack_from("<II", k.data, 0)
                    land = struct.unpack_from("<I", k.data, 36)[0] & 1 if len(k.data) >= 40 else 0
                    self.page_wh = ((h, w) if land else (w, h))
                    self.page_wh = (self.page_wh[0] / 100.0, self.page_wh[1] / 100.0)
            return
        if cid in ("head", "foot"):
            save = ctx.notes
            ctx.notes = []
            txt = self._text_of(self._list_paras(ch, ctx))
            ctx.notes = save
            role = "header" if cid == "head" else "footer"
            if txt.strip() and (role, txt) not in ctx.chrome_seen:
                ctx.chrome_seen.add((role, txt))
                out.append({"t": "p", "text": txt, "role": role, "style": {}, "page": ctx.page})
            return
        if cid in ("fn  ", "en  "):
            if cid == "fn  ":
                ctx.fn_no += 1
                mark = "[^%d]" % ctx.fn_no
            else:
                ctx.en_no += 1
                mark = "[^e%d]" % ctx.en_no
            buf.append(mark)
            save = ctx.notes
            ctx.notes = []
            txt = self._text_of(self._list_paras(ch, ctx)).strip()
            ctx.notes = save
            nb = {"t": "p", "text": "%s: %s" % (mark, txt), "role": "footnote" if cid == "fn  " else "endnote",
                  "style": {}}
            (ctx.notes if cid == "fn  " else ctx.endnotes).append(nb)
            return
        if cid == "tcmt":
            txt = self._text_of(self._list_paras(ch, ctx)).strip()
            if txt:
                self.comments.append({"author": "", "text": txt, "page": ctx.page, "hidden": True})
                out.append({"t": "p", "text": txt, "role": "comment", "style": {}})
            return
        if cid.startswith("%"):
            url = ""
            if cid == "%hlk":
                cmd, _ = hwpstr(d, 9)
                url = cmd.split(";")[0].replace("\\:", ":").strip()
            field_stack.append((cid, url, pos))
            return
        if cid == "tbl ":
            t = self.table(ch, ctx)
            if t:
                pending.append((pos, t, _float_vo(d)))
            return
        if cid == "eqed":
            for k in ch.kids:
                if k.tag == T_EQEDIT and len(k.data) >= 6:
                    script, _ = hwpstr(k.data, 4)
                    if script.strip():
                        try:
                            latex = hwp_eqn_to_latex(script)
                        except Exception:  # noqa: BLE001
                            latex = script.strip()
                        inline = bool(struct.unpack_from("<I", d, 4)[0] & 1) if len(d) >= 8 else False
                        if inline:
                            buf.append(" $%s$ " % latex)
                        else:
                            pending.append((pos, {"t": "eq", "latex": latex, "script": script, "display": True}))
            return
        if cid == "gso ":
            b = self.gso(ch, ctx, d)
            if b and b.get("_tiny"):
                fire("r-hwtinypic", b.get("src") or "")
                return
            if b:
                b["_inline"] = b["t"] == "box" and len(d) >= 24 and bool(struct.unpack_from("<I", d, 4)[0] & 1) and struct.unpack_from("<I", d, 20)[0] <= 2400
                pending.append((pos, b, _float_vo(d), _abs_geo(d)))
            elif not "".join(buf).strip() and len(d) >= 24:
                props = struct.unpack_from("<I", d, 4)[0]
                w, h = struct.unpack_from("<II", d, 16)
                if props & 1 and 0 < w <= 2400 and 0 < h <= 2400:
                    sc = next((k for k in ch.kids if k.tag == T_SHAPE_COMP), None)
                    tags = set()
                    if sc is not None:
                        stack = [sc]
                        while stack:
                            x = stack.pop()
                            tags.add(x.tag)
                            stack.extend(x.kids)
                    g = "○" if T_SC_ELLIPSE in tags else ("□" if (T_SC_RECT in tags or T_SC_POLYGON in tags) else "•")
                    buf.append(g + " ")
                    fire("r-shapebullet", g)
            return
        if cid == "tdut":
            s, _ = hwpstr(d, 4)
            buf.append(s)
            return
        if cid == "tcps":
            s, _ = hwpstr(d, 4)
            buf.append(s)
            return

    def _desc(self, d):
        if len(d) < 44 + 2:
            return ""
        try:
            s, _ = hwpstr(d, 44)
        except Exception:  # noqa: BLE001
            return ""
        return s.strip()

    def _caption(self, ch, ctx):
        for k in ch.kids:
            if k.tag == T_LIST_HEADER:
                break
        return None

    def _segs(self, pinfo):
        out = []
        for (s, sz, _), cid in zip(pinfo.get("rsegs") or [], pinfo.get("rcid") or []):
            d = self.chars[cid] if cid is not None and 0 <= cid < len(self.chars) else {}
            out.append((s, sz, d.get("ratio"), d.get("spc")))
        return out

    def table(self, ch, ctx):
        trec = next((k for k in ch.kids if k.tag == T_TABLE), None)
        if trec is None:
            return None
        tpad = struct.unpack_from("<HH", trec.data, 10) if len(trec.data) >= 14 else (0, 0)
        nrows, ncols = struct.unpack_from("<HH", trec.data, 4) if len(trec.data) >= 8 else (0, 0)
        cells = []
        cur = None
        cap_paras = []
        capdata = b""
        seen_table = False
        for k in ch.kids:
            if k.tag == T_TABLE:
                seen_table = True
                continue
            if k.tag == T_LIST_HEADER:
                if not seen_table:
                    cur = {"caption": True, "kids": []}
                    capdata = k.data
                    continue
                dd = k.data
                if len(dd) >= 16:
                    c, r, cs, rs = struct.unpack_from("<HHHH", dd, 8)
                    cw = struct.unpack_from("<I", dd, 16)[0] if len(dd) >= 20 else None
                else:
                    cw = None
                    c = r = 0
                    cs = rs = 1
                bfi = struct.unpack_from("<H", dd, 32)[0] if len(dd) >= 34 else 0
                pad = struct.unpack_from("<HH", dd, 24) if len(dd) >= 28 and struct.unpack_from("<I", dd, 4)[0] >> 16 & 1 else tpad
                if cur is not None and cur.get("_filled") is not None:
                    ctx.fill_stack.pop()
                filled = self.fills[bfi - 1] if 1 <= bfi <= len(self.fills) else False
                ctx.fill_stack.append(filled or ctx.fill_stack[-1])
                title = len(dd) >= 8 and struct.unpack_from("<I", dd, 4)[0] >> 18 & 1 == 1      # title cell, as header="1" in hwpx
                cur = {"r": r, "c": c, "rs": max(1, rs), "cs": max(1, cs), "header": title, "kids": [], "_filled": filled, "w": cw, "pad": pad,
                       "bv": self.borders[bfi - 1] if 1 <= bfi <= len(self.borders) else None,
                       "tint": self.tints[bfi - 1] if 1 <= bfi <= len(self.tints) else None}
                cells.append(cur)
                continue
            if k.tag == T_PARA_HEADER and cur is not None:
                if cur.get("caption"):
                    cap_paras.extend(self.para(k, ctx, in_cell=True))
                else:
                    cur["kids"].extend(self.para(k, ctx, in_cell=True))
        if cur is not None and cur.get("_filled") is not None:
            ctx.fill_stack.pop()
        if not cells:
            return None
        rows = {}
        for c in cells:
            rows.setdefault(c["r"], []).append(c)
        rmap = {r: i for i, r in enumerate(sorted(rows))}
        grid = []
        for r in sorted(rows):
            row = sorted(rows[r], key=lambda x: x["c"])
            for c in row:
                c["r"] = rmap[r]
            grid.append(row)
        ncols = ncols or max(c["c"] + c["cs"] for c in cells)
        from ..structure import hconv as _hs
        if _hs(None, "hwpslv26"):
            from ..tablegrid import drop_slivers_w
            _n0 = ncols
            grid, ncols = drop_slivers_w(grid, ncols)
            if ncols != _n0:
                fire("r-hwpslv", "", dropped=_n0 - ncols)
        cellgap.share_edges(grid)
        cellgap.mark(grid, self._segs, 0.5)
        t = {"t": "table", "rows": grid, "ncols": ncols, "kind": "native"}
        if _hs(None, "hwpslv26") and _hs(None, "hwpslv26n") and ncols != _n0:
            t["_slv"] = True
        cap = self._text_of(cap_paras).strip()
        if cap:
            t["caption"] = {"text": cap, "side": "BOTTOM"}
            from ..structure import hconv
            if hconv(None, "hwpcapside") and len(capdata) >= 12 and struct.unpack_from("<I", capdata, 8)[0] & 3 == 2:
                t["caption"]["side"] = "TOP"
        return t

    def gso(self, ch, ctx, d):
        desc = self._desc(d)
        sc = next((k for k in ch.kids if k.tag == T_SHAPE_COMP), None)
        cap_paras = []
        cur_cap = False
        for k in ch.kids:
            if k.tag == T_LIST_HEADER:
                cur_cap = True
            elif k.tag == T_PARA_HEADER and cur_cap:
                cap_paras.extend(self.para(k, ctx, in_cell=True))
            elif k.tag == T_SHAPE_COMP:
                break
        b = self._shape(sc, ctx, desc) if sc is not None else None
        cap = self._text_of(cap_paras).strip()
        if b is not None and b.get("t") == "figure" and len(d) >= 24:
            w, h = struct.unpack_from("<II", d, 16)
            if h > 0 and w >= 10 * h:
                b["_bar"] = True
        if b is not None and cap:
            b["caption"] = {"text": cap, "side": "BOTTOM"}
        elif b is not None and b.get("t") == "figure" and b.get("kind") == "image" and not b.get("alt") and len(d) >= 24:
            from ..structure import hconv
            w, h = struct.unpack_from("<II", d, 16)
            if hconv(None, "hwtinypichwp") and (w <= 0 or h <= 0 or h <= 4000):
                b["_tiny"] = True
        return b

    def _shape(self, sc, ctx, desc=""):
        kinds = {k.tag for k in sc.kids}
        if T_SC_PICTURE in kinds:
            pr = next(k for k in sc.kids if k.tag == T_SC_PICTURE)
            src = None
            if len(pr.data) >= 73:
                bid = struct.unpack_from("<H", pr.data, 71)[0]
                if 1 <= bid <= len(self.bins):
                    src = self.bins[bid - 1]
            alt = "" if _boilerplate_alt(desc) else desc
            return {"t": "figure", "kind": "image", "alt": alt, "src": src}
        _grp = False
        if T_SC_CONTAINER not in kinds and T_SHAPE_COMP in kinds and not (kinds & {T_SC_PICTURE, T_SC_OLE, T_LIST_HEADER}):
            from ..structure import hconv
            _grp = hconv(None, "hwpgrp")
        if T_SC_CONTAINER in kinds or _grp:
            kids, parts = [], [k for k in sc.kids if k.tag == T_SHAPE_COMP]
            ctx.fill_stack.append(ctx.fill_stack[-1] or any(_shape_ground(k.data) or any(x.tag == T_SC_PICTURE for x in k.kids) for k in parts))
            for k in parts:
                b = self._shape(k, ctx)
                if b:
                    kids.append(b)
            ctx.fill_stack.pop()
            if _grp:
                def _mark(bl):
                    for x in bl:
                        if x.get("t") == "p":
                            x["_cover"] = x["_grp"] = True
                        elif x.get("t") == "box":
                            _mark(x.get("kids", []))
                if not (hconv(None, "grpstrip") and _strip(sc.data, kids, (self.page_wh or (0,))[0])):
                    _mark(kids)
            return {"t": "box", "kids": kids, "shape": "container"} if kids else None
        if T_SC_OLE in kinds:
            return {"t": "figure", "kind": "ole", "alt": "" if _boilerplate_alt(desc) else desc, "src": None}
        paras = []
        has_list = False
        ground = _shape_ground(sc.data)
        ctx.fill_stack.append(ctx.fill_stack[-1] if ground is None else ground)
        for k in sc.kids:
            if k.tag == T_LIST_HEADER:
                has_list = True
            elif k.tag == T_PARA_HEADER and has_list:
                paras.extend(self.para(k, ctx, in_cell=True))
        ctx.fill_stack.pop()
        if paras:
            return {"t": "box", "kids": paras, "shape": "textbox"}
        if T_SC_TEXTART in kinds:
            ta = next(k for k in sc.kids if k.tag == T_SC_TEXTART)
            s, _ = hwpstr(ta.data, 0)
            if s.strip():
                return {"t": "box", "kids": [{"t": "p", "text": s.strip(), "role": "paragraph", "style": {}}]}
        return None

    def meta(self):
        out = {"title": None, "author": None, "creation date": None, "modification date": None}
        try:
            m = self.ole.get_metadata()
            out["title"] = (m.title or b"").decode("utf-8", "replace") or None if isinstance(m.title, bytes) else m.title
            out["author"] = (m.author or b"").decode("utf-8", "replace") or None if isinstance(m.author, bytes) else m.author
        except Exception:  # noqa: BLE001
            pass
        return out


def read(path):
    r = Hwp5Reader(path)
    blocks, ctx = r.read()
    if r.distribution:
        r.warnings.append("distribution document (ViewText decrypted)")
    return {"blocks": blocks, "meta": r.meta(), "n_pages": ctx.page, "page_wh": r.page_wh,
            "comments": r.comments, "warnings": r.warnings}
