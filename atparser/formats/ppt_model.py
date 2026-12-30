"""Builds a slide model from a binary PowerPoint deck."""
import struct

from .ppt_biff import Deck, Rec, Unsupported, parse_drawing, parse_records

U16 = struct.Struct("<H").unpack_from
I16 = struct.Struct("<h").unpack_from
U32 = struct.Struct("<I").unpack_from
I32 = struct.Struct("<i").unpack_from

RT = dict(Document=1000, DocumentAtom=1001, Slide=1006, SlideAtom=1007, Notes=1008, NotesAtom=1009, Environment=1010,
          SlidePersist=1011, MainMaster=1016, SSSlideInfo=1017, PPDrawing=1036, TextHeader=3999, TextChars=4000,
          StyleTextProp=4001, MasterTextProp=4002, TextMasterStyle=4003, TextRuler=4006, TextBytes=4008, TextSpecInfo=4010,
          OutlineTextRef=3998, SLWT=4080, FontCollection=2005, FontEntity=4023)


def parse_pf(d, pos, end):
    if pos + 4 > end:
        raise Unsupported("PF truncated")
    m = U32(d, pos)[0]
    pos += 4
    if m & ((1 << 9) | (1 << 22) | (1 << 23) | (1 << 24) | (1 << 25) | (0xFC000000)):
        raise Unsupported("PF mask %x" % m)
    o = {"m": m}

    def u16(signed=False):
        nonlocal pos
        if pos + 2 > end:
            raise Unsupported("PF truncated")
        v = (I16 if signed else U16)(d, pos)[0]
        pos += 2
        return v
    if m & 0xF:
        o["bflags"] = u16()
    if m & (1 << 7):
        o["bchar"] = u16()
    if m & (1 << 4):
        o["bfont"] = u16()
    if m & (1 << 6):
        o["bsize"] = u16(True)
    if m & (1 << 5):
        if pos + 4 > end:
            raise Unsupported("PF truncated")
        o["bcolor"] = d[pos:pos + 4]
        pos += 4
    if m & (1 << 11):
        o["align"] = u16()
    if m & (1 << 12):
        o["lsp"] = u16(True)
    if m & (1 << 13):
        o["spb"] = u16(True)
    if m & (1 << 14):
        o["spa"] = u16(True)
    if m & (1 << 8):
        o["left"] = u16()
    if m & (1 << 10):
        o["indent"] = u16()
    if m & (1 << 15):
        o["deftab"] = u16()
    if m & (1 << 20):
        n = u16()
        if pos + 4 * n > end:
            raise Unsupported("tabs truncated")
        o["tabs"] = [U32(d, pos + 4 * i)[0] for i in range(n)]
        pos += 4 * n
    if m & (1 << 16):
        o["fontalign"] = u16()
    if m & ((1 << 17) | (1 << 18) | (1 << 19)):
        o["wrap"] = u16()
    if m & (1 << 21):
        o["dir"] = u16()
    return o, pos


def parse_cf(d, pos, end):
    if pos + 4 > end:
        raise Unsupported("CF truncated")
    m = U32(d, pos)[0]
    pos += 4
    if m & ((1 << 20) | (1 << 24) | (1 << 25) | (1 << 26) | 0xF8000000):
        raise Unsupported("CF mask %x" % m)
    o = {"m": m}

    def u16(signed=False):
        nonlocal pos
        if pos + 2 > end:
            raise Unsupported("CF truncated")
        v = (I16 if signed else U16)(d, pos)[0]
        pos += 2
        return v
    if m & 0xFFFF:
        o["style"] = u16()
    if m & (1 << 16):
        o["font"] = u16()
    if m & (1 << 21):
        o["eafont"] = u16()
    if m & (1 << 22):
        o["ansifont"] = u16()
    if m & (1 << 23):
        o["symfont"] = u16()
    if m & (1 << 17):
        o["size"] = u16()
    if m & (1 << 18):
        if pos + 4 > end:
            raise Unsupported("CF truncated")
        o["color"] = d[pos:pos + 4]
        pos += 4
    if m & (1 << 19):
        o["pos"] = u16(True)
    return o, pos


def parse_master_style(rec):
    d, end = rec.buf, rec.body + rec.len
    pos = rec.body
    if rec.len < 2:
        raise Unsupported("short master style")
    n = U16(d, pos)[0]
    pos += 2
    if n > 5:
        raise Unsupported("master style levels")
    out = []
    for i in range(n):
        if rec.inst >= 5:
            pos += 2
        pf, pos = parse_pf(d, pos, end)
        cf, pos = parse_cf(d, pos, end)
        out.append((pf, cf))
    if pos != end:
        raise Unsupported("master style trailing bytes")
    return out


class TextObj:
    __slots__ = ("ttype", "text", "pf", "cf", "ruler", "bytes_", "fields", "interactive", "extra", "has_style", "specinfo",
                 "ilinks", "ilink_info", "iranges")

    def __init__(self):
        self.ttype = None
        self.text = ""
        self.pf = None
        self.cf = None
        self.ruler = None
        self.bytes_ = False
        self.fields = []
        self.interactive = False
        self.extra = []
        self.has_style = False
        self.specinfo = None
        self.ilinks = []
        self.ilink_info = []
        self.iranges = []


def parse_text(recs, textobj=None):
    t = TextObj()
    for k in recs:
        ty = k.type
        if ty == 3999:
            if k.len != 4:
                raise Unsupported("TextHeader size")
            t.ttype = U32(k.buf, k.body)[0]
        elif ty == 4000:
            if k.len % 2:
                raise Unsupported("odd TextChars")
            t.text = k.data.decode("utf-16-le")
        elif ty == 4008:
            try:
                t.text = k.data.decode("cp1252")
            except UnicodeDecodeError:
                t.text = k.data.decode("latin-1")
            t.bytes_ = True
        elif ty == 4001:
            t.has_style = True
            t.extra.append(("style", k))
        elif ty == 4006:
            t.ruler = k
        elif ty == 4010:
            t.specinfo = k
        elif ty in (4056, 4087, 4088, 4089, 4090):
            t.fields.append((ty, U32(k.buf, k.body)[0] if k.len >= 4 else -1))
        elif ty == 4082:
            ia = next((x for x in k.children() if x.type == 4083), None) if k.ver == 15 else None
            t.ilinks.append(U32(ia.buf, ia.body + 4)[0] if ia is not None and ia.len >= 12 else None)
            t.ilink_info.append(ia.data if ia is not None else b"")
        elif ty == 4063:
            t.iranges.append((U32(k.buf, k.body)[0], U32(k.buf, k.body + 4)[0]) if k.len >= 8 else None)
        elif ty == 4083:
            t.interactive = True
        elif ty in (3998, 4002):
            t.extra.append((ty, k))
        else:
            t.extra.append((ty, k))
    return t


def parse_styletext(t):
    if not t.has_style:
        return
    k = next(x for ty, x in t.extra if ty == "style")
    d, pos, end = k.buf, k.body, k.body + k.len
    total = len(t.text) + 1
    pf, acc = [], 0
    while acc < total:
        if pos + 6 > end:
            raise Unsupported("style PF truncated")
        cnt = U32(d, pos)[0]
        lvl = U16(d, pos + 4)[0]
        pos += 6
        o, pos = parse_pf(d, pos, end)
        if cnt == 0:
            raise Unsupported("zero PF run")
        pf.append((cnt, lvl, o))
        acc += cnt
    if acc != total:
        raise Unsupported("PF run total %d != %d" % (acc, total))
    cf, acc = [], 0
    while acc < total:
        if pos + 4 > end:
            raise Unsupported("style CF truncated")
        cnt = U32(d, pos)[0]
        pos += 4
        o, pos = parse_cf(d, pos, end)
        if cnt == 0:
            raise Unsupported("zero CF run")
        cf.append((cnt, o))
        acc += cnt
    if acc != total or pos != end:
        raise Unsupported("CF run total / trailing")
    t.pf, t.cf = pf, cf


class Slide:
    def __init__(self):
        self.persist = self.slide_id = self.master_ref = self.notes_ref = None
        self.hidden = False
        self.rec = None
        self.drawing = None
        self.texts = []
        self.flags = 0
        self.geom = 0
        self.ph_types = ()


class Model:
    pass


def _slwt_groups(rec):
    out = []
    cur = None
    buf = []
    for k in rec.children():
        if k.type == 1011:
            if cur is not None:
                out.append((cur, buf))
            if k.len != 20:
                raise Unsupported("SlidePersistAtom size")
            pid, flags, ctexts, sid = struct.unpack_from("<IIII", k.buf, k.body)
            cur, buf = (pid, flags, ctexts, sid), []
        else:
            if cur is None:
                raise Unsupported("SLWT atom before persist atom")
            buf.append(k)
    if cur is not None:
        out.append((cur, buf))
    return out


def _split_texts(atoms):
    groups, cur = [], None
    for k in atoms:
        if k.type == 3999:
            cur = [k]
            groups.append(cur)
        elif cur is not None:
            cur.append(k)
        else:
            raise Unsupported("SLWT text atom before TextHeader")
    out = []
    for g in groups:
        t = parse_text(g)
        parse_styletext(t)
        out.append(t)
    return out


def build_model(raw):
    dk = Deck(raw)
    doc = dk.record_at_persist(dk.doc_ref)
    if doc.type != 1000:
        raise Unsupported("document container")
    m = Model()
    m.deck = dk
    kids = doc.children()
    da = next((k for k in kids if k.type == 1001), None)
    if da is None or da.len != 40:
        raise Unsupported("DocumentAtom")
    sx, sy = struct.unpack_from("<ii", da.buf, da.body)
    m.slide_size = (sx, sy)
    m.docflags = struct.unpack_from("<H", da.buf, da.body + 38)[0] if False else None
    env = next((k for k in kids if k.type == 1010), None)
    m.fonts = []
    m.env_styles = {}
    if env is not None:
        for k in env.children():
            if k.type == 2005:
                m.fonts = [x for x in k.children() if x.type == 4023]
            elif k.type == 4003:
                m.env_styles[k.inst] = parse_master_style(k)
    lists = {}
    for k in kids:
        if k.type == 4080:
            lists[k.inst] = _slwt_groups(k)
    m.slides = []
    m.masters = {}
    for (pid, flags, ctexts, sid), atoms in lists.get(0, []):
        s = Slide()
        s.persist, s.slide_id, s.flags = pid, sid, flags
        s.texts = _split_texts(atoms)
        rec = dk.record_at_persist(pid)
        if rec.type != 1006:
            raise Unsupported("slide persist is not a Slide")
        s.rec = rec
        m.slides.append(s)
    for (pid, flags, ctexts, sid), atoms in lists.get(1, []):
        rec = dk.record_at_persist(pid)
        if rec.type not in (1016, 1006):
            raise Unsupported("master persist is not a MainMaster")
        m.masters[sid] = (rec, _split_texts(atoms))
    m.pf9 = {}
    for k in kids:
        if k.type == 2000:
            for q in k.children():
                if q.type == 5000:
                    for blob in tagged_records(q, 5003) if False else []:
                        pass
                    hdrs, sps = tagged_records(q, 4015), tagged_records(q, 4012)
                    if len(hdrs) != len(sps):
                        continue
                    for h, sp in zip(hdrs, sps):
                        if h.len != 8:
                            continue
                        key = struct.unpack_from("<II", h.buf, h.body)
                        if key in m.pf9:
                            continue
                        try:
                            m.pf9[key] = parse_sp9(sp)
                        except Unsupported:
                            pass
    m.exobjs = {}
    for k in kids:
        if k.type == 1033:
            try:
                for e in k.children():
                    if e.type in (4044, 4046, 4078):
                        a = e.find(4035)
                        if a is not None and a.len >= 24:
                            da, ty, eid, sub, pid, _u = struct.unpack_from("<IIIIII", a.buf, a.body)
                            m.exobjs[eid] = {"kind": e.type, "sub": sub, "persist": pid}
            except Unsupported:
                pass
    m.hlinks = {}
    for k in kids:
        if k.type == 1033:
            try:
                for e in k.children():
                    if e.type == 4055:
                        hid = e.find(4051)
                        if hid is None or hid.len < 4:
                            continue
                        strs = {}
                        for c in e.children():
                            if c.type == 4026 and c.len % 2 == 0:
                                strs[c.inst] = c.data.decode("utf-16-le", "replace").split("\x00")[0]
                        m.hlinks[U32(hid.buf, hid.body)[0]] = strs
            except Unsupported:
                pass
    m.blips = parse_bstore(dk, doc)
    m.notes = {}
    for (pid, flags, ctexts, sid), atoms in lists.get(2, []):
        rec = dk.record_at_persist(pid)
        if rec.type != 1008:
            raise Unsupported("notes persist is not Notes")
        m.notes[sid] = (rec, _split_texts(atoms))
    for s in m.slides:
        for k in s.rec.children():
            if k.type == 1007:
                if k.len != 24:
                    raise Unsupported("SlideAtom size")
                s.geom, = U32(k.buf, k.body)
                s.ph_types = tuple(k.buf[k.body + 4:k.body + 12])
                s.master_ref, s.notes_ref = struct.unpack_from("<II", k.buf, k.body + 12)
                s.satflags = U16(k.buf, k.body + 20)[0]
            elif k.type == 1017:
                if k.len != 16:
                    raise Unsupported("SSSlideInfoAtom size")
                fl = U16(k.buf, k.body + 10)[0] if False else k.buf[k.body + 10]
                s.hidden = bool(struct.unpack_from("<H", k.buf, k.body + 10)[0] & 0x4)
            elif k.type == 1036:
                s.drawing = k
    return m


BLIP_EXT = {0xF01A: "emf", 0xF01B: "wmf", 0xF01C: "pict", 0xF01D: "jpeg", 0xF01E: "png", 0xF01F: "bmp", 0xF029: "tiff", 0xF02A: "jpeg"}


def parse_bstore(dk, doc):
    out = []
    pics = dk.streams.get("Pictures")
    for kk in doc.children():
        if kk.type != 1035:
            continue
        try:
            dgg = kk.find(0xF000)
            bs = dgg.find(0xF001) if dgg is not None else None
            if bs is None:
                return out
            for b in bs.children():
                if b.type != 0xF007 or b.len < 36:
                    out.append(None)
                    continue
                d = b.data
                uid = d[2:18]
                fo = struct.unpack_from("<I", d, 28)[0]
                typ = None
                if len(d) >= 44:
                    typ = U16(d, 38)[0]
                elif pics is not None and fo + 8 <= len(pics):
                    typ = U16(pics, fo + 2)[0]
                ext = BLIP_EXT.get(typ)
                if ext is None:
                    ext = {2: "emf", 3: "wmf", 4: "pict", 5: "jpeg", 6: "png", 7: "bmp", 17: "tiff", 18: "jpeg"}.get(d[0])
                out.append((ext, bytes(uid)) if ext else None)
        except Unsupported:
            return out
    return out


def parse_ruler(rec):
    d, pos, end = rec.buf, rec.body, rec.body + rec.len
    if rec.len < 4:
        raise Unsupported("short ruler")
    m = U32(d, pos)[0]
    pos += 4
    if m & ~0x1FFF:
        raise Unsupported("ruler mask %x" % m)
    out = {"left": {}, "indent": {}}

    def u16():
        nonlocal pos
        if pos + 2 > end:
            raise Unsupported("ruler truncated")
        v = U16(d, pos)[0]
        pos += 2
        return v
    if m & 2:
        out["levels"] = u16()
    if m & 1:
        out["deftab"] = u16()
    if m & 4:
        n = u16()
        if pos + 4 * n > end:
            raise Unsupported("ruler tabs truncated")
        pos += 4 * n
        out["tabs"] = n
    for i in range(5):
        if m & (1 << (3 + i)):
            out["left"][i] = u16()
        if m & (1 << (8 + i)):
            out["indent"][i] = u16()
    if pos != end:
        raise Unsupported("ruler trailing bytes")
    return out


def parse_sp9(rec):
    d, pos, end = rec.buf, rec.body, rec.body + rec.len
    out = []
    while pos < end:
        if pos + 4 > end:
            raise Unsupported("SP9 truncated")
        m = U32(d, pos)[0]
        pos += 4
        if m & ~((1 << 23) | (1 << 24) | (1 << 25)):
            raise Unsupported("PF9 mask %x" % m)
        e = {"auto": None, "start": 1}
        if m & (1 << 23):
            if pos + 2 > end:
                raise Unsupported("SP9 truncated")
            pos += 2
        has_auto = 0
        if m & (1 << 25):
            if pos + 2 > end:
                raise Unsupported("SP9 truncated")
            has_auto = U16(d, pos)[0]
            pos += 2
        if m & (1 << 24):
            if pos + 4 > end:
                raise Unsupported("SP9 truncated")
            scheme, start = U16(d, pos)[0], U16(d, pos + 2)[0]
            pos += 4
            if has_auto:
                e["auto"], e["start"] = scheme, start
        elif has_auto:
            e["noscheme"] = True
        if pos + 8 > end:
            raise Unsupported("SP9 truncated")
        cm = U32(d, pos)[0]
        pos += 4
        if cm & ~0x100000:
            return out
        if cm & 0x100000:
            pos += 4
        if pos + 4 > end:
            raise Unsupported("SP9 truncated")
        sm = U32(d, pos)[0]
        pos += 4
        if sm:
            return out
        out.append(e)
    return out


def tagged_records(prog_tags, want):
    out = []

    def walk(r):
        for k in parse_records(r.buf, r.body, r.body + r.len):
            if k.type == want:
                out.append(k)
            if k.ver == 15 or k.type == 5003:
                walk(k)
    walk(prog_tags)
    return out
