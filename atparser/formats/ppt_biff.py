"""Parser for the binary PowerPoint record stream."""
import struct

_U16 = struct.Struct("<H").unpack_from
_U32 = struct.Struct("<I").unpack_from
_HDR = struct.Struct("<HHI").unpack_from


class Unsupported(Exception):
    pass


def cfb_streams(buf, want):
    if buf[:8] != b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1":
        raise Unsupported("not an OLE2 file")
    ssh = _U16(buf, 0x1E)[0]
    if ssh not in (9, 12):
        raise Unsupported("sector shift")
    ss = 1 << ssh
    if _U16(buf, 0x20)[0] != 6:
        raise Unsupported("mini sector shift")
    mss = 64
    nfat, dir0, cutoff, mfat0, nmfat, dif0, ndif = struct.unpack_from("<II4xIIIII", buf, 0x2C)
    base = ss if ss > 512 else 512

    def sec(i):
        o = base + i * ss
        if o + ss > len(buf) or i >= 0xFFFFFFFA:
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
    if nfat > len(difat):
        raise Unsupported("difat")
    for f in difat[:nfat]:
        fat.extend(struct.unpack_from("<%dI" % (ss // 4), sec(f), 0))

    def chain(start):
        out, i = [], start
        seen = set()
        while i < 0xFFFFFFFA:
            if i in seen or i >= len(fat):
                raise Unsupported("bad fat chain")
            seen.add(i)
            out.append(i)
            i = fat[i]
        if i != 0xFFFFFFFE:
            raise Unsupported("bad chain end")
        return out
    dirdata = b"".join(sec(i) for i in chain(dir0))
    nent = len(dirdata) // 128
    if nent < 1 or dirdata[0x42] != 5:
        raise Unsupported("no root entry")

    def entry(k):
        e = dirdata[128 * k:128 * k + 128]
        nl = _U16(e, 0x40)[0]
        if nl < 2 or nl > 64 or nl % 2:
            raise Unsupported("bad directory entry name")
        return (e[:nl - 2].decode("utf-16-le", "replace"), e[0x42], _U32(e, 0x44)[0], _U32(e, 0x48)[0], _U32(e, 0x4C)[0],
                _U32(e, 0x74)[0], _U32(e, 0x78)[0])
    root = None
    ents = {}
    r_name, r_type, _l, _r, r_child, r_start, r_size = entry(0)
    root = (r_start, r_size)
    seen = {0}
    stack = [r_child] if r_child != 0xFFFFFFFF else []
    while stack:
        k = stack.pop()
        if k >= nent or k in seen:
            raise Unsupported("bad directory tree")
        seen.add(k)
        name, typ, left, right, child, start, size = entry(k)
        for x in (left, right):
            if x != 0xFFFFFFFF:
                stack.append(x)
        if typ == 2:
            if name in ents:
                ents[name] = None
            else:
                ents[name] = (start, size)
        elif typ == 1:
            pass
        else:
            raise Unsupported("directory entry type %d" % typ)
    out = {}
    mini = mfat = None
    for name in want:
        if name not in ents:
            continue
        if ents[name] is None:
            raise Unsupported("duplicate stream " + name)
        start, size = ents[name]
        if size >= cutoff:
            data = b"".join(sec(i) for i in chain(start))
            if len(data) < size:
                raise Unsupported("short stream")
            out[name] = data[:size]
        else:
            if root is None:
                raise Unsupported("no root")
            if mini is None:
                mini = b"".join(sec(i) for i in chain(root[0]))
                mfat = []
                for i in (chain(mfat0) if nmfat else []):
                    mfat.extend(struct.unpack_from("<%dI" % (ss // 4), sec(i), 0))
            parts, i, seen = [], start, set()
            while i < 0xFFFFFFFA:
                if i in seen or i >= len(mfat):
                    raise Unsupported("bad mini chain")
                seen.add(i)
                parts.append(mini[i * mss:(i + 1) * mss])
                i = mfat[i]
            data = b"".join(parts)
            if len(data) < size:
                raise Unsupported("short mini stream")
            out[name] = data[:size]
    return out


class Rec:
    __slots__ = ("ver", "inst", "type", "len", "body", "kids", "buf")

    def __init__(self, buf, ver, inst, typ, ln, body):
        self.buf, self.ver, self.inst, self.type, self.len, self.body = buf, ver, inst, typ, ln, body
        self.kids = None

    @property
    def data(self):
        return self.buf[self.body:self.body + self.len]

    def children(self):
        if self.kids is None:
            self.kids = parse_records(self.buf, self.body, self.body + self.len)
        return self.kids

    def find(self, typ):
        for k in self.children():
            if k.type == typ:
                return k
        return None

    def findall(self, typ):
        return [k for k in self.children() if k.type == typ]


def parse_records(buf, start, end):
    out = []
    i = start
    while i < end:
        if i + 8 > end:
            raise Unsupported("truncated record header")
        vi, typ, ln = _HDR(buf, i)
        body = i + 8
        if body + ln > end:
            raise Unsupported("record overruns container")
        r = Rec(buf, vi & 15, vi >> 4, typ, ln, body)
        out.append(r)
        i = body + ln
    return out


RT_USEREDIT, RT_PERSISTDIR = 0x0FF5, 0x1772


class Deck:
    def __init__(self, raw):
        st = cfb_streams(raw, ("PowerPoint Document", "Current User", "Pictures", "SummaryInformation", "\x05SummaryInformation"))
        if "PowerPoint Document" not in st or "Current User" not in st:
            raise Unsupported("no PowerPoint Document / Current User stream")
        self.streams = st
        cu = st["Current User"]
        if len(cu) < 20:
            raise Unsupported("short Current User")
        token = _U32(cu, 12)[0]
        if token != 0xE391C05F:
            raise Unsupported("encrypted / unknown Current User token %x" % token)
        off_edit = _U32(cu, 16)[0]
        d = self.d = st["PowerPoint Document"]
        starts, i = set(), 0
        while i < len(d):
            if i + 8 > len(d):
                raise Unsupported("truncated record stream")
            starts.add(i)
            i += 8 + _U32(d, i + 4)[0]
        if i != len(d):
            raise Unsupported("record stream does not end on a record boundary")
        self.starts = starts
        self.persist = {}
        seen = set()
        off = off_edit
        first = True
        while True:
            if off in seen or off + 8 > len(d) or off not in starts:
                raise Unsupported("bad edit chain")
            seen.add(off)
            vi, typ, ln = _HDR(d, off)
            if typ != RT_USEREDIT or ln < 28 or off + 8 + ln > len(d):
                raise Unsupported("bad UserEditAtom")
            b = off + 8
            last_slide_id, ver, minor, major, off_last, off_pd, doc_ref, seed = struct.unpack_from("<IHBBIIII", d, b)
            if ln >= 32 and ln != 28:
                pass
            if ln > 32:
                raise Unsupported("UserEditAtom with encryption fields")
            if first:
                self.doc_ref = doc_ref
                first = False
            if off_pd + 8 > len(d) or off_pd not in starts:
                raise Unsupported("bad persist dir offset")
            vi2, typ2, ln2 = _HDR(d, off_pd)
            if typ2 != RT_PERSISTDIR or off_pd + 8 + ln2 > len(d):
                raise Unsupported("bad PersistDirectoryAtom")
            p = off_pd + 8
            end = p + ln2
            while p < end:
                if p + 4 > end:
                    raise Unsupported("persist dir truncated")
                w = _U32(d, p)[0]
                pid, cnt = w & 0xFFFFF, w >> 20
                p += 4
                if p + 4 * cnt > end:
                    raise Unsupported("persist dir truncated")
                for k in range(cnt):
                    self.persist.setdefault(pid + k, _U32(d, p + 4 * k)[0])
                p += 4 * cnt
            if off_last == 0:
                break
            off = off_last
        self.nedits = len(seen)

    def record_at_persist(self, pid):
        off = self.persist.get(pid)
        if off is None or off + 8 > len(self.d) or off not in self.starts:
            raise Unsupported("missing persist id %s" % pid)
        vi, typ, ln = _HDR(self.d, off)
        if off + 8 + ln > len(self.d):
            raise Unsupported("persist record overruns")
        return Rec(self.d, vi & 15, vi >> 4, typ, ln, off + 8)


class Shape:
    __slots__ = ("kind", "spid", "flags", "sptype", "props", "cplx", "anchor", "child_anchor", "text", "ph", "kids",
                 "grp", "extra", "ole", "clientdata", "hasfsp", "tabflag")

    def __init__(self):
        self.kind = "sp"
        self.spid = self.flags = self.sptype = None
        self.props = {}
        self.cplx = {}
        self.anchor = self.child_anchor = None
        self.text = None
        self.ph = None
        self.kids = []
        self.grp = None
        self.extra = []
        self.ole = None
        self.clientdata = []
        self.hasfsp = False
        self.tabflag = False


def parse_fopt(r):
    props, cplx = {}, {}
    p = r.body
    n = r.inst
    end = r.body + r.len
    if p + 6 * n > end:
        raise Unsupported("Fopt overruns")
    order = []
    for i in range(n):
        pid, val = struct.unpack_from("<HI", r.buf, p)
        p += 6
        base = pid & 0x3FFF
        if pid & 0x8000:
            order.append((base, val))
            props[base] = ("c", val)
        else:
            props[base] = val
            if pid & 0x4000:
                props[base] = ("b", val)
    for base, ln in order:
        if p + ln > end:
            raise Unsupported("Fopt complex overruns")
        cplx[base] = r.buf[p:p + ln]
        p += ln
    return props, cplx


def parse_drawing(rec):
    dg = rec.find(0xF002)
    if dg is None:
        raise Unsupported("PPDrawing without Dg")
    grp = dg.find(0xF003)
    if grp is None:
        raise Unsupported("PPDrawing without Spgr")
    root = _parse_spgr(grp)
    return root, [k for k in dg.children() if k.type not in (0xF008, 0xF003)]


def _parse_spgr(rec):
    g = Shape()
    g.kind = "grp"
    for k in rec.children():
        if k.type == 0xF003:
            g.kids.append(_parse_spgr(k))
        elif k.type == 0xF004:
            g.kids.append(_parse_spcont(k))
        else:
            g.extra.append(k.type)
    return g


def _parse_spcont(rec):
    s = Shape()
    for k in rec.children():
        t = k.type
        if t == 0xF00A:
            s.spid, s.flags = struct.unpack_from("<II", k.buf, k.body)
            s.sptype = k.inst
            s.hasfsp = True
        elif t == 0xF00B:
            p, c = parse_fopt(k)
            s.props.update(p)
            s.cplx.update(c)
        elif t == 0xF121 or t == 0xF122:
            s.extra.append(t)
            try:
                v = parse_fopt(k)[0].get(0x39F)
                if v is not None:
                    s.tabflag = bool((v[1] if isinstance(v, tuple) else v) & 1)
            except (Unsupported, struct.error):
                pass
        elif t == 0xF010:
            d = k.data
            if len(d) == 8:
                top, left, right, bottom = struct.unpack("<hhhh", d)
            elif len(d) == 16:
                top, left, right, bottom = struct.unpack("<iiii", d)
            else:
                raise Unsupported("ClientAnchor size %d" % len(d))
            s.anchor = (left, top, right, bottom)
        elif t == 0xF00F:
            d = k.data
            if len(d) != 16:
                raise Unsupported("ChildAnchor size")
            l, t_, r, b = struct.unpack("<iiii", d)
            s.child_anchor = (l, t_, r, b)
        elif t == 0xF00D:
            s.text = k
        elif t == 0xF011:
            s.clientdata = k.children() if k.ver == 15 else []
        elif t == 0xF009:
            s.grp = k.data
        elif t == 0xF00C or t == 0xF00E:
            s.extra.append(t)
        else:
            s.extra.append(t)
    return s


def _rs_install():
    global cfb_streams
    from .. import _nat
    rs = _nat.rs
    if rs is None or "ppt" in _nat.RS_OFF or not hasattr(rs, "ppt_cfb_install"):
        return
    try:
        cfb_streams = rs.ppt_cfb_install(cfb_streams)
    except Exception:  # noqa: BLE001
        pass


_rs_install()
