"""Finds tables that have few or no ruling lines."""
import re
from bisect import bisect_left

from .geom import list_marker, median, union_all
from .texttable import BULLETS, EQNUM_RE, OPEN_RE, TOC_ROW_RE, YEAR_RE, _letters, _mid, is_num

CAP_RE = re.compile(r'^\s*[\[\u3010<(]?\s*(?:table|tab\.|\ud45c|\u8868|\u5225\u8868|\u9644\u8868|tableau|tabelle|tabla)\s*\.?\s*(?:[A-Z]?\d|[IVX]+\b|[\u4e00\u4e8c\u4e09\u56db\u4e94\u516d\u4e03\u516b\u4e5d\u5341])', re.I)
SIGN_RE = re.compile(r'^[\s\u25cb\u25cf\u25ef\u25ce\u2713\u2714\u2717\u2718\u00d7xX\-\u2013\u2014\u00b7\u25b3\u25b2\u25bd\u25bc\u25a1\u25a0\u2610\u2611\u2612*\u2020\u2021/N.A]+$')
ENDS_OPEN_RE = re.compile(r'(?:[-\u2010\u2013/,&(]|\b(?:of|the|and|or|for|in|to|by|with|per|a|an|at|on|from|de|la|le|les|des|und|der|die))$', re.I)


LIST_RE = re.compile(r'^\s*(?:[%s\u203b]|[-\u2013\u2014*]\s+\S|\(?\d{1,2}[.)](?!\d)|[\uac00-\ud558][.)]|[\u2460-\u2473]|\(?[a-z][.)]\s)' % BULLETS)
MARK_RE = re.compile(r'^\s*(?:[%s\u203b\-\u2013\u2014*]|\(?\d{1,2}[.)]|\(?[\uac00-\ud558a-zA-Z][.)]|[\u2460-\u2473]|[^\w\s])\s*$' % BULLETS)
CLAUSE_RE = re.compile(r'^\s*(?:[A-Z]{0,3}\d{1,3}(?:\.\d{1,3})*\.?|\[[^\]]{1,14}\]|-)\s*$')
MATH_RE = re.compile('[=\u2202\u222b\u222e\u2211\u220f\u221a\u2207\u2264\u2265\u221e\u2208\u27e8\u27e9\ufe00\ufe01\u239b-\u23b3\ufe37\ufe38]|[\U0001d400-\U0001d7ff]')
ARROW_RE = re.compile('^[\\s\u2190-\u21ff\u2794\u2798-\u27be\u25b6\u25ba\u27f0-\u27ff\u2b05-\u2b07\ue0e0-\ue0ff]+$')
DAY_RE = re.compile(r'^(?:\d{1,2}\.?\s+[^\W\d]{3,}\.?|[^\W\d]{3,}\.?(?:\s+\d{1,2})?,?|\d{1,2}[./-]\d{1,2}[./-]?)$')
UNIT_RE = re.compile(r'^\s*(?:[(\[<\uff08]|(?:\ub2e8\uc704|\u5358\u4f4d|\u5355\u4f4d|unit|units|in)\s*[:\uff1a ])', re.I)
DASHES = ('-', '\u2010', '\u2011', '\u2012', '\u2013', '\u2014', '\u2212', '~', '\u301c', '\uff5e')
SPAN_RE = re.compile(r'^\d+(?:\.\d+)+\.?\s?[-\u2013]\s?\d+(?:\.\d+)*\.?$')
WRITE_RE = re.compile(r'^_[_\s]{2,}$')
QTY_RE = re.compile(r'^\D{0,3}\d[\d.,]*\s?[^\s\d]{1,7}$')


def _on(name):
    from .extract import _hcx
    return _hcx(name)


def _figure(t):
    t = t.strip()
    return is_num(t) or len(t) <= 3 and bool(SIGN_RE.match(t))


def _vis(s):
    return [c for c in s.get('_chars') or () if c['text'].strip()]


def chunks(s, em=0.5):
    ch = _vis(s)
    if not ch:
        return [(s['bbox'][0], s['bbox'][2])]
    out, a, b = [], ch[0]['x0'], ch[0]['x1']
    for p, c in zip(ch, ch[1:]):
        if c['x0'] - b >= em * max(3.0, min(p['size'], c['size'])):
            out.append((a, b))
            a, b = c['x0'], c['x1']
        else:
            b = max(b, c['x1'])
    out.append((a, b))
    return out


def _words(r):
    out = []
    for s in r['segs']:
        cur = None
        for c in _vis(s):
            if cur and c['x0'] - cur[1] < 0.16 * max(3.0, c['size']):
                cur[1] = max(cur[1], c['x1'])
                cur[2] += c['text']
            else:
                cur = [c['x0'], c['x1'], c['text']]
                out.append(cur)
    return sorted(out)


def _range(words, a, b, sz):
    hit = tot = 0
    dig = lambda w: any(c.isdecimal() for c in w[2]) and not any(c.isalpha() for c in w[2])
    for w in words:
        l, r = [q for q in w if q[1] <= a + 0.6][-2:], [q for q in w if q[0] >= b - 0.6][:2]
        if not l or not r:
            continue
        p, q = l[-1], r[0]
        dp, dq = p[2] in DASHES, q[2] in DASHES
        if not (dp or dig(p)) or not (dq or dig(q)):
            continue
        tot += 1
        if q[0] - p[1] > 3 * sz:
            continue
        if dig(q) and q[2][0].isdecimal() and (dig(p) and p[2][-1] in DASHES or dp and len(l) == 2 and dig(l[0]) and p[0] - l[0][1] <= sz):
            hit += 1
        elif dq and dig(p) and len(r) == 2 and dig(r[1]) and r[1][0] - q[1] <= sz:
            hit += 1
    return hit >= 2 and hit >= 0.5 * tot


def _data(t):
    return bool(re.match(r'^[\s\-\u2212\u2013+\u00b1(\[<>~]*\d*[.,]?\d+(?:[.,]\d+)*(?:[%\u00b1)\]*\u2020\u2021][\d.,%)\]*]*)?$', t)) and (bool(re.search(r'[.,%\u00b1+]', t)) or len(re.sub(r'\D', '', t)) >= 3 and not re.match(r'^(?:19|20)\d\d$', t))


def join_scripts(segs):
    small, got = sorted((s for s in segs if len(s['text'].strip()) <= 10), key=lambda s: s['bbox'][1]), {}
    big = sorted(segs, key=lambda s: _mid(s['bbox']))
    ys = [_mid(s['bbox']) for s in big]
    for p in small:
        b, best = p['bbox'], None
        for i in range(bisect_left(ys, _mid(b) - 1.5 * p['size']), len(big)):
            s, d = big[i], abs(ys[i] - _mid(b))
            if ys[i] > _mid(b) + 1.5 * p['size']:
                break
            if p['size'] <= 0.85 * s['size'] and -0.6 <= b[0] - s['bbox'][2] <= 0.25 * s['size'] and 0.2 * s['size'] <= d <= 0.9 * s['size'] and b[1] < s['bbox'][3] and b[3] > s['bbox'][1] and (best is None or d < best[0]):
                best = (d, s)
        if best:
            got.setdefault(id(best[1]), []).append(p)
    if not got:
        return segs
    gone = {id(p) for v in got.values() for p in v}
    got = {k: v for k, v in got.items() if k not in gone}
    gone, out = {id(p) for v in got.values() for p in v}, []
    for s in segs:
        v = got.get(id(s))
        if id(s) in gone:
            continue
        if v:
            q = [s] + v
            s = dict(s, text=(' ' if len(v) > 1 else '').join(x['text'].strip() for x in q), bbox=(s['bbox'][0], s['bbox'][1], max(x['bbox'][2] for x in q), s['bbox'][3]),
                     _chars=[c for x in q for c in x.get('_chars') or ()], _parts=q)
        out.append(s)
    return out


def _seg_ids(segs):
    return {id(p) for s in segs for p in s.get('_of', s).get('_parts', (s.get('_of', s),))}


def lines_of(segs):
    out = []
    for s in sorted(segs, key=lambda s: (_mid(s['bbox']), s['bbox'][0])):
        if out and _mid(s['bbox']) - out[-1]['y'] <= 0.25 * s['size'] and not any(min(q['bbox'][2], s['bbox'][2]) - max(q['bbox'][0], s['bbox'][0]) > 1 for q in out[-1]['segs']):
            out[-1]['segs'].append(s)
        else:
            out.append({'y': _mid(s['bbox']), 'segs': [s]})
    for r in out:
        r['segs'].sort(key=lambda s: s['bbox'][0])
        r['bbox'] = union_all(s['bbox'] for s in r['segs'])
    return out


def _long(s):
    t = s['text'].replace(' ', '')
    return s['bbox'][2] - s['bbox'][0] >= 12 * s['size'] and sum(1 for c in t if c.isalpha()) >= 0.6 * len(t)


def page_cols(segs, W, strict=False):
    long = [s for s in segs if not s.get('rotated') and _long(s)]
    if len(long) < 4:
        return None
    xs, xe = sorted(s['bbox'][0] for s in long), sorted(s['bbox'][2] for s in long)
    x0 = next((x for x in xs if sum(1 for y in xs if abs(x - y) <= 2) >= 2), xs[0])
    x1 = next((x for x in reversed(xe) if sum(1 for y in xe if abs(x - y) <= 12) >= 2), xe[-1])
    for e in ([x1] if x1 >= W - x0 - 0.12 * W else [W - x0, x1]):
        best = None
        for n in (2, 3):
            mid = [x0 + (e - x0) * k / n for k in range(1, n)]
            ins, over = [[] for _ in range(n)], 0
            for s in long:
                b = s['bbox']
                if any(b[0] < m - 3 and b[2] > m + 3 for m in mid):
                    over += 1
                elif b[0] >= x0 - 3 and b[2] <= e + 14:
                    ins[sum(1 for m in mid if (b[0] + b[2]) / 2 > m)].append(s)
            tot = sum(len(v) for v in ins)
            if tot < 4 or over > 0.45 * (tot + over):
                continue
            cols = [(min(s['bbox'][0] for s in v), max(s['bbox'][2] for s in v)) if len(v) >= 3 else None for v in ins]
            have = [c for c in cols if c]
            if not have:
                continue
            w = max(b - a for a, b in have)
            if w < 0.72 * (e - x0) / n:
                continue
            run, nfull, strong, sound = False, 0, 0, 0
            for v, c in zip(ins, cols):
                q = sorted((s for s in v if c and s['bbox'][2] >= c[1] - 0.25 * w and s['bbox'][0] <= c[0] + 3 * s['size']), key=lambda s: s['bbox'][1])
                k = 1
                nfull += len(q)
                full = sum(1 for s in q if s['bbox'][2] >= c[1] - 0.1 * w and (len(s['text'].split()) >= 5 or sum(1 for ch in s['text'] if ord(ch) >= 0x3000) >= 12) and not TOC_ROW_RE.search(s['text']))
                long4 = 1
                for a, b in zip(q, q[1:]):
                    k = k + 1 if b['bbox'][1] - a['bbox'][1] <= 1.95 * a['size'] and abs(a['size'] - b['size']) < 0.5 else 1
                    run = run or k >= 4
                    long4 = max(long4, k)
                sound += full >= 3
                strong += full >= 3 and long4 >= 4
            if (strict or over > 0.2 * (tot + over)) and (sound < 2 or not strong):
                continue
            if run and len(have) == 1:
                v = next(v for v, c in zip(ins, cols) if c)
                beside = sum(1 for s in segs if not s.get('rotated') and not _long(s) and (s['bbox'][0] > have[0][1] or s['bbox'][2] < have[0][0]))
                run = beside < 0.5 * len(v) or sum(1 for s in v if s['bbox'][2] >= have[0][1] - 0.15 * w) >= max(6, 0.5 * len(v))
            if not run and (nfull < 6 or sum(1 for s in segs if not s.get('rotated') and (s['bbox'][2] < x0 - 3 or s['bbox'][0] > e + 14)) > 0.05 * len(segs)):
                continue
            g = (e - x0 - n * w) / (n - 1)
            if best is None or over < best[0]:
                best = (over, [c if c and c[1] - c[0] >= 0.85 * w else (x0 + k * (w + g), x0 + k * (w + g) + w) for k, c in enumerate(cols)])
        if best:
            return best[1]
    return None


def split_cols(segs, W, make_seg):
    hits = []
    for i, s in enumerate(segs):
        prev = None
        if s.get('rotated') or s['bbox'][2] - s['bbox'][0] < 0.3 * W:
            continue
        for k, c in enumerate(s.get('_chars') or ()):
            if c['text'].strip():
                if prev is not None and c['x0'] - prev['x1'] >= 0.6 * max(3.0, min(prev['size'], c['size'])) and 0.2 * W < c['x0'] < 0.8 * W:
                    hits.append((c['x0'], i, k))
                prev = c
    if len(hits) < 3:
        return segs
    good = [x for x, _, _ in hits if len({i for y, i, _ in hits if abs(y - x) <= 1.0}) >= 3 and len({i for y, i, _ in hits if abs(y - x) <= 1.0}) + sum(1 for s in segs if abs(s['bbox'][0] - x) <= 1.0) >= 7]
    cut = {}
    for x, i, k in hits:
        if any(abs(x - y) <= 1.0 for y in good):
            cut.setdefault(i, []).append(k)
    if not cut:
        return segs
    out = []
    for i, s in enumerate(segs):
        if i in cut:
            ks = [0] + sorted(cut[i]) + [len(s['_chars'])]
            out.extend(p for p in (make_seg(s['_chars'][a:b]) for a, b in zip(ks, ks[1:])) if p)
        else:
            out.append(s)
    cols = page_cols(out, W, True)
    return out if cols and all(any(abs(y - c[0]) <= 3 * segs[0]['size'] for c in cols[1:]) for y in good) else segs


def _prose(row, x0, x1):
    w, k = x1 - x0, 0
    for s in row['segs']:
        b = s['bbox']
        if x0 - 3 <= b[0] <= x0 + 3.5 * s['size'] and b[2] >= x1 - 0.25 * w and b[2] - b[0] >= 0.6 * w and b[2] <= x1 + 0.1 * w:
            if any(b[2] + 1.2 * s['size'] < q['bbox'][0] < x1 for q in row['segs']):
                continue
            c = chunks(s, 0.9)
            if max(q - p for p, q in c) >= 0.6 * w or len(c) >= 5 and _long(s):
                k = max(k, 2 if b[0] <= x0 + 0.7 * s['size'] else 1)
    return k


def _running(rows, cols):
    out = [False] * len(rows)
    for x0, x1 in cols:
        k = [_prose(r, x0, x1) for r in rows]
        at = [i for i, r in enumerate(rows) if any(x0 - 3 <= s['bbox'][0] < x1 for s in r['segs'])]
        for q, i in enumerate(at):
            if k[i] == 2:
                out[i] = True
            elif k[i] == 1:
                h = 2.2 * (rows[i]['bbox'][3] - rows[i]['bbox'][1])
                s = rows[i]['segs'][0]
                cell = i and any(abs(q['bbox'][0] - s['bbox'][0]) <= 1.5 for q in rows[i - 1]['segs'][1:])
                out[i] = out[i] or len(rows[i]['segs']) == 1 and not cell or any(0 <= p < len(at) and k[at[p]] == 2 and abs(rows[at[p]]['bbox'][1] - rows[i]['bbox'][1]) <= h for p in (q - 1, q + 1))
    return out


def _heads(r, rest, far=1.6):
    c = [x for s in r['segs'] for x in chunks(s)]
    iv = []
    for a, b in sorted(x for q in rest for s in q['segs'] for x in chunks(s)):
        if iv and a <= iv[-1][1] + 1:
            iv[-1][1] = max(iv[-1][1], b)
        else:
            iv.append([a, b])
    return len(c) == len(iv) >= 3 and r['bbox'][3] + far * (r['bbox'][3] - r['bbox'][1]) >= rest[0]['bbox'][1] and all([k for k, (p, q) in enumerate(iv) if a < q and b > p] == [i] for i, (a, b) in enumerate(sorted(c)))


def _edge(cur, H):
    while len(cur) > 3:
        g = sorted(b['bbox'][1] - a['bbox'][3] for a, b in zip(cur[1:-1], cur[2:-1]))
        m = 1.25 * g[len(g) // 2] + 1.0 if g else 0
        if cur[0]['bbox'][3] < H / 12 and cur[1]['bbox'][1] - cur[0]['bbox'][3] > m and not _heads(cur[0], cur[1:]):
            cur = cur[1:]
        elif cur[-1]['bbox'][1] > H * 11 / 12 and cur[-1]['bbox'][1] - cur[-2]['bbox'][3] > m:
            cur = cur[:-1]
        else:
            break
    return cur


def _zones(rows, cols, sz, H):
    out, cur = [], []
    run = _running(rows, cols) + [False]
    def two(r):
        return len(r['segs']) == 2 and all(_long(s) for s in r['segs']) and any(a - 3 <= r['segs'][0]['bbox'][0] <= a + 2.5 * r['segs'][0]['size'] and r['segs'][1]['bbox'][2] >= b - 0.2 * (b - a) for a, b in cols)
    for i in range(len(rows) - 1):
        if two(rows[i]) and two(rows[i + 1]) and all(abs(p['bbox'][0] - q['bbox'][0]) <= 2.5 * p['size'] for p, q in zip(rows[i]['segs'], rows[i + 1]['segs'])):
            run[i] = run[i + 1] = True
    for i, r in enumerate(rows + [None]):
        stop = stop2 = False
        if r is not None:
            s = r['segs'][0]
            lone = len(r['segs']) == 1 and len(chunks(s, 0.9)) == 1
            stop = run[i] or lone and (bool(CAP_RE.match(s['text'])) or s['size'] >= 1.12 * sz)
            if not stop and cur:
                gaps = sorted(b['bbox'][1] - a['bbox'][3] for a, b in zip(cur, cur[1:]))
                stop2 = r['bbox'][1] - cur[-1]['bbox'][3] > max(2.2 * (r['bbox'][3] - r['bbox'][1]), 1.7 * gaps[int(0.75 * len(gaps))] if len(gaps) >= 2 else 0)
            else:
                stop2 = False
        if r is None or stop or stop2:
            head = [cur.pop()] if stop2 and i + 3 < len(rows) and len(cur[-1]['segs']) >= 2 and not any(_figure(s['text']) for s in cur[-1]['segs']) and _heads(cur[-1], rows[i:i + 4], 5.5) else []
            cur = _edge(cur, H)
            if len(cur) >= 3:
                out.append(cur)
            cur = head
        if r is not None and not stop:
            cur.append(r)
    return out


def _gaps(rows, sz):
    iv = [sorted(c for s in r['segs'] for c in chunks(s)) for r in rows]
    x0, x1 = min(c[0] for r in iv for c in r), max(c[1] for r in iv for c in r)
    lone = {i for i in range(1, len(iv) - 1) if len(iv[i]) == 1 and iv[i][0][0] <= x0 + 3 and len(iv[i - 1]) >= 2 and len(iv[i + 1]) >= 2}
    out = _white(iv, x0, x1, sz, rows)
    tries = [lone] if lone and len(lone) <= 0.4 * len(iv) else []
    tries += [t | {k} for t in [set()] + tries for k in (0, 1) if len(iv) - len(t) >= 4]
    for t in tries:
        o2 = _white([v for i, v in enumerate(iv) if i not in t], x0, x1, sz, rows)
        out = o2 if len(o2) > len(out) else out
    if out and _on('pdfrange'):
        words = [_words(r) for r in rows]
        out = [(a, b) for a, b in out if not _range(words, a, b, sz)]
    return out


def _white(iv, x0, x1, sz, rows):
    ev = []
    for r in iv:
        m = []
        for a, b in r:
            if m and a <= m[-1][1]:
                m[-1][1] = max(m[-1][1], b)
            else:
                m.append([a, b])
        for a, b in m:
            ev += [(a, 1), (b, -1)]
    ev.sort()
    slack = len(iv) // 8

    words = None

    def figures(a, b):
        nonlocal words
        if words is None:
            words = [_words(r) for r in rows]
        hit = tot = 0
        for w in words:
            l = [t for p, q, t in w if q <= a + 0.6]
            r = [t for p, q, t in w if p >= b - 0.6]
            if l and r:
                tot += 1
                hit += _data(l[-1]) and _data(r[0])
        return hit >= 4 and hit >= 0.6 * tot

    def edge(x):
        g = [b[0] - a[1] for r in iv for a, b in zip(r, r[1:]) if abs(b[0] - x) <= 1.0]
        m = sum(1 for r in iv if len(r) >= 2)
        return len(g) >= max(4, 0.6 * m) and sorted(g)[len(g) // 5] >= 0.8 * sz
    out, n, st = [], 0, None
    for x, d in ev:
        n += d
        if n <= slack and st is None and x < x1:
            st = x
        elif n > slack and st is not None:
            if st > x0 and (x - st >= 0.55 * sz or x - st >= 0.08 * sz and edge(x) or x - st >= 0.18 * sz and figures(st, x)):
                out.append((st, x))
            st = None
    return out


class Grid:
    def __init__(self, rows, cuts, make_seg, near=()):
        self.cuts, self.nc = cuts, len(cuts) + 1
        self.near = list(near) or [False] * len(cuts)
        self.rows = []
        for r in rows:
            segs = [q for s in r['segs'] for q in self.split(s, make_seg) if q['text'].strip()]
            segs.sort(key=lambda s: s['bbox'][0])
            if 1 < len(segs) < self.nc and len(self.rows) < 4:
                q = [p for s in segs for p in self.split(s, make_seg, 0.18)]
                if len(q) == self.nc and len({self.col((p['bbox'][0] + p['bbox'][2]) / 2) for p in q}) == self.nc:
                    segs = q
            self.rows.append({'bbox': r['bbox'], 'segs': segs})
        ext = [None] * self.nc
        for r in self.rows:
            for s in r['segs']:
                a, b = self.col(s['bbox'][0] + 1), self.col(s['bbox'][2] - 1)
                if a == b:
                    ext[a] = (min(ext[a][0], s['bbox'][0]), max(ext[a][1], s['bbox'][2])) if ext[a] else (s['bbox'][0], s['bbox'][2])
        self.L = []
        for r in self.rows:
            d = {}
            for s in r['segs']:
                a, b = self.col(s['bbox'][0] + 1), self.col(s['bbox'][2] - 1)
                if a < b:
                    on = [c for c in range(a, b + 1) if ext[c] and min(ext[c][1], s['bbox'][2]) - max(ext[c][0], s['bbox'][0]) > 1.5]
                    a, b = (on[0], on[-1]) if on else (self.col((s['bbox'][0] + s['bbox'][2]) / 2),) * 2
                k = d.setdefault(a, [b, []])
                k[0] = max(k[0], b)
                k[1].append(s)
            ks = sorted(d)
            for a, b in zip(ks, ks[1:]):
                d[a][0] = min(d[a][0], b - 1)
            if len(r['segs']) == self.nc and len(d) < self.nc and all(ext):
                q = [s['bbox'] for s in r['segs']]
                if all(max(e[0] - b[2], b[0] - e[1]) <= 4 * s['size'] for b, e, s in zip(q, ext, r['segs'])):
                    d = {c: [c, [s]] for c, s in enumerate(r['segs'])}
            self.L.append(d)

    def col(self, x):
        return sum(1 for c in self.cuts if x > c)

    def split(self, s, make_seg, blank=0):
        ch = s.get('_chars')
        if not ch or not any(s['bbox'][0] < x < s['bbox'][2] for x in self.cuts):
            return [s]
        vis = [c for c in ch if c['text'].strip()]
        gaps = sorted(b['x0'] - a['x1'] for a, b in zip(vis, vis[1:]) if b['x0'] - a['x1'] >= 0.15 * max(3.0, min(a['size'], b['size'])))
        least = 1.35 * gaps[len(gaps) // 2] if len(gaps) >= 3 else 0
        groups, prev = [[]], None
        for c in ch:
            if c['text'].strip():
                g = 0 if prev is None else (c['x0'] - prev['x1']) / max(3.0, min(prev['size'], c['size']))
                if g >= 0.16 and any(k and prev['x1'] - 0.5 < x < c['x0'] + 0.5 for x, k in zip(self.cuts, self.near)):
                    groups.append([])
                elif g >= 0.5 or g >= 0.36 and c['x0'] - prev['x1'] >= least or blank and g >= blank:
                    groups.append([])
                prev = c
            groups[-1].append(c)
        if len(groups) == 1:
            return [s]
        out = []
        for g in groups:
            v = [c for c in g if c['text'].strip()]
            if not v:
                out[-1][1].extend(g) if out else None
                continue
            k = self.col((v[0]['x0'] + v[-1]['x1']) / 2)
            if out and out[-1][0] == k:
                out[-1][1].extend(g)
            else:
                out.append([k, list(g)])
        return [x for x in (make_seg(g) for _, g in out) if x] if len(out) > 1 else [s]


def _first_word(t):
    t = t.strip()
    if t and ord(t[0]) >= 0x3000 and not 0xac00 <= ord(t[0]) <= 0xd7a3:
        return t[0]
    return (t.split() or [''])[0]


def reads_on(u, v, width, room, p0, sz, small=False, even=False):
    a, b = u['text'].strip(), v['text'].strip()
    d = v['bbox'][1] - u['bbox'][1]
    if d > 1.95 * sz or d < 0.6 * sz:
        return -6.0
    fa, fb = _figure(a), _figure(b)
    if fb and YEAR_RE.match(b) and DAY_RE.search(a):
        return 1.5 if d <= 1.25 * p0 else -3.0
    if (fa or fb) and not (len(a) > 2 and OPEN_RE.search(a)):
        if fa or a[-1] in '.;:!?' or u['bbox'][2] - u['bbox'][0] + v['bbox'][2] - v['bbox'][0] <= width - 0.3 * sz:
            return -5.0 if fa and fb else -2.0
    if QTY_RE.match(a) and QTY_RE.match(b):
        return -4.0
    if a[0].isdigit() and b[0].isdigit() and not a.isdigit() and not ENDS_OPEN_RE.search(a):
        return -2.5
    s = 0.0 if even else 0.6
    cw = (v['bbox'][2] - v['bbox'][0]) / max(1.0, _letters(b))
    need = u['bbox'][2] - u['bbox'][0] + (_letters(_first_word(b)) + (0.5 if ord(b[0]) < 0x3000 else 0)) * cw
    if need <= width - 0.35 * sz:
        s -= 3.0 if need <= width - 1.2 * sz else 1.5
    elif need <= room:
        s -= 0.5
    elif not even:
        s += 0.6
    if b[0].islower():
        s += 0.0 if small else 2.5
    elif b[0] in '([,;':
        s += 1.0
    elif b[0].isupper():
        s -= 1.5
    if ENDS_OPEN_RE.search(a) or a[-1] in '\uff0c\u3001\uff08':
        s += 2.0
    elif a[-1] in '.;:!?\u3002\ub2e4':
        s -= 0.5
    if abs(u.get('weight', 400) - v.get('weight', 400)) >= 150:
        s -= 3.0
    if abs(u['size'] - v['size']) >= 0.5:
        s -= 2.0
    if d > 1.25 * p0:
        s -= 3.0
    elif d > 1.62 * sz:
        s -= 1.2
    return s


def part_rows(L, tops, bots, cols, width, room, sz, forced, rules):
    n = len(L)
    ent = [{c: v[1][0] for c, v in d.items() if c in cols} for d in L]
    last = {}
    prev = []
    for i in range(n):
        prev.append(dict(last))
        for c in ent[i]:
            last[c] = i
    ds = [ent[i][c]['bbox'][1] - ent[j][c]['bbox'][1] for i in range(n) for c, j in prev[i].items() if c in ent[i]]
    ds = [d for d in ds if d >= 0.8 * sz]
    p0 = min(ds, default=1.2 * sz)
    small = {}
    for i in range(n):
        for c in ent[i]:
            small.setdefault(c, ent[i][c]['text'].strip()[:1].islower())
    even = {}
    for c in cols:
        w = [ent[i][c]['bbox'][2] - ent[i][c]['bbox'][0] for i in range(n) if c in ent[i]]
        even[c] = len(w) >= 3 and sum(1 for x in w if x >= max(w) - 0.6 * sz) >= 0.6 * len(w)
    link = [{c: reads_on(ent[prev[i][c]][c], ent[i][c], width[c], room[c], p0, sz, small[c], even[c]) for c in ent[i] if c in prev[i]} for i in range(n)]
    ruled = len(rules) >= 3 and not any(x <= -1.5 and not any(prev[i][c] < q <= i for q in rules) for i in range(n) for c, x in link[i].items())
    pit = [tops[i + 1] - tops[i] for i in range(n - 1)]
    wide = sum(1 for d in pit if d >= 1.18 * p0)
    seen = 0.25 * (n - 1) <= wide and any(d < 1.1 * p0 for d in pit)
    cut = [0.0] * n
    for i in range(1, n):
        d = pit[i - 1]
        if i in forced:
            cut[i] = 8.0
        else:
            if ruled:
                cut[i] -= 2.0
            if seen:
                cut[i] += 1.5 if d >= 1.18 * p0 else -1.0
            if tops[i] < bots[i - 1] - 0.25 * sz:
                cut[i] -= 1.5
    best = None
    for mode in ('top', 'mid'):
        sc, back = [0.0] + [None] * n, [0] * (n + 1)
        for e in range(1, n + 1):
            for a in range(e - 1, max(-1, e - 15), -1):
                if a < e - 1 and a + 1 in forced or any(q in forced for q in range(a + 1, e)):
                    break
                v, cells = cut[a] if a else 0.0, {}
                for i in range(a, e):
                    if i > a and len(ent[i]) == len(cols) >= 2:
                        v -= 0.8 * len(cols)
                    for c in ent[i]:
                        cells.setdefault(c, []).append(i)
                        if c in link[i]:
                            v += link[i][c] if prev[i][c] >= a else -link[i][c]
                v -= 0.9 * (len(cols) - len(cells))
                if len(cells) > 1:
                    if mode == 'top':
                        t = min(ent[ix[0]][c]['bbox'][1] for c, ix in cells.items())
                        v -= 1.2 * sum(1 for c, ix in cells.items() if ent[ix[0]][c]['bbox'][1] - t > 0.35 * sz)
                    else:
                        ms = sorted((ent[ix[0]][c]['bbox'][1] + ent[ix[-1]][c]['bbox'][3]) / 2 for c, ix in cells.items())
                        m = max(ms, key=lambda y: sum(1 for z in ms if abs(z - y) <= 0.3 * sz))
                        v -= 1.2 * sum(1 for y in ms if abs(y - m) > 0.3 * sz)
                if sc[a] + v > (sc[e] if sc[e] is not None else -1e9):
                    sc[e], back[e] = sc[a] + v, a
        if best is None or sc[n] > best[0] + (0.5 if mode == 'mid' else 0):
            out, e = [], n
            while e:
                out.append((back[e], e))
                e = back[e]
            best = (sc[n], out[::-1], mode)
    return best[1], best[0], best[2], seen or p0 > 1.45 * sz


def _bounds_y(edges, x0, x1, share):
    out = []
    for y, a, b in sorted(edges):
        a, b = max(a, x0), min(b, x1)
        if b - a <= 1:
            continue
        if out and y - out[-1][0] <= 1.2:
            out[-1][1].append((a, b))
        else:
            out.append((y, [(a, b)]))
    res = []
    for y, iv in out:
        iv.sort()
        n, e = 0.0, x0 - 1
        for a, b in iv:
            if b > e:
                n += b - max(a, e)
                e = b
        if n >= share * (x1 - x0):
            res.append((y, iv[0][0]))
    return res


def _heavy(s):
    return s.get('weight', 400) >= 600


def _beside(p, q):
    return bool(p['segs']) and q['bbox'][1] < p['bbox'][3] - 0.25 * p['segs'][0]['size']


def _trim(rows, cuts, body_w):
    def one(r):
        return len({sum(1 for c in cuts if c < s['bbox'][0] + 1) for s in r['segs']}) == 1
    a, b = 0, len(rows)
    while a < b and one(rows[a]) and not (a + 1 < b and _beside(rows[a], rows[a + 1]) and any(s['bbox'][0] + 1 > cuts[0] for s in rows[a + 1]['segs'])) and (rows[a]['segs'][0]['bbox'][0] < cuts[0] or a + 1 < b and (UNIT_RE.match(rows[a]['segs'][0]['text']) and not one(rows[a + 1])
                                                                                                   or rows[a + 1]['bbox'][1] - rows[a]['bbox'][3] > 0.9 * rows[a]['segs'][0]['size'])):
        a += 1
    while b > a and one(rows[b - 1]):
        s, p = rows[b - 1]['segs'][0], rows[b - 2] if b - 2 >= a else None
        if s['bbox'][0] >= cuts[0]:
            if s['bbox'][2] <= body_w + 1:
                break
        elif p is not None and s['bbox'][2] < cuts[0]:
            q = next((q for r in reversed(rows[max(a, b - 5):b - 1]) for q in r['segs'] if q['bbox'][0] < cuts[0]), None)
            if s['bbox'][1] < p['bbox'][3] - 0.25 * s['size'] or q is not None and abs(q['bbox'][0] - s['bbox'][0]) <= 1.5 and s['bbox'][1] - q['bbox'][1] <= 1.3 * s['size'] and _heavy(q) == _heavy(s) \
                    and abs(q['size'] - s['size']) < 0.3 and (s['text'].strip()[:1].islower() or ENDS_OPEN_RE.search(q['text'].strip())):
                break
        b -= 1
    return rows[a:b]


def _head_lines(G, rules, fills, sz):
    n = len(G.rows)
    ys = [_mid(r['bbox']) for r in G.rows]
    def above(y):
        return sum(1 for m in ys if m < y)
    for y, _ in rules:
        k = above(y)
        if 0 < k <= 5 and k < n:
            return k, 'rule'
        if k > 5:
            break
    for t, b in fills:
        k = above(b)
        if above(t) == 0 and 0 < k <= 5 and k < n:
            return k, 'fill'
    m = 0
    while m < n and all(_heavy(s) for s in G.rows[m]['segs']):
        m += 1
    if 0 < m <= 5 and m < n and sum(1 for r in G.rows[m:] for s in r['segs'] if _heavy(s)) <= 0.35 * sum(len(r['segs']) for r in G.rows[m:]):
        return m, 'bold'
    first = []
    for c in range(1, G.nc):
        e = [(i, d[c][1][0]['text']) for i, d in enumerate(G.L) if c in d and d[c][0] == c]
        f = [i for i, t in e if _figure(t)]
        if len(f) >= 2 and len(f) >= 0.6 * len([1 for i, _ in e if i >= f[0]]):
            first.append(f[0])
    if first:
        k = min(first)
        while k and _beside(G.rows[k - 1], G.rows[k]):
            k -= 1
        if k <= 5:
            return k, 'figures'
    return None, ''


def _header(L, hl, nc, ext, sz):
    ent = [(i, c, v[0], v[1]) for i in range(hl) for c, v in sorted(L[i].items())]
    box = lambda v: union_all(s['bbox'] for s in v)     # noqa: E731
    def joined(cells):
        d = {}
        for i, c, e, v in cells:
            d.setdefault(c, [c, []])
            d[c][0] = max(d[c][0], e)
            d[c][1] += v
        ks = sorted(d)
        for a, b in zip(ks, ks[1:]):
            d[a][0] = min(d[a][0], b - 1)
        return d
    full = [i for i in range(hl) if len(L[i]) == nc]
    best = None

    def wraps(u, v):
        b = v['text'].strip()
        return b[:1] in '([%' or b[:1].islower() or bool(ENDS_OPEN_RE.search(u['text'].strip()))
    for low in range(1, hl):
        lows = {}
        for i, c, e, v in ent:
            if i >= low and e == c:
                lows.setdefault(c, []).extend(v)
        first = [c for c in L[low] if L[low][c][0] == c]
        if len(first) < 2 or any(e > c for i, c, e, v in ent if i >= low):
            continue
        ups = [(i, c, e, v) for i, c, e, v in ent if i < low]
        lc = sorted(lows)
        x = {c: (min(box(lows[c])[0], ext[c][0]), max(box(lows[c])[2], ext[c][1])) for c in lc}
        alone = sum(min(min(abs(b[0] - ext[c][0]), abs(b[2] - ext[c][1]), abs(b[0] + b[2] - ext[c][0] - ext[c][1]) / 2) / sz, 2.0) + (3.0 if e > c else 0.0)
                    + (0.0 if c not in lows or wraps(v[-1], lows[c][0]) else 1.2) for i, c, e, v in ups for b in [box(v)])
        sols = [(0.0, -1, [])]
        for u in ups:
            b = box(u[3])
            new = []
            for cost, last, gr in sols:
                one = min((abs(b[0] - ext[c][0]), abs(b[2] - ext[c][1]), abs(b[0] + b[2] - ext[c][0] - ext[c][1]) / 2, c) [k] for c in range(u[1], u[2] + 1) for k in range(3))
                new.append((cost + (3.0 if u[2] > u[1] else 0.0 if u[1] not in lows or wraps(u[3][-1], lows[u[1]][0]) else 1.2) + min(one / sz, 2.0), max(last, u[1]), gr))
                for p in range(len(lc)):
                    for q in range(p + 1, len(lc)):
                        cs = lc[p:q + 1]
                        if cs[0] <= last or cs != list(range(cs[0], cs[-1] + 1)) or not cs[0] <= u[1] <= cs[-1] and not cs[0] <= u[2] <= cs[-1]:
                            continue
                        g0, g1 = x[cs[0]][0], x[cs[-1]][1]
                        l0, l1 = box(lows[cs[0]])[0], box(lows[cs[-1]])[2]
                        d = min(abs(b[0] + b[2] - g0 - g1) / 2, abs(b[0] + b[2] - l0 - l1) / 2, abs(b[0] - g0) + 0.5 * sz, abs(b[2] - g1) + 0.5 * sz, abs(b[0] - l0) + 0.5 * sz) / sz
                        m0, m1 = (sum(box(lows[c])[k] for k in (0, 2)) / 2 for c in (cs[0], cs[-1]))
                        r = abs((b[0] + b[2]) / 2 - (m0 + m1) / 2) / max(1.0, (m1 - m0) / 2)
                        d = min(d, 0.2 + 0.6 * r + max(0.0, r - 0.5) * 3)
                        new.append((cost + min(d, 4.0) + (0.4 if u[1] == u[2] else 0.0) + (0.3 if cs[0] == 0 else 0.0) + (3.0 if u[1] in lows and wraps(u[3][-1], lows[u[1]][0]) else 0.0), cs[-1], gr + [(u, cs)]))
            new.sort(key=lambda t: t[0])
            sols = new[:12]
        for cost, last, gr in sols:
            if gr:
                cov = {c for _, cs in gr for c in cs}
                cost += 0.8 * sum(1 for c in lc if c not in cov and any(c == e[1] for e in ups))
                cost += 0.7 * sum(1 for c in range(min(cov), max(cov)) if c not in cov and c in lows and not any(c == e[1] for e in ups))
                if cost < alone and (best is None or cost < best[0]):
                    best = (cost, low, gr, ups)
    if best is not None and best[0] <= 0.7 + 1.6 * len(best[2]):
        _, low, gr, ups = best
        cells, cov = [], set()
        for u, cs in gr:
            v = u[3] + [s for o in ups if o is not u and o[1] in cs and not any(o is g[0] for g in gr) for s in o[3]]
            cells.append((0, cs[0], 1, len(cs), v))
            cov |= set(cs)
            cells += [(1, c, 1, 1, [s for i, k, e, w in ent if i >= low and k == c for s in w]) for c in cs]
        rest = joined([e for e in ent if e[1] not in cov])
        if not any(c in cov for a, (b, _) in rest.items() for c in range(a, b + 1)):
            return cells + [(0, c, 2, e - c + 1, v) for c, (e, v) in rest.items()], 2
    if nc >= 3 and len(full) >= 2 and len(full) == hl:
        return [(i, c, 1, 1, v) for i, c, e, v in ent], hl
    return [(0, c, 1, e - c + 1, v) for c, (e, v) in joined(ent).items()], 1


def _label_groups(labs, bands):
    out, s = [], 0
    for t, b in labs:
        if s >= len(bands):
            return None
        m = (t + b) / 2
        e = min(range(s, len(bands)), key=lambda k: abs((bands[s][0] + bands[k][1]) / 2 - m))
        if abs((bands[s][0] + bands[e][1]) / 2 - m) > 0.3 * (bands[e][1] - bands[e][0]) + 1.5:
            return None
        out.append((s, e + 1))
        s = e + 1
    return out if s == len(bands) else None


def build(rows, x0, x1, body, edges, fills, make_seg, line, cap):
    sz = median([s['size'] for r in rows for s in r['segs']], body)
    for _ in range(4):
        gaps = _gaps(rows, sz) if len(rows) >= 3 else []
        if not gaps:
            return None
        cuts = [(a + b) / 2 for a, b in gaps]
        r2 = _trim(rows, cuts, x1)
        if len(r2) == len(rows):
            break
        rows = r2
    else:
        return None
    near = [b - a < 0.55 * sz for a, b in gaps]
    G = Grid(rows, cuts, make_seg, near)
    while G.nc > 2:
        cnt = [sum(1 for d in G.L if c in d) for c in range(G.nc)]
        c = min(range(G.nc), key=lambda c: cnt[c])
        if cnt[c] >= 2:
            break
        k = c if c < G.nc - 1 else c - 1
        cuts, near = [x for i, x in enumerate(cuts) if i != k], [x for i, x in enumerate(near) if i != k]
        G = Grid(rows, cuts, make_seg, near)
    nc, L = G.nc, G.L
    tx0, tx1 = min(r['bbox'][0] for r in G.rows), max(r['bbox'][2] for r in G.rows)
    ty0, ty1 = min(r['bbox'][1] for r in G.rows), max(r['bbox'][3] for r in G.rows)
    near = [(y, a, b) for y, a, b in edges if ty0 - sz <= y <= ty1 + sz and b > tx0 and a < tx1]
    rules = [q for q in _bounds_y(near, tx0, tx1, 0.6) if ty0 < q[0] < ty1]
    part = [q for q in _bounds_y(near, tx0, tx1, 0.25) if ty0 < q[0] < ty1]
    fl = [f for f in fills if f[3] > ty0 and f[1] < ty1 and f[2] > tx0 and f[0] < tx1]
    tops = {}
    for f in fl:
        tops.setdefault((round(f[1]), round(f[3])), []).append(f)
    bandf = [(min(f[1] for f in v), max(f[3] for f in v)) for v in tops.values() if sum(min(f[2], tx1) - max(f[0], tx0) for f in v) >= 0.6 * (tx1 - tx0)]
    bandf.sort()
    ys = [_mid(r['bbox']) for r in G.rows]
    hl, how = _head_lines(G, rules, bandf, sz)
    fy = [y for y, _ in part] + [y for f in bandf for y in f if ty0 + 1 < y < ty1 - 1]
    forced = {sum(1 for m in ys if m < y) for y in fy} - {0, len(ys)}
    inner = sorted(q for q in {sum(1 for m in ys if m < y) for y, _ in part} if q)
    width, room = {}, {}
    for c in range(nc):
        e = [s for d in L[hl or 0:] if c in d and d[c][0] == c for s in d[c][1]] or [s for d in L if c in d for s in d[c][1]]
        if not e:
            return None
        width[c] = max(s['bbox'][2] - s['bbox'][0] for s in e)
    left = [min([d[c][1][0]['bbox'][0] for d in L[hl or 0:] if c in d] or [0]) for c in range(nc)]
    for c in range(nc):
        room[c] = (left[c + 1] if c + 1 < nc else tx1) - left[c] - 1.0 * sz
    def run(a, cs):
        ix = [i for i in range(a, len(L)) if any(c in L[i] for c in cs)]
        if not ix:
            return [], 0.0, 'top', True
        f = set()
        for q in forced:
            k = sum(1 for i in ix if i < q)
            if 0 < k < len(ix):
                f.add(k)
        rul = {k for k in (sum(1 for i in ix if i < q) for q in inner) if 0 < k < len(ix)}
        for k, i in enumerate(ix):
            if len(L[i]) == 1 and 0 in L[i] and L[i][0][0] > 0 and 0 in cs:
                f |= {q for q in (k, k + 1) if 0 < q < len(ix)}
        T = [min(v[1][0]['bbox'][1] for c, v in L[i].items() if c in cs) for i in ix]
        E = [max(v[1][0]['bbox'][3] for c, v in L[i].items() if c in cs) for i in ix]
        bands, sc, mode, seen = part_rows([L[i] for i in ix], T, E, cs, width, room, sz, f, rul)
        return [[ix[k] for k in range(p, q)] for p, q in bands], sc, mode, seen
    allc = list(range(nc))
    if hl is None:
        bands, _, _, seen = run(0, allc)
        hl = bands[0][-1] + 1 if len(bands) >= 3 else 0
        bands = bands[1:] if hl else bands
        mode = 'top'
    if hl:
        bands, _, mode, seen = run(hl, allc)
    elif how:
        bands, _, mode, seen = run(0, allc)
    if len(bands) < 2:
        return None
    def filled(b, cs):
        return {c for i in b for c in L[i] if c in cs}
    groups, rest = None, allc[1:]
    full = [b for b in bands if len(filled(b, rest)) >= max(1, 0.7 * (nc - 1))]
    lab = [b for b in bands if 0 in filled(b, [0])]
    if lab and sum(1 for b in lab if any(_figure(s['text']) for i in b if 0 in L[i] for s in L[i][0][1])) > 0.3 * len(lab):
        lab = []
    blank = [b for b in full if not filled(b, [0])]
    if nc >= 3 and blank and lab:
        if 0 in filled(bands[0], [0]):
            st = []
            for k, b in enumerate(bands):
                if filled(b, [0]):
                    e = [L[i][0][1][0] for i in b if 0 in L[i]][0]
                    if st and k == st[-1][1][-1] + 1 and k and not _figure(e['text']):
                        u = [L[i][0][1][-1] for i in bands[k - 1] if 0 in L[i]]
                        if u and reads_on(u[-1], e, width[0], room[0], e['bbox'][1] - u[-1]['bbox'][1], sz) >= 1.0 and len(blank) >= 2:
                            st[-1][1].append(k)
                            continue
                    st.append([k, [k]])
            groups = [(a[0], (st[i + 1][0] if i + 1 < len(st) else len(bands)), [s for k in a[1] for j in bands[k] if 0 in L[j] for s in L[j][0][1]]) for i, a in enumerate(st)]
            if any(L[bands[a][0]].get(0, [0])[0] > 0 for a, _, _ in groups):
                groups = None
    ff = next((k for k, b in enumerate(bands) if len(filled(b, rest)) >= max(1, 0.7 * (nc - 1))), None)
    between = any(set(L[i]) == {0} and any(min(G.rows[i]['bbox'][3], G.rows[j]['bbox'][3]) - max(G.rows[i]['bbox'][1], G.rows[j]['bbox'][1]) > 0.2 * sz for j in (i - 1, i + 1) if hl <= j < len(L)) for i in range(hl, len(L)))
    late = ff is not None and not any(0 in L[i] for b in bands[:ff + 1] for i in b)
    if nc >= 3 and lab and (between or late):
        b2, _, m2, _ = run(hl, rest)
        li = [i for i in range(hl, len(L)) if 0 in L[i]]
        if b2 and len(li) < 1.5 * len(b2) and not any(L[i][0][0] > 0 for i in li):
            ext = [(min(v[1][0]['bbox'][1] for i in b for c, v in L[i].items() if c), max(v[1][-1]['bbox'][3] for i in b for c, v in L[i].items() if c)) for b in b2]
            blk = [[L[i][0][1][0]] for i in li]
            g2 = _label_groups([(v[0]['bbox'][1], v[-1]['bbox'][3]) for v in blk], ext) if len(blk) <= len(b2) else None
            if g2 is None:
                blk = []
                for i in li:
                    s = L[i][0][1][0]
                    if blk and s['bbox'][1] - blk[-1][-1]['bbox'][1] <= 1.35 * sz and reads_on(blk[-1][-1], s, width[0], room[0], s['bbox'][1] - blk[-1][-1]['bbox'][1], sz) > -1.0:
                        blk[-1].append(s)
                    else:
                        blk.append([s])
                g2 = _label_groups([(v[0]['bbox'][1], v[-1]['bbox'][3]) for v in blk], ext) if len(blk) < len(b2) else None
            if g2 and any(e - a > 1 for a, e in g2):
                bands, groups = b2, [(a, e, v) for (a, e), v in zip(g2, blk)]
    cells, occ = [], set()

    def put(r, c, rs, cs, segs):
        cs = min(cs, nc - c)
        while cs > 1 and any((q, c + cs - 1) in occ for q in range(r, r + rs)):
            cs -= 1
        if any((q, k) in occ for q in range(r, r + rs) for k in range(c, c + cs)):
            return False
        occ.update((q, k) for q in range(r, r + rs) for k in range(c, c + cs))
        ls = sorted(segs, key=lambda s: (round(s['bbox'][1]), s['bbox'][0]))
        cells.append({'r': r, 'c': c, 'rs': rs, 'cs': cs, 'bbox': union_all(s['bbox'] for s in ls), 'paras': [[line(s) for s in ls]]})
        return True
    nh = 0
    if hl:
        ext = []
        for c in range(nc):
            e = [s['bbox'] for d in L[hl:] if c in d and d[c][0] == c for s in d[c][1]]
            ext.append((min(b[0] for b in e), max(b[2] for b in e)) if e else (([tx0] + cuts)[c], (cuts + [tx1])[c]))
        head, nh = _header(L, hl, nc, ext, sz)
        for h in head:
            if not put(*h):
                return None
    if groups:
        for a, e, v in groups:
            if not put(nh + a, 0, e - a, 1, v):
                return None
    ntitle = 0
    for r, b in enumerate(bands):
        d = {}
        for i in b:
            for c, v in L[i].items():
                if groups and c == 0:
                    continue
                k = d.setdefault(c, [v[0], []])
                k[0] = max(k[0], v[0])
                k[1].extend(v[1])
        ks = sorted(d)
        for a, q in zip(ks, ks[1:]):
            d[a][0] = min(d[a][0], q - 1)
        if ks == [0] and not groups and not _figure(d[0][1][0]['text']) and r + 1 < len(bands) and len(filled(bands[r + 1], allc)) >= max(2, nc - 1):
            d[0][0] = nc - 1
            ntitle += 1
        for c in ks:
            if not put(nh + r, c, 1, d[c][0] - c + 1, d[c][1]):
                return None
    nr = nh + len(bands)
    ysr = {}
    for c in cells:
        if c['rs'] == 1:
            ysr[c['r']] = union_all([ysr[c['r']], c['bbox']]) if c['r'] in ysr else c['bbox']
    bnd = [tx0] + cuts + [tx1]
    holes = 0
    for r in range(nr):
        yb = ysr.get(r) or (0, ty0, 0, ty1)
        for k in range(nc):
            if (r, k) not in occ:
                holes += 1
                cells.append({'r': r, 'c': k, 'rs': 1, 'cs': 1, 'bbox': (bnd[k], yb[1], bnd[k + 1], yb[3]), 'paras': [], 'hole': True})
    cells.sort(key=lambda c: (c['r'], c['c']))
    t = {'bbox': (tx0, ty0, tx1, ty1), 'cells': cells, 'nrows': nr, 'ncols': nc, 'kind': 'aligned', 'nh': nh, '_seen': seen}
    if not plausible(t, G, bands, hl, how, cap, holes, ntitle, len(rules), sz):
        return None
    for c in cells:
        c['header'] = c['r'] < nh
    t['_segs'], t['_cuts'] = [s for r in rows for s in r['segs']], cuts
    return t


def only_labels(rows):
    blank = sum(1 for r in rows if r and all(WRITE_RE.match(x) for x in r))
    return blank > 0 and len(rows) - blank < 3


def _signs(v):
    return sum(1 for x in v if _figure(x)) >= 0.7 * len(v)


def plausible(t, G, bands, hl, how, cap, holes, ntitle, nrules, sz):
    nc, nb, nh = t['ncols'], len(bands), t['nh']
    txt = {}
    for c in t['cells']:
        x = ' '.join(l['text'] for p in c['paras'] for l in p).strip()
        if x:
            txt[(c['r'], c['c'])] = x
    fill = 1 - holes / max(1, nc * t['nrows'])
    t['_score'], t['_holes'] = 0.0, 1 - fill
    line_t = [' '.join(s['text'] for s in r['segs']) for r in G.rows]
    if sum(1 for x in line_t if TOC_ROW_RE.search(x)) >= 2 or fill < 0.5:
        return False
    ent = {c: [x for (r, k), x in sorted(txt.items()) if k == c and r >= nh] for c in range(nc)}
    if not ent[0] or sum(1 for v in ent.values() if v) < 2:
        return False
    drawn = how in ('rule', 'fill')
    lists = [c for c, v in ent.items() if v and sum(1 for x in v if LIST_RE.match(x) or list_marker(x)) >= 0.7 * len(v)]
    marks = [c for c, v in ent.items() if v and sum(1 for x in v if MARK_RE.match(x) or (list_marker(x + ' x') or '').strip() == x) >= 0.7 * len(v) and c + 1 < nc and not _signs(ent[c + 1])]
    if 0 in marks and (nc == 2 and any(c > 0 for c in lists) or not nh or not txt.get((0, 0)) or MARK_RE.match(txt[(0, 0)])):
        return False
    if len(lists) >= 2 and not cap or 0 in lists and nc == 2 and not _signs(ent[1]) or not drawn and 0 in marks or len(marks) >= 2 or 0 in lists and all(x[:1] in BULLETS for x in ent[0]):
        return False
    if sum(1 for x in ent[0] if CLAUSE_RE.match(x)) >= 0.6 * len(ent[0]) and (nc == 2 or not how) and median([len(x) for x in ent[1]], 0) > 12:
        return False
    if not cap and _on('pdftocform'):
        if only_labels([[x for (k, _), x in txt.items() if k == r] for r in range(t['nrows'])]):
            return False
    alltext = [x for x in txt.values()]
    if sum(1 for x in ent[nc - 1] if EQNUM_RE.match(x) or EQNUM_RE.match(x.split()[-1])) >= max(1, 0.5 * len(ent[nc - 1])) and not drawn:
        return False
    if sum(1 for x in alltext if MATH_RE.search(x)) > 0.25 * len(alltext) and not cap:
        return False
    if sum(1 for x in alltext if ARROW_RE.match(x)) >= max(2, 0.08 * len(alltext)):
        return False
    if sum(1 for x in ent[0] if CAP_RE.match(x)) >= max(3, 0.7 * len(ent[0])) or nc == 2 and sum(1 for x in ent[1] if SPAN_RE.match(x)) >= max(3, 0.6 * len(ent[1])):
        return False
    if not drawn and not cap and not any(_figure(x) for c in range(1, nc - 1) for x in ent[c]):
        last = ent[nc - 1]
        if _on('pdftocform'):
            last = [x for (r, k), x in sorted(txt.items()) if k == nc - 1 and r >= nh and any((r, c) in txt for c in range(nc - 1))]
        n = [int(x) for x in last if x.isdecimal() and len(x) <= 4]
        if len(n) >= 0.75 * len(last) and len(n) >= 3 and sum(1 for a, b in zip(n, n[1:]) if b >= a) >= 0.8 * (len(n) - 1) and n[-1] > n[0]:
            return False
    over = [c for c in t['cells'] if c['r'] >= nh and c['cs'] >= 2 and c['paras']]
    def sentence(c):
        x = txt.get((c['r'], c['c']), '')
        return x[:1].islower() or len(x) > 45 and (c['c'] > 0 or c['c'] + c['cs'] < nc or x[-1:] in '.,;' or len(x) > 110)
    if any(sentence(c) for c in over) or len(over) > max(1, 0.45 * nb):
        return False
    if sum(1 for c in range(nc) if len(ent[c]) + sum(1 for q in over if q['c'] < c < q['c'] + q['cs']) < max(2, 0.08 * nb)) >= max(1, 0.5 * nc):
        return False
    low = sum(1 for c in range(nc) if ent[c] and sum(1 for x in ent[c] if x[:1].islower()) > 0.5 * len(ent[c]) and median([len(x) for x in ent[c]], 0) > 14)
    if low >= 2 and not drawn and not cap:
        return False
    for c in range(1, nc):
        v = ent[c]
        if len(v) >= 4 and median([len(x) for x in v], 0) > 20 and sum(1 for a, b in zip(v, v[1:]) if b[:1].islower() and a[-1:] not in '.;:!?') >= 0.5 * (len(v) - 1) and not v[0][:1].islower():
            return False
    figs = [c for c in range(1, nc) if len(ent[c]) >= 2 and sum(1 for x in ent[c] if _figure(x) or QTY_RE.match(x)) >= 0.6 * len(ent[c])]
    if not cap and not drawn and sum(1 for x in ent[0] if _figure(x)) >= 0.6 * len(ent[0]) and fill < 0.8:
        return False
    al = []
    for c in range(nc):
        b = [q['bbox'] for q in t['cells'] if q['c'] == c and q['cs'] == 1 and q['r'] >= nh and q['paras']]
        if len(b) >= 2:
            al.append(max(max(sum(1 for q in b if abs(f(q) - f(p)) <= 1.5) for p in b) / len(b) for f in (lambda q: q[0], lambda q: q[2], lambda q: (q[0] + q[2]) / 2)))
    align = sum(al) / len(al) if al else 0.0
    long = sum(1 for c in range(nc) if ent[c] and median([len(x) for x in ent[c]], 0) > 60)
    signs = (1 if cap else 0) + (1 if drawn else 0) + (1 if how == 'bold' else 0) + (1 if figs else 0) + (1 if nb >= 4 and align >= 0.9 and fill >= 0.85 else 0) + (1 if nrules >= 2 else 0)
    if not figs and not cap and not drawn and not t.get('_seen', True) and sum(1 for d in G.L if len(d) == nc) >= 0.9 * len(G.L):
        signs -= 1
    many = [b for b in bands if len(b) >= 2]
    if nc >= 3 and align >= 0.8 and len(many) >= 2 and (t.get('_seen', False) and not drawn or len(many) >= 0.5 * nb and all(len(G.L[b[0]]) == nc for b in bands) and any(len(G.L[i]) < nc for b in many for i in b)):
        signs += 1
    s = -3.0
    s += min(nb, 6) * 0.35 + min(nc - 2, 3) * 0.8
    s += 2.0 * (align - 0.7) / 0.3 if align < 1 else 2.0
    s += 2.0 * (fill - 0.7) / 0.3
    s += {'rule': 2.0, 'fill': 2.0, 'bold': 1.2, 'figures': 0.6}.get(how, 0.0)
    s += min(len(figs), 2) * 0.9
    s += 1.6 if cap else 0.0
    s += 0.8 if nrules >= 2 else 0.0
    s -= 0.8 * max(0, long - (1 if nc > 2 else 0))
    t['_score'] = s
    return s >= 1.5 and signs >= 2 and (nb >= 3 or signs >= 3 or cap and drawn)


def _rows_of(t):
    d = {}
    for c in t['cells']:
        if c['paras'] and c['r'] >= t['nh']:
            d.setdefault(c['r'], []).append(c)
    return list(d.values())


def _caption(segs, t, sz):
    b = t
    for s in segs:
        q = s['bbox']
        if min(q[2], b[2] + 40) - max(q[0], b[0] - 40) > 0 and (0 <= b[1] - q[3] <= 3.5 * sz or 0 <= q[1] - b[3] <= 2.5 * sz) and CAP_RE.match(s['text']):
            return True
    return False


def _broken_rules(edges, bb):
    ys = []
    for y, a, b in sorted(e for e in edges if bb[1] - 12 <= e[0] <= bb[3] + 12 and e[2] > bb[0] and e[1] < bb[2]):
        k = next((v for v in reversed(ys) if abs(v[0] - y) <= 1.2 and a <= v[2] + 2 and b >= v[1] - 2), None)
        if k:
            k[1], k[2] = min(k[1], a), max(k[2], b)
        else:
            ys.append([y, a, b])
    ends = sorted({round(v[2], 1) for v in ys})
    w = bb[2] - bb[0]
    for x in ends:
        l, r = [v for v in ys if v[2] <= x + 1], [v for v in ys if v[1] >= x + 5]
        if len(l) < 2 or len(r) < 2 or len(l) + len(r) < len(ys) or not bb[0] + 0.2 * w < x < bb[2] - 0.2 * w:
            continue
        a, b, c, d = min(v[1] for v in l), max(v[2] for v in l), min(v[1] for v in r), max(v[2] for v in r)
        if a <= bb[0] + 12 and d >= bb[2] - 12 and all(sum(1 for v in q if v[2] - v[1] >= 0.9 * z) >= 2 for q, z in ((l, b - a), (r, d - c))):
            return (b + c) / 2
    return None


def _boxes_apart(t, edges_v, sz):
    b, n = t['bbox'], 0
    ext = {}
    for c in t['cells']:
        if c['paras'] and c['cs'] == 1:
            e = ext.get(c['c'], (1e9, -1e9))
            ext[c['c']] = (min(e[0], c['bbox'][0]), max(e[1], c['bbox'][2]))
    ks = sorted(ext)
    for p, q in zip(ks, ks[1:]):
        xs = sorted((e['x0'] + e['x1']) / 2 for e in edges_v if min(e['bottom'], b[3]) - max(e['top'], b[1]) >= 1.5 * sz and ext[p][1] - 4 <= e['x0'] <= ext[q][0] + 4)
        n += bool(xs) and xs[-1] - xs[0] >= 3
    return n >= max(1, 0.6 * (len(ks) - 1))


def _drawn(bb, art, segs):
    rects = []
    for k, b, f in art:
        if min(b[2], bb[2]) - max(b[0], bb[0]) <= 1 or min(b[3], bb[3]) - max(b[1], bb[1]) <= 1:
            continue
        w, h = b[2] - b[0], b[3] - b[1]
        if b[0] <= bb[0] - 3 and b[2] >= bb[2] + 3 and b[1] <= bb[1] - 3 and b[3] >= bb[3] + 3:
            continue
        if k in ('curve', 'image'):
            return True
        if h <= 2.5 or not f:
            continue
        if w <= 2.5:
            return True
        rects.append(b)
    if not rects:
        return False
    text = [b for b in rects if any(b[1] < _mid(s['bbox']) < b[3] and b[0] - 2 <= s['bbox'][0] <= b[2] for s in segs)]
    return any(not any(q[1] <= b[1] + 2 and q[3] >= b[3] - 2 for q in text) for b in rects)


def find_tables(segs, W, H, body, objs, edges_h, make_seg, line, cols=None, art=None, skip=(), edges_v=()):
    free = [s for s in segs if s['text'].strip() and not s.get('rotated') and not any(b[0] - 2 <= s['bbox'][0] and s['bbox'][2] <= b[2] + 2 and b[1] - 1 <= _mid(s['bbox']) <= b[3] + 1 for b in skip)]
    if cols is None:
        cols = page_cols(free, W)
    if _on('pdfscripts'):
        free = join_scripts(free)
    edges = [(e['top'], e['x0'], e['x1']) for e in edges_h]
    if edges:
        at = sorted((_mid(s['bbox']), s['bbox'][0], s['bbox'][2], 0.22 * (s['bbox'][3] - s['bbox'][1])) for s in free)
        ys = [m[0] for m in at]
        def struck(y, a, b):
            k = bisect_left(ys, y - 6)
            while k < len(at) and ys[k] <= y + 6:
                m, p, q, h = at[k]
                if abs(m - y) <= h and p - 3 <= a and b <= q + 3:
                    return True
                k += 1
            return False
        edges = [e for e in edges if not struck(*e)]
    fills = [o['bbox'] for o in objs if o.get('fill') and not o.get('white_fill') and o['bbox'][3] - o['bbox'][1] >= 4 and o['bbox'][2] - o['bbox'][0] >= 8]
    out, used = [], set()

    def take(zone, x0, x1, ok=None, depth=0):
        bb = union_all(r['bbox'] for r in zone)
        x = _broken_rules(edges, bb) if depth < 3 else None
        if x is not None:
            for side in (0, 1):
                z = lines_of([s for r in zone for s in r['segs'] if ((s['bbox'][0] + s['bbox'][2]) / 2 > x) == bool(side)])
                if len(z) >= 3:
                    take(z, x if side else x0, x1 if side else x, None, 3)
            return
        if _drawn(bb, art or [], [s for r in zone for s in r['segs']]):
            return
        t = build(zone, x0, x1, body, edges, fills, make_seg, line, _caption(free, bb, body))
        g = [b['bbox'][1] - a['bbox'][3] for a, b in zip(zone, zone[1:])]
        k = max(range(len(g)), key=lambda i: g[i])
        if g[k] > 1.5 * sorted(g)[len(g) // 2] + 0.3 * body and (t is None or t['_holes'] > 0.12 or ok is not None) and depth < 3 and len(zone) >= 5:
            part = [z for z in (zone[:k + 1], zone[k + 1:]) if len(z) >= 3]
            ts = [build(z, x0, x1, body, edges, fills, make_seg, line, _caption(free, union_all(r['bbox'] for r in z), body)) for z in part]
            ts = [q for q in ts if q is not None]
            if ts and (t is None or max(q['ncols'] for q in ts) > t['ncols'] or sum(q['_holes'] for q in ts) / len(ts) < 0.5 * t['_holes']):
                for z in part:
                    take(z, x0, x1, ok, depth + 1)
                return
        if t is not None and _boxes_apart(t, edges_v, body):
            return
        if t is not None and W > H and sum(1 for v in _rows_of(t) if min(c['bbox'][1] for c in v) > H * 11 / 12) >= t['nrows'] / 3:
            return
        if t is not None and (ok is None or ok(t)):
            t['_ids'] = _seg_ids(t['_segs'])
            used.update(t['_ids'])
            out.append(t)
    if cols:
        gl = [(p[1], q[0]) for p, q in zip(cols, cols[1:])]

        def text_beside(t):
            ext = {}
            for c in t['cells']:
                if c['paras'] and c['cs'] == 1 and c['r'] >= t['nh']:
                    ext.setdefault(c['c'], []).append(c)
            inside = {}
            for v in ext.values():
                a, b = min(c['bbox'][0] for c in v), max(c['bbox'][2] for c in v)
                for m, (p, q) in enumerate(cols):
                    if a >= p - 6 and b <= q + 6:
                        inside.setdefault(m, []).append((b - a, v))
            full = [m for m, v in inside.items() if len(v) == 1 and v[0][0] >= 0.8 * (cols[m][1] - cols[m][0]) and median([len(l['text']) for c in v[0][1] for p in c['paras'] for l in p], 0) >= 18]
            return bool(full) and any(len(v) >= 2 for v in inside.values())
        rows = lines_of([s for s in free if s['bbox'][0] >= cols[0][0] - 12 and s['bbox'][2] <= cols[-1][1] + 12])
        for z in _zones(rows, cols, body, H):
            def over(b):
                return any(b[0] < a - 3 and b[2] > c + 3 for a, c in gl)
            zb = union_all(r['bbox'] for r in z)
            n = sum(1 for r in z if any(over(s['bbox']) for s in r['segs']))
            f = [q for q in fills if q[1] >= zb[1] - 6 and q[3] <= zb[3] + 6 and over(q)] or [e for e in edges if zb[1] < e[0] < zb[3] and any(e[1] < a - 3 and e[2] > c + 3 for a, c in gl)]
            both = sum(1 for r in z if sum(1 for a, b in cols if any(a - 3 <= s['bbox'][0] <= b for s in r['segs'])) >= 2)
            if not n and not f and both >= max(3, 0.8 * len(z)):
                hit = 0
                for a, b in cols:
                    q = lines_of([s for r in z for s in r['segs'] if a - 6 <= s['bbox'][0] and s['bbox'][2] <= b + 6])
                    t = build(q, a, b, body, edges, fills, make_seg, line, False) if len(q) >= 3 else None
                    if t is not None:
                        lab = [min(v, key=lambda c: c['c'])['paras'][0][0]['text'] for v in _rows_of(t)]
                        hit += sum(1 for x in lab if _figure(x)) < 0.5 * len(lab)
                if hit >= 2:
                    continue
            if n or f or both >= max(3, 0.8 * len(z)):
                take(z, cols[0][0], cols[-1][1], lambda t: any(t['bbox'][0] < a - 3 and t['bbox'][2] > c + 3 for a, c in gl) and not text_beside(t))
        mid = [cols[0][0] - 24] + [(p + q) / 2 for p, q in gl] + [W]
        parts = [(a, b, [s for s in free if mid[k] <= s['bbox'][0] < mid[k + 1] and s['bbox'][2] <= (cols[k + 1][0] - 2 if k + 1 < len(cols) else W)]) for k, (a, b) in enumerate(cols)]
    elif free:
        xs = sorted(s['bbox'][0] for s in free)
        x0 = next((x for x, y in zip(xs, xs[1:]) if y - x <= 2), xs[0])
        x1 = max(s['bbox'][2] for s in free)
        parts = [(x0, x1, free)]
    else:
        parts = []
    def goes_over(t):
        b = t['bbox']
        k = next((k for k, (p, q) in enumerate(cols) if b[0] < q and b[2] > p), None)
        if k is None:
            return False
        ys = sorted({round(c['bbox'][1]) for c in t['cells'] if c['paras']})
        for m in (k - 1, k + 1):
            if 0 <= m < len(cols):
                side = [s for s in free if s['bbox'][0] >= cols[m][0] - 12 and s['bbox'][2] <= cols[m][1] + 12 and b[1] - 2 <= _mid(s['bbox']) <= b[3] + 2]
                at = [[s for s in side if abs(s['bbox'][1] - y) <= 1.2] for y in ys]
                hit = [min(v, key=lambda s: s['bbox'][0]) for v in at if v]
                if len(ys) >= 4 and len(hit) >= 0.75 * len(ys):
                    if sum(1 for s in (hit if m > k else [min(v, key=lambda c: c['bbox'][0])['paras'][0][0] for v in _rows_of(t)]) if _data(s['text'].split()[0]) or _figure(s['text'])) >= 0.6 * len(hit):
                        return True
        return False
    def over_break(ps, nx, a, b, x2):
        za = _zones(lines_of(ps), [(a, b)], body, H)
        zb = _zones(lines_of(nx), [(x2, x2 + b - a)], body, H)
        if not za or not zb:
            return False
        z, y = za[-1], zb[0]
        end, top = z[-1]['bbox'][3], y[0]['bbox'][1]
        if any(s['bbox'][1] > end + 1 and s['bbox'][3] < H * 11 / 12 for s in ps) or any(s['bbox'][3] < top - 1 and s['bbox'][1] > H / 12 and s['bbox'][0] >= x2 - 3 and s['bbox'][1] > min(q['bbox'][1] for q in ps) - 3 for s in nx):
            return False
        one = build(z, a, b, body, edges, fills, make_seg, line, _caption(free, union_all(r['bbox'] for r in z), body))
        if one is None or goes_over(one):
            return False
        dx, step = x2 - a, sorted(q['bbox'][1] - p['bbox'][1] for p, q in zip(z, z[1:]))
        dy = end + max(2.0, step[len(step) // 2] - (z[-1]['bbox'][3] - z[-1]['bbox'][1])) - top
        cuts, rows = one['_cuts'], []
        head = [' '.join(s['text'] for s in r['segs']) for r in z[:6]]
        h = 0
        while h < min(4, len(y)) and ' '.join(s['text'] for s in y[h]['segs']) in head:
            h += 1
        for r in y[h:]:
            segs = []
            for s in r['segs']:
                q = dict(s, bbox=(s['bbox'][0] - dx, s['bbox'][1] + dy, s['bbox'][2] - dx, s['bbox'][3] + dy), _of=s)
                if s.get('_chars'):
                    q['_chars'] = [dict(c, x0=c['x0'] - dx, x1=c['x1'] - dx, top=c['top'] + dy, bottom=c['bottom'] + dy) for c in s['_chars']]
                segs.append(q)
            if any(s['bbox'][0] < c - 1 and s['bbox'][2] > c + 1 for s in segs for c in cuts) and len(segs) < 2:
                break
            rows.append({'y': r['y'] + dy, 'segs': segs, 'bbox': union_all(s['bbox'] for s in segs)})
        n = len(rows)
        while n >= 1:
            t = build(z + rows[:n], a, b, body, edges, fills, make_seg, line, True)
            if t is not None and t['ncols'] == one['ncols'] and t['nrows'] > one['nrows'] and max(abs(p - q) for p, q in zip(t['_cuts'], cuts)) <= 1.2 * body:
                low = max(s['bbox'][3] for s in t['_segs'])
                if n < len(rows) and low >= rows[n]['bbox'][1] - 0.5:
                    return False
                t['bbox'] = one['bbox']
                t['_ids'] = _seg_ids(t['_segs']) | _seg_ids(s for r in y[:h] for s in r['segs'])
                used.update(t['_ids'])
                out.append(t)
                for w in za[:-1]:
                    take(w, a, b, lambda t: not goes_over(t))
                return True
            n -= 1
        return False
    def left(segs):
        return [s for s in segs if used.isdisjoint(_seg_ids([s]))]
    for a, b, p in parts:
        ps = left(p)
        k = next((k for k, c in enumerate(cols or ()) if c[0] == a), 0)
        if cols and k + 1 < len(cols):
            joined = over_break(ps, left(parts[k + 1][2]), a, b, parts[k + 1][0])
            if joined:
                continue
        for z in _zones(lines_of(left(p)), [(a, b)], body, H):
            take(z, a, b, (lambda t: not goes_over(t)) if cols else None)
    return out, cols


def _cell_lines(t):
    return [[l for p in c.get('paras') or () for l in p if l['text'].strip()] for c in t['cells']]


def quality(t):
    bad, n, letters = 0.0, 0, 0
    lines = _cell_lines(t)
    first = {}
    for c, ls in zip(t['cells'], lines):
        if ls and c['r']:
            first.setdefault(c['c'], []).append(ls[0]['text'].strip()[:1].islower())
    caps = {c for c, v in first.items() if sum(v) <= 0.6 * len(v)}
    up = {(c['r'], c['c']): ls[-1]['text'].strip() for c, ls in zip(t['cells'], lines) if ls}
    for c, ls in zip(t['cells'], lines):
        n += 1
        if not ls:
            bad += 0.4
            continue
        letters += sum(len(l['text'].replace(' ', '')) for l in ls)
        fused = any(min(a['bbox'][3], b['bbox'][3]) - max(a['bbox'][1], b['bbox'][1]) > 0.5 * min(a['bbox'][3] - a['bbox'][1], b['bbox'][3] - b['bbox'][1]) for i, a in enumerate(ls) for b in ls[i + 1:])
        for l in ls:
            w = l['text'].split()
            fused = fused or len(w) >= 2 and sum(1 for x in w if _data(x)) >= 2 and all(_data(x) or not any(ch.isalpha() for ch in x) for x in w)
        if fused or sum(1 for l in ls if _figure(l['text'])) >= 2:
            bad += 1.5
        elif c['c'] in caps and c['r'] > 1 and ls[0]['text'].strip()[:1].islower() and up.get((c['r'] - 1, c['c']), '.')[-1:] not in '.;:':
            bad += 0.8
    return max(0.0, 1 - bad / max(1, n)), letters


def referee(new, old):
    key = lambda t: {(round(l['bbox'][0]), round(l['bbox'][1])) for ls in _cell_lines(t) for l in ls}     # noqa: E731
    kn, ko = [key(t) for t in new], [key(t) for t in old]
    comp = list(range(len(new) + len(old)))
    def root(a):
        while comp[a] != a:
            a = comp[a]
        return a
    for i, a in enumerate(kn):
        for j, b in enumerate(ko):
            if len(a & b) >= 2:
                comp[root(i)] = root(len(new) + j)
    groups = {}
    for i in range(len(comp)):
        groups.setdefault(root(i), []).append(i)
    keep_n, keep_o = [], []
    for g in groups.values():
        a, b = [new[i] for i in g if i < len(new)], [old[i - len(new)] for i in g if i >= len(new)]
        if a and b:
            va, vb = (sum(q * n for q, n in map(quality, v)) for v in (a, b))
            if va > 1.005 * vb:
                b = []
            else:
                a = []
        keep_n += a
        keep_o += b
    return keep_n, keep_o
