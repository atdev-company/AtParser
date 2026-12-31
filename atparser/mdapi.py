"""Returns the Markdown text of a document."""
import os


def md_write(blocks, out_dir, stem, meta, page_md=None, page_size=None, n_pages=None, extra=None, finalize=None, skip_md=False):
    from . import emit as _e
    from .convert import _MdDone
    if skip_md:
        return {"number of pages": n_pages or 1}, []
    _NAT, _hcv = _e._NAT, _e._hcv
    if _hcv("hncsym") and _e._fmt_now() in ("hwp", "hwpx"):
        from .hncsym import clean as _hnc_clean
        blocks = _hnc_clean(blocks)
    elif _hcv("puacirc"):
        _pb = _NAT.engine.puacirc(blocks) if _NAT.engine is not None and "pua" not in _NAT.OFF and blocks is not None else None
        blocks = _pb if _pb is not None else _e._puacirc(blocks)
    E = _e.Emitter(page_size)
    E.dot_min = None
    if _hcv("dotitem"):
        from .structure import _FMT as _F
        if _F[0] in ("hwp", "hwpx", "docx", "odt", "rtf", "doc"):
            ds = [_e._dotted(b.get("text")) for b in blocks if b.get("t") == "p" and b.get("role", "paragraph") == "paragraph" and not b.get("list")]
            ds = [d for d in ds if d is not None]
            if len(ds) >= 2:
                E.dot_min = min(ds)
            E.dot_list = True
    pages = {}
    order = []
    for b in blocks:
        if b["t"] == "break":
            continue
        p = b.get("page", 1)
        if not order or order[-1][0] != p:
            order.append((p, []))
        order[-1][1].append(b)
    _e._TBRK.clear()
    for _k, (p, bl) in enumerate(order):
        pages.setdefault(p, []).extend(E.blocks_md(bl))
        if bl[0].get("t") == "table" and bl[0].get("cont"):
            _e._TBRK.add(p)
    from .structure import _FMT as _NF
    if _NF[0] in ("odt", "docx", "rtf", "doc", "pptx") and (_hcv("leadnest") or _hcv("alphanest")):
        _e.nest_pages(pages, sorted(pages), _hcv("leadnest"), _hcv("alphanest"))
    if _NF[0] in ("hwp", "hwpx", "docx", "doc", "txt") and _hcv("clauselist"):
        pages.update(_e.clause_pages(pages))
    npg = n_pages or (max(pages) if pages else 1)
    page_mds = [(p, "\n\n".join(m for m in pages.get(p, []) if m.strip())) for p in range(1, npg + 1)]
    if _hcv("figstd"):
        from .stdmark import add_ids as _add_ids
        _cnt = {}
        page_mds = [(p, _add_ids(m, _NF[0] or "doc", _cnt, _hcv("figlegacyid"))) for p, m in page_mds]
    from . import slidectx as _sx
    if _sx.TAG.get():
        page_mds = _sx.put(page_mds, _sx.TAG.get())
    raise _MdDone("\n\n".join(m for _, m in page_mds if m) + "\n")


def to_markdown(path, fmt=None, cfg=None, use_vlm=None, *, mode="parser", model=None):
    """Return the Markdown of the document at path, without writing files."""
    from . import compactmd
    kind, cfg = compactmd.split_cfg(cfg)
    tok = compactmd.FORM.set(kind != "html" and mode == "parser" and not use_vlm and not (cfg and cfg.get("use_vlm")))
    try:
        md = _to_markdown(path, fmt, cfg, use_vlm, mode=mode, model=model)
        from .structure import _FMT
        if _FMT[0] in compactmd.INLINE and os.environ.get("ATPARSER_PICTURE_DATA") != "1":
            md = compactmd.short_sources(md, _FMT[0])
        sheet = compactmd.is_sheet(_FMT[0])
        done = sheet and compactmd.FORM.get()
    finally:
        compactmd.FORM.reset(tok)
    kind = compactmd.chosen(kind, _FMT[0])
    if done and kind == "compact_tables":
        return md
    if kind != "html":
        md = compactmd.covered(compactmd._images(md, compactmd._fences(md), 0) if done else compactmd.compact(md, kind == "compact", sheet))
    return md if _FMT[0] == "md" else compactmd.nest(md)


def _to_markdown(path, fmt=None, cfg=None, use_vlm=None, *, mode="parser", model=None):
    from . import convert as _cv
    if mode != "parser" or use_vlm or (cfg and cfg.get("use_vlm")):
        import shutil
        import tempfile
        d = tempfile.mkdtemp(prefix="atparser_md_")
        try:
            _cv._convert_html(path, d, fmt=fmt, cfg=cfg, log=None, use_vlm=use_vlm, mode=mode, model=model)
            stem = os.path.splitext(os.path.basename(path))[0]
            with open(os.path.join(d, stem + ".md"), encoding="utf-8") as f:
                return f.read()
        finally:
            shutil.rmtree(d, ignore_errors=True)
    tok = _cv._MDO.set(True)
    try:
        _cv._convert_html(path, "/", None, fmt, cfg, None, None, use_vlm)
    except _cv._MdDone as e:
        return e.md
    finally:
        _cv._MDO.reset(tok)
    raise RuntimeError("atparser.to_markdown: the conversion ended without a markdown text")
