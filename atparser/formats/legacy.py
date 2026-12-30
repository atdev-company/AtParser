"""Reader entry for legacy binary Office files."""
import glob
import os
import shutil
import struct
import subprocess
import tempfile

import olefile

from ..trace import fire
import re as _re_hoist
_rx1 = _re_hoist.compile('\\x13[^\\x13\\x14\\x15]*\\x14([^\\x13\\x15]*)\\x15')
_rx2 = _re_hoist.compile('\\x13[^\\x15]*\\x15')


def _find_soffice():
    p = os.environ.get("ATPARSER_SOFFICE")
    if p:
        return p
    p = shutil.which("soffice") or shutil.which("libreoffice")
    if p:
        return os.path.realpath(p)
    found = sorted(glob.glob("/opt/libreoffice*/program/soffice"))
    return found[-1] if found else ""


SOFFICE = _find_soffice()
NO_SOFFICE = "LibreOffice was not found: install it or set ATPARSER_SOFFICE to the soffice program"
TARGET = {"doc": ("docx", "docx:MS Word 2007 XML"), "ppt": ("pptx", "pptx:Impress MS PowerPoint 2007 XML"),
          "xls": ("xlsx", "xlsx:Calc MS Excel 2007 XML"),
          "hwp3": ("docx", "docx:MS Word 2007 XML")}


from ..figvlm import figvlm_on, media as _pictures  # noqa: E402

def _drawing(r):
    from .. import drawlabels
    from ..structure import hconv
    return hconv(None, "drawlabels") and drawlabels.found(r["blocks"])


def via_libreoffice(path, fmt):
    if not os.path.exists(SOFFICE):
        return None
    ext, filt = TARGET[fmt]
    d = tempfile.mkdtemp(prefix="atparser_lo_")
    try:
        src = os.path.join(d, "in." + ("hwp" if fmt == "hwp3" else fmt))
        shutil.copy(path, src)
        out = os.path.join(d, "in." + ext)
        from . import lod
        if not lod.convert(SOFFICE, src, out, filt.split(":", 1)[1]):
            if os.path.exists(out):
                os.unlink(out)
            subprocess.run([SOFFICE, "--headless", "-env:UserInstallation=file://%s/prof" % d, "--convert-to", filt,
                            "--outdir", d, src], capture_output=True, timeout=300)
        if not os.path.exists(out) or os.path.getsize(out) == 0:
            return None
        from . import docx, pptx, xlsx
        from .. import figvlm as _fv
        if _fv.media.get() is not None:
            _fv.harvest_legacy_zip(out)
        docx._LEGACY_DOC[0] = (fmt == "doc")
        pptx._LEGACY_PPT[0] = (fmt == "ppt")
        try:
            r = {"docx": docx, "pptx": pptx, "xlsx": xlsx}[ext].read(out)
            if ext == "docx" and _drawing(r):
                r = docx.read_py(out)
        finally:
            docx._LEGACY_DOC[0] = False
            pptx._LEGACY_PPT[0] = False
        r.setdefault("warnings", []).append("converted with LibreOffice (%s -> %s)" % (fmt, ext))
        return r
    except Exception as e:  # noqa: BLE001
        fire("r-legacy-lo-fail", str(e))
        return None
    finally:
        shutil.rmtree(d, ignore_errors=True)


def xls_native(path):
    import xlrd
    from .xlsx import XlsxReader, fmt_number
    bk = xlrd.open_workbook(path, formatting_info=True, on_demand=True)
    from .xlsx import _szbold
    lay = XlsxReader.__new__(XlsxReader)
    lay._sheethead = True
    blocks, page, warnings, per = [], 0, [], []
    for sh in bk.sheets():
        if sh.visibility != 0:
            warnings.append("hidden sheet skipped: %s" % sh.name)
            continue
        page += 1
        cells, bold, ghost = {}, {}, set()
        hrows = {r for r, info in sh.rowinfo_map.items() if info.hidden}
        hcols = {c for c, info in sh.colinfo_map.items() if info.hidden}
        for r in range(sh.nrows):
            for c in range(sh.ncols):
                cell = sh.cell(r, c)
                if cell.ctype in (xlrd.XL_CELL_EMPTY, xlrd.XL_CELL_BLANK):
                    if cell.ctype == xlrd.XL_CELL_BLANK and cell.xf_index is not None and cell.xf_index < len(bk.xf_list):
                        bd = bk.xf_list[cell.xf_index].border
                        if (bd.left_line_style or bd.right_line_style) and (bd.top_line_style or bd.bottom_line_style):
                            ghost.add((r, c))
                    continue
                xf = bk.xf_list[cell.xf_index] if cell.xf_index is not None and cell.xf_index < len(bk.xf_list) else None
                fmt = bk.format_map[xf.format_key].format_str if xf is not None and xf.format_key in bk.format_map else "General"
                if cell.ctype == xlrd.XL_CELL_NUMBER or cell.ctype == xlrd.XL_CELL_DATE:
                    txt, kind = fmt_number(cell.value, fmt, bk.datemode == 1), "n"
                elif cell.ctype == xlrd.XL_CELL_BOOLEAN:
                    txt, kind = ("TRUE" if cell.value else "FALSE"), "b"
                elif cell.ctype == xlrd.XL_CELL_ERROR:
                    txt, kind = xlrd.error_text_from_code.get(cell.value, "#ERR"), "e"
                else:
                    txt, kind = str(cell.value), "s"
                if txt.strip():
                    cells[(r, c)] = (txt.strip(), kind)
                    font = bk.font_list[xf.font_index] if xf is not None and xf.font_index < len(bk.font_list) else None
                    bold[(r, c)] = _szbold(bool(font and font.bold), (font.height / 20.0) if font is not None and font.height else None)
        merges = [(r0, c0, r1 - 1, c1 - 1) for (r0, r1, c0, c1) in sh.merged_cells]
        sb = [{"t": "p", "text": sh.name, "role": "paragraph", "outline": 1, "style": {"bold": True}, "page": page}]
        sb.extend(lay.regions(cells, merges, bold, {}, page, hrows, hcols, (), ghost))
        per.append(sb)
    from .xlsx import drop_blank_sheets
    for sb in drop_blank_sheets(per):
        blocks.extend(sb)
    return {"blocks": blocks, "meta": {"title": None, "author": None, "creation date": None, "modification date": None},
            "n_pages": max(1, page), "page_wh": None, "comments": [], "warnings": warnings + ["native xlrd"],
            "cfg": {"implicit_headings": False, "no_degen": True}}


def doc_text(path):
    ole = olefile.OleFileIO(path)
    wd = ole.openstream("WordDocument").read()
    flags = struct.unpack_from("<H", wd, 0x0A)[0]
    if flags & 0x0100:
        raise ValueError("encrypted DOC")
    table = ole.openstream("1Table" if flags & 0x0200 else "0Table").read()
    fc_clx, lcb_clx = struct.unpack_from("<II", wd, 0x01A2)
    clx = table[fc_clx:fc_clx + lcb_clx]
    i = 0
    while i < len(clx) and clx[i] == 0x01:
        i += 3 + struct.unpack_from("<H", clx, i + 1)[0]
    if i >= len(clx) or clx[i] != 0x02:
        raise ValueError("no piece table")
    lcb = struct.unpack_from("<I", clx, i + 1)[0]
    plc = clx[i + 5:i + 5 + lcb]
    n = (lcb - 4) // 12
    cps = struct.unpack_from("<%dI" % (n + 1), plc, 0)
    out = []
    for k in range(n):
        pcd = plc[4 * (n + 1) + 8 * k:4 * (n + 1) + 8 * k + 8]
        fc = struct.unpack_from("<I", pcd, 2)[0]
        length = cps[k + 1] - cps[k]
        if fc & 0x40000000:
            off = (fc & 0x3FFFFFFF) // 2
            out.append(wd[off:off + length].decode("cp1252", "replace"))
        else:
            out.append(wd[fc:fc + 2 * length].decode("utf-16-le", "replace"))
    return "".join(out)


def doc_native(path):
    import re
    text = doc_text(path)
    text = _rx1.sub(r"\1", text)
    text = _rx2.sub("", text)
    blocks = []

    def para(t):
        t = t.replace("\x0b", "\n").replace("\x0c", "").replace("\x01", "").replace("\x08", "").strip()
        if t:
            blocks.append({"t": "p", "text": t, "role": "paragraph", "style": {}, "page": 1})

    def table(rows):
        grid = [[{"r": i, "c": j, "rs": 1, "cs": 1, "header": False,
                  "kids": [{"t": "p", "text": c.strip(), "role": "paragraph", "style": {}}] if c.strip() else []}
                 for j, c in enumerate(r)] for i, r in enumerate(rows) if r]
        if grid:
            blocks.append({"t": "table", "rows": grid, "ncols": max(len(r) for r in grid), "kind": "native", "page": 1})
    paras = text.split("\r")
    rows, row, cell, prev_mark = [], [], [], False
    for p in paras:
        if "\x07" not in p and not cell and not row:
            if rows:
                table(rows)
                rows = []
            para(p)
            continue
        segs = p.split("\x07")
        for k, sg in enumerate(segs):
            if k < len(segs) - 1:
                cell.append(sg)
                txt = "\n".join(x for x in cell if x.strip())
                if not txt and prev_mark and not sg:
                    rows.append(row)
                    row = []
                else:
                    row.append(txt)
                cell = []
                prev_mark = True
            else:
                if sg:
                    cell.append(sg)
                    prev_mark = False
    if row:
        rows.append(row)
    if rows:
        table(rows)
    return {"blocks": blocks, "meta": {"title": None, "author": None, "creation date": None, "modification date": None},
            "n_pages": 1, "page_wh": None, "comments": [], "warnings": ["native MS-DOC text (no styles)"]}


def ppt_native(path):
    ole = olefile.OleFileIO(path)
    data = ole.openstream("PowerPoint Document").read()
    SKIP = {0x03F8, 0x03F0, 0x0FC9, 0x1006}

    def collect(buf, start, end, out, state):
        i = start
        while i + 8 <= end:
            ver_inst, rtype, rlen = struct.unpack_from("<HHI", buf, i)
            body = i + 8
            stop = min(end, body + rlen)
            if ver_inst & 0x0F == 0x0F:
                if rtype not in SKIP:
                    if rtype == 0x03EE:
                        state["page"] += 1
                    collect(buf, body, stop, out, state)
            elif rtype == 0x0F9F and body + 4 <= len(buf):
                state["title"] = struct.unpack_from("<I", buf, body)[0] in (0, 6)
            elif rtype in (0x0FA0, 0x0FA8) and state["page"] > 0:
                raw = buf[body:stop]
                t = raw.decode("utf-16-le", "replace") if rtype == 0x0FA0 else raw.decode("cp1252", "replace")
                for k, line in enumerate(t.replace("\x0b", "\n").split("\r")):
                    if line.strip():
                        b = {"t": "p", "text": line.strip(), "role": "paragraph", "style": {}, "page": state["page"]}
                        if state["title"] and k == 0:
                            b["outline"] = 1
                        out.append(b)
                state["title"] = False
            i = body + rlen
    blocks, st = [], {"page": 0, "title": False}
    collect(data, 0, len(data), blocks, st)
    return {"blocks": blocks, "meta": {"title": None, "author": None, "creation date": None, "modification date": None},
            "n_pages": max(1, st["page"]), "page_wh": None, "comments": [], "warnings": ["native MS-PPT text atoms"],
            "cfg": {"implicit_headings": False}}


def read_fmt(path, fmt):
    if fmt == "xls" and os.environ.get("ATPARSER_XLS_NATIVE", "1") != "0" and os.environ.get("ATPARSER_LEGACY_NATIVE") != "1":
        try:
            from . import xls_native as _xls_native
            return _xls_native.read(path)
        except Exception as e:  # noqa: BLE001
            fire("r-xls-native-fallback", repr(e)[:200])
    if fmt == "ppt" and os.environ.get("ATPARSER_PPT_NATIVE", "1") != "0" and os.environ.get("ATPARSER_LEGACY_NATIVE") != "1" \
            and not figvlm_on() and _pictures.get() is None:
        try:
            from . import ppt_native as _ppt_native
            return _ppt_native.read(path)
        except Exception as e:  # noqa: BLE001
            fire("r-ppt-native-fallback", repr(e)[:200])
    if fmt == "doc" and os.environ.get("ATPARSER_DOC_NATIVE", "1") != "0" and os.environ.get("ATPARSER_LEGACY_NATIVE") != "1":
        try:
            from . import doc_native as _doc_native
            r = (_doc_native.read_py if _doc_native.has_button(path) or _doc_native._header_pictures() else _doc_native.read)(path)
            return _doc_native.read_py(path, py=True) if _drawing(r) or _doc_native.has_hf_text(path) else r
        except Exception as e:  # noqa: BLE001
            fire("r-doc-native-fallback", repr(e)[:200])
    if os.environ.get("ATPARSER_LEGACY_NATIVE") != "1":
        r = via_libreoffice(path, fmt)
        if r is not None:
            return r
    fallback = {"xls": xls_native, "doc": doc_native, "ppt": ppt_native}[fmt]
    if os.path.exists(SOFFICE) or os.environ.get("ATPARSER_LEGACY_NATIVE") == "1":
        return fallback(path)
    try:
        r = fallback(path)
    except Exception as e:  # noqa: BLE001
        raise RuntimeError("%s file: the built-in reader cannot read it (%s). %s" % (fmt, e, NO_SOFFICE)) from e
    r.setdefault("warnings", []).append("reduced built-in %s reader used. %s" % (fmt, NO_SOFFICE))
    return r


def read_hwp3(path):
    r = via_libreoffice(path, "hwp3")
    if r is None:
        raise ValueError("HWP 3.x: LibreOffice conversion unavailable or failed" + ("" if os.path.exists(SOFFICE) else ". " + NO_SOFFICE))
    return r
