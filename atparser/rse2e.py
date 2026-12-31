"""Switch for the whole-document Rust path."""
import os
import re
import sys

CHECKED = ("txt", "md", "csv", "html", "msg", "eml", "epub", "pdf", "docx", "doc", "hwpx", "rtf", "hwp", "odt", "xlsx", "xls", "ods", "ppt", "pptx", "odp",)
_e = os.environ.get("ATPARSER_E2E_FMTS")
FMTS = frozenset(CHECKED if _e is None else _e.replace(",", " ").split())
_N = {"htm": "html", "xhtml": "html", "markdown": "md", "xlsm": "xlsx"}


def _norm(f):
    f = (f or "").lower().lstrip(".")
    return _N.get(f, f)


_KNOWN = tuple(x.encode() for x in ("ATPARSER_HEADING_MODEL", "ATPARSER_HEADING_MODEL_KO", "ATPARSER_FIGVLM", "ATPARSER_USE_VLM", "ATPARSER_E2E_FMTS", "ATPARSER_E2E_PDF", "ATPARSER_REUSE_FD", "ATPARSER_GC",
                                         "ATPARSER_TABLE_FORMAT", "ATPARSER_PICTURE_DATA", "ATPARSER_SOFFICE", "ATPARSER_ROOT", "ATPARSER_ATOCR_SRC", "ATPARSER_REQUIRE_PRINT"))
_ENV = getattr(os.environ, "_data", None)


_SEEN = [None, False]
from .figvlm import media as _media, small as _small


def _legacy():
    for mod, flag in (("docx", "_LEGACY_DOC"), ("pptx", "_LEGACY_PPT")):
        m = sys.modules.get(__package__ + ".formats." + mod)
        if m is not None and getattr(m, flag)[0]:
            return True
    return False


def _usual(cfg):
    if cfg or not isinstance(_ENV, dict):
        return False
    if _media.get() is not None or _small.get() is not None or _legacy():
        return False
    if _ENV != _SEEN[0]:
        _SEEN[1] = not any(k.startswith(b"ATPARSER_") and v and k not in _KNOWN and not k.startswith((b"ATPARSER_LO_", b"ATPARSER_MOPD_", b"ATPARSER_PAGE_"))
                           for k, v in _ENV.items())
        _SEEN[0] = dict(_ENV)
    return _SEEN[1]


def _ext(path, fmt):
    return _norm(fmt or os.path.splitext(os.fspath(path))[1])


STATS = {"ok": 0, "bail": 0, "why": {}}


# a comment over several lines in which a mark could be set: it holds a heading line, or it is long
_MD_LONG_NOTE = re.compile(rb"^ {0,3}<!--(?:(?!-->)[^\n])*\n(?:(?:(?!-->).)*?^[ \t]*#{1,6}[ \t]|(?:(?!-->).){300})", re.S | re.M)
_MD_RAW = re.compile(rb"<!--(?:(?!-->).)*?(?:!\[|<img)|<(pre|script|style|textarea)\b(?:(?!</\1).)*?(?:!\[|<img)|(?<!\\)\\(?:!\[|<img)", re.S | re.I)


def _may_write_pictures(data):
    """Cheap test before _MD_RAW: is there anything at all that a picture can be written about in?"""
    if b"<!--" in data or b"\\!" in data or b"\\<" in data:
        return True
    low = data.lower()
    return b"<pre" in low or b"<script" in low or b"<style" in low or b"<textarea" in low


def _md_in_python(path):
    """True for the Markdown files whose handling is not in the Rust reader yet: a table caption, a picture that is only written
    about (comment, raw block, escape), or a first block between "---" lines that is not front matter."""
    try:
        with open(path, "rb") as f:
            data = f.read()
    except OSError:
        return False
    if b"<caption" in data or (b"<!--" in data and _MD_LONG_NOTE.search(data.replace(b"\r", b""))) or ((b"![" in data or b"<img" in data) and _may_write_pictures(data) and _MD_RAW.search(data)):
        return True
    if data.startswith((b"---", b"\xef\xbb\xbf---")):
        from .formats import text
        src = data.decode("utf-8", "replace").replace("\r\n", "\n").replace("\r", "\n")
        return text.front_matter(src)[0] != text.front_matter(src, True)[0]
    return False


def sheet_marks(path, fmt, blocks, mode):
    from . import convert, structure
    from .formats import sheetmark
    saved = structure._FMT[0]
    structure._FMT[0] = fmt
    try:
        hc = lambda name: structure.hconv(None, name)  # noqa: E731
        sheetmark.mark(blocks, lambda: convert._title_property(path, fmt), mode, hc("sheetmarklong"), hc("sheetissuer"), hc("sheetsingle"), hc("sheetorgline"))
    finally:
        structure._FMT[0] = saved
    return [(i, k, b[k]) for i, b in enumerate(blocks) for k in ("ctx_mark", "ctx_cap", "ctx_before", "ctx_glue") if k in b]


def mark_pages(path, fmt, blocks, meta, mode, pages, md_override):
    from . import docmark, slidectx, structure
    saved = structure._FMT[0]
    structure._FMT[0] = fmt
    try:
        tag = slidectx.mark(blocks, mode) if fmt in structure.SLIDE_FMTS else docmark.of(path, fmt, blocks, meta, mode) if fmt in docmark.FMTS else ""
        if not tag:
            return None
        out = slidectx.put([(p, m) for p, m in pages], tag)
        if md_override is not None:
            md_override = docmark.put([(1, md_override)], tag)[0][1]
        return out, md_override
    finally:
        structure._FMT[0] = saved


def mark_csv(path, blocks, mode, in_long):
    from .formats import sheetmark
    keys = ("ctx_before", "ctx_cap")
    sheetmark.mark_csv(blocks, path, mode, in_long)
    return [(i, k, b[k]) for i, b in enumerate(blocks) for k in keys if k in b]


def _pdf_bridge(rs, path, fmt, cfg, want_json, want_page_md, prev):
    if _norm(fmt or "pdf") != "pdf":
        return None
    try:
        with open(path, "rb") as f:
            if f.read(4) != b"%PDF":
                return None
        from .formats import pdf
        r = pdf.read(path, {}, False)
        if not r["passthrough"]["md"].strip():
            return None
    except Exception:
        return None
    return rs.e2e_from_r(path, "pdf", r, cfg, prev, want_json, want_page_md)


def _compact_in_rust(rs):
    from . import compactmd
    python = compactmd.compact

    def compact(text, pictures=True, sheet=False):
        if not sheet and ("<table" in text or "<figure" in text):
            try:
                out = rs.e2e_compact(text, pictures)
            except UnicodeError:
                out = None
            if out is not None:
                return out
        return python(text, pictures, sheet)
    compact.python = python
    compactmd.compact = compact
    if hasattr(rs, "e2e_covered"):
        notes = compactmd.covered

        def covered(text):
            try:
                out = rs.e2e_covered(text)
            except UnicodeError:
                out = None
            return notes(text) if out is None else out
        covered.python = notes
        compactmd.covered = covered
    if hasattr(rs, "e2e_nest"):
        lists = compactmd.nest

        def nest(text):
            try:
                out = rs.e2e_nest(text)
            except UnicodeError:
                out = None
            return lists(text) if out is None else out
        nest.python = lists
        compactmd.nest = nest


def install(g):
    if not FMTS:
        return
    orig = g["_native"]

    def first(path, out_dir, page_md, fmt, cfg, log, trace, use_vlm):
        if isinstance(path, (str, os.PathLike)) and (fmt is None or isinstance(fmt, str)) and _ext(path, fmt) in FMTS and g["_native"] is first:
            g["_native"] = orig
            _load(g)
            return g["_native"](path, out_dir, page_md, fmt, cfg, log, trace, use_vlm)
        return orig(path, out_dir, page_md, fmt, cfg, log, trace, use_vlm)
    g["_native"] = first


def _load(g):
    from . import _nat
    if _nat.rs is None or "e2e" in _nat.RS_OFF or not FMTS:
        return
    try:
        from . import atparser_e2e as rs
    except Exception:  # noqa: BLE001
        return
    _compact_in_rust(rs)
    from . import structure, headtree, trace as tr, figvlm as fvm
    orig = g["_native"]
    MDO = g["_MDO"]
    MdDone = g["_MdDone"]
    rs.e2e_set_tables(structure.HCONV, structure.HCONV_FMT_OFF)
    taken = (dict(structure.HCONV), {k: tuple(v) for k, v in structure.HCONV_FMT_OFF.items()})
    if hasattr(rs, "e2e_prewarm"):
        rs.e2e_prewarm()
    _fmt = structure._FMT
    sg = structure.__dict__

    import json as _json
    from functools import wraps
    from . import docmeta as _dm
    rs.e2e_set_toc(_dm.TOC_WORDS)
    if hasattr(rs, "e2e_pdf_set_paths"):
        import importlib.util
        _sp = importlib.util.find_spec("pypdfium2_raw")
        if _sp and _sp.origin and importlib.util.find_spec("pdfminer"):
            import pdfminer
            rs.e2e_pdf_set_paths(os.path.join(os.path.dirname(pdfminer.__file__), "cmap"), os.path.join(os.path.dirname(_sp.origin), "libpdfium.so"))
    import time as _time

    def _publish(info):
        fl = info.get("flags")
        if fl is not None:
            f, ts24, odtsep, ts, hm2, co, faq, att, ph = fl
            _fmt[0] = f
            for nm, v in (("_TS24", ts24), ("_ODTSEP", odtsep), ("_TS", ts), ("_HM2", hm2), ("_CO", co), ("_FAQ", faq)):
                sg[nm][0] = v
            headtree._ATT_BARE[0] = att
            if ph is not None:
                headtree._PUANUM[0], headtree._HWPFAM[0] = ph

    def _bail():
        STATS["bail"] += 1
        w = rs.e2e_why()[:60]
        STATS["why"][w] = STATS["why"].get(w, 0) + 1

    @wraps(orig)
    def convert(path, out_dir, page_md, fmt, cfg, log, trace, use_vlm):
        if (isinstance(path, (str, os.PathLike)) and _ext(path, fmt) in FMTS and (fmt is None or isinstance(fmt, str))
                and (use_vlm is None or isinstance(use_vlm, bool))
                and trace is None and not tr.ON and not use_vlm and not (hasattr(fvm, "enabled") and fvm.enabled()) and not structure._RFMT
                and _usual(cfg) and structure.HCONV == taken[0] and structure.HCONV_FMT_OFF == taken[1]
                and not (_ext(path, fmt) == "md" and _md_in_python(path))):
            md_only = MDO.get()
            t0 = _time.time()
            raw_path = os.fspath(path)
            if not isinstance(raw_path, str):
                return orig(path, out_dir, page_md, fmt, cfg, log, trace, use_vlm)
            from . import compactmd
            rs.e2e_set_form(compactmd.FORM.get())
            if _ext(path, fmt) == "pdf" and os.environ.get("ATPARSER_E2E_PDF") == "python":
                r = _pdf_bridge(rs, raw_path, fmt, cfg, not md_only, (not md_only) and page_md is not None, _fmt[0])
            else:
                if _ext(path, fmt) == "pdf" and hasattr(rs, "e2e_pdf_set_daemon"):
                    import multiprocessing
                    rs.e2e_pdf_set_daemon(multiprocessing.current_process().daemon)
                r = rs.e2e_convert(raw_path, fmt, cfg, not md_only, (not md_only) and page_md is not None, use_vlm, _fmt[0])
            if r is not None and _norm(r[3]) not in FMTS:
                r = None
            if r is None:
                _bail()
            else:
                md, jb, pm, rfmt, npg, info = r
                if md_only:
                    STATS["ok"] += 1
                    _publish(info)
                    raise MdDone(md)
                STATS["ok"] += 1
                _publish(info)
                stem = os.path.splitext(os.path.basename(path))[0]
                os.makedirs(out_dir, exist_ok=True)
                with open(os.path.join(out_dir, stem + ".json"), "wb") as f:
                    f.write(jb)
                with open(os.path.join(out_dir, stem + ".md"), "w", encoding="utf-8") as f:
                    f.write(md)
                compactmd.keep(os.path.join(out_dir, stem + ".md"), md)
                if page_md:
                    with open(page_md, "w", encoding="utf-8") as f:
                        f.write(pm)
                    compactmd.keep(page_md, pm)
                doc = info["document"] if "document" in info else _json.loads(jb)
                pages = info.get("pages")
                stats = {"format": rfmt, "pages": doc.get("number of pages"), "secs": round(_time.time() - t0, 3),
                         "heading_stage": info["heading_stage"]}
                if rfmt == "pdf" and info.get("flags") is None:
                    del stats["heading_stage"]
                    stats.update(via="embedded", pdf={"route": "embedded", "use_vlm": False},
                                 warnings=info["warnings"])
                if log:
                    log(stats)
                return doc, (list(pages) if pages is not None else None), stats
        return orig(path, out_dir, page_md, fmt, cfg, log, trace, use_vlm)
    g["_native"] = convert
