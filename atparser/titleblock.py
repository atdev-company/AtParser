"""Joins titles written over several paragraphs."""
import re

from .declpeer import _CONTACT, _DATE, _MARK, _SENT, _caps, align, look
from .lookrank import family
from .trace import fire


def stands_out(b, body, heavy):
    s = look(b, body)
    return s[0] >= 1.05 * body or s[1] and not heavy


def _front(blocks, body, heavy):
    from .structure import _TCL_HEAD
    out = []
    for i, b in enumerate(blocks):
        t = (b.get("text") or "").strip() if b["t"] == "p" else ""
        if not t:
            continue
        if len(t) >= 150 or len(t) >= 60 and _SENT.search(t) and not stands_out(b, body, heavy) or _TCL_HEAD.match(t):
            break
        out.append((i, b))
    return out


def _line(b):
    t = b["text"].strip()
    return not b.get("list") and "\t" not in t and "\n" not in t and len(t) <= 100 and not _CONTACT.search(t) and not _DATE.fullmatch(t) and not _SENT.search(t) and sum(c.isalpha() for c in t) >= 3


def _again(blocks, i, j):
    plain = lambda b: re.sub(r"[\W_]+", "", re.sub(r"\s+\d+\s*$", "", (b.get("text") or "") if b["t"] == "p" else "")).lower()  # noqa: E731
    names = [plain(b) for b in blocks]
    for k in range(i, j + 1):
        mate = names[k + 1] if k < j else names[k - 1]
        if any(names[m] == names[k] and mate not in names[max(0, m - 1):m + 2] for m in range(j + 1, len(blocks))):
            return True
    return False


def join(blocks, body, heavy):
    if not any("gap" in b for b in blocks[:40]):
        return blocks
    front = [(i, b) for i, b in _front(blocks, body, heavy) if stands_out(b, body, heavy)]
    if not front:
        return blocks
    from .structure import _FMT, hconv, t2p_ok
    most = max(look(b, body)[:2] for _, b in front)
    larger = most[0] >= 1.12 * body
    face = lambda b: look(b, body) if larger else (look(b, body), align(b), _caps(b["text"]))  # noqa: E731
    at = dict(front)
    for i, b in front:
        if look(b, body)[:2] != most or i - 1 in at and not b.get("gap") and face(at[i - 1]) == face(b):
            continue
        j = i
        while j + 1 in at and not at[j + 1].get("gap") and face(at[j + 1]) == face(b):
            j += 1
        lines = blocks[i:j + 1]
        if len(lines) < 2:
            continue
        nx = blocks[j + 1] if j + 1 < len(blocks) else {"t": ""}
        if len(lines) > 4 or not all(map(_line, lines)) or any(_MARK.match(x["text"]) or family(x["text"]) for x in lines[1:]) or lines[-1]["text"].rstrip()[-1] in ":\uff1a,;" or sum(len(x["text"]) for x in lines) > 200 \
                or len({x.get("outline") for x in lines}) > 1 or nx["t"] == "p" and not nx.get("gap") and not nx.get("pbrk") or _again(blocks, i, j):
            return blocks
        if len(lines) == 2 and not lines[0].get("outline") and _FMT[0] == "odt" and hconv(None, "title2p") and t2p_ok(lines[0]["text"], lines[1]["text"]):
            return blocks
        text = " ".join(re.sub(r"\s+", " ", x["text"]).strip() for x in lines)
        fire("s-titleblock", text[:100], lines=len(lines))
        first = dict(b, text=text, merged_lines=len(lines))
        if not b.get("outline"):
            first.update(outline=1, is_title=True)
        first["links"] = [y for x in lines for y in x.get("links") or []] or None
        return blocks[:i] + [first] + blocks[j + 1:]
    return blocks


def dates(blocks):
    for i, b in enumerate(blocks):
        if b["t"] != "p" or b.get("role") != "heading" or not b.get("level") or b.get("_authlv") or not _DATE.fullmatch((b.get("text") or "").strip()):
            continue
        nx = next((x for x in blocks[i + 1:] if x["t"] != "p" or (x.get("text") or "").strip()), None)
        if nx is None or nx.get("pbrk") or nx["t"] == "figure" or nx.get("role") == "heading":
            fire("s-dateline", b["text"][:60])
            b["role"] = "paragraph"
            b.pop("level", None)


_LABELLED = re.compile(r"\W*([^\d:\uff1a]{2,40}?)\s*[:\uff1a]\s*\S")


def fields(heads):
    at = {}
    for b in heads:
        m = _LABELLED.match(b.get("text") or "")
        if m and not b.get("_authlv") and len(re.split(r"[\W_]+", m.group(1))[-1]) >= 2 and not re.search(r"\b[IVXivx]+$", m.group(1)):
            at.setdefault(m.group(1).lower(), []).append(b)
    for bs in at.values():
        for b in bs if len(bs) >= 3 else ():
            fire("s-fieldrun", b["text"][:60], n=len(bs))
            b["role"] = "paragraph"
            b.pop("level", None)
