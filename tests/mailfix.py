"""Builders of small mail files for the tests."""
import struct

FREE, END, FATSEC = 0xFFFFFFFF, 0xFFFFFFFE, 0xFFFFFFFD
NOSTREAM = 0xFFFFFFFF


class Node:
    def __init__(self, name, data=None):
        self.name, self.data, self.kids = name, data, []
        self.sid = self.start = None

    def storage(self, name):
        n = Node(name)
        self.kids.append(n)
        return n

    def stream(self, name, data):
        n = Node(name, bytes(data))
        self.kids.append(n)
        return n

    def find(self, path):
        n = self
        for p in path.split("/"):
            n = next(k for k in n.kids if k.name == p)
        return n


def _chain(nsec, first, fat):
    for i in range(nsec):
        fat[first + i] = first + i + 1 if i < nsec - 1 else END


def cfb_bytes(root):
    nodes = []

    def walk(n):
        for k in sorted(n.kids, key=lambda k: (len(k.name), k.name.upper())):
            nodes.append(k)
            walk(k)
    walk(root)
    entries = [root] + nodes
    for i, n in enumerate(entries):
        n.sid = i
    mini, minifat = bytearray(), []
    for n in nodes:
        if n.data is not None and len(n.data) < 4096:
            n.start = len(mini) // 64 if n.data else END
            k = (len(n.data) + 63) // 64
            for j in range(k):
                minifat.append(n.start + j + 1 if j < k - 1 else END)
            mini += n.data + b"\0" * (k * 64 - len(n.data))
    nmini_sec = (len(mini) + 511) // 512
    nminifat_sec = (len(minifat) * 4 + 511) // 512
    ndir_sec = (len(entries) * 128 + 511) // 512
    big = [n for n in nodes if n.data is not None and len(n.data) >= 4096]
    nbig = sum((len(n.data) + 511) // 512 for n in big)
    other = ndir_sec + nminifat_sec + nmini_sec + nbig
    nfat = 1
    while nfat * 128 < other + nfat:
        nfat += 1
    total = other + nfat
    fat = [FREE] * (nfat * 128)
    pos = 0
    for i in range(nfat):
        fat[pos + i] = FATSEC
    pos += nfat
    dir_start = pos
    _chain(ndir_sec, pos, fat)
    pos += ndir_sec
    minifat_start = pos if nminifat_sec else END
    if nminifat_sec:
        _chain(nminifat_sec, pos, fat)
        pos += nminifat_sec
    mini_start = pos if nmini_sec else END
    if nmini_sec:
        _chain(nmini_sec, pos, fat)
        pos += nmini_sec
    for n in big:
        n.start = pos
        k = (len(n.data) + 511) // 512
        _chain(k, pos, fat)
        pos += k
    root.start, root_size = mini_start, len(mini)
    def tree_links(parent):
        kids = sorted(parent.kids, key=lambda k: (len(k.name), k.name.upper()))
        return kids
    child, right = {}, {}
    for n in [root] + nodes:
        ks = tree_links(n)
        if ks:
            child[n.sid] = ks[0].sid
            for a, b in zip(ks, ks[1:]):
                right[a.sid] = b.sid
    d = bytearray()
    for n in entries:
        nm = n.name.encode("utf-16-le") + b"\0\0" if n is not root else "Root Entry".encode("utf-16-le") + b"\0\0"
        typ = 5 if n is root else (2 if n.data is not None else 1)
        size = root_size if n is root else (len(n.data) if n.data is not None else 0)
        start = n.start if (n is root or n.data is not None) else 0
        if n.data is not None and not n.data:
            start = END
        d += nm.ljust(64, b"\0") + struct.pack("<HBB", len(nm), typ, 1) + struct.pack("<III", NOSTREAM, right.get(n.sid, NOSTREAM), child.get(n.sid, NOSTREAM))
        d += b"\0" * 16 + struct.pack("<I", 0) + b"\0" * 16 + struct.pack("<IQ", start if start is not None else 0, 0)[:4] + struct.pack("<I", size) + struct.pack("<I", 0)
    d = bytes(d).ljust(ndir_sec * 512, b"\0")
    hdr = bytearray(512)
    hdr[0:8] = bytes.fromhex("D0CF11E0A1B11AE1")
    struct.pack_into("<HHHHH", hdr, 24, 0x3E, 3, 0xFFFE, 9, 6)
    struct.pack_into("<I", hdr, 44, nfat)
    struct.pack_into("<I", hdr, 48, dir_start)
    struct.pack_into("<I", hdr, 56, 4096)
    struct.pack_into("<I", hdr, 60, minifat_start)
    struct.pack_into("<I", hdr, 64, nminifat_sec)
    struct.pack_into("<I", hdr, 68, END)
    struct.pack_into("<I", hdr, 72, 0)
    for i in range(109):
        struct.pack_into("<I", hdr, 76 + 4 * i, i if i < nfat else FREE)
    out = bytearray(hdr)
    out += b"".join(struct.pack("<I", x) for x in fat)
    out += d
    out += b"".join(struct.pack("<I", x) for x in minifat).ljust(nminifat_sec * 512, b"\xff")
    out += bytes(mini).ljust(nmini_sec * 512, b"\0")
    for n in big:
        out += n.data.ljust(((len(n.data) + 511) // 512) * 512, b"\0")
    assert len(out) == 512 + total * 512, (len(out), total)
    return bytes(out)


def u16(s):
    return s.encode("utf-16-le")


def props(entries, header=32):
    b = bytearray(header)
    for t, v in entries:
        kind = t & 0xFFFF
        raw = struct.pack("<Q", v) if kind == 0x40 else struct.pack("<I", v) + b"\0\0\0\0"
        b += struct.pack("<II", t, 6) + raw.ljust(8, b"\0")
    return bytes(b)


def filetime(y, mo, d, h=0, mi=0):
    import datetime
    delta = datetime.datetime(y, mo, d, h, mi) - datetime.datetime(1601, 1, 1)
    return int(delta.total_seconds() * 10_000_000)


def sprop(node, tag, text):
    node.stream("__substg1.0_%s001F" % tag, u16(text))


def msg_node(subject="", sender="", to="", cc="", body=None, html=None, rtf=None, date=None, attachments=(), header=32, sender_smtp="", recipients=(),
             longs=(), raw=()):
    root = Node("")
    fixed = []
    if date:
        fixed.append((0x00390040, filetime(*date)))
    fixed += [(tag << 16 | 3, v) for tag, v in longs]
    for tag, b in raw:
        root.stream("__substg1.0_%s001E" % tag, b)
    fill_msg(root, subject, sender, to, cc, body, html, rtf, fixed, attachments, header)
    if sender_smtp:
        sprop(root, "5D01", sender_smtp)
    for i, (kind, name, smtp) in enumerate(recipients):
        st = root.storage("__recip_version1.0_#%08X" % i)
        st.stream("__properties_version1.0", props([(0x0C150003, kind)], 8))
        sprop(st, "3001", name)
        if smtp:
            sprop(st, "39FE", smtp)
    return root


def fill_msg(root, subject, sender, to, cc, body, html, rtf, fixed, attachments, header):
    root.stream("__properties_version1.0", props(fixed, header) + b"")
    if subject:
        sprop(root, "0037", subject)
    if sender:
        sprop(root, "0C1A", sender)
    if to:
        sprop(root, "0E04", to)
    if cc:
        sprop(root, "0E03", cc)
    if body is not None:
        sprop(root, "1000", body)
    if html is not None:
        root.stream("__substg1.0_10130102", html.encode("utf-8"))
    if rtf is not None:
        root.stream("__substg1.0_10090102", rtf)
    for i, a in enumerate(attachments):
        st = root.storage("__attach_version1.0_#%08X" % i)
        fx = [(0x37050003, 5 if a.get("embedded") is not None else 1)]
        if a.get("flags") is not None:
            fx.append((0x37140003, a["flags"]))
        if a.get("hidden"):
            fx.append((0x7FFE000B, 1))
        if a.get("calendar") is not None:
            fx.append((0x7FFD0003, a["calendar"]))
        st.stream("__properties_version1.0", props(fx, 8))
        sprop(st, "3707", a["name"])
        if a.get("cid"):
            sprop(st, "3712", a["cid"])
        if a.get("data") is not None:
            st.stream("__substg1.0_37010102", a["data"])
        if a.get("embedded") is not None:
            sub = st.storage("__substg1.0_3701000D")
            e = a["embedded"]
            sub.kids.extend(e.kids)


def msg_bytes(**kw):
    return cfb_bytes(msg_node(**kw))


def rtf_lzfu(rtf):
    from atparser.formats.mail import _LZ_DICT
    body = bytearray()
    for i in range(0, len(rtf), 8):
        chunk = rtf[i:i + 8]
        body.append(0)
        body += chunk
    body += bytes([1 << 0]) + struct.pack(">H", ((len(_LZ_DICT) + len(rtf)) % 4096) << 4)
    return struct.pack("<IIII", len(body) + 12, len(rtf), 0x75465A4C, 0) + bytes(body)


def rtf_mela(rtf):
    return struct.pack("<IIII", len(rtf) + 12, len(rtf), 0x414C454D, 0) + rtf
