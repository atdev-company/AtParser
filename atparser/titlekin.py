"""Finds titles that rules for single lines miss."""
import re

from .trace import fire

_LABEL = re.compile(r"\s*[^\W\d_]{3,20} (?:\d{1,3}|[A-Z]|[IVXL]{1,6})\s*[:\uff1a]\s*[^\W\d_]{2}")
_COUNTED = re.compile(r"\W{0,2}([^\W\d_]{2,20})\s+(\d{1,3}|[IVXL]{1,6}|[A-Z])(?![\w.]\w|\w)")


def count_label(t):
    return _LABEL.match(t or "") is not None


def look(b, body):
    s = b.get("style") or {}
    return round((s.get("size") or body) * 2) / 2, bool(s.get("bold")), bool(s.get("italic")), bool(s.get("underline"))


def counted(text):
    m = _COUNTED.match((text or "").strip())
    return (m.group(1).lower(), m.group(2)) if m else None


def _values(marks):
    from .emit import _ROMAN
    low = [m.lower() for m in marks]
    if any(len(m) > 1 and not m.isdigit() for m in marks) or low[0] == "i":
        return [_ROMAN.get(m, -9) for m in low]
    return [int(m) if m.isdigit() else ord(m) - 96 for m in low]


def rising(values, names):
    out, run = set(), []

    def close():
        if len({values[n] for n in run}) >= 3 and values[run[0]] == 1:
            out.update(run)
    for n, v in enumerate(values):
        if run and not (v == values[run[-1]] + 1 or v == values[run[-1]] and names[n] == names[run[-1]]):
            close()
            run = []
        run.append(n)
    close()
    return out


def _free(b):
    return b["t"] == "p" and bool((b.get("text") or "").strip()) and not b.get("in_cell") and not b.get("_tocl")


def _item(b):
    return bool(b.get("list")) and counted(str(b["list"].get("marker") or "").replace("\u00a0", " ")) is None


def _long(text, have, body):
    from .declpeer import _CJK
    from .structure import BULLET_RE, _is_heading_text

    def far(b):
        t = b["text"].strip()
        return 80 < len(t) <= 200 and "\n" not in t and not _item(b) and not _CJK.search(t) and not BULLET_RE.match(t) and _is_heading_text(" ".join(t.split()), 200)
    looks, out = {}, []
    for b in text:
        looks.setdefault(look(b, body), []).append(b)
    for k, bs in looks.items():
        if k[0] >= body * 1.1:
            rest = [b for b in bs if id(b) not in have]
            more = [b for b in rest if far(b)]
            own = len(bs) - len(rest)
            if own >= 3 and own >= 4 * (len(rest) - len(more)):
                out += more
    return out


def _series(text, have, seq, order, body, bold):
    from .structure import CAPTION_RE, _is_heading_text
    fams, out = {}, []
    for b in text:
        t, k = b["text"].strip(), look(b, body)
        m = counted(t) if len(t) <= 200 and "\n" not in t and b.get("role", "paragraph") == "paragraph" else None
        if m and not _item(b) and not CAPTION_RE.match(t) and (k[0] >= body * 1.1 or k[1] and not bold):
            fams.setdefault((m[0], k, (b.get("pinfo") or {}).get("align") == "CENTER"), []).append((b, m[1]))
    for ms in fams.values():
        found = sum(id(b) in have for b, _ in ms)
        if len(ms) < 3 or not 0 < found < len(ms):
            continue
        good = rising(_values([m for _, m in ms]), [b["text"].strip().lower() for b, _ in ms])
        at = [order[id(b)] for b, _ in ms]
        apart = [n for n in good if n and any(x["t"] != "p" or (x.get("text") or "").strip() for x in seq[at[n - 1] + 1:at[n]])]
        if 2 * len(apart) >= len([n for n in good if n]):
            out += [ms[n][0] for n in sorted(good) if id(ms[n][0]) not in have and _is_heading_text(" ".join(ms[n][0]["text"].split()), 200)]
    return out


_REMARK = re.compile(r"[\[(\u201c\"]\s*[^\W\d_]{3,}")
_ROMAN_PAGE = re.compile(r"\D.*?[\s.]+(?:[ivxl]{1,6}|\d{1,3})")


def _kin(text, have, seq, order, body, bold, no=()):
    from .declpeer import _FIELD, _MARK, _caps, align, titleform
    from .structure import CAPTION_RE, _is_heading_text
    looks, out = {}, []
    for b in text:
        if b.get("role", "paragraph") == "paragraph":
            looks.setdefault((look(b, body), _caps(b["text"]), align(b)), []).append(b)
    full = [b for b in seq if b["t"] != "p" or (b.get("text") or "").strip()]
    at = {id(b): n for n, b in enumerate(full)}

    def fits(b, bs, items):
        t = " ".join(b["text"].split())
        core = _MARK.sub("", t)
        q = re.match(r"[A-Z]\s?[:\uff1a.]\s+(?=\S.*\?$)", t)
        if id(b) in no or "\n" in b["text"].strip() or _item(b) and 2 * items < len(bs) or len(b.get("cols") or ()) >= 2 and not _MARK.match(t) or _FIELD.fullmatch(t) and not q:
            return False
        if CAPTION_RE.match(t) or _REMARK.match(t) or _REMARK.match(core) or _ROMAN_PAGE.fullmatch(t) or not titleform(t) or not (_is_heading_text(t, 120) or q and _is_heading_text(t[q.end():], 120)):
            return False
        n = at[id(b)]
        near = [x for x in full[max(0, n - 1):n + 2] if x is not b]
        return n + 1 < len(full) and not any(x["t"] == "p" and any(x is y for y in bs) and id(x) not in have for x in near)
    for (k, _, _), bs in looks.items():
        if k[0] >= body * 1.1 or k[1] and not bold:
            own = [b for b in bs if id(b) in have]
            if len(own) >= 5 and len(own) >= 5 * (len(bs) - len(own)) and len(bs) > len(own):
                items, first = sum(map(_item, own)), order[id(own[0])]
                out += [b for b in bs if id(b) not in have and order[id(b)] > first and fits(b, bs, items)]
    return out


def add(cands, seq, body, bold, long=True, series=True, kin=True, no=()):
    from .structure import num_family
    have, order, new = {id(c) for c in cands}, {id(b): n for n, b in enumerate(seq)}, []
    text = [b for b in seq if _free(b)]
    for rule, on in (("s-farline", long), ("s-wordseries", series), ("s-lookkin", kin)):
        for b in (_long(text, have, body) if rule == "s-farline" else _series(text, have, seq, order, body, bold) if rule == "s-wordseries" else _kin(text, have, seq, order, body, bold, no)) if on else ():
            b.pop("list", None)
            b["text"] = " ".join(b["text"].split())
            b["hinfo"] = {"src": "style" if look(b, body)[0] >= body * 1.1 else "bold", "fam": num_family(b["text"])}
            have.add(id(b))
            new.append(b)
            fire(rule, b["text"][:60])
    return sorted(cands + new, key=lambda c: order.get(id(c), 0)) if new else cands
