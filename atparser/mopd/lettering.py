"""Chooses the words that go into the tag of a picture."""
import html
import os
import re

from . import core, printed

_ON = os.environ.get("ATPARSER_PAGE_WORDS", "1")
_LABEL = re.compile(r"^\W*(그림|사진|도표|도|표|figure|fig|table|chart|photo|image|图|圖|図|表|写真)\W{0,3}(\d+(?:[-.]\d+)*)", re.I)
ALIKE = .6
PIECE = 12
SEEN = .8
SAME = .6


def label(line):
    m = _LABEL.match(core._TAG.sub("", line))
    return (m[1].lower(), m[2]) if m else None


class Body(core.Known):
    def __init__(self, pages):
        lines = [line for page in pages for line in core.body_lines(page)]
        super().__init__(lines)
        self.labels = {k for line in lines if (k := label(line))}

    def wrote(self, key):
        return key in self.units or len(key) >= PIECE and (key in self.joined or any(
            abs(len(u) - len(key)) <= 2 + len(key) // 4 and core._ratio(key, u) >= .85 for u in self.units))


def _lines(child):
    return [v.strip() for v in core._TAG.sub("", child).splitlines() if v.strip()]


def _text(lines):
    return "<picture_text>" + "\n".join(lines) + "</picture_text>" if lines else ""


def _rewrite(tag, child):
    m = core._FIG.search(tag)
    inner = core._CHILD.sub(child, m[2]) if m else ""
    return tag if not m or inner == m[2] else tag[:m.start(2)] + re.sub(r"\n{2,}", "\n", inner) + tag[m.end(2):]


def without_captions(tag, body):
    def child(c):
        if c[1].lower() == "figcaption":
            return "" if label(c[0]) in body.labels else c[0]
        if c[1].lower() != "picture_text":
            return c[0]
        lines = _lines(c[0])
        left = [v for v in lines if not (label(v) and label(v) in body.labels)]
        return c[0] if len(left) == len(lines) else _text(left)
    return _rewrite(tag, child) if _ON == "1" and body.labels else tag


def whole(value):
    return _ON == "1" and len(core._FIG.findall(value)) == 1 and bool(core._FIG.fullmatch(value.strip()))


def photo(value):
    m = core._FIG.search(value)
    typ = m and core._TYPE.search(m[1])
    return (_ON == "1" and bool(typ) and typ[1] == "natural_image" and "<picture_description" in m[2].lower()
            and not re.search(r"<(?:picture_text|table)\b", m[2], re.I))


def _keys(value):
    value = re.sub(r"<br\s*/?>", "\n", value, flags=re.I)
    return [k for cell in core.picture_lines([value]) for line in cell.splitlines() if (k := core.norm(core._TAG.sub("", line)))]


def _alike(key, keys):
    return any(abs(len(k) - len(key)) <= 2 + len(key) // 4 and core._ratio(key, k) >= ALIKE for k in keys)


def add(value, page_tag, body):
    known, keys, lines = core.Known(core.picture_lines([value])), set(_keys(value)), []
    for line in (v for c in core._CHILD.finditer(core._FIG.search(page_tag)[2]) if c[1].lower() == "picture_text" for v in _lines(c[0])):
        key = core.norm(line)
        if (len(key) < 2 and not key.isdigit() or known.held(line) or body.wrote(key)
                or len(key) >= 3 and any(key in k for k in keys) or _alike(key, keys)):
            continue
        lines.append(line)
        keys.add(key)
    return _with(value, lines)


def described(value, page_tag):
    said = next((c[0] for c in core._CHILD.finditer(core._FIG.search(page_tag)[2]) if c[1].lower() == "picture_description" and _lines(c[0])), "")
    if not said or _ON != "1" or not whole(value) or "<picture_description" in value.lower():
        return value
    own, page = _keys(value), core.Known(core.picture_lines([page_tag]))
    if not own or sum(map(page.held, own)) < SEEN * len(own):
        return value
    end = value.rindex("</figure")
    return value[:end].rstrip("\n") + "\n" + said + "\n" + value[end:]


def _unseen(value, candidates, body, reading):
    keys, lines, new = set(own := _keys(value)), [(line, core.norm(line)) for line in candidates], {}
    other = {key for _, key in lines} | set(_keys(reading))
    alone = [k for k in dict.fromkeys(own) if k not in other]
    for line, key in lines:
        if not (key in keys or key in new or len(key) < 2 and not key.isdigit() or body.wrote(key) or len(key) >= 3 and any(key in k for k in alone)
                or core.in_pieces(line, keys) or _made_of(key, keys)):
            new[key] = line
    pairs = [(core._ratio(key, k), key, k) for key in new for k in alone if abs(len(k) - len(key)) <= 2 + len(key) // 4]
    for _, key, k in sorted((p for p in pairs if p[0] >= ALIKE), reverse=True):
        if key in new and k in alone:
            alone.remove(k)
            del new[key]
    return list(new.values())


def _with(value, lines):
    if not lines:
        return value
    end = _TAIL.search(value).start()
    return value[:end].rstrip("\n") + "\n" + _text(lines) + value[end:]


_TAIL = re.compile(r"\s*(?:<(figcaption|picture_description)>(?:(?!</\1>).)*</\1>\s*)*</figure>\s*\Z", re.S | re.I)


def _made_of(key, keys):
    rest = key
    for k in sorted(keys, key=len, reverse=True):
        if len(k) >= 3:
            rest = rest.replace(k, "")
    return len(key) >= 8 and len(rest) <= .3 * len(key)


def unsure(value):
    return whole(value) and bool(re.search(r"<(?:picture_text|table)\b", core._FIG.search(value)[2], re.I))


_CODES = os.environ.get("ATPARSER_CELL_CODES", "1")
_CODE = re.compile(r"(?<![^\W_])[^\W\d_]{1,20}[-‐‑–]\d{2,}\Z")
_GLUED = re.compile(r"(?<=[^\W\d_A-Z])(?=[A-Z]{1,4}[-‐‑–]\d{2,}\Z)")


def more(value, reading, body):
    lines = []
    for block in core.blocks(reading):
        if core._FIG.search(block):
            lines += [v for m in core._FIG.finditer(block) for c in core._CHILD.finditer(m[2]) if c[1].lower() == "picture_text" for v in _lines(c[0])]
        elif core.kind(block) == "formula":
            lines.append(" ".join(_lines(block)))
        elif core.kind(block) not in ("table", "code"):
            lines += [w for v in _lines(block) if (w := re.sub(r"^(?:#{1,6}|[-*+])\s+", "", v))]
    if _CODES == "1":
        lines += [_GLUED.sub(" ", w) for t in re.findall(r"<table\b.*?</table\s*>", reading, re.I | re.S) for c in core._CELL.findall(t) for w in " ".join(_lines(c)).split() if _CODE.search(w)]
    return _with(value, _unseen(value, lines, body, reading))


_NUMBER = re.compile(r"\d(?:[\d.,]*\d)?")
_BOTH = os.environ.get("ATPARSER_CHART_BOTH", "1")
_ROW = re.compile(r"<tr\b[^>]*>\s*<t[dh]\b[^>]*>([^<]*)</t[dh]>\s*<t[dh]\b[^>]*>([^<]*)</t[dh]>", re.I)


def charted(value, first, second):
    tables = re.findall(r"<table\b.*?</table\s*>", second, re.I | re.S)
    if _BOTH != "1" or len(tables) != 1 or not whole(value) or re.search(r"<table\b", value, re.I):
        return value
    printed = " ".join(core.picture_lines([value]))
    if any(re.search(r"(?<![\d.,])%s(?![.,]?\d)" % re.escape(number.strip()), printed) for _, number in _ROW.findall(tables[0]) if _NUMBER.fullmatch(number.strip())):
        return value
    said = core._TAG.sub(" ", first)
    stated = sum(bool(_NUMBER.fullmatch(number.strip()) and label.strip() and
                      re.search(r"(?<!\w)%s(?!\w)[^\d.;\n]{0,30}(?<![\d.,])%s(?![.,]?\d)" % (re.escape(label.strip()), re.escape(number.strip())), said))
                 for label, number in _ROW.findall(tables[0]))
    if stated < 2:
        return value
    end = value.rindex("</figure")
    at = value.find("<picture_description", 0, end)
    at = end if at < 0 else at
    return value[:at].rstrip("\n") + "\n" + tables[0] + "\n" + value[at:]


def _there(label, lines):
    key = core.norm(label)
    if key.isdigit():
        return any(core.norm(n) == key for v in lines for n in _NUMBER.findall(v))
    return any(key in core.norm(v) for v in lines) if len(key) > 1 else any(key == core.norm(w) for v in lines for w in v.split())


def exact(value, labels):
    m = core._FIG.search(value)
    if not m or not re.search(r"<(?:picture_text|table)\b", m[2], re.I):
        return core.merge_figure(value, f'<figure data-type="other">{_text([html.escape(v, quote=False) for v in labels])}</figure>') if m and labels else value
    inner, known = m[2], {core.norm(v) for v in labels}
    read = lambda: [html.unescape(core._TAG.sub(" ", v)) for c in core._CHILD.finditer(inner) if c[1].lower() in ("picture_text", "table") for v in re.split(r"\n|</t[dh]\s*>|<br\s*/?>", c[0])]
    names, numbers = [], []
    for label in (v for v in dict.fromkeys(labels) if core.norm(v) and not _there(v, read())):
        key, best = core.norm(label), (0, "")
        if key.isdigit():
            numbers.append(label)
            continue
        for words in map(str.split, read()):
            for n in {len(label.split()) + d for d in (-1, 0, 1)} - {0}:
                for i in range(len(words) - n + 1):
                    k = core.norm(run := " ".join(words[i:i + n]))
                    if k and k not in known and not k.isdigit() and abs(len(k) - len(key)) <= 2 + len(key) // 4:
                        best = max(best, (core._ratio(key, k), run))
        if best[0] < ALIKE:
            names.append(label)
            continue
        other, own = (html.escape(v, quote=False) for v in (best[1], label))
        inner = re.sub(r"<[^>]*>|(?<!\w)" + re.escape(other) + r"(?!\w)", lambda x: x[0] if x[0][0] == "<" else own, inner)
    return _with(value[:m.start(2)] + inner + value[m.end(2):], [html.escape(v, quote=False) for v in (*names, " ".join(numbers)) if v])


def charts(pages, native, pdf=None):
    if _ON != "1" or not any('data-kind="chart"' in page for page in pages):
        return pages
    sheet, body, result = printed.read(pdf, core.norm) if pdf else printed.Print(), Body(native), []
    for page in pages:
        parts = core.blocks(page)
        for i, block in enumerate(parts):
            m = core._FIG.fullmatch(block.strip())
            if not m or 'data-kind="chart"' not in m[1] or not core._CHILD.search(m[2]):
                continue
            behind = next((b for b in parts[i + 1:i + 5] if core.kind(b) in ("table", "figure", "heading")), "")
            data = core.Known(core._CELL.findall(behind) or re.split(r"[|\n]", behind)) if core.kind(behind) == "table" and not core._FIG.search(behind) else None
            every = [core.norm(v) for c in core._CHILD.finditer(m[2]) if c[1].lower() == "picture_text" for v in _lines(c[0])]
            proven = any(_printed(k, sheet) for k in every)
            seen = []

            def child(c):
                if c[1].lower() == "table" and data:
                    cells = [v for v in map(lambda v: core._TAG.sub("", v), core._CELL.findall(c[0])) if core.norm(v)]
                    return "" if cells and sum(map(data.held, cells)) >= SAME * len(cells) else c[0]
                if c[1].lower() != "picture_text":
                    return c[0]
                seen.append(c)
                lines = _lines(c[0])
                left = [v for v in lines if (k := core.norm(v)) and not any(k != o and k in o for o in every)
                        and (_printed(k, sheet) if proven else len(seen) == 1)]
                return c[0] if left == lines else _text(left)
            parts[i] = _rewrite(without_captions(block, body), child)
        new = "\n\n".join(parts)
        result.append(new if new != "\n\n".join(core.blocks(page)) else page)
    return result


def _printed(key, sheet):
    return key in sheet.lines or len(key) >= 4 and key in sheet.key
