"""Reads drawing records of binary Word files."""
import struct
import zlib

from .doc_cfb import Unsupported

_U16 = struct.Struct("<H").unpack_from
_U32 = struct.Struct("<I").unpack_from
_HDR = struct.Struct("<HHI").unpack_from

BLIP_EXT = {0xF01A: "emf", 0xF01B: "wmf", 0xF01C: "pict", 0xF01D: "jpg", 0xF01E: "png", 0xF01F: "dib", 0xF029: "tif", 0xF02A: "jpg"}
_META = (0xF01A, 0xF01B, 0xF01C)


def records(buf, start, end):
    out = []
    p = start
    while p + 8 <= end:
        vi, rt, ln_ = _HDR(buf, p)
        out.append((vi, rt, ln_, p + 8))
        p += 8 + ln_
    return out


def parse_blip(buf, off, end=None):
    end = len(buf) if end is None else end
    if off + 8 > end:
        return None
    vi, rt, ln_ = _HDR(buf, off)
    if rt not in BLIP_EXT:
        return None
    body = off + 8
    stop = min(end, body + ln_)
    uid2 = 16 if (vi >> 4) & 1 else 0
    q = body + 16 + uid2
    if rt in _META:
        if q + 34 > stop:
            return None
        cbsave = _U32(buf, q + 28)[0]
        comp = buf[q + 32]
        q += 34
        raw = bytes(buf[q:min(stop, q + cbsave)])
        if comp == 0:
            try:
                raw = zlib.decompress(raw)
            except zlib.error:
                return None
        return BLIP_EXT[rt], raw
    q += 1
    if q > stop:
        return None
    return BLIP_EXT[rt], bytes(buf[q:stop])


def _fopt(buf, body, ln_, vi):
    n = vi >> 4
    props = {}
    stop = body + ln_
    if n > 4000 or body + 6 * n > stop:
        return props
    cx = []
    for i in range(n):
        opid, val = struct.unpack_from("<HI", buf, body + 6 * i)
        pid = opid & 0x3FFF
        if opid & 0x8000:
            cx.append((pid, val))
            props[pid] = b""
        else:
            props[pid] = val
    q = body + 6 * n
    for pid, sz in cx:
        props[pid] = bytes(buf[q:q + sz])
        q += sz
    return props


def parse_shape(buf, off, end):
    vi, rt, ln_ = _HDR(buf, off)
    if rt != 0xF004:
        raise Unsupported("not a shape container")
    sh = {"spid": None, "type": None, "props": {}, "tb": False, "end": off + 8 + ln_}
    for v2, t2, l2, b2 in records(buf, off + 8, min(end, off + 8 + ln_)):
        if t2 == 0xF00A and l2 >= 8:
            sh["type"] = v2 >> 4
            sh["spid"] = _U32(buf, b2)[0]
        elif t2 == 0xF00B:
            sh["props"].update(_fopt(buf, b2, l2, v2))
        elif t2 in (0xF121, 0xF122):
            for k, v in _fopt(buf, b2, l2, v2).items():
                sh["props"].setdefault(k, v)
        elif t2 == 0xF00D:
            sh["tb"] = True
        elif t2 == 0xF00F and l2 >= 16:
            sh["at"] = struct.unpack_from("<4i", buf, b2)
    return sh


def _walk_shapes(buf, start, end, out, depth=0, group=None):
    if depth > 12:
        raise Unsupported("escher nesting")
    first = True
    for vi, rt, ln_, body in records(buf, start, end):
        if rt == 0xF004:
            sh = parse_shape(buf, body - 8, end)
            sh["kids"] = []
            out.append(sh)
            if group is not None and not first:
                group["kids"].append(sh)
            first = False
        elif rt == 0xF003:
            n0 = len(out)
            _walk_shapes(buf, body, min(end, body + ln_), out, depth + 1, None)
            if out[n0:]:
                g = out[n0]
                g["kids"] = [x for x in out[n0 + 1:]]
                if group is not None and not first:
                    group["kids"].append(g)
            first = False
        elif rt == 0xF002:
            _walk_shapes(buf, body, min(end, body + ln_), out, depth + 1, group)


def parse_dgg(tb, fc, lcb):
    if not lcb or fc + lcb > len(tb):
        return [], {}
    end = fc + lcb
    bstore, shapes = [], {}
    p = fc
    if p + 8 > end:
        return [], {}
    vi, rt, ln_ = _HDR(tb, p)
    if rt != 0xF000:
        raise Unsupported("DggInfo header")
    dend = p + 8 + ln_
    for v2, t2, l2, b2 in records(tb, p + 8, min(end, dend)):
        if t2 == 0xF001:
            for v3, t3, l3, b3 in records(tb, b2, min(end, b2 + l2)):
                if t3 == 0xF007 and l3 >= 36:
                    size, cref, fodelay = struct.unpack_from("<III", tb, b3 + 20)
                    cbname = tb[b3 + 33]
                    emb = None
                    q = b3 + 36 + cbname
                    if q + 8 <= b3 + l3:
                        emb = parse_blip(tb, q, b3 + l3)
                    bstore.append((fodelay, size, emb))
                elif t3 in BLIP_EXT:
                    bstore.append((None, l3, parse_blip(tb, b3 - 8, b3 + l3)))
                else:
                    bstore.append((None, 0, None))
    p = dend
    shapes_l = []
    while p + 1 + 8 <= end:
        p += 1
        vi, rt, ln_ = _HDR(tb, p)
        if rt != 0xF002:
            break
        _walk_shapes(tb, p + 8, min(end, p + 8 + ln_), shapes_l)
        p += 8 + ln_
    for s in shapes_l:
        if s["spid"] is not None:
            shapes.setdefault(s["spid"], s)
    return bstore, shapes


def wz(b):
    return b.decode("utf-16-le", "replace").split("\x00")[0] if b else ""


def parse_inline_pic(data, off):
    if off < 0 or off + 68 > len(data):
        raise Unsupported("picture outside the Data stream")
    lcb = _U32(data, off)[0]
    cbh = _U16(data, off + 4)[0]
    if lcb < 68 or off + lcb > len(data) or cbh != 0x44:
        raise Unsupported("PICF size")
    mm = _U16(data, off + 6)[0]
    dxa, dya, mx, my = struct.unpack_from("<HHHH", data, off + 28)
    end = off + lcb
    q = off + 68
    if mm == 0x66:
        if q >= end:
            raise Unsupported("PICF name")
        q += 1 + data[q]
    res = {"w": dxa * mx // 1000 if mx else dxa, "h": dya * my // 1000 if my else dya, "ext": None, "blob": None, "alt": "", "mm": mm}
    if q + 8 > end:
        return res
    vi, rt, ln_ = _HDR(data, q)
    if rt != 0xF004:
        return res
    sh = parse_shape(data, q, end)
    res["alt"] = wz(sh["props"].get(0x0381, b"")) if isinstance(sh["props"].get(0x0381), bytes) else ""
    res["props"] = sh["props"]
    q = sh["end"]
    for vi, rt, ln_, body in records(data, q, end):
        if rt == 0xF007 and ln_ >= 36:
            cbname = data[body + 33]
            b = parse_blip(data, body + 36 + cbname, min(end, body + ln_))
        elif rt in BLIP_EXT:
            b = parse_blip(data, body - 8, min(end, body + ln_))
        else:
            continue
        if b:
            res["ext"], res["blob"] = b
            break
    return res
