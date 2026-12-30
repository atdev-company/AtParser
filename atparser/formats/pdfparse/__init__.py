"""Rule-based PDF parser."""
import json

from . import doc as _doc

__all__ = ["parse", "write_files"]


def _text_roundtrip(s):
    s.encode("utf-8")
    return s.replace("\r\n", "\n").replace("\r", "\n")


def parse(path, workers=1, pages=None):
    d, page_mds, page_mds_x, soft, _raw, _laid, _t = _doc.build(path, pages, workers)
    jd = _doc._jfast(d)
    return jd, _text_roundtrip(_doc.doc_md(page_mds_x)), _text_roundtrip(_doc.page_md_text(page_mds, soft))


def write_files(doc, md, page_md, out_dir, stem):
    import os
    os.makedirs(out_dir, exist_ok=True)
    with open(os.path.join(out_dir, stem + ".json"), "w", encoding="utf-8") as f:
        json.dump(doc, f, ensure_ascii=False, indent=1)
    with open(os.path.join(out_dir, stem + ".md"), "w", encoding="utf-8") as f:
        f.write(md)
    with open(os.path.join(out_dir, "page.md"), "w", encoding="utf-8") as f:
        f.write(page_md)
