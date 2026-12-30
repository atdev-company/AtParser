"""Handles one header over records that are split into sections."""
import re
from bisect import bisect_left

from .sheetjoin import _END, _MARK, _META, _NUM, _NUMBERED, _PERIOD, _URL, _VOID, Blocks, _between, is_note

GAP = 2
MANY = 4000
_DATED = re.compile(r"^(?:19|20)\d{2}(?:[-./]\d{1,2}){0,2}\.?" + _MARK + "$")


def _tone(v):
    s = str(v[0]).strip()
    if not s or _VOID.match(s):
        return None
    if v[1] == "e":
        return "v"
    if v[1] == "d" or _DATED.match(s) and (v[1] != "n" or s.isdigit()):
        return "y" if v[1] == "n" else "l"
    return "v" if v[1] == "n" or _NUM.match(s) and not (v[1] == "s" and _PERIOD.match(s) and "/" in s) else "l"


def _counted(s):
    if len(s) < 3 or not all(x.isdigit() and len(x) < 4 for x in s) or int(s[0]) > 1:
        return False
    n = [int(x) for x in s]
    return n[1] == n[0] + 1 and n[2] == n[1] + 1 and all(b == a + 1 or b == n[0] and a >= n[2] for a, b in zip(n, n[1:]))


def _tones(cells, r, cols):
    t = {c: _tone(cells[(r, c)]) for c in cols}
    n = [c for c in cols if t[c] == "v"]
    if _counted([str(cells[(r, c)][0]).strip() for c in n]):
        t.update({c: "l" for c in n})
    return t


def _words(t):
    return "v" not in t.values() and sum(1 for x in t.values() if x) > 0.8 * len(t)


class Shape:
    def __init__(self, X):
        rows = [r for r in X.rows if X.filled[r]]
        tone = {r: _tones(X.cells, r, X.filled[r]) for r in rows}
        full = [r for r in rows if len(tone[r]) >= 2]
        self.head, self.lines, self.recs, self.val, self.named = [], [], [], set(), set()
        for i in range(min(6, len(full))):
            if not _words(tone[full[i]]):
                continue
            j = i + 1
            while j < len(full) and j - i < 4 and _words(tone[full[j]]):
                j += 1
            named = {c for r in full[i:j] for c in tone[r]}
            val = self._figures(tone, full[j:])
            if len(val) >= 2 and len(val & named) >= 0.8 * len(val):
                self.head, self.recs, self.val, self.named = full[i:j], full[j:], val, named
                break
        if not self.head:
            k = next((k for k, r in enumerate(full) if not _words(tone[r])), len(full))
            self.recs = full[k:]
            self.lines = [r for r in rows if not self.recs or r < self.recs[0]]
            self.val = self._figures(tone, self.recs)
            self.named = {c for r in full[:k] for c in tone[r]}
        self.cols = {c for r in self.recs for c in tone[r]}
        self.years = {c for c in self.cols if {tone[r].get(c) for r in self.recs} <= {"y", None}} - self.val

    @staticmethod
    def _figures(tone, recs):
        n = {}
        for r in recs:
            for c, k in tone[r].items():
                n.setdefault(c, []).append(k)
        return {c for c, t in n.items() if t.count("l") + (0 if "v" in t else t.count("y")) <= 0.1 * len(t)}

    def headed(self):
        return bool(self.head)

    def headless(self, val=()):
        v = self.val | self.years & set(val)
        return bool(not self.head and self.recs and self.val and len(v) >= 2 and len(self.lines) <= 3 and len(self.val & self.named) < 0.5 * len(self.val))


def _section(t):
    t = t.strip()
    return _between(t) or 0 < len(t) <= 120 and not (is_note(t) or _URL.search(t) or _NUMBERED.match(t) or len(t) >= 40 and _END.search(t))


def _hull(bs):
    return [min(b[0] for b in bs), min(b[1] for b in bs), max(b[2] for b in bs), max(b[3] for b in bs)]


class _Sheet:
    def __init__(self, boxes, occupied, cells, bold, at, merges):
        self.boxes, self.cells, self.at, self.shapes = sorted(list(b) for b in boxes), cells, Blocks(occupied, cells, bold) if at is None else at, {}
        self.wide = {(m[0], m[1]): m[3] for m in merges if m[3] > m[1]}

    def shape(self, b):
        k = tuple(b)
        if k not in self.shapes:
            self.shapes[k] = Shape(self.at(b, True))
        return self.shapes[k]

    def texts(self, bs):
        return {p: str(self.cells[p][0]).strip() for b in bs for r in range(b[0], b[2] + 1) for c in range(b[1], b[3] + 1)
                if (p := (r, c)) in self.cells and str(self.cells[p][0]).strip()}

    def line(self, bs):
        if _hull(bs)[2] - _hull(bs)[0] > 3:
            return None
        t = self.texts(bs)
        return t if 1 <= len(t) <= 3 and len({r for r, _ in t}) == len(t) and len({c for _, c in t}) == 1 else None

    def next_to(self, row, c0, c1, up):
        def near(b):
            return b[1] <= c1 and b[3] >= c0 or b[3] == b[1] == c0 - 1 and b[2] - b[0] <= 3
        first = lambda r: bisect_left(self.boxes, [r])  # noqa: E731
        if up:
            pool = self.boxes[:first(row)]
            a = max((b for b in pool if row - 1 - GAP <= b[2] < row and near(b)), key=lambda b: b[2], default=None)
        else:
            pool = self.boxes[first(row + 1):]
            a = next((b for b in self.boxes[first(row + 1):first(row + GAP + 2)] if near(b)), None)
        if a is None:
            return []
        got, lo, hi = [a], a[0], a[2]
        while len(got) <= 60:
            more = [b for b in (pool[:bisect_left(pool, [hi + 1])]) if b[2] >= lo and (not up or b[2] < row) and b not in got and near(b)]
            if not more:
                return got
            got += more
            lo, hi = min(b[0] for b in got), max(b[2] for b in got)
        return []

    def heading(self, bs, S):
        h = _hull(bs)
        if h[2] - h[0] > 7:
            return False
        t = self.texts(bs)
        rows = {}
        for (r, c) in t:
            rows.setdefault(r, set()).add(c)
        wide = [r for r in sorted(rows) if len(rows[r]) >= 2]
        if not wide or len(wide) > 4 or any("v" in _tones(self.cells, r, sorted(rows[r])).values() for r in rows) or all(_META.match(x) for x in t.values()):
            return False
        over, names = {c for r in rows if r >= wide[0] for c in rows[r]}, {c for c in S.cols if c < min(S.val)}
        right = {c for c in S.cols if c >= min(S.val)}
        same = S.cols <= over and min(over) == min(S.cols) and max(over) == max(S.cols)
        return len(over & S.val) >= max(2, 0.8 * len(S.val)) and len(over & right) >= 0.75 * len(right) and (len(over & S.cols) >= 0.6 * len(over) or same) and \
            sum(1 for r in wide if rows[r] & names and len(rows[r] & S.val) >= 0.6 * len(S.val)) <= 1

    def groups(self, bs, S):
        t = self.texts(bs)
        return len({r for r, _ in t}) == 1 and all(p in self.wide and p[1] in S.val and self.wide[p] <= max(S.val) and _tone(self.cells[p]) in ("l", "y") for p in t)

    def under_header(self):
        for b in list(self.boxes):
            if b not in self.boxes or not self.shape(b).headless():
                continue
            S, row, part, lines = self.shape(b), b[0], [b], 0
            while lines <= 3:
                bs = self.next_to(row, b[1], b[3], True)
                t = self.line(bs) if bs else None
                if t and len(part) == 1 + lines and not self.groups(bs, S) and all(_section(x) for x in t.values()):
                    part, row, lines = part + bs, _hull(bs)[0], lines + 1
                    continue
                if bs and self.heading(bs, S):
                    part = part + bs
                    while True:
                        up = self.next_to(_hull(part)[0], b[1], b[3], True)
                        if not up or not self.groups(up, S):
                            break
                        part = part + up
                    self._put(part)
                break

    def _put(self, part):
        b = max(part, key=lambda b: b[2])
        X = self.at(b, True)
        rows = [r for r in X.rows if X.filled[r]]
        k = len(rows)
        while k > 1 and len(X.filled[rows[k - 1]]) == 1 and (is_note(X.text(rows[k - 1])[0]) or len(X.text(rows[k - 1])[0]) >= 40):
            k -= 1
        used = {c for r in rows[:k] for c in X.filled[r]}
        cut = []
        if k < len(rows) and used and (max(used) < b[3] or min(used) > b[1]):
            cut = [[rows[k], b[1], b[2], b[3]]]
            part = [p for p in part if p is not b] + [[b[0], min(used), rows[k - 1], max(used)]]
        h = _hull(part)
        rest = [x for x in self.boxes if x not in part and x != b]
        if any(x[0] <= h[2] and x[2] >= h[0] and x[1] <= h[3] and x[3] >= h[1] for x in rest + cut):
            return None
        self.boxes = sorted(rest + [h] + cut)
        return h

    def carries_on(self, b, val, cols):
        S = self.shape(b)
        if not S.headless(val):
            return False
        X, same = self.at(b, True), S.cols & val
        return all(_section(x) for r in S.lines for x in X.text(r)) and len(same) >= max(2, 0.6 * len(val)) and len(S.cols - cols) <= 0.34 * len(S.cols) \
            and all(min(cols) <= c <= max(cols) for c in S.cols - cols) and len(S.val - val) <= 0.2 * len(S.val) and len(same - S.val - S.years) <= 0.1 * len(same) and min(S.cols) <= min(val)

    def sections(self):
        for a in list(self.boxes):
            if a not in self.boxes or not self.shape(a).headed():
                continue
            top = self.shape(a)
            val, cols, last, more = set(top.val), top.cols | top.named, a, True
            while more:
                more, row, part = False, a[2], [a]
                X = self.at(last, True)
                e = next((r for r in reversed(X.rows) if X.filled[r]), None)
                if e is not None and len(X.filled[e]) == 1 and is_note(X.text(e)[0]):
                    break
                for _ in range(4):
                    bs = self.next_to(row, a[1], a[3], False)
                    t = self.line(bs) if bs else None
                    if t and all(_section(x) for x in t.values()):
                        part, row = part + bs, _hull(bs)[2]
                        continue
                    if len(bs) == 1 and not t and self.carries_on(bs[0], val, cols):
                        h = self._put(part + bs)
                        if h:
                            a, last, more = h, bs[0], True
                    break


def join_headers(boxes, occupied, cells, bold, at=None, merges=()):
    s = _Sheet(boxes, occupied, cells, bold, at, merges)
    s.under_header()
    return s.boxes


def join_sections(boxes, occupied, cells, bold, at=None, merges=()):
    s = _Sheet(boxes, occupied, cells, bold, at, merges)
    s.under_header()
    s.sections()
    return s.boxes


def ends(r, last, cols, cells, merges, bordered):
    f = [c for c in cols if (r, c) in cells]
    if len(f) != 2 or len(cols) < 4 or f[0] != cols[0] or merges.get((r, f[1]), (r, f[1]))[1] < cols[-1] or any(_tone(cells[(r, c)]) != "l" or _DATED.match(cells[(r, c)][0].strip()) for c in f):
        return None
    if sum(1 for c in cols if (r, c) in bordered) >= 0.8 * len(cols):
        return None
    S = Shape(_Grid(range(r + 1, min(last, r + 60) + 1), cols, cells))
    named = {c for q in S.head for c in cols if (q, c) in cells}
    if not S.head or S.head[0] > r + 2 or not {f[0], cols[-1]} <= named or len(cells[(r, f[0])][0]) + len(cells[(r, f[1])][0]) > 240:
        return None
    return " ".join(cells[(r, c)][0].strip() for c in f)


def opens_groups(r, last, cols, cells, bold, merges):
    f = [c for c in cols if (r, c) in cells]
    if len(f) != 1 or not _group(cells[(r, f[0])]):
        return False
    look = lambda q: (bool(bold.get((q, f[0]))), merges.get((q, f[0]), (q, f[0]))[1])  # noqa: E731
    recs, more = 0, False
    for q in range(r + 1, last + 1):
        x = [c for c in cols if (q, c) in cells]
        if len(x) >= 2:
            if more:
                return True
            if not recs and len(x) > 2 and _words(_tones(cells, q, x)):
                return False
            recs += 1
        elif x:
            if not recs or x == f and is_note(str(cells[(q, x[0])][0])):
                return False
            more = x == f and look(q) == look(r) and _group(cells[(q, x[0])])
    return False


def _group(v):
    t = str(v[0]).strip()
    return _tone(v) == "l" and v[1] != "d" and len(t) <= 80 and not t.endswith((".", "!", "?", "。")) and "\n" not in t and _section(t) and not _DATED.match(t) and not _NUMBERED.match(t + " x")


def join_sparse(boxes, occupied, cells):
    top = {}
    for b in boxes:
        top.setdefault(b[0], []).append(b)
    for a in sorted(boxes):
        if a[3] - a[1] < 4 or a[2] - a[0] > 3:
            continue
        b = next((b for b in top.get(a[2] + 1, ()) if b[1] == a[1] and b[3] <= a[3] and b[2] - b[0] >= 4), None)
        if b is None or b not in boxes or a not in boxes:
            continue
        span = [(r, c) for r in range(a[0], a[2] + 1) for c in range(a[1], a[3] + 1)]
        if any(_tone(cells[p]) == "v" for p in span if p in cells) or len({c for r, c in span if (r, c) in occupied}) <= a[3] - a[1]:
            continue
        part = [x for x in boxes if x[0] <= b[2] and x[2] >= a[0] and x[1] <= a[3] and x[3] >= a[1]]
        h = _hull(part)
        if h[1] == a[1] and h[3] == a[3]:
            boxes = [x for x in boxes if x not in part] + [h]
    return boxes


def records_from(filled):
    n = [x for x in filled if x]
    return len(n) >= 2 and sum(1 for x in n if x > 1) >= 0.6 * len(n)


class _Grid:
    def __init__(self, rows, cols, cells):
        self.rows, self.cells = rows, cells
        self.filled = {r: [c for c in cols if (r, c) in cells and str(cells[(r, c)][0]).strip()] for r in rows}


def header_rows(rows, cols, cells, wide=()):
    X = _Grid(rows[:200], cols, cells)
    S = Shape(X)
    if not S.head:
        return 0
    k, n = rows.index(S.head[0]), rows.index(S.head[-1]) + 1
    for i, (r, q) in enumerate(zip(rows[:n], rows[1:n])):
        f, below = X.filled[r], X.filled[q]
        if i < k and (not any((r, c) in wide for c in f) or "v" in _tones(cells, r, f).values()) or cols[0] in below and any((r, c) not in wide and c in below for c in f):
            return 0
    return n


_BLANKS = re.compile(r"\A(?:[ \t\u3000]*\n)+|(?:\n[ \t\u3000]*)+\Z")


def tidy(cells):
    new = {k: (_BLANKS.sub("", v[0]), *v[1:]) for k, v in cells.items() if "\n" in v[0] and (v[0][0] in "\n \t\u3000" or v[0][-1] in "\n \t\u3000")}
    return {**cells, **new} if new else cells


_ITEM = re.compile(r"\(?(?:\d{1,2}|[a-z]|[ivx]{1,5})[.)]\Z", re.I)
_LETTERS = re.compile(r"[^\W\d_]{3}")


def numbered_lines(out):
    row = {}
    for i, b in enumerate(out):
        if b.get("t") == "p" and b.get("row0") is not None and not b.get("sheet_card"):
            row.setdefault(b["row0"], []).append(i)
    pairs = [(v[0], v[1], (out[v[0]].get("text") or "").strip()) for v in row.values() if len(v) == 2 and v[1] == v[0] + 1 and _LETTERS.search(out[v[1]].get("text") or "")]
    bare = [int(t) for _, _, t in pairs if t.isdigit() and len(t) < 3]
    counts = len(bare) > 1 and bare[0] < 2 and all(b == a + 1 for a, b in zip(bare, bare[1:]))
    gone = set()
    for i, j, t in pairs:
        if _ITEM.match(t) or counts and t.isdigit() and len(t) < 3:
            out[j]["text"] = t + " " + out[j]["text"].strip()
            gone.add(i)
    if gone:
        out[:] = [b for i, b in enumerate(out) if i not in gone]


def figures_stay(out):
    for b in out:
        if b.get("t") == "p" and _NUM.match(b.get("text") or "") and (b.get("text") or "").strip()[:1] in "-+–—−":
            b["plain_line"] = True
