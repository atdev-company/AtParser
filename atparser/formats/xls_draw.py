"""Model of the drawing layer of a binary Excel sheet."""
import struct

from .xls_biff import Unsupported

_H = struct.Struct("<HHI").unpack_from


def _atoms(b):
    pos, n = 0, len(b)
    while pos + 8 <= n:
        vi, typ, ln = _H(b, pos)
        if typ < 0xF000:
            raise Unsupported("bad Escher record")
        if vi & 15 == 15:
            yield 1, typ, vi >> 4, pos + 8, ln
            pos += 8
        else:
            yield 0, typ, vi >> 4, pos + 8, ln
            pos += 8 + ln


def blips(bk):
    out = []
    b = bk.dgg
    for cont, typ, inst, o, ln in _atoms(b):
        if not cont and typ == 0xF007:
            bt = b[o]
            sz = struct.unpack_from("<I", b, o + 20)[0] if ln >= 36 else 0
            btyp = 0
            cb = b[o + 33] if ln >= 36 else 0
            q = o + 36 + cb
            if sz and ln > 36 + cb and q + 8 <= o + ln:
                btyp = _H(b, q)[1]
            out.append((bt, btyp, sz))
    return out


def shapes(bk, sh):
    shp = []
    cur = None
    objs = []
    objq = []
    allb = b"".join(ev[1] for ev in sh.dr if ev[0] == "E")
    for ev in (("E", allb),) + tuple(e for e in sh.dr if e[0] == "O"):
        if ev[0] == "E":
            b = ev[1]
            for cont, typ, inst, o, ln in _atoms(b):
                if cont:
                    if typ == 0xF004:
                        cur = {"pib": None, "anchor": None, "sp": 0, "flags": 0, "alt": None, "name": None, "txbx": False}
                        shp.append(cur)
                    elif typ == 0xF003 or typ == 0xF002:
                        if typ == 0xF003 and cur is not None:
                            pass
                    continue
                if cur is None:
                    continue
                if typ == 0xF00A and ln >= 8:
                    cur["sp"], cur["flags"] = struct.unpack_from("<II", b, o)
                    cur["type"] = inst
                elif typ == 0xF00B:
                    n = inst
                    props = {}
                    q = o
                    cplx = []
                    for _ in range(n):
                        if q + 6 > o + ln:
                            break
                        pid, val = struct.unpack_from("<HI", b, q)
                        q += 6
                        props[pid & 0x3FFF] = val
                        if pid & 0x8000:
                            cplx.append((pid & 0x3FFF, val))
                    for pid, val in cplx:
                        props[("c", pid)] = bytes(b[q:q + val])
                        q += val
                    cur["props"] = props
                    if 0x104 in props:
                        cur["pib"] = props[0x104]
                    a = props.get(("c", 0x381))
                    if a:
                        cur["alt"] = a.decode("utf-16-le", "replace").rstrip("\x00")
                elif typ == 0xF010 and ln >= 18:
                    fl, c1, dx1, r1, dy1, c2, dx2, r2, dy2 = struct.unpack_from("<9H", b, o)
                    cur["anchor"] = (c1, dx1, r1, dy1, c2, dx2, r2, dy2)
                elif typ == 0xF00D:
                    cur["txbx"] = True
        else:
            objq.append(ev)
    rest = [s for s in shp if not (s["flags"] & 4)]
    objs = [e for e in objq if e[0] == "O"]
    out = []
    if len(rest) != len(objs):
        if objs or rest:
            raise Unsupported("shape / object count mismatch")
    for s, e in zip(rest, objs):
        s = dict(s)
        s["ot"], s["oid"] = e[1], e[2]
        out.append(s)
    return out


_MAGIC = ((b"\x89PNG\r\n\x1a\n", "png"), (b"\xff\xd8\xff", "jpeg"))


def blip_data(bk, idx):
    import zlib
    b = bk.dgg
    k = 0
    for cont, typ, inst, o, ln in _atoms(b):
        if cont or typ != 0xF007:
            continue
        k += 1
        if k != idx:
            continue
        cb = b[o + 33] if ln >= 36 else 0
        q = o + 36 + cb
        if ln <= 36 + cb or q + 8 > o + ln:
            raise Unsupported("picture data not embedded")
        vi, bt, bl = _H(b, q)
        inst = vi >> 4
        q += 8
        end = min(q + bl, o + ln)
        q += 16
        if bt in (0xF01D, 0xF01E):
            if inst in (0x46B, 0x6E1):
                q += 16
            q += 1
            data = bytes(b[q:end])
            for m, ext in _MAGIC:
                if data.startswith(m):
                    if ext == "jpeg" and inst == 0x6E3:
                        raise Unsupported("CMYK JPEG")
                    return ext, data
            raise Unsupported("picture format")
        if bt in (0xF01A, 0xF01B):
            if inst in (0x3D5, 0x217):
                q += 16
            cbsz, = struct.unpack_from("<I", b, q)
            comp = b[q + 32]
            raw = bytes(b[q + 34:end])
            try:
                data = zlib.decompressobj().decompress(raw, 1 << 26) if comp == 0 else raw
            except zlib.error:
                raise Unsupported("metafile data")
            if bt == 0xF01A and data[40:44] == b" EMF":
                return "emf", data
            if bt == 0xF01B and data[:4] in (b"\xd7\xcd\xc6\x9a", b"\x01\x00\x09\x00", b"\x02\x00\x09\x00"):
                return "wmf", data
            raise Unsupported("metafile format")
        raise Unsupported("picture record type")
    raise Unsupported("picture index")


def _valid(ext, data):
    import zlib
    n = len(data)
    if ext == "png":
        q = 8
        while q + 12 <= n:
            ln, typ = struct.unpack_from(">I4s", data, q)
            if q + 12 + ln > n:
                return False
            if typ in (b"IHDR", b"PLTE", b"IDAT") and zlib.crc32(data[q + 4:q + 8 + ln]) != struct.unpack_from(">I", data, q + 8 + ln)[0]:
                return False
            if typ == b"IEND":
                return True
            q += 12 + ln
        return False
    if ext == "jpeg":
        return data.rstrip(b"\x00 \r\n").endswith(b"\xff\xd9")
    if ext == "emf":
        q = 0
        while q + 8 <= n:
            t, sz = struct.unpack_from("<II", data, q)
            if sz < 8 or sz % 4 or q + sz > n:
                return False
            if t == 14:
                return True
            q += sz
        return False
    return True


_NO_CONTENT = {1, 2, 3, 4, 6, 30, 20, 25}


def figures(bk):
    names = {}
    out = {}
    for si, sh in enumerate(bk.sheets):
        if not sh.dr and not sh.has_drawing:
            continue
        if sh.stype != 0:
            raise Unsupported("chart / macro sheet")
        if sh.has_drawing and not sh.dr_other:
            raise Unsupported("chart substream")
        shp = shapes(bk, sh)
        items = []
        for s in shp:
            ot = s["ot"]
            props = s.get("props", {})
            if s["flags"] & 0x10:
                raise Unsupported("OLE object")
            if ot == 8:
                pib = s["pib"]
                if not pib or props.get(0x3BF, 0) & 0x20002 == 0x20002:
                    raise Unsupported("picture without index / hidden")
                ext, data = blip_data(bk, pib)
                if not _valid(ext, data):
                    raise Unsupported("picture data not decodable")
                key = (ext, data)
                if key not in names:
                    names[key] = len(names) + 1
                items.append(("f", names[key], ext, s.get("alt")))
            elif ot in _NO_CONTENT:
                if ot in (20, 25):
                    continue
                if s["pib"] is not None or 0x186 in props:
                    raise Unsupported("shape with picture fill")
                if props.get(0x3BF, 0) & 0x20002 == 0x20002:
                    raise Unsupported("hidden shape")
                t = sh.txo.get(s["oid"], "")
                if t.strip() and ot != 2:
                    raise Unsupported("text in a drawing object of type %d" % ot)
                if not t.strip():
                    if (s["txbx"] or props.get(0xC0)) and s["oid"] not in sh.txo:
                        raise Unsupported("text shape without text record")
                    continue
                if any(ord(ch) < 32 and ch not in "\n\t" for ch in t):
                    raise Unsupported("control characters in shape text")
                a = s["anchor"]
                if a is None or (sh.rows.get(a[2], (0, 0))[1] & 0x20):
                    raise Unsupported("text shape anchor")
                items.append(("t", a[2], t))
            else:
                raise Unsupported("drawing object %d" % ot)
        if items:
            out[si] = items
    return out
