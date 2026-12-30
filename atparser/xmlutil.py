"""Shared XML helpers."""
import posixpath

from lxml import etree

from . import _nat as _NAT

PARSER = etree.XMLParser(resolve_entities=False, no_network=True, huge_tree=True, recover=True)


_LN = {}


def _lname(t):
    r = t.rsplit("}", 1)[-1] if isinstance(t, str) else ""
    _LN[t] = r
    return r


def ln(el):
    try:
        return _LN[el.tag]
    except KeyError:
        return _lname(el.tag)


def child(el, name):
    if el is None:
        return None
    for c in el:
        try:
            r = _LN[c.tag]
        except KeyError:
            r = _lname(c.tag)
        if r == name:
            return c
    return None


def children(el, name=None):
    if el is None:
        return
    for c in el:
        if name is None:
            yield c
            continue
        try:
            r = _LN[c.tag]
        except KeyError:
            r = _lname(c.tag)
        if r == name:
            yield c


def adict(el):
    d = {}
    for k, v in el.attrib.items():
        try:
            r = _LN[k]
        except KeyError:
            r = _lname(k)
        if r not in d:
            d[r] = v
    return d


def attr(el, name, default=None):
    if el is None:
        return default
    for k in el.keys():
        try:
            r = _LN[k]
        except KeyError:
            r = _lname(k)
        if r == name:
            return el.get(k)
    return default


R_NS = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"


def rid(el, name="id"):
    if el is None:
        return None
    v = el.get("{%s}%s" % (R_NS, name))
    if v is None:
        for k, val in el.attrib.items():
            if k.startswith("{") and k.endswith("}" + name) and "relationships" in k:
                return val
    return v


_DTAG = {}


def desc(el, name):
    if el is None:
        return None
    t = _DTAG.get(name)
    if t is None:
        t = _DTAG[name] = ("{*}" + name) if name and "}" not in name and "{" not in name and "*" not in name else False
    if t:
        return next(el.iter(t), None)
    for c in el.iter():
        if ln(c) == name:
            return c
    return None


def parse_xml(data):
    if data is None:
        return None
    try:
        return etree.fromstring(data, PARSER)
    except (etree.XMLSyntaxError, ValueError):
        return None


def _rels(z, part):
    d, f = posixpath.split(part)
    rp = posixpath.join(d, "_rels", f + ".rels")
    out = {}
    if rp not in z.namelist():
        return out
    root = parse_xml(z.read(rp))
    if root is None:
        return out
    for r in root:
        tgt = r.get("Target", "")
        ext = r.get("TargetMode") == "External"
        if not ext:
            tgt = posixpath.normpath(posixpath.join(d, tgt)) if not tgt.startswith("/") else tgt.lstrip("/")
        out[r.get("Id")] = (tgt, r.get("Type", "").rsplit("/", 1)[-1], ext)
    return out


def rels(z, part):
    sh = getattr(z, "_share", None)
    if sh is None:
        return _rels(z, part)
    m = sh["rels"]
    r = m.get(part)
    if r is None:
        n = len(z._events)
        r = _rels(z, part)
        if len(z._events) != n:
            return r
        m[part] = r
    return dict(r)


if _NAT.engine is not None and "xml" not in _NAT.OFF:
    try:
        child, attr, ln, adict = _NAT.engine.bind_xmlutil(child, attr, ln, adict)
    except Exception:  # noqa: BLE001
        pass
