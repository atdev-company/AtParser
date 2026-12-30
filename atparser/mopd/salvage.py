"""Recovers the readable part of a rejected reading."""
from bisect import bisect_left
from difflib import SequenceMatcher, get_close_matches
import re
import unicodedata

from . import marks
from .core import _CHILD, blocks, norm

PAGENUM = re.compile(r"\s*\d{1,5}\s*")
_NAMES = ("figure", "table", "figcaption", "picture_text", "picture_description",
          "page_header", "page_footer", "page_number", "footnote", "caption",
          "checkbox_selected", "checkbox_unselected")
_HTML = {"thead", "tbody", "tfoot", "tr", "td", "th", "br", "b", "i", "u", "s", "sup", "sub", "strong", "em"}
_CELLS = {"thead", "tbody", "tfoot", "tr", "td", "th"}
_BREAK = {"p", "div", "ul", "ol", "li", "h1", "h2", "h3", "h4", "h5", "h6", "hr", "pre", "col", "colgroup"}
_INLINE = {"span", "a", "small", "mark", "code", "img"}
_PARENT = {"figcaption": "figure", "picture_text": "figure", "picture_description": "figure", "caption": "table"}
_ANY = re.compile(r"<(/?)([A-Za-z][\w-]*)((?:\s[^<>]*)?)(/?)>")
_FIGURE = re.compile(r"<figure\b[^>]*>(.*)</figure>", re.S)
_DTYPE = re.compile(r'data-type="([a-z_]+)"')
_SPAN = re.compile(r"""\b(row|col)span\s*=\s*["']?(\d{1,3})["']?""")
_TYPES = {"bar_chart", "bar_code", "box_plot", "chart", "chemistry_markush_structure",
          "chemistry_molecular_structure", "engineering_drawing", "flow_chart", "full_page_image",
          "geographical_map", "heatmap", "icon", "infographic", "line_chart", "logo", "map", "natural_image",
          "navigation_chart", "other", "page_thumbnail", "pie_chart", "qr_code", "remote_sensing",
          "scatter_plot", "screenshot_from_computer", "screenshot_from_manual", "signature",
          "stacked_bar_chart", "stamp", "diagram"}
_INNER = re.compile(r"<figure\b[^>]*>(?:(?!<figure\b).)*?</figure>", re.S)
_EMPTY = re.compile(r"<(page_\w+|footnote|caption|table|checkbox_\w+)\b[^>]*>\s*</\1>")
_FENCES = re.compile(r"^ {0,3}(`{3,}|~{3,})[^`\n]*$.*?(?:^ {0,3}\1[`~]*(?=[ \t]*$)|\Z)", re.S | re.M)
_FENCE_END = re.compile(r"\n {0,3}(`{3,}|~{3,})\Z")
_CUT = re.compile(rf"<(?:/[\w-]*|(?:{'|'.join((*_NAMES, *sorted(_CELLS)))})\b)[^<>]*\Z", re.I)
_MATH = re.compile(rf"\$\${marks.IN_FORMULA}*\$\$", re.I)
_INLINE_MATH = re.compile(r"\$[^$\n]+\$")
_LINE_END = {"page_number": "\n", "checkbox_selected": "\n", "checkbox_unselected": "\n",
             "page_header": "\n\n", "page_footer": "\n\n", "footnote": "\n\n"}
_MAX_TABLES = 3


def _mask(text, rx, store, lo):
    def put(m):
        store.append(m[0])
        return f"{chr(lo)}{len(store) - 1}{chr(lo + 1)}"
    return rx.sub(put, text)


def _unmask(text, store, lo):
    if not store:
        return text
    return re.sub(f"{chr(lo)}(\\d+){chr(lo + 1)}", lambda m: store[int(m[1])], text)


def _last_significant(out):
    for piece in reversed(out):
        piece = piece.rstrip()
        if piece:
            return piece
    return ""


def _nearest(kind):
    cut = [name for name in _TYPES if name.startswith(kind)]
    return kind if kind in _TYPES else cut[0] if len(cut) == 1 else next(iter(get_close_matches(kind, _TYPES, 1, 0.85)), "other")


def _balance(text):
    out, stack, last, grids, lost = [], [], 0, [], 0
    known = {*_HTML, *_NAMES, *_BREAK, *_INLINE, "header", "footer"}
    printed = _BREAK | _INLINE if any(m[1] and m[2].lower() not in known for m in _ANY.finditer(text)) else ()
    math = [m.span() for m in _INLINE_MATH.finditer(text)]
    seen_math = 0

    def gap(m):
        prev = next((piece[-1] for piece in reversed(out) if piece), "")
        after = text[m.end():m.end() + 1]
        return " " if prev and after and not prev.isspace() and not after.isspace() and prev != ">" else ""

    def close(until):
        while len(stack) > until:
            name = stack.pop()
            cells = "".join(f"</{n}>" for n in reversed(grids.pop())) if name == "table" else ""
            out.append(f"{cells}</{name}>" + ("\n\n" if not stack and not name.startswith("checkbox") else ""))

    def in_cell():
        return bool(grids and grids[-1]) and grids[-1][-1] in ("td", "th")

    def emit(segment):
        while stack and stack[-1] in _LINE_END and _LINE_END[stack[-1]] in segment:
            i = segment.index(_LINE_END[stack[-1]])
            out.append(segment[:i])
            close(len(stack) - 1)
            segment = segment[i:]
        out.append(segment)

    for m in _ANY.finditer(text):
        if m.start() < last:
            continue
        end, name, attrs, single = m[1], m[2].lower(), m[3], m[4]
        name = {"header": "page_header", "footer": "page_footer"}.get(name, name)
        if name not in known:
            while seen_math < len(math) and math[seen_math][1] <= m.start():
                seen_math += 1
            if seen_math < len(math) and math[seen_math][0] <= m.start() < math[seen_math][1]:
                continue
        emit(text[last:m.start()])
        last = m.end()
        if name in _HTML:
            if lost and name in _CELLS:
                out.append(gap(m))
                continue
            if name in _CELLS and "table" in stack:
                close(len(stack) - stack[::-1].index("table"))
                grid = grids[-1]
                if not end and name not in ("col", "colgroup"):
                    grid.append(name)
                elif name in grid:
                    del grid[grid.index(name):]
            if name not in _CELLS:
                out.append(m[0])
            elif "table" in stack:
                spans = "".join(f' {s[1]}span="{s[2]}"' for s in _SPAN.finditer(attrs) if int(s[2]))
                out.append(f"<{end}{name}{'' if end else spans}>")
            else:
                out.append(" " if name in ("td", "th") else "\n")
            continue
        if name in _BREAK and name not in printed:
            out.append("\n")
            continue
        if name in _INLINE and name not in printed:
            continue
        if name not in _NAMES:
            out.append(m[0].replace("<", "&lt;").replace(">", "&gt;"))
            continue
        if lost and name == "table":
            lost += -1 if end else 1
            out.append(gap(m))
            continue
        if end:
            if name in stack:
                close(len(stack) - 1 - stack[::-1].index(name))
            else:
                out.append(gap(m))
            continue
        if single:
            out.append(gap(m))
            continue
        if name == "table" and "table" in stack and (not in_cell() or stack.count("table") >= _MAX_TABLES):
            lost += in_cell()
            out.append(gap(m))
            continue
        parent = _PARENT.get(name)
        if parent and parent not in stack:
            if name == "picture_description":
                stop = text.find("</picture_description>", last)
                last = stop if stop >= 0 else last
            else:
                out.append(gap(m))
            continue
        if parent:
            close(len(stack) - stack[::-1].index(parent))
        elif name == "figure" and "figure" in stack:
            close(stack.index("figure"))
        elif name in ("figure", "table") and stack and stack[-1] != "table":
            close(stack.index("figure") + 1 if "figure" in stack else 0)
        elif name.startswith("page_") or name == "footnote":
            if in_cell():
                out.append(gap(m))
                continue
            close(0)
        while stack and stack[-1] in _LINE_END:
            close(len(stack) - 1)
        if name != "table" and name in stack:
            close(stack.index(name))
        if name == "footnote" and not _last_significant(out).endswith(("</table>", "</footnote>")):
            out.append(gap(m))
            continue
        if name == "figure":
            kind = _DTYPE.search(attrs)
            attrs = f' data-type="{_nearest(kind[1]) if kind else "other"}"'
        elif name == "table":
            attrs = " border=1" if re.search(r"\sborder\b", attrs, re.I) else ""
        elif name != "caption" or attrs.strip() != 'data-position="below"':
            attrs = ""
        out.append(("\n\n" if not stack and not name.startswith("checkbox") else "") + f"<{name}{attrs}>")
        stack.append(name)
        if name == "table":
            grids.append([])
    emit(text[last:])
    close(0)
    return "".join(out)


def _figure(block):
    m = _FIGURE.fullmatch(block.strip())
    if not m:
        return block
    printed, captions, descriptions, last = [], [], [], 0

    def loose(value):
        if re.sub(r"`{3,}|\s", "", value):
            printed.append(f"<picture_text>{value.strip()}</picture_text>")

    body = m[1]
    for child in _CHILD.finditer(body):
        loose(body[last:child.start()])
        last = child.end()
        inner = re.sub(r"<[^<>]*>|`{3,}|\s", "", child[0])
        if inner:
            {"figcaption": captions, "picture_description": descriptions}.get(child[1].lower(), printed).append(child[0])
    loose(body[last:])
    printed += [re.sub("figcaption", "picture_text", c) for c in captions[1:]]
    told = dict.fromkeys(re.sub(r"</?picture_description\b[^<>]*>", "", d).strip() for d in descriptions)
    inner = [*captions[:1], *printed, *([f"<picture_description>{' '.join(told)}</picture_description>"] if told else [])]
    return "\n".join([block.strip()[:m.start(1)], *inner, "</figure>"]) if inner else ""


def _footnotes(text):
    def one(m):
        before = text[:m.start()].rstrip()
        return m[0] if before.endswith(("</table>", "</footnote>")) else m[1]
    return re.sub(r"<footnote>(.*?)</footnote>", one, text, flags=re.S)


def repair(text):
    text = marks.PRIVATE.sub("", marks.clean(text))
    restored = marks.restore(text)
    text = _CUT.sub("", text if restored is None else restored)
    fences, maths = [], []
    masked = _mask(text, _FENCES, fences, 0xE000)
    if fences and masked.endswith("\ue001") and not _FENCE_END.search(fences[-1]):
        fences[-1] = fences[-1].rstrip() + "\n" + fences[-1].lstrip()[:3]
    masked = _balance(_mask(masked, _MATH, maths, 0xE002))
    for _ in range(3):
        masked = _EMPTY.sub("", masked)
    masked = _footnotes(masked)
    masked = re.sub(r"<page_number>(.*?)</page_number>",
                    lambda m: m[0] if PAGENUM.match(m[1].strip()) else m[1], masked, flags=re.S)
    text = _unmask(_unmask(masked, maths, 0xE002), fences, 0xE000)
    result = []
    for block in blocks(text):
        value = _figure(block) if block.lstrip().startswith("<figure") else _INNER.sub(lambda m: _figure(m[0]), block)
        value = _EMPTY.sub("", value)
        if value.strip():
            result.append(value)
    return "\n\n".join(result)


_DIG = re.compile("[\\d⁰¹²³⁴⁵⁶⁷⁸⁹₀₁₂₃₄₅₆₇₈₉]+")
_TAGS = re.compile(r"<[^<>]*>")
_WORD = re.compile(r"\w+")
_TOKEN = re.compile(r"[^\s,;|<>]+")


def _tail_run(text, min_n=80, limit=6000):
    for period in range(1, min(limit, len(text) // 4) + 1):
        if text[-1] != text[-1 - period]:
            continue
        n, stop = 0, len(text) - period
        while n < stop and text[-1 - n] == text[-1 - n - period]:
            n += 1
        if n >= max(3 * period, min_n):
            return n, period
    return 0, 0


def _number(token):
    try:
        return int("".join(str(unicodedata.digit(c)) for c in token[:18]))
    except (ValueError, TypeError):
        return None


def _snap(text, end, reach):
    if end <= 0 or end >= len(text) or text[end - 1] in "\n>" or text[end].isspace():
        return end
    part = text[end:end + reach]
    i = part.find("\n")
    if i < 0:
        i = next((j for j, c in enumerate(part) if c.isspace()), -1)
    return end + i if i >= 0 else end


def _arithmetic(text, end, strict):
    s = text[:end]
    ms = list(_DIG.finditer(s))
    if len(ms) < 8:
        return None
    sk = _DIG.sub("\0", s)
    n, p = _tail_run(sk, 80 if strict else 30)
    if not n:
        return None
    a = len(sk) - n
    sidx, cum, shift = [], [0], 0
    for m in ms:
        sidx.append(m.start() - shift)
        shift += len(m[0]) - 1
        cum.append(shift)
    first = bisect_left(sidx, a - p)
    k = sk.count("\0", a - p, a)
    values = [_number(m[0]) for m in ms[first:]]
    reps = len(values) // k if k else 0
    if reps < (6 if strict else 3) or None in values:
        return None
    moving = False
    for j in range(k):
        seq = values[j:reps * k:k]
        steps = {b - c for b, c in zip(seq[1:], seq)}
        if len(steps) != 1:
            return None
        moving |= steps != {0}
    if not moving:
        return None
    i = bisect_left(sidx, a)
    cut = a + cum[i]
    return _snap(text, cut, p + 1), p


def _successor(text, end, strict):
    tokens = list(_TOKEN.finditer(text[max(0, end - 4000):end]))
    base = max(0, end - 4000)
    i = len(tokens)
    while i and len(tokens[i - 1][0]) == 1:
        i -= 1
    run = tokens[i:]
    if len(run) < (8 if strict else 5):
        return None
    best = chain = 1
    for x, y in zip(run, run[1:]):
        a, b = ord(x[0]), ord(y[0])
        chain = chain + 1 if x[0].isalpha() and (b - a == 1 or (x[0] in "Zz" and y[0] in "Aa")) else 1
        best = max(best, chain)
    return base + run[0].start() if best >= (6 if strict else 4) else None


def _key(line):
    t = _DIG.sub("0", _TAGS.sub(" ", line)).casefold()
    if sum(c.isalpha() for c in t) < 3:
        return None
    return "".join(c for c in t if c.isalnum()), sorted({w for w in _WORD.findall(t) if len(w) > 1})


def _near(a, b):
    m = SequenceMatcher(None, a, b, autojunk=False)
    return m.real_quick_ratio() >= 0.75 and m.quick_ratio() >= 0.75 and m.ratio() >= 0.75


def _echo(text, end, strict):
    s = text[:end]
    lines = s.split("\n")
    starts, pos = [], 0
    for line in lines:
        starts.append(pos)
        pos += len(line) + 1
    seen, index, flags, keys, budget = set(), {}, [], {}, 3000
    for i, line in enumerate(lines):
        key = _key(line)
        if key is None:
            flags.append(None)
            continue
        flag = key[0] in seen
        if not flag and i >= len(lines) - 600 and len(key[0]) >= 8 and budget > 0:
            tried = []
            for w in key[1]:
                tried += [j for j in index.get(w, ())[-20:] if j not in tried]
            budget -= len(tried[:40])
            flag = any(_near(key[0], keys[j]) for j in tried[:40])
        flags.append(flag)
        seen.add(key[0])
        keys[i] = key[0]
        for w in key[1]:
            index.setdefault(w, []).append(i)
    need, ratio = (8, 0.7) if strict else (4, 0.6)
    echo = novel = 0
    best = None
    for i in range(len(lines) - 1, max(-1, len(lines) - 601), -1):
        if flags[i] is None:
            continue
        echo, novel = echo + flags[i], novel + (not flags[i])
        if flags[i] and echo >= need and echo >= ratio * (echo + novel):
            best = i
    return starts[best] if best is not None else None


def _confirm(text, cut, end, native):
    pos = cut + (text[cut:cut + 1] == "\n")
    while native and pos < end:
        stop = text.find("\n", pos)
        stop = end if stop < 0 else min(stop, end)
        line = norm(text[pos:stop])
        if len(line) < 6 or line not in native:
            break
        cut, pos = stop, stop + 1
    return min(cut, end)


def _tidy(text, end):
    kept = text[:end]
    if end < len(text) and kept and text[end - 1].isalnum() and text[end].isalnum():
        kept = re.sub(r"\w+$", "", kept)
    kept = re.sub(r"<[/A-Za-z][^<>]*$", "", kept)
    return kept.rstrip()


def cut_repetition(text, native=""):
    text = text.rstrip()
    if len(text) < 100:
        return None
    native = norm(native) if native and len(native) >= 100 else ""
    end, hit = len(text), False
    for _ in range(8):
        s = text[:end]
        new = None
        n, p = _tail_run(s, 40 if hit else 80)
        if n:
            new = _snap(text, end - n, p + 1)
        else:
            found = _arithmetic(text, end, not hit)
            if found:
                new = found[0]
                new = _confirm(text, new, end, native)
            else:
                for rule in (_successor, _echo):
                    cut = rule(text, end, not hit)
                    if cut is not None:
                        new = _confirm(text, cut, end, native)
                        break
        if new is None or new >= end:
            break
        end, hit = new, True
    return _tidy(text, end) if hit else None


def _lines(text):
    return [n for n in (norm(s) for s in re.split(r"\n+", text)) if len(n) >= 6]


def _support(text, others):
    return sum(len(n) for n in _lines(text) if any(n in o for o in others))


def _valid(text):
    stack, fences = [], []
    for m in _ANY.finditer(_mask(_mask(text, _FENCES, fences, 0xE000), _MATH, [], 0xE002)):
        name = m[2].lower()
        if name in _NAMES and not m[1]:
            if name in _PARENT and stack[-1:] != [_PARENT[name]]:
                return False
            stack.append(name)
        elif name in _NAMES and (not stack or stack.pop() != name):
            return False
    return bool(text) and not stack and all(_FENCE_END.search(f) for f in fences)


def _vote(base, others, native):
    lines = base.split("\n")
    keys = [norm(x) for x in lines]
    full = [i for i, k in enumerate(keys) if len(k) >= 6]
    if not full or not others:
        return base
    support = [1] * len(lines)
    variants = [dict() for _ in lines]
    for other in others:
        okeys = [norm(x) for x in other.split("\n")]
        olines = other.split("\n")
        ofull = [j for j, k in enumerate(okeys) if len(k) >= 6]
        a, b = [keys[i] for i in full], [okeys[j] for j in ofull]
        for tag, i1, i2, j1, j2 in SequenceMatcher(None, a, b, autojunk=False).get_opcodes():
            if tag == "equal":
                for i in range(i1, i2):
                    support[full[i]] += 1
            elif tag == "replace" and i2 - i1 == j2 - j1:
                for i, j in zip(range(i1, i2), range(j1, j2)):
                    if SequenceMatcher(None, a[i], b[j]).ratio() >= 0.8:
                        v = variants[full[i]].setdefault(b[j], [olines[ofull[j]], 0])
                        v[1] += 1
    for i, options in enumerate(variants):
        for key, (text, count) in options.items():
            if count > support[i] or (count == support[i] and native and key in native and keys[i] not in native):
                lines[i], support[i] = text, count
    return "\n".join(lines)


def salvage(result, native="", unsafe=marks.Active):
    attempts = [result, result.get("retry"), result.get("initial"), *(result.get("views") or ())]
    complete, partial = [], []
    for row in filter(None, attempts):
        raw = (row.get("raw") or "").strip()
        if not raw or (row is not result and unsafe.search(raw)):
            continue
        if row["finish"].startswith("length"):
            kept = cut_repetition(raw, native)
            if kept:
                partial.append(kept)
        else:
            text = repair(raw)
            if _valid(text):
                complete.append(text)
    if complete:
        return complete[0]
    return _choose(partial, native)


def _choose(partial, native=""):
    pool = norm(native) if native and len(native) >= 100 else ""
    keys = [norm(t) for t in partial]
    scored = sorted(range(len(partial)), reverse=True, key=lambda i: (
        _support(partial[i], [k for j, k in enumerate(keys) if j != i] + ([pool] if pool else [])) + len(keys[i])))
    for n, i in enumerate(scored):
        others = [partial[j] for j in scored if j != i]
        for text in (_vote(partial[i], others, pool), partial[i]) if others else (partial[i],):
            text = repair(text)
            if _valid(text):
                return text
    return ""
