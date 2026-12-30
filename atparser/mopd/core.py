"""Shared primitives for matching logical blocks."""
import html
import os
import re
import unicodedata
from bisect import bisect_right
from collections import Counter, defaultdict
from contextvars import ContextVar
from difflib import SequenceMatcher

from . import printed
from .alignment import ordered_anchors

_FENCE = re.compile(r"^ {0,3}(" + chr(96) + r"{3,}|~{3,})")
_ROOT = re.compile(r"<(/?)(table|figure)\b[^>]*>", re.I)
_NAMES = ("table|thead|tbody|tfoot|tr|t[dh]|caption|col(?:group)?|figure|figcaption|picture_(?:text|description)|page_(?:header|footer|number)|"
          "footnote|checkbox_(?:un)?selected|br|hr|h[1-6]|p|div|span|a|b|i|u|s|em|strong|su[bp]|small|mark|code|pre|kbd|del|ins|q|cite|abbr|font|center|"
          "ul|ol|li|dl|dt|dd|img|input|label|section|article|aside|header|footer|main|nav|details|summary|blockquote|address|time|wbr|ruby|r[bpt]")
_TAG = (re.compile(rf"</?(?:{_NAMES})(?:\s+[\w:-]+(?:\s*=\s*(?:\"[^\"]*\"|'[^']*'|[^\s\"'<>]+))?)*\s*/?>", re.I) if os.environ.get("ATPARSER_REAL_TAGS", "1") == "1"
        else re.compile(r"</?[A-Za-z][\w:-]*\b[^<>]*>"))
_LIST = re.compile(r"^\s*(?:[-*+]|\d+[.)])\s+")
_FORM = re.compile(r"^<(figure|table|page_header|page_footer|page_number|footnote|checkbox_(?:un)?selected)\b", re.I)


def kind(block):
    s = block.lstrip()
    match = _FORM.match(s)
    if match:
        key = match[1].lower()
        return "checkbox" if key.startswith("checkbox") else key
    if _FENCE.match(s):
        return "code"
    if s.startswith("$$"):
        return "formula"
    if re.match(r"^#{1,6}\s", s):
        return "heading"
    return "list" if _LIST.match(s) else "text"


def blocks(md):
    result, lines = [], []
    fence, math, depth = "", False, 0

    def flush():
        if lines:
            part = "\n".join(lines).strip("\n")
            if part.strip():
                result.append(part)
            lines.clear()

    for line in md.splitlines():
        clean = line.strip()
        if fence:
            lines.append(line)
            if clean.startswith(fence) and not clean.strip(fence[0]):
                fence = ""
                flush()
            continue
        if math:
            lines.append(line)
            if "$$" in clean:
                math = False
                flush()
            continue
        if depth == 0:
            if not clean:
                flush()
                continue
            marker = _FENCE.match(line)
            if marker:
                flush()
                fence = marker[1]
                lines.append(line)
                continue
            if clean.startswith("$$"):
                flush()
                math = "$$" not in clean[2:]
                lines.append(line)
                if not math:
                    flush()
                continue
            if kind(clean) in {"heading", "table", "figure", "footnote", "page_header", "page_number", "page_footer"}:
                flush()
        lines.append(line)
        for tag in _ROOT.finditer(line):
            depth = max(0, depth + (-1 if tag[1] else 1))
        if not depth and (kind(clean) in {"heading", "page_header", "page_footer", "page_number", "footnote"}
                          or re.search(r"</(?:table|figure)>\s*$", clean, re.I)):
            flush()
    flush()
    return result


_LINK = re.compile(r"\[([^\]\n]+)\]\((?=[^\s)]*[:/#.?])[^\s)]*\)")


def norm(md):
    if "](" in md:
        md = _LINK.sub(r"\1", md)
    text = unicodedata.normalize("NFKC", html.unescape(_TAG.sub("", md))).casefold()
    return "".join(c for c in text if c.isalnum())


def _ratio(a, b):
    if a == b:
        return 1.0
    if not a or not b:
        return 0.0
    try:
        from rapidfuzz.fuzz import ratio
        return ratio(a, b) / 100
    except ImportError:
        return SequenceMatcher(None, a[:4096], b[:4096]).ratio()


def similarity(a, b):
    return _ratio(norm(a), norm(b))


_FIG = re.compile(r"<figure\b([^>]*)>(.*?)</figure\s*>", re.I | re.S)
_WHOLE = r"[^<]*(?:<(?!/?table\b)[^<]*)*"
for _ in range(3):
    _WHOLE = rf"[^<]*(?:(?:<(?!/?table\b)|<table\b[^>]*>{_WHOLE}</table\s*>)[^<]*)*"
_CHILD = re.compile(r"<(?=(picture_text|picture_description|figcaption|table)\b)"
                    rf"(?:table\b[^>]*>{_WHOLE}</table\s*>|\1\b[^>]*>.*?</\1\s*>)", re.I | re.S)
_TYPE = re.compile(r'\bdata-type=["\']([^"\']+)["\']', re.I)
_KIND = re.compile(r'\bdata-kind=["\']([^"\']+)["\']', re.I)
_CAPTION_TAG = re.compile(r"</?figcaption\b[^>]*>", re.I)


def unfenced(text):
    parts = blocks(text)
    if not any(kind(b) == "code" for b in parts):
        return text
    lines = lambda b: "\n".join(v for v in b.split("\n") if not _FENCE.match(v))
    return "\n\n".join(re.sub("<(?=[!?/a-z])", "&lt;", lines(b), flags=re.I) if kind(b) == "code" else b for b in parts)


_OF_PAGE = re.compile(r"</?(?:page_(?:header|footer|number)|footnote|caption)\b[^<>]*>", re.I)


def merge_figure(native, ocr):
    src = _FIG.search(native)
    if not src:
        return ocr or native
    model = _FIG.fullmatch(ocr.strip())
    attributes, original = src.groups()
    label = _TYPE.search(attributes) or (model and _TYPE.search(model[1]))
    if not label:
        label = _KIND.search(attributes)
    data_type = label[1] if label else "other"
    data_type = {"image": "natural_image", "diagram": "flow_chart", "ole": "other"}.get(data_type, data_type)
    if not _TYPE.search(attributes):
        attributes += f' data-type="{data_type}"'
    if original.strip() and "<" not in original and "data-alt=" not in attributes:
        alt = html.escape(html.unescape(original.strip()), quote=True)
        attributes += f' data-alt="{alt}"'
        original = ""
    extra = model[2] if model else _OF_PAGE.sub("", unfenced(ocr))
    printed, description, caption, below = [], "", "", False
    for index, content in enumerate((original, extra)):
        last = 0
        for match in _CHILD.finditer(content):
            loose = content[last:match.start()].strip()
            if loose and not any(norm(loose) and norm(loose) == norm(v) for v in printed):
                printed.append(f"<picture_text>{loose}</picture_text>")
            last = match.end()
            typ, element = match[1].lower(), match[0]
            if typ == "figcaption":
                if not caption:
                    caption, below = element, bool(content[:match.start()].strip())
                elif similarity(element, caption) < 0.85:
                    printed.append(f"<picture_text>{_CAPTION_TAG.sub('', element)}</picture_text>")
            elif typ == "picture_description":
                description = description or element
            elif typ == "table":
                if index and "<table" in original:
                    continue
                printed.append(element)
            elif index == 0 or not norm(element) or norm(element) != norm(original):
                printed.append(element)
        tail = content[last:].strip()
        if tail and (index == 0 or norm(tail) != norm(original) or not norm(tail)):
            printed.append(f"<picture_text>{tail}</picture_text>")
    children = ["" if below else caption, *printed, description, caption if below else ""]
    inner = "\n".join(s for s in children if s)
    if not inner:
        return native
    return native[:src.start()] + f"<figure{attributes}>\n{inner}\n</figure>" + native[src.end():]


_CAPTION = re.compile(r"<caption\b[^>]*>.*?</caption>", re.I | re.S)
_CELL = re.compile(r"<t[hd]\b[^>]*>(.*?)</t[hd]>", re.I | re.S)
_ROW = re.compile(r"<tr\b[^>]*>(.*?)</tr>", re.I | re.S)


_DIAGRAM = re.compile(r"(?:\w+_)?chart|diagram|scatter_plot|heatmap|box_plot|map|\w+_map|engineering_drawing|chemistry_\w+", re.I)


def is_diagram(figure):
    found = _TYPE.search(figure)
    return bool(found and _DIAGRAM.fullmatch(found[1]))


def body_lines(page):
    for block in blocks(page):
        table = kind(block) == "table"
        if not table and _FIG.search(block):
            continue
        block = _FIG.sub("", block)
        yield from (_CELL.findall(block) if table else block.splitlines())


def in_pieces(line, units):
    words, ends = [w for w in map(norm, _TAG.sub(" ", line).split()) if w], {0}
    for n in range(1, len(words) + 1):
        if any(a in ends and "".join(words[a:n]) in units for a in range(max(0, n - 12), n)):
            ends.add(n)
    return len(words) in ends


class Known:
    def __init__(self, lines=()):
        lines = [_TAG.sub(" ", line) for line in lines]
        self.units = {k for line in lines if (k := norm(line))}
        self.joined = "\n".join(self.units)
        self.words = {k for line in lines for word in line.split() if (k := norm(word))}

    def held(self, line):
        key = norm(line)
        if not key or key in self.units or len(key) >= 6 and key in self.joined:
            return True
        if len(key) >= 5 and any(abs(len(u) - len(key)) <= 2 + len(key) // 4 and _ratio(key, u) >= .85 for u in self.units):
            return True
        return in_pieces(line, self.units)

    def table(self, block):
        cells = [(c, len(k)) for c in _CELL.findall(_FIG.sub(" ", block)) if (k := norm(c))]
        known = lambda c: self.held(c) or all(w in self.words for w in map(norm, _TAG.sub(" ", c).split()) if w)
        return bool(cells) and sum(n for c, n in cells if known(c)) >= .85 * sum(n for _, n in cells)


def new_words(figure, body):
    m = _FIG.search(figure)
    if not m:
        return figure, False
    known = body if isinstance(body, Known) else Known(body)
    printed = False

    def child(c):
        nonlocal printed
        typ = c[1].lower()
        if typ == "table":
            if known.table(c[0]):
                return ""
        elif typ == "picture_text":
            lines = [v for v in _TAG.sub("", c[0]).splitlines() if v.strip()]
            left = [v for v in lines if not known.held(v)]
            if not left:
                return ""
            if len(left) < len(lines):
                printed = True
                return "<picture_text>" + "\n".join(left) + "</picture_text>"
        else:
            return c[0]
        printed = True
        return c[0]
    inner = re.sub(r"\n{2,}", "\n", _CHILD.sub(child, m[2])).strip()
    return f"{figure[:m.start()]}<figure{m[1]}>\n{inner}\n</figure>{figure[m.end():]}", printed


def _table_signature(block):
    text = _FIG.sub("", _CAPTION.sub("", block))
    cells = [norm(cell) for cell in _CELL.findall(text)]
    return "".join(cells), {v for v in cells if v and not v.isdecimal()}


def _table_pairs(src, scan, native_ids, scan_ids):
    if not native_ids or not scan_ids:
        return {}
    native = {i: _table_signature(src[i]) for i in native_ids}
    pairs, used = {}, set()
    by_key = defaultdict(list)
    for i, (key, _) in native.items():
        if key:
            by_key[key].append(i)
    remaining = []
    for j in scan_ids:
        key, labels = _table_signature(scan[j])
        exact = next((i for i in by_key.get(key, ()) if i not in used), None)
        if exact is not None:
            pairs[j] = exact
            used.add(exact)
        else:
            remaining.append((j, key, labels))
    for j, key, labels in remaining:
        best = None
        for i, (old, names) in native.items():
            common = names & labels
            containment = bool(key and key in old and len(key) >= 4)
            if (2 * len(common) < min(len(names), len(labels))
                    and not containment and _ratio(old, key) < .8):
                continue
            overlap = len(common) / max(1, min(len(labels), len(names)))
            confidence = max(overlap, _ratio(old, key) if old and key else 0)
            if not (containment or confidence >= .55 or
                    (not names and not labels and len(native_ids) == len(scan_ids) == 1)):
                continue
            candidate = (confidence, i not in used, -abs(i - j), -i)
            if best is None or candidate > best:
                best = candidate
        if best:
            pairs[j] = -best[-1]
            used.add(pairs[j])
    return pairs


def _table_artwork(native, printed):
    if not (_FIG.search(printed) or _FIG.search(native)):
        return native, []
    if native.lower().count("<table") > 1 or printed.lower().count("<table") > 1:
        return native, [fig[0] for fig in _FIG.finditer(printed)]

    def rows(table):
        return [(row.start(1), list(_CELL.finditer(row[1]))) for row in _ROW.finditer(table)]

    def labels(cells):
        return {key for cell in cells if (key := norm(_FIG.sub("", cell[1]))) and not key.isdecimal()}

    src, scan = rows(native), rows(printed)
    if not src or not scan:
        return native, [fig[0] for fig in _FIG.finditer(printed)]
    owners = {}
    for i, (_, cells) in enumerate(src):
        for key in labels(cells):
            if owners.setdefault(key, i) != i:
                owners[key] = None
    def headings(row):
        keys = [norm(_FIG.sub("", c[1])) for c in row]
        counts = Counter(keys)
        return {v: i for i, v in enumerate(keys) if v and not v.isdecimal() and counts[v] == 1}

    column_map = {}
    if len(src) > 1 and len(scan) > 1:
        original, printed = headings(src[0][1]), headings(scan[0][1])
        if len(original.keys() & printed.keys()) >= 2:
            column_map = {printed[v]: original[v] for v in original.keys() & printed.keys()}
    moved = any(a != b for a, b in column_map.items())
    same_layout = [len(c) for _, c in src] == [len(c) for _, c in scan]
    extras, changes, used = [], [], set()
    for j, (_, read_cells) in enumerate(scan):
        targets = {owners[k] for k in labels(read_cells) if owners.get(k) is not None}
        i = next(iter(targets)) if len(targets) == 1 else j if same_layout and not targets else None
        if i is not None and not targets and labels(src[i][1]) and labels(read_cells):
            if labels(src[i][1]).isdisjoint(labels(read_cells)):
                i = None
        if i is None or i in used:
            extras.extend(m[0] for cell in read_cells for m in _FIG.finditer(cell[1]))
            continue
        used.add(i)
        base, cells = src[i]
        remap = moved or len(cells) != len(read_cells) or (
            len(src[0][1]) != len(scan[0][1]) and bool(column_map))
        aligned = len(src[0][1]) == len(cells) and len(scan[0][1]) == len(read_cells)
        for column, reading in enumerate(read_cells):
            figures = [fig[0] for fig in _FIG.finditer(reading[1])]
            if remap and (not aligned or column not in column_map or not targets):
                extras.extend(figures)
                continue
            cell = cells[column_map[column] if remap else column]
            slots = list(_FIG.finditer(cell[1]))
            if (not figures and len(slots) == 1 and targets and slots[0][0] == cell[1].strip()
                    and not _CHILD.search(slots[0][2]) and "<" not in reading[1]
                    and norm(reading[1]) and norm(reading[1]) != norm(cell[1])):
                figures = [reading[1].strip()]
            if len(slots) != len(figures):
                extras.extend(figures)
                continue
            for slot, fig in zip(slots, figures):
                offset = base + cell.start(1)
                changes.append((offset + slot.start(), offset + slot.end(), merge_figure(slot[0], fig)))
    for a, b, replacement in sorted(changes, reverse=True):
        native = native[:a] + replacement + native[b:]
    return native, extras


def _vacant(match):
    return all(m[1].lower() == "figcaption" for m in _CHILD.finditer(match[2]))


_SRC_REF = re.compile(r'\bdata-src=["\']([^"\']+)["\']', re.I)
_CAPTION_ELEMENT = re.compile(r"<figcaption\b[^>]*>.*?</figcaption\s*>", re.I | re.S)


def _is_chart(value, *, native):
    found = (_KIND if native else _TYPE).search(value)
    if not found:
        return None
    return found[1].lower().split("_")[-1] == "chart"


def _figure_links(src, types, scan, scan_kinds, positions, additions, *, slide=False):
    slots = [(i, m) for i, block in enumerate(src) if types[i] not in {"code", "formula"}
             for m in _FIG.finditer(block)]
    if not slots or not additions:
        return
    explicit = [j for j in additions if scan_kinds[j] == "figure"]
    chosen, taken, repeats = {}, set(), set()
    labels = defaultdict(list)
    for idx, (_, match) in enumerate(slots):
        key = norm(match[2])
        if key and (_CHILD.search(match[2]) or (len(key) >= 5 and not key.isdecimal())):
            labels[key].append(idx)
    votes = defaultdict(list)
    for j in explicit:
        key = norm(scan[j])
        candidates = [v[0] for k, v in labels.items() if len(v) == 1 and (k == key or (len(k) >= 5 and k in key))]
        if len(candidates) == 1:
            votes[candidates[0]].append(j)
    for idx, reads in votes.items():
        if len(reads) == 1:
            chosen[idx] = reads[0]
            taken.add(reads[0])

    external = defaultdict(list)
    native_text = defaultdict(list)
    for i, block in enumerate(src):
        if types[i] == "text" and "<" not in block:
            native_text[" ".join(block.split())].append(i)
    slot_at = {pos: idx for idx, (pos, _) in enumerate(slots) if types[pos] == "figure"}
    for j in explicit:
        if j in taken:
            continue
        fig = _FIG.fullmatch(scan[j].strip())
        if not fig:
            continue
        caps = [m for m in _CHILD.finditer(fig[2]) if m[1].lower() == "figcaption"]
        if len(caps) != 1:
            continue
        cap = caps[0]
        label = " ".join(html.unescape(_TAG.sub("", cap[0])).split())
        if len(norm(label)) < 4 or len(native_text.get(label, [])) != 1:
            continue
        after = bool(fig[2][:cap.start()].strip())
        i = native_text[label][0] + (-1 if after else 1)
        idx = slot_at.get(i)
        if idx is None or idx in chosen or not _vacant(slots[idx][1]) or slots[idx][1][2].strip():
            continue
        stripped = scan[j].replace(cap[0], "", 1)
        if _CHILD.search(stripped):
            external[idx].append((j, stripped))
    for idx, records in external.items():
        if len(records) == 1:
            j, stripped = records[0]
            chosen[idx], additions[j] = j, stripped
            taken.add(j)

    anchors = list(ordered_anchors(positions))
    left, right = [j for j, _ in anchors], [i for _, i in anchors]
    uncertain = {bisect_right(left, j) for j in positions.keys() - set(left)}
    if uncertain:
        native_heads = [i for i, typ in enumerate(types) if typ == "heading"]
        scan_heads = [j for j, typ in enumerate(scan_kinds) if typ == "heading"]
        counts = Counter(positions.values())
        sections, images = defaultdict(list), defaultdict(list)
        for idx, (pos, match) in enumerate(slots):
            k = bisect_right(native_heads, pos)
            if k and idx not in chosen and _vacant(match):
                sections[native_heads[k-1]].append(idx)
        for pos in explicit:
            k = bisect_right(scan_heads, pos)
            if k and pos not in taken:
                images[scan_heads[k-1]].append(pos)
        for j, ids in images.items():
            i = positions.get(j)
            if counts[i] == len(sections[i]) == len(ids) == 1:
                chosen[sections[i][0]] = ids[0]
                taken.add(ids[0])
    available, readings, loose = defaultdict(list), defaultdict(list), defaultdict(list)
    for idx, (i, match) in enumerate(slots):
        if idx not in chosen and _vacant(match):
            available[bisect_right(right, i)].append(idx)
    for j in additions:
        if j in taken or scan_kinds[j].startswith("page_"):
            continue
        bucket = bisect_right(left, j)
        (readings if scan_kinds[j] == "figure" else loose)[bucket].append(j)
    if slide and len(slots) == len(explicit) == 1 and not chosen and _vacant(slots[0][1]):
        i, j = slots[0][0], explicit[0]
        heads = [n for n, typ in enumerate(types) if typ == "heading"]
        title = next((n for n in reversed(heads) if n < i), None)
        seen_title = next((positions[k] for k in sorted(positions, reverse=True)
                           if k < j and types[positions[k]] == "heading"), None)
        if (len(set(positions.values())) >= 2 and title == seen_title
                and not any(k < j and v > i and types[v] == "heading" for k,v in positions.items())):
            chosen[0] = j
            available.clear()
    for bucket, ids in available.items():
        if bucket in uncertain:
            continue
        figures = readings[bucket]
        charts = [idx for idx in ids if (k := _KIND.search(slots[idx][1][1])) and k[1].lower() == "chart"]
        printed = [j for j in figures if (k := _TYPE.search(scan[j])) and k[1].lower().split("_")[-1] == "chart"]
        if len(charts) == len(printed) == 1:
            chosen[charts[0]] = printed[0]
            ids = [i for i in ids if i not in chosen]
            figures = [j for j in figures if j not in printed]
        if len(ids) == len(figures):
            chosen.update(zip(ids, figures))
        elif figures and len(ids) > len(figures):
            groups = defaultdict(list)
            for idx in ids:
                ref = _SRC_REF.search(slots[idx][1][1])
                groups[ref[1] if ref else idx].append(idx)
            plain = [idx for idx in ids if _is_chart(slots[idx][1][1], native=True) is False]
            if len(groups) == len(figures):
                for members, j in zip(groups.values(), figures):
                    for idx in members:
                        chosen[idx] = j
                    repeats.update(members[1:])
            elif (len(figures) == 1 and len(plain) == 1 and len(ids) - len(plain) >= 1
                  and all(_is_chart(slots[idx][1][1], native=True) for idx in ids if idx not in plain)
                  and _is_chart(scan[figures[0]], native=False) is False):
                chosen[plain[0]] = figures[0]
        elif not readings[bucket] and len(ids) == len(loose[bucket]) == 1:
            j = loose[bucket][0]
            if (scan_kinds[j] in {"text", "heading", "table"} and norm(scan[j])
                    and (anchors or len(src) == 1 or "table" in types)):
                chosen[ids[0]] = j
    used = set(chosen.values())
    left_slots = [idx for idx in range(len(slots)) if idx not in chosen]
    left_reads = [j for j in explicit if j not in used and j in additions]
    if len(left_slots) == len(left_reads) == 1 and _vacant(slots[left_slots[0]][1]):
        idx, j = left_slots[0], left_reads[0]
        pair = (_is_chart(slots[idx][1][1], native=True), _is_chart(scan[j], native=False))
        before_native = {v for v in positions.values() if v < slots[idx][0]}
        before_scan = {v for k, v in positions.items() if k < j}
        if (None in pair or pair[0] == pair[1]) and before_native == before_scan:
            chosen[idx] = j
    for idx, j in sorted(chosen.items(), reverse=True):
        i, match = slots[idx]
        reading = additions[j]
        if idx in repeats:
            reading = _CAPTION_ELEMENT.sub("", reading)
        if scan_kinds[j] == "heading":
            reading = re.sub(r"^#{1,6}\s+", "", reading)
        if not (scan_kinds[j] == "figure" and _CHILD.search(match[2]) and norm(match[2]) == norm(reading)):
            value = merge_figure(match[0], reading)
            src[i] = src[i][:match.start()] + value + src[i][match.end():]
        positions[j] = i
    for j in set(chosen.values()):
        additions.pop(j, None)


def _split_mixed(src, scan):
    texts = {re.sub(r"^#{1,6}\s+", "", b).strip() for b in src
             if kind(b) in {"text", "heading"} and "<" not in b}
    lines = {key for b in texts for line in b.splitlines() if len(key := norm(line)) >= 3}
    lengths = sorted({len(text) for text in texts if len(text) >= 8}, reverse=True)
    for block in scan:
        if kind(block) != "text" or "<" in block or block in texts:
            yield block
            continue
        parts = block.splitlines()
        if len(parts) > 1 and any(norm(line) in lines for line in parts):
            pending = []
            for line in parts:
                if norm(line) in lines:
                    if pending:
                        yield "\n".join(pending)
                        pending.clear()
                    yield line
                else:
                    pending.append(line)
            if pending:
                yield "\n".join(pending)
            continue
        if len(parts) == 1:
            for length in lengths:
                if length >= len(block) or not block[length].isspace():
                    continue
                prefix = block[:length]
                if prefix in texts and any(c.isalpha() for c in prefix):
                    yield prefix
                    block = block[length:].lstrip()
                    break
        if block.strip():
            yield block


_BODY_POLICY = os.environ.get("ATPARSER_PAGE_BODY", "novel")
_LOOSE = {"text", "heading", "list", "checkbox", "footnote", "table", "formula", "code"}


_EVIDENCE = ContextVar("atparser_page_evidence", default=True)
_DOCUMENT = ContextVar("atparser_native_document", default=((), "", frozenset(), frozenset(), printed.Print()))
_OUTLINE_NO = re.compile(r"^\W*(?:(?:\d+[.)])+\d*|\d{1,2}(?=\s+[^\W\d_]{4}))\s+")


def picture_lines(pages):
    for page in pages or ():
        for block in blocks(page):
            if _FIG.search(block):
                for fig in _FIG.finditer(block):
                    for child in _CHILD.finditer(fig[2]):
                        if child[1].lower() == "picture_text":
                            yield from _TAG.sub("", child[0]).splitlines()
                        elif child[1].lower() == "table":
                            yield from (_TAG.sub("", c) for c in _CELL.findall(child[0]))
            else:
                yield block
                yield from _TAG.sub("\n", block).splitlines()


_KNOWN_WORDS = ContextVar("atparser_known_words", default=None)
_NEW_CELLS = os.environ.get("ATPARSER_NEW_CELLS", "1")
_BOX = re.compile("[\u2610\u2611\u2612\u25a0\u25a1\u25a2\u25fb\u25fc\u2713\u2714\uf000-\uf0ff]")


def _box_printed(key):
    return _NEW_CELLS != "1" or bool(_BOX.search(_DOCUMENT.get()[4].lines.get(key, "")))


_HEADINGS = ContextVar("atparser_native_headings", default=frozenset())
_REFUSED = ContextVar("atparser_refused", default=frozenset())


_LETTERING = ContextVar("atparser_lettering", default=frozenset())


def _new_caption(text):
    known, printed_ = _KNOWN_WORDS.get(), _DOCUMENT.get()[4].key
    text = _TAG.sub(" ", text)
    return not (known and known.held(text)) and (not printed_ or norm(text) in printed_)


def _is_refused(block, gone=None):
    gone = _REFUSED.get() if gone is None else gone
    lines = [k for line in block.splitlines() if (k := norm(line))]
    if not gone or not lines:
        return False
    key = norm(block)
    return key in gone or all(k in gone for k in lines) or len(key) >= 8 and any(k.endswith(key) for k in gone)


_LEADER = re.compile(r"(?:(?:[.…·‥⋯_]\s*){3,}|\t+|\s{2,})\s*[\divxlc]{1,5}\s*$", re.I)
_PAGE_TAIL = re.compile(r"\s+\d{1,4}\s*$")
_CONTENTS = os.environ.get("ATPARSER_CONTENTS", "1")


def _contents_lines(block, src):
    if _CONTENTS != "1" or kind(block) not in ("text", "list", "heading"):
        return False
    joined = _DOCUMENT.get()[1].split("\n")
    known = {*joined, *(norm(line) for b in src for line in b.splitlines())}
    heads = {norm(b) for b in src if kind(b) == "heading"} | _HEADINGS.get()
    lines = [line for line in block.splitlines() if norm(line)]

    def entry(line):
        plain = lambda text: {norm(text), norm(_OUTLINE_NO.sub("", text.strip()))} - {""}
        if _LEADER.search(line):
            return bool(plain(_LEADER.sub("", line)) & known)
        return bool(_PAGE_TAIL.search(line) and plain(_PAGE_TAIL.sub("", line)) & heads)
    return bool(lines) and all(map(entry, lines))


def document_scope(native, ocr=(), pdf=None, drawn=False, known=None):
    keys = tuple({k for page in native for b in blocks(page) if (k := norm(b))}
                 | {k for line in picture_lines(known) if len(k := norm(line)) >= 2})
    grams = frozenset(k[i:i+4] for k in keys for i in range(len(k) - 3))
    joined = "\n".join(keys)
    pages = [{norm(b) for b in blocks(page) if kind(b) in ("heading", "text")} for page in ocr if page.strip()]
    seen = Counter(k for page in pages for k in page if 1 < len(k) <= 40)
    running = frozenset(k for k, n in seen.items() if n >= 3 and 3 * n >= len(pages) and k not in keys)
    running |= frozenset(k for line in picture_lines(known) if len(k := norm(line)) >= 2)
    sheet = printed.Print()
    if pdf:
        sheet = printed.read(pdf, norm)
    elif drawn:
        words = "\n".join(_TAG.sub(" ", _FIG.sub(" ", page)) for page in native)
        sheet = printed.drawn_from(html.unescape(words), norm)
    return _DOCUMENT.set((keys, joined, grams, running, sheet))


_REREAD_LINES = os.environ.get("ATPARSER_REREAD_LINES", "1")


def _reread(block, keys, *, exact=False):
    key = norm(block)
    every, joined, grams, running, _ = _DOCUMENT.get()
    if key in running or any(key in k for k in keys if k) or (len(key) >= 8 and key in joined):
        return True
    lines = [k for line in block.splitlines() if (k := norm(line))]
    if len(lines) > 1 and all(k in running for k in lines):
        return True
    if len(lines) > 1 and not exact and _REREAD_LINES == "1":
        held = sum(len(k) for k in lines if k in running or len(k) >= 8 and k in joined)
        if held >= .6 * sum(map(len, lines)):
            return True
    if exact:
        return False
    plain = "\n".join(_OUTLINE_NO.sub("", line.strip()) for line in _TAG.sub("\n", block).splitlines())
    digits = re.findall(r"\d+", unicodedata.normalize("NFKC", plain))

    def same(k, least):
        return k and _ratio(key, k) >= least and all(d in k for d in digits)
    if any(same(k, .6) for k in keys):
        return True
    if len(key) >= 12 and all(d in joined for d in digits):
        parts = [key[i:i+4] for i in range(len(key) - 3)]
        if sum(g in grams for g in parts) >= .9 * len(parts):
            return True
    return len(key) >= 8 and any(same(k, .75) for k in every)


def _print_is_text():
    _, _, grams, _, sheet = _DOCUMENT.get()
    if not grams or not sheet.key:
        return False
    have = {sheet.key[i:i+4] for i in range(len(sheet.key) - 3)}
    return len(grams & have) >= .8 * len(grams)


def _drawn(block):
    key = norm(block)
    return len(key) >= 2 and _print_is_text() and _DOCUMENT.get()[4].find(key) is None


def _as_picture(block):
    if kind(block) == "table":
        return f'<figure data-type="other">\n{block}\n</figure>'
    words = re.sub(r"(?m)^\s*(?:#{1,6}|[-*+])\s+", "", _TAG.sub("", unfenced(block))).strip()
    return f'<figure data-type="other">\n<picture_text>{words}</picture_text>\n</figure>'


def _misread(block, keys):
    if kind(block) in ("code", "formula", "table"):
        return False
    original = _DOCUMENT.get()[4].find(norm(block))
    return bool(original) and _reread(original, keys)


def _exact(block):
    lines = _DOCUMENT.get()[4].lines
    typ = kind(block)
    if not lines or typ in ("figure", "formula", "code"):
        return block

    def fix(text):
        key = norm(text)
        found = key and printed.match(key, lines, _ratio)
        if found:
            return lines[found] if found != key else None
        longer = _DOCUMENT.get()[4].find(key) if len(key) >= 30 else None
        return " ".join(longer.split()) if longer and norm(longer) != key else None
    if typ == "table":
        def cell(m):
            value = None if "<" in m[1] else fix(m[1])
            return m[0] if value is None else m[0].replace(m[1], html.escape(value, quote=False), 1)
        return _CELL.sub(cell, block)
    result = []
    for line in block.splitlines():
        m = re.match(r"^(\s*(?:#{1,6}\s+|[-*+]\s+)?(?:<[^>]+>)?)(.*?)((?:</[^>]+>)?\s*)$", line)
        value = None if not m or "<" in m[2] or "$" in m[2] else fix(m[2])
        result.append(line if value is None else m[1] + value + m[3])
    return "\n".join(result)


def _parser_has(table, src):
    cells = [k for c in _CELL.findall(table) if (k := norm(_TAG.sub("", c)))]
    words = [k for k in cells if not k.isdecimal()]
    if len(cells) < 3 or not words:
        return False
    have = {norm(_TAG.sub("", c)) for b in src for c in (_CELL.findall(b) if kind(b) == "table" else ())}
    flat = "\n".join(have)
    return sum(1 for k in cells if k in have or (len(k) >= 4 and k in flat)) >= .85 * len(cells)


_NATIVE_FORM = os.environ.get("ATPARSER_NATIVE_FORM", "1")
_LEARNED = ContextVar("atparser_learned_forms", default=None)
_BOX_TAG = re.compile(r"</?checkbox_(?:un)?selected\b[^>]*>", re.I)
_REAL_BOX = re.compile("[\u2610\u2611\u2612]|<checkbox_", re.I)
_MARK = re.compile(r"^\s*(?:#{1,6}\s+|[-*+]\s+)?")


def _read_form(line, typ):
    if typ == "heading":
        return "heading", len(line) - len(line.lstrip("#"))
    return ("box",) if _BOX_TAG.search(line) else ("list",) if typ == "list" else ("text",)


def learn_forms(native, ocr):
    own = {}
    for page in native:
        for b in blocks(page):
            typ = kind(b)
            if typ in ("heading", "list", "text") and not _FIG.search(b):
                for line in b.splitlines():
                    if len(k := norm(line)) >= 4:
                        own[k] = ("heading", len(b) - len(b.lstrip("#"))) if typ == "heading" else (typ,)
    seen = defaultdict(Counter)
    for page in ocr:
        for b in blocks(page):
            typ = kind(b)
            if typ in ("heading", "list", "text", "checkbox") and not _FIG.search(b):
                for line in b.splitlines():
                    if (k := norm(line)) in own:
                        seen[_read_form(line, typ)][own[k]] += 1
    return dict(seen), any(_REAL_BOX.search(page) for page in native)


def _native_form(block, typ, at, src, types):
    learned = _LEARNED.get()
    if learned is None or typ not in ("heading", "list", "text", "checkbox") or _FIG.search(block):
        return block
    seen, boxes = learned
    beside = next((i for i in (at - 1, at, at - 2, at + 1) if 0 <= i < len(src) and types[i] in ("list", "text") and src[i].strip()), None)
    printed_ = _DOCUMENT.get()[4].lines
    out = []
    for line in block.splitlines():
        if not norm(line):
            continue
        form = _read_form(line, typ)
        if form == ("box",) and boxes:
            out.append((("text",), line))
            continue
        votes = seen.get(form) or Counter()
        best, n = votes.most_common(1)[0] if votes else (None, 0)
        if n >= 2 and n >= .8 * sum(votes.values()) and form != ("text",):
            to = best
        elif form == ("box",):
            to = (types[beside],) if beside is not None else ("text",)
        else:
            to = form if form == ("list",) else ("text",)
        text = _MARK.sub("", _BOX_TAG.sub("", _MARK.sub("", line))).strip()
        if to == ("text",) and beside is not None and types[beside] == "text" and re.match(r"\s*[^\w\s<(\[]", src[beside]):
            raw = printed_.get(norm(line), "")
            text = raw.strip() if re.match(r"\s*[^\w\s]", raw) else text
        if to[0] == "heading":
            text = "#" * to[1] + " " + text
        elif to == ("list",):
            indent = re.match(r"\s*", src[beside].splitlines()[-1])[0] if beside is not None and types[beside] == "list" else ""
            text = indent + "- " + text
        out.append((to, text))
    result = ""
    for n, (to, text) in enumerate(out):
        result += text if not n else ("\n" if to == out[n - 1][0] == ("list",) else "\n\n") + text
    return result


def _fold_loose(src, keys, scan, scan_kinds, positions, additions, absorbed=()):
    def figure_at(j):
        if j in additions and _FIG.search(additions[j]):
            return "add", j
        if j in positions and kind(src[positions[j]]) == "figure" and _FIG.search(src[positions[j]]):
            return "src", positions[j]
        return None

    vocabulary = _KNOWN_WORDS.get()
    for j in additions if vocabulary and _BODY_POLICY == "novel" else ():
        if scan_kinds[j] == "table" and _FIG.search(additions[j]) and j not in absorbed and (
                vocabulary.table(additions[j]) or _is_refused(scan[j]) or _is_refused(scan[j], _LETTERING.get())):
            additions[j], scan_kinds[j] = "\n\n".join(m[0] for m in _FIG.finditer(additions[j])), "figure"
    loose = [j for j in additions if scan_kinds[j] in _LOOSE and not _FIG.search(additions[j])]
    for j in loose:
        additions_text = additions.pop(j)
        text, key = _TAG.sub(" ", additions_text), norm(scan[j])
        novel = _BODY_POLICY == "novel"
        if novel:
            if _misread(additions_text, keys) or _is_refused(scan[j]) or _contents_lines(scan[j], src):
                continue
            additions_text = _exact(additions_text)
            text = _TAG.sub(" ", additions_text)
        if novel and scan_kinds[j] == "table" and _parser_has(scan[j], src):
            continue
        if novel and scan_kinds[j] == "table" and j not in absorbed and vocabulary and vocabulary.table(scan[j]):
            continue
        if (_reread(scan[j], keys, exact=scan_kinds[j] in {"code", "formula"}) if novel else len(key) < 2 or any(
                k and (key in k or _ratio(key, k) >= .6) for k in keys)):
            continue
        target = None
        for step in (-1, 1):
            k = j + step
            while 0 <= k < len(scan) and k not in positions and k not in additions:
                k += step
            if 0 <= k < len(scan):
                target = figure_at(k)
                if target:
                    break
        if not target:
            if novel:
                additions[j] = _as_picture(additions_text) if _drawn(scan[j]) or _is_refused(scan[j], _LETTERING.get()) else additions_text
            continue
        where, at = target
        holder = additions if where == "add" else src
        block = holder[at]
        last = list(_FIG.finditer(block))[-1]
        if key in norm(last[0]):
            continue
        end = last.end() - len(re.search(r"</figure\s*>$", last[0], re.I)[0])
        if scan_kinds[j] == "table":
            reading = additions_text
        else:
            words = re.sub(r"(?m)^\s*(?:#{1,6}|[-*+])\s+", "", _TAG.sub(" ", unfenced(additions_text))).strip()
            reading = f"<picture_text>{words}</picture_text>"
        holder[at] = block[:end] + reading + "\n" + block[end:]


def drop_furniture(native, merged):
    if _CONTENTS != "1" or len(native) != len(merged):
        return merged
    return [page if source.strip() or not page.strip() else
            "\n\n".join(b for b in blocks(page) if kind(b) not in ("page_header", "page_footer", "page_number"))
            for source, page in zip(native, merged)]


def drop_reflowed(native, merged):
    if _BODY_POLICY != "novel" or len(native) != len(merged):
        return merged
    if not any(norm(page) for page in native):
        return ["\n\n".join(b for b in blocks(page) if not _is_refused(b)) if _REFUSED.get() else page for page in merged]
    result = []
    for source, page in zip(native, merged):
        if not source.strip() and page.strip():
            kept = []
            for b in blocks(page):
                typ = kind(b)
                if typ in ("page_header", "page_footer", "page_number"):
                    continue
                if typ != "figure" and not _FIG.search(b):
                    if _reread(b, (), exact=typ in ("code", "formula")) or _misread(b, ()) or _is_refused(b) or _contents_lines(b, ()):
                        continue
                    if typ == "table" and _KNOWN_WORDS.get() and _KNOWN_WORDS.get().table(b):
                        continue
                    b = _as_picture(b) if _drawn(b) or _is_refused(b, _LETTERING.get()) else _exact(b)
                kept.append(b)
            page = "\n\n".join(kept)
        result.append(page)
    return result


_PAGE_LINES = 10


def _text_lines(body):
    return sum(1 for b in body if kind(b) not in ("table", "formula", "code") for line in b.splitlines() if line.strip())


def document_like(parts):
    body = [b for b in parts if kind(b) != "figure"]
    total = sum(len(norm(b)) for b in body)
    full = sum(len(norm(b)) if kind(b) in ("table", "formula", "code") else
               sum(len(norm(line)) for line in b.splitlines() if len(line.strip()) >= 40) for b in body)
    return bool(total) and (2 * full >= total or _text_lines(body) >= _PAGE_LINES)


def written_document(parts):
    body = [b for b in parts if kind(b) != "figure"]
    heads = sum(kind(b) == "heading" for b in body)
    prose = any(len(line.strip()) >= 40 for b in body if kind(b) in ("text", "list") for line in b.splitlines())
    return bool(heads and prose or heads >= 2 and any(kind(b) == "list" for b in body))


def picture_markdown(parts):
    body = [b for b in parts if kind(b) != "figure"]
    prose = any(len(line.strip()) >= 40 for b in body if kind(b) not in ("table", "formula", "code", "heading")
                for line in b.splitlines())
    page = prose or _text_lines(body) >= _PAGE_LINES
    result = []
    for i, b in enumerate(parts):
        if kind(b) == "heading":
            after = []
            for c in parts[i+1:]:
                if kind(c) == "heading":
                    break
                after.append(kind(c))
            if not page or (after and all(k == "checkbox" for k in after)):
                b = re.sub(r"^\s*#{1,6}\s+", "", b)
        result.append(b)
    return result


_KEEP_LINES = os.environ.get("ATPARSER_KEEP_NATIVE", "1")
_NO_TABLES_IN_FILE = ContextVar("atparser_no_tables_in_file", default=False)


def _absorb_loose(src, scan, scan_kinds, positions, matched, additions=None):
    absorbed = set()
    for j, typ in enumerate(scan_kinds):
        if typ != "table" or os.environ.get("ATPARSER_ABSORB", "1") != "1" or additions is not None and j not in additions:
            continue
        cells = {k for c in _CELL.findall(scan[j]) if (k := norm(_TAG.sub("", c)))}
        words = {k for k in cells if not k.isdecimal()}
        if len(cells) < 4:
            continue
        before = [positions[k] for k in range(j) if k in positions]
        after = [positions[k] for k in range(j + 1, len(scan)) if k in positions]
        lo, hi = (max(before) + 1 if before else 0), (min(after) if after else len(src))
        own = positions.get(j)
        found, covered = [], set()
        for i in range(lo, hi):
            b = src[i]
            if i == own or i in matched or kind(b) not in ("text", "list") or "<" in b or not b.strip():
                continue
            keys = [k for line in b.splitlines() if (k := norm(line))]
            if keys and all(k in cells for k in keys):
                found.append(i)
                covered.update(keys)
        if len(found) >= 3 and len(covered & words) >= .5 * max(1, len(words)):
            if additions is not None and _KEEP_LINES == "1" and not _NO_TABLES_IN_FILE.get():
                del additions[j]
                continue
            absorbed.add(j)
            for i in found:
                src[i] = ""
                matched.add(i)
    return absorbed


_BESIDE = os.environ.get("ATPARSER_BESIDE", "1")


def _beside_picture(j, at, src, scan_kinds, positions, additions):
    for i in (at - 1, at):
        if 0 <= i < len(src) and kind(src[i]) == "figure":
            return "src", i
    for step in (-1, 1):
        k = j + step
        while 0 <= k < len(scan_kinds) and k in additions and scan_kinds[k] in _LOOSE:
            k += step
        if 0 <= k < len(scan_kinds) and k in positions and kind(src[positions[k]]) == "figure":
            return "src", positions[k]
        if 0 <= k < len(scan_kinds) and scan_kinds[k] == "figure":
            return "add", k
    return None


def _into_figure(block, words):
    figure = list(_FIG.finditer(block))
    if not figure:
        return block + "".join("\n\n" + w for w in words)
    last, parts = figure[-1], []
    held = norm(_TAG.sub(" ", last[0]))
    for w in words:
        if kind(w) == "table":
            parts.append(w)
        elif (key := norm(_TAG.sub(" ", w))) and key not in held:
            parts.append("<picture_text>" + re.sub(r"(?m)^\s*(?:#{1,6}|[-*+])\s+", "", _TAG.sub("", w)).strip() + "</picture_text>")
    if not parts:
        return block
    end = last.end() - len(re.search(r"</figure\s*>$", last[0], re.I)[0])
    return block[:end] + ("" if block[:end].endswith("\n") else "\n") + "\n".join(parts) + "\n" + block[end:]


def _broken_table(block, room=0):
    if os.environ.get("ATPARSER_BROKEN_TABLE", "1") != "1" or not re.match(r"\s*<table\b", block, re.I):
        return False
    low = block.lower()
    return low.count("<figure") > room and any(len(re.findall(rf"<{t}\b", low)) != low.count(f"</{t}>") for t in ("tr", "td"))


def merge_page(native, ocr, *, threshold=0.85, slide=False, furniture=(), styled=False):
    styled = styled and os.environ.get("ATPARSER_STYLED", "1") == "1"
    if not ocr.strip():
        return native
    if not native.strip():
        return ocr
    src, scan = blocks(native), blocks(ocr)
    room = sum(len(_FIG.findall(s)) for s in src)
    scan = [b for b in _split_mixed(src, scan) if not _broken_table(b, room)]
    keys = [norm(s) for s in src]
    types = [kind(s) for s in src]
    by_key, by_type = defaultdict(list), defaultdict(list)
    for i, (k, typ) in enumerate(zip(keys, types)):
        if k:
            by_key[k].append(i)
        by_type[typ].append(i)
    words = {"heading", "text", "list"}
    runs = {}
    for i, typ in enumerate(types):
        if typ not in words or not keys[i]:
            continue
        value = keys[i]
        for k in range(i+1, min(len(src), i+4)):
            if types[k] not in words or not keys[k]:
                break
            value += keys[k]
            if len(value) >= 6:
                runs.setdefault(value, (i, k))
    positions, matched = {}, set()
    scan_kinds = [kind(s) for s in scan]
    tables = _table_pairs(src, scan, by_type["table"], [j for j, t in enumerate(scan_kinds) if t == "table"])
    additions = {}
    chrome = {"page_header", "page_number", "page_footer"}
    known = {norm(b) for b in furniture}
    for j, block in enumerate(scan):
        typ, key = scan_kinds[j], norm(block)
        same = by_type[typ]
        if typ in chrome:
            if not same and key not in by_key and key in known:
                additions[j] = block
            continue
        exact = by_key.get(key, ())
        picked = None
        if typ == "table":
            picked = tables.get(j)
            if picked is not None:
                original, extras = _table_artwork(src[picked], block)
                cap = _CAPTION.search(block)
                if cap and not _CAPTION.search(original) and norm(cap[0]) not in by_key and _new_caption(cap[0]):
                    original = re.sub(r"(<table\b[^>]*>)", lambda m: m[1] + cap[0],
                                      original, count=1, flags=re.I)
                src[picked] = original
                if extras:
                    src[picked] += "\n\n" + "\n\n".join(extras)
        elif typ == "figure":
            additions[j] = block
            continue
        elif exact:
            picked = next((i for i in exact if i not in matched), exact[0])
            if (typ in ("checkbox", "formula") and types[picked] == "text" and keys[picked]
                    and not (typ == "checkbox" and (re.search("[☐☑☒□■✓✔]", src[picked]) or not _box_printed(key)))
                    and not (_BODY_POLICY == "novel" and typ == "formula"
                             and not re.search(r"\\(?:d?frac|sqrt|sum|int|prod|begin)\b", block))
                    and re.findall(r"[+−.\-]?\d+(?:\.\d+)?", src[picked])
                    == re.findall(r"[+−.\-]?\d+(?:\.\d+)?", block)):
                src[picked] = block
        elif typ in words and key in runs:
            begin, picked = runs[key]
            matched.update(range(begin, picked))
        elif key and typ not in ("code", "formula"):
            for i, old in enumerate(keys):
                if not old or types[i] in chrome:
                    continue
                if len(key) >= 4 and key in old:
                    picked = i
                    break
                if min(len(old), len(key)) >= 5 and min(len(old), len(key)) >= .65 * max(len(old), len(key)):
                    if _ratio(key, old) >= threshold:
                        picked = i
                        break
        if picked is None:
            additions[j] = block
        else:
            positions[j] = picked
            matched.add(picked)

    _figure_links(src, types, scan, scan_kinds, positions, additions, slide=slide)

    new_cells = _NEW_CELLS == "1" and _BODY_POLICY == "novel" and _KNOWN_WORDS.get()
    absorbed = _absorb_loose(src, scan, scan_kinds, positions, matched, additions) if new_cells else ()
    if _BODY_POLICY == "novel":
        _fold_loose(src, keys, scan, scan_kinds, positions, additions, absorbed)
    if not new_cells:
        _absorb_loose(src, scan, scan_kinds, positions, matched)
    own_form = _NATIVE_FORM == "1" and _LEARNED.get() is not None
    if styled and not own_form and ("heading" in types or _CONTENTS == "1"):
        for j, block in additions.items():
            if scan_kinds[j] == "heading" and not _FIG.search(block):
                additions[j] = re.sub(r"(?m)^\s*#{1,6}\s+", "", block)
    gaps, lettering = defaultdict(list), defaultdict(list)
    following = len(src)
    for j in reversed(range(len(scan))):
        if j in positions:
            following = positions[j]
        elif j in additions:
            typ = scan_kinds[j]
            if not _EVIDENCE.get() and typ in _LOOSE and not _FIG.search(additions[j]):
                home = _beside_picture(j, following, src, scan_kinds, positions, additions)
                if not home:
                    continue
                if _BESIDE == "1" and (home[0] == "src" or home[1] in additions):
                    lettering[home].insert(0, additions[j])
                    continue
            at = 0 if typ == "page_header" else len(src) if typ in chrome else following
            gaps[at].append((j, _native_form(additions[j], typ, at, src, types) if own_form else additions[j]))
    for (where, i), words in lettering.items():
        if where == "src":
            src[i] = _into_figure(src[i], words)
    gaps = {at: [_into_figure(b, lettering["add", j]) if ("add", j) in lettering else b for j, b in put] for at, put in gaps.items()}
    out = []
    for i in range(len(src) + 1):
        out.extend(reversed(gaps.get(i, ())))
        if i < len(src) and src[i]:
            out.append(src[i])
    return "\n\n".join(out)
