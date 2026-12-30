"""Reader for EML and MSG e-mail files."""
import email
import email.header
import email.policy
import os
import re
import struct
import tempfile

from .. import fcache as _fc
from .. import _nat as _NAT
from . import mailtitles
from .html import decode, read_html_text
import re as _re_hoist
_rx1 = _re_hoist.compile('\\s+')
_rx2 = _re_hoist.compile('^\\s*([-*+\\u2022\\u00b7\\u2219\\u25e6\\u2023\\u25cb\\u25cf\\u25aa\\u2013\\u2014]|o(?=\\s)|(\\d{1,3}[.)]|\\(\\d{1,2}\\)|\\([a-zA-Z]\\)|[a-zA-Z][.)]|[\\u2460-\\u2473]|[가-하][.)]))\\s+(?=\\S)')
_rx3 = _re_hoist.compile('^\\s*(?:[-=_*+~#\\u2013\\u2014]{2,}|[-*+\\u2013\\u2014](?=[^\\s\\-=_*+~#\\u2013\\u2014]))')
_rx4 = _re_hoist.compile('[{}();=<>\\[\\]]|->|::|//')
_rx5 = _re_hoist.compile('\\s*\\(?([A-Za-z])[.)]\\s')
_rx6 = _re_hoist.compile('https?:')
_rx7 = _re_hoist.compile('^(\\s*\\d{1,3}[.)][ \\t\\u00a0]+)\\d{1,3}[.)][ \\t\\u00a0]+(?=\\S)')
_rx8 = _re_hoist.compile('^\\s*(?:[\\u2022\\u00b7\\u25aa\\u25cf\\u25cb\\u25e6\\u2023\\u2013]|o(?=[ \\t\\u00a0])|-(?=[ \\t\\u00a0]))[ \\t\\u00a0]*(?=\\S)')
_rx9 = _re_hoist.compile('^(\\s*(?P<m>[A-Za-z]{1,4}[.)])[ \\t\\u00a0]+)(?P=m)[ \\t\\u00a0]+(?=\\S)')
_rx10 = _re_hoist.compile('\\n\\s*\\n')
_rx11 = _re_hoist.compile('\\s*(?:>\\s*)*\\(?([A-Za-z])[.)]\\s+\\S')
_rx12 = _re_hoist.compile('^(\\s*>)+')
_rx13 = _re_hoist.compile('\\s*\\(?[A-Za-z][.)]\\s')
_rx14 = _re_hoist.compile('[.!?:;]\\s*$')
_rx15 = _re_hoist.compile('<figure\\b[^<>]*\\bdata-src=\\"cid:([^\\"]+)\\"', 2)
_rx16 = _re_hoist.compile('[\udc80-\udcff]')
_rx17 = _re_hoist.compile('(?:file)?name\\s*=\\s*"?([^";]+)', 2)
_rx18 = _re_hoist.compile('\\s*\\r?\\n\\s*')
_rx19 = _re_hoist.compile('[^<>()\\",;]+ \\(.+\\)')

MAX_DEPTH = 2


def _nested():
    return os.environ.get("ATPARSER_MAIL_NESTED") != "0"


def _off(name):
    return name in os.environ.get("ATPARSER_MAIL_OFF", "").split(",")


_NO_SUBJECT = "(제목 없음)"
_EN_LABEL = {"보낸 사람": "From", "받는 사람": "To", "참조": "Cc", "날짜": "Date"}
_rx_hangul = re.compile("[가-힣]")


def _header_language(hdr, body):
    if os.environ.get("ATPARSER_MAIL_LABELS") != "auto":
        return hdr
    def has(bl, depth=0):
        for b in bl:
            if _rx_hangul.search(b.get("text") or ""):
                return True
            if depth < 4 and has([k for r in b.get("rows") or [] for c in r for k in c.get("kids") or []] + (b.get("kids") or []), depth + 1):
                return True
        return False
    if (hdr[0]["text"] != _NO_SUBJECT and has(hdr[:1])) or any(_rx_hangul.search(h["text"].split(":", 1)[1]) for h in hdr[1:]) or has(body):
        return hdr
    for h in hdr[1:]:
        k, v = h["text"].split(":", 1)
        h["text"] = _EN_LABEL.get(k, k) + ":" + v
    if hdr[0]["text"] == _NO_SUBJECT:
        hdr[0]["text"] = "(no subject)"
    hdr[0]["mail_en"] = True
    return hdr


def _hdr_blocks(subject, fields):
    out = [{"t": "p", "text": (subject or "").strip() or _NO_SUBJECT, "role": "paragraph", "outline": 1, "style": {}, "mail_head": True}]
    for k, v in fields:
        if v:
            out.append({"t": "p", "text": "%s: %s" % (k, _rx1.sub(" ", v).strip()), "role": "paragraph",
                        "style": {}, "mail_header": True})
    return out


_ITEM_RE = _rx2


_NOT_ITEM = _rx3
_CODEISH = _rx4


def _code_run(lines, is_item):
    items = [x.strip() for x, it in zip(lines, is_item) if it]
    if any(x.startswith("@@") or x.startswith("diff --git") for x in lines):
        return True
    ms = {x[0] for x in items}
    if "+" in ms and "-" in ms:
        return True
    return len(items) >= 2 and sum(1 for x in items if len(_CODEISH.findall(x)) >= 2) * 2 >= len(items)


def _letters_ok(lines, is_item):
    ls = []
    for x, it in zip(lines, is_item):
        m = it and _rx5.match(x)
        if m:
            ls.append(m.group(1))
    return ls, all(ord(b.lower()) - ord(a.lower()) == 1 for a, b in zip(ls, ls[1:])) and len(ls) >= 2


_BR_RUN = re.compile(r"(?:<br\s*/?>(?:\s|&nbsp;|\xa0)*){2,}", re.I)


def _split_brpara(bl):
    out = []
    for b in bl:
        tx = b.get("text") if isinstance(b, dict) else None
        if b.get("t") == "p" and not b.get("list") and isinstance(tx, str) and "\ue000" in tx and \
                not any("\ue000" in (lk[0] or "") for lk in (b.get("links") or [])):
            for piece in tx.split("\ue000"):
                piece = piece.strip()
                if piece:
                    nb = dict(b)
                    nb["text"] = piece
                    if b.get("links"):
                        nb["links"] = [lk for lk in b["links"] if lk[0] in piece] or None
                    out.append(nb)
            continue
        out.append(_unmark(b))
    return out


def _unmark(o):
    if isinstance(o, str):
        return o.replace("\ue000", " ") if "\ue000" in o else o
    if isinstance(o, list):
        return [_unmark(x) for x in o]
    if isinstance(o, tuple):
        return tuple(_unmark(x) for x in o)
    if isinstance(o, dict):
        return {k: _unmark(v) for k, v in o.items()}
    return o


def _quote_depth(line):
    m = _rx12.match(line)
    return m.group(0).count(">") if m else 0


def _body_blocks(html, text):
    if html:
        if not _off("brpara"):
            html = _BR_RUN.sub("\ue000", html)
        bl, _ = read_html_text(html, select_main=False, flat=True)
        bl = _split_brpara(bl)
        bl = [b for b in bl if b.get("role") not in ("header", "footer")]
        bl = [b for b in bl if not (b.get("t") == "figure" and not (b.get("alt") or "").strip()
                                    and _rx6.match(b.get("src") or ""))]
        for b in bl:
            ls = b.get("list") if b.get("t") == "p" else None
            if ls:
                tx = b.get("text") or ""
                tx2 = _rx7.sub(r"\1", tx) if ls.get("ordered") else \
                    _rx8.sub("", tx)
                if ls.get("ordered"):
                    tx2 = _rx9.sub(r"\1", tx2)
                if tx2 != tx:
                    b["text"] = tx2
            if b.get("t") == "p" and not b.get("list") and _NOT_ITEM.match(b.get("text") or ""):
                b["mail_nolist"] = True
        return bl
    from ..structure import hconv
    para_end = hconv(None, "mailquotepara")
    out = []
    runs = []
    for chunk in _rx10.split((text or "").replace("\r\n", "\n")):
        lines = [x.rstrip() for x in chunk.split("\n") if x.strip()]
        cur = []
        for x in lines:
            q = x.lstrip().startswith(">")
            if q and para_end and not _rx12.sub("", x).strip():
                if cur:
                    runs.append([y for _, y in cur])
                    cur = []
                continue
            if cur and (cur[-1][0] != q or (q and para_end and _quote_depth(cur[-1][1]) != _quote_depth(x))):
                runs.append([y for _, y in cur])
                cur = []
            cur.append((q, x))
        if cur:
            runs.append([y for _, y in cur])
    _LET = _rx11
    lets = []
    for lines in runs:
        ml = [m.group(1).lower() for m in (_LET.match(x) for x in lines) if m]
        lets.append((ml[0], ml[-1]) if ml else None)
    for ri, lines in enumerate(runs):
        if not lines:
            continue
        quoted = all(x.lstrip().startswith(">") for x in lines)
        if quoted:
            lines = [_rx12.sub("", x).rstrip() for x in lines]
            lines = [x for x in lines if x.strip()]
            if not lines:
                continue
        is_item = [bool(_ITEM_RE.match(x)) and not _NOT_ITEM.match(x) for x in lines]
        lt, lok = _letters_ok(lines, is_item)
        if lt and not lok and len(lt) == 1:
            pv = lets[ri - 1] if ri else None
            nx = lets[ri + 1] if ri + 1 < len(lets) else None
            c = lt[0].lower()
            lok = bool((pv and ord(c) - ord(pv[1]) == 1) or (nx and ord(nx[0]) - ord(c) == 1))
        if lt and not lok:
            is_item = [it and not _rx13.match(x) for x, it in zip(lines, is_item)]
        if sum(is_item) and _code_run(lines, is_item):
            is_item = [False] * len(lines)
        if sum(is_item) >= 1 and (sum(is_item) >= 2 or len(lines) == 1 or is_item[0]):
            para, items = [], []
            for x, it in zip(lines, is_item):
                lead = len(x) - len(x.lstrip())
                if it:
                    items.append([lead, x.strip()])
                elif items and items[-1][0] is not None and not _NOT_ITEM.match(x) and (lead > items[-1][0] or not _rx14.search(items[-1][1])
                                                              or not x.strip()[:1].isupper()):
                    items[-1][1] += " " + x.strip()
                elif items:
                    items.append([None, x.strip()])
                else:
                    para.append(x.strip())
            if para:
                out.append({"t": "p", "text": "\n".join(para), "role": "paragraph", "style": {}, "quoted": quoted or None, "mail_nolist": True})
            stack = []
            for lead, t in items:
                b = {"t": "p", "text": t, "role": "paragraph", "style": {}, "quoted": quoted or None}
                if lead is None:
                    b["mail_nolist"] = True
                if lead is not None:
                    while stack and stack[-1] > lead:
                        stack.pop()
                    if not stack or stack[-1] < lead:
                        stack.append(lead)
                    mo = _ITEM_RE.match(t)
                    if mo and mo.group(2):
                        mk = mo.group(2)
                        b["list"] = {"level": len(stack) - 1, "ordered": True, "marker": mk, "explicit": True}
                    else:
                        b["text"] = t[mo.end(1):].strip() if mo else t
                        b["list"] = {"level": len(stack) - 1, "ordered": False, "marker": "\u2022", "explicit": True}
                out.append(b)
            continue
        t = " ".join(x.strip().lstrip(">").strip() for x in lines) if quoted else "\n".join(x.strip() for x in lines)
        out.append({"t": "p", "text": t, "role": "paragraph", "style": {}, "quoted": quoted or None, "mail_nolist": True})
    return out


def _norm_cid(c):
    from urllib.parse import unquote
    c = unquote((c or "").strip())
    if c.lower().startswith("cid:"):
        c = c[4:]
    return c.strip().strip("<>").strip().lower()


def _rendered_cids(blocks):
    out = set()

    def walk(o):
        if isinstance(o, dict):
            if o.get("t") == "figure" and o.get("src"):
                sv = str(o["src"])
                if sv.lower().startswith("cid:"):
                    out.add(_norm_cid(sv))
                elif not sv.lower().startswith(("att:", "data:")):
                    out.add("loc:" + _norm_cid(sv))
            for v in o.values():
                walk(v)
        elif isinstance(o, (list, tuple)):
            for v in o:
                walk(v)
        elif isinstance(o, str) and "cid:" in o.lower():
            for m in _rx15.finditer(o):
                out.add(_norm_cid(m.group(1)))
    walk(blocks)
    return out


_rx_imgcid = re.compile(r"<img\b[^>]*?\bsrc\s*=\s*[\"']?\s*cid:([^\"'\s>]+)", re.I)


def _html_cid_refs(html):
    return {_norm_cid(m.group(1)) for m in _rx_imgcid.finditer(html or "")}


def _attachments(blocks, atts, depth, refs=()):
    from ..structure import hconv
    inl, nn, asrc = hconv(None, "attinline") and not _off("inline"), hconv(None, "attnoname"), hconv(None, "attsrc")
    rend = _rendered_cids(blocks) if inl else set()
    out = []
    label = "Attachment" if any(b.get("mail_en") for b in blocks[:1]) else "첨부"
    for a in atts:
        name, data, cid = a[0], a[1], a[2]
        loader = a[3] if len(a) > 3 else None
        if inl and data and _is_rendered(rend, cid, a[4] if len(a) > 4 else None):
            continue
        if inl and data and cid and _norm_cid(cid) in refs:
            out.append({"t": "figure", "kind": "image", "alt": "", "src": ("att:%s" % name) if asrc else None})
            continue
        if nn and not data and loader is None:
            continue
        out.extend(_attachment_blocks(name, data, depth, asrc, loader, len(a) > 5 and a[5] == "mail", label))
    return out


def _is_rendered(rend, cid, loc):
    if cid and _norm_cid(cid) in rend:
        return True
    return bool(loc) and ("loc:" + _norm_cid(loc)) in rend


_USE_MD_OVERRIDE = os.environ.get("ATPARSER_MAIL_MDOVR", "0") == "1"
_PIC_EXT = (".png", ".jpg", ".jpeg", ".gif", ".bmp", ".webp", ".tif", ".tiff", ".ico", ".svg")


def _md_blocks(md):
    from . import text as T
    src, _title = T.split_front_matter(md)
    blocks, _meta = read_html_text("<html><body>%s</body></html>" % T._md_parser().render(src))
    for b in blocks:
        b["page"] = 1
    return blocks


def _embedded_blocks(r, fmt, shift):
    from .. import structure
    md = ((r.get("passthrough") or {}).get("md") if r.get("passthrough") else None) or (r.get("md_override") if _USE_MD_OVERRIDE else None)
    if md is not None and not _off("md") and (md.strip() or r.get("passthrough")):
        blocks = _md_blocks(md)
        infer = False
    else:
        blocks = r["blocks"]
        infer = os.environ.get("ATPARSER_ATT_INFER", "1") != "0" and fmt not in ("eml", "msg")
    if infer:
        cfg = dict(r.get("cfg") or {}, _fmt=fmt, slides=fmt in ("pptx", "ppt", "odp", "xlsx", "xls", "ods", "csv"))
        blocks = structure.infer(blocks, cfg)

    def walk(bl):
        for b in bl:
            if b.get("t") == "box":
                walk(b.get("kids", []))
            elif b.get("t") == "p" and b.get("role") == "heading" and b.get("level"):
                b["outline"] = min(6, b.pop("level") + shift)
                b["role"] = "paragraph"
                b["mail_head"] = True
            elif b.get("t") == "p" and b.get("outline"):
                b["outline"] = min(6, b["outline"] + shift)
                b["mail_head"] = True
            if b.get("t") == "p":
                b.pop("_authlv", None)
    walk(blocks)
    return blocks


def _attachment_blocks(name, data, depth, att_src=False, loader=None, is_mail=False, label="첨부"):
    out = [{"t": "p", "text": "%s: %s" % (label, name), "role": "paragraph", "outline": 2, "style": {}, "mail_head": True}]
    if depth >= MAX_DEPTH or not (data or loader) or (is_mail and not _nested()):
        return out
    ext = os.path.splitext(name or "")[1].lower()
    if loader is None and ext in _PIC_EXT:
        out.append({"t": "figure", "kind": "image", "alt": "", "src": ("att:%s" % name) if att_src else None})
        return out
    d = tempfile.mkdtemp(prefix="atparser_att_")
    try:
        if loader is not None:
            r, fmt = loader(depth + 1), "msg"
        else:
            p = os.path.join(d, "att" + ext)
            with open(p, "wb") as f:
                f.write(data)
            from ..convert import detect, read_any
            fmt = detect(p)
            if fmt in ("eml", "msg") and not _nested():
                return out
            r = read_any(p, fmt, depth + 1)
        if r:
            out.extend(_embedded_blocks(r, fmt, 2))
    except Exception as e:  # noqa: BLE001
        out.append({"t": "p", "text": ("(첨부 해석 불가: %s)" if label == "첨부" else "(attachment not readable: %s)") % type(e).__name__, "role": "paragraph", "style": {}})
    finally:
        import shutil
        shutil.rmtree(d, ignore_errors=True)
    return out


_FIELD_LABELS = {
    "subject": ("subject", "제목", "主题", "主題", "件名", "betreff", "objet", "asunto", "oggetto", "onderwerp", "assunto", "тема", "konu", "ämne"),
    "from": ("from", "sender", "보낸 사람", "보낸사람", "보낸이", "发件人", "寄件者", "寄件人", "差出人", "送信者", "von", "de", "da", "van", "från",
             "от", "от кого", "expéditeur", "absender", "remitente", "mittente", "afsender", "gönderen"),
    "to": ("to", "recipient", "recipients", "받는 사람", "받는사람", "받는이", "收件人", "收件者", "宛先", "宛名", "an", "à", "para", "a", "aan", "till",
           "кому", "empfänger", "destinataire", "destinatario", "til"),
    "cc": ("cc", "참조", "抄送", "副本", "kopie", "copia", "копия"),
    "date": ("date", "sent", "날짜", "보낸 날짜", "보낸 시간", "발송일", "일시", "日期", "发送时间", "發送時間", "寄件日期", "日付", "送信日時", "datum",
             "gesendet", "fecha", "enviado", "envoyé", "data", "inviato", "дата", "отправлено", "skickat", "verzonden"),
}
_LABEL_FIELD = {lab: f for f, labs in _FIELD_LABELS.items() for lab in labs}
_rx_hdrline = re.compile(r"^\s*([^\W\d_][^:\uff1a\n]{0,23}?)\s*[:\uff1a]\s*(.*?)\s*$", re.S)
_rx_addr = re.compile(r"[\w.+%-]+@[\w.-]+\.\w+")
_rx_angle = re.compile(r"<[^<>]*>")
_rx_dnum = re.compile(r"(\d{4})\s*[-./년]\s*(\d{1,2})\s*[-./월]\s*(\d{1,2})")
_rx_tnum = re.compile(r"(\d{1,2}):(\d{2})")
_MIME_LABEL_FIELD = {"보낸 사람": "from", "받는 사람": "to", "참조": "cc", "날짜": "date"}


def _flat(t):
    import html as _h
    return _rx1.sub(" ", _h.unescape(re.sub(r"[*_`\\]", "", t or ""))).strip().casefold()


def _same_subject(a, b):
    import difflib
    x, y = (re.sub(r"[\W_]+", "", _flat(t)) for t in (a, b))
    if not x or not y:
        return False
    return x == y or (min(len(x), len(y)) >= 6 and difflib.SequenceMatcher(None, x, y).ratio() >= 0.85)


def _hdr_split(line):
    m = _rx_hdrline.match(line)
    if not m:
        return None
    f = _LABEL_FIELD.get(_rx1.sub(" ", m.group(1)).strip().casefold())
    return (f, m.group(2)) if f else None


def _people(v):
    out = []
    for it in re.split(r"[;,\n]", _flat(v)):
        it = it.strip()
        if not it:
            continue
        out.append((set(_rx_addr.findall(it)), _rx_angle.sub("", it).strip(" \"'()")))
    return out


def _same_people(mime, body):
    pm, bb = _people(mime), _flat(body)
    if not pm:
        return False
    for addrs, name in pm:
        if not ((addrs and all(a in bb for a in addrs)) or (name and name in bb)):
            return False
    return True


def _to_utc(v):
    import datetime
    import email.utils
    v = (v or "").strip()
    if not v:
        return None
    try:
        d = email.utils.parsedate_to_datetime(v)
        if d is not None:
            if d.tzinfo is not None:
                d = (d - d.utcoffset()).replace(tzinfo=None)
            return d
    except Exception:  # noqa: BLE001
        pass
    m = _rx_dnum.search(v)
    if m:
        try:
            t = _rx_tnum.search(v, m.end())
            return datetime.datetime(int(m.group(1)), int(m.group(2)), int(m.group(3)), int(t.group(1)) if t else 0, int(t.group(2)) if t else 0)
        except ValueError:
            return None
    return None


def _same_date(mime, body):
    a, b = _to_utc(mime), _to_utc(body)
    if a is None or b is None:
        return False
    d = abs((a - b).total_seconds())
    if _rx_tnum.search(body or ""):
        return d <= 120 or (d <= 15 * 3600 and not re.search(r"[+-]\d{2}:?\d{2}\s*$|\b(?:GMT|UTC|Z)\b", body or ""))
    return a.date() == b.date() or d <= 24 * 3600


def _body_header_copy(fields, body):
    subj = _flat(fields.get("subject"))
    i, title, subj_hdr, covered, bad = 0, False, False, set(), 0
    n = len(body)
    while i < n and i < 12:
        b = body[i]
        if b.get("t") != "p" or b.get("list") or b.get("quoted") or b.get("in_cell"):
            break
        lines = [x for x in (b.get("text") or "").split("\n") if x.strip()]
        if not lines:
            break
        if i == 0 and subj and len(lines) == 1 and _hdr_split(lines[0]) is None and _same_subject(lines[0], subj):
            title = True
            i += 1
            continue
        parts = [_hdr_split(x) for x in lines]
        if any(x is None for x in parts):
            break
        for f, v in parts:
            if f == "subject":
                if subj and _same_subject(v, subj):
                    subj_hdr = True
                else:
                    bad += 1
            elif f in ("from", "to", "cc", "date"):
                ok = _same_date if f == "date" else _same_people
                if fields.get(f) and ok(fields[f], v):
                    covered.add(f)
                else:
                    bad += 1
        i += 1
    if i == 0 or bad or not covered:
        return None
    if not (title or subj_hdr) and len(covered) < 2:
        return None
    return i, covered, title


def _join_header(hdr, body, fields):
    try:
        cp = None if _off("hdr") else _body_header_copy(fields, body)
    except Exception:  # noqa: BLE001
        cp = None
    if not cp:
        return _header_language(hdr, body) + body
    n, covered, title = cp
    keep = [h for h in hdr[1:] if _MIME_LABEL_FIELD.get((h.get("text") or "").split(":", 1)[0]) not in covered]
    _header_language(hdr[:1] + keep, body)
    head = list(body[:n])
    if not title:
        head = [hdr[0]] + head
    elif hdr[0].get("mail_en"):
        head[0]["mail_en"] = True
    return head + keep + body[n:]


_SUR = _rx16


def _raw8(msg, name, hint):
    for k, raw in msg.raw_items():
        if k.lower() == name and _SUR.search(str(raw)):
            t = decode(str(raw).encode("utf-8", "surrogateescape"), hint)
            if "=?" in t:
                try:
                    t = str(email.header.make_header(email.header.decode_header(t)))
                except Exception:  # noqa: BLE001
                    pass
            return t
    return None


def _fname(part, hint):
    name = part.get_filename()
    if name and "\ufffd" in name and encfix():
        for hn in ("content-disposition", "content-type"):
            raw = _raw8(part, hn, hint)
            if raw:
                m = _rx17.search(raw)
                if m:
                    return m.group(1).strip()
    return name


def encfix():
    from ..structure import hconv
    return hconv(None, "encfix")


_NESTED_MAIL = ("message/rfc822", "message/global")


def _leaves(part, top=True, alt=False):
    if part.is_multipart() and (top or part.get_content_type() not in _NESTED_MAIL):
        a = alt or part.get_content_subtype() == "alternative"
        for sub in part.iter_parts():
            yield from _leaves(sub, False, a)
    else:
        yield part, alt


def _part_bytes(part):
    if part.get_content_type() in _NESTED_MAIL:
        pl = part.get_payload()
        cte = str(part.get("Content-Transfer-Encoding", "") or "").strip().lower()
        if not isinstance(pl, list) or cte in ("base64", "quoted-printable"):
            try:
                if isinstance(pl, list):
                    raw = part.as_bytes()
                    body = re.split(rb"\r?\n\r?\n", raw, 1)[-1]
                    import base64
                    import quopri
                    return base64.b64decode(body) if cte == "base64" else quopri.decodestring(body)
                return part.get_payload(decode=True) or b""
            except Exception:  # noqa: BLE001
                return b""
        sub = pl[0] if pl else None
        if sub is None:
            return b""
        try:
            return sub.as_bytes()
        except Exception:  # noqa: BLE001
            return sub.as_string(policy=email.policy.compat32).encode("utf-8", "surrogateescape")
    try:
        return part.get_payload(decode=True) or b""
    except Exception:  # noqa: BLE001
        return b""


def _unnamed(part, k):
    import mimetypes
    ct = part.get_content_type()
    if ct in _NESTED_MAIL:
        pl = part.get_payload()
        sub = pl[0] if isinstance(pl, list) and pl else None
        subj = str(sub.get("subject", "") or "").strip() if sub is not None else ""
        return (re.sub(r"[\\/:*?\"<>|\r\n]+", " ", subj).strip()[:60] or "message") + ".eml"
    ext = mimetypes.guess_extension(ct) or ""
    if ext == ".jpe":
        ext = ".jpg"
    cid = _norm_cid(part.get("Content-ID"))
    if cid:
        loc = cid.split("@")[0]
        if loc and re.fullmatch(r"[\w.\- ]{1,80}", loc):
            return loc if os.path.splitext(loc)[1].lower() in _PIC_EXT or not ext else loc + ext
    return "attachment%d%s" % (k, ext) if k else "attachment" + ext


def read_eml(path, depth=0):
    from ..structure import hconv
    _raw = _fc.read(path)
    msg = email.message_from_bytes(_raw, policy=email.policy.default)
    _fc.share_eml(_raw, msg, path)
    html = text = None
    atts = []
    hint = None
    if encfix():
        for part in msg.walk():
            if not part.is_multipart() and part.get_content_maintype() == "text" and part.get_content_charset():
                hint = part.get_content_charset()
                break
    for part, in_alt in _leaves(msg):
        try:
            disp = part.get_content_disposition()
        except Exception:  # noqa: BLE001
            disp = None
        ctype = part.get_content_type()
        loc = part.get("Content-Location")
        if ctype in _NESTED_MAIL or disp == "attachment" or (part.get_filename() and disp != "inline"):
            atts.append((_fname(part, hint) or (_unnamed(part, 0) if ctype in _NESTED_MAIL else "attachment"), _part_bytes(part),
                         part.get("Content-ID"), None, loc, "mail" if ctype in _NESTED_MAIL else None))
            continue
        if ctype not in ("text/html", "text/plain") and not part.get_filename():
            if ctype.startswith("image/") and part.get("Content-ID"):
                data = _part_bytes(part)
                if data:
                    atts.append((_unnamed(part, len(atts) + 1), data, part.get("Content-ID"), None, loc))
            continue
        try:
            body = part.get_content()
        except Exception:  # noqa: BLE001
            raw = _part_bytes(part)
            body = decode(raw, part.get_content_charset() if encfix() else None)
        if encfix() and ctype in ("text/plain", "text/html") and isinstance(body, str) and ("\ufffd" in body or _SUR.search(body)):
            body = decode(part.get_payload(decode=True) or b"", part.get_content_charset())
        if ctype == "text/html" and html is None:
            html = body if isinstance(body, str) else decode(body)
        elif ctype == "text/plain" and text is None:
            text = body if isinstance(body, str) else decode(body)
        elif ctype == "text/plain" and not in_alt and html is None and not _off("xtext") and isinstance(body, str) and body.strip():
            text = text + "\n\n" + body
        elif ctype not in ("text/html", "text/plain") and part.get_filename():
            atts.append((part.get_filename(), _part_bytes(part), part.get("Content-ID"), None, loc))
    def _legacy_addr(n):
        if n not in ("from", "to", "cc") or not hconv(None, "mailcomment"):
            return None
        for k_, raw in msg.raw_items():
            if k_.lower() == n and isinstance(raw, str):
                try:
                    dec = str(email.header.make_header(email.header.decode_header(_rx18.sub(" ", raw)))).strip()
                except Exception:  # noqa: BLE001
                    return None
                if _rx19.fullmatch(dec) and "<" not in dec:
                    return dec
                return None
        return None

    _hvc = {}

    def hv(n):
        if n in _hvc:
            return _hvc[n]
        r = _hvc[n] = hv0(n)
        return r

    def hv0(n):
        la = _legacy_addr(n)
        if la:
            return la
        v = str(msg.get(n, "") or "")
        if "\ufffd" in v and encfix():
            v = _raw8(msg, n, hint) or v
        return v
    hdr = _hdr_blocks(hv("subject"), [("보낸 사람", hv("from")), ("받는 사람", hv("to")), ("참조", hv("cc")),
                                   ("날짜", hv("date"))])
    body_blocks = _body_blocks(html, text)
    if html and hconv(None, "mailhead"):
        mailtitles.mark(body_blocks, html, hv("subject"))
    blocks = _join_header(hdr, body_blocks, {"subject": hv("subject"), "from": hv("from"), "to": hv("to"),
                                             "cc": hv("cc"), "date": hv("date")})
    blocks.extend(_attachments(blocks, atts, depth, _html_cid_refs(html)))
    from ..structure import hconv
    for b in blocks:
        if hconv(None, "attpage1"):
            b["page"] = 1
        else:
            b.setdefault("page", 1)
    meta = {"title": hv("subject") or None, "author": hv("from") or None,
            "creation date": hv("date") or None, "modification date": None}
    return {"blocks": blocks, "meta": meta, "n_pages": 1, "page_wh": None, "comments": [], "warnings": [],
            "cfg": {"implicit_headings": False}}


def _prop(ole, storage, tag, kinds=("001F", "001E", "0102")):
    for k in kinds:
        name = "%s__substg1.0_%s%s" % (storage, tag, k)
        try:
            data = ole.openstream(name).read() if ole.exists(name) else None
        except Exception:
            data = None
        if data is not None:
            if k == "001F":
                return data.decode("utf-16-le", "replace").rstrip("\x00")
            if k == "001E":
                return decode(data, _codepage(ole, storage, tag in ("1000", "1013"), data)).rstrip("\x00")
            return data
    return None


_EMB_MSG = "__substg1.0_3701000D"
_CP_NAME = {874: "cp874", 932: "cp932", 936: "gb18030", 949: "cp949", 950: "big5hkscs", 1361: "johab", 20866: "koi8-r", 21866: "koi8-u",
            28592: "iso8859-2", 28595: "iso8859-5", 28597: "iso8859-7", 51932: "euc_jp", 51949: "cp949", 54936: "gb18030",
            1250: "cp1250", 1251: "cp1251", 1253: "cp1253", 1254: "cp1254", 1255: "cp1255", 1256: "cp1256", 1257: "cp1257", 1258: "cp1258"}
_rx_charset = re.compile(rb"charset\s*=\s*[\"']?[A-Za-z0-9_\-]+")
_LANG_CP = {0x01: 1256, 0x02: 1251, 0x05: 1250, 0x08: 1253, 0x0D: 1255, 0x0E: 1250, 0x11: 932, 0x12: 949, 0x15: 1250, 0x18: 1250, 0x19: 1251,
            0x1A: 1250, 0x1B: 1250, 0x1C: 1250, 0x1E: 874, 0x1F: 1254, 0x20: 1256, 0x22: 1251, 0x23: 1251, 0x24: 1250, 0x25: 1257, 0x26: 1257,
            0x27: 1257, 0x29: 1256, 0x2A: 1258, 0x2F: 1251}


def _codepage(ole, storage, body=False, data=b""):
    if body and _rx_charset.search(data[:4096]):
        return None
    parts = [x for x in storage.split("/") if x]
    while parts and parts[-1] != _EMB_MSG:
        parts.pop()
    st = "".join(x + "/" for x in parts)
    known = ole.__dict__.setdefault("_atparser_cp", {})
    if st not in known:
        msg, net, loc = (_fixed(ole, st, t, 3) or 0 for t in (0x3FFD, 0x3FDE, 0x3FF1))
        lang = (950 if loc in (0x0404, 0x0C04, 0x1404) else 936) if loc & 0x3FF == 4 else _LANG_CP.get(loc & 0x3FF, 1252) if loc else 0
        known[st] = (_CP_NAME.get(msg or lang or net), _CP_NAME.get(net or msg or lang))
    return known[st][bool(body)]


def _fixed(ole, storage, tag, kind):
    name = storage + "__properties_version1.0"
    try:
        data = ole.openstream(name).read() if ole.exists(name) else None
    except Exception:  # noqa: BLE001
        data = None
    if data is None:
        return None
    off = 32 if storage == "" else 24 if storage.endswith(_EMB_MSG + "/") else 8
    for i in range(off, len(data) - 15, 16):
        t = struct.unpack_from("<I", data, i)[0]
        if (t >> 16) == tag and (t & 0xFFFF) == kind:
            return struct.unpack_from("<I", data, i + 8)[0]
    return None


def _systime(ole, storage, tag):
    name = storage + "__properties_version1.0"
    try:
        data = ole.openstream(name).read() if ole.exists(name) else None
    except Exception:  # noqa: BLE001
        data = None
    if data is None:
        return None
    off = 32 if storage == "" else 24 if storage.endswith(_EMB_MSG + "/") else 8
    import datetime
    for i in range(off, len(data) - 15, 16):
        t = struct.unpack_from("<I", data, i)[0]
        if (t >> 16) == tag and (t & 0xFFFF) == 0x0040:
            v = struct.unpack_from("<Q", data, i + 8)[0]
            if not v:
                return None
            try:
                return (datetime.datetime(1601, 1, 1) + datetime.timedelta(microseconds=v // 10)).strftime("%Y-%m-%d %H:%M:%S UTC")
            except OverflowError:
                return None
    return None


_LZ_DICT = (b'{\\rtf1\\ansi\\mac\\deff0\\deftab720{\\fonttbl;}{\\f0\\fnil \\froman \\fswiss \\fmodern \\fscript \\fdecor MS Sans SerifSymbol'
            b'Arial' b'Times New RomanCourier{\\colortbl\\red0\\green0\\blue0\r\n\\par \\pard\\plain\\f0\\fs20\\b\\i\\u\\tab\\tx')


def _rtf_decompress(data):
    if _NAT.engine is not None and "mail" not in _NAT.OFF and hasattr(_NAT.engine, "lzfu"):
        _r = _NAT.engine.lzfu(data, _LZ_DICT)
        if _r is not False:
            return _r
    if len(data) < 16:
        return None
    csize, rsize, magic, _crc = struct.unpack_from("<IIII", data, 0)
    body = data[16:]
    if magic == 0x414C454D:
        return body[:rsize]
    if magic != 0x75465A4C:
        return None
    buf = bytearray(_LZ_DICT) + bytearray(4096 - len(_LZ_DICT))
    wp = len(_LZ_DICT)
    out = bytearray()
    append = out.append
    blen = len(body)
    i, end = 0, min(blen, max(0, csize - 12))
    olen = 0
    while i < end and olen < rsize:
        ctl = body[i]
        i += 1
        for bit in range(8):
            if i >= end or olen >= rsize:
                break
            if ctl & (1 << bit):
                if i + 1 >= blen:
                    return bytes(out)
                ref = (body[i] << 8) | body[i + 1]
                i += 2
                off, ln = ref >> 4, (ref & 15) + 2
                if off == wp:
                    return bytes(out)
                for k in range(ln):
                    c = buf[(off + k) & 4095]
                    append(c)
                    buf[wp] = c
                    wp = (wp + 1) & 4095
                olen += ln
            else:
                c = body[i]
                i += 1
                append(c)
                buf[wp] = c
                wp = (wp + 1) & 4095
                olen += 1
    return bytes(out)


_RTF_SKIP = {"fonttbl", "colortbl", "stylesheet", "info", "pict", "object", "header", "footer", "themedata", "colorschememapping",
             "datastore", "latentstyles", "listtable", "listoverridetable", "rsidtbl", "generator", "mhtmltag"}
_RTF_CHAR = {"lquote": "\u2018", "rquote": "\u2019", "ldblquote": "\u201c", "rdblquote": "\u201d", "bullet": "\u2022",
             "endash": "\u2013", "emdash": "\u2014", "tab": "\t", "emspace": " ", "enspace": " ", "~": "\u00a0"}


_RH_ANSICPG = re.compile(rb"\\ansicpg(\d+)")
_RH_TAGSTART = re.compile(rb"\\\*\s*\\([a-z]+)")
_RH_INT = re.compile(rb"-?\d*")
_RH_DEST = re.compile(rb"\\([a-z]+)")
_RH_HEX = re.compile(rb"[0-9a-fA-F]{2}")
_RH_WORD = re.compile(rb"\\([a-zA-Z]+)(-?\d+)? ?")
_RH_RUN = re.compile(rb"[^{}\\\r\n]+")


def _rtf_html(rtf):
    if b"\\fromhtml" not in rtf[:600]:
        return None
    m = _RH_ANSICPG.search(rtf[:600])
    cp = "cp%s" % m.group(1).decode() if m else "cp1252"
    try:
        "".encode(cp)
    except LookupError:
        cp = "cp1252"
    out, pend = [], bytearray()
    stack = []
    htmlrtf, tag, skip, uc = False, False, False, 1
    i, n = 0, len(rtf)
    skip_chars = 0

    def flush():
        if pend:
            out.append(bytes(pend).decode(cp, "replace"))
            pend.clear()

    def emitting():
        return not skip and (not htmlrtf or tag)
    while i < n:
        c = rtf[i:i + 1]
        if c == b"{":
            stack.append((htmlrtf, tag, skip, uc))
            i += 1
            if rtf[i:i + 2] == b"\\*":
                m = _RH_TAGSTART.match(rtf, i, i + 40)
                if m and m.group(1).startswith(b"htmltag"):
                    tag = True
                    i = m.end()
                    m2 = _RH_INT.match(rtf, i)
                    i = m2.end()
                    if rtf[i:i + 1] == b" ":
                        i += 1
                else:
                    skip = True
            else:
                m = _RH_DEST.match(rtf, i, i + 30)
                if m and m.group(1).decode() in _RTF_SKIP:
                    skip = True
        elif c == b"}":
            if stack:
                htmlrtf, tag, skip, uc = stack.pop()
            i += 1
        elif c == b"\\":
            nx = rtf[i + 1:i + 2]
            if nx in (b"\\", b"{", b"}"):
                if emitting():
                    flush()
                    out.append(nx.decode())
                i += 2
            elif nx == b"'":
                if emitting() and skip_chars == 0:
                    pend.append(int(rtf[i + 2:i + 4], 16) if _RH_HEX.fullmatch(rtf, i + 2, i + 4) else 63)
                elif skip_chars:
                    skip_chars -= 1
                i += 4
            elif nx in (b"~", b"-", b"_"):
                if emitting():
                    flush()
                    out.append("\u00a0" if nx == b"~" else "")
                i += 2
            elif nx in (b"\r", b"\n"):
                i += 2
            else:
                m = _RH_WORD.match(rtf, i, i + 40)
                if not m:
                    i += 2
                    continue
                w, p = m.group(1).decode(), m.group(2)
                i = m.end()
                if w == "htmlrtf":
                    htmlrtf = p is None or int(p) != 0
                elif w == "uc" and p:
                    uc = int(p)
                elif w == "u" and p:
                    if emitting():
                        flush()
                        v = int(p)
                        out.append(chr(v + 65536 if v < 0 else v))
                    skip_chars = uc
                elif w in ("par", "line") and emitting() and not tag:
                    flush()
                    out.append("\n")
                elif w in _RTF_CHAR and emitting():
                    flush()
                    out.append(_RTF_CHAR[w])
        elif c in (b"\r", b"\n"):
            i += 1
        else:
            run = _RH_RUN.match(rtf, i).group()
            i += len(run)
            if skip_chars:
                k = min(skip_chars, len(run))
                skip_chars -= k
                run = run[k:]
            if run and emitting():
                pend += run
    flush()
    return "".join(out)


def _rtf_body(rr, depth):
    import shutil
    d = tempfile.mkdtemp(prefix="atparser_rtf_")
    try:
        p = os.path.join(d, "body.rtf")
        with open(p, "wb") as f:
            f.write(rr)
        from ..convert import read_any
        r = read_any(p, "rtf", depth)
        bl = _embedded_blocks(r, "rtf", 0) if r else []
        return bl if any((b.get("text") or "").strip() or b.get("t") in ("table", "figure") for b in bl) else None
    finally:
        shutil.rmtree(d, ignore_errors=True)


def _addr_on():
    return os.environ.get("ATPARSER_MAIL_ADDR") != "0"


def _smtp(ole, st, tags=(("39FE", None), ("5D01", None), ("3003", "3002"), ("0C1F", "0C1E"))):
    for tag, ty in tags:
        v = _prop(ole, st, tag)
        if isinstance(v, str) and "@" in v and "/" not in v and " " not in v.strip():
            t = _prop(ole, st, ty) if ty else "SMTP"
            if ty is None or t is None or str(t).upper() == "SMTP":
                return v.strip()
    return ""


def _dec_words(v):
    if not isinstance(v, str) or "=?" not in v or _off("words"):
        return v
    try:
        return str(email.header.make_header(email.header.decode_header(_rx18.sub(" ", v)))).strip() or v
    except Exception:  # noqa: BLE001
        return v


def _who(name, addr):
    name = (name or "").strip()
    if not name or not addr or addr.lower() in name.lower():
        return name or addr
    return "%s <%s>" % (name, addr)


def _msg_sender(ole, st):
    for name, smtp, tags in (("0C1A", "5D01", None), ("0042", "5D02", (("5D02", None), ("0065", "0064")))):
        who = _dec_words(_prop(ole, st, name) or _prop(ole, st, smtp) or "")
        if _addr_on():
            who = _who(who, _smtp(ole, st, tags) if tags else _smtp(ole, st))
        if who.strip():
            return who
    return ""


def _msg_people(ole, st, kind, shown):
    if not _addr_on():
        return shown
    try:
        entries = ole.listdir(storages=True, streams=False)
    except Exception:  # noqa: BLE001
        return shown
    parts = [x for x in st.split("/") if x]
    rec = sorted({"/".join(e) for e in entries if len(e) == len(parts) + 1 and list(e[:len(parts)]) == parts
                  and e[-1].startswith("__recip_version1.0_")})
    out, found = [], []
    for r in rec:
        r += "/"
        if _fixed(ole, r, 0x0C15, 3) != kind:
            continue
        name = _dec_words(_prop(ole, r, "3001") or "")
        addr = _smtp(ole, r)
        w = _who(name, addr)
        if w:
            out.append(w)
            found.append(addr or name)
    if len(out) < sum(bool(x.strip()) for x in (shown or "").split(";")):
        return shown
    if shown and all(a.lower() in shown.lower() for a in found):
        return shown
    return "; ".join(out) if out else shown


def _transport_date(ole, st):
    h = _prop(ole, st, "007D")
    m = re.search(r"(?mi)^Date:[ \t]*(\S[^\r\n]*)", h) if isinstance(h, str) else None
    return m.group(1).strip() if m and _to_utc(m.group(1)) else None


def _msg_result(ole, st, depth):
    subject = _dec_words(_prop(ole, st, "0037") or "")
    to = _dec_words(_prop(ole, st, "0E04") or "")
    cc = _dec_words(_prop(ole, st, "0E03") or "")
    sender = _msg_sender(ole, st)
    to, cc = _msg_people(ole, st, 1, to), _msg_people(ole, st, 2, cc)
    date = _systime(ole, st, 0x0039) or _systime(ole, st, 0x0E06) or _transport_date(ole, st)
    html = _prop(ole, st, "1013", ("001F", "001E", "0102"))
    if isinstance(html, bytes):
        html = decode(html.rstrip(b"\x00"), _codepage(ole, st, True, html))
    text = _prop(ole, st, "1000")
    rtf_blocks = None
    if not html:
        try:
            rt = _prop(ole, st, "1009", ("0102",))
            rr = _rtf_decompress(rt) if isinstance(rt, bytes) else None
            html = _rtf_html(rr) if rr else None
            if not (html or "").strip():
                html = None
                if rr and not _off("rtf") and (not (text or "").strip() or _RTF_OVER_TEXT):
                    rtf_blocks = _rtf_body(rr, depth)
        except Exception:  # noqa: BLE001
            html, rtf_blocks = None, None
    hdr = _hdr_blocks(subject, [("보낸 사람", sender), ("받는 사람", to), ("참조", cc), ("날짜", date or "")])
    body = rtf_blocks if rtf_blocks else _body_blocks(html, text)
    from ..structure import hconv
    if html and not rtf_blocks and hconv(None, "mailhead"):
        mailtitles.mark(body, html, subject)
    blocks = _join_header(hdr, body, {"subject": subject, "from": sender, "to": to, "cc": cc, "date": date or ""})
    atts = []
    parts = [x for x in st.split("/") if x]
    try:
        entries = ole.listdir(storages=True, streams=False)
    except Exception:  # noqa: BLE001
        entries = []
    for e in entries:
        if len(e) == len(parts) + 1 and list(e[:len(parts)]) == parts and e[-1].startswith("__attach_version1.0_"):
            a = "/".join(e) + "/"
            name = _prop(ole, a, "3707") or _prop(ole, a, "3704") or _prop(ole, a, "3001") or "attachment"
            data = _prop(ole, a, "3701", ("0102",))
            cid, loc = _prop(ole, a, "3712"), _prop(ole, a, "3713")
            flags, hidden = _fixed(ole, a, 0x3714, 3), _fixed(ole, a, 0x7FFE, 11)
            if not loc and ((flags or 0) & 4 or hidden) and cid is None:
                loc = name
            loader = None
            if not isinstance(data, bytes) and any(list(x[:len(e) + 1]) == list(e) + [_EMB_MSG] for x in entries):
                loader = (lambda d, _a=a + _EMB_MSG + "/": _msg_result(ole, _a, d))
            if loader is not None:
                if not _nested():
                    if os.environ.get("ATPARSER_MAIL_EMBNAME") != "1":
                        continue
                elif hidden or (_fixed(ole, a, 0x7FFD, 3) or 0) & 2:
                    continue
                if name == "attachment" or not name.strip("? "):
                    name = _prop(ole, a + _EMB_MSG + "/", "0037") or name
            atts.append((name, data if isinstance(data, bytes) else b"", cid, loader, loc, "mail" if loader else None))
    blocks.extend(_attachments(blocks, atts, depth, _html_cid_refs(html)))
    from ..structure import hconv
    for b in blocks:
        if hconv(None, "attpage1"):
            b["page"] = 1
        else:
            b.setdefault("page", 1)
    meta = {"title": subject or None, "author": sender or None, "creation date": date, "modification date": None}
    return {"blocks": blocks, "meta": meta, "n_pages": 1, "page_wh": None, "comments": [], "warnings": [],
            "cfg": {"implicit_headings": False}}


_RTF_OVER_TEXT = os.environ.get("ATPARSER_MSG_RTF_OVER_TEXT") == "1"


def _salvage_ole(path, err):
    import io
    import olefile
    from ..convert import UnsupportedFormat
    try:
        with open(path, "rb") as f:
            data = f.read(256 * 1024 * 1024)
        if data[:8] != bytes.fromhex("D0CF11E0A1B11AE1"):
            raise err
        data += b"\0" * (len(data) + 512 - len(data) % 512)
        return olefile.OleFileIO(io.BytesIO(data))
    except Exception as e:  # noqa: BLE001
        raise UnsupportedFormat("atparser: damaged msg container (%s)" % type(err).__name__) from e


def read_msg(path, depth=0):
    import olefile
    try:
        ole = olefile.OleFileIO(path)
    except Exception as e:  # noqa: BLE001
        ole = _salvage_ole(path, e)
    try:
        return _msg_result(ole, "", depth)
    finally:
        try:
            ole.close()
        except Exception:  # noqa: BLE001
            pass
