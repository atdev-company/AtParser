"""Converts RTF math to LaTeX."""
import re
from lxml import etree
from .omml import omml_to_latex

M = "http://schemas.openxmlformats.org/officeDocument/2006/math"
VALPROPS = {"chr", "begChr", "endChr", "sepChr", "type", "degHide", "limLoc", "subHide", "supHide", "pos", "vertJc",
            "grow", "noBar", "opEmu", "diff", "aln", "brk", "sty", "scr", "lit", "nor"}
TOK = re.compile(rb"\\u(-?\d+) ?|\\'([0-9a-fA-F]{2})|\\([a-zA-Z]+)(-?\d+)? ?|\\(.)|([{}])|([^\\{}\r\n]+)|[\r\n]+")


CHARSET_CP = {161: "cp1253", 162: "cp1254", 163: "cp1258", 177: "cp1255", 178: "cp1256", 186: "cp1257", 204: "cp1251",
              238: "cp1250", 222: "cp874", 128: "cp932", 129: "cp949", 134: "cp936", 136: "cp950"}
FONTCS = re.compile(rb"\\f(\d+)[^{};]*?\\fcharset(\d+)")


def _font_cps(data):
    return {int(a): CHARSET_CP[int(b)] for a, b in FONTCS.findall(data[:200000]) if int(b) in CHARSET_CP}


def _parse(data, i, fcp=None, cur=None):
    kids, name, j, uskip = [], None, i + 1, 0
    while j < len(data):
        m = TOK.match(data, j)
        if not m:
            j += 1
            continue
        j = m.end()
        u, hx, w, num, sym, br, txt = m.groups()
        if br == b"{":
            sub, j = _parse(data, m.start(), fcp, cur)
            kids.append(sub)
        elif br == b"}":
            return (name, kids), j
        elif u is not None:
            kids.append(chr(int(u) % 65536)); uskip = 1
        elif hx is not None:
            if uskip:
                uskip -= 1
            else:
                b = bytes([int(hx, 16)])
                try:
                    kids.append(b.decode((fcp or {}).get(cur, "cp1252")))
                except (UnicodeDecodeError, LookupError):
                    kids.append(b.decode("latin-1"))
        elif w is not None:
            w = w.decode()
            if w == "f" and num is not None:
                cur = int(num)
            if name is None:
                name = w
            elif w == "mnor":
                pass
        elif sym is not None:
            if sym == b"*":
                continue
            kids.append(sym.decode("latin-1"))
        elif txt is not None:
            t = txt.decode("latin-1")
            if uskip:
                t, uskip = t[1:], 0
            kids.append(t)
    return (name, kids), j


def _xml(node, parent):
    name, kids = node
    if name in ("mmathPict",):
        return
    if not name or not name.startswith("m"):
        txt = "".join(k for k in kids if isinstance(k, str)).strip()
        if txt and parent.tag != "{%s}root" % M and parent.tag.split("}")[1] not in ("r", "t"):
            etree.SubElement(etree.SubElement(parent, "{%s}r" % M), "{%s}t" % M).text = txt
        for k in kids:
            if isinstance(k, tuple):
                _xml(k, parent)
        return
    tag = name[1].lower() + name[2:] if len(name) > 1 else name
    if tag in VALPROPS:
        etree.SubElement(parent, "{%s}%s" % (M, tag), {"{%s}val" % M: "".join(k for k in kids if isinstance(k, str))})
        return
    el = etree.SubElement(parent, "{%s}%s" % (M, tag))
    text = "".join(k for k in kids if isinstance(k, str))
    if tag == "r":
        etree.SubElement(el, "{%s}t" % M).text = text
    for k in kids:
        if isinstance(k, tuple):
            _xml(k, el)


def mmath_to_latex(group_bytes, fcp=None):
    node, _ = _parse(group_bytes, 0, fcp)
    root = etree.Element("{%s}root" % M)
    for k in node[1]:
        if isinstance(k, tuple) and k[0] in ("moMath", "moMathPara"):
            _xml(k, root)
    return " ".join(omml_to_latex(x) for x in root).strip()


def replace_mmath(data):
    out, eqs, i = [], [], 0
    fcp = _font_cps(data)
    while True:
        k = data.find(b"{\\mmath", i)
        if k < 0 or data[k + 7:k + 8].isalpha():
            if k < 0:
                out.append(data[i:])
                break
            out.append(data[i:k + 7]); i = k + 7
            continue
        _, end = _parse(data, k, fcp)
        try:
            eqs.append(mmath_to_latex(data[k:end], fcp))
        except Exception:  # noqa: BLE001
            eqs.append("")
        out.append(data[i:k] + b"{\\*\\atparsereq%d}" % (len(eqs) - 1))
        i = end
    return b"".join(out), eqs
