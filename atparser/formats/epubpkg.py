"""Reads the package of an e-book: files, order and navigation."""
import posixpath
import re
import unicodedata
from collections import namedtuple
from html.entities import name2codepoint
from urllib.parse import unquote

from lxml import etree
from lxml import html as LH

from ..xmlutil import attr, children, desc, ln, parse_xml
from .html import decode

Item = namedtuple("Item", "name type props")
Entry = namedtuple("Entry", "label depth name anchor")

_PAGE_TYPE = re.compile(r"xhtml\+xml|html|x-oeb1-document|x-dtbook\+xml", re.I)
_PAGE_NAME = re.compile(r"\.(?:x?html?|xht)$", re.I)
_OTHER = re.compile(r"^(?:image|font|audio|video|text/css|application/(?:x-)?(?:font|dtbncx|vnd\.ms-opentype|javascript|ecmascript|smil|pls|epub))", re.I)
_DIGITS = re.compile(r"(\d+)")
_ENTITY = re.compile(rb"&(?!(?:amp|lt|gt|quot|apos);)([A-Za-z][A-Za-z0-9]{1,30});")


def _fold(name):
    return unicodedata.normalize("NFC", name).casefold()


def _natural(name):
    return [int(p) if p.isdigit() else p for p in _DIGITS.split(name.casefold())]


def _text(e):
    return " ".join("".join(e.itertext(etree.Element)).split()) if e is not None and isinstance(e.tag, str) else ""


def _types(e):
    v = " ".join(e.get(k) or "" for k in ("epub:type", "{http://www.idpf.org/2007/ops}type", "role"))
    return {t.lower().removeprefix("doc-") for t in v.split()}


class Package:
    def __init__(self, z):
        self.z = z
        self.names = [n for n in z.namelist() if not n.endswith("/")]
        self._exact = set(self.names)
        self._folded, self._last = {}, {}
        for n in self.names:
            for form in {n, *self._other_spellings(n)}:
                self._folded.setdefault(_fold(form), n)
            self._last.setdefault(_fold(posixpath.basename(n)), []).append(n)
        self.warnings = []
        self.opf = self._package_document()
        root = self._xml(self.opf) if self.opf else None
        self.base = posixpath.dirname(self.opf or "")
        self.manifest = {}
        self._fallback = {}
        for k, it in enumerate(children(desc(root, "manifest"), "item") if root is not None else ()):
            key = attr(it, "id") or "#%d" % k
            self.manifest.setdefault(key, Item(self.find(attr(it, "href", ""), self.base), (attr(it, "media-type", "") or "").strip(), (attr(it, "properties", "") or "").split()))
            if attr(it, "fallback"):
                self._fallback[key] = attr(it, "fallback")
        spine = desc(root, "spine") if root is not None else None
        self.nav = next((i.name for i in self.manifest.values() if "nav" in i.props and i.name), None)
        self.ncx = self._ncx(spine)
        if not self.manifest:
            self.nav = next((n for n in self.names if re.search(r"(?:^|/)(?:nav|toc)\.x?html?$", n, re.I)), None)
            self.ncx = next((n for n in self.names if n.lower().endswith(".ncx")), None)
        self.order, self.listed = self._reading_order(spine)
        self._metadata(root)
        self._navigation(root)
        if not self.manifest:
            self._order_of_navigation()

    @staticmethod
    def _other_spellings(name):
        if name.isascii():
            return
        for enc in ("utf-8", "cp949", "shift_jis", "gb18030"):
            try:
                yield name.encode("cp437").decode(enc)
            except UnicodeError:
                pass

    def find(self, href, base=""):
        href = (href or "").strip().split("#")[0].replace("\\", "/")
        if not href or re.match(r"[a-z][a-z0-9+.\-]+:", href, re.I):
            return None
        forms = [href, unquote(href)] + ([unquote(href.split("?")[0])] if "?" in href else [])
        for path in [posixpath.join(b, h) for h in forms for b in (base, "")]:
            path = posixpath.normpath(path).lstrip("/")
            name = path if path in self._exact else self._folded.get(_fold(path))
            if name:
                return name
        same = self._last.get(_fold(posixpath.basename(forms[-1]))) or ()
        return same[0] if len(same) == 1 else None

    def _xml(self, name):
        try:
            data = self.z.read(name)
            return parse_xml(_ENTITY.sub(lambda m: b"&#%d;" % name2codepoint[m[1].decode()] if m[1].decode() in name2codepoint else m[0], data))
        except Exception:
            return None

    def page(self, name):
        try:
            return LH.document_fromstring(source(decode(self.z.read(name))))
        except Exception:  # noqa: BLE001
            return None

    def _package_document(self):
        cont = self.find("META-INF/container.xml")
        root = self._xml(cont) if cont else None
        for rf in root.iter() if root is not None else ():
            if ln(rf) == "rootfile" and (attr(rf, "media-type") or "application/oebps-package+xml").strip() == "application/oebps-package+xml":
                name = self.find(attr(rf, "full-path"))
                if name:
                    return name
        return next((n for n in self.names if n.lower().endswith(".opf")), None)

    def _ncx(self, spine):
        ref = self.manifest.get(attr(spine, "toc", "") if spine is not None else "")
        if ref and ref.name and "ncx" in (ref.type + ref.name).lower():
            return ref.name
        return next((i.name for i in self.manifest.values() if i.name and (i.type == "application/x-dtbncx+xml" or i.name.lower().endswith(".ncx"))), None)

    @staticmethod
    def is_page(item):
        return bool(item.name) and (_PAGE_TYPE.search(item.type) is not None or not _OTHER.match(item.type) and _PAGE_NAME.search(item.name) is not None)

    def _reading_order(self, spine):
        first, later, seen = [], [], set()
        for ref in children(spine, "itemref") if spine is not None else ():
            key, hops = attr(ref, "idref"), 0
            while key in self.manifest and not self.is_page(self.manifest[key]) and key in self._fallback and hops < 9:
                key, hops = self._fallback[key], hops + 1
            item = self.manifest.get(key)
            if item is None:
                self.warnings.append("spine names an unknown file: %s" % key)
            elif item.name is None:
                self.warnings.append("missing file: %s" % key)
            elif item.name not in seen:
                seen.add(item.name)
                (later if (attr(ref, "linear") or "").strip().lower() == "no" else first).append(item)
        if not any(map(self.is_page, first + later)):
            first, later = [i for i in self.manifest.values() if self.is_page(i) and "nav" not in i.props], []
            if not first:
                first = [Item(n, "application/xhtml+xml", []) for n in sorted(self.names, key=_natural) if _PAGE_NAME.search(n) and not re.search(r"(?:^|/)(?:nav|toc)\.\w+$", n, re.I)]
            if first:
                self.warnings.append("no usable reading order: %d files read in the order of the package" % len(first))
        return first + later, {i.name for i in first}

    def _order_of_navigation(self):
        rank, last = {}, -1
        for k, e in enumerate(self.toc):
            rank.setdefault(e.name, k)
        for item in self.order:
            last = rank.setdefault(item.name, last)
        self.order.sort(key=lambda item: rank[item.name])

    def _metadata(self, root):
        md = desc(root, "metadata") if root is not None else None
        kinds, found = {}, []
        self.author = self.date = None
        for m in md.iter() if md is not None else ():
            n, t = ln(m), _text(m)
            if n == "meta" and attr(m, "property") == "title-type" and attr(m, "refines"):
                kinds[attr(m, "refines").lstrip("#")] = t.lower()
            elif n == "title" and t:
                found.append((attr(m, "id"), t))
            elif n == "creator" and t and not self.author:
                self.author = t
            elif n == "date" and t:
                self.date = t
        main = next((t for i, t in found if kinds.get(i) == "main"), found[0][1] if found else None)
        self.title = main
        self.titles = [main] + [t for i, t in found if t != main and kinds.get(i, "main") in ("main", "expanded", "short")] if main else []

    def place(self, href, at):
        path, _, anchor = (href or "").strip().partition("#")
        return (self.find(path, posixpath.dirname(at)) if path else at), unquote(anchor)

    def _navigation(self, root):
        self.toc, self.pages, self.marks, self.navtitle = [], [], {}, ""
        nav = self.page(self.nav) if self.nav else None
        if nav is not None:
            self._nav(nav)
        ncx = self._xml(self.ncx) if self.ncx else None
        if ncx is not None:
            self._ncx_text(ncx)
        for ref in children(desc(root, "guide"), "reference") if root is not None and desc(root, "guide") is not None else ():
            name, anchor = self.place(attr(ref, "href"), self.opf)
            if name and not anchor:
                self.marks.setdefault(name, set()).add({"title-page": "titlepage"}.get((attr(ref, "type") or "").lower(), (attr(ref, "type") or "").lower()))

    def _nav(self, doc):
        lists = [(n, _types(n)) for n in doc.iter("nav")]
        toc = next((n for n, t in lists if "toc" in t), None)
        if toc is None:
            toc = next((n for n, t in lists if not t & {"landmarks", "page-list", "pagelist", "loi", "lot", "loa", "lov"} and next(n.iter("ol"), None) is not None), None if lists else doc)
        for li in toc.iter("li") if toc is not None else ():
            own = [c for c in li if isinstance(c.tag, str) and c.tag not in ("ol", "ul")]
            label = " ".join(" ".join([li.text or "", *(_text(c) + " " + (c.tail or "") for c in own)]).split())
            if not label:
                continue
            link = next((a for c in own for a in ([c] if c.tag == "a" else c.iter("a")) if a.get("href")), None)
            name, anchor = self.place(link.get("href"), self.nav) if link is not None else (None, "")
            self.toc.append(Entry(label, max(1, sum(1 for x in li.iterancestors() if x.tag in ("ol", "ul"))), name, anchor))
        for n, t in lists:
            for a in n.iter("a") if t & {"page-list", "pagelist", "landmarks"} else ():
                name, anchor = self.place(a.get("href"), self.nav)
                if name and "landmarks" not in t:
                    self.pages.append((_text(a), name, anchor))
                elif name and not anchor:
                    self.marks.setdefault(name, set()).update(_types(a))

    def _ncx_text(self, root):
        head = desc(root, "docTitle")
        self.navtitle = _text(head) if head is not None else ""
        kinds = ([] if self.toc else ["navPoint"]) + ([] if self.pages else ["pageTarget"])
        for p in root.iter():
            kind = ln(p)
            if kind not in kinds:
                continue
            label = _text(next((c for c in p if ln(c) == "navLabel"), None))
            place = next((c for c in p if ln(c) == "content"), None)
            name, anchor = self.place(attr(place, "src"), self.ncx) if place is not None else (None, "")
            if kind == "pageTarget" and name:
                self.pages.append((label or attr(p, "value", ""), name, anchor))
            elif kind == "navPoint" and label:
                self.toc.append(Entry(label, sum(1 for a in p.iterancestors() if ln(a) == "navPoint") + 1, name, anchor))


_DECL = re.compile(r"^\s*<\?xml[^>]*\?>")
_CDATA = re.compile(r"<!\[CDATA\[(.*?)\]\]>", re.S)
_PREFIX = re.compile(r"""\bxmlns:([\w\-]+)\s*=\s*["']http://www\.w3\.org/1999/xhtml["']""")


def source(text):
    text = _DECL.sub("", text)
    if "<![CDATA[" in text:
        text = _CDATA.sub(lambda m: m[0] if re.search(r"</(?:style|script)", text[m.end():m.end() + 40]) else m[1].replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;"), text)
    m = _PREFIX.search(text[:4000])
    if m:
        text = re.sub(r"(</?)%s:" % re.escape(m[1]), r"\1", text)
    return text
