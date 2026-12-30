"""Converts legacy equation objects to Office Math."""
import struct
from xml.sax.saxutils import escape as _esc

from .doc_cfb import Unsupported

_U16 = struct.Struct("<H").unpack_from


class _P:
    def __init__(self, b, i):
        self.b, self.i = b, i

    def u8(self):
        try:
            v = self.b[self.i]
        except IndexError:
            raise Unsupported("MTEF truncated")
        self.i += 1
        return v

    def u16(self):
        if self.i + 2 > len(self.b):
            raise Unsupported("MTEF truncated")
        v = _U16(self.b, self.i)[0]
        self.i += 2
        return v


def _records(p, depth=0):
    if depth > 40:
        raise Unsupported("MTEF nesting")
    out = []
    while True:
        t = p.u8()
        typ, opt = t & 15, t >> 4
        if typ == 0:
            return out
        if typ == 1:
            if opt & 8:
                p.i += 2
            if opt & 4:
                p.i += 2
            if opt & 2:
                p.i += 3 * p.u8()
            node = ["LINE", []]
            if not opt & 1:
                node[1] = _records(p, depth + 1)
            out.append(node)
        elif typ == 2:
            if opt & 8:
                p.i += 2
            tf = p.u8()
            ch = p.u16()
            emb = _records(p, depth + 1) if opt & 4 else []
            out.append(["CHAR", tf, ch, emb])
        elif typ == 3:
            if opt & 8:
                p.i += 2
            sel = p.u8()
            var = p.u8()
            if var & 0x80:
                var = ((var & 0x7F) << 8) | p.u8()
            p.u8()
            out.append(["TMPL", sel, var, _records(p, depth + 1)])
        elif typ == 4:
            if opt & 8:
                p.i += 2
            p.u8()
            p.u8()
            if opt & 2:
                p.i += 3 * p.u8()
            out.append(["PILE", _records(p, depth + 1)])
        elif typ == 5:
            if opt & 8:
                p.i += 2
            p.u8()
            p.u8()
            p.u8()
            r, c = p.u8(), p.u8()
            p.i += (r + 1 + 3) // 4 + (c + 1 + 3) // 4
            out.append(["MATRIX", r, c, _records(p, depth + 1)])
        elif typ == 6:
            if opt & 8:
                p.i += 2
            out.append(["EMBELL", p.u8()])
        elif typ == 7:
            p.i += 3 * p.u8()
        elif typ == 8:
            p.i += 2
        elif typ == 9:
            b = p.u8()
            p.i += 2 if b == 101 else (2 if b == 100 else 1)
        elif 10 <= typ <= 14:
            pass
        elif typ == 15:
            p.u8()
        elif typ == 17:
            p.u8()
            while p.u8():
                pass
        elif typ == 19:
            while p.u8():
                pass
        else:
            raise Unsupported("MTEF record %d" % typ)


def parse(stream):
    if len(stream) < 40:
        raise Unsupported("equation stream")
    hdr = _U16(stream, 0)[0]
    if hdr != 28 or stream[hdr] != 3:
        raise Unsupported("MTEF version")
    p = _P(stream, hdr + 5)
    return _records(p)


def _t(s):
    return '<m:r><m:t xml:space="preserve">%s</m:t></m:r>' % _esc(s)


_OPS = {0x2211: "∑", 0x220F: "∏", 0x222B: "∫", 0x222E: "∮", 0x222C: "∬", 0x222D: "∭"}


def _slots(children):
    return [c for c in children if c[0] == "LINE"]


def _seq(items):
    atoms = []
    for n in items:
        k = n[0]
        if k == "CHAR":
            if n[3]:
                raise Unsupported("embellished character")
            ch = n[2]
            if ch < 0x20 or 0xD800 <= ch < 0xE000 or ch in (0xA0, 0x2002, 0x2003, 0x2009, 0x200A):
                continue
            atoms.append(["c", chr(ch), n[1]])
        elif k == "TMPL":
            _template(n, atoms)
        elif k == "PILE":
            rows = "".join("<m:e>%s</m:e>" % _seq(x[1]) for x in n[1] if x[0] == "LINE")
            atoms.append(["x", "<m:eqArr>%s</m:eqArr>" % rows])
        elif k == "MATRIX":
            r, c = n[1], n[2]
            cells = [_seq(x[1]) for x in n[3] if x[0] == "LINE"]
            if len(cells) != r * c:
                raise Unsupported("matrix size")
            rows = "".join("<m:mr>%s</m:mr>" % "".join("<m:e>%s</m:e>" % cells[i * c + j] for j in range(c)) for i in range(r))
            atoms.append(["x", "<m:m>%s</m:m>" % rows])
        elif k == "LINE":
            atoms.append(["x", _seq(n[1])])
    return _emit(atoms)


_KEEP = set("=+\u2212-")
_DROP_NEXT = set("|!")
_DROP_PREV = set("|")


def _is(atom, group):
    return atom is not None and atom[0] == "c" and atom[1] in group


def _drop_cmd(atom):
    from ..omml import UNI
    return (atom is not None and atom[0] == "c" and len(atom[1]) == 1 and UNI.get(atom[1], "").startswith("\\")
            and not atom[1].isalpha() and atom[1] not in "\u2212")


def _spaces(atoms):
    out = []
    n = len(atoms)
    for i, a in enumerate(atoms):
        if a[0] == "c" and a[1] == " ":
            prev = out[-1] if out else None
            nxt = None
            for k in range(i + 1, n):
                if not (atoms[k][0] == "c" and atoms[k][1] == " "):
                    nxt = atoms[k]
                    break
            if prev is not None and prev[0] == "c" and prev[1] == " ":
                continue
            drop = _is(prev, _DROP_PREV) or _is(nxt, _DROP_NEXT) or _drop_cmd(prev) or _drop_cmd(nxt)
            keep = _is(prev, _KEEP) or _is(nxt, _KEEP)
            if drop or not keep:
                continue
        out.append(a)
    return out


def _emit(atoms):
    atoms = _spaces(atoms)
    out = []
    i = 0
    n = len(atoms)
    while i < n:
        a = atoms[i]
        if a[0] == "x":
            out.append(a[1])
            i += 1
            continue
        j = i + 1
        if a[1].isalpha():
            while j < n and atoms[j][0] == "c" and atoms[j][1].isalpha() and (len(atoms[j]) < 3 or len(a) < 3 or atoms[j][2] == a[2]):
                j += 1
        elif a[1].isdigit():
            while j < n and atoms[j][0] == "c" and atoms[j][1].isdigit():
                j += 1
        out.append(_t("".join(x[1] for x in atoms[i:j])))
        i = j
    return "".join(out)


def _script_base(atoms):
    if not atoms:
        return ""
    last = atoms[-1]
    if last[0] == "c" and last[1] == ")":
        depth = 0
        for k in range(len(atoms) - 1, -1, -1):
            if atoms[k][0] == "c" and atoms[k][1] == ")":
                depth += 1
            elif atoms[k][0] == "c" and atoms[k][1] == "(":
                depth -= 1
                if depth == 0:
                    grp = atoms[k:]
                    del atoms[k:]
                    return _emit(grp)
        raise Unsupported("unbalanced brackets before a script")
    if last[0] == "x":
        atoms.pop()
        return last[1]
    k = len(atoms)
    if last[1].isalpha():
        while k > 0 and atoms[k - 1][0] == "c" and atoms[k - 1][1].isalpha() and (len(last) < 3 or len(atoms[k - 1]) < 3 or atoms[k - 1][2] == last[2]):
            k -= 1
    elif last[1].isdigit():
        while k > 0 and atoms[k - 1][0] == "c" and atoms[k - 1][1].isdigit():
            k -= 1
    else:
        k -= 1
    run = "".join(x[1] for x in atoms[k:])
    del atoms[k:]
    return _t(run)


def _template(n, atoms):
    sel, var, ch = n[1], n[2], n[3]
    slots = _slots(ch)
    chars = [c for c in ch if c[0] == "CHAR"]

    def s(i):
        return _seq(slots[i][1]) if i < len(slots) else ""
    if sel == 14:
        atoms.append(["x", "<m:f><m:num>%s</m:num><m:den>%s</m:den></m:f>" % (s(0), s(1))])
    elif sel == 15:
        sub, sup = s(0), s(1)
        base = _script_base(atoms)
        if sub and sup:
            atoms.append(["x", "<m:sSubSup><m:e>%s</m:e><m:sub>%s</m:sub><m:sup>%s</m:sup></m:sSubSup>" % (base, sub, sup)])
        elif sub:
            atoms.append(["x", "<m:sSub><m:e>%s</m:e><m:sub>%s</m:sub></m:sSub>" % (base, sub)])
        elif sup:
            atoms.append(["x", "<m:sSup><m:e>%s</m:e><m:sup>%s</m:sup></m:sSup>" % (base, sup)])
        else:
            atoms.append(["x", base])
    elif sel == 13:
        deg = s(1) if var else ""
        atoms.append(["x", "<m:rad><m:radPr><m:degHide m:val=\"%d\"/></m:radPr><m:deg>%s</m:deg><m:e>%s</m:e></m:rad>" % (0 if deg else 1, deg, s(0))])
    elif sel in (16, 17):
        atoms.append(["x", "<m:bar><m:barPr><m:pos m:val=\"%s\"/></m:barPr><m:e>%s</m:e></m:bar>" % ("bot" if sel == 16 else "top", s(0))])
    elif sel in (24, 25, 26, 27, 28, 29, 30, 31, 32) and chars and chars[-1][2] in _OPS:
        op = _OPS[chars[-1][2]]
        sub, sup = s(1), s(2)
        atoms.append(["x", "<m:nary><m:naryPr><m:chr m:val=\"%s\"/></m:naryPr><m:sub>%s</m:sub><m:sup>%s</m:sup><m:e>%s</m:e></m:nary>" % (op, sub, sup, s(0))])
    elif sel in (0, 1, 2, 3, 4, 5, 6, 7, 8, 9) and slots:
        bc = [chr(c[2]) for c in chars]
        beg = bc[0] if bc else ""
        end = bc[1] if len(bc) > 1 else ""
        if sel in (1,) and not bc:
            beg, end = "(", ")"
        atoms.append(["x", "<m:d><m:dPr><m:begChr m:val=\"%s\"/><m:endChr m:val=\"%s\"/></m:dPr><m:e>%s</m:e></m:d>" % (_esc(beg), _esc(end), s(0))])
    elif sel == 47 and slots:
        atoms.append(["x", "<m:acc><m:accPr><m:chr m:val=\"⃗\"/></m:accPr><m:e>%s</m:e></m:acc>" % s(0)])
    else:
        raise Unsupported("MTEF template %d.%d" % (sel, var))


def to_omml(stream):
    tree = parse(stream)
    lines = [x for x in tree if x[0] == "LINE"]
    if not lines:
        raise Unsupported("empty equation")
    body = "".join(_seq(x[1]) for x in lines)
    return "<m:oMath>%s</m:oMath>" % body
