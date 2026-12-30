"""Finds section bands in HWP and HWPX documents."""
import re

from .hwplevel import _ANNEX, marker

_ORD = re.compile(r"\W?\s*(?:\uc81c\s*)?(?:\d{1,2}|[\uac00-\ud558]|[\u2160-\u216b]|[IVX]{1,4}|[\u2460-\u2473]|[\u2776-\u2793]|[\U000f02b1-\U000f02c4]|[A-Z])\s*[.)]?\s*\W?|[^\W\d]{1,8}\s?\d{1,2}\s*[.)]?")
_GLYPH = re.compile(r"[^\w\s]{1,2}")
_ASIDE = re.compile(r"[(\uff08][^()\uff08\uff09]*[)\uff09]")
_PLAIN = {None, "annex", "annex<", "<", "["}
LONG = 60


def _numbered(text):
    k = marker(text)[0]
    return k not in _PLAIN and len(k) > 0 and (k[0].isalnum() or k[0] in "(\u2460\u2776\u2780\u278a")


def of_row(cells):
    first, k = cells[0].strip(), marker(cells[0])[0]
    if not first or _GLYPH.fullmatch(first) or k in ("annex", "annex<"):
        return None
    if len(cells) == 1:
        return of_box(first)
    if _ORD.fullmatch(first) or _numbered(first):
        return "title" if len(cells) == 2 and len(_ASIDE.sub("", " ".join(cells))) <= LONG else None
    return "label" if len(cells) == 2 else "row"


def of_box(text):
    lines = [_ASIDE.sub("", x).strip() for x in text.strip().split("\n") if x.strip()]
    return "title" if _numbered(text) and (len(lines) == 1 and len(lines[0]) <= LONG or len(lines) == 2 and max(map(len, lines)) <= 45) else None


def of_card(texts):
    return bool(texts[1].strip()) and not texts[0].strip() and not texts[2].strip()


def with_note(label, title):
    if len(label) != 1 or not 2 <= len(title) <= 3 or any(k["t"] != "p" for k in label + title):
        return None
    head = label[0]["text"].strip()
    m = _ANNEX.match(head)
    if not (m and not head[m.end():].strip(" \t.)]>") or _ORD.fullmatch(head)):
        return None
    size = [(k.get("style") or {}).get("size") or 0 for k in title]
    big = [i for i, x in enumerate(size) if x > max(size) - 1]
    if big != list(range(big[0], big[-1] + 1)) or any(k.get("list") or "\n" in k["text"].strip() for k in title[big[0]:big[-1] + 1]):
        return None
    words = " ".join(title[i]["text"].strip() for i in big)
    if len(_ASIDE.sub("", words)) > LONG:
        return None
    return title[:big[0]], dict(title[big[0]], text=words), title[big[-1] + 1:]
