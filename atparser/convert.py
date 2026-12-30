"""Detects the file format and converts a document to JSON and Markdown."""
import gc as _gc
import os
import re
import threading as _threading
import time
import zipfile

from . import fcache as _fc
from . import _nat as _NAT
from . import drawlabels, structure, textenc
from .emit import write_outputs, _dump_plain
import re as _re_hoist
_rx1 = _re_hoist.compile('^([!-9;-~]+):[ \\t]*(.*)$')
_rx2 = _re_hoist.compile('^\\s*\\|?\\s*:?-{3,}:?\\s*(\\|\\s*:?-{3,}:?\\s*)*\\|?\\s*$')
_rx3 = _re_hoist.compile('^ {0,3}#{1,6}[ \\t]+\\S')
_rx4 = _re_hoist.compile('^\\s*(?:[-*+]|\\d{1,3}[.)])[ \\t]+\\S')
_rx5 = _re_hoist.compile('^\\s*(?:```|~~~)')
_rx6 = _re_hoist.compile('\\[[^\\]\\n]+\\]\\([^)\\s]+\\)')
_rx7 = _re_hoist.compile('(?:\\*\\*|__)[^\\s*_][^\\n]*?[^\\s*_](?:\\*\\*|__)|(?<![*\\w])\\*[^\\s*][^\\n*]*[^\\s*]\\*(?![*\\w])')
_rx8 = _re_hoist.compile('^\\s*\\|?\\s*:?-{3,}:?\\s*(?:\\|\\s*:?-{3,}:?\\s*)+\\|?\\s*$|^\\s*\\|\\s*:?-{3,}:?\\s*\\|?\\s*$')
_rx9 = _re_hoist.compile('^(?:={3,}|-{3,})\\s*$')
_rx10 = _re_hoist.compile('^ {0,3}>[ \\t]?\\S')
_rx11 = _re_hoist.compile('\\W+')
_rx12 = _re_hoist.compile('\\s+')
_rx13 = _re_hoist.compile('[^\\W\\d_]')
_rx14 = _re_hoist.compile('^\\s*(?:\\(?\\d+[.)\\-]|\\(?[A-Za-z][.)]\\s|\\(?[ivxIVX]{1,4}[.)]\\s|(?:section|part|chapter|appendix|제)\\s*\\d)', 2)
_rx15 = _re_hoist.compile('[:\\uff1a?\\uff1f\\u2026]\\s*$')
_rx16 = _re_hoist.compile('^\\s*[\\[(\\uff08\\u3010<]')
_rx17 = _re_hoist.compile('^\\s*\\(?([a-z])[.)]+[\\s\\u00a0]+\\S')
_rx18 = _re_hoist.compile('(and|or|and/or)[.;]?', 2)
_rx19 = _re_hoist.compile('[:,]\\s*$')
_rx20 = _re_hoist.compile('\\s*\\(?\\d+[.)]\\s')
_rx21 = _re_hoist.compile('\\s*\\(?\\d+[.)]')
_rx22 = _re_hoist.compile('[가-힣ㄱ-ㆎ]')

OLE_MAGIC = b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"


_TXT_EXTS = ("md", "markdown", "txt", "csv", "tsv", "eml", "htm", "html", "xhtml")
_SNIFF_SKIP_EXTS = frozenset(("pdf", "rtf", "hwp", "hwpx", "hwp3", "docx", "pptx", "xlsx", "xlsm", "doc", "ppt", "xls", "odt", "odp",
                              "ods", "ott", "ots", "otp", "epub", "msg", "json", "xml", "hml", "png", "jpg", "jpeg", "tif", "tiff",
                              "bmp", "gif", "webp", "zip", "ole"))
_SNIFF_N = 65536


_CTRL_RX = re.compile("[\\x00-\\x08\\x0e-\\x1f\\x7f-\\x84\\x86-\\x9f]")


_ISO2022_RX = re.compile("\x1b(?:\\$(?:[@AB]|\\([CDOPQ]|\\)[ACGE]|\\*H|\\+[I-M])|\\([BJI]|[NO])")
_ISO2022_SO = re.compile("\x1b\\$[)*+]")


def _without_iso2022(text):
    if "\x1b" not in text:
        return text
    out = _ISO2022_RX.sub("", text)
    if _ISO2022_SO.search(text):
        out = out.replace("\x0e", "").replace("\x0f", "")
    return out


def _txt_head(path):
    raw = _fc.read(path, _SNIFF_N + 1)
    trunc = len(raw) > _SNIFF_N
    raw = raw[:_SNIFF_N]
    if not raw:
        return "", False
    text = None
    if raw[:2] in (b"\xff\xfe", b"\xfe\xff"):
        text = raw.decode("utf-16", "ignore")
    elif structure.hconv(None, "enccompare") and (text := textenc.head(raw[3:] if raw.startswith(b"\xef\xbb\xbf") else raw, trunc)) is not None:
        return text, trunc
    elif b"\x00" in raw:
        ev, od = raw[0::2], raw[1::2]
        ne, no = ev.count(0), od.count(0)
        if len(raw) >= 4 and max(ne, no) >= 0.3 * len(ev) and min(ne, no) <= 0.02 * len(ev):
            text = raw.decode("utf-16-le" if no > ne else "utf-16-be", "ignore")
        else:
            return None
    else:
        if raw.startswith(b"\xef\xbb\xbf"):
            raw = raw[3:]
        from .formats.html import japanese
        for enc in ("utf-8", "cp949"):
            if enc == "cp949" and (text := japanese(raw, 1 if trunc else 0)) is not None:
                break
            for cut in (0, 1, 2, 3):
                b = raw[:len(raw) - cut] if (trunc and cut) else raw
                try:
                    text = b.decode(enc)
                    break
                except UnicodeDecodeError:
                    if not trunc:
                        break
            if text is not None:
                break
        if text is None:
            hi = sum(1 for x in raw if x >= 0x80)
            if hi > 0.3 * len(raw):
                return None
            text = raw.decode("latin-1")
    counted = _without_iso2022(text) if structure.hconv(None, "iso2022") else text
    ctrl = len(_CTRL_RX.findall(counted))
    if ctrl > 0.02 * max(len(text), 1):
        return None
    return text, trunc


_EML_STD = {"received", "message-id", "mime-version", "return-path", "from", "to", "cc", "bcc", "subject", "date", "content-type",
            "content-transfer-encoding", "reply-to", "sender", "in-reply-to", "references", "delivered-to", "x-mailer",
            "user-agent", "content-disposition", "list-id", "x-originating-ip"}
_EML_STRONG = {"received", "message-id", "mime-version", "return-path"}
_EML_PREFIX = ("x-", "arc-", "dkim-", "authentication-", "list-", "resent-", "thread-", "content-", "mime-", "original-", "received-",
               "return-", "disposition-", "errors-", "precedence", "importance", "priority", "organization", "newsgroups", "path",
               "lines", "xref", "message-", "in-reply", "sender", "envelope-", "delivered-", "auto-submitted", "keywords", "comments")
_EML_HDR = _rx1


def _is_eml(text):
    text = text.lstrip("﻿ \t\r\n")
    names, n = set(), 0
    prev = False
    for line in text.split("\n")[:200]:
        line = line.rstrip("\r")
        if line == "":
            break
        if line[0] in " \t":
            if not prev:
                return False
            continue
        if line.startswith("From ") and n == 0:
            prev = False
            continue
        m = _EML_HDR.match(line)
        if not m:
            return False
        names.add(m.group(1).lower())
        n += 1
        prev = True
    else:
        return False
    std = names & _EML_STD
    mailish = sum(1 for nm in names if nm in _EML_STD or nm.startswith(_EML_PREFIX))
    if mailish < 0.8 * len(names):
        return False
    return len(std) >= 3 and (bool(std & _EML_STRONG) or {"from", "date"} <= std)


def _csv_delim(text, trunc):
    import csv
    import io
    from collections import Counter
    if trunc and "\n" in text:
        text = text[:text.rfind("\n") + 1]
    lines = [ln for ln in text.splitlines() if ln.strip()]
    if len(lines) < 2:
        return None
    best = None
    for d in (",", "\t", ";", "|"):
        if d == "|":
            if sum(1 for ln in lines if ln.lstrip().startswith("|")) > 0.5 * len(lines):
                continue
            if any(_rx2.match(ln) for ln in lines):
                continue
        try:
            rows = [r for r in csv.reader(io.StringIO(text, newline=""), delimiter=d, strict=True, skipinitialspace=True) if any(c.strip() for c in r)]
        except csv.Error:
            continue
        if len(rows) < 2:
            continue
        cnt = Counter(len(r) for r in rows)
        mode, mc = cnt.most_common(1)[0]
        if mode < 2 or mc < 0.9 * len(rows):
            continue
        key = (mode, mc / len(rows))
        if best is None or key > best[0]:
            best = (key, d)
    return best[1] if best else None


_MD_HEAD = _rx3
_MD_LIST = _rx4
_MD_FENCE = _rx5
_MD_LINK = _rx6
_MD_EMPH = _rx7
_MD_SEP = _rx8
_MD_SETEXT = _rx9
_MD_QUOTE = _rx10


def _is_md(text):
    lines = text.splitlines()
    kinds, hl, fence = set(), 0, 0
    for i, ln in enumerate(lines):
        if _MD_FENCE.match(ln):
            fence += 1
        elif _MD_HEAD.match(ln):
            kinds.add("h")
            hl += 1
        elif _MD_LIST.match(ln):
            kinds.add("l")
            hl += 1
        elif _MD_SEP.match(ln) and i > 0 and "|" in lines[i - 1]:
            kinds.add("t")
        elif _MD_SETEXT.match(ln) and i > 0 and lines[i - 1].strip() and not lines[i - 1].startswith(("-", "=", "|")) and len(lines[i - 1]) < 120:
            kinds.add("s")
        elif _MD_QUOTE.match(ln):
            kinds.add("q")
        if _MD_LINK.search(ln):
            kinds.add("a")
        if _MD_EMPH.search(ln):
            kinds.add("e")
    if fence >= 2:
        kinds.add("f")
    return len(kinds) >= 2 or hl >= 3


def _sniff_text(path, ext=""):
    got = _txt_head(path)
    if got is None:
        return None
    text, trunc = got
    if _is_eml(text):
        return "eml"
    low = text[:4096].lower()
    if "<html" in low or "<!doctype html" in low:
        return "html"
    d = _csv_delim(text, trunc)
    if d:
        return "tsv" if d == "\t" else "csv"
    if _is_md(text):
        return "md"
    return "txt"


def detect(path):
    head = _fc.read(path, 4096)
    ext = os.path.splitext(path)[1].lower().lstrip(".")
    if head.startswith(b"%PDF"):
        return "pdf"
    if head.startswith(b"\x89PNG"):
        return "png"
    if head.startswith(b"\xff\xd8\xff"):
        return "jpg"
    if head[:6] in (b"GIF87a", b"GIF89a"):
        return "gif"
    if head[:2] == b"BM":
        return "bmp"
    if head[:4] in (b"II*\x00", b"MM\x00*"):
        return "tif"
    if head[:4] == b"RIFF" and head[8:12] == b"WEBP":
        return "webp"
    if head.startswith(b"PK"):
        _zp = _NAT.engine.zip_peek(path) if _NAT.engine is not None and "zip" not in _NAT.OFF else None
        if _zp is not None:
            names = set(_zp[0])
            mt = _zp[1].decode("ascii", "replace").strip() if _zp[1] is not None else ""
        else:
            try:
                z = zipfile.ZipFile(path)
                names = set(z.namelist())
            except zipfile.BadZipFile:
                return ext or "unknown"
            except NotImplementedError:
                if not structure.hconv(None, "robust84"):
                    raise
                return ext or "unknown"
            except UnicodeDecodeError:
                if not structure.hconv(None, "zipname"):
                    raise
                return ext or "unknown"
            try:
                mt = z.read("mimetype").decode("ascii", "replace").strip() if "mimetype" in names else ""
            except Exception:
                mt = ""
        if "hwp+zip" in mt or "Contents/header.xml" in names:
            return "hwpx"
        if "word/document.xml" in names:
            return "docx"
        if "ppt/presentation.xml" in names:
            return "pptx"
        if "xl/workbook.xml" in names:
            return "xlsx"
        if mt.startswith("application/vnd.oasis.opendocument.text"):
            return "odt"
        if mt.startswith("application/vnd.oasis.opendocument.presentation"):
            return "odp"
        if mt.startswith("application/vnd.oasis.opendocument.spreadsheet"):
            return "ods"
        if mt == "application/epub+zip":
            return "epub"
        return ext or "zip"
    if head.startswith(OLE_MAGIC):
        import olefile
        try:
            o = olefile.OleFileIO(path)
            ents = {"/".join(e) for e in o.listdir()}
        except Exception:  # noqa: BLE001
            return ext or "ole"
        from . import _olememo
        _olememo.put(path, o)
        if "FileHeader" in ents:
            return "hwp"
        if "WordDocument" in ents:
            return "doc"
        if "PowerPoint Document" in ents:
            return "ppt"
        if "Workbook" in ents or "Book" in ents:
            return "xls"
        if any(e.startswith("__substg1.0_") for e in ents):
            return "msg"
        return ext or "ole"
    if head.startswith(b"HWP Document File V3") or head[:17] == b"HWP Document File":
        return "hwp3"
    hb = head
    if structure.hconv(None, "encfix"):
        if head.startswith(b"\xef\xbb\xbf"):
            hb = head[3:]
        elif head[:2] in (b"\xff\xfe", b"\xfe\xff"):
            hb = head.decode("utf-16", "ignore").encode("utf-8", "ignore")
    if hb.lstrip().startswith(b"{\\rtf"):
        return "rtf"
    if ext in ("hwp", "hwpx", "docx", "pptx", "xlsx", "doc", "ppt", "xls", "odt", "odp", "ods", "epub", "msg"):
        return "unknown"
    sniff = structure.hconv(None, "txtsniff")
    if sniff and ext in _TXT_EXTS and _txt_head(path) is None:
        return "unknown"
    if ext in ("htm", "html", "xhtml"):
        return "html"
    if ext in ("md", "markdown", "txt", "csv", "tsv", "eml", "json", "xml", "hml", "png", "jpg", "jpeg", "tif",
               "tiff", "bmp", "gif", "webp"):
        return {"markdown": "md", "jpeg": "jpg", "tiff": "tif"}.get(ext, ext)
    if sniff and ext not in _SNIFF_SKIP_EXTS:
        got = _sniff_text(path, ext)
        if got:
            return got
    low = hb.lower()
    if b"<html" in low or b"<!doctype html" in low:
        return "html"
    return ext or "unknown"


def _odt_walk(bl):
    for b in bl:
        yield b
        for k in ("kids", "blocks"):
            if isinstance(b.get(k), list):
                yield from _odt_walk(b[k])
        for c in b.get("cells") or []:
            if isinstance(c, dict) and isinstance(c.get("kids"), list):
                yield from _odt_walk(c["kids"])


def _odt_prec(blocks, cfg=None):
    from . import trace as tr
    from . import headtree as ht
    ps = [b for b in _odt_walk(blocks) if b.get("t") == "p"]
    seq = [b for b in _odt_walk(blocks) if b.get("t") in ("p", "table", "figure")]
    hs = [b for b in ps if b.get("role") == "heading" and b.get("level")]
    if not hs or sum(1 for b in hs if b.get("_authlv")) >= 2:
        return blocks
    tot = {}
    for b in ps:
        if b.get("role", "paragraph") == "paragraph" and not b.get("in_cell") and (b.get("text") or "").strip():
            z = round(float((b.get("style") or {}).get("size") or 0), 1)
            if z:
                tot[z] = tot.get(z, 0) + len(b["text"])
    if not tot:
        return blocks
    body = max(tot.items(), key=lambda kv: kv[1])[0]
    ratio = 1.2
    try:
        ratio = float(os.environ.get("ATPARSER_ODTPREC_SZ", "1.2"))
    except ValueError:
        pass
    pos = {id(b): i for i, b in enumerate(seq)}

    def strong(b):
        if b.get("_authlv") or (b.get("hinfo") or {}).get("src") == "outline" or b.get("outline") or b.get("inh_outline") or (b.get("title_builtin") and structure.hconv(cfg, "odttitlex")):
            return True
        if b.get("in_cell") or b.get("list"):
            return False
        if (b.get("hinfo") or {}).get("src") == "style" and structure.hconv(cfg, "odtprecstyle"):
            i0 = pos.get(id(b))
            return i0 is not None and i0 + 1 < len(seq)
        sz = float((b.get("style") or {}).get("size") or body)
        if sz < body * ratio:
            return False
        i = pos.get(id(b))
        nx = seq[i + 1] if i is not None and i + 1 < len(seq) else None
        return nx is not None
    keep = {id(b) for b in hs if strong(b)}
    if structure.hconv(cfg, "odtnoauth"):
        keep = {id(b) for b in hs if b.get("_authlv") or (b.get("hinfo") or {}).get("src") == "outline" or b.get("outline") or b.get("inh_outline")
                or (b.get("title_builtin") and structure.hconv(cfg, "odttitlex"))}
    elif structure.hconv(cfg, "odtprecnum"):
        fams = [(b, structure.num_family((b.get("text") or "").strip())) for b in hs]
        i = 0
        while i < len(fams):
            b, f = fams[i]
            if f and id(b) not in keep and not b.get("in_cell") and not b.get("list") and (b.get("style") or {}).get("bold"):
                j = i
                run = []
                while j < len(fams) and fams[j][1] == f and not fams[j][0].get("in_cell") and (fams[j][0].get("style") or {}).get("bold"):
                    run.append(fams[j][0]); j += 1
                if len(run) >= 3:
                    keep.update(id(x) for x in run)
                i = max(j, i + 1)
            else:
                i += 1
    drop = [b for b in hs if id(b) not in keep]
    for b in drop:
        ht._set(b, 0, "s-odtprec")
        b["_dem"] = True
    rest = [b for b in hs if id(b) in keep]
    if drop and rest:
        ht.rule_hcompact(rest)
    return blocks


def _odt_precmid(blocks, cfg=None):
    from . import trace as tr
    from . import headtree as ht
    ps = [b for b in _odt_walk(blocks) if b.get("t") == "p"]
    hs = [b for b in ps if b.get("role") == "heading" and b.get("level")]
    if not hs:
        return blocks
    norm = lambda t: _rx11.sub(" ", (t or "").lower()).strip()
    cnt = {}
    for b in hs:
        cnt[norm(b.get("text"))] = cnt.get(norm(b.get("text")), 0) + 1
    body_sz = {}
    for b in ps:
        if b.get("role", "paragraph") == "paragraph" and not b.get("in_cell") and (b.get("text") or "").strip():
            z = round(float((b.get("style") or {}).get("size") or 0), 1)
            if z:
                body_sz[z] = body_sz.get(z, 0) + len(b["text"])
    body = max(body_sz.items(), key=lambda kv: kv[1])[0] if body_sz else 0
    look, plain = lambda b: (round((b.get("style") or {}).get("size") or 0, 1), bool((b.get("style") or {}).get("bold"))), {}
    first = set()
    if structure.hconv(cfg, "hrepeatsub"):
        own = structure.repeated_parts(hs, norm)
        cnt = {k: 1 if k in own else v for k, v in cnt.items()}
        first = {id(b) for b in {norm(b.get("text")): b for b in reversed(hs)}.values()}
        for b in hs:
            plain[look(b)] = plain.get(look(b), 0) + (not (b.get("text") or "").rstrip().endswith((":", "\uff1a")))
    drop = []
    for b in hs:
        if b.get("_authlv") or b.get("outline") or b.get("inh_outline") or (b.get("hinfo") or {}).get("src") == "outline":
            continue
        t = _rx12.sub(" ", b.get("text") or "").strip()
        sz = float((b.get("style") or {}).get("size") or body or 0)
        big = body and (sz >= body * 1.2 or sz >= body * 1.1 and plain.get(look(b), 0) >= 2)
        lab = t.endswith((":", "\uff1a")) or cnt[norm(t)] >= 2 and id(b) not in first
        if lab and not big:
            drop.append(b)
    for b in drop:
        ht._set(b, 0, "s-odtprecmid")
    rest = [b for b in hs if b.get("role") == "heading" and b.get("level")]
    if drop and rest:
        ht.rule_hcompact(rest)
    return blocks


def _odt_subpara(blocks, cfg=None):
    from . import trace as tr
    ps = [b for b in _odt_walk(blocks) if b.get("t") == "p"]
    sty = lambda b: b.get("outline") is not None or b.get("inh_outline") is not None
    hs = [b for b in ps if b.get("role") == "heading" and b.get("level")]
    if len(hs) < 2:
        return blocks
    t, s = hs[0], hs[1]
    if t["level"] != 1 or s["level"] != 2 or sty(s) or len((s.get("text") or "").split()) > 20:
        return blocks
    tz = (t.get("style") or {}).get("size") or 0
    sz = (s.get("style") or {}).get("size") or 0
    if not tz or not sz:
        return blocks
    if not (sz >= 0.9 * tz or (sty(t) and sz >= 0.8 * tz)):
        return blocks
    from collections import Counter
    cnt = Counter(round((h.get("style") or {}).get("size") or 0, 1) for h in hs[2:])
    cnt.pop(0, None)
    if not cnt:
        return blocks
    top = max(cnt.values())
    modal = max(k for k, v in cnt.items() if v == top)
    if sz < modal + 0.4:
        return blocks
    if sum(1 for h in hs[2:] if h["level"] == 2 and abs(((h.get("style") or {}).get("size") or 0) - sz) < 0.4 and
           bool((h.get("style") or {}).get("bold")) == bool((s.get("style") or {}).get("bold"))) >= (2 if sty(t) else 1):
        return blocks
    i0, i1 = ps.index(t), ps.index(s)
    if any((b.get("text") or "").strip() and b.get("role", "paragraph") in ("paragraph", "heading", "title", "list")
           for b in ps[i0 + 1:i1]):
        return blocks
    s["role"] = "paragraph"
    s.pop("level", None)
    tr.fire("s-subpara", (s.get("text") or "")[:60])
    for h in hs[2:]:
        if h["level"] <= 2:
            break
        h["level"] -= 1
        tr.fire("s-subparaup", (h.get("text") or "")[:60])
    return blocks


def _odt_tstyle25(blocks, cfg=None):
    from . import trace as tr
    ps = [b for b in _odt_walk(blocks) if b.get("t") == "p"]
    hs = [b for b in ps if b.get("role") == "heading" and b.get("level")]
    if not hs or hs[0].get("level") != 1:
        return blocks
    t = hs[0]
    ts = t.get("style") or {}
    i0 = ps.index(t)
    for b in ps[i0 + 1:i0 + 3]:
        if not (b.get("text") or "").strip():
            continue
        st = b.get("style") or {}
        if b.get("role") == "paragraph" and b.get("title_style") and st.get("size") and ts.get("size") and \
                abs(st["size"] - ts["size"]) <= 0.3 and bool(st.get("bold")) == bool(ts.get("bold")) and not b.get("list"):
            b["role"] = "heading"
            b["level"] = 2
            tr.fire("s-tstyle25", (b.get("text") or "")[:60])
        break
    return blocks


def _odt_oneoff(blocks, cfg=None):
    from . import trace as tr
    ps = [b for b in _odt_walk(blocks) if b.get("t") == "p"]
    sty = lambda b: b.get("outline") is not None or b.get("inh_outline") is not None
    hs = [b for b in ps if b.get("role") == "heading" and b.get("level")]
    st = [h for h in hs if sty(h)]
    if not st or len(hs) < 4:
        return blocks
    face = lambda h: (round((h.get("style") or {}).get("size") or 0, 1), bool((h.get("style") or {}).get("bold")))
    for k, h in enumerate(hs):
        if k == 0 or sty(h) or len((h.get("text") or "").split()) > 12:
            continue
        if ((h.get("pinfo") or {}).get("pstyle") or "Normal").strip().lower() not in ("normal", "standard", "default", "default paragraph style", "default style", "text body", "body text"):
            continue
        sz = (h.get("style") or {}).get("size") or 0
        mx = max((x.get("style") or {}).get("size") or 0 for x in hs if x is not h)
        if not sz or sz < mx + 0.4 or sum(1 for x in hs if face(x) == face(h)) != 1:
            continue
        if not any(x["level"] > h["level"] for x in hs[k + 1:k + 2]):
            continue
        L = h["level"]
        h["role"] = "paragraph"
        h.pop("level", None)
        tr.fire("s-oneoff", (h.get("text") or "")[:60])
        for x in hs[k + 1:]:
            if x["level"] <= L:
                break
            x["level"] -= 1
    return blocks


def _odt_noh1(blocks, cfg=None):
    from . import trace as tr
    ps = [b for b in _odt_walk(blocks) if b.get("t") == "p"]
    xfs = structure.hconv(cfg, "xfsty")
    if any(b.get("outline") == 1 or b.get("inh_outline") == 1 or (xfs and b.get("xf_outline") == 1) for b in ps):
        if structure.hconv(cfg, "odtuntitle"):
            firstq = next((b for b in ps if (b.get("text") or "").strip() and b.get("role", "paragraph") in ("paragraph", "heading", "title")), None)
            if structure.hconv(cfg, "odtuntitle2") and (firstq is None or firstq.get("role") != "heading"):
                pre = []
                for b in ps:
                    if not (b.get("text") or "").strip() or b.get("role", "paragraph") not in ("paragraph", "heading", "title"):
                        continue
                    if b.get("role") == "heading":
                        if len(pre) <= 2 and all(len((x.get("text") or "").split()) <= 6 for x in pre):
                            firstq = b
                        break
                    pre.append(b)
            if firstq is not None and firstq.get("role") == "heading" and firstq.get("level") == 1 and                     all(firstq.get(k) is None for k in (("outline", "inh_outline", "title_style", "xf_outline") if xfs else ("outline", "inh_outline", "title_style"))):
                firstq["role"] = "paragraph"
                firstq.pop("level", None)
                tr.fire("s-odtuntitle", (firstq.get("text") or "")[:60])
        return blocks
    hs = [b for b in ps if b.get("role") == "heading" and b.get("level")]
    if not hs:
        return blocks
    top = min(b["level"] for b in hs)
    sty = lambda b: b.get("outline") is not None or b.get("inh_outline") is not None or (xfs and b.get("xf_outline") is not None)
    ttx = structure.hconv(cfg, "odttitlex")
    tsty = lambda b: ttx and bool(b.get("title_builtin"))
    first = next((b for b in hs if sty(b)), None)
    lead = set()
    for b in hs:
        if b is first:
            break
        if first is not None and b["level"] <= first["level"]:
            lead.add(id(b))
    one1 = structure.hconv(cfg, "odtnoh1one")
    sec1 = structure.hconv(cfg, "odtnoh1sec")
    firstp = next((b for b in ps if (b.get("text") or "").strip() and b.get("role", "paragraph") in ("paragraph", "heading", "title")), None)
    lv0 = {id(b): b["level"] for b in hs}
    dem = []
    for b in hs:
        if (id(b) in lead or (b is firstp and b["level"] == top)) and not sty(b) and not tsty(b):
            b["role"] = "paragraph"
            b.pop("level", None)
            dem.append(b)
            tr.fire("s-odtnoh1", (b.get("text") or "")[:60])
    if dem and structure.hconv(cfg, "odtnoh1up"):
        order = {id(b): i for i, b in enumerate(hs)}
        for h in hs:
            if h.get("role") != "heading" or not h.get("level"):
                continue
            k = 0
            for d in dem:
                if lv0[id(d)] < 2 or order[id(d)] > order[id(h)]:
                    continue
                if any(order[id(x)] > order[id(d)] and order[id(x)] < order[id(h)] and lv0[id(x)] <= lv0[id(d)] for x in hs):
                    continue
                if lv0[id(h)] > lv0[id(d)]:
                    k += 1
            if k:
                h["level"] = max(1, h["level"] - k)
                tr.fire("s-odtnoh1up", (h.get("text") or "")[:60], k=k)
    if one1 or sec1:
        rest = [b for b in hs if b.get("role") == "heading" and b.get("level") == 1 and not sty(b) and not tsty(b)]
        for b in rest:
            if len(rest) == 1 and one1:
                b["role"] = "paragraph"
                b.pop("level", None)
            elif len(rest) > 1 and sec1:
                b["level"] = 2
            else:
                continue
            tr.fire("s-odtnoh1x", (b.get("text") or "")[:60])
    if structure.hconv(cfg, "odtnoh1first") and firstp is not None and firstp.get("role") == "heading" and not sty(firstp) and not tsty(firstp) and \
            not any(sty(b) for b in hs):
        others = [b for b in hs if b is not firstp and b.get("role") == "heading"]
        fsz = (firstp.get("style") or {}).get("size", 0)
        if others and fsz > max((b.get("style") or {}).get("size", 0) for b in others) and \
                firstp["level"] <= min(b["level"] for b in others):
            firstp["role"] = "paragraph"
            firstp.pop("level", None)
            tr.fire("s-odtnoh1f", (firstp.get("text") or "")[:60])
    return blocks


def _odt_titlebox(blocks, cfg=None):
    from . import trace as tr
    top = [b for b in blocks if b.get("t") == "box"]
    cnt = {}
    for bx in top:
        for k in bx.get("kids") or []:
            if k.get("t") == "p" and (k.get("text") or "").strip():
                cnt[(k.get("text") or "").strip()] = cnt.get((k.get("text") or "").strip(), 0) + 1
    seen_h = False
    for i, b in enumerate(blocks):
        if any(x.get("t") == "p" and x.get("role") == "heading" and x.get("level") for x in _odt_walk([b])):
            seen_h = True
        if b.get("t") != "box" or seen_h:
            continue
        kids = [k for k in (b.get("kids") or []) if not (k.get("t") == "p" and not (k.get("text") or "").strip())]
        if len(kids) != 1 or kids[0].get("t") != "p":
            continue
        k = kids[0]
        if k.get("_bxn") != 1 or not (b.get("from") == "table1x1" or (b.get("from") is None and b.get("shape") == "textbox")):
            continue
        tx = (k.get("text") or "").strip()
        if k.get("role", "paragraph") not in ("paragraph", "heading") or k.get("list") or k.get("in_cell") or "\n" in tx or not (1 <= len(tx) <= 80) or not _rx13.search(tx):
            continue
        if any(k.get(a) is not None for a in ("outline", "inh_outline", "xf_outline", "title_style")) or k.get("_authlv"):
            continue
        if _rx14.match(tx):
            continue
        if _rx15.search(tx) or _rx16.match(tx) or structure.KV_RE.match(tx):
            continue
        if structure.SENT_END.search(tx) or structure.BULLET_RE.match(tx) or structure.NOTE_RE.match(tx) or cnt.get(tx, 0) > 1:
            continue
        if not any((x.get("t") == "p" and (x.get("text") or "").strip()) or x.get("t") in ("table", "figure", "box") for x in blocks[i + 1:]):
            continue
        _nb = [x for x in blocks[:i][::-1] if not (x.get("t") == "p" and not (x.get("text") or "").strip())][:1] + \
              [x for x in blocks[i + 1:] if not (x.get("t") == "p" and not (x.get("text") or "").strip())][:1]
        if any(x.get("t") == "box" and sum(1 for y in (x.get("kids") or []) if y.get("t") == "p" and (y.get("text") or "").strip()) <= 1 for x in _nb):
            continue
        if k.get("role") == "heading":
            continue
        k["role"] = "heading"
        k["level"] = 1
        k["text"] = tx
        seen_h = True
        tr.fire("s-odttitlebox", tx[:60])
    return blocks


def _odt_demoted_cover(blocks, cfg, hs0):
    from . import trace as tr
    ps = [b for b in _odt_walk(blocks) if b.get("t") == "p"]
    if not any(id(b) in hs0 and b.get("role") != "heading" for b in ps):
        return blocks
    hs = [b for b in ps if b.get("role") == "heading" and b.get("level")]
    d2 = structure.hconv(cfg, "r155Ademo2")
    if d2:
        if not hs or all(b["level"] >= 2 for b in hs) or (hs[0]["level"] >= 2 and len(hs) < 2):
            return blocks
        if hs[0]["level"] >= 2 and not any(b["level"] == 1 for b in hs):
            return blocks
    elif len(hs) < 2 or hs[0]["level"] < 2 or all(b["level"] >= 2 for b in hs):
        return blocks
    on = False
    for b in hs:
        if b["level"] == 1:
            if b.get("title_style"):
                break
            on = True
        if on:
            b["level"] = min(6, b["level"] + 1)
            tr.fire("s-r153demo", (b.get("text") or "")[:60])
    return blocks


_ALPHA_RE = _rx17


def _alpha_list(blocks):
    def plain(b):
        return b.get("t") == "p" and b.get("role", "paragraph") == "paragraph" and not b.get("list") and (b.get("text") or "").strip()
    n, i = len(blocks), 0
    while i < n:
        b = blocks[i]
        m = _ALPHA_RE.match(b.get("text") or "") if plain(b) else None
        if not m or m.group(1) != "a":
            i += 1
            continue
        run, j, want = [i], i + 1, "b"
        while j < n:
            c = blocks[j]
            if c.get("t") == "break":
                j += 1
                continue
            if plain(c) and _rx18.fullmatch(c["text"].strip()) and j + 1 < n:
                j += 1
                continue
            mm = _ALPHA_RE.match(c.get("text") or "") if plain(c) else None
            if mm and mm.group(1) == want:
                run.append(j)
                want = chr(ord(want) + 1)
                j += 1
                continue
            break
        k = i - 1
        while k >= 0 and blocks[k].get("t") == "break":
            k -= 1
        pv = blocks[k] if k >= 0 else None
        lead = None
        if pv is not None and pv.get("t") == "p":
            pt = (pv.get("text") or "").strip()
            if pv.get("list"):
                lead = pv["list"].get("level", 0) + 1
            elif pv.get("role", "paragraph") == "paragraph" and (_rx19.search(pt) or _rx20.match(pt)):
                lead = 1 if _rx21.match(pt) else 0
        if len(run) == 1:
            k2 = j
            while k2 < n and blocks[k2].get("t") == "break":
                k2 += 1
            nb = blocks[k2] if k2 < n else None
            if nb is not None and nb.get("t") == "p" and nb.get("list") and _ALPHA_RE.match(nb.get("text") or "") and \
                    _ALPHA_RE.match(nb["text"]).group(1) == "b":
                lead = nb["list"].get("level", 0)
                run = run + [None]
        if len(run) >= 2 and lead is not None:
            run = [x for x in run if x is not None]
            for x in run:
                blocks[x] = dict(blocks[x], list={"level": lead, "ordered": False, "marker": "-"})
        i = max(j, i + 1)
    return blocks


def _expand_captions(blocks):
    out = []
    for b in blocks:
        cap = b.pop("caption", None) if b["t"] in ("table", "figure", "box") else None
        if b["t"] == "table":
            for row in b["rows"]:
                for c in row:
                    c["kids"] = _expand_captions(c["kids"])
        elif b["t"] == "box":
            b["kids"] = _expand_captions(b["kids"])
        if cap:
            cb = {"t": "p", "text": cap["text"] if isinstance(cap, dict) else cap, "role": "caption", "style": {},
                  "page": b.get("page")}
            if isinstance(cap, dict) and cap.get("side") == "TOP":
                out.extend([cb, b])
            else:
                out.extend([b, cb])
        else:
            out.append(b)
    return out


def _propagate_page(blocks, page=1):
    for b in blocks:
        if b.get("page") is None:
            b["page"] = page
        page = b["page"]
        if b["t"] == "table":
            for row in b["rows"]:
                for c in row:
                    _propagate_page(c["kids"], page)
        elif b["t"] == "box":
            _propagate_page(b["kids"], page)
    return blocks


class UnsupportedFormat(ValueError):
    pass


IMAGE_FMTS = ("png", "jpg", "gif", "bmp", "tif", "webp")


def _damaged(fmt, e):
    import zlib
    import struct
    bad = (zipfile.BadZipFile, zipfile.LargeZipFile, KeyError, zlib.error, EOFError, struct.error, ValueError)
    try:
        import olefile
        bad += (olefile.olefile.OleFileError,)
    except (ImportError, AttributeError):
        pass
    try:
        import xlrd
        bad += (xlrd.XLRDError,)
    except (ImportError, AttributeError):
        pass
    if structure.hconv(None, "robust84"):
        bad += (NotImplementedError,)
    if structure.hconv(None, "robust91") and fmt == "xls":
        try:
            from xlrd.compdoc import CompDocError
            bad += (CompDocError, IndexError)
        except ImportError:
            bad += (IndexError,)
    if structure.hconv(None, "robust94") and fmt == "xls":
        bad += (AssertionError,)
    if structure.hconv(None, "robust97"):
        bad += (RecursionError,)
    if fmt in _CONTAINER_FMTS and (isinstance(e, bad) or type(e) is OSError):
        return UnsupportedFormat("atparser: damaged %s container (%s: %s)" % (fmt, type(e).__name__, str(e)[:120]))
    return None


def read_any(path, fmt, depth=0, cfg=None):
    try:
        return _read_any(path, fmt, depth, cfg)
    except UnsupportedFormat:
        raise
    except (zipfile.BadZipFile, zipfile.LargeZipFile) as e:
        if "Bad CRC-32" in str(e) and structure.hconv(cfg, "zipcrc"):
            upd = zipfile.ZipExtFile._update_crc
            zipfile.ZipExtFile._update_crc = lambda self, newdata: None
            try:
                return _read_any(path, fmt, depth, cfg)
            except UnsupportedFormat:
                raise
            except (zipfile.BadZipFile, zipfile.LargeZipFile) as e2:
                raise UnsupportedFormat("atparser: damaged %s container (%s)" % (fmt, e2))
            except Exception as e2:  # noqa: BLE001
                d = _damaged(fmt, e2)
                if d is None:
                    raise
                raise d
            finally:
                zipfile.ZipExtFile._update_crc = upd
        raise UnsupportedFormat("atparser: damaged %s container (%s)" % (fmt, e))
    except Exception as e:  # noqa: BLE001
        d = _damaged(fmt, e)
        if d is None:
            raise
        raise d


_CONTAINER_FMTS = ("docx", "pptx", "xlsx", "xlsm", "odt", "ods", "odp", "ott", "ots", "otp", "hwp", "hwpx", "epub", "doc", "ppt", "xls")


def _read_any(path, fmt, depth=0, cfg=None):
    st = structure._RFMT
    st.append("ppt" if (fmt == "pptx" and st and st[-1] == "ppt") else fmt)
    try:
        return _read_any0(path, fmt, depth, cfg)
    finally:
        st.pop()


def _read_any0(path, fmt, depth=0, cfg=None):
    if fmt in IMAGE_FMTS:
        return {"blocks": [{"t": "figure", "kind": "image", "src": f"{fmt}:image/1", "page": 1}],
                "meta": {}, "n_pages": 1}
    if fmt == "pdf":
        from .formats import pdf
        return pdf.read(path, cfg, use_vlm=False)
    if fmt in ("eml", "msg"):
        from .formats import mail
        return (mail.read_eml if fmt == "eml" else mail.read_msg)(path, depth)
    if fmt == "hwpx":
        from .formats import hwpx as mod
    elif fmt == "hwp":
        from .formats import hwp5 as mod
    elif fmt == "docx":
        from .formats import docx as mod
    elif fmt == "pptx":
        from .formats import pptx as mod
    elif fmt in ("xlsx", "xlsm"):
        from .formats import xlsx as mod
    elif fmt in ("doc", "ppt", "xls", "hwp3"):
        from .formats import legacy as L

        class mod:  # noqa: N801
            read = staticmethod(lambda p, _f=fmt: L.read_hwp3(p) if _f == "hwp3" else L.read_fmt(p, _f))
    elif fmt == "epub":
        from .formats import epub as mod
    elif fmt == "rtf":
        from .formats import rtf as mod
    elif fmt in ("odt", "ods", "odp", "ott", "ots", "otp"):
        from .formats import odf as mod
    elif fmt in ("html", "htm", "xhtml"):
        from .formats import html as mod
    elif fmt in ("md", "txt", "csv", "tsv"):
        from .formats import text as T

        class mod:  # noqa: N801
            read = staticmethod({"md": T.read_md, "txt": T.read_txt, "csv": T.read_csv, "tsv": T.read_csv}[fmt])
    else:
        raise UnsupportedFormat("atparser: format %r not supported (content does not match a known format)" % fmt)
    return mod.read(path)


SEMANTIC_OUTLINE = {"html", "eml", "msg", "epub", "md", "txt", "pptx", "ppt", "odp"}


_GCSTATE = {"n": 0, "th": None}
_GCLOCK = _threading.Lock()
_GC_GEN0 = 200000
_GC_ON = os.environ.get("ATPARSER_GC", "1") != "0" and os.environ.get("ATPARSER_NATIVE", "1") != "0" and "gc" not in os.environ.get("ATPARSER_NATIVE_OFF", "").split(",")


def _gc_enter():
    with _GCLOCK:
        if _GCSTATE["n"] == 0:
            th = _gc.get_threshold()
            if th[0] and th[0] < _GC_GEN0:
                _gc.set_threshold(_GC_GEN0, th[1], th[2])
                _GCSTATE["th"] = th
        _GCSTATE["n"] += 1


def _gc_exit():
    with _GCLOCK:
        _GCSTATE["n"] -= 1
        if _GCSTATE["n"] == 0 and _GCSTATE["th"] is not None:
            th, _GCSTATE["th"] = _GCSTATE["th"], None
            if _gc.get_threshold()[0] == _GC_GEN0:
                _gc.set_threshold(*th)


def convert(path, out_dir, page_md=None, fmt=None, cfg=None, log=print, trace=None, use_vlm=None, *, mode="parser", model=None):
    """Convert one document and write its Markdown and JSON files into the output folder."""
    from . import compactmd
    return compactmd.run(_convert_html, path, out_dir, page_md, fmt, cfg, log, trace, use_vlm, mode, model)


def _convert_html(path, out_dir, page_md=None, fmt=None, cfg=None, log=print, trace=None, use_vlm=None, *, mode="parser", model=None):
    if use_vlm or (cfg and cfg.get("use_vlm")):
        if mode == "parser":
            mode = "page_hybrid"
    if mode not in {"parser", "image", "page_hybrid"}:
        raise ValueError("Expected mode='parser', 'image' or 'page_hybrid'")
    if mode != "parser":
        from .mopd.pipeline import convert_with_ocr
        return convert_with_ocr(path, out_dir, page_md, fmt, cfg, log, trace, mode, model)
    return _native(path, out_dir, page_md, fmt, cfg, log, trace, False)


def _native(path, out_dir, page_md, fmt, cfg, log, trace, use_vlm):
    _fcp = _fc.begin(path)
    if _GC_ON:
        _gc_enter()
    _rs = getattr(_NAT.rs, "release", None)
    if _rs is not None:
        _rs()
    try:
        return _convert_z(path, out_dir, page_md, fmt, cfg, log, trace, use_vlm)
    finally:
        if _rs is not None:
            _rs()
        if _GC_ON:
            _gc_exit()
        _fc.end(_fcp)


def _convert_z(path, out_dir, page_md=None, fmt=None, cfg=None, log=print, trace=None, use_vlm=None):
    if structure.hconv(cfg, "zipsalv2"):
        from . import zipsalv
        tok = zipsalv.begin()
        try:
            return _convert(path, out_dir, page_md, fmt, cfg, log, trace, use_vlm)
        finally:
            zipsalv.end(tok)
    return _convert(path, out_dir, page_md, fmt, cfg, log, trace, use_vlm)


_FR_NORM = {"htm": "html", "xhtml": "html", "markdown": "md", "jpeg": "jpg", "tiff": "tif", "xlsm": "xlsx"}
_FR_SUPPORTED = frozenset(("pdf", "png", "jpg", "gif", "bmp", "tif", "webp", "docx", "pptx", "xlsx", "doc", "ppt", "xls", "hwp", "hwp3", "hwpx",
                           "epub", "rtf", "odt", "ods", "odp", "ott", "ots", "otp", "html", "md", "txt", "csv", "tsv", "eml", "msg"))
_FR_TEXT = frozenset(("html", "md", "txt", "csv", "tsv", "eml"))
_FR_ZIP = frozenset(("docx", "pptx", "xlsx", "odt", "ods", "odp", "ott", "ots", "otp", "epub", "hwpx"))
_FR_OLE = frozenset(("doc", "ppt", "xls", "hwp", "msg"))


def _fr_norm(f):
    f = (f or "").lower().lstrip(".")
    return _FR_NORM.get(f, f)


def _fr_plausible(path, f):
    try:
        with open(path, "rb") as fh:
            head = fh.read(1024)
        if not head:
            return False
        if f in _FR_TEXT:
            return _txt_head(path) is not None
        if f == "pdf":
            return b"%PDF" in head
        if f in _FR_ZIP:
            return head.startswith(b"PK")
        if f in _FR_OLE:
            return head.startswith(OLE_MAGIC)
        if f == "rtf":
            return b"{\\rtf" in head[:64]
        if f == "hwp3":
            return head.startswith(b"HWP Document File")
        if f in IMAGE_FMTS:
            return head.startswith((b"\x89PNG", b"\xff\xd8\xff", b"GIF8", b"BM", b"II*\x00", b"MM\x00*")) or (head[:4] == b"RIFF" and head[8:12] == b"WEBP")
    except Exception:  # noqa: BLE001
        return False
    return False


def _fr_alt(path, tried, given):
    tried = _fr_norm(tried)
    ext = _fr_norm(os.path.splitext(path)[1])
    cands = []
    if given:
        try:
            cands.append(detect(path))
        except Exception:  # noqa: BLE001
            pass
    cands.append(ext)
    try:
        cands.append(_sniff_text(path, ext))
    except Exception:  # noqa: BLE001
        pass
    genuine = tried not in _FR_TEXT and _fr_plausible(path, tried)
    for c in cands:
        c = _fr_norm(c)
        if genuine and c in _FR_TEXT:
            continue
        if c and c != tried and c in _FR_SUPPORTED and _fr_plausible(path, c):
            return c
    return None


def _fr_text_len(o):
    n = 0
    if isinstance(o, dict):
        for k, v in o.items():
            if k == "text" and isinstance(v, str):
                n += len("".join(v.split()))
            elif isinstance(v, (dict, list)):
                n += _fr_text_len(v)
    elif isinstance(o, list):
        for v in o:
            n += _fr_text_len(v)
    return n


def _fr_has_text(o):
    if isinstance(o, dict):
        for k, v in o.items():
            if k == "text" and isinstance(v, str):
                if v.split():
                    return True
            elif isinstance(v, (dict, list)):
                if _fr_has_text(v):
                    return True
    elif isinstance(o, list):
        for v in o:
            if _fr_has_text(v):
                return True
    return False


def _fr_empty(r):
    pt = r.get("passthrough")
    if pt:
        return not "".join((pt.get("md") or "").split())
    if r.get("md_override") and "".join(str(r["md_override"]).split()):
        return False
    return not _fr_has_text(r.get("blocks") or [])


def _read_top(path, fmt, cfg, zev):
    try:
        r = read_any(path, fmt, cfg=cfg)
    except UnsupportedFormat:
        raise
    except Exception as e:
        if zev:
            raise UnsupportedFormat("atparser: damaged %s container (%s: %s)" % (fmt, type(e).__name__, str(e)[:120]))
        raise
    if zev and r.get("blocks") is not None and not r.get("blocks"):
        raise UnsupportedFormat("atparser: damaged %s container (nothing readable after salvage)" % fmt)
    return r


def _title_property(path, fmt):
    try:
        from . import docmeta
        return docmeta.title(path, fmt)
    except Exception:  # noqa: BLE001
        return None


def _convert(path, out_dir, page_md=None, fmt=None, cfg=None, log=print, trace=None, use_vlm=None):
    from . import trace as tr
    from . import chromecap
    tr.reset(trace)
    chromecap.reset()
    t0 = time.time()
    fmt_given = fmt
    fmt = fmt or detect(path)
    if use_vlm is not None:
        cfg = dict(cfg or {}, use_vlm=bool(use_vlm))
    from . import zipsalv
    zev = zipsalv.events()
    fmt_retry = None
    if structure.hconv(cfg, "fmtretry"):
        perr, r = None, None
        try:
            r = _read_top(path, fmt, cfg, zev)
        except Exception as e:  # noqa: BLE001
            perr = e
        if perr is not None or _fr_empty(r):
            alt = _fr_alt(path, fmt, fmt_given is not None)
            if alt:
                saved = list(zev) if zev is not None else None
                if zev is not None:
                    del zev[:]
                try:
                    r2 = _read_top(path, alt, cfg, zev)
                    if _fr_empty(r2):
                        r2 = None
                except Exception:  # noqa: BLE001
                    r2 = None
                if r2 is not None:
                    fmt_retry = "fmt_retry: %s->%s (primary %s)" % (fmt, alt, ("failed: " + type(perr).__name__) if perr is not None else "empty")
                    r, fmt, perr = r2, alt, None
                    tr.fire("fmt-retry", fmt_retry)
                elif zev is not None:
                    zev[:] = saved
        if perr is not None:
            raise perr
        if fmt_retry:
            r["warnings"] = list(r.get("warnings") or []) + [fmt_retry]
    else:
        r = _read_top(path, fmt, cfg, zev)
    if zev:
        r["warnings"] = list(r.get("warnings") or []) + ["damaged %s container salvaged: %d member(s) rebuilt / read partially; content may be incomplete" % (fmt, len(zev))]
        if _MDO.get():  # to_markdown() returns the text alone, so the caller hears it this way
            import warnings
            warnings.warn("atparser: %s: %s" % (os.path.basename(path), r["warnings"][-1]), stacklevel=2)
    if r.get("passthrough"):
        import json as _json
        stem = os.path.splitext(os.path.basename(path))[0]
        os.makedirs(out_dir, exist_ok=True)
        pt = r["passthrough"]
        doc = dict(pt["json"], format=fmt)
        from . import docmark
        _cm = structure.context_marks(cfg)
        _tag = docmark.of(path, fmt, doc.get("kids"), None, _cm) if _cm else ""
        _bare = pt["md"]
        if _tag and not (cfg or {}).get("_context_later"):
            pt["md"], pt["page_md"] = docmark.put_text(pt["md"], pt["page_md"], _tag)
        _mdstop(pt["md"])
        if structure.hconv(cfg, "pagehf"):
            chromecap.from_kids(doc.get("kids"), doc.get("number of pages"))
        _attach_metadata(doc, path, fmt, _bare)
        with open(os.path.join(out_dir, stem + ".json"), "w", encoding="utf-8") as f:
            _dump_plain(doc, f)
        with open(os.path.join(out_dir, stem + ".md"), "w", encoding="utf-8") as f:
            f.write(pt["md"])
        if page_md:
            with open(page_md, "w", encoding="utf-8") as f:
                f.write(pt["page_md"])
        stats = {"format": fmt, "pages": doc.get("number of pages"), "secs": round(time.time() - t0, 3),
                 "via": (pt.get("info") or {}).get("route", "embedded"), "pdf": pt.get("info"), "warnings": r.get("warnings")}
        if fmt_retry:
            stats["fmt_retry"] = fmt_retry
        if _tag and (cfg or {}).get("_context_later"):
            stats["context_mark"] = _tag
        if log:
            log(stats)
        return doc, None, stats
    if structure.hconv(dict(r.get("cfg") or {}, **(cfg or {})), "pseudofn"):
        r["blocks"] = structure.resolve_pseudofn(r["blocks"])
    if fmt == "pptx" and structure.hconv(cfg, "starfn"):
        r["blocks"] = structure.resolve_markfn(r["blocks"])
    blocks = _expand_captions(r["blocks"])
    if fmt in ("odt", "docx", "rtf", "doc") and structure.hconv(cfg, "odtalpha"):
        blocks = _alpha_list(blocks)
    blocks = _propagate_page(blocks)
    _later = []
    if fmt in ("xlsx", "xls", "ods") and structure.context_marks(cfg):
        from .formats import sheetmark
        sheetmark.mark(blocks, lambda: _title_property(path, fmt), structure.context_marks(cfg), structure.hconv(cfg, "sheetmarklong"), structure.hconv(cfg, "sheetissuer"), structure.hconv(cfg, "sheetsingle"), structure.hconv(cfg, "sheetorgline"))
        if (cfg or {}).get("_context_later"):
            _later = sheetmark.take(blocks)
    elif fmt in ("csv", "tsv") and structure.context_marks(cfg) and structure.hconv(cfg, "csvsheet"):
        from .formats import sheetmark
        sheetmark.mark_csv(blocks, path if structure.hconv(cfg, "csvfilename") else "", structure.context_marks(cfg), structure.hconv(cfg, "sheetmarklong"))
        if (cfg or {}).get("_context_later"):
            _later = sheetmark.take(blocks)
    cfg = dict(r.get("cfg") or {}, **(cfg or {}))
    if fmt in SEMANTIC_OUTLINE:
        cfg.setdefault("semantic_outline", True)
    cfg.setdefault("slides", fmt in ("pptx", "ppt", "odp", "xlsx", "xls", "ods", "csv"))
    sfmt = cfg["_writer"] if cfg.get("_writer") and structure.hconv(cfg, "writerfam") else fmt
    cfg.setdefault("_fmt", sfmt)
    if os.environ.get("ATPARSER_NO_HEADTREE") == "1":
        cfg["no_heading_cleanup"] = True
    _drawn = structure.hconv(cfg, "drawlabels") and not cfg.get("slides")
    if _drawn:
        drawlabels.order(blocks)
    _hidden = drawlabels.hide(blocks) if _drawn and structure.hconv(cfg, "drawhide") else None
    hm = _heading_stage(cfg, fmt, path, blocks)
    _hwpglyph = sfmt in ("hwp", "hwpx") and structure.hconv(cfg, "glyphs")
    if _hwpglyph:
        from . import hwplook
        blocks = hwplook.read_glyphs(blocks)
    blocks = structure.infer(blocks, cfg)
    if _hwpglyph:
        blocks = hwplook.write_glyphs(blocks)
    _looks = sfmt == "odt" and structure.hconv(cfg, "odtlooks")
    if sfmt == "odt" and not _looks and structure.hconv(cfg, "subpara"):
        blocks = _odt_subpara(blocks, cfg)
    if sfmt == "odt" and structure.hconv(cfg, "tstyle25"):
        blocks = _odt_tstyle25(blocks, cfg)
    if sfmt == "odt" and not _looks and structure.hconv(cfg, "oneoff"):
        blocks = _odt_oneoff(blocks, cfg)
    if sfmt == "odt" and not _looks and structure.hconv(cfg, "odtnoh1"):
        _hs0_keep = [b for b in _odt_walk(blocks) if b.get("t") == "p" and b.get("role") == "heading" and b.get("level")]
        _hs0 = {id(b) for b in _hs0_keep}
        blocks = _odt_noh1(blocks, cfg)
        if structure.hconv(cfg, "r153Ademo") and _hs0:
            blocks = _odt_demoted_cover(blocks, cfg, _hs0)
    if sfmt in ("odt", "docx") and structure.hconv(cfg, "parpeer"):
        from . import headtree as _ht
        _ht.rule_parpeer([b for b in _odt_walk(blocks) if b.get("t") == "p" and b.get("role") == "heading" and b.get("level")], cfg)
    if ((sfmt == "odt" and structure.hconv(cfg, "odtauth")) or (sfmt in ("docx", "doc") and structure.hconv(cfg, "dxauth"))) and not cfg.get("slides"):
        from . import headtree as _ht2
        _ft = next((b for b in _odt_walk(blocks) if b.get("t") == "p" and (b.get("text") or "").strip() and b.get("role", "paragraph") in ("paragraph", "heading", "title")), None)
        from . import trace as tr
        _allp = [b for b in _odt_walk(blocks) if b.get("t") == "p"]
        if structure.hconv(cfg, "odtauthkeep" if sfmt == "odt" else "dxauthkeep"):
            for b in _allp:
                if b.get("role", "paragraph") == "paragraph" and b.get("_authlv") and b.get("hinfo") and not b.get("_parenp") and not b.get("in_cell") \
                        and not b.get("list") and 0 < len((b.get("text") or "").strip()) <= 150 and "\n" not in (b.get("text") or "").strip():
                    b["role"], b["level"] = "heading", b["_authlv"]
                    tr.fire("s-odtauthkeep", (b.get("text") or "")[:60])
        _ht2.rule_authored([b for b in _allp if b.get("role") == "heading" and b.get("level")], cfg, _ft)
    if sfmt == "odt" and not _looks and structure.hconv(cfg, "odtprec") and not cfg.get("slides"):
        blocks = _odt_prec(blocks, cfg)
    if sfmt == "odt" and structure.hconv(cfg, "odtprecmid") and not cfg.get("slides"):
        blocks = _odt_precmid(blocks, cfg)
    if sfmt == "odt" and structure.hconv(cfg, "odttitlebox") and not cfg.get("slides"):
        blocks = _odt_titlebox(blocks, cfg)
    if sfmt == "odt" and os.environ.get("ATPARSER_ODTDUMP"):
        import json as _j
        _ap = [b for b in _odt_walk(blocks) if b.get("t") == "p"]
        with open(os.environ["ATPARSER_ODTDUMP"], "a") as _f:
            _f.write(_j.dumps({"doc": os.path.basename(path), "n_auth": sum(1 for b in _ap if b.get("_authlv")), "ps": [
                {"t": (b.get("text") or "")[:70], "role": b.get("role"), "lv": b.get("level"), "auth": b.get("_authlv"), "sz": (b.get("style") or {}).get("size"),
                 "bold": (b.get("style") or {}).get("bold"), "cell": bool(b.get("in_cell")), "lst": bool(b.get("list")), "hs": (b.get("hinfo") or {}).get("src")}
                for b in _ap if b.get("role") == "heading" or b.get("_authlv")]}, ensure_ascii=False) + "\n")
    if sfmt in ("docx", "doc") and structure.hconv(cfg, "dxrecall") and not cfg.get("slides"):
        from . import dxrecall as _dxr
        _bs, _bb = structure.body_style(blocks)
        try:
            _dxr.run(blocks, cfg, _odt_walk, _bs, _bb)
        except Exception as _e:
            import sys as _s
            print("dxrecall skipped: %s: %s" % (type(_e).__name__, str(_e)[:100]), file=_s.stderr)
    if sfmt in ("docx", "doc") and structure.hconv(cfg, "dxtitle") and not cfg.get("slides"):
        from . import dxrecall as _dxr2
        try:
            _bs2, _bb2 = structure.body_style(blocks)
            _dxr2.title_lead(blocks, cfg, _odt_walk, _bs2, _bb2)
        except Exception as _e:  # noqa: BLE001
            import sys as _s2
            print("dxtitle skipped: %s: %s" % (type(_e).__name__, str(_e)[:100]), file=_s2.stderr)
    if sfmt in ("docx", "doc") and structure.hconv(cfg, "dxpeers") and not cfg.get("slides"):
        from . import dxrecall as _dxr3
        _dxr3.peer_runs(blocks, _odt_walk)
    if sfmt in ("docx", "doc") and structure.hconv(cfg, "dxchrome") and not cfg.get("slides"):
        from . import headtree as _ht4
        if structure.hconv(cfg, "dxfield"):
            _ht4.rule_dxfield([b for b in _odt_walk(blocks) if b.get("t") == "p" and b.get("role") == "heading" and b.get("level")])
        if structure.hconv(cfg, "dxlabel"):
            _ht4.rule_dxlabel([b for b in _odt_walk(blocks) if b.get("t") == "p" and b.get("role") == "heading" and b.get("level")])
        _ht4.rule_dxchrome([b for b in _odt_walk(blocks) if b.get("t") == "p" and b.get("role") == "heading" and b.get("level")])
    if sfmt in ("docx", "doc") and structure.hconv(cfg, "dxcompact") and not cfg.get("slides"):
        from . import headtree as _ht3
        _ht3.rule_hcompact([b for b in _odt_walk(blocks) if b.get("t") == "p" and b.get("role") == "heading" and b.get("level")])
    if (structure.hconv(cfg, "decl") or structure.hconv(cfg, "decllit")) and not cfg.get("slides"):
        from . import headtree as _ht5
        _ht5.rule_declared([b for b in _odt_walk(blocks) if b.get("t") == "p"], cfg)
    if _drawn:
        if _hidden:
            drawlabels.show(blocks, _hidden)
        drawlabels.labels(blocks)
    if sfmt in ("docx", "doc", "rtf", "odt") and structure.hconv(cfg, "coverlines") and not cfg.get("slides"):
        from . import titleblock as _tb
        _tb.dates(blocks)
        _tb.fields([b for b in _odt_walk(blocks) if b.get("t") == "p" and b.get("role") == "heading"])
    if (sfmt == "odt" and structure.hconv(cfg, "looklevels") or sfmt == "rtf" and structure.hconv(cfg, "looklevrtf") or
            sfmt in ("docx", "doc", "rtf") and structure.hconv(cfg, "looklevword")) and not structure._DECL[0]:
        from . import lookrank as _lr
        _lr.run([b for b in _odt_walk(blocks) if b.get("t") == "p"], cfg, structure.body_style(blocks)[0])
    if sfmt in ("docx", "doc", "rtf", "odt", "hwp", "hwpx") and structure.hconv(cfg, "tocline"):
        from . import headtree as _ht7
        _ht7.rule_tocline([b for b in _odt_walk(blocks) if b.get("t") == "p"])
    if sfmt in ("docx", "doc", "rtf", "odt", "hwp", "hwpx") and structure.hconv(cfg, "serieshead"):
        from . import headtree as _ht6
        _ht6.rule_series([b for b in _odt_walk(blocks) if b.get("t") == "p"], cfg)
    if sfmt in ("docx", "doc", "rtf", "odt", "hwp", "hwpx") and structure.hconv(cfg, "sibhead"):
        from . import lookrank as _lr2
        _lr2.siblings([b for b in _odt_walk(blocks) if b.get("t") == "p"], *structure.body_style(blocks))
    if sfmt in ("docx", "doc", "rtf", "odt", "hwp", "hwpx") and structure.hconv(cfg, "lookhead") and not cfg.get("slides"):
        from . import lookrank as _lr4
        _lr4.owned(list(_odt_walk(blocks)), *structure.body_style(blocks), tree=blocks)
    if sfmt in ("docx", "doc", "rtf", "odt", "hwp", "hwpx") and structure.hconv(cfg, "smallstart") and not cfg.get("slides"):
        from . import lookrank as _lr3
        _lr3.continued(list(_odt_walk(blocks)), *structure.body_style(blocks))
    if sfmt in ("docx", "doc") and structure.hconv(cfg, "lookword") and not cfg.get("slides") and not structure._DECL[0]:
        from . import lookrank as _lr
        from .formats import docx as _dx
        _lr.run_word(list(_odt_walk(blocks)), cfg, structure.body_style(blocks)[0], (lambda: _dx.marks(path)) if fmt == "docx" else None)
    if sfmt in ("docx", "doc", "rtf", "odt") and not cfg.get("slides") and (structure.hconv(cfg, "titledeep") or structure.hconv(cfg, "numpeers")):
        from . import outline as _ol
        _ol.repair([b for b in _odt_walk(blocks) if b.get("t") == "p"], cfg, lambda k: structure.hconv(cfg, k))
    if sfmt in ("docx", "doc", "rtf", "odt") and structure.hconv(cfg, "itemnest") and not cfg.get("slides"):
        from . import listseries
        listseries.nest(blocks)
    hm_stage = dict(hm)
    tr.fire("heading-stage", hm_stage["path"], **{k: v for k, v in hm_stage.items() if k != "path"})
    stem = os.path.splitext(os.path.basename(path))[0]
    meta = {"file name": os.path.basename(path), "format": fmt}
    meta.update({k: v for k, v in r["meta"].items()})
    ps = None
    if r.get("page_wh"):
        ps = {p: r["page_wh"] for p in range(1, (r.get("n_pages") or 1) + 1)}
    extra = {"comments": r.get("comments") or [], "warnings": r.get("warnings") or []}
    if r.get("notes"):
        extra["notes"] = r["notes"]
    if r.get("toc"):
        extra["toc"] = r["toc"]
    if structure.hconv(cfg, "pagehf") and fmt not in ("html", "htm", "xhtml", "epub", "eml", "msg"):
        chromecap.from_blocks(blocks)
    from . import docmark, slidectx
    _cm = structure.context_marks(cfg)
    _tag = "" if not _cm else slidectx.mark(blocks, _cm) if fmt in structure.SLIDE_FMTS else docmark.of(path, fmt, blocks, r["meta"], _cm) if fmt in docmark.FMTS else ""
    slidectx.TAG.set("" if cfg.get("_context_later") else _tag)
    if _tag and r.get("md_override") is not None and not cfg.get("_context_later"):
        r["md_override"] = docmark.put([(1, r["md_override"])], _tag)[0][1]
    doc, page_mds = (write_outputs if not _MDO.get() else _mdw)(blocks, out_dir, stem, meta, page_md=page_md, page_size=ps,
                                  n_pages=r.get("n_pages"), extra=extra, skip_md=r.get("md_override") is not None,
                                  finalize=lambda d, md: _attach_metadata(d, path, fmt, r["md_override"] if
                                                                          r.get("md_override") is not None else md))
    if tr.ON:
        import json
        with open(os.path.join(out_dir, stem + ".trace.json"), "w", encoding="utf-8") as f:
            json.dump(tr.FIRES, f, ensure_ascii=False, indent=0)
    if r.get("md_override") is not None:
        from . import compactmd
        with _mdopen(os.path.join(out_dir, stem + ".md")) as f:
            f.write(r["md_override"])
        compactmd.keep(os.path.join(out_dir, stem + ".md"), r["md_override"])
        if page_md:
            with open(page_md, "w", encoding="utf-8") as f:
                f.write("<!-- page 1 -->\n" + r["md_override"])
            compactmd.keep(page_md, "<!-- page 1 -->\n" + r["md_override"])
    stats = {"format": fmt, "pages": doc["number of pages"], "secs": round(time.time() - t0, 3),
             "heading_stage": hm_stage}
    if fmt_retry:
        stats["fmt_retry"] = fmt_retry
    if _tag and cfg.get("_context_later"):
        stats["context_mark"] = _tag
    if _later:
        stats["context_mark_sheets"] = _later
    if log:
        log(stats)
    return doc, page_mds, stats


def _attach_metadata(doc, path, fmt, md):
    if os.environ.get("ATPARSER_DOCMETA", "1") == "0":
        return
    try:
        from . import docmeta
        from . import chromecap as _cc
        m = docmeta.extract(path, fmt, md=md, n_pages=doc.get("number of pages"),
                            chrome=_cc.result() if structure.hconv(None, "pagehf") else None)
        docmeta.legacy_fill(doc, m)
        doc["metadata"] = m
    except Exception as e:  # noqa: BLE001
        doc["metadata"] = {"schema": "atparser.metadata/2", "errors": ["extract: %s" % e]}
        if structure.hconv(None, "metastd"):
            from . import docmeta
            doc["metadata"] = docmeta._complete(doc["metadata"])


HEADING_MODEL_URL = ""
HEADING_MODEL_KO_URL = ""
KO_SHARE = 0.3
_PROBE = {}
MARKUP_FMTS = ("html", "htm", "xhtml", "epub", "eml", "msg", "md")


def _model_up(url, ttl=60.0):
    import urllib.request
    ok, ts = _PROBE.get(url, (None, 0.0))
    if ok is not None and time.time() - ts < (ttl if not ok else 600.0):
        return ok
    try:
        with urllib.request.urlopen(url.split("jev+", 1)[-1].rstrip("/") + "/v1/models", timeout=2) as r:
            ok = r.status == 200
    except Exception:  # noqa: BLE001
        ok = False
    _PROBE[url] = (ok, time.time())
    return ok


_HANGUL_CH = _rx22


def _hangul_share(blocks):
    n = h = 0

    def walk(bl):
        nonlocal n, h
        for b in bl:
            if b.get("t") == "box":
                walk(b.get("kids", []))
            elif b.get("t") == "table":
                for row in b.get("rows") or []:
                    for c in row:
                        if isinstance(c, dict):
                            walk(c.get("kids") or [{"text": c.get("text", "")}])
            _t = b.get("text") or ""
            if _t:
                n += sum(map(str.isalpha, _t))
                h += len(_HANGUL_CH.findall(_t))
            if n > 20000:
                return
    walk(blocks)
    return h / n if n else 0.0


def _heading_stage(cfg, fmt, path, blocks=()):
    st = {"path": "rules", "reason": None}
    if cfg.get("no_heading_cleanup"):
        st["reason"] = "headtree off"
        return st
    if "heading_model" in cfg:
        st.update(path="model", reason="cfg hook")
        return st
    url = os.environ.get("ATPARSER_HEADING_MODEL", HEADING_MODEL_URL).strip()
    if url.lower() in ("", "0", "off", "none", "rules"):
        st["reason"] = "disabled"
        return st
    ko_url = os.environ.get("ATPARSER_HEADING_MODEL_KO", HEADING_MODEL_KO_URL).strip()
    lang = "ko" if ko_url and ko_url.lower() not in ("off", "none") and _hangul_share(blocks) >= KO_SHARE else "other"
    st["lang"] = lang
    if lang == "ko":
        url = ko_url
    reps = [u.strip() for u in url.split(",") if u.strip()]
    import zlib
    url = reps[zlib.crc32(os.path.basename(path).encode()) % len(reps)]
    if cfg.get("slides") or fmt in MARKUP_FMTS:
        st["reason"] = "format uses rules (%s)" % fmt
        return st
    if not _model_up(url):
        st["reason"] = "server unreachable: " + url
        return st
    try:
        from hm_hook import make_hook
    except ImportError:
        st["reason"] = "no heading-model client (module hm_hook)"
        return st

    def _fail(msg):
        st.update(path="rules", reason="model request failed: " + str(msg)[:160])
        _PROBE.pop(url, None)
    cfg["heading_model"] = make_hook(url, fmt, os.path.basename(path), log=_fail)
    st.update(path="model", reason=url)
    return st

from . import rsinfer as _rsinfer
_rsinfer.install_convert(globals())

from contextvars import ContextVar as _CV
_MDO = _CV("atparser_mdonly", default=False)


class _MdDone(BaseException):
    def __init__(self, md):
        self.md = md


def _mdstop(md):
    if _MDO.get():
        raise _MdDone(md)


class _MdSink:
    def __enter__(self):
        return self

    def __exit__(self, *a):
        return False

    def write(self, s):
        raise _MdDone(s)


def _mdopen(path):
    return _MdSink() if _MDO.get() else open(path, "w", encoding="utf-8")


def _mdw(*a, **k):
    from .mdapi import md_write
    return md_write(*a, **k)


def _rs_install_detect():
    global detect
    from . import _olememo
    rs = _NAT.rs
    if rs is None or "olesniff" in _NAT.RS_OFF or not hasattr(rs, "detect_install"):
        return
    try:
        detect = rs.detect_install(detect, (_fc.read, _olememo.put))
    except Exception:  # noqa: BLE001
        pass


_rs_install_detect()

from . import rse2e as _rse2e
_rse2e.install(globals())
