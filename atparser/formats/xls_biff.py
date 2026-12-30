"""Parser for binary Excel workbooks."""
import struct

_U16 = struct.Struct("<H").unpack_from
_U32 = struct.Struct("<I").unpack_from
_F64 = struct.Struct("<d").unpack_from
_HDR = struct.Struct("<HH").unpack_from


class Unsupported(Exception):
    pass


def _cfb_stream(buf, want=("Workbook", "Book")):
    if buf[:8] != b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1":
        raise Unsupported("not an OLE2 file")
    ssh = _U16(buf, 0x1E)[0]
    if ssh not in (9, 12):
        raise Unsupported("sector shift")
    ss = 1 << ssh
    mss = 1 << _U16(buf, 0x20)[0]
    nfat, dir0, cutoff, mfat0, nmfat, dif0, ndif = struct.unpack_from("<II4xIIIII", buf, 0x2C)
    n_sec = (len(buf) - 512 + ss - 1) // ss if ss == 512 else (len(buf) - ss + ss - 1) // ss
    base = ss if ss > 512 else 512

    def sec(i):
        o = base + i * ss
        if o + ss > len(buf):
            raise Unsupported("truncated container")
        return buf[o:o + ss]
    difat = list(struct.unpack_from("<109I", buf, 0x4C))
    d = dif0
    for _ in range(ndif):
        if d >= 0xFFFFFFFA:
            break
        s = sec(d)
        difat.extend(struct.unpack_from("<%dI" % (ss // 4 - 1), s, 0))
        d = _U32(s, ss - 4)[0]
    fat = []
    for f in difat[:nfat] if nfat <= len(difat) else difat:
        if f >= 0xFFFFFFFA:
            continue
        fat.extend(struct.unpack_from("<%dI" % (ss // 4), sec(f), 0))

    def chain(start, n_max=10 ** 7):
        out, i = [], start
        while i < 0xFFFFFFFA and len(out) < n_max:
            out.append(i)
            if i >= len(fat):
                raise Unsupported("bad fat chain")
            i = fat[i]
        return out
    dirdata = b"".join(sec(i) for i in chain(dir0))
    ent = None
    root = None
    for k in range(0, len(dirdata) - 127, 128):
        e = dirdata[k:k + 128]
        nl = _U16(e, 0x40)[0]
        name = e[:max(0, nl - 2)].decode("utf-16-le", "replace")
        typ = e[0x42]
        start = _U32(e, 0x74)[0]
        size = _U32(e, 0x78)[0]
        if typ == 5:
            root = (start, size)
        elif typ == 2 and name in want and ent is None:
            ent = (start, size)
    if ent is None:
        raise Unsupported("no Workbook stream")
    start, size = ent
    if size >= cutoff:
        data = b"".join(sec(i) for i in chain(start))
        if len(data) < size:
            raise Unsupported("short stream")
        return data[:size]
    if root is None:
        raise Unsupported("no root")
    mini = b"".join(sec(i) for i in chain(root[0]))
    mfat = []
    for i in chain(mfat0):
        mfat.extend(struct.unpack_from("<%dI" % (ss // 4), sec(i), 0))
    out, i = [], start
    while i < 0xFFFFFFFA and len(out) * mss < size + mss:
        out.append(mini[i * mss:(i + 1) * mss])
        if i >= len(mfat):
            raise Unsupported("bad mini chain")
        i = mfat[i]
    data = b"".join(out)
    if len(data) < size:
        raise Unsupported("short mini stream")
    return data[:size]


class _Chunks:
    def __init__(self, parts):
        self.p = parts
        self.i = 0
        self.o = 0

    def eof(self):
        while self.i < len(self.p) and self.o >= len(self.p[self.i]):
            self.i += 1
            self.o = 0
        return self.i >= len(self.p)

    def left(self):
        return len(self.p[self.i]) - self.o

    def take(self, n):
        out = []
        while n > 0:
            if self.eof():
                raise Unsupported("string runs past record")
            seg = self.p[self.i]
            k = min(n, len(seg) - self.o)
            out.append(seg[self.o:self.o + k])
            self.o += k
            n -= k
        return b"".join(out)

    def u8(self):
        return self.take(1)[0]

    def u16(self):
        return _U16(self.take(2))[0]

    def u32(self):
        return _U32(self.take(4))[0]

    def ustr(self, cch=None, flags=None):
        if cch is None:
            cch = self.u16()
        if flags is None:
            flags = self.u8()
        wide = flags & 1
        nruns = self.u16() if flags & 8 else 0
        ext = self.u32() if flags & 4 else 0
        chars = []
        left = cch
        while left > 0:
            if self.i >= len(self.p):
                raise Unsupported("string runs past record")
            avail = (len(self.p[self.i]) - self.o) // (2 if wide else 1)
            k = min(left, avail)
            if k > 0:
                raw = self.take(k * (2 if wide else 1))
                chars.append(raw.decode("utf-16-le", "replace") if wide else raw.decode("latin-1"))
                left -= k
            if left > 0:
                self.i += 1
                self.o = 0
                if self.i >= len(self.p):
                    raise Unsupported("string runs past record")
                wide = self.p[self.i][0] & 1
                self.o = 1
        self.runs = None
        if nruns:
            rb = self.take(4 * nruns)
            self.runs = struct.unpack("<" + "HH" * nruns, rb)
        if ext:
            self.skip(ext)
        return "".join(chars)

    def skip(self, n):
        while n > 0:
            if self.eof():
                return
            k = min(n, len(self.p[self.i]) - self.o)
            self.o += k
            n -= k


def _ustr_simple(d, o, len_bytes=2):
    cch = d[o] if len_bytes == 1 else _U16(d, o)[0]
    o += len_bytes
    fl = d[o]
    o += 1
    rich = 0
    if fl & 8:
        rich = _U16(d, o)[0]
        o += 2
    ext = 0
    if fl & 4:
        ext = _U32(d, o)[0]
        o += 4
    if fl & 1:
        s = d[o:o + 2 * cch].decode("utf-16-le", "replace")
        o += 2 * cch
    else:
        s = d[o:o + cch].decode("latin-1")
        o += cch
    return s, o + 4 * rich + ext


class Book:
    __slots__ = ("date1904", "codepage", "fonts", "xfs", "formats", "sheets", "sst", "biff", "sst_runs", "xti", "supbooks", "names", "dgg", "raised", "charset")

    def __init__(self):
        self.date1904 = False
        self.codepage = 1252
        self.fonts = []
        self.raised = set()
        self.charset = None
        self.xfs = []
        self.formats = {}
        self.sheets = []
        self.sst = []
        self.sst_runs = {}
        self.xti = []
        self.supbooks = []
        self.names = []
        self.biff = 8
        self.dgg = b""


class Sheet:
    __slots__ = ("name", "visible", "stype", "cells", "rows", "cols", "merges", "links", "notes", "default_row_h",
                 "has_drawing", "n_obj", "offset", "autofilter", "fcells", "txo", "defcolw", "stdcolw", "shr", "arr", "dr", "dr_other")

    def __init__(self, name, visible, stype, offset):
        self.name, self.visible, self.stype, self.offset = name, visible, stype, offset
        self.cells = {}
        self.rows = {}
        self.cols = []
        self.merges = []
        self.links = {}
        self.notes = []
        self.default_row_h = None
        self.has_drawing = False
        self.n_obj = 0
        self.dr = []
        self.dr_other = set()
        self.autofilter = False
        self.fcells = {}
        self.shr = {}
        self.arr = {}
        self.txo = {}
        self.defcolw = 8
        self.stdcolw = None


def _rk(v):
    if v & 2:
        x = float(struct.unpack("<i", struct.pack("<I", v))[0] >> 2)
    else:
        x = struct.unpack("<d", struct.pack("<Q", (v & 0xFFFFFFFC) << 32))[0]
    return x / 100.0 if v & 1 else x


def _records(buf, pos=0, end=None):
    n = len(buf) if end is None else end
    while pos + 4 <= n:
        t, ln = _HDR(buf, pos)
        yield t, pos + 4, ln
        pos += 4 + ln


def parse(path):
    with open(path, "rb") as fh:
        raw = fh.read()
    buf = _cfb_stream(raw)
    bk = Book()
    n = len(buf)
    pos = 0
    t, ln = _HDR(buf, 0)
    if t != 0x0809:
        raise Unsupported("no BOF")
    ver = _U16(buf, 4)[0]
    if ver != 0x0600:
        raise Unsupported("BIFF version %04x" % ver)
    sst_parts = None
    bsheets = []
    pos = 4 + ln
    depth = 1
    while pos + 4 <= n:
        t, ln = _HDR(buf, pos)
        o = pos + 4
        d = buf[o:o + ln]
        if t == 0 or o + ln > n:
            raise Unsupported("zero / truncated record")
        if t == 0x0809:
            depth += 1
        elif t == 0x000A:
            depth -= 1
            if depth == 0:
                break
        elif t == 0x002F:
            raise Unsupported("encrypted")
        elif t == 0x0042:
            bk.codepage = _U16(d, 0)[0]
        elif t == 0x0022:
            bk.date1904 = bool(_U16(d, 0)[0])
        elif t == 0x0031:
            h, fl, col, wt = struct.unpack_from("<HHHH", d, 0)
            if bk.charset is None:
                bk.charset = d[12] if len(d) > 12 else 0
            if len(d) >= 10 and _U16(d, 8)[0] == 1:
                bk.raised.add(len(bk.fonts))
            bk.fonts.append((h, wt))
            if len(bk.fonts) == 4:
                bk.fonts.append((h, wt))
        elif t == 0x041E:
            idx = _U16(d, 0)[0]
            bk.formats[idx] = _ustr_simple(d, 2)[0]
        elif t == 0x00E0:
            font, fmt, flags = struct.unpack_from("<HHH", d, 0)
            wrap = (d[6] >> 3) & 1
            used = d[9]
            bd = _U16(d, 10)[0]
            bk.xfs.append((font, fmt, bd, wrap, used, bool(flags & 4), d[6] & 7, flags >> 4))
        elif t == 0x0017:
            k = _U16(d, 0)[0]
            bk.xti = [struct.unpack_from("<Hhh", d, 2 + 6 * i) for i in range(k)]
        elif t == 0x01AE:
            bk.supbooks.append(_U16(d, 2)[0] if len(d) >= 4 else 0)
        elif t == 0x0018:
            grbit, chkey, cch, cce, ixals, itab = struct.unpack_from("<HBBHHH", d, 0)
            o2 = 14
            wd = 2 if d[o2] & 1 else 1
            if grbit & 0x20:
                nm = "\x00builtin%d" % d[o2 + 1]
            else:
                nm = d[o2 + 1:o2 + 1 + cch * wd].decode("utf-16-le" if wd == 2 else "latin-1", "replace")
            o3 = o2 + 1 + cch * wd
            bk.names.append((nm, grbit, itab, bytes(d[o3:o3 + cce])))
        elif t == 0x0085:
            off, vis, typ = struct.unpack_from("<IBB", d, 0)
            nm = _ustr_simple(d, 6, 1)[0]
            bsheets.append((nm, vis & 3, typ, off))
        elif t == 0x00EB:
            p2 = pos + 4 + ln
            parts = [bytes(d)]
            while p2 + 4 <= n and _U16(buf, p2)[0] == 0x003C:
                l2 = _U16(buf, p2 + 2)[0]
                parts.append(bytes(buf[p2 + 4:p2 + 4 + l2]))
                p2 += 4 + l2
            bk.dgg += b"".join(parts)
        elif t == 0x00FC:
            sst_parts = [d]
            p2 = pos + 4 + ln
            while p2 + 4 <= n and _U16(buf, p2)[0] == 0x003C:
                l2 = _U16(buf, p2 + 2)[0]
                sst_parts.append(buf[p2 + 4:p2 + 4 + l2])
                p2 += 4 + l2
        pos += 4 + ln
    else:
        raise Unsupported("workbook globals without EOF")
    if sst_parts:
        ch = _Chunks(sst_parts)
        cnt = _U32(sst_parts[0], 4)[0]
        ch.o = 8
        out = []
        try:
            for _ in range(cnt):
                if ch.eof():
                    break
                out.append(ch.ustr())
                if ch.runs:
                    bk.sst_runs[len(out) - 1] = ch.runs
        except Unsupported:
            raise
        bk.sst = out
    for nm, vis, typ, off in bsheets:
        sh = Sheet(nm, vis, typ, off)
        bk.sheets.append(sh)
        if typ == 0:
            _scan_sheet(buf, bk, sh)
        else:
            sh.has_drawing = True
    return bk


def _scan_sheet(buf, bk, sh):
    n = len(buf)
    pos = sh.offset
    t, ln = _HDR(buf, pos)
    if t != 0x0809:
        raise Unsupported("bad sheet offset")
    pos += 4 + ln
    depth = 1
    cells = sh.cells
    sst = bk.sst
    sst_runs = bk.sst_runs
    last_formula = None
    cur_obj = None
    while pos + 4 <= n:
        t, ln = _HDR(buf, pos)
        o = pos + 4
        nxt = o + ln
        if t == 0 or nxt > n:
            raise Unsupported("bad record")
        if t == 0x00FD:
            r, c, xf, i = struct.unpack_from("<HHHI", buf, o)
            cells[(r, c)] = ("s", sst[i] if i < len(sst) else "", xf, i) if i in sst_runs else ("s", sst[i] if i < len(sst) else "", xf)
        elif t == 0x027E:
            r, c, xf, v = struct.unpack_from("<HHHI", buf, o)
            cells[(r, c)] = ("n", _rk(v), xf)
        elif t == 0x0203:
            r, c, xf = struct.unpack_from("<HHH", buf, o)
            cells[(r, c)] = ("n", _F64(buf, o + 6)[0], xf)
        elif t == 0x00BD:
            r, c0 = struct.unpack_from("<HH", buf, o)
            c1 = _U16(buf, nxt - 2)[0]
            p2 = o + 4
            for c in range(c0, c1 + 1):
                xf, v = struct.unpack_from("<HI", buf, p2)
                cells[(r, c)] = ("n", _rk(v), xf)
                p2 += 6
        elif t == 0x0201:
            r, c, xf = struct.unpack_from("<HHH", buf, o)
            cells[(r, c)] = ("z", None, xf)
        elif t == 0x00BE:
            r, c0 = struct.unpack_from("<HH", buf, o)
            c1 = _U16(buf, nxt - 2)[0]
            p2 = o + 4
            for c in range(c0, c1 + 1):
                cells[(r, c)] = ("z", None, _U16(buf, p2)[0])
                p2 += 2
        elif t == 0x0204:
            r, c, xf = struct.unpack_from("<HHH", buf, o)
            cells[(r, c)] = ("s", _ustr_simple(buf, o + 6)[0], xf)
        elif t == 0x00D6:
            r, c, xf = struct.unpack_from("<HHH", buf, o)
            cells[(r, c)] = ("s", _ustr_simple(buf, o + 6)[0], xf)
        elif t == 0x0205:
            r, c, xf = struct.unpack_from("<HHH", buf, o)
            v, isb = buf[o + 6], buf[o + 7]
            cells[(r, c)] = ("b", bool(v), xf) if isb == 0 else ("e", v, xf)
        elif t in (0x0006, 0x0206, 0x0406):
            r, c, xf = struct.unpack_from("<HHH", buf, o)
            cce = _U16(buf, o + 20)[0]
            sh.fcells[(r, c)] = (_U16(buf, o + 14)[0], bytes(buf[o + 22:o + 22 + cce]), cce != ln - 22)
            if buf[o + 12] == 0xFF and buf[o + 13] == 0xFF:
                k = buf[o + 6]
                if k == 0:
                    last_formula = (r, c, xf)
                    cells[(r, c)] = ("s", "", xf)
                elif k == 1:
                    cells[(r, c)] = ("b", bool(buf[o + 8]), xf)
                elif k == 2:
                    cells[(r, c)] = ("e", buf[o + 8], xf)
                else:
                    cells[(r, c)] = ("s", "", xf)
            else:
                cells[(r, c)] = ("n", _F64(buf, o + 6)[0], xf)
        elif t == 0x0207:
            if last_formula is not None:
                parts = [buf[o:nxt]]
                p2 = nxt
                while p2 + 4 <= n and _U16(buf, p2)[0] == 0x003C:
                    l2 = _U16(buf, p2 + 2)[0]
                    parts.append(buf[p2 + 4:p2 + 4 + l2])
                    p2 += 4 + l2
                r, c, xf = last_formula
                cells[(r, c)] = ("s", _Chunks(parts).ustr(), xf)
                last_formula = None
        elif t == 0x0208:
            r, c0, c1, h, _, _, fl = struct.unpack_from("<HHHHHHI", buf, o)
            sh.rows[r] = (h, fl)
        elif t == 0x007D:
            c0, c1, w, xf, fl = struct.unpack_from("<HHHHH", buf, o)
            sh.cols.append((c0, c1, w, xf, fl))
        elif t == 0x00E5:
            k = _U16(buf, o)[0]
            for i in range(k):
                r0, r1, c0, c1 = struct.unpack_from("<HHHH", buf, o + 2 + 8 * i)
                sh.merges.append((r0, c0, r1, c1))
        elif t == 0x04BC:
            r0, r1, c0, c1 = struct.unpack_from("<HHBB", buf, o)
            cce = _U16(buf, o + 8)[0]
            sh.shr[(r0, c0)] = (r0, r1, c0, c1, bytes(buf[o + 10:o + 10 + cce]))
        elif t == 0x0221:
            r0, r1, c0, c1 = struct.unpack_from("<HHBB", buf, o)
            cce = _U16(buf, o + 12)[0]
            sh.arr[(r0, c0)] = (r0, r1, c0, c1, bytes(buf[o + 14:o + 14 + cce]))
        elif t == 0x0055:
            sh.defcolw = _U16(buf, o)[0]
        elif t == 0x0099:
            sh.stdcolw = _U16(buf, o)[0]
        elif t == 0x0225:
            sh.default_row_h = _U16(buf, o + 2)[0]
        elif t == 0x01B8:
            _hlink(buf, o, nxt, sh)
        elif t == 0x001C:
            r, c, fl, oid = struct.unpack_from("<HHHH", buf, o)
            sh.notes.append((r, c, oid))
        elif t == 0x01B6:
            cch = _U16(buf, o + 10)[0]
            p2, chars = nxt, []
            while cch > 0 and p2 + 4 <= n and _U16(buf, p2)[0] == 0x003C:
                l2 = _U16(buf, p2 + 2)[0]
                fl2 = buf[p2 + 4]
                seg = buf[p2 + 5:p2 + 4 + l2]
                k = min(cch, len(seg) // (2 if fl2 & 1 else 1))
                chars.append(seg[:k * 2].decode("utf-16-le", "replace") if fl2 & 1 else seg[:k].decode("latin-1"))
                cch -= k
                p2 += 4 + l2
            if cur_obj is not None:
                sh.txo[cur_obj] = "".join(chars)
            cur_obj = None
        elif t == 0x00EC:
            parts = [bytes(buf[o:nxt])]
            p2 = nxt
            while p2 + 4 <= n and _U16(buf, p2)[0] == 0x003C:
                l2 = _U16(buf, p2 + 2)[0]
                parts.append(bytes(buf[p2 + 4:p2 + 4 + l2]))
                p2 += 4 + l2
            sh.dr.append(("E", b"".join(parts)))
        elif t == 0x005D:
            if _U16(buf, o)[0] == 0x15:
                ot = _U16(buf, o + 4)[0]
                cur_obj = _U16(buf, o + 6)[0]
                sh.dr.append(("O", ot, cur_obj))
                if ot not in (0x19, 0x14):
                    sh.has_drawing = True
                    sh.dr_other.add(ot)
                sh.n_obj += 1
        elif t == 0x0809:
            sh.has_drawing = True
            depth += 1
        elif t == 0x000A:
            depth -= 1
            if depth == 0:
                break
        elif t == 0x009D or t == 0x009E:
            sh.autofilter = True
        pos = nxt
    else:
        raise Unsupported("sheet without EOF")


def _hlink(buf, o, end, sh):
    r0, r1, c0, c1 = struct.unpack_from("<HHHH", buf, o)
    p = o + 8 + 16
    if p + 8 > end:
        return
    _, flags = struct.unpack_from("<II", buf, p)
    p += 8
    try:
        if flags & 0x10:
            cch = _U32(buf, p)[0]
            p += 4 + 2 * cch
        if flags & 0x80:
            cch = _U32(buf, p)[0]
            p += 4 + 2 * cch
        url = None
        if flags & 0x01 and not flags & 0x100:
            guid = bytes(buf[p:p + 16])
            p += 16
            if guid == bytes.fromhex("e0c9ea79f9bace118c8200aa004ba90b"):
                ln = _U32(buf, p)[0]
                p += 4
                url = buf[p:p + ln].decode("utf-16-le", "replace").split("\x00")[0]
                p += ln
    except (struct.error, IndexError):
        return
    if url:
        sh.links[(r0, r1, c0, c1)] = url
