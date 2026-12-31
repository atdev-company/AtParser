"""Extracts document metadata according to the container and metadata standards."""
import copy
import datetime as _dt
import io
import os
import re
import struct
import unicodedata
import zipfile
from contextvars import ContextVar
from . import zipsalv
from . import fcache as _fc
from . import _nat as _NAT
import re as _re_hoist
_rx1 = _re_hoist.compile('[\\x00-\\x08\\x0b\\x0c\\x0e-\\x1f\\x7f]')
_rx2 = _re_hoist.compile('\\s*[,;\\uff0c\\uff1b\\u3001\\n\\r]+\\s*')
_rx3 = _re_hoist.compile('\\s*[;\\uff1b\\n\\r]+\\s*')
_rx4 = _re_hoist.compile('^(\\d{4})(?:-(\\d{1,2})(?:-(\\d{1,2})(?:[T ](\\d{1,2}):(\\d{2})(?::(\\d{2})(?:[.,](\\d+))?)?)?)?)?\\s*(Z|[+-]\\d{2}(?::?\\d{2})?)?$', 2)
_rx5 = _re_hoist.compile("^(?:D:)?(\\d{4})(\\d{2})?(\\d{2})?(\\d{2})?(\\d{2})?(\\d{2})?\\s*(Z|[+-]\\d{2}'?(?:\\d{2}'?)?)?", 2)
_rx6 = _re_hoist.compile('^(\\d{4}):(\\d{2}):(\\d{2})[ T](\\d{2}):(\\d{2})(?::(\\d{2}))?(?:\\.\\d+)?\\s*(Z|[+-]\\d{2}:?\\d{2})?$')
_rx7 = _re_hoist.compile('^(\\d{4})\\s*[./년]\\s*(\\d{1,2})\\s*[./월]\\s*(\\d{1,2})\\s*[.일]?$')
_rx8 = _re_hoist.compile('^\\d{8,14}')
_rx9 = _re_hoist.compile('sheet|워크시트|表|feuille|blatt|hoja', 2)
_rx10 = _re_hoist.compile('^-?P(?:(\\d+)D)?T?(?:(\\d+)H)?(?:(\\d+)M)?(?:([\\d.]+)S)?$')
_rx11 = _re_hoist.compile('^(.*?)\\s*<[^<>]*>$')
_rx12 = _re_hoist.compile('^\\s*<\\?xml[^>]*\\?>')
_rx13 = _re_hoist.compile('^(dc|dcterms|og|article|citation_)[.:_]')
_rx14 = _re_hoist.compile('^---\\s*\\n(.*?)\\n(?:---|\\.\\.\\.)\\s*(\\n|$)', 16)
_rx15 = _re_hoist.compile('^([A-Za-z_][\\w\\-]*)\\s*:\\s*(.*)$')
_rx16 = _re_hoist.compile('^\\s*-\\s+(.*)$')
_rx17 = _re_hoist.compile('^(#{1,6})\\s+(.*?)\\s*#*\\s*$')
_rx18 = _re_hoist.compile('^(\\s*)(?:[-*+\\u2022]|\\d{1,4}[.)]|[a-zA-Z][.)]|\\(\\d{1,3}\\))\\s+\\S')
_rx19 = _re_hoist.compile('^\\s*\\|?\\s*:?-{3,}:?\\s*(\\|\\s*:?-{3,}:?\\s*)+\\|?\\s*$')
_rx20 = _re_hoist.compile('<!--.*?-->', 16)
_rx21 = _re_hoist.compile('<[^>]+>')
_rx22 = _re_hoist.compile('<table\\b')
_rx23 = _re_hoist.compile('<img\\b')
_rx24 = _re_hoist.compile('!\\[[^\\]]*\\]\\(')
_rx25 = _re_hoist.compile('<figure\\b')
_rx26 = _re_hoist.compile('\\s+')
_rx27 = _re_hoist.compile('<[^>]+>|\\]\\([^)]*\\)')
_rx28 = _re_hoist.compile('[\\s:\\.\\-–—·]+$')
_rx29 = _re_hoist.compile('^OOXMLCoreProperty(\\w+)$')
_rx30 = _re_hoist.compile('ppt/slides/slide\\d+\\.xml$')
_rx31 = _re_hoist.compile('[\ud800-\udfff]')

SCHEMA = "atparser.metadata/2"
STR_FIELDS = ("title", "subject", "description", "language", "last_modified_by", "category", "revision",
              "content_status", "identifier", "publisher", "rights", "template", "application", "producer", "company",
              "manager")
DATE_FIELDS = ("created", "modified", "printed")
RAW_CAP = 2000

STANDARDS = {
    "docx": "ooxml", "docm": "ooxml", "dotx": "ooxml", "xlsx": "ooxml", "xlsm": "ooxml", "pptx": "ooxml",
    "pptm": "ooxml", "odt": "odf", "ods": "odf", "odp": "odf", "ott": "odf", "ots": "odf", "otp": "odf",
    "doc": "ole2", "xls": "ole2", "ppt": "ole2", "hwp": "ole2", "hwpx": "hwpx", "rtf": "rtf", "pdf": "pdf",
    "epub": "epub", "eml": "mail", "msg": "mail", "html": "html", "htm": "html", "xhtml": "html",
    "png": "image", "jpg": "image", "jpeg": "image", "tif": "image", "tiff": "image", "gif": "image", "bmp": "image",
    "webp": "image", "csv": "text", "tsv": "text", "txt": "text", "md": "text",
}


_CTRL = _rx1


def clean(v):
    if v is None:
        return None
    if isinstance(v, bytes):
        v = _bytes_text(v)
    if not isinstance(v, str):
        v = str(v)
    v = v.split("\x00", 1)[0] if "\x00" in v.strip("\x00") else v.strip("\x00")
    if _SURR.search(v):
        v = v.encode("utf-16-le", "surrogatepass").decode("utf-16-le", "replace")
    v = _CTRL.sub(" ", v).strip()
    return v or None


def _bytes_text(b):
    if b.startswith((b"\xff\xfe", b"\xfe\xff")):
        return b.decode("utf-16", "replace")
    for enc in ("utf-8", "cp949"):
        try:
            return b.decode(enc)
        except UnicodeDecodeError:
            pass
    return b.decode("latin-1")


KW_SEP = _rx2
AUTHOR_SEP = _rx3


def split_list(v, sep=KW_SEP):
    if v is None:
        return []
    items = v if isinstance(v, (list, tuple)) else [v]
    out = []
    for it in items:
        it = clean(it)
        if not it:
            continue
        for p in sep.split(it):
            p = clean(p)
            if p and p not in out:
                out.append(p)
    return out


_ISO = _rx4
_PDFD = _rx5
_EXIFD = _rx6


def _tz(s):
    if not s:
        return None
    if s.upper() == "Z":
        return _dt.timezone.utc
    s = s.replace("'", "").replace(":", "")
    sign = -1 if s[0] == "-" else 1
    hh = int(s[1:3])
    mm = int(s[3:5]) if len(s) >= 5 else 0
    if hh > 14 or mm > 59:
        return None
    return _dt.timezone(sign * _dt.timedelta(hours=hh, minutes=mm))


def _fmt_dt(d):
    d = d.replace(microsecond=0)
    if d.year < 1602 or d.year > 9000:
        return None
    s = d.strftime("%Y-%m-%dT%H:%M:%S")
    off = d.utcoffset()
    if off is None:
        return s
    if off == _dt.timedelta(0):
        return s + "Z"
    tot = int(off.total_seconds() // 60)
    sign = "+" if tot >= 0 else "-"
    tot = abs(tot)
    return "%s%s%02d:%02d" % (s, sign, tot // 60, tot % 60)


def _mk(y, mo, d, h, mi, s, tz):
    try:
        return _dt.datetime(y, mo, d, h, mi, s, tzinfo=tz)
    except (ValueError, OverflowError):
        return None


def norm_date(v):
    if v is None:
        return None
    if isinstance(v, _dt.datetime):
        return _fmt_dt(v)
    if isinstance(v, _dt.date):
        return v.isoformat() if v.year > 1601 else None
    s = clean(v)
    if not s:
        return None
    m = _ISO.match(s)
    if m:
        y, mo, d, h, mi, sec, _frac, tz = m.groups()
        y = int(y)
        if y < 1602:
            return None
        if mo is None:
            return "%04d" % y
        if not 1 <= int(mo) <= 12:
            return None
        if d is None:
            return "%04d-%02d" % (y, int(mo))
        if h is None:
            try:
                return _dt.date(y, int(mo), int(d)).isoformat()
            except ValueError:
                return None
        dd = _mk(y, int(mo), int(d), int(h), int(mi), int(sec or 0), _tz(tz))
        return _fmt_dt(dd) if dd else None
    m = _rx7.match(s)
    if m:
        try:
            return _dt.date(int(m.group(1)), int(m.group(2)), int(m.group(3))).isoformat()
        except ValueError:
            return None
    m = _EXIFD.match(s)
    if m:
        y, mo, d, h, mi, sec, tz = m.groups()
        dd = _mk(int(y), int(mo), int(d), int(h), int(mi), int(sec or 0), _tz(tz))
        return _fmt_dt(dd) if dd else None
    m = _PDFD.match(s)
    if m and (s.startswith("D:") or _rx8.match(s)):
        y, mo, d, h, mi, sec, tz = m.groups()
        if mo is None:
            return "%s" % y if int(y) > 1601 else None
        if d is None:
            return "%s-%s" % (y, mo) if 1 <= int(mo) <= 12 else None
        dd = _mk(int(y), int(mo), int(d), int(h or 0), int(mi or 0), int(sec or 0), _tz(tz))
        if dd is None:
            return None
        if h is None:
            return dd.date().isoformat()
        return _fmt_dt(dd)
    try:
        import email.utils
        dd = email.utils.parsedate_to_datetime(s)
        if dd is not None:
            return _fmt_dt(dd)
    except (TypeError, ValueError, IndexError):
        pass
    return None


def _filetime(v):
    if not v or v < 10 ** 14:
        return None
    try:
        return _dt.datetime(1601, 1, 1, tzinfo=_dt.timezone.utc) + _dt.timedelta(microseconds=v // 10)
    except OverflowError:
        return None


def _int(v):
    try:
        if v is None or (isinstance(v, str) and not v.strip()):
            return None
        return int(float(str(v).strip()))
    except (ValueError, TypeError):
        return None


def _typed(value, vtype):
    t = (vtype or "").lower()
    s = value if not isinstance(value, str) else value.strip()
    try:
        if t in ("bool", "boolean"):
            return str(s).strip().lower() in ("true", "1", "-1", "yes")
        if t in ("i1", "i2", "i4", "i8", "int", "ui1", "ui2", "ui4", "ui8", "uint", "integer"):
            return int(s)
        if t in ("r4", "r8", "decimal", "float", "double", "number", "percentage", "currency", "cy"):
            f = float(s)
            return int(f) if f.is_integer() and t not in ("r4", "r8", "float", "double") else f
        if t in ("filetime", "date", "datetime", "time"):
            return norm_date(s) or clean(s)
    except (ValueError, TypeError):
        pass
    return clean(s) if isinstance(s, str) else s


def _xml(data):
    if not data:
        return None
    try:
        from lxml import etree
        p = etree.XMLParser(recover=True, resolve_entities=False, no_network=True, huge_tree=True)
        return etree.fromstring(data, p)
    except ImportError:
        import xml.etree.ElementTree as ET
        try:
            return ET.fromstring(data)
        except ET.ParseError:
            return None
    except Exception:  # noqa: BLE001
        return None


def ln(el):
    t = el.tag if isinstance(el.tag, str) else ""
    return t.rsplit("}", 1)[-1].split(":")[-1]


def _attr(el, name):
    for k, v in el.attrib.items():
        if k.rsplit("}", 1)[-1] == name:
            return v
    return None


def _text(el):
    return clean("".join(el.itertext())) if el is not None else None


class Meta:
    def __init__(self):
        self.d = {f: None for f in STR_FIELDS + DATE_FIELDS}
        self.d.update(authors=[], keywords=[], page_count=None, slide_count=None, sheet_count=None, sheet_names=None,
                      stated={}, custom={}, raw={}, standards=[], errors=[], email=None, image=None, text=None)

    def put(self, field, value, force=False):
        if field in DATE_FIELDS:
            value = norm_date(value)
        elif field in ("authors", "keywords"):
            lst = split_list(value, AUTHOR_SEP if field == "authors" else KW_SEP) if not isinstance(value, list) \
                else [x for x in (clean(v) for v in value) if x]
            if lst and (force or not self.d[field]):
                self.d[field] = list(dict.fromkeys(lst))
            return
        elif field in ("page_count", "slide_count", "sheet_count"):
            value = _int(value)
            if value is not None and (value < 0 or (value == 0 and not force)):
                value = None
        else:
            value = clean(value)
        if value is not None and (force or self.d.get(field) is None):
            self.d[field] = value

    def stat(self, key, value):
        v = _int(value)
        if v is not None and v >= 0 and key not in self.d["stated"]:
            self.d["stated"][key] = v

    def raw(self, std, key, value):
        if value is None:
            return
        if isinstance(value, (bytes, bytearray)):
            value = "<%d bytes>" % len(value)
        elif isinstance(value, (_dt.datetime, _dt.date)):
            value = value.isoformat()
        elif not isinstance(value, (int, float, bool, str)):
            value = str(value)
        if isinstance(value, str) and len(value) > RAW_CAP:
            value = value[:RAW_CAP] + "..."
        self.d["raw"].setdefault(std, {})[key] = value

    def custom(self, name, value):
        name = clean(name)
        if isinstance(value, (_dt.datetime, _dt.date)):
            value = norm_date(value)
        elif isinstance(value, str):
            value = clean(value)
        elif isinstance(value, (list, tuple)):
            value = [x for x in (clean(v) if isinstance(v, (str, bytes)) else v for v in value)
                     if x is not None and not isinstance(x, (bytes, bytearray, tuple))]
        elif isinstance(value, (bytes, bytearray, tuple)):
            return
        if name is None or value is None or value == []:
            return
        self.d["custom"].setdefault(name, value)

    def std(self, name):
        if name not in self.d["standards"]:
            self.d["standards"].append(name)


def _guard(m, std, fn, *a):
    try:
        fn(m, *a)
    except Exception as e:  # noqa: BLE001
        m.d["errors"].append("%s: %s: %s" % (std, type(e).__name__, str(e)[:200]))


REL_CORE = "core-properties"
REL_APP = "extended-properties"
REL_CUSTOM = "custom-properties"


def _opc_parts(z):
    names = set(z.namelist())
    found = {}
    rels = _xml(z.read("_rels/.rels")) if "_rels/.rels" in names else None
    if rels is not None:
        for r in rels.iter():
            if ln(r) != "Relationship":
                continue
            t = (r.get("Type") or "").rsplit("/", 1)[-1]
            tgt = (r.get("Target") or "").lstrip("/")
            if tgt in names:
                found.setdefault(t, tgt)
    for t, dflt in ((REL_CORE, "docProps/core.xml"), (REL_APP, "docProps/app.xml"),
                    (REL_CUSTOM, "docProps/custom.xml")):
        if t not in found and dflt in names:
            found[t] = dflt
    return found


def ooxml(m, path, fmt):
    z = zipsalv.open_zip(path)
    parts = _opc_parts(z)
    if REL_CORE in parts:
        _guard(m, "ooxml-core", _ooxml_core, z, parts[REL_CORE])
    if REL_APP in parts:
        _guard(m, "ooxml-app", _ooxml_app, z, parts[REL_APP], fmt)
    if REL_CUSTOM in parts:
        _guard(m, "ooxml-custom", _ooxml_custom, z, parts[REL_CUSTOM])
    _guard(m, "ooxml-structure", _ooxml_struct, z, fmt)


CORE_MAP = {"title": "title", "subject": "subject", "creator": "authors", "keywords": "keywords",
            "description": "description", "lastModifiedBy": "last_modified_by", "revision": "revision",
            "created": "created", "modified": "modified", "lastPrinted": "printed", "category": "category",
            "contentStatus": "content_status", "language": "language", "identifier": "identifier"}


def _ooxml_core(m, z, name):
    root = _xml(z.read(name))
    if root is None:
        return
    m.std("ooxml-core")
    for el in root:
        k = ln(el)
        if k == "keywords" and len(el):
            v = [x.text for x in el.iter() if ln(x) == "value" and x.text] or _text(el)
        else:
            v = _text(el)
        m.raw("ooxml-core", k, v if not isinstance(v, list) else "; ".join(v))
        if k in CORE_MAP:
            m.put(CORE_MAP[k], v)
        elif k == "version":
            m.put("revision", v)


APP_STAT = {"Pages": "pages", "Words": "words", "Characters": "characters",
            "CharactersWithSpaces": "characters_with_spaces", "Lines": "lines", "Paragraphs": "paragraphs",
            "Slides": "slides", "Notes": "notes", "HiddenSlides": "hidden_slides", "MMClips": "media_clips",
            "TotalTime": "edit_minutes"}


def _ooxml_app(m, z, name, fmt):
    root = _xml(z.read(name))
    if root is None:
        return
    m.std("ooxml-app")
    heading_pairs, titles = [], []
    for el in root:
        k = ln(el)
        if k == "HeadingPairs":
            vals = [x for x in el.iter() if ln(x) in ("lpstr", "lpwstr", "i4")]
            for i in range(0, len(vals) - 1, 2):
                heading_pairs.append((clean(vals[i].text), _int(vals[i + 1].text)))
            continue
        if k == "TitlesOfParts":
            titles = [clean(x.text) or "" for x in el.iter() if ln(x) in ("lpstr", "lpwstr")]
            continue
        v = _text(el)
        m.raw("ooxml-app", k, v)
        if k == "Application":
            m.put("application", v)
        elif k == "Company":
            m.put("company", v)
        elif k == "Manager":
            m.put("manager", v)
        elif k == "Template":
            m.put("template", v)
        elif k in APP_STAT:
            m.stat(APP_STAT[k], v)
        elif k == "AppVersion":
            pass
    if heading_pairs:
        m.raw("ooxml-app", "HeadingPairs", "; ".join("%s=%s" % p for p in heading_pairs))
        pos = 0
        for label, n in heading_pairs:
            n = n or 0
            if fmt.startswith("xls") and label and _rx9.search(label) \
                    and m.d["sheet_names"] is None:
                m.d["sheet_names"] = [t for t in titles[pos:pos + n]]
            pos += n
    if titles:
        m.raw("ooxml-app", "TitlesOfParts", "; ".join(titles))


def _vt_value(el):
    for v in el:
        t = ln(v)
        if t in ("vector", "array"):
            return [clean(x.text) for x in v if clean(x.text)], "list"
        return (v.text or ""), t
    return None, None


def _ooxml_custom(m, z, name):
    root = _xml(z.read(name))
    if root is None:
        return
    m.std("ooxml-custom")
    for p in root:
        if ln(p) != "property":
            continue
        n = p.get("name")
        val, t = _vt_value(p)
        if val is None:
            continue
        v = val if t == "list" else _typed(val, t)
        m.raw("ooxml-custom", n, v)
        m.custom(n, v)


def _ooxml_struct(m, z, fmt):
    names = set(z.namelist())
    if fmt.startswith("xls") and "xl/workbook.xml" in names:
        root = _xml(z.read("xl/workbook.xml"))
        if root is not None:
            sheets = [s.get("name") for s in root.iter() if ln(s) == "sheet"]
            sheets = [clean(s) or "" for s in sheets if s is not None]
            m.d["sheet_names"] = sheets
            m.put("sheet_count", len(sheets), force=True)
    if fmt.startswith("ppt") and "ppt/presentation.xml" in names:
        root = _xml(z.read("ppt/presentation.xml"))
        if root is not None:
            lst = next((e for e in root.iter() if ln(e) == "sldIdLst"), None)
            m.put("slide_count", sum(1 for s in lst if ln(s) == "sldId") if lst is not None else 0, force=True)
    st = m.d["stated"]
    if fmt.startswith("doc") and "pages" in st:
        m.put("page_count", st["pages"])
    if fmt.startswith("ppt") and m.d["slide_count"] is None and "slides" in st:
        m.put("slide_count", st["slides"])


ODF_STAT = {"page-count": "pages", "word-count": "words", "character-count": "characters",
            "non-whitespace-character-count": "characters_no_spaces", "paragraph-count": "paragraphs",
            "table-count": "tables", "image-count": "images", "object-count": "objects", "cell-count": "cells",
            "sentence-count": "sentences", "syllable-count": "syllables", "row-count": "rows",
            "draw-count": "drawings", "frame-count": "frames", "ole-object-count": "ole_objects"}


def _iso_duration_minutes(s):
    mm = _rx10.match(s or "")
    if not mm:
        return None
    d, h, mi, sec = (float(x) if x else 0 for x in mm.groups())
    return int(round(d * 1440 + h * 60 + mi + sec / 60))


def odf(m, path, fmt):
    z = zipsalv.open_zip(path)
    names = set(z.namelist())
    if "meta.xml" in names:
        _guard(m, "odf-meta", _odf_meta, z.read("meta.xml"))
    if "content.xml" in names:
        _guard(m, "odf-structure", _odf_struct, z, fmt)


def _odf_meta(m, data):
    root = _xml(data)
    if root is None:
        return
    meta = next((e for e in root.iter() if ln(e) == "meta"), None)
    if meta is None:
        return
    m.std("odf-meta")
    kws, initial, creator = [], None, None
    for el in meta:
        k = ln(el)
        v = _text(el)
        if k == "user-defined":
            n = _attr(el, "name")
            t = _attr(el, "value-type") or "string"
            val = _typed("".join(el.itertext()), t)
            m.raw("odf-meta", "user:" + str(n), val)
            m.custom(n, val)
            continue
        if k == "document-statistic":
            for ak, av in el.attrib.items():
                an = ak.rsplit("}", 1)[-1]
                m.raw("odf-meta", "stat:" + an, av)
                if an in ODF_STAT:
                    m.stat(ODF_STAT[an], av)
            continue
        if k == "template":
            v = _attr(el, "title") or _attr(el, "href")
            m.put("template", v)
            m.raw("odf-meta", k, v)
            continue
        m.raw("odf-meta", k if k != "keyword" else "keyword%d" % len(kws), v)
        if k == "title":
            m.put("title", v)
        elif k == "subject":
            m.put("subject", v)
        elif k == "description":
            m.put("description", v)
        elif k == "keyword":
            kws.append(v)
        elif k == "initial-creator":
            initial = v
        elif k == "creator":
            creator = v
        elif k == "creation-date":
            m.put("created", v)
        elif k == "date":
            m.put("modified", v)
        elif k == "print-date":
            m.put("printed", v)
        elif k == "language":
            m.put("language", v)
        elif k == "editing-cycles":
            m.put("revision", v)
        elif k == "generator":
            m.put("application", v)
        elif k == "editing-duration":
            mins = _iso_duration_minutes(v)
            if mins is not None:
                m.stat("edit_minutes", mins)
    m.put("keywords", split_list(kws))
    m.put("authors", initial)
    m.put("last_modified_by", creator)


_LNC = {}


class _OdfStructTarget:
    def __init__(self):
        self.stack = []
        self.tables, self.linked, self.pages = [], set(), 0

    def start(self, tag, attrib):
        t = _LNC.get(tag)
        if t is None:
            t = _LNC[tag] = tag.rsplit("}", 1)[-1]
        stack = self.stack
        stack.append(t)
        if t == "table":
            if len(stack) >= 2 and stack[-2] == "spreadsheet":
                nm = next((v for k, v in attrib.items() if k.endswith("}name")), None)
                self.tables.append(clean(nm) or "")
        elif t == "table-source":
            if len(stack) >= 3 and stack[-2] == "table" and stack[-3] == "spreadsheet":
                self.linked.add(len(self.tables) - 1)
        elif t == "page":
            if len(stack) >= 2 and stack[-2] == "presentation":
                self.pages += 1

    def end(self, tag):
        self.stack.pop()

    def data(self, d):
        pass

    def close(self):
        return None


class _NullTarget:
    def close(self):
        return None


_ODF_STRUCT_PARSER = None


def _odf_struct_lxml(data, full):
    global _ODF_STRUCT_PARSER
    try:
        from lxml import etree
        if _ODF_STRUCT_PARSER is None:
            _ODF_STRUCT_PARSER = etree.XMLParser(resolve_entities=False, no_network=True, huge_tree=True)
        root = etree.fromstring(data, _ODF_STRUCT_PARSER)
        tables, linked, pages = [], set(), 0
        if not full:
            return tables, linked, pages
        for el in root.iter("{*}table", "{*}table-source", "{*}page"):
            t = el.tag.rsplit("}", 1)[-1]
            pa = el.getparent()
            pn = pa.tag.rsplit("}", 1)[-1] if pa is not None and isinstance(pa.tag, str) else None
            if t == "table":
                if pn == "spreadsheet":
                    nm = next((v for k, v in el.attrib.items() if k.endswith("}name")), None)
                    tables.append(clean(nm) or "")
            elif t == "table-source":
                if pn == "table":
                    gp = pa.getparent()
                    if gp is not None and isinstance(gp.tag, str) and gp.tag.rsplit("}", 1)[-1] == "spreadsheet":
                        linked.add(len(tables) - 1)
            elif pn == "presentation":
                pages += 1
        return tables, linked, pages
    except Exception:  # noqa: BLE001
        return None


def _odf_struct(m, z, fmt):
    full = fmt in ("ods", "ots", "odp", "otp")
    got = None
    try:
        with z.open("content.xml") as f:
            data = f.read()
        got = _odf_struct_lxml(data, full)
    except Exception:  # noqa: BLE001
        got = None
    if got is None:
        from xml.etree.ElementTree import XMLParser
        tg = _OdfStructTarget() if full else _NullTarget()
        parser = XMLParser(target=tg)
        with z.open("content.xml") as f:
            while True:
                chunk = f.read(16 * 1024)
                if not chunk:
                    break
                parser.feed(chunk)
        parser.close()
        got = (getattr(tg, "tables", []), getattr(tg, "linked", set()), getattr(tg, "pages", 0))
    tables, linked, pages = got
    if fmt in ("ods", "ots"):
        if linked:
            m.raw("odf-structure", "linked_tables", len(linked))
        tables = [t for i, t in enumerate(tables) if i not in linked]
        m.d["sheet_names"] = tables
        m.put("sheet_count", len(tables), force=True)
    if fmt in ("odp", "otp"):
        m.put("slide_count", pages, force=True)
    st = m.d["stated"]
    if fmt in ("odt", "ott") and "pages" in st:
        m.put("page_count", st["pages"])


FMTID_SUMMARY = "f29f85e0-4ff9-1068-ab91-08002b27b3d9"
FMTID_DOCSUM = "d5cdd502-2e9c-101b-9397-08002b2cf9ae"
FMTID_USER = "d5cdd505-2e9c-101b-9397-08002b2cf9ae"
FMTID_HWP = "9fa2b660-1061-11d4-b4c6-006097c09d8c"
SUMMARY_IDS = {2: "title", 3: "subject", 4: "authors", 5: "keywords", 6: "description", 7: "template",
               8: "last_modified_by", 9: "revision", 11: "printed", 12: "created", 13: "modified", 18: "application"}
SUMMARY_STAT = {10: "edit_minutes", 14: "pages", 15: "words", 16: "characters"}
DOCSUM_IDS = {2: "category", 14: "manager", 15: "company", 27: "content_status", 28: "language"}
DOCSUM_STAT = {4: "bytes", 5: "lines", 6: "paragraphs", 7: "slides", 8: "notes", 9: "hidden_slides",
               10: "media_clips", 17: "characters_with_spaces"}
CODEPAGES = {1200: "utf-16-le", 1201: "utf-16-be", 65001: "utf-8", 949: "cp949", 932: "cp932", 936: "gbk",
             950: "big5", 10000: "mac_roman", 20127: "ascii", 28591: "latin-1", 51949: "euc_kr"}


def _guid(b):
    a, b2, c = struct.unpack_from("<IHH", b, 0)
    return "%08x-%04x-%04x-%s-%s" % (a, b2, c, b[8:10].hex(), b[10:16].hex())


def _cp_name(cp):
    if cp is None:
        return "cp1252"
    cp &= 0xFFFF
    return CODEPAGES.get(cp, "cp%d" % cp)


def _dec(b, cp):
    b = b.split(b"\x00", 1)[0] if cp not in ("utf-16-le", "utf-16-be") else b
    try:
        s = b.decode(cp, "strict")
    except (UnicodeDecodeError, LookupError):
        try:
            s = b.decode("utf-8")
        except UnicodeDecodeError:
            s = b.decode(cp if cp != "utf-8" else "cp1252", "replace") if _codec_ok(cp) else b.decode("latin-1")
    return s.split("\x00", 1)[0]


def _codec_ok(cp):
    import codecs
    try:
        codecs.lookup(cp)
        return True
    except LookupError:
        return False


def _pad4(n):
    return (n + 3) & ~3


def _ps_scalar(buf, p, end, cp, vt):
    if vt in (0x02, 0x12):
        return struct.unpack_from("<h" if vt == 0x02 else "<H", buf, p)[0], p + 4
    if vt == 0x0B:
        return struct.unpack_from("<h", buf, p)[0] != 0, p + 4
    if vt in (0x03, 0x16):
        return struct.unpack_from("<i", buf, p)[0], p + 4
    if vt in (0x13, 0x17):
        return struct.unpack_from("<I", buf, p)[0], p + 4
    if vt == 0x04:
        return struct.unpack_from("<f", buf, p)[0], p + 4
    if vt == 0x05:
        return struct.unpack_from("<d", buf, p)[0], p + 8
    if vt == 0x14:
        return struct.unpack_from("<q", buf, p)[0], p + 8
    if vt == 0x15:
        return struct.unpack_from("<Q", buf, p)[0], p + 8
    if vt == 0x06:
        return struct.unpack_from("<q", buf, p)[0] / 10000.0, p + 8
    if vt == 0x07:
        d = struct.unpack_from("<d", buf, p)[0]
        return _dt.datetime(1899, 12, 30) + _dt.timedelta(days=d), p + 8
    if vt == 0x40:
        return ("filetime", struct.unpack_from("<Q", buf, p)[0]), p + 8
    if vt == 0x1E:
        n = struct.unpack_from("<I", buf, p)[0]
        raw = buf[p + 4:min(p + 4 + n, end)]
        if cp == "utf-16-le":
            return raw.decode("utf-16-le", "replace").split("\x00", 1)[0], p + 4 + _pad4(n)
        return _dec(raw, cp), p + 4 + _pad4(n)
    if vt == 0x1F:
        n = struct.unpack_from("<I", buf, p)[0]
        raw = buf[p + 4:min(p + 4 + 2 * n, end)]
        return raw.decode("utf-16-le", "replace").split("\x00", 1)[0], p + 4 + _pad4(2 * n)
    if vt == 0x41:
        n = struct.unpack_from("<I", buf, p)[0]
        return bytes(buf[p + 4:min(p + 4 + n, end)]), p + 4 + _pad4(n)
    raise ValueError("vt 0x%x" % vt)


def _ps_value(buf, off, end, cp):
    vt = struct.unpack_from("<H", buf, off)[0]
    p = off + 4
    if vt & 0x1000:
        base = vt & 0x0FFF
        n = struct.unpack_from("<I", buf, p)[0]
        q, out = p + 4, []
        for _ in range(min(n, 4096)):
            if q + 4 > end:
                break
            try:
                if base == 0x0C:
                    ivt = struct.unpack_from("<H", buf, q)[0]
                    v, q = _ps_scalar(buf, q + 4, end, cp, ivt)
                else:
                    v, q = _ps_scalar(buf, q, end, cp, base)
            except ValueError:
                break
            out.append(v)
        return out
    try:
        return _ps_scalar(buf, p, end, cp, vt)[0]
    except ValueError:
        return None


def _ps_dictionary(buf, off, end, cp):
    n = struct.unpack_from("<I", buf, off)[0]
    q, out = off + 4, {}
    for _ in range(min(n, 4096)):
        if q + 8 > end:
            break
        pid, k = struct.unpack_from("<II", buf, q)
        q += 8
        if cp == "utf-16-le":
            name = buf[q:q + 2 * k].decode("utf-16-le", "replace").split("\x00", 1)[0]
            q += 2 * k
            q += (4 - (q - off) % 4) % 4
        else:
            name = _dec(buf[q:q + k], cp)
            q += k
        out[pid] = name
    return out


def parse_property_set(buf):
    if len(buf) < 48 or buf[:2] != b"\xfe\xff":
        return []
    nsec = struct.unpack_from("<I", buf, 24)[0]
    secs = []
    for i in range(min(nsec, 8)):
        fmtid = _guid(buf[28 + 20 * i:44 + 20 * i])
        so = struct.unpack_from("<I", buf, 44 + 20 * i)[0]
        if so + 8 > len(buf):
            continue
        size, nprop = struct.unpack_from("<II", buf, so)
        send = min(so + size, len(buf)) if size else len(buf)
        ents = []
        for j in range(min(nprop, 4096)):
            q = so + 8 + 8 * j
            if q + 8 > len(buf):
                break
            pid, poff = struct.unpack_from("<II", buf, q)
            ents.append((pid, so + poff))
        bounds = sorted(set(o for _, o in ents) | {send})
        cp = None
        for pid, o in ents:
            if pid == 1 and o + 6 <= len(buf):
                cp = _cp_name(struct.unpack_from("<H", buf, o + 4)[0])
        cp = cp or "cp1252"
        vals, dic = {}, {}
        for pid, o in ents:
            nxt = next((b for b in bounds if b > o), send)
            try:
                if pid == 0:
                    dic = _ps_dictionary(buf, o, nxt, cp)
                elif pid == 1:
                    continue
                elif pid & 0x80000000 and pid in (0x80000000, 0x80000003):
                    continue
                else:
                    vals[pid] = _ps_value(buf, o, nxt, cp)
            except (struct.error, ValueError, OverflowError):
                continue
        secs.append((fmtid, vals, dic))
    return secs


def _ole_val(v):
    if isinstance(v, tuple) and v and v[0] == "filetime":
        return _filetime(v[1])
    return v


def ole2(m, path, fmt):
    import olefile
    from . import _olememo
    ole = _olememo.take(path) or olefile.OleFileIO(path)
    try:
        streams = {"/".join(e): e for e in ole.listdir()}
        for name, std in (("\x05HwpSummaryInformation", "ole2-hwpsummary"), ("\x05SummaryInformation", "ole2-summary"),
                          ("\x05DocumentSummaryInformation", "ole2-docsummary")):
            if name in streams:
                _guard(m, std, _ole_stream, ole.openstream(streams[name]).read(), std)
        _guard(m, "ole2-structure", _ole_struct, ole, streams, fmt)
    finally:
        ole.close()


def _ole_stream(m, buf, std):
    secs = parse_property_set(buf)
    if not secs:
        return
    m.std(std)
    for fmtid, vals, dic in secs:
        if fmtid in (FMTID_SUMMARY, FMTID_HWP):
            for pid, v in sorted(vals.items()):
                v = _ole_val(v)
                m.raw(std, "pid%d" % pid, v)
                if pid in SUMMARY_IDS:
                    f = SUMMARY_IDS[pid]
                    if f == "revision" and fmtid == FMTID_HWP:
                        f = "application"
                    m.put(f, v)
                elif pid == 10 and isinstance(v, int):
                    m.stat("edit_minutes", v // 600000000)
                elif pid in SUMMARY_STAT:
                    m.stat(SUMMARY_STAT[pid], v)
        elif fmtid == FMTID_DOCSUM:
            for pid, v in sorted(vals.items()):
                v = _ole_val(v)
                m.raw(std, "pid%d" % pid, v if not isinstance(v, list) else "; ".join(map(str, v)))
                if pid in DOCSUM_IDS:
                    if pid == 28 and isinstance(v, int):
                        v = _LCID.get(v & 0xFFFF)
                    m.put(DOCSUM_IDS[pid], v)
                elif pid in DOCSUM_STAT:
                    m.stat(DOCSUM_STAT[pid], v)
                elif pid == 12 and isinstance(v, list):
                    m.d.setdefault("_headingpairs", v)
                elif pid == 13 and isinstance(v, list):
                    m.d.setdefault("_docparts", v)
        elif fmtid == FMTID_USER:
            for pid, v in sorted(vals.items()):
                v = _ole_val(v)
                n = dic.get(pid)
                if n is None:
                    continue
                if n in OLE_APP_CARRIERS or n.startswith("_PID_"):
                    m.raw(std, "app:" + n, v if not isinstance(v, (bytes, tuple)) else None)
                    continue
                if isinstance(v, _dt.datetime):
                    v = norm_date(v)
                elif isinstance(v, str):
                    v = clean(v)
                m.raw(std, "user:" + n, v)
                m.custom(n, v)


OLE_APP_CARRIERS = {"AppVersion", "PresentationFormat", "DocSecurity", "ScaleCrop", "LinksUpToDate", "SharedDoc",
                    "HyperlinksChanged", "TotalTime", "Template"}

_LCID = {0x0412: "ko-KR", 0x0409: "en-US", 0x0809: "en-GB", 0x0411: "ja-JP", 0x0804: "zh-CN", 0x0404: "zh-TW",
         0x0407: "de-DE", 0x040C: "fr-FR", 0x0C0A: "es-ES", 0x0410: "it-IT", 0x0419: "ru-RU", 0x0416: "pt-BR"}


def _ole_struct(m, ole, streams, fmt):
    st = m.d["stated"]
    hp, parts = m.d.pop("_headingpairs", None), m.d.pop("_docparts", None)
    if fmt == "xls":
        names = _biff_sheets(ole, streams)
        if names is None and hp and parts:
            pos = 0
            for i in range(0, len(hp) - 1, 2):
                n = _int(hp[i + 1]) or 0
                if isinstance(hp[i], str) and _rx9.search(hp[i]):
                    names = parts[pos:pos + n]
                pos += n
        if names is not None:
            m.d["sheet_names"] = names
            m.put("sheet_count", len(names), force=True)
    elif fmt == "ppt":
        n = _ppt_slides(ole, streams)
        if n is not None:
            m.raw("ole2-structure", "slide_persist_atoms", n)
            m.put("slide_count", n, force=True)
        elif "slides" in st:
            m.put("slide_count", st["slides"])
    elif fmt in ("doc", "hwp") and "pages" in st:
        m.put("page_count", st["pages"])


def _ppt_slides(ole, streams):
    if "PowerPoint Document" not in streams:
        return None
    data = ole.openstream(streams["PowerPoint Document"]).read()
    last, p = None, 0
    while p + 8 <= len(data):
        vi, rt, rl = struct.unpack_from("<HHI", data, p)
        if rt == 0x03E8 and (vi & 0xF) == 0xF:
            last = (p + 8, min(p + 8 + rl, len(data)))
        p += 8 + rl
    if last is None:
        return None
    q, end = last
    while q + 8 <= end:
        vi, rt, rl = struct.unpack_from("<HHI", data, q)
        if rt == 0x0FF0 and (vi >> 4) == 0:
            r, e2, n = q + 8, min(q + 8 + rl, end), 0
            while r + 8 <= e2:
                _, rt2, rl2 = struct.unpack_from("<HHI", data, r)
                n += rt2 == 0x03F3
                r += 8 + rl2
            return n
        q += 8 + rl
    return 0


def _biff_sheets(ole, streams):
    name = "Workbook" if "Workbook" in streams else ("Book" if "Book" in streams else None)
    if name is None:
        return None
    data = ole.openstream(name).read()
    out, p = [], 0
    while p + 4 <= len(data):
        rt, rl = struct.unpack_from("<HH", data, p)
        body = data[p + 4:p + 4 + rl]
        if rt == 0x0085 and len(body) >= 8:
            dt = body[5]
            cch, flags = body[6], body[7]
            if flags & 1:
                nm = body[8:8 + 2 * cch].decode("utf-16-le", "replace")
            else:
                nm = body[8:8 + cch].decode("latin-1")
            if dt == 0:
                out.append(nm)
        elif rt == 0x000A and out:
            break
        p += 4 + rl
    return out


HPF_MAP = {"creator": "authors", "subject": "subject", "description": "description", "lastsaveby": "last_modified_by",
           "createddate": "created", "modifieddate": "modified", "keyword": "keywords", "keywords": "keywords",
           "title": "title", "language": "language"}


def hwpx(m, path, fmt):
    z = zipsalv.open_zip(path)
    names = set(z.namelist())
    hpf = None
    if "META-INF/container.xml" in names:
        c = _xml(z.read("META-INF/container.xml"))
        for rf in (c.iter() if c is not None else []):
            if ln(rf) == "rootfile" and (_attr(rf, "full-path") or "").endswith(".hpf"):
                hpf = _attr(rf, "full-path")
                break
    if hpf not in names:
        hpf = "Contents/content.hpf" if "Contents/content.hpf" in names else next(
            (n for n in names if n.endswith(".hpf")), None)
    if hpf:
        _guard(m, "hwpx-opf", _hwpx_opf, z.read(hpf))
    if "version.xml" in names:
        _guard(m, "hwpx-version", _hwpx_version, z.read("version.xml"))


def _hwpx_opf(m, data):
    root = _xml(data)
    if root is None:
        return
    md = next((e for e in root.iter() if ln(e) == "metadata"), None)
    if md is None:
        return
    m.std("hwpx-opf")
    for el in md:
        k = ln(el)
        if k == "meta":
            n = (_attr(el, "name") or "").strip()
            v = _text(el)
            m.raw("hwpx-opf", "meta:" + n, v)
            f = HPF_MAP.get(n.lower())
            if f:
                m.put(f, v)
            elif n.lower() != "date" and v is not None:
                m.custom(n, v)
        else:
            v = _text(el)
            m.raw("hwpx-opf", k, v)
            if k in HPF_MAP:
                m.put(HPF_MAP[k], v)


def _hwpx_version(m, data):
    root = _xml(data)
    if root is None:
        return
    m.std("hwpx-version")
    app, ver = _attr(root, "application"), _attr(root, "appVersion")
    m.raw("hwpx-version", "application", app)
    m.raw("hwpx-version", "appVersion", ver)
    if app or ver:
        m.put("application", " ".join(x for x in (clean(app), clean(ver)) if x))


RTF_STR = {"title": "title", "subject": "subject", "author": "authors", "manager": "manager", "company": "company",
           "operator": "last_modified_by", "category": "category", "keywords": "keywords", "doccomm": "description",
           "comment": "_comment", "hlinkbase": "_hlinkbase"}
RTF_DATE = {"creatim": "created", "revtim": "modified", "printim": "printed", "buptim": "_backup"}
RTF_NUM = {"nofpages": "pages", "nofwords": "words", "nofchars": "characters", "nofcharsws": "characters_with_spaces",
           "edmins": "edit_minutes", "version": "_version", "vern": "_vern", "id": "_id"}
CHARSET_CP = {0: "cp1252", 128: "cp932", 129: "cp949", 130: "johab", 134: "gbk", 136: "big5", 161: "cp1253",
              162: "cp1254", 163: "cp1258", 177: "cp1255", 178: "cp1256", 186: "cp1257", 204: "cp1251", 222: "cp874",
              238: "cp1250", 77: "mac_roman"}
_RTF_TOK = re.compile(rb"\\([a-zA-Z]{1,32})(-?\d{1,10})? ?|\\'([0-9a-fA-F]{2})|\\(.)|([{}])|([^\\{}\r\n]+)|[\r\n]+",
                      re.S)


def _rtf_groups(data, start):
    depth, i, n = 0, start, len(data)
    while i < n:
        c = data[i]
        if c == 0x5C:
            i += 2
            continue
        if c == 0x7B:
            depth += 1
        elif c == 0x7D:
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return n


def _rtf_fonts(data, cp_default):
    fonts = {}
    m = re.search(rb"\{\\\*?\\?fonttbl", data[:200000])
    if not m:
        return fonts
    end = _rtf_groups(data, m.start())
    for fm in re.finditer(rb"\\f(\d+)[^;{}]*?\\fcharset(\d+)", data[m.start():end]):
        fonts[int(fm.group(1))] = CHARSET_CP.get(int(fm.group(2)), cp_default)
    return fonts


def _uc_top(grp, uc):
    """The \\ucN written directly in this group (not in its subgroups), else the inherited one."""
    depth = 0
    for mm in _RTF_TOK.finditer(grp):
        word, num, _, _, brace, _ = mm.groups()
        if brace is not None:
            depth += 1 if brace == b"{" else -1
        elif depth == 1 and word == b"uc" and num is not None:
            uc = int(num)
    return uc


def _rtf_text(chunk, cp, fonts, uc=1):
    out, pend, skip, cur, stack = [], b"", 0, cp, []
    def flush():
        nonlocal pend
        if pend:
            try:
                out.append(pend.decode(cur))
            except (UnicodeDecodeError, LookupError):
                out.append(pend.decode("cp1252", "replace"))
            pend = b""
    for mm in _RTF_TOK.finditer(chunk):
        word, num, hexb, sym, brace, txt = mm.groups()
        if hexb is not None:
            if skip:
                skip -= 1
                continue
            pend += bytes([int(hexb, 16)])
            continue
        if word is not None:
            w = word.decode()
            if w == "u" and num is not None:
                flush()
                n = int(num)
                out.append(chr(n + 65536 if n < 0 else n))
                skip = uc
            elif w == "uc" and num is not None:
                uc = int(num)
            elif w == "f" and num is not None:
                flush()
                cur = fonts.get(int(num), cp)
            elif w in ("par", "line"):
                flush()
                out.append("\n")
            elif w == "tab":
                flush()
                out.append("\t")
            continue
        flush()
        if brace is not None:
            skip = 0
            if brace == b"{":
                stack.append(uc)
            elif stack:
                uc = stack.pop()
        elif sym is not None:
            if skip:
                skip -= 1
                continue
            s = sym.decode("latin-1")
            out.append({"~": "\u00a0", "-": "", "_": "\u2011"}.get(s, s if s in "\\{}" else ""))
        elif txt is not None:
            t = txt.decode("latin-1")
            if skip:
                k = min(skip, len(t))
                t, skip = t[k:], skip - k
            out.append(txt[len(txt) - len(t):].decode(cur, "replace") if t else "")
    flush()
    return "".join(out)


def rtf(m, path, fmt):
    data = _fc.read(path)
    cpm = re.search(rb"\\ansicpg(\d+)", data[:4096])
    cp = "cp%d" % int(cpm.group(1)) if cpm else "cp1252"
    if cpm and int(cpm.group(1)) in CODEPAGES:
        cp = CODEPAGES[int(cpm.group(1))]
    if not _codec_ok(cp):
        cp = "cp1252"
    fonts = _rtf_fonts(data, cp)
    from .rtfmath import uc_at, uc_index
    ucs = uc_index(data)
    im = re.search(rb"\{\\info[\s\\{]", data)
    if im:
        _guard(m, "rtf-info", _rtf_info, data[im.start():_rtf_groups(data, im.start()) + 1], cp, fonts,
               uc_at(ucs, im.start()))
    um = re.search(rb"\{\\\*\\userprops", data)
    if um:
        _guard(m, "rtf-userprops", _rtf_user, data[um.start():_rtf_groups(data, um.start()) + 1], cp, fonts,
               uc_at(ucs, um.start()))
    dl = re.search(rb"\\deflang(\d+)", data[:8192])
    if dl:
        m.raw("rtf-info", "deflang", int(dl.group(1)))


def _rtf_children(grp):
    out, i, n = [], 1, len(grp) - 1
    while i < n:
        if grp[i] == 0x5C:
            i += 2
            continue
        if grp[i] != 0x7B:
            i += 1
            continue
        j = _rtf_groups(grp, i)
        mm = re.match(rb"\{\\\*?\\?([a-zA-Z]+)(-?\d+)? ?", grp[i:j + 1])
        out.append((mm.group(1).decode() if mm else "", grp[i:j + 1], mm.end() if mm else 1))
        i = j + 1
    return out


def _rtf_info(m, grp, cp, fonts, uc=1):
    m.std("rtf-info")
    got = {}
    def walk(g, uc):
        uc = _uc_top(g, uc)
        for w, sub, hdr in _rtf_children(g):
            if w == "upr":
                kids = _rtf_children(sub)
                walk(b"{" + b"".join(k[1] for k in kids if k[0] != "ud") + b"}", _uc_top(sub, uc))
                for _, ud, _ in (k for k in kids if k[0] == "ud"):
                    walk(ud, _uc_top(sub, uc))
                continue
            if w == "ud":
                walk(sub, uc)
                continue
            body = sub[hdr:-1]
            if w in RTF_STR:
                v = clean(_rtf_text(body, cp, fonts, _uc_top(sub, uc)))
                m.raw("rtf-info", w, v)
                f = RTF_STR[w]
                if not f.startswith("_") and v is not None:
                    got[f] = v
            elif w in RTF_DATE:
                parts = dict((k.decode(), int(v)) for k, v in re.findall(rb"\\(yr|mo|dy|hr|min|sec)(-?\d+)", sub))
                d = None
                if parts.get("yr"):
                    try:
                        d = _dt.datetime(parts["yr"], parts.get("mo", 1) or 1, parts.get("dy", 1) or 1,
                                         parts.get("hr", 0), parts.get("min", 0), parts.get("sec", 0))
                    except ValueError:
                        d = None
                m.raw("rtf-info", w, d.isoformat() if d else None)
                if d is not None and not RTF_DATE[w].startswith("_"):
                    got[RTF_DATE[w]] = d
    walk(grp, uc)
    for f, v in got.items():
        m.put(f, v)
    for k, v in re.findall(rb"\\(nofpages|nofwords|nofchars|nofcharsws|edmins|version|vern|id)(-?\d+)", grp):
        k = k.decode()
        m.raw("rtf-info", k, int(v))
        if not RTF_NUM[k].startswith("_"):
            m.stat(RTF_NUM[k], int(v))
        elif k == "version":
            m.put("revision", v.decode())
    st = m.d["stated"]
    if "pages" in st:
        m.put("page_count", st["pages"])


RTF_PROPTYPE = {3: "i4", 5: "r8", 11: "bool", 30: "string", 64: "date"}


def _rtf_user(m, grp, cp, fonts, uc=1):
    m.std("rtf-userprops")
    uc = _uc_top(grp, uc)
    names = [(mm.start(), _rtf_text(mm.group(1), cp, fonts, uc)) for mm in re.finditer(rb"\{\\propname ([^{}]*)\}", grp)]
    for idx, (pos, name) in enumerate(names):
        nxt = names[idx + 1][0] if idx + 1 < len(names) else len(grp)
        seg = grp[pos:nxt]
        tm = re.search(rb"\\proptype(\d+)", seg)
        vm = re.search(rb"\{\\staticval ?([^{}]*)\}", seg)
        if not vm:
            continue
        t = RTF_PROPTYPE.get(int(tm.group(1)), "string") if tm else "string"
        sval = _rtf_text(vm.group(1), cp, fonts, uc)
        v = _typed(sval, t)
        m.raw("rtf-userprops", name, v)
        m.custom(name, v)


PDF_INFO = {"Title": "title", "Subject": "subject", "Author": "authors", "Keywords": "keywords",
            "Creator": "application", "Producer": "producer", "CreationDate": "created", "ModDate": "modified"}


def pdf(m, path, fmt):
    info = None
    try:
        info = pdf_raw(path)
    except ImportError:
        info = _pdf_subprocess(path)
    if not info:
        return
    if info.get("error"):
        m.d["errors"].append("pdf: " + info["error"])
    if info.get("info"):
        m.std("pdf-info")
        for k, v in info["info"].items():
            m.raw("pdf-info", k, v)
            if k in PDF_INFO:
                m.put(PDF_INFO[k], v)
            elif k not in ("Trapped",) and isinstance(v, str):
                m.custom(k, clean(v))
    if info.get("xmp"):
        _guard(m, "pdf-xmp", _xmp, info["xmp"].encode("utf-8", "replace"), "pdf-xmp")
    if info.get("pages") is not None:
        m.put("page_count", info["pages"], force=True)
    if info.get("lang"):
        m.put("language", info["lang"])


def _pdf_subprocess(path):
    import json
    import subprocess
    py = os.environ.get("ATPARSER_PDF_PY", "")
    if not py or not os.path.exists(py):
        return None
    p = subprocess.run([py, "-I", os.path.abspath(__file__), "--pdf-raw", os.path.abspath(path)],
                       capture_output=True, text=True, timeout=120)
    if p.returncode:
        return {"error": (p.stderr or "")[-300:]}
    return json.loads(p.stdout)


def _pdf_str(v):
    if isinstance(v, bytes):
        if v.startswith(b"\xfe\xff"):
            return v[2:].decode("utf-16-be", "replace")
        if v.startswith(b"\xff\xfe"):
            return v[2:].decode("utf-16-le", "replace")
        if v.startswith(b"\xef\xbb\xbf"):
            return v[3:].decode("utf-8", "replace")
        if any(b >= 0x80 for b in v):
            try:
                s = v.decode("utf-8")
                if any(ord(c) >= 0x80 for c in s):
                    return s
            except UnicodeDecodeError:
                pass
        try:
            from pdfminer.utils import decode_text
            return decode_text(v)
        except ImportError:
            return v.decode("latin-1")
    return v


def pdf_raw(path):
    from pdfminer.pdfdocument import PDFDocument
    from pdfminer.pdfparser import PDFParser
    from pdfminer.pdftypes import resolve1, PDFStream
    from pdfminer.psparser import PSLiteral
    out = {"info": {}, "xmp": None, "pages": None, "lang": None}
    with open(path, "rb") as f:
        doc = PDFDocument(PDFParser(f))
        for d in doc.info or []:
            d = resolve1(d)
            for k, v in (d or {}).items():
                v = resolve1(v)
                if isinstance(v, PSLiteral):
                    v = v.name
                if isinstance(v, (bytes, str)):
                    s = _pdf_str(v)
                    if isinstance(s, str):
                        out["info"].setdefault(k, s)
                elif isinstance(v, (int, float, bool)):
                    out["info"].setdefault(k, v)
        cat = doc.catalog or {}
        md = resolve1(cat.get("Metadata"))
        if isinstance(md, PDFStream):
            try:
                out["xmp"] = md.get_data().decode("utf-8", "replace")
            except Exception:  # noqa: BLE001
                pass
        pages = resolve1(cat.get("Pages"))
        if isinstance(pages, dict) and isinstance(resolve1(pages.get("Count")), int):
            out["pages"] = resolve1(pages.get("Count"))
        lang = resolve1(cat.get("Lang"))
        if isinstance(lang, (bytes, str)):
            out["lang"] = _pdf_str(lang)
    return out


XMP_MAP = {"title": "title", "creator": "authors", "description": "description", "subject": "keywords",
           "Keywords": "keywords", "Producer": "producer", "CreatorTool": "application", "CreateDate": "created",
           "ModifyDate": "modified", "MetadataDate": "_metadate", "language": "language", "publisher": "publisher",
           "rights": "rights", "identifier": "identifier"}


def _xmp(m, data, std):
    s = data.decode("utf-8", "replace") if isinstance(data, bytes) else data
    a, b = s.find("<x:xmpmeta"), s.rfind("</x:xmpmeta>")
    if a < 0:
        a, b = s.find("<rdf:RDF"), s.rfind("</rdf:RDF>")
        b = b + len("</rdf:RDF>") if b >= 0 else b
    else:
        b = b + len("</x:xmpmeta>") if b >= 0 else b
    root = _xml((s[a:b] if a >= 0 and b > a else s).encode("utf-8"))
    if root is None:
        return
    m.std(std)
    for desc in root.iter():
        if ln(desc) != "Description":
            continue
        for k, v in desc.attrib.items():
            kk = k.rsplit("}", 1)[-1]
            if kk in XMP_MAP:
                m.raw(std, kk, v)
                if not XMP_MAP[kk].startswith("_"):
                    m.put(XMP_MAP[kk], v)
        for el in desc:
            k = ln(el)
            if k not in XMP_MAP:
                continue
            lis = [_text(li) for li in el.iter() if ln(li) == "li"]
            lis = [x for x in lis if x]
            if k == "title" or k == "description" or k == "rights":
                v = lis[0] if lis else _text(el)
            elif lis:
                v = lis
            else:
                v = _text(el)
            m.raw(std, k, v if not isinstance(v, list) else "; ".join(v))
            if not XMP_MAP[k].startswith("_"):
                m.put(XMP_MAP[k], v)


def epub(m, path, fmt):
    z = zipsalv.open_zip(path)
    names = set(z.namelist())
    opf = None
    if "META-INF/container.xml" in names:
        c = _xml(z.read("META-INF/container.xml"))
        for rf in (c.iter() if c is not None else []):
            if ln(rf) == "rootfile":
                opf = _attr(rf, "full-path")
                break
    if opf not in names:
        opf = next((n for n in sorted(names) if n.endswith(".opf")), None)
    if opf:
        _guard(m, "epub-opf", _epub_opf, z.read(opf))


def _epub_opf(m, data):
    root = _xml(data)
    if root is None:
        return
    md = next((e for e in root.iter() if ln(e) == "metadata"), None)
    if md is None:
        return
    m.std("epub-opf")
    refines = {}
    for el in md.iter():
        if ln(el) == "meta" and el.get("refines"):
            refines.setdefault(el.get("refines").lstrip("#"), {})[el.get("property") or ""] = _text(el)
    creators, contributors, subjects, titles = [], [], [], []
    for el in md.iter():
        k = ln(el)
        v = _text(el)
        if k == "meta":
            if el.get("refines"):
                continue
            prop, name = el.get("property"), el.get("name")
            if prop:
                m.raw("epub-opf", prop, v)
                if prop == "dcterms:modified":
                    m.put("modified", v)
                elif prop in ("dcterms:created",):
                    m.put("created", v)
                elif prop not in ("rendition:layout", "rendition:spread", "rendition:orientation") and v:
                    m.custom(prop, v)
            elif name:
                c = el.get("content")
                m.raw("epub-opf", "name:" + name, c)
                if name == "generator":
                    m.put("application", c)
                elif name != "cover" and clean(c):
                    m.custom(name, clean(c))
            continue
        if el is md or k in ("metadata", "dc-metadata", "x-metadata") or v is None:
            continue
        role = _attr(el, "role") or (refines.get(el.get("id") or "", {}).get("role"))
        if k == "title":
            ttype = refines.get(el.get("id") or "", {}).get("title-type")
            titles.append((0 if ttype in (None, "main") else 1, v))
        elif k == "creator":
            (creators if role in (None, "aut") else contributors).append(v)
        elif k == "contributor":
            contributors.append(v)
        elif k == "subject":
            subjects.append(v)
        elif k == "description":
            m.put("description", v)
        elif k == "publisher":
            m.put("publisher", v)
        elif k == "language":
            m.put("language", v)
        elif k == "identifier":
            m.put("identifier", v)
        elif k == "rights":
            m.put("rights", v)
        elif k == "date":
            ev = (_attr(el, "event") or "").lower()
            m.put("modified" if ev == "modification" else "created", v)
        m.raw("epub-opf", k + ("" if k not in ("creator", "subject", "title", "contributor") else
                               str(len(creators) + len(subjects) + len(titles) + len(contributors))), v)
    if titles:
        m.put("title", sorted(titles, key=lambda t: t[0])[0][1])
    m.put("authors", [a for c in creators for a in split_list(c, AUTHOR_SEP)])
    m.put("keywords", split_list(subjects))
    if contributors:
        m.custom("contributors", contributors)


def mail(m, path, fmt):
    if fmt == "msg":
        _guard(m, "mail-msg", _msg, path)
    else:
        _guard(m, "mail-rfc5322", _eml, _fc.read(path))


def _addr_list(v):
    import email.utils
    if not v:
        return []
    out = []
    for name, addr in email.utils.getaddresses([str(v)]):
        name, addr = clean(name), clean(addr)
        if name or addr:
            out.append("%s <%s>" % (name, addr) if name and addr else (name or addr))
    return out


def _display(a):
    mm = _rx11.match(a)
    return clean(mm.group(1)) if mm and clean(mm.group(1)) else a


def _eml(m, data):
    import email
    from email import policy
    msg = _fc.shared_eml(data) or email.message_from_bytes(data, policy=policy.default)
    _mail_headers(m, msg, "mail-rfc5322")
    att = []
    for part in msg.walk():
        try:
            fn = part.get_filename()
        except Exception:  # noqa: BLE001
            fn = None
        disp = (part.get_content_disposition() or "")
        if fn or disp == "attachment":
            att.append(clean(fn) or "attachment")
    m.d["email"]["attachments"] = att


def _hdr0(msg, k):
    try:
        v = msg.get(k)
    except Exception:  # noqa: BLE001
        return None
    return clean(str(v)) if v is not None else None


def _mail_headers(m, msg, std):
    m.std(std)
    _hc = {}

    def _hdr(msg, k):
        if k not in _hc:
            _hc[k] = _hdr0(msg, k)
        return _hc[k]
    for k in ("Subject", "From", "To", "Cc", "Bcc", "Reply-To", "Date", "Message-ID", "In-Reply-To", "References",
              "X-Mailer", "User-Agent", "Content-Language", "Organization", "Keywords", "Comments", "Sender"):
        m.raw(std, k, _hdr(msg, k))
    frm = _addr_list(_hdr(msg, "From"))
    em = {"from": frm[0] if frm else None, "to": _addr_list(_hdr(msg, "To")), "cc": _addr_list(_hdr(msg, "Cc")),
          "bcc": _addr_list(_hdr(msg, "Bcc")), "reply_to": _addr_list(_hdr(msg, "Reply-To")),
          "date": norm_date(_hdr(msg, "Date")), "message_id": _hdr(msg, "Message-ID"),
          "in_reply_to": _hdr(msg, "In-Reply-To"), "attachments": []}
    m.d["email"] = em
    m.put("title", _hdr(msg, "Subject"))
    m.put("authors", [_display(a) for a in frm])
    m.put("created", _hdr(msg, "Date"))
    m.put("application", _hdr(msg, "X-Mailer") or _hdr(msg, "User-Agent"))
    m.put("language", _hdr(msg, "Content-Language"))
    m.put("company", _hdr(msg, "Organization"))
    m.put("keywords", _hdr(msg, "Keywords"))
    m.put("description", _hdr(msg, "Comments"))
    m.put("identifier", _hdr(msg, "Message-ID"))


def _msg(m, path):
    import olefile
    ole = olefile.OleFileIO(path)
    try:
        def prop(storage, tag):
            for k in ("001F", "001E", "0102"):
                name = "%s__substg1.0_%s%s" % (storage, tag, k)
                if ole.exists(name):
                    data = ole.openstream(name).read()
                    if k == "001F":
                        return clean(data.decode("utf-16-le", "replace"))
                    return clean(_bytes_text(data)) if k == "001E" else data
            return None
        hdrs = prop("", "007D")
        if isinstance(hdrs, str) and ":" in hdrs:
            import email
            from email import policy
            _mail_headers(m, email.message_from_string(hdrs, policy=policy.default), "mail-msg")
        m.std("mail-msg")
        subj, sender = prop("", "0037"), prop("", "0C1A") or prop("", "5D01")
        to, cc, bcc = prop("", "0E04"), prop("", "0E03"), prop("", "0E02")
        mid = prop("", "1035")
        for k, v in (("subject", subj), ("sender", sender), ("to", to), ("cc", cc), ("bcc", bcc), ("message_id", mid)):
            m.raw("mail-msg", k, v)
        when = None
        name = "__properties_version1.0"
        if ole.exists(name):
            data = ole.openstream(name).read()
            for tag in (0x0039, 0x0E06, 0x3007):
                for i in range(32, len(data) - 15, 16):
                    t = struct.unpack_from("<I", data, i)[0]
                    if (t >> 16) == tag and (t & 0xFFFF) == 0x0040:
                        when = _filetime(struct.unpack_from("<Q", data, i + 8)[0])
                        break
                if when:
                    break
        m.put("title", subj)
        m.put("authors", [sender] if sender else [])
        m.put("created", when)
        em = m.d["email"] or {"from": None, "to": [], "cc": [], "bcc": [], "reply_to": [], "date": None,
                              "message_id": None, "in_reply_to": None, "attachments": []}
        em["from"] = em["from"] or sender
        for k, v in (("to", to), ("cc", cc), ("bcc", bcc)):
            if not em[k] and v:
                em[k] = split_list(v, AUTHOR_SEP)
        em["date"] = em["date"] or norm_date(when)
        em["message_id"] = em["message_id"] or (mid if isinstance(mid, str) else None)
        att = []
        for e in ole.listdir(storages=True, streams=False):
            if len(e) == 1 and e[0].startswith("__attach_version1.0_"):
                st = e[0] + "/"
                nm = prop(st, "3707") or prop(st, "3704") or prop(st, "3001")
                att.append(nm if isinstance(nm, str) else "attachment")
        em["attachments"] = att
        m.d["email"] = em
    finally:
        ole.close()


HTML_NAME = {"author": "authors", "description": "description", "keywords": "keywords", "generator": "application",
             "dc.title": "title", "dcterms.title": "title", "dc.creator": "authors", "dcterms.creator": "authors",
             "dc.subject": "keywords", "dcterms.subject": "keywords", "dc.description": "description",
             "dcterms.description": "description", "dc.publisher": "publisher", "dcterms.publisher": "publisher",
             "dc.language": "language", "dcterms.language": "language", "dc.date": "created",
             "dcterms.created": "created", "dcterms.issued": "created", "dcterms.modified": "modified",
             "dc.date.created": "created", "dc.date.modified": "modified", "dc.rights": "rights",
             "dcterms.rights": "rights", "dc.identifier": "identifier", "dcterms.identifier": "identifier",
             "dc.type": "category", "copyright": "rights", "date": "created", "last-modified": "modified",
             "subject": "subject", "category": "category", "language": "language", "og:title": "title",
             "og:description": "description", "og:locale": "language", "og:site_name": "publisher",
             "article:author": "authors", "article:published_time": "created", "article:modified_time": "modified",
             "article:section": "category", "article:tag": "keywords", "citation_title": "title",
             "citation_author": "authors", "citation_publication_date": "created", "citation_date": "created",
             "citation_publisher": "publisher", "citation_keywords": "keywords", "citation_language": "language",
             "twitter:title": "title", "twitter:description": "description"}
HTML_MULTI = {"authors", "keywords"}


def html(m, path, fmt):
    data = _fc.read(path)
    _guard(m, "html-head", _html, data)


def _html_decode(data):
    from .structure import hconv
    if hconv(None, "enccompare"):
        from .formats.html import decode
        return decode(data)
    if data.startswith(b"\xef\xbb\xbf"):
        return data[3:].decode("utf-8", "replace")
    if data.startswith((b"\xff\xfe", b"\xfe\xff")):
        return data.decode("utf-16", "replace")
    mm = re.search(rb'charset=["\']?([A-Za-z0-9_\-]+)', data[:8192])
    if mm:
        enc = mm.group(1).decode("ascii").lower().replace("ks_c_5601-1987", "cp949")
        try:
            return data.decode(enc)
        except (UnicodeDecodeError, LookupError):
            pass
    for enc in ("utf-8", "cp949"):
        try:
            return data.decode(enc)
        except UnicodeDecodeError:
            pass
    return data.decode("latin-1")


def _html(m, data):
    from lxml import html as LH
    text = _html_decode(data)
    text = _rx12.sub("", text)
    doc = LH.document_fromstring(text) if text.strip() else None
    if doc is None:
        return
    m.std("html-head")
    root = doc.getroottree().getroot()
    lang = root.get("lang") or root.get("{http://www.w3.org/XML/1998/namespace}lang") or root.get("xml:lang")
    m.raw("html-head", "html@lang", lang)
    t = doc.find(".//title")
    title = _text(t) if t is not None else None
    m.raw("html-head", "title", title)
    m.put("title", title)
    multi = {}
    for el in doc.iter("meta"):
        name = (el.get("name") or el.get("property") or el.get("itemprop") or "").strip().lower()
        heq = (el.get("http-equiv") or "").strip().lower()
        content = el.get("content")
        if heq:
            m.raw("html-head", "http-equiv:" + heq, content)
            if heq == "content-language":
                m.put("language", (content or "").split(",")[0])
            elif heq == "last-modified":
                m.put("modified", content)
            continue
        if not name or content is None:
            continue
        m.raw("html-head", name if name not in multi else "%s#%d" % (name, len(multi[name])), content)
        f = HTML_NAME.get(name)
        if f in HTML_MULTI:
            multi.setdefault(f, {}).setdefault(name, []).append(content)
        elif f:
            m.put(f, content)
        elif _rx13.match(name) is None and name not in (
                "viewport", "robots", "theme-color", "format-detection", "referrer", "google-site-verification"):
            m.custom(name, clean(content))
    for f in ("authors", "keywords"):
        src = multi.get(f) or {}
        order = (["author", "dc.creator", "dcterms.creator", "citation_author", "article:author"] if f == "authors"
                 else ["keywords", "dc.subject", "dcterms.subject", "citation_keywords", "article:tag"])
        for k in order:
            if src.get(k):
                vals = src[k]
                if f == "authors":
                    lst = [a for v in vals for a in split_list(v, AUTHOR_SEP)]
                else:
                    lst = split_list(vals)
                m.put(f, lst)
                break
    if lang:
        m.put("language", lang, force=True)


EXIF_0TH = {0x010E: "ImageDescription", 0x013B: "Artist", 0x8298: "Copyright", 0x0131: "Software",
            0x0132: "DateTime", 0x010F: "Make", 0x0110: "Model", 0x0112: "Orientation", 0x9C9B: "XPTitle",
            0x9C9C: "XPComment", 0x9C9D: "XPAuthor", 0x9C9E: "XPKeywords", 0x9C9F: "XPSubject",
            0x011A: "XResolution", 0x011B: "YResolution", 0x0128: "ResolutionUnit", 0x010D: "DocumentName",
            0x0131 + 0: "Software"}
EXIF_IFD = {0x9003: "DateTimeOriginal", 0x9004: "DateTimeDigitized", 0x9010: "OffsetTime",
            0x9011: "OffsetTimeOriginal", 0x9012: "OffsetTimeDigitized", 0x9286: "UserComment",
            0xA420: "ImageUniqueID", 0xA430: "CameraOwnerName", 0xA434: "LensModel"}


def _xp(v):
    if isinstance(v, tuple):
        v = bytes(v)
    if isinstance(v, bytes):
        return clean(v.decode("utf-16-le", "replace"))
    return clean(v)


def _usercomment(v):
    if isinstance(v, bytes) and len(v) >= 8:
        code, body = v[:8], v[8:]
        if code.startswith(b"UNICODE"):
            for enc in ("utf-16-le", "utf-16-be"):
                try:
                    s = body.decode(enc)
                    if s and all(ord(c) < 0xFFF0 for c in s):
                        return clean(s)
                except UnicodeDecodeError:
                    pass
        if code.startswith(b"ASCII"):
            return clean(body.decode("ascii", "replace"))
        if code.startswith(b"JIS"):
            return clean(body.decode("shift_jis", "replace"))
        return clean(_bytes_text(body))
    return clean(v)


def image(m, path, fmt):
    import warnings
    from PIL import Image
    with warnings.catch_warnings(), Image.open(path) as im:
        warnings.simplefilter("ignore")
        _guard(m, "image-info", _img_info, im)
        _guard(m, "image-exif", _img_exif, im)
        _guard(m, "image-text", _img_text, im)


def _img_info(m, im):
    m.std("image-info")
    info = {"width": im.width, "height": im.height, "mode": im.mode, "dpi": None, "frames": None,
            "camera_make": None, "camera_model": None, "taken": None, "gps": None, "format": im.format}
    dpi = im.info.get("dpi")
    if dpi:
        try:
            info["dpi"] = [round(float(dpi[0]), 2), round(float(dpi[1]), 2)]
        except (TypeError, ValueError, IndexError):
            pass
    n = getattr(im, "n_frames", 1) or 1
    info["frames"] = n
    if im.format in ("TIFF", "MPO") or n > 1:
        m.put("page_count", n)
    m.d["image"] = info


def _img_exif(m, im):
    ex = im.getexif()
    if not ex:
        return
    m.std("exif")
    vals = {}
    for tag, name in EXIF_0TH.items():
        if tag in ex:
            vals[name] = ex[tag]
    try:
        sub = ex.get_ifd(0x8769)
        for tag, name in EXIF_IFD.items():
            if tag in sub:
                vals[name] = sub[tag]
    except Exception:  # noqa: BLE001
        pass
    for k, v in vals.items():
        m.raw("exif", k, _xp(v) if k.startswith("XP") else (_usercomment(v) if k == "UserComment" else v))
    def s(k):
        v = vals.get(k)
        if v is None:
            return None
        if k.startswith("XP"):
            return _xp(v)
        if k == "UserComment":
            return _usercomment(v)
        return clean(v if not isinstance(v, bytes) else _bytes_text(v))
    m.put("title", s("XPTitle") or s("DocumentName"))
    m.put("subject", s("XPSubject"))
    m.put("description", s("ImageDescription") or s("XPComment") or s("UserComment"))
    m.put("authors", s("XPAuthor") or s("Artist"))
    m.put("keywords", s("XPKeywords"))
    m.put("rights", s("Copyright"))
    m.put("application", s("Software"))
    def when(k, offk):
        v = s(k)
        if not v:
            return None
        off = s(offk)
        return norm_date(v + (off or ""))
    m.put("created", when("DateTimeOriginal", "OffsetTimeOriginal") or when("DateTimeDigitized", "OffsetTimeDigitized"))
    m.put("modified", when("DateTime", "OffsetTime"))
    info = m.d["image"] or {}
    info["camera_make"], info["camera_model"] = s("Make"), s("Model")
    info["taken"] = when("DateTimeOriginal", "OffsetTimeOriginal")
    try:
        g = ex.get_ifd(0x8825)
        if g and 2 in g and 4 in g:
            def deg(t, ref):
                d = float(t[0]) + float(t[1]) / 60 + float(t[2]) / 3600
                return round(-d if ref in ("S", "W") else d, 6)
            info["gps"] = [deg(g[2], g.get(1)), deg(g[4], g.get(3))]
    except Exception:  # noqa: BLE001
        pass
    m.d["image"] = info


PNG_TEXT = {"title": "title", "author": "authors", "description": "description", "copyright": "rights",
            "creation time": "created", "software": "application", "comment": "description", "source": "_source",
            "keywords": "keywords", "subject": "subject", "disclaimer": "_disclaimer", "warning": "_warning"}


def _img_text(m, im):
    txt = {}
    if hasattr(im, "text"):
        try:
            txt = dict(im.text)
        except Exception:  # noqa: BLE001
            txt = {}
    for k in ("comment",):
        if im.info.get(k) is not None and k not in txt:
            txt[k] = im.info[k]
    xmp = im.info.get("XML:com.adobe.xmp") or im.info.get("xmp")
    txt.pop("XML:com.adobe.xmp", None)
    if txt:
        m.std("image-text")
    for k, v in txt.items():
        v = clean(v if not isinstance(v, bytes) else _bytes_text(v))
        m.raw("image-text", k, v)
        f = PNG_TEXT.get(k.strip().lower())
        if f and not f.startswith("_"):
            m.put(f, v)
        elif not f and v:
            m.custom(k, v)
    if xmp:
        _guard(m, "xmp", _xmp, xmp if isinstance(xmp, bytes) else xmp.encode("utf-8"), "xmp")


def text(m, path, fmt):
    data = _fc.read(path, 8 * 1024 * 1024)
    _guard(m, "text", _text_meta, data, fmt)


def _text_decode(data):
    for bom, enc in ((b"\xef\xbb\xbf", "utf-8-sig"), (b"\xff\xfe", "utf-16"), (b"\xfe\xff", "utf-16")):
        if data.startswith(bom):
            return data.decode(enc, "replace"), enc.replace("-sig", ""), True
    try:
        return data.decode("utf-8"), "utf-8", False
    except UnicodeDecodeError as e:
        if e.start >= len(data) - 3:
            try:
                return data[:e.start].decode("utf-8"), "utf-8", False
            except UnicodeDecodeError:
                pass
    from .structure import hconv
    if hconv(None, "enccompare"):
        from .textenc import read
        got = read(data)
        if got:
            return got[0], got[1], False
    from .formats.html import japanese
    s = japanese(data)
    if s is not None:
        return s, "cp932", False
    try:
        s = data.decode("cp949")
        hi = [c for c in s if ord(c) >= 0x80]
        if hi and sum(1 for c in hi if "\uac00" <= c <= "\ud7a3") >= 0.6 * len(hi):
            return s, "cp949", False
    except UnicodeDecodeError:
        pass
    try:
        return data.decode("cp1252"), "cp1252", False
    except UnicodeDecodeError:
        return data.decode("latin-1"), "latin-1", False


def _text_meta(m, data, fmt):
    import csv
    s, enc, bom = _text_decode(data)
    m.std("text")
    le = "crlf" if "\r\n" in s[:65536] else ("cr" if "\r" in s[:65536] else ("lf" if "\n" in s else None))
    lines = s.splitlines()
    info = {"encoding": enc, "bom": bom, "line_ending": le, "n_lines": len(lines), "delimiter": None, "n_rows": None,
            "n_cols": None}
    if fmt in ("csv", "tsv"):
        sample = "\n".join(lines[:200])
        delim = "\t" if fmt == "tsv" else None
        if delim is None:
            counts = {d: [ln_.count(d) for ln_ in lines[:200] if ln_.strip()] for d in (",", "\t", ";", "|")}
            best, score = None, -1
            for d, cs in counts.items():
                if not cs or max(cs) == 0:
                    continue
                mode = max(set(cs), key=cs.count)
                sc = cs.count(mode) * (1 if mode else 0) + (0.5 if d == "," else 0)
                if mode and sc > score:
                    best, score = d, sc
            delim = best or ","
            try:
                sn = csv.Sniffer().sniff(sample, delimiters=",\t;|")
                if sn.delimiter != delim and counts.get(sn.delimiter) and best is None:
                    delim = sn.delimiter
            except csv.Error:
                pass
        rows = [r for r in csv.reader(io.StringIO(s), delimiter=delim) if any(c.strip() for c in r)]
        info["delimiter"] = delim
        info["n_rows"] = len(rows)
        if rows:
            widths = [len(r) for r in rows]
            info["n_cols"] = max(widths)
    m.d["text"] = info
    if fmt == "md":
        fm = _rx14.match(s)
        if fm:
            _front_matter(m, fm.group(1))


FM_MAP = {"title": "title", "author": "authors", "authors": "authors", "creator": "authors", "date": "created",
          "created": "created", "updated": "modified", "modified": "modified", "lastmod": "modified",
          "tags": "keywords", "keywords": "keywords", "description": "description", "summary": "description",
          "subject": "subject", "lang": "language", "language": "language", "category": "category",
          "categories": "category", "publisher": "publisher", "rights": "rights", "license": "rights"}


def _front_matter(m, body):
    m.std("yaml-front-matter")
    cur, data = None, {}
    for line in body.splitlines():
        mm = _rx15.match(line)
        if mm:
            cur = mm.group(1).lower()
            v = mm.group(2).strip()
            if v.startswith("[") and v.endswith("]"):
                data[cur] = [x.strip().strip("'\"") for x in v[1:-1].split(",") if x.strip()]
            else:
                data[cur] = v.strip("'\"") if v else []
            continue
        li = _rx16.match(line)
        if li and cur is not None and isinstance(data.get(cur), list):
            data[cur].append(li.group(1).strip().strip("'\""))
    for k, v in data.items():
        m.raw("yaml-front-matter", k, v if not isinstance(v, list) else "; ".join(v))
        f = FM_MAP.get(k)
        if f == "category" and isinstance(v, list):
            v = ", ".join(v)
        if f:
            m.put(f, v)
        elif v:
            m.custom(k, v if not isinstance(v, list) else v)


_H = _rx17
_LI = _rx18
TOC_WORDS = {"contents", "table of contents", "toc", "목차", "차례", "目次", "目录", "目錄", "inhalt",
             "inhaltsverzeichnis", "sommaire", "table des matières", "índice", "indice", "contenido", "contenidos",
             "table of content"}


def _std():
    try:
        from . import structure
        return structure.hconv(None, "metastd")
    except Exception:  # noqa: BLE001
        return False


_MD_SEP = _rx19


def md_structure(md, n_pages=None):
    if md is None:
        return None
    if _NAT.engine is not None and "md" not in _NAT.OFF:
        _toc_word("")
        _r = _NAT.engine.md_structure(md, n_pages, _TOCW[2], _toc_word, _std())
        if _r is not None:
            return _r
    md = _rx20.sub("", md)
    lines = md.split("\n")
    heads, levels = [], {}
    n_lists = n_items = n_formula = 0
    in_list = in_code = in_formula = False
    toc = False
    for line in lines:
        st = line.strip()
        if st.startswith("```"):
            in_code = not in_code
            in_list = False
            continue
        if in_code:
            continue
        if st == "$$" or (st.startswith("$$") and not (len(st) > 2 and st.endswith("$$"))):
            if not in_formula:
                n_formula += 1
            in_formula = not in_formula
            continue
        if st.startswith("$$") and st.endswith("$$") and len(st) > 4:
            n_formula += 1
            continue
        if in_formula:
            continue
        hm = _H.match(line)
        if hm:
            lv, t = len(hm.group(1)), hm.group(2).strip()
            heads.append((lv, t))
            levels[lv] = levels.get(lv, 0) + 1
            if _toc_word(t):
                toc = True
            in_list = False
            continue
        if _LI.match(line):
            n_items += 1
            if not in_list:
                n_lists += 1
                in_list = True
            continue
        if st == "":
            continue
        if in_list and line.startswith(("  ", "\t")):
            continue
        in_list = False
        if _toc_word(_rx21.sub("", st).strip("*_ ")):
            toc = True
    low = md.lower()
    n_tables = len(_rx22.findall(low))
    pipe = 0
    prev_pipe = False
    for line in lines:
        is_sep = bool(_MD_SEP.match(line))
        if is_sep and prev_pipe:
            pipe += 1
        prev_pipe = line.strip().startswith("|") or ("|" in line and not is_sep)
    n_images = len(_rx23.findall(low)) + len(_rx24.findall(md))
    if _std():
        n_images = len(_rx25.findall(low))
        pipe = 0
    top = min(levels) if levels else None
    outline = [t[:200] for lv, t in heads if lv == top][:100]
    return {"n_pages": n_pages, "n_headings": len(heads), "heading_levels": {str(k): v for k, v in sorted(levels.items())},
            "outline": outline, "n_tables": n_tables + pipe, "n_images": n_images, "n_lists": n_lists,
            "n_list_items": n_items, "n_formulas": n_formula, "has_toc": toc,
            "n_chars": len(_rx26.sub("", _rx21.sub("", md))), "script": _script(md)}


from collections import Counter as _Counter  # noqa: E402


def _script(md):
    t = _rx27.sub(" ", md)
    c = {"ko": 0, "kana": 0, "han": 0, "latin": 0, "cyrillic": 0, "other": 0}
    for ch, n in _Counter(t).items():
        o = ord(ch)
        if 0xAC00 <= o <= 0xD7A3 or 0x1100 <= o <= 0x11FF or 0x3130 <= o <= 0x318F:
            c["ko"] += n
        elif 0x3040 <= o <= 0x30FF:
            c["kana"] += n
        elif 0x4E00 <= o <= 0x9FFF or 0x3400 <= o <= 0x4DBF:
            c["han"] += n
        elif ch.isalpha() and o < 0x250:
            c["latin"] += n
        elif 0x400 <= o <= 0x4FF:
            c["cyrillic"] += n
        elif ch.isalpha():
            c["other"] += n
    tot = sum(c.values())
    if not tot:
        return None
    if c["ko"] >= 0.15 * tot:
        return "ko"
    if c["kana"] >= 0.05 * tot:
        return "ja"
    if c["han"] >= 0.3 * tot:
        return "zh"
    best = max(c, key=c.get)
    return {"kana": "ja", "han": "zh"}.get(best, best)


_TOCW = [None, None, None]
_TOCW_MEMO = {}

_TOCW_TAIL = _rx28
_TOCW_WS = _rx26


def _toc_word(t0):
    if _TOCW[0] is not TOC_WORDS or _TOCW[1] != len(TOC_WORDS):
        _TOCW[0], _TOCW[1], _TOCW[2] = TOC_WORDS, len(TOC_WORDS), {w.replace(" ", "") for w in TOC_WORDS}
        _TOCW_MEMO.clear()
    r = _TOCW_MEMO.get(t0)
    if r is None:
        t = _TOCW_TAIL.sub("", unicodedata.normalize("NFC", t0 or "").strip().lower())
        t = _TOCW_WS.sub(" ", t)
        r = bool(t) and t.replace(" ", "") in _TOCW[2]
        if len(_TOCW_MEMO) < 20000:
            _TOCW_MEMO[t0] = r
    return r


CUSTOM_FIELD = {"company": "company", "manager": "manager", "category": "category", "contentstatus": "content_status",
                "identifier": "identifier", "language": "language", "version": "revision", "revision": "revision",
                "lastprinted": "printed", "subject": "subject", "title": "title", "keywords": "keywords",
                "creator": "authors", "description": "description", "lastmodifiedby": "last_modified_by",
                "publisher": "publisher", "rights": "rights"}
CUSTOM_PLAIN = ("company", "manager", "category")


def _custom_to_fields(m):
    for name in list(m.d["custom"]):
        mm = _rx29.match(name)
        key = (mm.group(1) if mm else name).lower()
        if not mm and key not in CUSTOM_PLAIN:
            continue
        f = CUSTOM_FIELD.get(key)
        if not f:
            continue
        v = m.d["custom"][name]
        if f in ("authors", "keywords") or not m.d.get(f):
            m.put(f, v if not isinstance(v, (int, float, bool)) else str(v))
        del m.d["custom"][name]


READERS = {"ooxml": ooxml, "odf": odf, "ole2": ole2, "hwpx": hwpx, "rtf": rtf, "pdf": pdf, "epub": epub, "mail": mail,
           "html": html, "image": image, "text": text}


_KEPT = ContextVar("atparser_docmeta_kept", default=None)


def _same(path, fmt):
    try:
        st = os.stat(path)
    except OSError:
        return None
    return os.fspath(path), fmt, st.st_size, st.st_mtime_ns


def title(path, fmt):
    m, std = Meta(), STANDARDS.get(fmt)
    if std is None:
        return None
    try:
        READERS[std](m, path, fmt)
        _KEPT.set((_same(path, fmt), m.d))
    except Exception:  # noqa: BLE001
        pass
    if not m.d.get("title") and m.d.get("custom"):
        c = Meta()
        c.d = copy.deepcopy(m.d)
        _custom_to_fields(c)
        return _safe(c.d.get("title"))
    return _safe(m.d.get("title"))


def extract(path, fmt=None, md=None, n_pages=None, chrome=None):
    m = Meta()
    _rs_used = False
    try:
        fmt = (fmt or os.path.splitext(path)[1].lstrip(".")).lower()
        std = STANDARDS.get(fmt)
        if std is None:
            m.d["errors"].append("no metadata standard for format %r" % fmt)
        else:
            try:
                _rd, _k = None, _KEPT.get()
                if _k is not None:
                    _KEPT.set(None)
                if _k is not None and _k[0] and _k[0] == _same(path, fmt):
                    m.d = _k[1]
                elif (_rd := _rs_meta(path, fmt, std)) is not None:
                    m.d = _rd
                    _rs_used = True
                else:
                    READERS[std](m, path, fmt)
            except Exception as e:  # noqa: BLE001
                m.d["errors"].append("%s: %s: %s" % (std, type(e).__name__, str(e)[:200]))
        _custom_to_fields(m)
        if _std() and m.d.get("language") is None and std in ("ooxml", "odf", "rtf"):
            _guard(m, "language-default", _lang_default, path, fmt, std)
        try:
            m.d["structure"] = md_structure(md, n_pages) if md is not None else None
        except Exception as e:  # noqa: BLE001
            m.d["structure"] = None
            m.d["errors"].append("structure: %s" % e)
    except Exception as e:  # noqa: BLE001
        m.d["errors"].append("extract: %s" % e)
    out = {"schema": SCHEMA}
    if chrome:
        m.d["page_header"], m.d["page_footer"] = chrome
    out.update({k: v for k, v in m.d.items() if not k.startswith("_")})
    if _std():
        out = _complete(out)
    if out.get("sheet_names") is not None and out.get("sheet_count") is None:
        out["sheet_count"] = len(out["sheet_names"])
    try:
        if _rs_used and _safe_noop(md, chrome):
            return out
        return _safe(out)
    except Exception as e:  # noqa: BLE001
        return _complete({"schema": SCHEMA, "errors": ["serialise: %s" % e]}) if _std() else {"schema": SCHEMA, "errors": ["serialise: %s" % e]}


SCHEMA_KEYS = ("schema", "standards", "title", "subject", "description", "authors", "keywords", "language", "created",
               "modified", "printed", "last_modified_by", "category", "revision", "content_status", "identifier", "publisher",
               "rights", "template", "application", "producer", "company", "manager", "page_count", "slide_count",
               "sheet_count", "sheet_names", "stated", "structure", "page_header", "page_footer", "email", "image", "text", "custom", "raw", "errors")
_LIST_KEYS = ("standards", "authors", "keywords", "errors")
_DICT_KEYS = ("stated", "custom", "raw")


def _complete(out):
    res = {}
    for k in SCHEMA_KEYS:
        v = out.get(k)
        if k in _LIST_KEYS:
            v = list(v) if isinstance(v, (list, tuple)) else []
        elif k in _DICT_KEYS:
            v = v if isinstance(v, dict) else {}
        elif isinstance(v, str) and not v.strip():
            v = None
        res[k] = v
    for k, v in out.items():
        if k not in res:
            res[k] = v
    return res


_NOLANG = {"zxx", "none", "und", "x-none", "no-proofing", "x-nil", ""}


def _lang_ok(v):
    v = clean(v)
    return v if v and v.split("-")[0].lower() not in _NOLANG and v.lower() not in _NOLANG else None


def _rs_meta(path, fmt, std):
    rs = _NAT.rs
    if rs is None or std != "ooxml" or fmt != "docx" or "docmeta" in _NAT.RS_OFF:
        return None
    try:
        return rs.docmeta_ooxml(path, fmt)
    except Exception:  # noqa: BLE001
        return None


def _safe_noop(md, chrome):
    if md is not None and _SURR.search(md):
        return False
    if chrome:
        for part in chrome:
            if part and any(_SURR.search(x) for x in part if isinstance(x, str)):
                return False
            if part and not isinstance(part, list):
                return False
    return True


def _lang_default(m, path, fmt, std):
    if std == "rtf":
        data = _fc.read(path, 8192)
        dl = re.search(rb"\\deflang(\d+)", data)
        v = _LCID.get(int(dl.group(1)) & 0xFFFF) if dl else None
        if v:
            m.put("language", v)
            m.std("rtf-deflang")
        return
    if std == "ooxml" and fmt == "docx" and _NAT.rs is not None and "docmeta" not in _NAT.RS_OFF:
        try:
            _v = _NAT.rs.docmeta_lang(path, fmt)
        except Exception:  # noqa: BLE001
            _v = None
        if _v is not None:
            if _v:
                m.put("language", _v)
                m.std("ooxml-lang")
            return
    z = zipsalv.open_zip(path)
    names = set(z.namelist())
    if std == "ooxml" and fmt.startswith("doc"):
        for part, tag, att in (("word/styles.xml", "lang", "val"), ("word/settings.xml", "themeFontLang", "val")):
            if part in names:
                root = _xml(z.read(part))
                if root is None:
                    continue
                if part.endswith("styles.xml"):
                    dd = next((e for e in root.iter() if ln(e) == "docDefaults"), None)
                    el = next((e for e in dd.iter() if ln(e) == tag), None) if dd is not None else None
                else:
                    el = next((e for e in root.iter() if ln(e) == tag), None)
                v = _lang_ok(_attr(el, att)) if el is not None else None
                if v:
                    m.put("language", v)
                    m.std("ooxml-lang")
                    return
    elif std == "ooxml" and fmt.startswith("ppt"):
        from collections import Counter
        c = Counter()
        _lm = {}
        for n in sorted(x for x in names if _rx30.match(x))[:30]:
            for mm in re.finditer(rb"<a:(?:rPr|endParaRPr|defRPr)\b[^>]*?\blang=\"([^\"]+)\"", z.read(n)):
                g = mm.group(1)
                if g in _lm:
                    v = _lm[g]
                else:
                    v = _lm[g] = _lang_ok(g.decode("utf-8", "replace"))
                if v:
                    c[v] += 1
        if c:
            m.put("language", c.most_common(1)[0][0])
            m.std("ooxml-lang")
    elif std == "odf":
        for part in ("styles.xml", "content.xml"):
            if part not in names:
                continue
            _raw = z.read(part)
            if b"default-style" not in _raw:
                continue
            root = _xml(_raw)
            if root is None:
                continue
            _fast = b"xmlns:style=" in _raw and _raw.count(b"default-style") == _raw.count(b"<style:default-style") + _raw.count(b"</style:default-style")
            for ds in (root.iter("{*}default-style") if _fast else root.iter()):
                if ln(ds) == "default-style" and _attr(ds, "family") in ("paragraph", "text", "graphic"):
                    tp = next((e for e in ds if ln(e) == "text-properties"), None)
                    if tp is not None:
                        lang, ctry = _attr(tp, "language"), _attr(tp, "country")
                        v = _lang_ok("%s-%s" % (lang, ctry) if lang and ctry and ctry.lower() != "none" else lang)
                        if v:
                            m.put("language", v)
                            m.std("odf-lang")
                            return


_SURR = _rx31


def _safe(o):
    if isinstance(o, dict):
        return {_safe(str(k)): _safe(v) for k, v in o.items()}
    if isinstance(o, (list, tuple)):
        return [_safe(v) for v in o if not isinstance(v, (bytes, bytearray))]
    if isinstance(o, str):
        if _SURR.search(o):
            o = o.encode("utf-16-le", "surrogatepass").decode("utf-16-le", "replace")
        return o
    if isinstance(o, float) and (o != o or o in (float("inf"), float("-inf"))):
        return None
    if isinstance(o, (_dt.datetime, _dt.date)):
        return norm_date(o)
    if isinstance(o, (bytes, bytearray)):
        return None
    return o


LEGACY = (("title", "title"), ("author", "authors"), ("creation date", "created"), ("modification date", "modified"))


def legacy_fill(meta, md_obj):
    for k, f in LEGACY:
        if meta.get(k) in (None, ""):
            v = md_obj.get(f)
            if isinstance(v, list):
                v = "; ".join(v) if v else None
            if v:
                meta[k] = v
    return meta


if __name__ == "__main__":
    import json
    import sys
    if len(sys.argv) >= 3 and sys.argv[1] == "--pdf-raw":
        try:
            print(json.dumps(pdf_raw(sys.argv[2]), ensure_ascii=False))
        except Exception as e:  # noqa: BLE001
            print(json.dumps({"error": "%s: %s" % (type(e).__name__, e)}))
        sys.exit(0)
    fmt = sys.argv[2] if len(sys.argv) > 2 else None
    print(json.dumps(extract(sys.argv[1], fmt), ensure_ascii=False, indent=1))
