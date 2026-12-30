"""Parser for the binary Word file structures."""
import os
import struct
from bisect import bisect_right

from .doc_cfb import Unsupported, read_cfb

_U16 = struct.Struct("<H").unpack_from
_I16 = struct.Struct("<h").unpack_from
_U32 = struct.Struct("<I").unpack_from
_I32 = struct.Struct("<i").unpack_from

(F_STSHF, F_PLCFFNDREF, F_PLCFFNDTXT, F_PLCFANDREF, F_PLCFANDTXT, F_PLCFSED, F_PLCFHDD, F_PLCFBTECHPX, F_PLCFBTEPAPX,
 F_SttbfFfn, F_PLCFFLDMOM, F_PLCFFLDHDR, F_PLCFFLDFTN, F_PLCFFLDATN, F_PLCFFLDMCR, F_STTBFBKMK, F_PLCFBKF, F_PLCFBKL,
 F_DOP, F_CLX, F_PLCSPAMOM, F_PLCSPAHDR, F_PLCFENDREF, F_PLCFENDTXT, F_PLCFFLDEDN, F_DGGINFO, F_PLCFTXBXTXT, F_PLCFFLDTXBX,
 F_PLCFHDRTXBXTXT, F_PLCFFLDHDRTXBX, F_PLFLST, F_PLFLFO, F_STTBLISTNAMES) = (
    1, 2, 3, 4, 5, 6, 11, 12, 13, 15, 16, 17, 18, 19, 20, 21, 22, 23, 31, 33, 40, 41, 46, 47, 48, 50, 56, 57, 58, 59, 73, 74, 91)

import codecs
codecs.register_error("atparser_l1", lambda e: (e.object[e.start:e.end].decode("latin-1"), e.end))

_SPRM_SIZE = (1, 1, 2, 4, 2, 2, None, 3)


def parse_sprms(b, start=0, end=None):
    out = []
    n = len(b) if end is None else end
    p = start
    while p + 2 <= n:
        op = _U16(b, p)[0]
        p += 2
        spra = op >> 13
        sz = _SPRM_SIZE[spra]
        if sz is None:
            if op == 0xD608:
                if p + 2 > n:
                    raise Unsupported("sprm truncated")
                tot = _U16(b, p)[0] + 1
                data = b[p + 2:p + tot]
                if tot < 3 or len(data) < tot - 2:
                    raise Unsupported("sprm truncated")
                p += tot
                out.append((op, data))
                continue
            if p >= n:
                raise Unsupported("sprm truncated")
            sz = b[p]
            if op == 0xC615 and sz == 255 and p + 1 < n:
                pass
            p += 1
            data = b[p:p + sz]
            if len(data) < sz:
                raise Unsupported("sprm truncated")
            p += sz
            out.append((op, data))
            continue
        data = b[p:p + sz]
        if len(data) < sz:
            raise Unsupported("sprm truncated")
        p += sz
        out.append((op, data))
    return out


class Style:
    __slots__ = ("istd", "name", "sti", "kind", "base", "next", "papx", "chpx", "pistd")


class Doc:
    pass


def _plc(tb, fc, lcb, cbdata):
    if lcb == 0:
        return [], []
    n = (lcb - 4) // (4 + cbdata)
    if n < 0 or (lcb - 4) % (4 + cbdata):
        raise Unsupported("bad PLC size")
    if fc + lcb > len(tb):
        raise Unsupported("PLC outside table stream")
    cps = list(struct.unpack_from("<%dI" % (n + 1), tb, fc))
    base = fc + 4 * (n + 1)
    return cps, [tb[base + i * cbdata: base + (i + 1) * cbdata] for i in range(n)]


def parse(path):
    with open(path, "rb") as fh:
        raw = fh.read()
    streams, names = read_cfb(raw, ("WordDocument", "0Table", "1Table", "Data", "\x05SummaryInformation"))
    wd = streams.get("WordDocument")
    if wd is None or len(wd) < 0x200:
        raise Unsupported("no WordDocument")
    d = Doc()
    d.names = {n for n, t in names}
    if "package_stream" in d.names:
        raise Unsupported("OpenDocument formula object not converted")
    d.eqs = {}
    if "Equation Native" in d.names:
        want = tuple("ObjectPool/%s/Equation Native" % n for n, t in names if t == 1 and n.startswith("_"))
        if want:
            eq, _n = read_cfb(raw, want)
            d.eqs = {k.split("/")[1]: v for k, v in eq.items()}
    d.summary = streams.get("\x05SummaryInformation")
    d.data = streams.get("Data")
    wid, nfib = struct.unpack_from("<HH", wd, 0)
    if wid != 0xA5EC:
        raise Unsupported("bad wIdent")
    if nfib < 0x00C1:
        raise Unsupported("Word 6/95 (nFib %04x)" % nfib)
    flags = _U16(wd, 0x0A)[0]
    if flags & 0x0100 or flags & 0x8000:
        raise Unsupported("encrypted")
    d_mac = bool(wd[0x13] & 0x01)
    tb = streams.get("1Table" if flags & 0x0200 else "0Table")
    if tb is None:
        raise Unsupported("no table stream")
    d.nfib, d.flags, d.lid = nfib, flags, _U16(wd, 6)[0]
    csw = _U16(wd, 0x20)[0]
    p = 0x22 + csw * 2
    cslw = _U16(wd, p)[0]
    p += 2
    if csw != 0x0E or cslw != 0x16:
        raise Unsupported("odd FIB header")
    lw = struct.unpack_from("<22i", wd, p)
    d.ccp = {"text": lw[3], "ftn": lw[4], "hdd": lw[5], "mcr": lw[6], "atn": lw[7], "edn": lw[8], "txbx": lw[9], "hdrtxbx": lw[10]}
    p += cslw * 4
    cb = _U16(wd, p)[0]
    p += 2
    pairs = [struct.unpack_from("<II", wd, p + 8 * i) for i in range(min(cb, 93)) if p + 8 * i + 8 <= len(wd)]
    d.fcl = pairs

    def fl(i):
        return pairs[i] if i < len(pairs) else (0, 0)
    d.fl = fl
    d.wd, d.tb = wd, tb
    fc, lcb = fl(F_CLX)
    if lcb == 0 or fc + lcb > len(tb):
        raise Unsupported("no piece table")
    clx = tb[fc:fc + lcb]
    q = 0
    pcd = None
    prcs = []
    while q < len(clx):
        t = clx[q]
        if t == 1:
            cbp = _U16(clx, q + 1)[0]
            prcs.append(bytes(clx[q + 3:q + 3 + cbp]))
            q += 3 + cbp
            d.has_prc = True
        elif t == 2:
            n = _U32(clx, q + 1)[0]
            pcd = (q + 5, n)
            break
        else:
            raise Unsupported("bad clx")
    if pcd is None:
        raise Unsupported("no piece table")
    o, n = pcd
    npc = (n - 4) // 12
    if npc < 1 or n != 4 + 12 * npc or o + n > len(clx):
        raise Unsupported("bad piece table")
    cps = struct.unpack_from("<%dI" % (npc + 1), clx, o)
    pieces = []
    pprc = []
    parts = []
    for i in range(npc):
        po = o + 4 * (npc + 1) + 8 * i
        pflags, fcc, prm = struct.unpack_from("<HIH", clx, po)
        if prm != 0:
            if not prm & 1 or (prm >> 1) >= len(prcs):
                raise Unsupported("piece prm")
            raise Unsupported("fast-saved piece property modifier")
        else:
            pprc.append(b"")
        comp = bool(fcc & 0x40000000)
        fcb = (fcc & 0x3FFFFFFF)
        cp0, cp1 = cps[i], cps[i + 1]
        if cp1 < cp0:
            raise Unsupported("bad piece cps")
        nch = cp1 - cp0
        if comp:
            fcb //= 2
            seg = wd[fcb:fcb + nch]
            if len(seg) < nch:
                raise Unsupported("piece outside stream")
            parts.append(seg.decode("cp1252", "atparser_l1"))
        else:
            seg = wd[fcb:fcb + 2 * nch]
            if len(seg) < 2 * nch:
                raise Unsupported("piece outside stream")
            parts.append(seg.decode("utf-16-le", "surrogatepass"))
        pieces.append((cp0, cp1, fcb, not comp))
    if cps[0] != 0:
        raise Unsupported("piece table does not start at 0")
    d.text = "".join(parts)
    d.pieces = pieces
    d.pprc = pprc
    total = sum(d.ccp.values())
    if len(d.text) < total or total <= 0:
        raise Unsupported("text shorter than ccp sum")
    d.chpx = _fkp_runs(wd, tb, fl(F_PLCFBTECHPX), False)
    d.papx = _fkp_runs(wd, tb, fl(F_PLCFBTEPAPX), True)
    d.chpx_fc = [r[0] for r in d.chpx]
    d.papx_fc = [r[0] for r in d.papx]
    d.styles, d.stshi = _parse_stsh(tb, fl(F_STSHF))
    d.ffn = _parse_ffn(tb, fl(F_SttbfFfn))
    fc, lcb = fl(F_PLCFSED)
    cps, sed = _plc(tb, fc, lcb, 12)
    d.sect_cps = cps
    d.sects = []
    for i, e in enumerate(sed):
        fcs = _U32(e, 2)[0]
        if fcs == 0xFFFFFFFF:
            d.sects.append(b"")
        else:
            if fcs + 2 > len(wd):
                raise Unsupported("SEPX outside stream")
            cb = _U16(wd, fcs)[0]
            if fcs + 2 + cb > len(wd):
                raise Unsupported("SEPX outside stream")
            d.sects.append(bytes(wd[fcs + 2:fcs + 2 + cb]))
    fc, lcb = fl(F_PLCFHDD)
    d.hdd = list(struct.unpack_from("<%dI" % (lcb // 4), tb, fc)) if lcb and fc + lcb <= len(tb) else []
    fc, lcb = fl(F_DOP)
    d.dop = bytes(tb[fc:fc + lcb]) if lcb and fc + lcb <= len(tb) else b""
    _parse_extras(d)
    return d


def _parse_extras(d):
    tb = d.tb
    c = d.ccp
    d.base = {}
    o = 0
    for k in ("text", "ftn", "hdd", "mcr", "atn", "edn", "txbx", "hdrtxbx"):
        d.base[k] = o
        o += c[k]

    def plc(idx, cbdata):
        fc, lcb = d.fl(idx)
        return _plc(tb, fc, lcb, cbdata) if lcb else ([], [])
    d.fnd_ref = plc(F_PLCFFNDREF, 2)[0]
    d.fnd_txt = plc(F_PLCFFNDTXT, 0)[0]
    d.edn_ref = plc(F_PLCFENDREF, 2)[0]
    d.edn_txt = plc(F_PLCFENDTXT, 0)[0]
    cps, dat = plc(F_PLCFANDREF, 30)
    d.atn_ref = [(cp, _U16(x, 20)[0]) for cp, x in zip(cps, dat)]
    d.atn_txt = plc(F_PLCFANDTXT, 0)[0]
    fc, lcb = d.fl(36)
    owners = []
    if lcb and fc + lcb <= len(tb):
        p, e = fc, fc + lcb
        while p + 2 <= e:
            n = _U16(tb, p)[0]
            if p + 2 + 2 * n > e:
                break
            owners.append(tb[p + 2:p + 2 + 2 * n].decode("utf-16-le", "replace"))
            p += 2 + 2 * n
    d.atn_owners = owners
    d.spa = {}
    d.spa_hdr = {}
    for tgt, idx in ((d.spa, F_PLCSPAMOM), (d.spa_hdr, F_PLCSPAHDR)):
        cps, dat = plc(idx, 26)
        for cp, x in zip(cps, dat):
            lid, xl, yt, xr, yb, fl_ = struct.unpack_from("<iiiiiH", x, 0)
            tgt[cp] = {"spid": lid, "x": xl, "y": yt, "r": xr, "b": yb, "flags": fl_}
    d.txbx = {}
    d.txbx_hdr = {}
    for tgt, idx in ((d.txbx, F_PLCFTXBXTXT), (d.txbx_hdr, F_PLCFHDRTXBXTXT)):
        cps, dat = plc(idx, 22)
        for i, x in enumerate(dat):
            lid = _I32(x, 14)[0]
            if lid and i + 1 < len(cps):
                tgt.setdefault(lid, (cps[i], cps[i + 1]))


def _fkp_runs(wd, tb, loc, is_pap):
    fc, lcb = loc
    cps, data = _plc(tb, fc, lcb, 4)
    runs = []
    for pnb in data:
        pn = _U32(pnb, 0)[0] & 0x3FFFFF
        pg = wd[pn * 512:pn * 512 + 512]
        if len(pg) < 512:
            raise Unsupported("FKP outside stream")
        crun = pg[511]
        if crun < 1:
            continue
        if is_pap:
            if 4 * (crun + 1) + 13 * crun > 511:
                raise Unsupported("bad PAPX FKP")
        elif 4 * (crun + 1) + crun > 511:
            raise Unsupported("bad CHPX FKP")
        fcs = struct.unpack_from("<%dI" % (crun + 1), pg, 0)
        for i in range(crun):
            if is_pap:
                bo = pg[4 * (crun + 1) + 13 * i]
            else:
                bo = pg[4 * (crun + 1) + i]
            if bo == 0:
                runs.append((fcs[i], fcs[i + 1], 1 if is_pap else None, b"") if is_pap else (fcs[i], fcs[i + 1], b""))
                continue
            o = bo * 2
            if o >= 511:
                raise Unsupported("bad FKP offset")
            c = pg[o]
            if is_pap:
                if c == 0:
                    c2 = pg[o + 1]
                    size = c2 * 2
                    st = o + 2
                else:
                    size = c * 2 - 1
                    st = o + 1
                body = pg[st:st + size]
                if len(body) < 2:
                    raise Unsupported("short PAPX")
                istd = _U16(body, 0)[0]
                runs.append((fcs[i], fcs[i + 1], istd, bytes(body[2:])))
            else:
                body = pg[o + 1:o + 1 + c]
                runs.append((fcs[i], fcs[i + 1], bytes(body)))
    runs.sort(key=lambda r: r[0])
    return runs


def _parse_stsh(tb, loc):
    fc, lcb = loc
    if lcb < 20 or fc + lcb > len(tb):
        raise Unsupported("no stylesheet")
    sh = tb[fc:fc + lcb]
    cbstshi = _U16(sh, 0)[0]
    if cbstshi < 18:
        raise Unsupported("short STSHI")
    cstd, cbbase, flg, stimax, istdmaxfixed, nver, ftcs = struct.unpack_from("<HHHHHHH", sh, 2)
    ftc = (ftcs,) + (struct.unpack_from("<3H", sh, 2 + 14) if cbstshi >= 20 else (0, 0, 0))
    p = 2 + cbstshi
    styles = []
    for i in range(cstd):
        if p + 2 > len(sh):
            raise Unsupported("STSH truncated")
        cbstd = _U16(sh, p)[0]
        p += 2
        if cbstd == 0:
            styles.append(None)
            continue
        std = sh[p:p + cbstd]
        p += cbstd
        if len(std) < cbstd or cbstd < cbbase + 2:
            raise Unsupported("STD truncated")
        w0, w1, w2 = struct.unpack_from("<HHH", std, 0)
        s = Style()
        s.istd = i
        s.sti = w0 & 0x0FFF
        s.kind = w1 & 0x000F
        s.base = (w1 >> 4) & 0x0FFF
        cupx = w2 & 0x000F
        s.next = (w2 >> 4) & 0x0FFF
        q = cbbase
        nl = _U16(std, q)[0]
        s.name = std[q + 2:q + 2 + 2 * nl].decode("utf-16-le", "replace")
        q += 2 + 2 * nl + 2
        if q & 1:
            q += 1
        upx = []
        for k in range(cupx):
            if q + 2 > len(std):
                break
            sz = _U16(std, q)[0]
            upx.append(bytes(std[q + 2:q + 2 + sz]))
            q += 2 + sz
            if q & 1:
                q += 1
        s.papx = b""
        s.chpx = b""
        s.pistd = None
        if s.kind == 1:
            if upx:
                if len(upx[0]) >= 2:
                    s.pistd = _U16(upx[0], 0)[0]
                    s.papx = upx[0][2:]
            if len(upx) > 1:
                s.chpx = upx[1]
        elif s.kind == 2:
            if upx:
                s.chpx = upx[0]
        elif s.kind == 3:
            s.papx = b""
        styles.append(s)
    return styles, {"cstd": cstd, "ftc": ftc, "stimax": stimax}


def _parse_ffn(tb, loc):
    fc, lcb = loc
    out = []
    if lcb < 4 or fc + lcb > len(tb):
        return out
    cdata = _U16(tb, fc)[0]
    p = fc + 4
    end = fc + lcb
    while p < end:
        cb = tb[p]
        if cb == 0 or p + 1 + cb > end:
            break
        f = tb[p + 1:p + 1 + cb]
        prq_ff = f[0]
        weight = _U16(f, 1)[0]
        chs = f[3]
        alt = f[4]
        nm = f[39:].decode("utf-16-le", "replace")
        main = nm.split("\x00")[0]
        altn = ""
        if alt:
            altn = nm[alt:].split("\x00")[0]
        out.append((main, altn, chs, prq_ff, weight))
        p += 1 + cb
    return out


def parse_summary(buf):
    out = {}
    if not buf:
        return out
    if len(buf) < 48 or _U16(buf, 0)[0] != 0xFFFE:
        raise Unsupported("summary information header")
    nsets = _U32(buf, 24)[0]
    if nsets < 1:
        return out
    off = _U32(buf, 44)[0]
    if off + 8 > len(buf):
        raise Unsupported("summary information offset")
    cnt = _U32(buf, off + 4)[0]
    if cnt > 200 or off + 8 + 8 * cnt > len(buf):
        raise Unsupported("summary information count")
    props = []
    for i in range(cnt):
        pid, po = struct.unpack_from("<II", buf, off + 8 + 8 * i)
        props.append((pid, off + po))
    cp = None
    for pid, po in props:
        if pid == 1 and po + 8 <= len(buf) and _U16(buf, po)[0] == 2:
            cp = _U16(buf, po + 4)[0]
    for pid, po in props:
        if po + 4 > len(buf):
            raise Unsupported("summary information property offset")
        vt = _U16(buf, po)[0]
        if pid in (2, 4) and vt == 0x1E:
            n = _U32(buf, po + 4)[0]
            raw = bytes(buf[po + 8:po + 8 + n])
            if len(raw) < n:
                raise Unsupported("summary string")
            raw = raw.split(b"\x00")[0]
            enc = {None: "cp1252", 1252: "cp1252", 949: "cp949", 932: "cp932", 936: "gbk", 950: "cp950", 65001: "utf-8",
                   1250: "cp1250", 1251: "cp1251", 1253: "cp1253", 1254: "cp1254", 1257: "cp1257", 1258: "cp1258", 874: "cp874",
                   1255: "cp1255", 1256: "cp1256", 10000: "mac_roman", 1200: None}.get(cp)
            if enc is None:
                enc = "cp1252"
            out[pid] = raw.decode(enc, "atparser_l1" if enc == "cp1252" else "replace")
        elif pid in (2, 4) and vt == 0x1F:
            n = _U32(buf, po + 4)[0]
            raw = bytes(buf[po + 8:po + 8 + 2 * n])
            if len(raw) < 2 * n:
                raise Unsupported("summary string")
            out[pid] = raw.decode("utf-16-le", "replace").split("\x00")[0]
        elif pid in (2, 4):
            raise Unsupported("summary string type %x" % vt)
        elif pid in (12, 13) and vt == 0x40:
            if po + 12 > len(buf):
                raise Unsupported("summary filetime")
            out[pid] = _U32(buf, po + 4)[0] | (_U32(buf, po + 8)[0] << 32)
        elif pid in (12, 13):
            raise Unsupported("summary time type %x" % vt)
    return out


def _lvl(tb, p):
    if p + 28 > len(tb):
        raise Unsupported("LVL outside table stream")
    start, nfc, fl_ = struct.unpack_from("<iBB", tb, p)
    bx = tb[p + 6:p + 15]
    follow = tb[p + 15]
    cbc, cbp = tb[p + 24], tb[p + 25]
    q = p + 28
    papx = bytes(tb[q:q + cbp])
    q += cbp
    chpx = bytes(tb[q:q + cbc])
    q += cbc
    if q + 2 > len(tb):
        raise Unsupported("LVL xst outside table stream")
    cch = _U16(tb, q)[0]
    q += 2
    xst = bytes(tb[q:q + 2 * cch])
    if len(xst) < 2 * cch or len(papx) < cbp or len(chpx) < cbc:
        raise Unsupported("LVL truncated")
    q += 2 * cch
    return {"start": start, "nfc": nfc, "flags": fl_, "bx": bytes(bx), "follow": follow, "papx": papx, "chpx": chpx,
            "xst": xst.decode("utf-16-le", "surrogatepass")}, q


def parse_lists(d):
    tb = d.tb
    d.lst, d.lfo = {}, []
    fc, lcb = d.fl(F_PLFLST)
    if lcb:
        if fc + lcb > len(tb) or lcb < 2:
            raise Unsupported("PlfLst outside table stream")
        n = _U16(tb, fc)[0]
        heads = []
        p = fc + 2
        for i in range(n):
            if p + 28 > len(tb):
                raise Unsupported("LSTF outside table stream")
            lsid = _U32(tb, p)[0]
            simple = tb[p + 26] & 1
            heads.append((lsid, simple))
            p += 28
        for lsid, simple in heads:
            lv = []
            for k in range(1 if simple else 9):
                x, p = _lvl(tb, p)
                lv.append(x)
            d.lst[lsid] = lv
    fc, lcb = d.fl(F_PLFLFO)
    if lcb:
        if fc + lcb > len(tb) or lcb < 4:
            raise Unsupported("PlfLfo outside table stream")
        n = _U32(tb, fc)[0]
        if n > 5000:
            raise Unsupported("PlfLfo size")
        lfos = []
        p = fc + 4
        for i in range(n):
            if p + 16 > len(tb):
                raise Unsupported("LFO outside table stream")
            lsid = _U32(tb, p)[0]
            clfolvl = tb[p + 12]
            lfos.append((lsid, clfolvl))
            p += 16
        for lsid, clfolvl in lfos:
            p += 4
            ov = []
            for k in range(clfolvl):
                if p + 8 > len(tb):
                    raise Unsupported("LFOLVL outside table stream")
                sa = _I32(tb, p)[0]
                bits = _U32(tb, p + 4)[0]
                p += 8
                lvl = None
                if bits & 0x20:
                    lvl, p = _lvl(tb, p)
                ov.append((bits & 0xF, sa if bits & 0x10 else None, lvl))
            d.lfo.append((lsid, ov))
