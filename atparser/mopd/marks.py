"""Repairs a damaged reading with the fewest changes."""
from bisect import bisect_right
from collections import Counter
from difflib import get_close_matches
from functools import lru_cache
from heapq import heapify, heappop, heappush
from os.path import commonprefix
import re

_LEAVES = ("figcaption", "picture_text", "picture_description", "page_header", "page_footer", "page_number", "footnote", "caption",
           "checkbox_selected", "checkbox_unselected")
_GRID = ("tr", "td", "th", "thead", "tbody", "tfoot", "colgroup", "col")
_OLD = {"header": "page_header", "footer": "page_footer"}


def _apart(m, words=""):
    a, b = m.string[m.start() - 1:m.start()].strip("\n >"), m.string[m.end():m.end() + 1].strip("\n <")
    return " " * bool(a and words) + words + " " * bool(b and (a or words))


def _escaped(tag):
    return tag.replace("<", "&lt;").replace(">", "&gt;")


def _mark(names):
    return rf"<(?P<end>/?)(?P<name>{'|'.join(names)})(?=[\s/>])(?P<rest>[^<>]*)>"


_MARK = re.compile(_mark(("figure", "table", *_OLD, *_LEAVES)), re.I)
_EVENT = re.compile(_mark(("figure", "table", *_OLD, *_LEAVES, *_GRID)), re.I)
_BOX = re.compile(r"(?P<box><(?P<tick>checkbox_(?:un)?selected)>[^<>\n]*</(?P=tick)>)", re.I)
_TABLE, _FIGURE, _ROWS = "\ue004\ue005", "\ue006\ue007", "\ue008\ue009"
_PART = re.compile("[\ue004\ue006\ue008](\\d+)[\ue005\ue007\ue009]")
_PACKED = re.compile("[\ue000\ue002\ue004\ue006\ue008](\\d+)[\ue001\ue003\ue005\ue007\ue009]")
PRIVATE = re.compile("[\ue000-\ue009]")
_TOKEN = re.compile(rf"{_BOX.pattern}|(?P<part>{_PART.pattern})|{_MARK.pattern}", re.I)
_PICTURE = re.compile("<figure\\b|\ue006", re.I)
_BLANK = re.compile(r"\n[ \t]*\n")
_WORDS_NEXT = re.compile(r"[ \t]*[^\s<]")
_LOOSE = re.compile(rf"(?:{_mark(_GRID)})+", re.I)
_OF_PAGE = re.compile(rf"(?<! ) *{_mark((*_OLD, *_LEAVES[3:8]))} *", re.I)
_COLSPAN, _ROWSPAN = (re.compile(rf"""\b{n}span\s*=\s*["']?(\d{{1,3}})""", re.I) for n in ("col", "row"))
_NUMBER = re.compile(r"[\W_]*\d{1,5}(?:[\W_]+\d{1,5})?[\W_]*")
_SENTENCE = re.compile(r"""[.!?\u2026\u3002\uff01\uff1f]["'\u2019\u201d)\]]*\s*\Z""")

_MISSING, _UNENDED, _WRONG, _EXTRA, _TWICE = 1.0, 0.8, 1.7, 1.6, 0.3
_REACH = 9.0
_MOST = 3000


_OUT, _AFTER = ("out", False), ("out", True)


@lru_cache(4096)
def _moves(place):
    kind = place[0]

    def leaf(name, home, unusual=0.0, more=0.0):
        own, put = ("leaf", name, 0, True, home), ("leaf", name, 0, False, home)
        return False, name, own, put, put, unusual, more

    if kind == "out":
        found = [leaf(n, _OUT) for n in ("page_header", "page_footer", "page_number", "checkbox_selected", "checkbox_unselected")]
        figure = ("figure", 0, False, False, False)
        return [*found, *([leaf("footnote", _AFTER)] if place[1] else []), (False, "table", *[("table", 0, _AFTER)] * 3, 0, 0),
                (False, "figure", ("figure", 0, True, False, False), figure, figure, 0, 0)]
    if kind == "figure":
        _, last, proven, titled, _ = place
        sure = max(proven, 1)
        late = last == 3
        grid = ("table", 0, ("figure", 3 if late else 1, proven, titled, False))
        named, over = (("figure", v, proven, True, False) for v in (last, 3 if last else 0))
        return [leaf("picture_text", ("figure", 3 if late else 2, sure, titled, False), (0, 0.15, 1.2, 2.2)[last]),
                leaf("picture_description", ("figure", 3, sure, titled, False), (0.05, 0, 0, 2.2)[last], 0.1),
                (False, "figcaption", ("leaf", "figcaption", 0, True, named), *[("leaf", "figcaption", 0, False, over)] * 2, 1.5 if titled else 0.05, 0.5),
                (False, "table", grid, grid, grid, 2.2 * late, 0),
                (True, "figure", _OUT, _OUT, _OUT, 5 if not proven else 0 if last or titled else 1.6, 1.0 * (proven == 2))]
    if kind == "table":
        _, step, home = place
        close = (True, "table", home, home, _lost(home))
        return [[leaf("caption", ("table", 1, home))], [(*close, 0.3, 1.5)], [(*close, 0, 0)]][step]
    _, name, filled, own, home = place
    proof = 0 if own or name.startswith(("picture_", "fig")) else 3
    boxes = [] if name.startswith("checkbox") or name == "page_number" else [leaf(n, ("leaf", name, 1, own, home)) for n in _LEAVES[-2:]]
    price = (0.6 if own else 5) if not filled else {("picture_text", 2): 0.7, ("figcaption", 2): 0.7, ("picture_description", 1): 0.6}.get((name, filled), 0)
    return [(True, name, home, home, _lost(home), price, proof), *boxes]


def _lost(home):
    return (*home[:4], True) if home[0] == "figure" else home


def _seat(closing, name, before, after):
    if name == "figure":
        return {"blank": 0, "end": 0, "line": 0.3}.get(after if closing else before, 0.6)
    return 0.05 if name != "table" and (before if closing else after) in ("line", "blank", "end") else 0


def _across(place, sort):
    kind = place[0]
    if kind == "out":
        return 0
    price = 1.9 if sort == "blank" else 0
    if kind != "leaf":
        return price + (0.2 if kind == "table" else 0)
    _, name, filled, _, _ = place
    return price + (0 if name == "picture_text" else 0.2 if not filled else 1.2 if name in ("picture_description", *_LEAVES[-2:]) else 0.8)


def _holds(place, words, lines, where):
    name = place[1]
    price = 0 if name == "picture_text" else 0.8 * min(lines, 3)
    if name == "page_number":
        return price + (0 if _NUMBER.fullmatch(words) else 0.3)
    if name in ("page_header", "page_footer"):
        return price + 0.1 * (where if name == "page_header" else 1 - where) + (0.2 if _NUMBER.fullmatch(words) else 0)
    return price


def _lettering(name, words):
    return name == "picture_description" and words.strip().count("\n") > 3


def _tokens(text, store):
    tokens, last, opened = [], 0, ""

    def breaks(line):
        return line.count("\n") + sum(store[int(m[1])].count("\n") for m in _PACKED.finditer(line) if int(m[1]) < len(store))

    def words(piece):
        lines = re.split(r"((?<![ \t])[ \t]*\n\s*)", piece)
        if len(lines) > 9:
            lines = [*lines[:2], "".join(lines[2:-2]), *lines[-2:]]
        for n, line in enumerate(lines):
            if n % 2:
                tokens.append(("blank" if line.count("\n") > 1 else "line", "", line))
            elif line:
                tokens.append(("words" if line.strip() else "space", breaks(line), line))

    for m in [*_TOKEN.finditer(text), None]:
        between = text[last:m.start() if m else len(text)]
        name = (m["name"] or "").lower() if m else ""
        name = _OLD.get(name, name)
        pair = bool(name) and bool(m["end"]) and opened == name and bool(between.strip()) and not _lettering(name, between)
        if pair:
            tokens[-1] = (*tokens[-1][:2], tokens[-1][2], True)
            tokens.append(("words", between.count("\n") if name == "picture_description" else 0, between))
        elif between:
            words(between)
        if not m:
            return [*tokens, ("end", "", "")]
        last, opened = m.end(), ""
        if m["box"]:
            tokens.append(("box", "", m[0]))
        elif m["part"]:
            sort, n = {"\ue004": "table", "\ue006": "figure", "\ue008": "rows"}[m[0][0]], int(m[0][1:-1])
            tokens.append((sort, sort != "figure" and n < len(store) and bool(_PICTURE.search(store[n])), m[0]))
        elif not m["rest"].endswith("/"):
            opened = name if not m["end"] and name in _LEAVES else ""
            tokens.append(("mark", (bool(m["end"]), name), m[0], pair))


def _drop(tokens, i, alone):
    (closing, name), agrees = tokens[i][1], tokens[i][3]
    if closing and agrees and not name.startswith("picture_"):
        return _TWICE, _TWICE
    j = i - 1
    while j >= 0 and tokens[j][0] in ("space", "line", "blank"):
        j -= 1
    if j >= 0 and tokens[j][:2] == tokens[i][:2]:
        return _TWICE, _TWICE
    if name == "picture_description" and not alone:
        return 3.5, _EXTRA
    line = name == "figure" and not closing and tokens[i + 1][0] == "line" and tokens[i + 2][0] != "end"
    line = line and (not i or tokens[i - 1][0] in ("line", "blank"))
    return (3.0 if line else _EXTRA,) * 2


def _put_in(ways, before, after):
    top = min(price for price, _ in ways.values()) + _REACH
    heap = [(price, n, place, link) for n, (place, (price, link)) in enumerate(ways.items())]
    heapify(heap)
    n, done = len(heap), {}
    while heap:
        price, _, place, link = heappop(heap)
        if price > top:
            break
        if place in done:
            continue
        done[place] = (price, link)
        with_it = place[0] == "figure" and place[4]
        for closing, name, _, _, behind, unusual, more in _moves(place):
            if behind not in done:
                n += 1
                cost = (_UNENDED if closing else _TWICE if with_it else _MISSING) + unusual + more + _seat(closing, name, before, after)
                heappush(heap, (price + cost, n, behind, (link, ("put", closing, name))))
    return done


def _way(tokens, cell):
    ways, before = {_OUT: (0.0, None)}, "blank"
    figures = [i for i, t in enumerate(tokens) if t[0] == "mark" and t[1][1] == "figure"]
    closed = {a for a, b in zip(figures, figures[1:]) if not tokens[a][1][0] and tokens[b][1][0]}
    alone = cell and sum(t[0] == "mark" and t[1][1] in ("figure", *_LEAVES[:3]) for t in tokens) == 1
    for i, (sort, detail, text, *agrees) in enumerate(tokens):
        ways, new = _put_in(ways, before, sort), {}
        drop, raw = _drop(tokens, i, alone) if sort == "mark" else (0, 0), (sort, text)
        wrong = _WRONG + 0.5 * sum(agrees)
        touches = 1.2 * (sort == "mark" and detail[1] == "figure" and "words" in (before, tokens[i + 1][0]))

        def go(place, price, link, piece):
            if place not in new or price < new[place][0]:
                new[place] = (price, (link, piece))

        for place, (price, link) in ways.items():
            kind = place[0]
            if sort == "mark":
                told = place[1] in (3, "picture_description")
                go(place[:4] + (False,) if kind == "figure" else place, price + drop[told], link, ("drop", text))
                for closing, name, there, instead, _, unusual, more in _moves(place):
                    if (closing, name) == detail:
                        go(("figure", 0, 2, False, False) if i in closed else there, price + unusual + touches, link, raw)
                    else:
                        go(instead, price + wrong + unusual + more + _seat(closing, name, before, tokens[i + 1][0]), link, ("put", closing, name))
            elif sort in ("line", "blank"):
                go(place, price + _across(place, sort), link, raw)
            elif sort == "space":
                go(place, price, link, raw)
            elif sort in ("words", "box"):
                if kind == "out":
                    go(_OUT, price, link, raw)
                elif kind == "leaf" and not (sort == "box" and place[1].startswith("checkbox")):
                    go((kind, place[1], 2 if place[1] in _LEAVES[:3] and _SENTENCE.search(text) else 1, *place[3:]), price + _holds(place, text, detail or 0, i / len(tokens)), link, raw)
            elif sort == "table" and kind != "leaf" and kind != "table":
                late = kind == "figure" and place[1] == 3
                go(_AFTER if kind == "out" else (kind, 3 if late else 1, *place[2:4], False),
                   price + (2.2 * late + 3.0 * detail if kind == "figure" else 0.1 * (before == "line")), link, raw)
            elif sort == "rows" and kind == "table":
                go((kind, 2, place[2]), price + (1.0 if place[1] == 2 else 0) + 3.0 * (detail and place[2][0] == "figure"), link, raw)
            elif sort in ("figure", "end") and kind == "out":
                go(_OUT, price, link, raw)
        ways, before = new, "mark" if sort == "mark" else sort
    link, pieces = min(ways.values(), key=lambda w: w[0])[1], []
    while link:
        pieces.append(link[1])
        link = link[0]
    return pieces[::-1]


_ROOM = {(False, "figure"): (2, 1), (True, "figure"): (1, 2), (False, "table"): (2, 0), (True, "table"): (0, 1), (False, "footnote"): (1, 0),
         (True, "footnote"): (0, 1), **{(False, n): (2, 0) for n in _LEAVES[3:6]}, **{(True, n): (0, 2) for n in _LEAVES[3:6]},
         **{(False, n): (1, 0) for n in _LEAVES[:3]}, **{(True, n): (0, 1) for n in _LEAVES[:3]}}


_FIRST, _LAST = re.compile(rf"<(?:{'|'.join(_LEAVES)})>", re.I), re.compile(rf"</(?:{'|'.join(_LEAVES)})>", re.I)


def _written(pieces, cell):
    out, gap, need, dropped, figure, chart = [], "", 0, False, None, False
    for piece in pieces:
        sort, text = piece[0], piece[-1]
        if sort in ("line", "blank", "space", "end"):
            gap += text
            continue
        if sort == "drop":
            dropped = True
            continue
        mark = piece[1:] if sort == "put" else None
        room = _ROOM.get(mark, (0, 0)) if mark else (0, 0)
        if mark == (False, "table") and figure is not None:
            room = (1, 0)
        need = max(need, room[0]) if out else 0
        breaks = gap.count("\n")
        if breaks < need:
            gap = "\n" * need
        elif breaks > 2 and (need or dropped):
            gap = "\n\n"
        if dropped and not gap and out and not out[-1].endswith(">") and not text.startswith("<") and sort != "put":
            gap = " "
        elif dropped and out and (_FIRST.fullmatch(out[-1]) or _LAST.match(text)):
            gap = ""
        out.append(_BLANK.sub("\n", gap) if cell else gap)
        gap, need, dropped = "", room[1] if not cell else room[1] == 1, False
        if mark:
            text = f"<{'/' * mark[0]}{mark[1]}>" if mark != (False, "table") else "<table border=1>"
        chart |= sort in ("table", "rows")
        out.append(text)
        if text.lower().startswith("<figure"):
            figure, chart = len(out) - 1 if mark else -1, False
        elif text.lower().startswith("</figure"):
            if figure is not None and figure >= 0:
                out[figure] = f'<figure data-type="{"chart" if chart else "other"}">'
            figure = None
    return "".join(out) + gap


def _mended(text, store=(), cell=False):
    return _written(_way(_tokens(text, store), cell), cell)


_INNER = {n: re.compile(rf"<{n}(?=[\s>])[^<>]*>([^<]*(?:<(?!/?{n}[\s>])[^<]*)*)</{n}>", re.I) for n in ("figure", "table")}
_CHILD = re.compile(r"\s*(?:<(picture_text|picture_description|figcaption)>(.*?)</\1>|(\ue004)\d+\ue005)", re.I | re.S)
_CAPTION = re.compile(r"\s*<caption\b[^<>]*>(.*?)</caption>", re.I | re.S)


def _plain(text):
    return bool(text.strip()) and not _EVENT.search(_BOX.sub("", text))


def _sound_figure(body):
    order, last = "", 0
    while m := _CHILD.match(body, last):
        if m[1] and (not _plain(m[2]) or _lettering(m[1].lower(), m[2])):
            return False
        order, last = order + (m[1][8].lower() if m[1] and m[1][0] in "pP" else "c" if m[1] else "b"), m.end()
    return bool(order) and not body[last:].strip() and bool(re.fullmatch("c?[tb]*d?c?", order)) and order.count("c") < 2


def _sound_rows(body):
    row, cell, part, last, found = False, "", "", 0, False
    for m in _EVENT.finditer(_BOX.sub(lambda b: "x" * len(b[0]), body)):
        end, name, words = bool(m["end"]), m["name"].lower(), body[last:m.start()].strip()
        if name not in _GRID or words and not cell:
            return False
        last = m.end()
        if name in ("td", "th"):
            if not row or cell != (name if end else ""):
                return False
            cell = "" if end else name
        elif cell or name[0] != "c" and end != (row if name == "tr" else part == name):
            return False
        elif name == "tr":
            row, found = not end, True
        elif name[0] != "c":
            if row or not end and part:
                return False
            part = "" if end else name
    return found and not (row or cell or part or body[last:].strip())


def _sound_table(body):
    m = _CAPTION.match(body)
    return (not m or _plain(m[1])) and _sound_rows(body[m.end():] if m else body)


def _stuck(m):
    before = m.string[:m.start()]
    if m.string.startswith(("<tr", "<td", "<th"), m.end()):
        return True
    return bool(before[-1:].strip("> \t\n")) and before.count("<figure") > before.count("</figure")


def _whole(text, store):
    def keep(m, pair, sound):
        if sound(m[1]):
            return m[0] if pair is _FIGURE and _stuck(m) else _keep(m[0], pair, store)
        return _apart(m, m[1]) if pair is _TABLE and _plain(m[1]) else m[0]

    old = None
    while text != old:
        old = text
        text = _INNER["figure"].sub(lambda m: keep(m, _FIGURE, _sound_figure), text)
        text = _INNER["table"].sub(lambda m: keep(m, _TABLE, _sound_table), text)
    return text


def _keep(text, pair, store):
    store.append(text)
    return f"{pair[0]}{len(store) - 1}{pair[1]}"


class _Run:
    def __init__(self):
        self.rows, self.row, self.cell = [], None, None
        self.torn, self.sure = set(), True

    def open(self, name, rest, words=""):
        if self.row is None:
            self.row, self.sure = [], False
        if self.cell and not self.cell[2].strip():
            self.row.append(None)
            rest = rest if rest.strip() else self.cell[1]
        elif self.cell:
            self.row.append(self.cell)
        self.cell = [name, rest, words]

    def close(self):
        if self.cell:
            self.row.append(self.cell)
            self.cell = None
        elif self.row:
            self.row.append(None)

    def end(self, whole=False):
        if self.cell and not (self.cell[1] + self.cell[2]).strip():
            self.cell = None
            self.row.append(None)
        elif self.cell:
            self.close()
        if self.row or whole and self.row is not None:
            if self.rows and not self.sure:
                self.torn.add(len(self.rows))
            self.rows.append(self.row)
            self.sure = whole
        self.row = None

    def write(self):
        def span(cell, which):
            return int(m[1]) if (m := which.search(cell[1])) else 1

        def width(row):
            return sum(span(c, _COLSPAN) for c in row if c)

        def lay(usual=None):
            rows, above, held = [], [], []
            for n, row in enumerate(self.rows):
                if usual and n in self.torn and above[-1] + width(rows[-1] + row) == usual:
                    rows[-1] = rows[-1] + row
                    continue
                if rows:
                    held = [(w, k - 1) for w, k in held if k > 1] + [(span(c, _COLSPAN), k - 1) for c in rows[-1] if c and (k := span(c, _ROWSPAN)) > 1]
                rows.append(row)
                above.append(sum(w for w, _ in held))
            return rows, above

        rows, above = lay()
        full = [None if None in r else width(r) + a for r, a in zip(rows, above)]
        whole = [w for n, w in enumerate(full) if w is not None and not {n, n + 1} & self.torn]
        usual = Counter(whole or [w for w in full if w is not None]).most_common(1)
        rows, above = lay(usual[0][0] if whole else None)
        for row, over in zip(rows, above):
            lack = usual[0][0] - over - width(row) if usual else 0
            for n, c in enumerate(row):
                if c is None and lack > 0:
                    row[n], lack = ["td", "", ""], lack - 1
        return "".join("<tr>" + "".join(f"<{c[0]}{c[1]}>{_in_cell(c[2])}</{c[0]}>" for c in row if c) + "</tr>" for row in rows)


def _in_cell(text):
    if not _MARK.search(text):
        return text
    held = _OF_PAGE.sub(" ", text)
    text = text if held == text else " ".join(held.split(" ")).strip()
    return _mended(text, cell=True) if _MARK.search(text) else text


def _rows(text, store):
    events = [m for m in _EVENT.finditer(text) if not m["name"].lower().startswith("checkbox")]
    names = [(bool(m["end"]), m["name"].lower()) for m in events]
    cells = {(True, "td"), (True, "th")}
    ahead, nxt = [0] * len(events), None
    for j in range(len(events) - 1, -1, -1):
        nxt = names[j] if names[j][1] in _GRID or names[j][1] == "table" else nxt
        ahead[j] = nxt
    out, pos, k = [], 0, 0
    while k < len(events):
        if names[k][1] not in _GRID:
            k += 1
            continue
        run, j, cur = _Run(), k, events[k].start()
        first = max(pos, events[k - 1].end() if k else 0, text.rfind("\n", 0, cur) + 1)
        start = cur
        if names[k][0] and text[first:cur].strip():
            start = cur = first
        stop = None
        while stop is None and j < len(events):
            m, (end, name) = events[j], names[j]
            part, grid = text[cur:m.start()], name in _GRID
            line, blank = part.find("\n"), bool(_BLANK.search(part))
            if run.cell is None and part.strip() and grid and line < 0:
                run.open("td", "")
            if run.cell is None:
                if part.strip() or not grid or blank and run.row is None:
                    stop = cur
                    break
            elif grid or (end, name) == (True, "table"):
                if blank and not end:
                    stop = cur + line
                    run.cell[2] += part[:line]
                    break
                run.cell[2] += part
                if not grid:
                    stop = m.start()
                    break
            elif name != "table" and ahead[j] in cells:
                run.cell[2] += part + m[0]
                cur, j = m.end(), j + 1
                continue
            else:
                stop = m.start() if line < 0 else cur + line
                run.cell[2] += text[cur:stop]
                break
            if name in ("td", "th"):
                run.close() if end else run.open(name, m["rest"])
            else:
                run.end(name == "tr" and end)
                if name == "tr" and not end:
                    run.row = []
            cur, j = m.end(), j + 1
        if stop is None:
            line = text.find("\n", cur) if run.cell else cur
            stop = len(text) if line < 0 else line
            if run.cell:
                run.cell[2] += text[cur:stop]
        run.end()
        while j < len(events) and events[j].start() < stop:
            j += 1
        j = max(j, k + 1)
        beside = (k and names[k - 1][1] in ("table", "caption") and not _BLANK.search(text, events[k - 1].end(), start)
                  or j < len(events) and names[j] == (True, "table") and not text[stop:events[j].start()].strip())
        filled = (True, "tr") in names[k:j] or any(c and c[2].strip() for row in run.rows for c in row)
        ahead_of = text[text.rfind("\n", 0, events[k].start()) + 1:events[k].start()]
        within = _EVENT.sub("", ahead_of).strip() and _WORDS_NEXT.match(text, stop)
        if run.rows and filled and (beside or not within and any(n[1] == "tr" for n in names[k:j])):
            out += [text[pos:start], _keep(run.write(), _ROWS, store)]
            pos = stop
        k = j
    rest = "".join(out) + text[pos:]

    def loose(m):
        if rest[m.start() - 1:m.start()] == rest[m.end():m.end() + 1] == " " and m[0].count("<") == 1:
            return _escaped(m[0])
        return _apart(m)
    return _LOOSE.sub(loose, rest)


_FENCE = re.compile(r" {0,3}(`{3,}|~{3,})([^`\n]*)\Z")
_FENCES = re.compile(r"^ {0,3}(?:```|~~~)", re.M)
_LANGUAGE = re.compile(r"(?:[a-z][a-z\d+#._-]*)?")
_NO_CODE = re.compile(r"<(/?)(?:figure|figcaption|picture_|page_|footnote)|^\s*<()table border=1><tr>", re.I)
_ANY = rf"</?(?:{'|'.join(('figure', 'table', *_LEAVES))})(?=[\s/>])"
IN_FORMULA = rf"(?:(?!\$\$|{_ANY}|</?t[rdh][\s>])[\s\S])"
_FORMULA = re.compile(rf"\$\$(?!\s*\$\$)(?:(?!\n[ \t]*\n){IN_FORMULA})+\$\$", re.I)
_LONG_FORMULA = re.compile(rf"(?m)^[ \t]*\$\$(?!\s*\$\$){IN_FORMULA}+\$\$[ \t]*$", re.I)
_NO_FORMULA = re.compile(r"\$\$[\s\\{}&]+\$\$")
_SET_APART = re.compile(r"(?m)^[ \t]*\$\$[ \t]*\n(?:(?!\$\$|\n[ \t]*\n)[\s\S])+?\n[ \t]*\$\$[ \t]*$")
_HALF = re.compile(rf"<(/?)((?:figure|table|header|footer|{'|'.join((*_LEAVES, *_GRID))}))(?![\w-])"
                   r"((?:[ \t]+(?:data-[\w-]*|[\w-]+(?==))(?:=(?:\"[^\"<>\n]*\"?|[^\s<>\"]*))?)*)(?=[^<>\n]*(?:<|\n|\Z))", re.I)
_CUT = re.compile(r"<(/?)((?:picture_[dt]|page_[hfn]|checkbox_[su]|figcap)[a-z_]*|(?:capti|footn)[a-z]*(?=[^<>]*</(?:caption|footnote)>))"
                  r"(?!\s[^<>\n]*>)(>?)")


def _left(mark, least=1):
    left = {v for n in range(1, len(mark)) for v in (mark[n:], mark[:n], mark[:n] + mark[n + 1:])} - {mark, mark.replace("/", "")}
    return "|".join(map(re.escape, sorted((v for v in left if len(v) >= least), key=len, reverse=True)))


_SPANS = r"(?:\s+(?:row|col)span=\"\d{1,2}\")"
_SAYS = r"(?:[^<>]|</?(?:br|su[bp])>)*"
_LEFT = [(re.compile(pattern, re.M), mark) for pattern, mark in (
    (rf"(?:(?<!<)(?<!</)br>|<br(?=[^\s<>/a-z]))(?={_SAYS}</t[dh]>)", "<br>"),
    *((rf"((?:<tr>|</t[dh]>)\s*)(?:{_left(f'<{n}')})?({_SPANS}+>)(?={_SAYS}</{n}>)", rf"\1<{n}\2") for n in ("td", "th")),
    *((rf"((?:<tr>|</t[dh]>)\s*)(?:{_left(f'<{n}>')})(?={_SAYS}</{n}>)", rf"\1<{n}>") for n in ("td", "th")),
    *((rf"(<{n}{_SPANS}*>{_SAYS}?)(?:{_left(f'</{n}>', 2)})(?=\s*(?:<t[dh][\s>]|</tr>))", rf"\1</{n}>") for n in ("td", "th")),
    (rf"((?:<table\b[^<>]*>|</tr>)\s*)(?:{_left('<tr>')})(?=\s*<t[dh][\s>])", r"\1<tr>"),
    (rf"(</t[dh]>\s*)(?:{_left('</tr>')})(?=\s*(?:<tr>|</table>))", r"\1</tr>"),
    (rf"^(?:{_left('<table border=1>')})(?=<tr>|<caption>)", "<table border=1>"),
    (rf"(</tr>\s*)(?:{_left('</table>')})$", r"\1</table>"),
    (rf"^(?:{_left('<figure')})[ \t]*(data-type=\"\w+\")>?[ \t]*$", r"<figure \1>"),
    (rf"^(?:{_left('</figure>', 4)})$", "</figure>"),
    *((rf"^(?:{_left(f'<{n}>', 4)})(?=[^<>]*</{n}>)", f"<{n}>") for n in _LEAVES),
    *((rf"(<{n}>[^<>]*?)\s*(?:{_left(f'</{n}>', 5)})(?=\s*(?:<|$))(?!\s*</{n}>)", rf"\1</{n}>") for n in _LEAVES))]
_SPAN = re.compile(r"(<t[dh]\s[^<>]*?)\b(?!colspan|rowspan)(?:(c)|r)[a-z]{3,7}(?==\"\d{1,2}\")")
_CELL = re.compile(r"((?:<tr>|</t[dh]>)\s*)<t(?=" + _SAYS + r"</t([dh])>)\2?(" + _SPANS + r"*)"
                   r"(?:\s+(row|col)(?:span(?:=(?:\"(\d{1,2})\"|\"?))?|spa|sp|s)?|\s+(?:co?|ro?))?")
_STUMP = re.compile(r"</([a-z_]*)(?=[<\d]|[^\W\da-z_])|<([a-z_]{3,})(?=<)", re.I)
_LONG = [n for n in _LEAVES if len(n) > 9]
_NEAR = re.compile(rf"<(/?)(?!(?:{'|'.join(_LEAVES)})[\s>])([a-z_][^<>\n]{{6,40}})>")
_JUNK = re.compile(r"<(figure|table)(?=[^\w\s<>/-])(?:&lt;[^<>\n]*?&gt;|[^\s<>]{1,9})(?=[ \t>])", re.I)
_KIND = re.compile(r"<figure\b(?!\s+data-type=\"\w+\"[\s>])[^<>]*?(?:data-type([^\s<>]*)|=\"(\w+)\")([^<>]*)>", re.I)
_NO_START = re.compile(rf"(?:(?<![<\w/-])|(?<!<)(?=/))/?(?:{'|'.join(n for n in _LEAVES if '_' in n)})>"
                       r"|(?:(?<=>)|(?<!<)(?=/))/?(?:table|t[rdh])>", re.I)
_TAIL = re.compile(r"(?:(?:(?<=\n)|(?<=>)|\A)<|</|<(?=[a-z_]{4})|(?<=\S)<(?=\Z))/?([a-z_]*)(?:[ \t]+[a-z-]*(?:=[^<>\n]*)?)?\Z", re.I)
_ACTIVE = re.compile(r"<(?:(?=\s*/?\s*(?:script|iframe|embed|object|style|svg|link|img|base|meta)\b|[^<>\n]+\s(?:on[a-z]+|src|href|style)\s*=)|[!?])[^<>]*>?", re.I)
_PLACEHOLDER = re.compile(r"""<img\s+src=["']?images/bbox_[^<>]*>""", re.I)
_TAG = re.compile(r"</?[a-z][\w:-]*(?:\s[^<>]*)?/?>", re.I)
_OWN = re.compile(r"</?(?:br|su[bp])\b", re.I)
_PLACE = re.compile(r"</?(?:figure|table|caption|header|footer|footnote)\s+(?!data-|border\b)[^<>=]*[^\s<>=/][^<>=]*>", re.I)
_KEPT = re.compile(r"""\s(?:(?:row|col)span|border|data-type|data-position)\s*=\s*(?:"[^"<>]*"|'[^'<>]*'|[^\s"'<>]+)""", re.I)
_INLINE = re.compile(r"\$(?!\s)[^$\n]+(?<!\s)\$(?!\d)")
_PAIRED = re.compile(rf"{_INLINE.pattern}|<(pre|code|small|mark|strong|em|del|ins|su[bp]|[bius]|textarea|title|select|xmp|noscript|template|plaintext)(?=[\s>])[^<>]*>",
                     re.I)
_NO_LESS = re.compile(rf"<(?=/?(?:pre|textarea|title|select|xmp|noscript|template|plaintext)(?=[\s>])[^<>]*>)|{_ACTIVE.pattern}", re.I)
_NO_TAG = re.compile(rf"{_INLINE.pattern}|<(?=/?[a-z])", re.I)
_SWALLOWED = re.compile(rf"(?<=>)[^<>]*<[^>]*(?=</(?:{'|'.join(('figure', *_LEAVES, *_GRID))})>)|(?<=>)[^<>]*<[^<>]*(?=</?(?:br|su[bp])>)", re.I)
_NOTHING = re.compile(r"(?:[`~$\s]|&nbsp;|<br\s*/?>)*", re.I)
_HOLLOW = re.compile(rf"(?<![ \t])[ \t]*<({'|'.join(_LEAVES)})\b[^<>]*>\s*</\1>(?:[ \t]*\n)?", re.I)
_BARE = re.compile(r"<figure\b[^<>]*>\s*</figure>\s*", re.I)
_BESIDE = re.compile("(</figure>|\ue006\\d+\ue007)[ \t]*(?=[^\\s])|(?<=[^\\s])[ \t]*(?=<figure\\b|\ue006\\d+\ue007)", re.I)
_BORDER = re.compile(rf"((?:\n[ \t]*\n\s*|{_ANY}[^<>]*>\s*)+)", re.I)
_OPENED = re.compile(r"<[^<>/][^<>]*>\s*\Z")
_FORMAL = re.compile(r"\\[A-Za-z]|[\^_={}]")
_SPOKEN = re.compile(r"[^\W\d_]{2}")
_CONTROL = re.compile("[\x00-\x08\x0e-\x1b\x7f\x80-\x84\x86-\x9f\u202a-\u202e\u2066-\u2069\ud800-\udfff\ufdd0-\ufdef\ufeff\ufffe\uffff]")
_LINE = re.compile("\r\n?|[\x0b\x0c\x1c-\x1f\x85\u2028\u2029]")
_UNSEEN = "\x0b\x0c\x1c-\x1f\x85\xad\u200b-\u200f\u2028\u2029\u2060-\u2064"
_SPLIT = re.compile(f"</?[a-z][^<>\n\r]{{0,99}}?[{_UNSEEN}][^<>\n\r]{{0,99}}>")


_RUN = re.compile(r"([^<>\n]{1,20}?|[<>\n])\1{200,}")


def clean(text):
    text = _CONTROL.sub("", _LINE.sub("\n", _SPLIT.sub(lambda m: re.sub(f"[{_UNSEEN}]", "", m[0]), text)))
    return _RUN.sub(lambda m: m[1] * 200, text)


def _code(text, store):
    if "```" not in text and "~~~" not in text:
        return text
    lines, out, n = re.sub(r"(</(?:figure|table)>)[ \t]*(?=```|~~~)", r"\1\n\n", text).split("\n"), [], 0
    fences = [(k, m[1], m[2].strip()) for k, line in enumerate(lines) if (m := _FENCE.match(line))]
    marks, i = [k for k, line in enumerate(lines) if _NO_CODE.search(line)], 0
    while i < len(fences):
        k, fence, language = fences[i]
        i += 1
        out += lines[n:k]
        n = k + 1
        words = not _LANGUAGE.fullmatch(language)
        after = fences[i] if i < len(fences) else (len(lines), "", "")
        end, stop = after[1].startswith(fence) and not after[2], after[0]
        at = bisect_right(marks, k)
        if at < len(marks) and marks[at] < stop:
            if _NO_CODE.search(lines[marks[at]])[1]:
                out += [language] * words
                continue
            stop = stop if end else marks[at]
        while not end and stop > n and not lines[stop - 1].strip():
            stop -= 1
        if end or language and not words and stop > n:
            inside = [language] * words + lines[n:stop]
            if any(v.strip() for v in inside):
                out.append(_keep("\n".join([fence if words else lines[k], *inside, lines[stop] if end else fence]), "\ue000\ue001", store))
            n, i = stop + end, i + end
        elif words:
            out.append(language)
    return "\n".join(out + lines[n:])


def uncoded(text):
    while _FENCES.search(text):
        store = []
        bare = _code(text, store)
        bare = re.sub("\ue000(\\d+)\ue001", lambda m: re.sub("<(?=[!?/a-z])", "&lt;", store[int(m[1])].split("\n", 1)[1].rpartition("\n")[0], flags=re.I), bare)
        if bare == text:
            break
        text = bare
    return text


def _calm(formula):
    return _NO_LESS.sub(lambda m: "\\lt " + m[0][1:].lstrip(), formula)


def _unmarked(m):
    if not _EVENT.search(m[0]):
        return m[0]
    bare = [_EVENT.sub(_apart, line) for line in m[0].split("\n")]
    return "\n".join(bare) if all(v.strip() for v in bare) and _FORMAL.search("\n".join(bare)) else m[0]


def _formulas(text, store):
    if "$$" not in text:
        return text
    text = _SET_APART.sub(_unmarked, text)
    for rx in (_FORMULA, _LONG_FORMULA):
        text = rx.sub(lambda m: "" if _NO_FORMULA.fullmatch(m[0].strip()) else _keep(_calm(m[0]), "\ue002\ue003", store), text)
    return text


def _ended(text):
    if "$$" not in text:
        return text
    parts = _BORDER.split(text)
    for n in range(0, len(parts), 2):
        block = parts[n].rstrip()
        lines = block.split("\n")
        at = next((k for k, line in enumerate(lines) if line.strip().startswith("$$") or line.endswith("$$")), None)
        if at is None:
            continue
        line = lines[at].strip()
        if _NOTHING.fullmatch(_PACKED.sub("", block)):
            lines = [v for v in (v.replace("$$", "") for v in lines) if v.strip()]
        elif block.count("$$") != 1:
            continue
        else:
            worded = [k for k, v in enumerate(lines) if k != at and (_PACKED.search(v) or _SPOKEN.search(v) and not _FORMAL.search(v))]
            top, end = max([k + 1 for k in worded if k < at], default=0), min([k for k in worded if k > at], default=len(lines))
            if line == "$$":
                lines[at:at + 1] = [] if end - top == 1 else ["$$"]
                if end - top > 1:
                    lines.insert(end if end > at + 1 else top, "$$")
            elif not _FORMAL.search("\n".join(lines[at:end] if line.startswith("$$") else lines[top:at + 1])):
                if not line.startswith("$$") or n and _OPENED.search(parts[n - 1]):
                    continue
                lines[at] = lines[at].replace("$$", r"\$\$", 1)
            elif line.startswith("$$"):
                lines[end - 1] += "$$"
            else:
                lines[top] = "$$" + lines[top].lstrip()
        written = _NO_FORMULA.sub("", "\n".join(lines))
        parts[n] = written + parts[n][len(block):] if written.strip() else ""
    return "".join(parts)


def _halves(text):
    def whole(m):
        name = max(_LEAVES, key=lambda n: len(commonprefix((n, m[2]))))
        return f"<{m[1]}{name}>" + ("" if m[3] else m[2][len(commonprefix((name, m[2]))):])

    def near(m):
        letters = re.sub("&lt;.*?&gt;|[^a-z_]", "", m[2])
        name = get_close_matches(letters, _LONG, 1, 0.8 if letters == m[2] else 0.9) if letters == m[2] or "_" in letters else ()
        return f"<{m[1]}{name[0]}>" if name else m[0]

    def ended(m):
        if m.end() < len(text) and text[m.end():m.end() + 9].strip(" \t")[:1] not in ("<", "\n", "") and text[m.start() - 1:m.start()] not in (">", "\n", ""):
            return m[0]
        rest = "".join(_KEPT.findall(m[3])) if m[3].count('"') % 2 == 0 else m[3] + '"'
        return f"<{m[1]}{m[2]}{rest}>"

    def kind(m):
        name = m[2] or re.sub("&lt;.*?&gt;|[^a-z_]", "", m[1].lower().rpartition("data-type")[2])
        return f'<figure data-type="{name}"{"".join(_KEPT.findall(m[3]))}>' if name else m[0]

    def cell(m):
        return f"{m[1]}<t{m[2]}{m[3]}" + f' {m[4]}span="{m[5]}"' * bool(m[5]) + ">"

    def span(m):
        return f'{m[1]}{"colspan" if m[2] else "rowspan"}'
    text = _CELL.sub(cell, _SPAN.sub(span, text))
    for left, mark in _LEFT:
        text = left.sub(mark, text)
    text = _KIND.sub(kind, _JUNK.sub(r"<\1", _NO_START.sub(lambda m: "<" + m[0], text)))
    m = _TAIL.search(text)
    names = ("figure", "table", *_OLD, *_LEAVES, *_GRID)
    if m and any(n.startswith(m[1].lower()) for n in names):
        text = text[:m.start()].rstrip()
    text = _HALF.sub(ended, _CUT.sub(whole, _NEAR.sub(near, text)))
    return _STUMP.sub(lambda m: _apart(m) if any(n.startswith((m[1] or m[2] or "").lower()) for n in names) else m[0], text)


def _printed(text):
    if "<" not in text:
        return text

    def tag(m):
        known = _EVENT.match(m[0])
        return m[0] if _OWN.match(m[0]) else f"<{known['end']}{known['name']}{''.join(_KEPT.findall(known['rest']))}>" if known else _escaped(m[0])
    text = _PLACE.sub(lambda m: _escaped(m[0]), _INLINE.sub(lambda m: _calm(m[0]), text))
    if _ACTIVE.search(text):
        text = _TAG.sub(tag, _ACTIVE.sub(tag, text))
    ends = {}

    def lone(m):
        if not m[1]:
            return m[0]
        name = m[1].lower()
        if name not in ends:
            ends[name] = [e.start() for e in re.finditer(rf"</{name}\s*>", text, re.I)][::-1]
        while ends[name] and ends[name][-1] < m.end():
            ends[name].pop()
        if not ends[name]:
            return _escaped(m[0])
        ends[name].pop()
        return m[0]
    return _PAIRED.sub(lone, text)


def _single(text):
    out, last, depth, start = [], 0, 0, 0
    for m in _MARK.finditer(text) if text.lower().count("<figure") > 1 else ():
        if m["name"].lower() != "figure":
            continue
        depth += -1 if m["end"] else 1
        if not m["end"] and depth == 2:
            start = m.start()
        elif m["end"] and depth == 1:
            inner = re.sub(r"(?s)<picture_description>.*?</picture_description>", "", text[start:m.end()])
            inner = re.sub(r"</?(?:figure|figcaption|picture_text)\b[^<>]*>", " ", inner).strip()
            out += [text[last:start], " " * bool(inner and text[start - 1].strip(">")), inner, " " * bool(inner and text[m.end():m.end() + 1].strip("<"))]
            last = m.end()
    return "".join(out) + text[last:]


def _shown(text):
    return _SWALLOWED.sub(lambda m: _NO_TAG.sub(lambda t: "&lt;" if t[0] == "<" else t[0], m[0]), text)


def _emptied(m):
    return "\n" if m[0].endswith("\n") and m.string[m.start() - 1:m.start()].strip() else _apart(m)


def _unpacked(text, store, sort=_PACKED):
    while sort.search(text):
        text = sort.sub(lambda m: store[int(m[1])], text)
    return text


def _wordless(text):
    return bool(_ACTIVE.search(text)) and not re.search(r"\w", _TAG.sub("", text))


def inert(text):
    text = _PLACEHOLDER.sub("", text)
    if not _ACTIVE.search(text) or _wordless(text):
        return text
    store = []
    return _unpacked(_printed(_formulas(_code(PRIVATE.sub("", text), store), store)), store)


class Active:
    @staticmethod
    def search(text):
        return _ACTIVE.search(text) and _ACTIVE.search(_code(PRIVATE.sub("", text), []))


def type_guessed(reading, repaired):
    return "data-type=" in repaired and "data-type=" not in reading


def cut_off(text):
    text = text.rstrip()
    if tail := _TAIL.search(text):
        name = tail[1].lower()
        return not tail[0].startswith("</") or any(n.startswith(name) for n in _GRID)
    last = None
    for last in _EVENT.finditer(text):
        pass
    return last is not None and (not last["end"] or last["name"].lower() in _GRID)


def restore(text):
    if _NOTHING.fullmatch(text):
        return ""
    if _wordless(text):
        return None
    store = []
    packed = _ended(_halves(_printed(_formulas(_code(PRIVATE.sub("", text), store), store))))
    packed = _rows(_whole(packed, store), store)
    if len(_MARK.findall(packed)) > _MOST:
        return None
    if _MARK.search(packed) or _ROWS[0] in packed:
        packed = _BARE.sub("", _HOLLOW.sub(_emptied, _mended(packed, store)))
    packed = _BESIDE.sub(lambda m: (m[1] or "") + "\n\n", packed)
    packed = _code(_shown(_unpacked(packed, store, _PART)), store)
    return _single(_unpacked(packed, store))
