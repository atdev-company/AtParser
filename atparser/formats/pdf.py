"""Reader entry for PDF files."""
import os
import re

META_KEYS = ("title", "author", "creation date", "modification date")


def options(cfg=None):
    cfg = cfg or {}
    route = cfg.get("pdf_route") or os.environ.get("ATPARSER_PDF_ROUTE", "embedded")
    if route not in ("embedded", "inprocess"):
        raise ValueError("pdf_route must be 'embedded', not %r" % route)
    return {"pdf_workers": int(cfg.get("pdf_workers") or os.environ.get("ATPARSER_PDF_WORKERS", "2"))}


def run_embedded(path, workers=1):
    from . import pdfparse
    try:
        return pdfparse.parse(path, workers=workers)
    except Exception as e:  # noqa: BLE001
        import traceback
        raise RuntimeError("PDF parser failed: %s" % traceback.format_exc()[-500:]) from e


def _embed_blocks(md):
    return [{"t": "p", "text": t.strip(), "role": "paragraph", "style": {}, "page": 1}
            for t in md.split("\n\n") if t.strip() and not t.strip().startswith("<")]


_GM_LAB = re.compile(r"^(?:\(?\s*(?:수\s*신\s*자?|참\s*조|경\s*유|제\s*목)\s*\)?\s*)+$")
_GM_SIG = re.compile(r"^[가-힣()·\s]{3,30}(?:장|대표|대표이사)$")
_GM_END = re.compile(r"(?:끝\.?$|\d{4}\s*[.년]\s*\d{1,2}\s*[.월]\s*\d{1,2}\s*[.일]?\s*$)")
_GM_H = re.compile(r"^(#{1,6})\s+(.*\S)\s*$")


def _gongmun(md):
    from .. import structure
    if not structure.hconv(None, "pdfgongmun") or not md:
        return md
    lines = md.split("\n")
    para = [i for i, ln in enumerate(lines) if ln.strip() and not ln.lstrip().startswith(("<", "|"))]
    txt = lambda i: re.sub(r"^#{1,6}\s+", "", lines[i].strip())
    first = para[:16]
    if not any(re.match(r"^수\s*신", txt(i)) for i in first[:10]):
        for k, i in enumerate(para):
            m = _GM_H.match(lines[i])
            if m and k > 1 and _GM_SIG.match(re.sub(r"\s+", " ", m.group(2))) and _GM_END.search(txt(para[k - 1])) \
                    and re.match(r"^위와\s*같이", txt(para[k - 2])):
                lines[i] = m.group(2)
        return "\n".join(lines)
    subj = None
    for i in first:
        m = _GM_H.match(lines[i])
        if m:
            t = re.sub(r"\s+", " ", m.group(2))
            if re.match(r"^제\s*목\b", t) or (not _GM_LAB.match(t) and len(t.replace(" ", "")) >= 20):
                subj = i
                break
    if subj is None:
        subj = 0
    for k, i in enumerate(para):
        m = _GM_H.match(lines[i])
        if not m:
            continue
        t = re.sub(r"\s+", " ", m.group(2))
        n = len(t.replace(" ", ""))
        if (k < 16 and _GM_LAB.match(t)) or (i < subj and n < 20):
            lines[i] = m.group(2)
        elif k > 0 and _GM_SIG.match(t) and _GM_END.search(txt(para[k - 1])):
            lines[i] = m.group(2)
    return "\n".join(lines)


def _result(doc, md, page_md, warnings, info):
    md, page_md = _gongmun(md), _gongmun(page_md)
    return {"blocks": _embed_blocks(md), "meta": {k: doc.get(k) for k in META_KEYS},
            "n_pages": doc.get("number of pages", 1), "page_wh": None, "comments": [], "warnings": warnings,
            "passthrough": {"json": doc, "md": md, "page_md": page_md, "info": info}}


def read(path, cfg=None, use_vlm=None):
    o = options(cfg)
    doc, md, page_md = run_embedded(path, o["pdf_workers"])
    return _result(doc, md, page_md, ["parsed by the built-in PDF parser"], {"route": "embedded", "use_vlm": False})
