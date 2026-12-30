"""Decides whether a block after a blank row continues the table above it."""
import re
from functools import lru_cache

from ..structure import hconv

_MARK = r"(?:[⁰¹²³⁴-⁹][⁰¹²³⁴-⁹⁺⁻,; ]*)?"
_NUM = re.compile(r"^[\s(△▲▼+-]*[-+−]?[$₩€£¥￥]?\s*[\d.,]+\s*(?:%|원|명|건|개|천원|백만원|억원)?[%)]{0,2}\s*" + _MARK + "$")
_VOID = re.compile(r"^(?:[-–—]{1,3}|N/?A|n/?a|해당\s*없음|없음|미정|TBD|\.{1,3}|…|:|~|\*{1,3}|\[(?:[a-z]{1,2}|low|sss)\])" + _MARK + "$")
_TOTAL = re.compile(r"^\s*(?:합\s*계|총\s*계|총\s*합\s*계|누\s*계|계|소\s*계|(?:grand\s+|sub[- ]?)?totals?|sum|合\s*计|总\s*计|合\s*計|総\s*計)\s*[:：]?\s*$", re.I)
_SIGN = re.compile(r"^\s*(?:작성자?|검토자?|승인자?|결재|확인자?|담당자?|점검자|책임자|팀장|과장|부장|부서장|실장|국장|처장|본부장|원장|대표이사|대표|서명|날인|(?:prepared|checked|reviewed|approved|verified|signed|submitted)(?:\s+by)?|signature|approver|reviewer|inspector|supervisor)\s*[:：]?\s*$", re.I)
_NOTE = re.compile(r"^\s*(?:[※*†‡＊]|주\s*\d{0,2}\s*[):：]|\[주\d{0,2}\]|(?:Notes?|Sources?|출처|자료|비고|참고)\s*[:：.])", re.I)


def _kind(v):
    s = str(v[0]).strip()
    if not s or _VOID.match(s):
        return None
    if v[1] in ("n", "d") or _NUM.match(s):
        return "n"
    return "t"


_HOLD = re.compile(r"^(?:ok|tr|nil|n/?a|x|c|z|tbc|tbd|[-–—.…*:✓✔✗×]+|해당\s*없음|미정)$", re.I)
_CODE = re.compile(r"^(?!(?:FY|CY|AY)\d)(?=(?:\D*\d){4})(?=.*[A-Za-z])[A-Z0-9][A-Za-z0-9/_.:-]*$")
_PERIOD = re.compile(r"^(?:(?:FY|CY|AY)?\s*(?:19|20)\d{2}(?:\s*[-/–]\s*\d{2,4})?|\d{1,2}[-/.]\d{1,2}|(?:19|20)\d{2}[-./]\d{1,2}(?:[-./]\d{1,2})?)\.?" + _MARK + "$")


def _period(t, k):
    return bool(_PERIOD.match(t)) and not (k == "n" and re.match(r"\d{1,2}\.", t))


def is_word(t):
    t = t.strip()
    return bool(t) and not _HOLD.match(t) and not _CODE.match(t)


def value_row(cells):
    f = [(str(v[0]).strip(), v[1]) for v in cells if str(v[0]).strip()]
    if len(f) < 2:
        return False
    num = [t for t, k in f if k != "d" and not _period(t, k) and (k == "n" or _NUM.match(t))]
    if len(num) >= 3 and all(t.isdigit() for t in num) and all(int(x) < int(y) for x, y in zip(num, num[1:])):
        num = []
    n = len(num) + sum(1 for t, k in f if k == "s" and not _NUM.match(t) and not is_word(t))
    return n >= 1 and 2 * n >= len(f) - 1


def _yearish(vals):
    x = []
    for v in vals:
        s = str(v[0]).strip()
        if not s.isdigit():
            return False
        x.append(int(s))
    return len(x) >= 2 and all(b - a == 1 for a, b in zip(x, x[1:])) and (1900 <= x[0] <= 2100 or x[0] <= 1)


_BRIEF = 30


class Block:
    def __init__(self, b, occupied, cells, bold, rows=None, brief=False):
        r0, c0, r1, c1 = b
        if rows is not None:
            r0, r1 = rows[0], rows[-1]
        self.box, self.cells, self.bold = b, cells, bold
        span = range(r0, r1 + 1)
        if brief and r1 - r0 >= 2 * _BRIEF:
            span = [*range(r0, r0 + _BRIEF), *range(r1 - _BRIEF + 1, r1 + 1)]
        at = {r: [c for c in range(c0, c1 + 1) if (r, c) in occupied] for r in span}
        self.rows = [r for r in span if at[r]]
        self.cols = {c for cs in at.values() for c in cs}
        self.filled = {r: [c for c in at[r] if (r, c) in cells and str(cells[(r, c)][0]).strip()] for r in self.rows}

    def body(self):
        return [r for r in self.rows if len(self.filled[r]) >= 2]

    def text(self, r):
        return [str(self.cells[(r, c)][0]).strip() for c in self.filled[r]]

    def face(self, r):
        f = self.filled[r]
        return sum(1 for c in f if self.bold.get((r, c))) / len(f) if f else 0

    def kinds(self, r):
        f = self.filled[r]
        k = {c: _kind(self.cells[(r, c)]) for c in f}
        num = [c for c in f if k[c] == "n"]
        if len(num) >= 2 and _yearish([self.cells[(r, c)] for c in num]):
            k.update({c: "t" for c in num})
        return k


class Blocks(dict):
    def __init__(self, occupied, cells, bold):
        self.of = occupied, cells, bold

    def __call__(self, b, brief=False):
        k = (*b, brief)
        x = self.get(k)
        if x is None:
            x = self[k] = Block(list(b), *self.of, brief=brief)
        return x


def header_like(b, above=None):
    body = b.body()
    if not body:
        return None
    first = b.kinds(body[0])
    vote = 0
    if above is not None:
        ab = above.body()
        types = {}
        for r in ab[1:] or ab:
            for c, k in above.kinds(r).items():
                if k:
                    types.setdefault(c, []).append(k)
        for c, k in first.items():
            t = types.get(c)
            if k and t and t.count("n") * 2 > len(t):
                vote += 1 if k == "t" else -1
    if not vote and len(body) >= 2:
        below = {}
        for r in body[1:]:
            for c, k in b.kinds(r).items():
                if k:
                    below.setdefault(c, []).append(k)
        for c, k in first.items():
            t = below.get(c)
            if k and t and t.count("n") * 2 > len(t):
                vote += 1 if k == "t" else -1
    if vote:
        return vote > 0
    if above is not None and len(above.body()) >= 2:
        h, d = above.face(above.body()[0]), above.face(above.body()[1])
        if h > .8 and d < .5:
            return b.face(body[0]) > .8
    if len(body) >= 2 and b.face(body[0]) > .8 and b.face(body[1]) < .5:
        return True
    return None


def shifted(a, b):
    c = min(a.cols)
    body = a.body()
    return len(b.rows) > 1 and min(b.cols) > c and len(body) >= 2 and sum(1 for r in body if c in a.filled[r]) >= 0.9 * len(body)


def signs(texts):
    return len(texts) >= 2 and sum(1 for x in texts if _SIGN.match(x)) * 3 >= 2 * len(texts)


def _fields(b):
    first = [str(b.cells[(r, b.filled[r][0])][0]).strip() for r in b.rows if b.filled[r]]
    return len(first) >= 2 and sum(1 for x in first if x.endswith((":", "："))) * 4 >= 3 * len(first)


def continues(a, b, bordered=()):
    ab, bb = a.body(), b.body()
    if not ab or not bb:
        return False
    if bb[0] != b.rows[0] and not (len(bb) == 1 and len(b.rows) == 2 and b.cols == a.cols and len(b.filled[bb[0]]) == len(a.cols) >= 3):
        return False
    if len(a.filled[a.rows[-1]]) == 1:
        c = a.filled[a.rows[-1]][0]
        t = str(a.cells[(a.rows[-1], c)][0]).strip()
        if _NOTE.match(t) or (len(a.rows) > 1 and _kind(a.cells[(a.rows[-1], c)]) == "t" and len(t) >= 20):
            return False
    common = a.cols & b.cols
    if len(b.cols) < 2 or len(common) < 0.75 * len(b.cols):
        return False
    if len(common) < (0.6 if len(b.rows) > 1 else 0.3) * len(a.cols):
        return False
    if shifted(a, b):
        return False
    heads = [a.text(r) for r in ab[:3]]
    fb = b.text(bb[0])
    if signs(fb) and not signs(heads[0]):
        return False
    if _fields(b) and len(ab) >= 2 and len(a.filled[ab[0]]) >= 3 and not any(x.endswith((":", "：")) for x in a.text(ab[0])) and not _fields(a):
        return False
    if any(len(set(fb) & set(h)) >= max(2, 0.6 * len(set(fb))) and not any(_NUM.match(x) for x in set(fb) & set(h)) for h in heads[:1]):
        return False
    if bb[0] != b.rows[0]:
        return True
    h = header_like(b, a)
    if h is None:
        return min(a.cols) == min(b.cols) and len(common) >= 0.9 * len(a.cols | b.cols)
    return not h


def absorb(boxes, new=None):
    if new is not None and not any(x is not y and x[0] <= y[2] and y[0] <= x[2] and x[1] <= y[3] and y[1] <= x[3] for x in new for y in boxes):
        return boxes
    changed = True
    while changed:
        changed = False
        for i in range(len(boxes)):
            for j in range(i + 1, len(boxes)):
                a, b = boxes[i], boxes[j]
                if not (a[2] < b[0] or b[2] < a[0] or a[3] < b[1] or b[3] < a[1]):
                    boxes[i] = [min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3])]
                    del boxes[j]
                    changed = True
                    break
            if changed:
                break
    return boxes


def _heading(b):
    return len(b.rows) <= 8 and all(k != "n" for r in b.rows for k in b.kinds(r).values())


def _hull(bs):
    return [min(b[0] for b in bs), min(b[1] for b in bs), max(b[2] for b in bs), max(b[3] for b in bs)]


def merge_continued(boxes, occupied, cells, bold, at=None):
    ends, goes, at = {}, {}, Blocks(occupied, cells, bold) if at is None else at

    def last(b):
        k = tuple(b)
        if k not in ends:
            r = b[2]
            while r > b[0] and not any((r, c) in cells for c in range(b[1], b[3] + 1)):
                r -= 1
            ends[k] = r
        return ends[k]
    changed = True
    while changed and len(boxes) > 1:
        changed = False
        ups, lows = {}, {}
        for b in boxes:
            ups.setdefault(last(b) + 1, []).append(b)
            lows.setdefault(b[0] - 1, []).append(b)
        for g in sorted(lows):
            top, low = ups.get(g), lows[g]
            if not top:
                continue
            for w in sorted(top + low, key=lambda b: (b[1] - b[3], b[1])):
                if w[1] == w[3]:
                    break
                near = lambda bs: [b for b in bs if b[1] >= w[1] and b[3] <= w[3]]  # noqa: E731
                a, b = ([w], near(low)) if w in top else (near(top), [w])
                if not a or not b:
                    continue
                ha, hb = _hull(a), _hull(b)
                if ha[3] < hb[1] or hb[3] < ha[1]:
                    continue
                if len(a) > 1 and len({x[0] for x in a}) > 1 and not all(x[2] - x[0] < 9 and _heading(at(x)) for x in a) \
                        or len(b) > 1 and len({x[2] for x in b}) > 1:
                    continue
                k = (*ha, *hb)
                if k not in goes:
                    goes[k] = continues(at(ha, True), at(hb, True))
                if goes[k]:
                    rest = [x for x in boxes if x not in a and x not in b]
                    if any(x[0] <= h[2] and x[2] >= h[0] and x[1] <= h[3] and x[3] >= h[1] for x in rest for h in (ha, hb)):
                        continue
                    new = [_hull([ha, hb])]
                    for x in list(rest):
                        if x[0] != ha[0] or last(x) != last(ha) or min(abs(x[1] - ha[3]), abs(ha[1] - x[3])) > 3:
                            continue
                        y = next((y for y in rest if y[0] == hb[0] and y[2] == hb[2] and (y[1] >= x[1] and y[3] <= x[3] or y[1] <= x[1] and y[3] >= x[3])), None)
                        if y is None:
                            continue
                        X, Y = at(x, True), at(y, True)
                        lone = len(Y.filled[Y.rows[0]]) == 1 and _kind(cells[(Y.rows[0], Y.filled[Y.rows[0]][0])]) == "t"
                        if not lone and not header_like(Y, X):
                            new.append(_hull([x, y]))
                            rest = [z for z in rest if z is not x and z is not y]
                    boxes = absorb(rest + new, new)
                    changed = True
                    break
            if changed:
                break
    return boxes


def _ruled(b, bordered):
    pos = [(r, c) for r in b.body() for c in b.filled[r]]
    return len(pos) >= 4 and sum(1 for p in pos if p in bordered) * 2 >= len(pos)


def is_note(t):
    return bool(_NOTE.match(t))


def _signoff(b, occupied):
    c0 = min(b.cols)
    for n in (1, 2, 3):
        if len(b.rows) < n + 3:
            return None
        tail, body = b.rows[-n:], [r for r in b.rows[:-n] if len(b.filled[r]) >= 2]
        if any((r, c0) in occupied for r in tail) or len(body) < 3 or sum(1 for r in body if (r, c0) in occupied) < 0.9 * len(body):
            continue
        if signs(b.text(tail[0])) and (tail[0] - 1, c0) in occupied:
            return tail[0]
    return None


def _between(t):
    return bool(_BETWEEN.match(t) and not _SAY.match(t.strip(" ()[]（）［］")) or _UNITWORD.match(t))


def _alone(b, cells):
    span, one, more = range(b[1], b[3] + 1), False, 0
    for r in range(b[0], b[2] + 1):
        k = 0
        for c in span:
            if (r, c) in cells and str(cells[(r, c)][0]).strip():
                k += 1
                if k == 2:
                    break
        one, more = one or k == 1, more + (k == 2)
        if one and more >= 3:
            return True
    return any(signs([str(cells[(r, c)][0]).strip() for c in span if (r, c) in cells]) for r in range(max(b[0], b[2] - 2), b[2] + 1))


def split_stacked(boxes, occupied, cells, bold, bordered=(), memo=None):
    out, cut, memo = [], [], Blocks(occupied, cells, bold) if memo is None else memo
    for b in boxes:
        if not _alone(b, cells):
            out.append(list(b))
            continue
        cur, blk, was = list(b), memo(b), len(out)
        lone = [r for r in blk.rows if len(blk.filled[r]) == 1]
        c0, done, at = min(blk.cols, default=0), cur[0], {r: k for k, r in enumerate(blk.rows)}
        for r in lone:
            if r <= done or r >= cur[2] - 1:
                continue
            f = blk.filled[r]
            if f[0] != c0 or _kind(cells[(r, f[0])]) != "t" or is_note(str(cells[(r, f[0])][0])):
                continue
            if not _NUMBERED.match(str(cells[(r, f[0])][0])) and any((r, c) in bordered and (r, c) not in occupied for c in range(f[0] + 1, cur[3] + 1)):
                continue
            above = blk.rows[at[cur[0]] if cur[0] in at else 0:at[r]]
            if len(above) < 2 or len(blk.filled[above[-1]]) < 2 or next((k for k, q in enumerate(q for q in above if len(blk.filled[q]) >= 2) if k), None) is None:
                continue
            e = r + 1
            while e < cur[2] and len(blk.filled.get(e, ())) == 1:
                e += 1
            done = e - 1
            if len(blk.filled.get(e, ())) < 2 or e >= cur[2]:
                continue
            stop = next((q for q in range(e, cur[2] + 1) if len(blk.filled.get(q, ())) < 2), cur[2] + 1)
            up = Block([above[0], cur[1], above[-1], cur[3]], occupied, cells, bold, brief=True)
            dn = Block([e, cur[1], stop - 1, cur[3]], occupied, cells, bold, brief=True)
            if (r, f[0]) in bordered and _ruled(up, bordered) or not header_like(dn, up):
                continue
            if _heading(up) and not _heading(dn):
                continue
            out.append([cur[0], cur[1], r - 1, cur[3]])
            cur = [r, cur[1], cur[2], cur[3]]
        k = _signoff(memo(cur), occupied)
        if k:
            out.append([cur[0], cur[1], k - 1, cur[3]])
            cur = [k, cur[1], cur[2], cur[3]]
        if cur != list(b):
            cut += [*out[was:], cur]
        out.append(cur)
    for b in cut:
        cs = [c for (r, c) in occupied if b[0] <= r <= b[2] and b[1] <= c <= b[3]]
        if cs:
            b[1], b[3] = min(cs), max(cs)
    return out


_LABELLED = re.compile(r"\s*([^:：\n]{2,40}[:：])\s*\S")


def opens_series(r, last, cols, cells):
    f = [c for c in cols if (r, c) in cells]
    m = _LABELLED.match(str(cells[(r, f[0])][0])) if len(f) == 1 else None
    if not m or is_note(m[0]) or len(str(cells[(r, f[0])][0])) > 80:
        return False
    rec = False
    for q in range(r + 1, last + 1):
        x = [c for c in cols if (q, c) in cells]
        if len(x) >= 2:
            rec = True
        elif rec and x == f and str(cells[(q, f[0])][0]).strip().startswith(m[1]):
            return True
    return False


def section_row(rows, i, cols, occupied, cells, bold):
    if i < 1:
        return False
    c = next((c for c in cols if (rows[i], c) in cells), None)
    t = str(cells[(rows[i], c)][0]).strip()
    if "\n" in t or is_note(t) or t.endswith((".", "다", "요", "。", "!", "?")) and len(t) >= 25:
        return False
    box = [rows[0], cols[0], rows[-1], cols[-1]]
    after = [r for r in rows[i + 1:]]
    n = next((k for k, r in enumerate(after) if sum(1 for c in cols if (r, c) in cells) < 2), len(after))
    if not n or not any(sum(1 for c in cols if (r, c) in cells) >= 2 for r in rows[:i]):
        return False
    return not header_like(Block(box, occupied, cells, bold, after[:n], brief=True), Block(box, occupied, cells, bold, rows[:i], brief=True))


def _letters(v):
    s = str(v[0]).strip()
    return v[1] not in ("n", "d") and any(ch.isalpha() for ch in s) and not _VOID.match(s) and not _NUM.match(s)


def _dated(b, k):
    x, y = ([b.cells[(b.rows[i], c)] for c in b.filled[b.rows[i]]] if i < len(b.rows) else [] for i in (k, k + 1))
    return len(x) >= 2 and bool(y) and all(v[1] == "d" or _period(str(v[0]).strip(), v[1]) for v in x) and not all(v[1] == "d" for v in y)


def _value_rows(b):
    k = 0
    while k < len(b.rows) and k <= 8 and any(_letters(b.cells[(b.rows[k], c)]) for c in b.filled[b.rows[k]]):
        k += 1
    if k < 8 and _dated(b, k) and hconv(None, "sheetsection"):
        k += 1
    if k > 8:
        return None
    rows = [r for r in b.rows[k:] if b.filled[r]]
    named = sum(1 for r in rows if any(_letters(b.cells[(r, c)]) for c in b.filled[r]))
    num = sum(1 for r in rows if any(_kind(b.cells[(r, c)]) == "n" for c in b.filled[r]))
    return rows if rows and named <= 0.1 * len(rows) and num >= 0.5 * len(rows) else None


def _key_col(b):
    rows = [r for r in b.rows if b.filled[r]]
    if len(b.cols) < 2 or len(rows) < 3:
        return None
    c = min(b.cols)
    v = [b.cells[(r, c)] for r in rows if (r, c) in b.cells]
    t = [str(x[0]).strip() for x in v]
    if len(v) < 0.9 * len(rows) or len(set(t)) < len(t):
        return None
    if sum(1 for x in v if _kind(x) == "t") >= 0.25 * len(v):
        return c
    n = [int(x) for x in t[-min(len(t), 12):] if x.isdigit()]
    return c if len(n) >= 3 and all(y - x == 1 for x, y in zip(n, n[1:])) else None


def _names(b):
    rows = b.rows[1:]
    return bool(rows) and any(sum(1 for r in rows if (r, c) in b.cells and _letters(b.cells[(r, c)])) >= 0.7 * len(rows) for c in b.cols)


def merge_across(boxes, occupied, cells, bold, at=None, bordered=(), merges=()):
    boxes = [list(b) for b in boxes]
    wide = [b for b in boxes if b[3] - b[1] >= 9 and b[2] - b[0] >= 9]
    at = Blocks(occupied, cells, bold) if at is None else at

    def block(b):
        return at(b, True)
    todo = sorted(boxes, key=lambda b: (b[1], b[0]))
    named = {(r, m[1]) for m in merges if 0 < m[2] - m[0] < 5000 and (m[0], m[1]) in cells and _letters(cells[(m[0], m[1])]) for r in range(m[0] + 1, m[2] + 1)}

    def grid(b, v):
        gap, rows = range(b[3] + 1, v[1]), range(v[0], min(v[2], v[0] + 40) + 1)
        return len(gap) <= 30 and all(sum(1 for r in rows if (r, c) in bordered) >= 0.8 * len(rows) for c in gap)
    for v in todo:
        if v not in boxes:
            continue
        near = [b for b in boxes if b is not v and b[0] <= v[2] and b[2] >= v[0] and (1 <= v[1] - b[3] - 1 <= 4 or v[1] - b[3] > 5 and any(
            w[2] < min(b[0], v[0]) and w[1] <= b[1] and w[3] >= v[3] for w in wide) or bordered and v[1] - b[3] > 5 and grid(b, v))]
        if not near:
            continue
        rows = _value_rows(block(v))
        if not rows:
            continue
        own = _key_col(block(v)) is not None
        hold, use, key = 0, set(), [None if own else _key_col(block(b)) for b in near]
        for r in rows:
            for k, b in enumerate(near):
                if b[0] <= r <= b[2] and (any(_letters(cells[(r, c)]) for c in block(b).filled.get(r, ())) or key[k] is not None and (r, key[k]) in cells or named and any((r, c) in named for c in range(b[1], b[3] + 1))):
                    hold += 1
                    use.add(k)
                    break
        if hold < 0.8 * len(rows):
            continue
        part = [near[k] for k in sorted(use)]
        h = _hull(part + [v])
        if any(b is not v and b not in part and b[0] <= h[2] and b[2] >= h[0] and b[1] <= h[3] and b[3] >= h[1] and _own_table(block(b)) for b in boxes):
            continue
        boxes = absorb([b for b in boxes if b is not v and b not in part] + [h])
    return boxes


def _own_table(b):
    body = b.rows[1:]
    if len(b.cols) < 2 or len(body) < 2:
        return False
    for c in sorted(b.cols):
        v = [str(b.cells[(r, c)][0]).strip() for r in body if (r, c) in b.cells]
        lab = [x for x in v if sum(ch.isalpha() for ch in x) * 2 >= len(x)]
        if len(v) >= 0.9 * len(body) and len(lab) >= 0.9 * len(v) and len(set(v)) == len(v):
            return True
    return False


def _statement(A, B, rows):
    la, lb = A.filled[rows[-1]], B.filled[rows[-1]]
    if len(la) < 2 or len(lb) < 2 or not (_TOTAL.match(A.text(rows[-1])[0]) and _TOTAL.match(B.text(rows[-1])[0])):
        return False
    num = [[x for x in X.text(rows[-1])[1:] if _NUM.match(x)] for X in (A, B)]
    return bool(num[0] and num[1] and set(num[0]) & set(num[1]))


def _stands_over(A, r, b0, last, merges):
    down = {(m[0], m[1]) for m in merges if m[0] == r and m[2] >= b0}
    return bool(A.filled[r]) and all(_kind(A.cells[(r, c)]) == "t" and ((r, c) in down or _kind(A.cells.get((b0, c), ("", "s"))) == "t") for c in A.filled[r]) and last - b0 >= 2


def merge_beside(boxes, occupied, cells, bold, bordered=(), at=None, merges=()):
    at = Blocks(occupied, cells, bold) if at is None else at
    changed = True
    while changed and len(boxes) > 1:
        changed = False
        boxes.sort(key=lambda b: (b[0], b[1]))
        for i, a in enumerate(boxes):
            for j, b in enumerate(boxes):
                if i == j or not 1 <= b[1] - a[3] - 1 <= 2 or a[2] < b[2] or b[0] < a[0]:
                    continue
                A, B = at(a), at(b)
                if a[2] > b[2]:
                    if any(len(A.filled[r]) != 1 for r in A.rows if r > b[2]):
                        continue
                    A = at([a[0], a[1], b[2], a[3]])
                lead = [r for r in A.rows if r < b[0]]
                if any(len(A.filled[r]) != 1 and not (len(lead) <= 2 and _stands_over(A, r, b[0], a[2], merges)) for r in lead):
                    continue
                rows = [r for r in A.rows if r >= b[0]]
                if len(rows) < 3 or rows != B.rows or len(A.cols) < 2 or len(B.cols) < 2:
                    continue
                if len(B.filled[rows[0]]) < 2 or len(A.filled[rows[0]]) < 2 and len(A.cols) > 1 and not lead:
                    continue
                gap = [(r, c) for r in rows for c in range(a[3] + 1, b[1])]
                if _statement(A, B, rows):
                    boxes[i] = [min(a[0], b[0]), a[1], a[2], b[3]]
                    del boxes[j]
                    changed = True
                    break
                ruled = _ruled(A, bordered) and _ruled(B, bordered)
                if ruled:
                    ok = sum(1 for p in gap if p in bordered) >= 0.8 * len(gap)
                else:
                    ha, hb = ({str(cells[(rows[0], c)][0]).strip() for c in X.filled[rows[0]] if _letters(cells[(rows[0], c)])} for X in (A, B))
                    ok = not (len(ha & hb) >= 2 or ha & hb and len(ha & hb) * 2 >= min(len(ha), len(hb))) and \
                        (_own_table(A) != _own_table(B) or _names(A) != _names(B) or not any(X.filled[r] for X in (A, B) for r in rows[1:]))
                if ok:
                    boxes[i] = [min(a[0], b[0]), a[1], a[2], b[3]]
                    del boxes[j]
                    changed = True
                    break
            if changed:
                break
    return boxes


def note_strip(b, occupied, cells):
    t = [str(cells[(r, c)][0]).strip() for r in range(b[0], b[2] + 1) for c in range(b[1], b[3] + 1) if (r, c) in cells]
    return bool(t) and all(is_note(x) or len(x) >= 20 and (len(x.split()) >= 4) for x in t)


def column_of(strip, rows, table, trows, bordered, same=True):
    if same and len(rows) >= 3 and rows <= trows and len(rows) >= 0.8 * (len(trows) - 1):
        return True
    if not bordered:
        return False
    a = sum(1 for r in rows if any((r, c) in bordered for c in range(strip[1], strip[3] + 1)))
    return len(rows) >= 2 and a >= 0.8 * len(rows) and sum(1 for r in trows if any((r, c) in bordered for c in range(table[1], table[3] + 1))) >= 0.8 * len(trows)


def answered(a, b, rows, cells, bordered):
    if not bordered or len(rows) < 3:
        return False
    first = [cells[(r, c)] for r in range(b[0], b[2] + 1) for c in [next((c for c in range(b[1], b[3] + 1) if (r, c) in cells), None)] if c is not None]
    if sum(1 for v in first if _letters(v)) < 0.8 * len(first):
        return False
    k = lambda c: sum(1 for r in rows if (r, c) in bordered) / len(rows)  # noqa: E731
    return k(a[3] + 1) >= 0.8 and k(b[1] - 1) < 0.2


def own_label(a, b, occupied, cells):
    def fill(x, r):
        return [c for c in range(x[1], x[3] + 1) if (r, c) in cells and str(cells[(r, c)][0]).strip()]
    ra = [r for r in range(a[0], a[2] + 1) if fill(a, r)]
    if len(ra) < 3 or len(fill(a, ra[0])) != 1 or len(fill(a, ra[1])) < 2 or fill(a, ra[0])[0] > min(c for r in ra for c in fill(a, r)):
        return False
    return bool(fill(b, ra[0]))


_META = re.compile(r"^(?:[^:：]{1,16}\s*[:：]\s*\S.*|[(\[（].{2,40}[)\]）])$")


def meta_row(r, used, cells, bordered, nxt):
    f = [c for c in used if (r, c) in cells]
    if len(f) < 2 or not all(_META.match(str(cells[(r, c)][0]).strip()) for c in f):
        return None
    g = [c for c in used if (nxt, c) in cells]
    if len(g) <= len(f) or any((r, c) in bordered for c in f) or any(_META.match(str(cells[(nxt, c)][0]).strip()) for c in g):
        return None
    return " ".join(str(cells[(r, c)][0]).strip() for c in f)


def only_cell(b, cells):
    hit = None
    if (b[2] - b[0] + 1) * (b[3] - b[1] + 1) < 4 * len(cells):
        pos = (p for r in range(b[0], b[2] + 1) for c in range(b[1], b[3] + 1) if (p := (r, c)) in cells)
    else:
        pos = (p for p in cells if b[0] <= p[0] <= b[2] and b[1] <= p[1] <= b[3])
    for p in pos:
        if hit:
            return None
        hit = p
    return hit


def number_strip(rows, cols, cells, bold, modal):
    if not 2 <= len(rows) <= 3:
        return None
    fill = [[c for c in cols if (r, c) in cells] for r in rows]
    if len(fill[0]) < 2 or any(f != fill[0] for f in fill[1:]) or not any(all(_kind(cells[(r, c)]) == "n" for c in fill[0]) for r in rows):
        return None
    if not modal:
        modal.append(modal_size(cells, bold))
    modal = modal[0]
    if not modal:
        return None
    size = lambda r, c: getattr(bold.get((r, c)), "size", None) or modal  # noqa: E731
    big = [r for r in rows if all(size(r, c) >= 1.4 * modal and _kind(cells[(r, c)]) == "n" for c in fill[0])]
    if len(big) != 1 or any(size(r, c) * 1.4 > min(size(big[0], q) for q in fill[0]) for r in rows if r != big[0] for c in fill[0]):
        return None
    if not any(all(_kind(cells[(r, c)]) != "n" for c in fill[0]) for r in rows if r != big[0]):
        return None
    return [" ".join(str(cells[(r, c)][0]).strip() for r in rows) for c in fill[0]]


def modal_size(cells, bold):
    n = {}
    for k in cells:
        z = getattr(bold.get(k), "size", None)
        if z:
            n[z] = n.get(z, 0) + 1
    return max(n, key=n.get) if n else None


def reading_order(boxes, occupied, cells):
    def texts(b, most):
        n = 0
        for r in range(b[0], b[2] + 1):
            for c in range(b[1], b[3] + 1):
                if (r, c) in cells and str(cells[(r, c)][0]).strip():
                    n += 1
                    if n > most:
                        return n
        return n

    def real(b):
        k = 0
        for r in range(b[0], b[2] + 1):
            k += sum(1 for c in range(b[1], b[3] + 1) if (r, c) in cells) >= 2
            if k == 2:
                return True
        return False
    lines = [b for b in boxes if (b[2] - b[0] + 1) * (b[3] - b[1] + 1) <= 5000 and texts(b, 1) == 1]
    ids = {id(b) for b in lines}
    tabs = [b for b in boxes if id(b) not in ids and real(b)]
    say = {id(b): str(next(cells[(r, c)][0] for r in range(b[0], b[2] + 1) for c in range(b[1], b[3] + 1) if (r, c) in cells)) for b in lines}
    goal = {}
    for b in lines:
        t = say[id(b)]
        up = down = None
        for x in tabs:
            if x[1] <= b[3] and x[3] >= b[1]:
                if x[0] > b[2] and x[0] - b[2] - 1 <= 2 and (down is None or x[0] < down[0]):
                    down = x
                if x[2] < b[0] and b[0] - x[2] - 1 <= 2 and (up is None or x[2] > up[2]):
                    up = x
        if down is not None and any(q is not b and b[2] < q[0] and q[2] < down[0] and q[1] <= b[3] and q[3] >= b[1] and is_note(say[id(q)]) for q in lines):
            down = None
        if up is not None and (down is None or is_note(t) or len(t) >= 40 and b[0] - up[2] <= down[0] - b[2] and not title_like(t)):
            goal[id(b)] = (id(up), "note")
        elif down is not None and (title_like(t) or _between(t)):
            goal[id(b)] = (id(down), "label")
    while goal:
        stay = [id(b) for b in lines if id(b) in goal and any(x is not b and x[0] <= b[2] and x[2] >= b[0] and goal.get(id(x)) in (None, goal[id(b)]) for x in boxes)]
        for k in stay:
            del goal[k]
        if not stay:
            break
    for t in tabs:
        top = min((b[0] for b in lines if goal.get(id(b)) == (id(t), "label")), default=t[0])
        for b in lines:
            if id(b) not in goal and top < b[0] and b[2] < t[0] and b[1] <= t[3] and b[3] >= t[1]:
                goal[id(b)] = (id(t), "label")
    unit = {id(t): ([], t, []) for t in tabs}
    rest = []
    for b in sorted(boxes):
        if id(b) in unit:
            continue
        g = goal.get(id(b))
        if g:
            unit[g[0]][0 if g[1] == "label" else 2].append(b)
        else:
            rest.append(b)
    seq = [((min(b[0] for b in la + [t]), t[1]), la, t, no) for la, t, no in unit.values()] + [((b[0], b[1]), [], b, []) for b in rest]
    out = []
    for _, la, t, no in sorted(seq, key=lambda q: q[0]):
        out += [(b, "label") for b in la] + [(t, None)] + [(b, "note") for b in no]
    return out


_URL = re.compile(r"(?:https?://|www\.)\S|\S@\S+\.\w|\b[\w-]+\.(?:gov|com|org|net|co|go|or)(?:\.\w+)?(?:/|\b)", re.I)
_NUMBERED = re.compile(r"^\s*[\[<(〈《]?\s*(?:(?i:tables?|figures?|charts?)|표|그림|도표|表)\s*(?:[A-Z]{0,4}[._\-]?\d[\w.\-]*(?:\([a-z\d]+\))?|[A-Z](?![A-Za-z])\.?|[IVXL]+(?![A-Za-z])\.?)(?![\w.\-])"
                       r"(?!\s*(?i:shows?|contains?|gives?|lists?|presents?|provides?|refers?|below|above|and|is|are|was|were|covers?|includes?|summari[sz]es?|has|have)\b)\s*[\]>)〉》]?\s*[:.：–—-]?\s*\S")
_BETWEEN = re.compile(r"^\s*(?:[(\[（][^)\]）]{1,28}[)\]）]|[^:：\d]{0,16}\d{4}\s*[-./년]\s*\d{1,2}(?:\s*[-./월]\s*\d{0,2}\s*일?)?\s*(?:기준|현재|작성|\(.\))?|\d{1,2}[ ./-]\w{3,9}[ ./-]\d{2,4}|(?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]{0,6}\.? (?:19|20)\d{2}|(?:단\s*위|unit|units|기준일|작성일|as (?:of|at)|date|updated|period|기간|currency)\b\s*[:：]?.{0,60}|(?:작성\s*부서|담당\s*부서|부서|작성자?|담당자?|문의처?|authors?|prepared by|department|contact)\s*[:：].{1,60}|£ ?\w+|in (?:thousands|millions).{0,20}|per ?cent(?:ages?)?)\s*$", re.I)
_FIELD = re.compile(r"^\s*[^:：]{1,24}[:：]\s*\S.{0,50}$")
_SAY = re.compile(r"^\s*(?:please|select|click|enter|fill|use|choose|see|go to|go back|back to|return|for (?:those|use|your)|(?:tables?|figures?|charts?)\s+(?:[\w.]+\s+)?(?:shows?|contains?|gives?|lists?|presents?|provides?|refers?|below|above|covers?|includes?)\b|note|nb\b|source|this|these|those|to |if |you|we |it |all |for (?:more|further|information)|"
                  r"the (?:data|table|figures?|following|information)\b|complete|insert|check|index$|contents$|home$|link)", re.I)
_TABNO = re.compile(r"^(?:[A-Za-z]{1,8}[ .]?)?\d{1,3}(?:[.\-]\d{1,3})*[a-z]?[.:]?$")
_UNITWORD = re.compile(r"^\s*[(\[]?\s*(?:numbers?|thousands?|millions?|billions?|hundreds?|(?:in )?percent(?:ages?)?|(?:in )?per cent(?:ages?)?|%|pounds?|dollars?|euros?|persons?|people|tonnes?|hectares?|hours?|"
                       r"[£$€₩] ?(?:thousands?|millions?|billions?|k|m|bn|000s?)?|(?:천|백만|억|십억|조)?\s?원|명|건|개|개소|퍼센트)(?:\s*[(\[][^)\]]{1,20}[)\]])?\s*[)\]]?\s*$", re.I)
_STATUS = re.compile(r"©|\(c\)\s|copyright|all rights reserved|저작권|무단|^\s*(?:accredited |new )?(?:official|national|experimental)\s+statistics\b.{0,30}$|"
                     r"^\s*(?:draft|provisional|final|revised|confidential|restricted|unofficial|official(?:[- :]+sensitive)?|not protectively marked|internal use only|for (?:internal use|publication|information|discussion)|대외비|잠정|초안)\s*\W*$|"
                     r"\bfreeze panes?\b|\bscreen[- ]?readers?\b|\bturned o(?:n|ff)\b|\b(?:double[- ])?click|\bscroll\b|\bdrop-?downs?\b|\bhyperlinks?\b|\bfilters? (?:are|is|on|can|have|has|applied)\b|\bblank cells?\b|"
                     r"\bhidden (?:rows?|columns?|sheets?)\b|\b(?:end of (?:table|sheet|worksheet)|(?:cells?|at|in|from|to) [A-Z]{1,2}\d{1,4})\b|\baccessibility software\b", re.I)
_VERB = re.compile(r"\b(?:can|should|must|may|will|shall|have|has|is|are|was|were) (?:be|been|not|only)\b", re.I)
_BULLET = re.compile(r"^\s*(?:[-–•▪◦●○■□·*※†‡]|\d{1,3}[.)]\s|\(?[a-zA-Z가-힣]\)\s|[①-⑳])")
_END = re.compile(r"(?:[:：;,!?。]|(?<!\betc)(?<!\bLtd)(?<!\bInc)(?<!\bNo)(?<!\bCo)(?<!\bU\.S)(?<!\bU\.K)\.)\s*$")


_FACTKEY = re.compile(r"(?:기관명?|발행\s*기관|주관\s*부서|작성\s*부서|담당\s*부서|소관\s*부서|부서명?|소속|기준일자?|작성일자?|발행일|공표일|기간|대상\s*기간|사업명|과제명|과정명|문서\s*번호|관리\s*번호|번호|버전|개정|연도|지역|지점명?|"
                      r"organi[sz]ation|department|dept|agency|office|division|unit name|prepared by|published(?: on| by)?|publication date|issued(?: on| by)?|release(?:d)?(?: date)?|as (?:of|at)|position at|date|period|"
                      r"reporting period|coverage|project|programme|program|reference(?: no\.?| number)?|ref\.?(?: no\.?)?|document(?: no\.?| number)|version|edition|revision|region|area|site)", re.I)


def is_fact(t):
    m = re.match(r"\s*[(\[]?([^:：()\[\]]{1,24}?)\s*[:：]\s*(\S.{0,60})$", t)
    return bool(m and _FACTKEY.fullmatch(m[1].strip()))


@lru_cache(1024)
def title_like(t):
    t = t.strip()
    if "\n" in t or "?" in t or "？" in t or t[:1] in "([（［" and not _NUMBERED.match(t) or not 2 <= len(t) <= (320 if _NUMBERED.match(t) else 160) or sum(ch.isalpha() for ch in t) < 2 or _NUM.match(t):
        return False
    if _NUMBERED.match(t):
        return not _URL.search(t)
    if _STATUS.search(t) or _UNITWORD.match(t):
        return False
    a, _, b = t.replace("：", ":").partition(":")
    if b.strip() and len(a.split()) <= 2 and len(a) <= 24 and len(b.split()) <= 3 and not any(ch.isdigit() for ch in a) and not t.isupper():
        return False
    if len(t.split()) > 24 or sum(1 for ch in t if ord(ch) > 0x2E80) > 60:
        return False
    return not (_END.search(t) or _URL.search(t) or _VERB.search(t) or is_note(t) or _SAY.match(t) or _BULLET.match(t) or t.endswith(("다", "요", "오")) and " " in t and len(t) > 15)


def captions(out, cells, merges=(), bordered=(), block=False):
    wide = {(m[0], m[1]): m[3] for m in merges}
    n = 0
    for i, b in enumerate(out):
        if b.get("t") != "table" or b.get("kind") != "sheet" or b.get("row0") is None or not b.get("span"):
            continue
        n += 1
        a, z = b["span"]
        low, k, run = b["row0"], i - 1, []
        while k >= 0 and i - k <= 10:
            x = out[k]
            r = x.get("row0")
            if x.get("t") != "p" or r is None or r >= low or low - r > 3 or any(x.get(f) for f in ("sheet_note", "textbox", "sheet_card", "list", "outline", "cap_of")):
                break
            t = (x.get("text") or "").strip()
            low = r
            k -= 1
            mine = [c for c in range(a - 1, z + 2) if (r, c) in cells]
            no = out[k] if k >= 0 and len(mine) == 2 and out[k].get("t") == "p" and out[k].get("row0") == r and _TABNO.match((out[k].get("text") or "").strip()) and title_like(t) else None
            if no:
                k -= 1
                run.append((x, no["text"].strip() + " " + t, True, no))
                continue
            run.append((x, t, bool(x.get("one_line") or len(mine) == 1 and (
                _NUMBERED.match(t) or not any((r, c) in bordered for c in range(wide.get((r, mine[0]), mine[0]) + 1, z + 1)))), None))
        bold = lambda x: bool((x.get("style") or {}).get("bold"))  # noqa: E731
        top = next((j for j, (_, t, alone, _n) in enumerate(run) if alone and _NUMBERED.match(t) and title_like(t)), None)
        got, units, titles, part = [], [], 0, False
        if block and k < 0 and 3 <= len(run) <= 8 and all(alone and (_between(t) or is_fact(t) or title_like(t)) for _, t, alone, _ in run) and any(title_like(t) for _, t, _, _ in run) \
                and any(is_fact(t) or _between(t) and re.search(r"\d{4}", t) for _, t, _, _ in run):
            for x, _, _, no in run:
                x["cap_of"] = n
                if no:
                    no["cap_of"] = n
            b["cap_id"] = n
            continue
        near = [x for x, t, alone, _ in run[:top or 0] if alone and title_like(t) and bold(x)]
        if top is not None and len(near) < 2:
            got = [x for x, t, alone, _ in run[:top] if alone and (_between(t) or near and x is near[0] and len(t.split()) <= 8 and bold(run[top][0]))] + [run[top][0]]
        else:
            for x, t, alone, no in run:
                if alone and (_between(t) or _FIELD.match(t) and not title_like(t) and not _END.search(t) and not (_STATUS.search(t) or is_note(t))):
                    units.append(x)
                elif alone and (no or title_like(t) or part and len(t) <= 160 and not (is_note(t) or _URL.search(t))) and (not titles or bold(x) or part):
                    got += units + [x]
                    units, titles, part = [], titles + 1, t[:1].islower()
                    if titles == 2:
                        break
                elif titles or not (_STATUS.search(t) or is_note(t) or alone and _FIELD.match(t) and not _END.search(t)):
                    break
        for x in got + [no for x, _, _, no in run if no and any(x is y for y in got)]:
            x["cap_of"] = n
        if got:
            b["cap_id"] = n
