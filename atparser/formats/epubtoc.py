"""Turns a printed contents page of a book into a nested list."""
import re
import re as _re_hoist
_rx1 = _re_hoist.compile('^\\W*(?:(?:detailed|condensed|brief|short|full|abridged|complete)\\s+)?(?:table\\s+of\\s+contents|contents|목\\s*차|차\\s*례|目\\s*次|目\\s*录|目\\s*錄)\\W*$', 2)
_rx2 = _re_hoist.compile('^(?:[ivxlcdm]{1,8}|[IVXLCDM]{1,8})$')
_rx3 = _re_hoist.compile('^\\W*(?:page|pages|p|pg|pp|쪽|면|페이지|頁|页|seite)\\.?\\W*$', 2)
_rx4 = _re_hoist.compile('^\\s*(\\d{1,3}(?:\\.\\d{1,3}){0,4})(?:[.)]|\\s)\\s*\\S')
_rx5 = _re_hoist.compile('\\s+')
_rx6 = _re_hoist.compile('[A-Za-z]{4,}')
_rx7 = _re_hoist.compile('/\\*.*?\\*/', 16)
_rx8 = _re_hoist.compile('([^{}]+)\\{([^{}]*)\\}')
_rx9 = _re_hoist.compile('(?:[a-z0-9]+)?(?:\\.[\\w-]+)?')
_rx10 = _re_hoist.compile('^\\s*(-?[\\d.]+)\\s*(px|pt|em|rem|ex|ch|in|cm|mm|%)?\\s*$')
_rx11 = _re_hoist.compile('(?<![-\\w])margin\\s*:\\s*([^;]+)')
_rx12 = _re_hoist.compile('(?<![-\\w])margin-left\\s*:')
_rx13 = _re_hoist.compile('(?:^|[\\s_-])(?:mso)?(?:toc|level|lvl|lev|depth|indent|ind|entry|item|contents?)[-_]?(\\d)(?:$|\\s)')
_rx14 = _re_hoist.compile('^(.{0,24}?)\\s+(\\S+)\\s*$')
_rx15 = _re_hoist.compile('\\d')
_rx16 = _re_hoist.compile('[.!?。]\\s*$')
_rx17 = _re_hoist.compile('\\d+')
_rx18 = _re_hoist.compile('^[(\\[（].*[)\\]）]$')

TITLE_RE = _rx1
LEAD = r"(?:\.{3,}|…+|·{3,}|(?:\.\s){3,}|_{3,}|‥+|⋯+|-{4,}|∙{3,}|•{3,})"
ROMAN_RE = _rx2
ARAB = r"\d{1,4}(?:\s*[-–]\s*\d{1,4})?"
BLOCKS = {"p", "div", "ul", "ol", "li", "table", "tr", "section", "nav", "article", "aside", "blockquote", "dl", "dt", "dd", "pre", "figure", "header", "footer", "hr", "h1", "h2", "h3", "h4", "h5", "h6"}
HEADS = {"h1", "h2", "h3", "h4", "h5", "h6"}
HDR_CELL = _rx3
SP2 = "  　   "
NUMBERED = _rx4


def _txt(el):
    return "".join(el.itertext())


def _norm(s):
    return _rx5.sub(" ", s.replace(" ", " ")).strip()


class _Row:
    __slots__ = ("el", "kind", "depth", "title", "page", "paged", "level", "lvl_css", "cells", "hdr", "src_list")

    def __init__(self, el, kind, depth=0):
        self.el, self.kind, self.depth = el, kind, depth
        self.title = ""; self.page = None; self.paged = False; self.level = 0; self.lvl_css = None; self.cells = None; self.hdr = False
        self.src_list = None


def _sem(el):
    a, b, c = el.get("epub:type"), el.get("{http://www.idpf.org/2007/ops}type"), el.get("role")
    if not (a or b or c):
        return set()
    return set(" ".join((a or "", b or "", c or "")).lower().split())


def _is_toc_container(el):
    s = _sem(el)
    return bool(s & {"toc", "doc-toc"}) and el.tag in ("section", "div", "aside", "article", "ol", "ul")


def _has_block(el):
    return any(isinstance(c.tag, str) and c.tag in BLOCKS for c in el.iterdescendants())


def _slots(el):
    out = []

    def rec(e, top):
        out.append((e, "text", e.text or ""))
        for c in e:
            if isinstance(c.tag, str):
                rec(c, False)
            out.append((c, "tail", c.tail or ""))
    rec(el, True)
    return out


def _split_page(el, skip_tags=("ul", "ol")):
    slots = [(o, k, s) for o, k, s in _slots(el)]
    keep = []
    skip = set()
    for sub in el.iter():
        if isinstance(sub.tag, str) and sub is not el and sub.tag in skip_tags:
            skip.add(sub)
    if skip:
        def inside(o, k):
            n = o if k == "text" else o.getparent()
            while n is not None and n is not el:
                if n in skip:
                    return True
                n = n.getparent()
            return False
        keep = [(o, k, s) for o, k, s in slots if not (inside(o, k) or (k == "tail" and o in skip))]
    else:
        keep = slots
    full = "".join(s for _, _, s in keep)
    f = full.rstrip()
    if not f.strip():
        return 0, None, False, keep
    nz = [(o, k, s) for o, k, s in keep if s.strip()]
    own = False
    if len(nz) >= 2 and nz[-1][1] == "text" and nz[-1][0] is not el:
        last = nz[-1][2].strip()
        if re.fullmatch(ARAB, last) or (ROMAN_RE.match(last) and not _rx6.fullmatch(last)):
            own = True
    m = re.match(r"^(?P<t>.*?)(?P<sep>\s*" + LEAD + r"\s*)(?P<pn>" + ARAB + r"|[ivxlcdm]{1,8}|[IVXLCDM]{1,8})\s*$", f, re.S)
    if m and (m.group("pn").isdigit() or re.fullmatch(ARAB, m.group("pn")) or ROMAN_RE.match(m.group("pn"))):
        t = m.group("t").rstrip()
        if t:
            return len(t), m.group("pn"), True, keep
    if own:
        m = re.match(r"^(?P<t>.*?)[\s" + SP2 + r".…·_\-–]*(?P<pn>" + ARAB + r"|[ivxlcdmIVXLCDM]{1,8})\s*$", f, re.S)
        if m and m.group("t").strip():
            return len(m.group("t").rstrip()), m.group("pn"), True, keep
    m = re.match(r"^(?P<t>.*?\S)(?:[" + SP2 + r"]{2,}|\t+|[" + SP2 + r"]\s+[" + SP2 + r"])\s*(?P<pn>" + ARAB + r")\s*$", f, re.S)
    if m:
        return len(m.group("t").rstrip()), m.group("pn"), True, keep
    return len(f), None, False, keep


def _trim(keep, n):
    pos = 0
    for i, (o, k, s) in enumerate(keep):
        if pos >= n:
            new = ""
        elif pos + len(s) <= n:
            new = s
        else:
            new = s[:n - pos]
        pos += len(s)
        if new != s:
            if k == "text":
                o.text = new
            else:
                o.tail = new
    for o, k, s in reversed(keep):
        cur = o.text if k == "text" else o.tail
        if cur and cur.strip():
            ns = cur.rstrip()
            if k == "text":
                o.text = ns
            else:
                o.tail = ns
            break


def _drop_empty(el, row_el):
    for sub in list(row_el.iterdescendants()):
        if isinstance(sub.tag, str) and sub.tag in ("span", "a", "b", "i", "em", "strong", "small", "u", "sup", "sub", "font") and _txt(sub) == "" and not any(
                isinstance(x.tag, str) and x.tag in ("img", "svg", "image", "object") for x in sub.iter()):
            par = sub.getparent()
            if par is None:
                continue
            tail = sub.tail or ""
            prev = sub.getprevious()
            if prev is not None:
                prev.tail = (prev.tail or "") + tail
            else:
                par.text = (par.text or "") + tail
            par.remove(sub)


_CSSL_COMMENT = _rx7
_CSSL_RULE = _rx8
_CSSL_SEL = _rx9
_CSSL_CACHE = {}


def _css_levels(css_text):
    r = _CSSL_CACHE.get(css_text)
    if r is None:
        if len(_CSSL_CACHE) > 256:
            _CSSL_CACHE.clear()
        r = _CSSL_CACHE[css_text] = _css_levels0(css_text)
    return r


def _css_levels0(css_text):
    out = {}
    css = _CSSL_COMMENT.sub("", css_text or "")
    for sel, body in _CSSL_RULE.findall(css):
        v = _px_of(body)
        if v is not None:
            for one in sel.split(","):
                one = one.strip()
                if _CSSL_SEL.fullmatch(one) and one:
                    out[one] = out.get(one, 0) + v if False else v
    return out


_LEN_PX = _rx10


def _len_px(x):
    m = _LEN_PX.match(x or "")
    if not m:
        return None
    v = float(m.group(1)); u = m.group(2) or "px"
    if u == "%":
        return v * 4.0
    return v * {"px": 1, "pt": 1.333, "em": 16, "rem": 16, "ex": 8, "ch": 8, "in": 96, "cm": 37.8, "mm": 3.78}[u]


_PX_PROPS = tuple((prop, re.compile(r"(?<![-\w])" + prop + r"\s*:\s*([^;]+)"))
                  for prop in ("margin-left", "padding-left", "margin-inline-start", "padding-inline-start", "text-indent"))
_PX_MARGIN = _rx11
_PX_MARGIN_LEFT = _rx12


def _px_of(body):
    tot = None
    for prop, _rx in _PX_PROPS:
        m = _rx.search(body)
        if m:
            v = _len_px(m.group(1))
            if v is not None:
                tot = (tot or 0) + v
    m = _PX_MARGIN.search(body)
    if m and not _PX_MARGIN_LEFT.search(body):
        parts = m.group(1).split()
        k = {1: 0, 2: 1, 3: 1, 4: 3}.get(len(parts))
        if k is not None:
            v = _len_px(parts[k])
            if v is not None:
                tot = (tot or 0) + v
    return tot


def _own_px(el, cssmap):
    v = None
    for cls in (el.get("class") or "").split():
        for key in ("." + cls, el.tag + "." + cls):
            if key in cssmap:
                v = (v or 0) + cssmap[key] if False else cssmap[key]
    st = _px_of(el.get("style") or "")
    if st is not None:
        v = st
    if v is None and el.tag in cssmap:
        v = cssmap[el.tag]
    return v


def _class_level(el):
    m = _rx13.search((el.get("class") or "").lower())
    return int(m.group(1)) if m else None


def _flatten(els, rows, state, depth=0, top=None):
    for el in els:
        if state["stop"]:
            return
        if not isinstance(el.tag, str):
            continue
        tag = el.tag
        if tag in ("ul", "ol"):
            for li in el:
                if isinstance(li.tag, str) and li.tag == "li":
                    r = _Row(li, "li", depth)
                    r.src_list = el
                    rows.append(r)
                    for sub in li:
                        if isinstance(sub.tag, str) and sub.tag in ("ul", "ol"):
                            _flatten([sub], rows, state, depth + 1)
                elif isinstance(li.tag, str) and li.tag in ("ul", "ol"):
                    _flatten([li], rows, state, depth + 1)
        elif tag == "table":
            for tr in el.iter("tr"):
                rows.append(_Row(tr, "tr", depth))
        elif tag in HEADS:
            if any(_txt(r.el).strip() for r in rows):
                state["stop"] = True
                return
            continue
        elif tag in ("p", "dd", "dt") or (tag == "div" and not _has_block(el)) or tag in ("li",):
            if not _txt(el).strip():
                if not any(isinstance(x.tag, str) and x.tag in ("img", "svg") for x in el.iter()):
                    continue
            rows.append(_Row(el, "p", depth))
        elif tag in ("div", "section", "nav", "article", "aside", "header") and not (el.text or "").strip():
            _flatten(list(el), rows, state, depth)
        elif tag in ("hr", "br", "a", "span") and not _txt(el).strip():
            continue
        else:
            state["stop"] = True
            return


def _parse_row(r):
    el = r.el
    if r.kind == "tr":
        cells = [c for c in el if isinstance(c.tag, str) and c.tag in ("td", "th")]
        r.cells = cells
        texts = [_norm(_txt(c)) for c in cells]
        nonempty = [t for t in texts if t]
        if not nonempty:
            r.title = ""
            return
        if cells and (len(cells) >= 2 or len(nonempty) == 1) and all(HDR_CELL.match(t) for t in nonempty):
            r.hdr = True
            return
        if len(cells) >= 2 and ((all(c.tag == "th" or HDR_CELL.match(t) or not t for c, t in zip(cells, texts)) and any(HDR_CELL.match(t) for t in texts)) or HDR_CELL.match(texts[-1])):
            r.hdr = True
            return
        last = texts[-1]
        if len(cells) >= 2 and last and (re.fullmatch(ARAB, last) or (ROMAN_RE.match(last) and not _rx6.fullmatch(last))):
            r.page = last; r.paged = True
            r.title = " ".join(t for t in texts[:-1] if t)
        elif len(cells) >= 2 and not last and not any(texts[1:]):
            r.title = " ".join(t for t in texts if t)
        else:
            r.title = " ".join(t for t in texts if t)
            r.paged = False
        return
    n, pg, ok, keep = _split_page(el)
    full = "".join(s for _, _, s in keep)
    _hm = _rx14.match(_norm(full))
    if not ok and HDR_CELL.match(_norm(full)):
        r.hdr = True
        return
    if _hm and HDR_CELL.match(_hm.group(2)) and not _rx15.search(_hm.group(1)) and not ok:
        r.hdr = True
        return
    r.title = _norm(full[:n]) if ok else _norm(full)
    r.page = pg
    r.paged = ok


def _depth_of_number(t):
    m = NUMBERED.match(t)
    return m.group(1).count(".") if m else None


def _levels(rows, cssmap, mode_src):
    if mode_src:
        for r in rows:
            r.level = r.depth
        return
    px = []
    for r in rows:
        v = _own_px(r.el, cssmap)
        if v is None and r.kind == "tr" and r.cells:
            v = _own_px(r.cells[0], cssmap)
        px.append(v)
    if len({round((v or 0) / 6.0) for v in px}) >= 2:
        steps = sorted({round((v or 0) / 6.0) for v in px})
        for r, v in zip(rows, px):
            r.level = steps.index(round((v or 0) / 6.0))
        return
    cl = [_class_level(r.el) for r in rows]
    if len({c for c in cl if c is not None}) >= 2 and sum(c is not None for c in cl) >= 0.8 * len(rows):
        base = min(c for c in cl if c is not None)
        steps = sorted({c for c in cl if c is not None})
        for r, c in zip(rows, cl):
            r.level = steps.index(c) if c is not None else 0
        return
    nd = [_depth_of_number(r.title) for r in rows]
    if len({d for d in nd if d is not None}) >= 2 and sum(d is not None for d in nd) >= 0.6 * len(rows):
        for r, d in zip(rows, nd):
            r.level = d or 0
        return
    heads = [i for i, r in enumerate(rows) if not r.paged and r.title]
    if len(heads) >= 2 and len(heads) * 3 <= len(rows) and all(i + 1 < len(rows) and rows[i + 1].paged for i in heads):
        seen = False
        for r in rows:
            if not r.paged and r.title:
                r.level = 0; seen = True
            else:
                r.level = 1 if seen else 0
    else:
        for r in rows:
            r.level = 0


def _sentence(t):
    return bool(_rx16.search(t)) and len(t.split()) >= 8


def _arab(p):
    m = _rx17.match(p or "")
    return int(m.group(0)) if m else None


def _monotonic(rows):
    nums = [_arab(r.page) for r in rows if r.paged and r.page and r.page[0].isdigit()]
    if len(nums) < 3:
        return len(nums) == sum(1 for r in rows if r.paged)
    ok = sum(1 for a, b in zip(nums, nums[1:]) if b >= a)
    return ok >= 0.75 * (len(nums) - 1)


def _cleanup(el):
    while el is not None and el.tag not in ("body", "html"):
        par = el.getparent()
        if par is None:
            break
        if isinstance(el.tag, str) and el.tag in BLOCKS and not _txt(el).strip() and not any(
                isinstance(x.tag, str) and x.tag in ("img", "svg", "image", "object", "hr") for x in el.iter()):
            tail = el.tail or ""
            prev = el.getprevious()
            if prev is not None:
                prev.tail = (prev.tail or "") + tail
            else:
                par.text = (par.text or "") + tail
            par.remove(el)
            el = par
        else:
            break


def _rewrite(rows, first_el, cssmap, src_in_place, fire):
    from lxml import etree
    paged_rows = [r for r in rows]
    for r in paged_rows:
        if r.hdr:
            continue
        if r.kind == "tr":
            if r.paged and r.cells:
                last = r.cells[-1]
                last.getparent().remove(last)
                r.cells = r.cells[:-1]
            continue
        if r.paged:
            n, pg, ok, keep = _split_page(r.el)
            _trim(keep, n)
            _drop_empty(r.el, r.el)
    if src_in_place:
        for r in rows:
            if r.kind == "li":
                r.el.set("data-atparser-toc", "1")
        return
    ul = etree.Element("ul")
    stack = [ul]
    items = [r for r in rows if not r.hdr and r.title]
    prev = -1
    for r in items:
        lv = min(max(r.level, 0), prev + 1)
        lv = max(lv, 0)
        prev = lv
        while len(stack) > lv + 1:
            stack.pop()
        li = etree.SubElement(stack[-1], "li")
        li.set("data-atparser-toc", "1")
        if r.kind == "tr":
            cs = [c for c in r.cells if _norm(_txt(c))]
            first = True
            for c in cs:
                if not first:
                    last = li[-1] if len(li) else None
                    if last is not None:
                        last.tail = (last.tail or "") + " "
                    else:
                        li.text = (li.text or "") + " "
                first = False
                if c.text:
                    if len(li):
                        li[-1].tail = (li[-1].tail or "") + c.text
                    else:
                        li.text = (li.text or "") + c.text
                for ch in list(c):
                    li.append(ch)
        else:
            if r.el.text:
                li.text = r.el.text
            for ch in list(r.el):
                if isinstance(ch.tag, str) and ch.tag in ("ul", "ol"):
                    continue
                li.append(ch)
        nxt_ul = etree.SubElement(li, "ul")
        stack = stack[:lv + 1] + [nxt_ul]
    for u in list(ul.iter("ul")):
        if len(u) == 0 and u is not ul:
            u.getparent().remove(u)
    anchor = first_el
    while anchor.getparent() is not None and anchor.getparent().tag in ("tbody", "thead", "tfoot", "table", "ul", "ol", "li", "tr"):
        anchor = anchor.getparent()
    par = anchor.getparent()
    par.insert(par.index(anchor), ul)
    for r in rows:
        e = r.el
        p = e.getparent()
        if p is None:
            continue
        tail = e.tail or ""
        prv = e.getprevious()
        if prv is not None:
            prv.tail = (prv.tail or "") + tail
        else:
            p.text = (p.text or "") + tail
        p.remove(e)
        _cleanup(p)


def _region_from(title_el):
    el = title_el
    for _ in range(3):
        sibs = []
        n = el.getnext()
        while n is not None:
            sibs.append(n)
            n = n.getnext()
        if sibs or el.getparent() is None or el.getparent().tag in ("body", "html"):
            return sibs
        el = el.getparent()
    return []


def _single_source_list(rows):
    tops = {id(r.src_list) for r in rows if r.src_list is not None and r.depth == 0}
    return all(r.kind == "li" for r in rows) and len(tops) == 1


def transform(body, css_text, log=None):
    cssmap = _css_levels(css_text)
    done = 0
    consumed = set()
    cands = []
    for el in body.iter():
        if not isinstance(el.tag, str):
            continue
        if _is_toc_container(el):
            cands.append(("cont", el))
        elif el.tag in ("h1", "h2", "h3", "h4", "h5", "h6", "p", "div", "span", "b", "strong", "dt", "header") and len(_txt(el)) < 60 and TITLE_RE.match(_norm(_txt(el))):
            if el.tag in ("div", "header", "span", "b", "strong") and _has_block(el) and el.tag != "header":
                continue
            cands.append(("title", el))
    for kind, el in cands:
        if kind == "cont":
            els = [el]
            anchor_list = None
        else:
            t = el
            while t.tag in ("b", "strong", "span") and t.getparent() is not None and t.getparent().tag in ("p", "div") and len(_norm(_txt(t.getparent()))) < 70:
                t = t.getparent()
            els = _region_from(t)
        rows, state = [], {"stop": False}
        _flatten(els, rows, state)
        idx = [i for i, r in enumerate(rows) if True]
        for r in rows:
            _parse_row(r)
        first = next((i for i, r in enumerate(rows) if r.paged), None)
        if first is None or first > 2 + (0 if kind == "title" else 6):
            continue
        for i in range(first):
            if rows[i].kind == "p" and (len(rows[i].title) > 80 or _sentence(rows[i].title)):
                first = None
                break
        if first is None:
            continue
        run = []
        gap = 0
        for r in rows[:first]:
            if r.hdr or (r.title and not _rx18.match(r.title)):
                run.append(r)
        for r in rows[first:]:
            if r.hdr:
                run.append(r)
                continue
            if r.paged:
                run.append(r); gap = 0
            elif r.title and len(r.title) <= 80 and not _sentence(r.title) and gap < 2:
                run.append(r); gap += 1
            elif not r.title:
                run.append(r)
            else:
                break
        while run and not run[-1].paged:
            run.pop()
        paged = [r for r in run if r.paged]
        if len(paged) < 3 or len(paged) < 0.6 * len([r for r in run if r.title]):
            continue
        if not _monotonic(run):
            continue
        if any(id(r.el) in consumed for r in run):
            continue
        src_only = _single_source_list(run)
        _levels([r for r in run if not r.hdr], cssmap, mode_src=all(r.kind == "li" for r in run if not r.hdr))
        first_el = run[0].el
        _rewrite(run, first_el, cssmap, src_only, log)
        for r in run:
            consumed.add(id(r.el))
        done += 1
        if log is not None:
            log.append({"kind": kind, "rows": len(run), "paged": len(paged), "title": (_norm(_txt(el))[:40])})
    return done
