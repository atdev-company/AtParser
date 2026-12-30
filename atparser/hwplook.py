"""Judges the look of paragraphs that mix character styles."""
import re

_OPEN, _CLOSE = "(\uff08", ")\uff09"
LINE = 60
PRINTED = 45
_ASIDE = re.compile(r"[(\uff08][^()\uff08\uff09]*[)\uff09]")
_LETTER = re.compile(r"[^\W_]")
_NOTE = re.compile(r"(?<=\S)(?:\s+(?:\u203b|\*{1,3}(?=\s)).*|\s*[<\uff1c\u3008][^<>\uff1c\uff1e\u3008\u3009]*[>\uff1e\u3009]\s*)$", re.S)


def note_at(text):
    m = _NOTE.search(text)
    return m.start() if m and len(_LETTER.findall(_ASIDE.sub("", text[:m.start()]))) >= 2 else len(text)


def bare(text):
    return _ASIDE.sub("", text[:note_at(text)]) or text


def of_runs(segs, ids):
    from .structure import hconv
    whole = "".join(t for t, _, _ in segs).strip()
    if len(bare(whole)) > LINE or "\n" in whole or not hconv(None, "hwpmainlook"):
        n = {}
        for (t, _, _), k in zip(segs, ids):
            n[k] = n.get(k, 0) + len(t.strip())
        return max(n, key=n.get) if n else None
    looks = {k: (z, bool(b)) for (_, z, b), k in zip(segs, ids)}
    return main_shape([(t, k) for (t, _, _), k in zip(segs, ids)], looks.get)


def hconv_note():
    from .structure import hconv
    return hconv(None, "notelook")


def main_shape(runs, look):
    depth, inner, outer = 0, {}, {}
    text = "".join(t for t, _ in runs)
    nested = all(text.count(a) == text.count(b) for a, b in zip(_OPEN, _CLOSE))
    n, note = 0, note_at(text) if hconv_note() else len(text)
    for t, k in runs:
        for ch in t:
            if nested and ch in _OPEN:
                depth += 1
            d = inner if depth > 0 or n >= note else outer
            n += 1
            if nested and ch in _CLOSE:
                depth -= 1
            if not ch.isspace():
                d[k] = d.get(k, 0) + 1
    if len(_LETTER.findall(_ASIDE.sub("", text))) < 2:
        for k, v in inner.items():
            outer[k] = outer.get(k, 0) + v
    if not outer:
        return None
    group = {}
    for k, v in outer.items():
        group[look(k)] = group.get(look(k), 0) + v
    best = max(group, key=group.get)
    return max((k for k in outer if look(k) == best), key=outer.get)


def marker_ranks(seq, marker_re):
    left, first = {}, {}
    for i, b in enumerate(seq):
        m = marker_re.match(b.get("text") or "") if b["t"] == "p" else None
        if m:
            first.setdefault(m.group(1), i)
            left.setdefault(m.group(1), []).append((b.get("pinfo") or {}).get("left", 0) or 0)
    usual = {k: max(sorted(set(v)), key=v.count) for k, v in left.items()}
    return {k: r for r, k in enumerate(sorted(usual, key=lambda k: (usual[k], first[k])))}


def siblings(seq, cands, ranks, marker_re, no_title, has_child):
    def look(b):
        s, m = b.get("style") or {}, marker_re.match(b.get("text") or "")
        return (m.group(1), round((s.get("size") or 0) * 2), bool(s.get("bold")), s.get("font")) if m and s.get("size") else None
    yes, no = {}, {}
    have = {id(c) for c in cands}
    for i, b in enumerate(seq):
        k = look(b) if b["t"] == "p" and not b.get("in_cell") and b.get("role", "paragraph") == "paragraph" else None
        if k is not None:
            (yes if id(b) in have else no).setdefault(k, []).append((i, b))
    add = []
    for k, lines in no.items():
        if len(yes.get(k, ())) < 2:
            continue
        good = [(i, b) for i, b in lines if len(b["text"].strip()) <= PRINTED and "\n" not in b["text"].strip() and not no_title(marker_re.sub("", b["text"], count=1).strip()) and has_child(seq, i, ranks)]
        if len(yes[k]) > len(lines) - len(good):
            add += [b for _, b in good]
    return add


_HEAVY = re.compile(r"\ud5e4\ub4dc\ub77c\uc778|\uacac\uace0\ub515|\uacac\uba85\uc870|(?i:extra ?bold|\bbold\b|heavy|black)")


def weight(style):
    from .structure import hconv
    if style and not style.get("bold") and _HEAVY.search(style.get("font") or "") and hconv(None, "heavyface"):
        return dict(style, bold=True, heavy=True)
    return style


_DRAWN = dict(zip("\u2610\u25a2\u2b1c\u25ca\u2662\u2b26\u2b1b\u25fe\uffed\u25fd\u25b4\u25be\u25b5\u25bf\u2024\u2027\u318d\u30fb\u22c5",
                  "\u25a1\u25a1\u25a1\u25c7\u25c7\u25c7\u25a0\u25aa\u25aa\u25ab\u25b8\u25b8\u25b8\u25b8\u00b7\u00b7\u00b7\u00b7\u00b7"))


def _flow(blocks):
    for b in blocks:
        if b["t"] == "box":
            yield from _flow(b.get("kids", []))
        elif b["t"] == "p":
            yield b


def read_glyphs(blocks):
    for b in _flow(blocks):
        t = b.get("text") or ""
        c = t.lstrip()[:1]
        if c in _DRAWN and t.count(c) == 1 and len(t.strip()) > 1:
            b["_glyph"], b["text"] = c, t.replace(c, _DRAWN[c], 1)
    return blocks


def write_glyphs(blocks):
    for b in _flow(blocks):
        c, t = b.pop("_glyph", None), b.get("text") or ""
        if c and not b.get("list") and t.lstrip()[:1] == _DRAWN[c]:
            b["text"] = t.replace(_DRAWN[c], c, 1)
    return blocks
