"""Reader for compound files used by the binary Word reader."""
import struct

_U16 = struct.Struct("<H").unpack_from
_U32 = struct.Struct("<I").unpack_from


class Unsupported(Exception):
    pass


def read_cfb(buf, want):
    if buf[:8] != b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1":
        raise Unsupported("not an OLE2 file")
    ssh = _U16(buf, 0x1E)[0]
    if ssh not in (9, 12):
        raise Unsupported("sector shift")
    ss = 1 << ssh
    msh = _U16(buf, 0x20)[0]
    if msh != 6:
        raise Unsupported("mini sector shift")
    mss = 64
    nfat, dir0, cutoff, mfat0, nmfat, dif0, ndif = struct.unpack_from("<II4xIIIII", buf, 0x2C)
    base = ss if ss > 512 else 512
    nbuf = len(buf)

    def sec(i):
        o = base + i * ss
        if o + ss > nbuf:
            raise Unsupported("truncated container")
        return buf[o:o + ss]
    difat = list(struct.unpack_from("<109I", buf, 0x4C))
    d = dif0
    seen = set()
    for _ in range(ndif):
        if d >= 0xFFFFFFFA or d in seen:
            break
        seen.add(d)
        s = sec(d)
        difat.extend(struct.unpack_from("<%dI" % (ss // 4 - 1), s, 0))
        d = _U32(s, ss - 4)[0]
    fat = []
    nf = 0
    for f in difat:
        if nf >= nfat:
            break
        if f >= 0xFFFFFFFA:
            continue
        nf += 1
        fat.extend(struct.unpack_from("<%dI" % (ss // 4), sec(f), 0))
    if nf != nfat:
        raise Unsupported("fat size")

    def chain(start, fatt):
        out, i = [], start
        while i < 0xFFFFFFFA:
            out.append(i)
            if i >= len(fatt) or len(out) > len(fatt):
                raise Unsupported("bad chain")
            i = fatt[i]
        return out
    dirdata = b"".join(sec(i) for i in chain(dir0, fat))
    ents = {}
    names = []
    root = None
    table = []
    for k in range(0, len(dirdata) - 127, 128):
        e = dirdata[k:k + 128]
        nl = _U16(e, 0x40)[0]
        typ = e[0x42]
        name = e[:max(0, nl - 2)].decode("utf-16-le", "replace") if typ else ""
        left, right, child = struct.unpack_from("<III", e, 0x44)
        start = _U32(e, 0x74)[0]
        size = _U32(e, 0x78)[0]
        table.append((name, typ, start, size, left, right, child))
        if typ == 0:
            continue
        names.append((name, typ))
        if typ == 5 and root is None:
            root = (start, size)
    paths = {}
    if any("/" in nm for nm in want) and table and table[0][1] == 5:
        stack = [(table[0][6], "")]
        seen = set()
        while stack:
            i, pre = stack.pop()
            if i >= len(table) or i in seen:
                continue
            seen.add(i)
            nm, typ, st, sz, l_, r_, c_ = table[i]
            stack.append((l_, pre))
            stack.append((r_, pre))
            if typ == 2:
                paths.setdefault(pre + nm, (st, sz))
            elif typ == 1:
                stack.append((c_, pre + nm + "/"))
    if table and table[0][1] == 5:
        stack = [table[0][6]]
        seen = set()
        while stack:
            i = stack.pop()
            if i >= len(table) or i in seen:
                continue
            seen.add(i)
            nm, typ, st, sz, l_, r_, c_ = table[i]
            if typ == 2:
                ents.setdefault(nm, (st, sz))
            stack.append(l_)
            stack.append(r_)
    else:
        for nm, typ, st, sz, l_, r_, c_ in table:
            if typ == 2:
                ents.setdefault(nm, (st, sz))
    mini = None
    mfat = None
    out = {}
    ents.update({k: v for k, v in paths.items() if k in want})
    for nm in want:
        if nm not in ents:
            continue
        start, size = ents[nm]
        if size >= cutoff:
            data = b"".join(sec(i) for i in chain(start, fat))
            if len(data) < size:
                raise Unsupported("short stream")
            out[nm] = data[:size]
        else:
            if mini is None:
                if root is None:
                    raise Unsupported("no root")
                mini = b"".join(sec(i) for i in chain(root[0], fat))
                mfat = []
                for i in chain(mfat0, fat) if nmfat and mfat0 < 0xFFFFFFFA else []:
                    mfat.extend(struct.unpack_from("<%dI" % (ss // 4), sec(i), 0))
            parts = []
            for i in chain(start, mfat):
                o = i * mss
                if o + mss > len(mini):
                    raise Unsupported("truncated ministream")
                parts.append(mini[o:o + mss])
            data = b"".join(parts)
            if len(data) < size:
                raise Unsupported("short ministream")
            out[nm] = data[:size]
    return out, names
