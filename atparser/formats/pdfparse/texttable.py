"""Recovers the grid of tables without row rules from the text."""
import re

from .geom import cluster_vals, list_marker, median, union_all, v_overlap

NUM_RE = re.compile(r'^[\s\-–+±()%.,:/~△▲▼*\d원명건개년월일세호$€£¥]+$')


OPEN_RE = re.compile(r'[-~–,]\s*$')


TOC_ROW_RE = re.compile(r'(?:\s*[.\u2026\u00b7]){5,}\s*(?:\d{1,4}|[ivxlc]{1,6})?\s*$', re.I)
YEAR_RE = re.compile(r'^\s*(?:19|20)\d\d(?:\s*[/\u2013-]\s*\d{2,4})?\s*$')


BULLETS = '\u2022\u00b7\u2219\u25cf\u25cb\u25e6\u25aa\u25ab\u25a0\u25a1\u25c6\u25c7\u25b6\u25b7\u2023\u2756\u27a2\u2713\u2714'


def no_table(rows, bounds, nhead):
    toc = sum(1 for r in rows if any(TOC_ROW_RE.search(s['text']) and len(s['text']) > 8 for s in r['segs']))
    if toc >= 3 and toc >= len(rows) / 3:
        return True
    cols, body = {}, rows[nhead:]
    while body and len(body[0]['segs']) == 1 and body[0]['segs'][0]['text'].strip()[:1] not in BULLETS:
        body = body[1:]
    for r in body:
        for s in r['segs']:
            cols.setdefault(_col_of(bounds, s['bbox'][0] + 0.5), []).append(s['text'].strip())
    if not cols:
        return False
    return 0 in cols and all(t in BULLETS for t in cols[0]) or all(t[:1] in BULLETS for v in cols.values() for t in v)


EQNUM_RE = re.compile(r'^\(\s*[A-Z]?\.?\d{1,3}(?:\.\d{1,3})*\s?[a-z]?\s*\)$')
_MATH_RE = re.compile('[=\u2202\u222b\u222e\u2211\u220f\u221a\u2207\u2264\u2265\u221e\u2208\u2192\u27e8\u27e9\ufe00\ufe01\u239b-\u23b3]|[\U0001d400-\U0001d7ff]')


def equation(t):
    tx = {}
    for c in t['cells']:
        x = ' '.join(l['text'] for p in c.get('paras', []) for l in p).strip()
        if x:
            tx[(c['r'], c['c'])] = x
    if not tx:
        return False
    num = {k for k, x in tx.items() if EQNUM_RE.match(x)}
    rest = {k: x for k, x in tx.items() if k not in num}
    if num and len({c for _, c in rest}) <= 1 and len(num) <= max(1, t['nrows'] // 2):
        return True
    if not num and any(re.search(r'[^\W\d_]{4,}', x) for x in rest.values()):
        return False
    math = [k for k, x in rest.items() if _MATH_RE.search(x)]
    plain = sum(1 for x in rest.values() if is_num(x) and not re.fullmatch(r'\d', x))
    head = [k for k in rest if k[0] == 0]
    return bool(rest) and len(math) >= 0.5 * len(rest) and plain <= 0.2 * len(rest) and (t['nrows'] <= 3 or bool(num) or any(k in math for k in head))


def eq_lines(rows, make_seg):
    out = []
    for r in rows:
        ch = [c for s in sorted(r['segs'], key=lambda s: s['bbox'][0]) for c in s.get('_chars') or ()]
        if len(r['segs']) == 1 or not all(s.get('_chars') for s in r['segs']):
            out.extend(r['segs'])
        else:
            m = make_seg(ch)
            out.extend([m] if m else r['segs'])
    return out


def first_figures(rows, nhead, bounds):
    for r in range(1, nhead):
        segs = rows[r]['segs']
        tail = segs if is_num(segs[0]['text']) else segs[1:]
        if len(segs) >= 2 and tail and all(is_num(s['text']) for s in tail) and not all(YEAR_RE.match(s['text']) for s in tail) \
                and not any(s['text'].strip()[:1] in '(<' for s in tail):
            return r
    return nhead


def goes_on(a, b):
    t, p = b.strip(), a.strip()
    return t[:1].islower() or t[:1] in '([' or ord(t[:1] or ' ') >= 0x1100 or p[-1:] in '-\u2010\u2013/,&(' or bool(re.search(r'\b(?:of|the|and|or|for|in|to|by|with|per|a|an)$', p))


def is_num(t):
    return bool(NUM_RE.match(t)) and any(ch.isdigit() for ch in t)


def _mid(b):
    return (b[1] + b[3]) / 2


def _col_of(bounds, x):
    for i, (a, b) in enumerate(bounds):
        if x <= b:
            return i
    return len(bounds) - 1


def _span(bounds, s):
    b = s['bbox']
    w = b[2] - b[0]
    c0 = _col_of(bounds, b[0] + min(0.5 + 0.05 * w, 0.5 * w))
    return c0, max(c0, _col_of(bounds, b[2] - min(0.5 + 0.05 * w, 0.5 * w)))


def merge_split_cols(rows, bounds):
    bounds = list(bounds)
    i = 0
    while i + 1 < len(bounds) and len(bounds) > 2:
        fa, fb = set(), set()
        for r, row in enumerate(rows):
            for s in row['segs']:
                c0, c1 = _span(bounds, s)
                if c0 <= i <= c1:
                    fa.add(r)
                if c0 <= i + 1 <= c1:
                    fb.add(r)
        if fa and fb and not fa & fb:
            up, lo = (fa, fb) if max(fa) < min(fb) else ((fb, fa) if max(fb) < min(fa) else (None, None))
            if up and len(up) <= 2 and max(up) <= 2 and len(lo) >= 2:
                bounds[i:i + 2] = [(bounds[i][0], bounds[i + 1][1])]
                continue
        i += 1
    return bounds


def merge_loose_cols(rows, nhead, bounds, sz):
    bounds = list(bounds)
    for i in range(len(bounds) - 1, 0, -1):
        if any(_span(bounds, s)[0] <= i <= _span(bounds, s)[1] for r in rows[:nhead] for s in r['segs']):
            continue
        ent = []
        for r in rows[nhead:]:
            ss = sorted(r['segs'], key=lambda s: s['bbox'][0])
            k = next((k for k, s in enumerate(ss) if _span(bounds, s)[0] == i), None)
            if k is not None:
                ent.append((ss[k]['bbox'][0], ss[k - 1] if k else None, ' '.join(s['text'] for s in ss[k:] if _span(bounds, s)[0] == i)))
        if len(ent) < 3 or any(p is None or _span(bounds, p)[0] != i - 1 for _, p, _ in ent) or sum(1 for _, _, t in ent if is_num(t)) > 0.4 * len(ent):
            continue
        gap = max(x - p['bbox'][2] for x, p, _ in ent)
        if gap <= sz or gap <= 2.5 * sz and max(sum(1 for y, _, _ in ent if abs(y - x) <= 1.5) for x, _, _ in ent) <= 0.5 * len(ent):
            bounds[i - 1:i + 1] = [(bounds[i - 1][0], bounds[i][1])]
    return bounds


def order_cols(rows, nhead, x0, x1):
    if not 0 < nhead < len(rows):
        return None
    k = len(rows[nhead - 1]['segs'])
    multi = [r for r in rows[nhead:] if len(r['segs']) >= 2]
    full = [r for r in multi if len(r['segs']) == k]
    if k < 3 or not full or (len(full) < 2 and len(multi) > 1) or any(len(r['segs']) > k for r in multi):
        return None
    full.append(rows[nhead - 1])
    lo = [min(r['segs'][i]['bbox'][0] for r in full) for i in range(k)]
    hi = [max(r['segs'][i]['bbox'][2] for r in full) for i in range(k)]
    if any(hi[i] >= lo[i + 1] for i in range(k - 1)):
        return None
    cuts = [(hi[i] + lo[i + 1]) / 2 for i in range(k - 1)]
    rest = [s['bbox'] for r in rows[nhead:] if len(r['segs']) != k for s in r['segs']]
    if sum(1 for b in rest if any(b[0] + 1 < c < b[2] - 1 for c in cuts)) > 0.1 * len(rest):
        return None
    out, a = [], x0
    for c in cuts + [x1]:
        out.append((a, c))
        a = c
    return out


def split_aligned(rows, make_seg):
    edges = [sorted(s['bbox'][0] for s in r['segs']) for r in rows]
    out = []
    for i, r in enumerate(rows):
        segs, cut = [], False
        for s in r['segs']:
            ch = s.get('_chars')
            groups, prev = [[]], None
            for c in ch or ():
                if c['text'].strip():
                    if prev is not None and c['x0'] - prev['x1'] >= 0.6 * max(3.0, min(prev['size'], c['size'])) \
                            and sum(1 for k, e in enumerate(edges) if k != i and any(abs(x - c['x0']) <= 1.5 for x in e)) >= 2:
                        groups.append([])
                    prev = c
                groups[-1].append(c)
            if len(groups) > 1:
                segs.extend(x for x in (make_seg(g) for g in groups) if x)
                cut = True
            else:
                segs.append(s)
        out.append({'bbox': r['bbox'], 'segs': segs} if cut else r)
    return out


def split_at_bounds(rows, bounds, make_seg):
    xs = [b[1] for b in bounds[:-1]]
    out = []
    for r in rows:
        segs = []
        for s in r['segs']:
            ch = s.get('_chars')
            if not ch or not any(s['bbox'][0] < x < s['bbox'][2] for x in xs):
                segs.append(s)
                continue
            vis = [c for c in ch if c['text'].strip()]
            gaps = sorted(b['x0'] - a['x1'] for a, b in zip(vis, vis[1:]) if b['x0'] - a['x1'] >= 0.15 * max(3.0, min(a['size'], b['size'])))
            least = 1.3 * gaps[len(gaps) // 2] if len(gaps) >= 4 else 0
            groups, prev = [[]], None
            for c in ch:
                if c['text'].strip():
                    if prev is not None and c['x0'] - prev['x1'] >= max(least, 0.36 * max(3.0, min(prev['size'], c['size']))) and any(
                            prev['x1'] - 0.5 < x < c['x0'] + 0.5 or prev['x0'] + 0.5 * (prev['x1'] - prev['x0']) < x < c['x0'] + 0.5 * (c['x1'] - c['x0']) for x in xs):
                        groups.append([])
                    prev = c
                groups[-1].append(c)
            segs.extend([x for x in (make_seg(g) for g in groups) if x] if len(groups) > 1 else [s])
        out.append({'bbox': r['bbox'], 'segs': segs})
    return out


def _wraps(a, b, right, sz):
    t = b['text'].split()
    if not t:
        return False
    w = _letters(b['text'].strip())
    cw = (b['bbox'][2] - b['bbox'][0]) / max(1.0, w)
    return a['bbox'][2] + (_letters(t[0]) + 0.5) * cw >= right - 0.4 * sz


def _letters(t):
    return sum(1.5 if c in 'mwMW' else 0.55 if c in "iljtfrI .,:;'|()" else 1.8 if ord(c) >= 0x1100 else 1.0 for c in t)


def one_row(cols, right, sz):
    many = False
    for c, v in cols.items():
        v = sorted(v, key=lambda s: s['bbox'][1])
        for a, b in zip(v, v[1:]):
            many = True
            if (is_num(a['text']) or is_num(b['text'])) and not OPEN_RE.search(a['text']):
                return False
            if b['bbox'][1] - a['bbox'][1] > 1.75 * sz or not _wraps(a, b, right.get(c, a['bbox'][2]), sz):
                return False
    return many


def _head_rows(rows, nhead, nc, bounds):
    segs = [s for r in rows[:nhead] for s in r['segs']]
    lines = []
    ext = [None] * nc
    for r in rows[nhead:]:
        for s in r['segs']:
            c0, c1 = _span(bounds, s)
            if c0 == c1:
                b = s['bbox']
                ext[c0] = (min(ext[c0][0], b[0]), max(ext[c0][1], b[2])) if ext[c0] else (b[0], b[2])
    for r in rows[:nhead]:
        d = {}
        if len(r['segs']) == nc and not any(i != c and ext[c] and min(ext[c][1], s['bbox'][2]) - max(ext[c][0], s['bbox'][0]) > 0
                                            for i, s in enumerate(r['segs']) for c in range(nc)):
            lines.append((_mid(r['bbox']), {i: [i, [s]] for i, s in enumerate(r['segs'])}))
            continue
        for s in r['segs']:
            c0, c1 = _span(bounds, s)
            while c1 > c0 and ext[c0] and abs(ext[c0][0] - s['bbox'][0]) <= 2 and ext[c1] and s['bbox'][2] < ext[c1][0]:
                c1 -= 1
            d.setdefault(c0, [c1, []])
            d[c0][0] = max(d[c0][0], c1)
            d[c0][1].append(s)
        ks = sorted(d)
        for a, b in zip(ks, ks[1:]):
            d[a][0] = min(d[a][0], b - 1)
        lines.append((_mid(r['bbox']), d))
    allc = [c for _, d in lines for c in d]
    if not nhead:
        return [], 0
    if nhead >= 2 and len(rows[0]['segs']) == 1:
        s = rows[0]['segs'][0]
        w = bounds[-1][1] - bounds[0][0]
        if abs((s['bbox'][0] + s['bbox'][2]) - (bounds[0][0] + bounds[-1][1])) <= 0.12 * w and any(len(r['segs']) >= 2 for r in rows[1:nhead]):
            rest, k = _head_rows([rows[i] for i in range(1, len(rows))], nhead - 1, nc, bounds)
            if rest is None:
                return None, 0
            return [(0, 0, 1, nc, [s])] + [(r + 1, c, rs, cs, v) for r, c, rs, cs, v in rest], k + 1
    if nhead == 1 or not segs:
        return [(0, c, 1, v[0] - c + 1, v[1]) for _, d in lines for c, v in d.items()], 1
    first, last = lines[0][1], lines[-1][1]
    def run_on(a, b):
        ks = [c for c in b if c in a]
        return 2 * sum(1 for c in ks if goes_on(' '.join(s['text'] for s in a[c][1]), ' '.join(s['text'] for s in b[c][1]))) >= max(1, len(ks))
    if nc >= 3 and sum(1 for _, d in lines if len(d) == nc) >= 2 and not any(run_on(a, b) for (_, a), (_, b) in zip(lines, lines[1:])):
        return [(r, c, 1, v[0] - c + 1, v[1]) for r, (_, d) in enumerate(lines) for c, v in d.items()], nhead
    if all(v[0] == c for _, d in lines for c, v in d.items()) and set(last) <= {c for _, d in lines[:-1] for c in d}:
        cells = {}
        for _, d in lines:
            for c, v in d.items():
                cells.setdefault(c, []).extend(v[1])
        return [(0, c, 1, 1, v) for c, v in cells.items()], 1
    if len(set(allc)) < nc - 1 and nhead > 3:
        return None, 0
    low = {c: v for c, v in last.items() if v[0] == c}
    if len(low) != len(last) or len(low) < 2:
        return None, 0
    up, solo = {}, {}
    for _, d in lines[:-1]:
        for c, v in d.items():
            (up if any(k in low for k in range(c, v[0] + 1)) else solo).setdefault(c, [c, []])[1].extend(v[1])
            if v[0] > c:
                (up if c in up else solo)[c][0] = v[0]
    out = [(0, c, 2, v[0] - c + 1, v[1]) for c, v in solo.items()]
    runs, cur = [], []
    for c in range(nc):
        if c in low:
            cur.append(c)
        elif cur:
            runs.append(cur)
            cur = []
    if cur:
        runs.append(cur)
    for run in runs:
        ks = sorted(c for c in up if run[0] <= c <= run[-1])
        if not ks:
            out.extend((0, c, 2, 1, low[c][1]) for c in run)
            continue
        while run and run[0] < ks[0] and len(run) > len(ks) and (len(run) - 1) % len(ks) == 0 and len(run) % len(ks):
            out.append((0, run[0], 2, 1, low[run[0]][1]))
            run = run[1:]
        if len(run) % len(ks) == 0:
            g = len(run) // len(ks)
            parts = [run[i * g:(i + 1) * g] for i in range(len(ks))]
        else:
            ctr = [sum((s['bbox'][0] + s['bbox'][2]) / 2 for s in up[k][1]) / len(up[k][1]) for k in ks]
            parts = [[] for _ in ks]
            for c in run:
                m = (bounds[c][0] + bounds[c][1]) / 2
                parts[min(range(len(ks)), key=lambda i: abs(ctr[i] - m))].append(c)
        if any(not p for p in parts) or any(not p[0] <= k <= p[-1] for p, k in zip(parts, ks)):
            return None, 0
        for p, k in zip(parts, ks):
            out.append((0, p[0], 1, len(p), up[k][1]))
            out.extend((1, c, 1, 1, low[c][1]) for c in p)
    return out, 2


def _span_labels(items, c, pitch):
    rows = [i for i, (y, d) in enumerate(items) if set(d) - {c}]
    labs = [i for i, (y, d) in enumerate(items) if c in d]
    if not rows or not labs or len(labs) >= len(rows):
        return None
    only = [i for i in labs if not set(items[i][1]) - {c}]
    if not only and rows[0] == labs[0]:
        return None
    out, s = [], 0
    for li in labs:
        if s >= len(rows):
            return None
        y0, yl = items[rows[s]][0], items[li][0]
        e = min(range(s, len(rows)), key=lambda k: abs(items[rows[k]][0] - (2 * yl - y0)))
        if abs(items[rows[e]][0] - (2 * yl - y0)) > 0.35 * pitch or yl < y0 - 0.35 * pitch:
            return None
        if any(rows[k] != li and c in items[rows[k]][1] for k in range(s, e + 1)):
            return None
        out.append((s, e - s + 1, items[li][1][c]))
        s = e + 1
    return out if s == len(rows) else None


def many_rows(rows, bands, bounds, sz, texts=True):
    right = {}
    for r in rows:
        for s in r['segs']:
            c0, c1 = _span(bounds, s)
            if c0 == c1:
                right[c0] = max(right.get(c0, 0), s['bbox'][2])
    def lines():
        for b0, b1 in bands:
            prev = {}
            for r in rows:
                if b0 <= _mid(r['bbox']) <= b1:
                    first = {}
                    for s in r['segs']:
                        c = _span(bounds, s)[0]
                        if c not in first:
                            first[c] = (prev.get(c), s)
                        prev[c] = s
                    yield b0, first
    p0 = min([s['bbox'][1] - p['bbox'][1] for _, f in lines() for p, s in f.values() if p is not None and s['bbox'][1] - p['bbox'][1] >= 0.8 * sz], default=0)
    strong, new, titled, grouped = 0, {}, {}, 0
    for b, first in lines():
        titled.setdefault(b, list(first) == [0])
        n, fig, txt, own, low = 0, False, False, 0, 0
        for c, (p, s) in first.items():
            if p is None:
                continue
            two = is_num(s['text']) and is_num(p['text'])
            far = s['bbox'][1] - p['bbox'][1] > 1.3 * p0
            on = goes_on(p['text'], s['text'])
            own, low = own + (not on), low + on
            if far or not on and (two or not _wraps(p, s, right.get(c, p['bbox'][2]), sz)):
                n += 1
                fig, txt = fig or two, txt or not two
        lead = 0 in first and len(first) >= len(bounds) - 1
        opens = lead and (n >= 2 or own >= 2 and low <= 1)
        new[b] = new.get(b, 0) + opens
        grouped += opens and titled[b]
        strong += n >= 3 and fig and txt and lead
    if texts and (strong >= 2 or grouped >= 3 or any(v >= 3 for v in new.values())):
        return True
    for b0, b1 in bands:
        xs = [s['bbox'][2] for r in rows if b0 <= _mid(r['bbox']) <= b1 for s in r['segs'] if is_num(s['text'])]
        if any(sum(1 for y in xs if abs(y - x) <= 2) >= 3 for x in xs):
            return True
    return False


def join_wrapped(t, sz):
    cells = [c for c in t['cells'] if c.get('paras')]
    if any(c['rs'] > 1 or c['cs'] > 1 for c in cells):
        return
    byrow = {}
    for c in cells:
        byrow.setdefault(c['r'], []).append(c)
    right = {}
    for c in cells:
        right[c['c']] = max(right.get(c['c'], 0), c['bbox'][2])
    gone = []
    for r in range(2, t['nrows']):
        cs = byrow.get(r, [])
        up = [c for c in byrow.get(r - 1, []) if cs and c['c'] == cs[0]['c']]
        if len(cs) != 1 or not up or len(byrow[r - 1]) < 2:
            continue
        c, u = cs[0], up[0]
        a, b = u['paras'][-1][-1], c['paras'][0][0]
        if (b['text'].strip()[:1].islower() and a['text'].strip()[-1:] not in ('.', ':', ';', '!', '?') and not is_num(a['text']) and abs(a['bbox'][0] - b['bbox'][0]) <= 2
                and b['bbox'][1] - a['bbox'][1] <= 1.75 * sz and _wraps(a, b, right[c['c']], sz)):
            u['paras'][-1].extend(l for p in c['paras'] for l in p)
            u['bbox'] = union_all([u['bbox'], c['bbox']])
            byrow[r] = byrow[r - 1]
            gone.append(r)
    if gone:
        t['cells'] = [c for c in t['cells'] if c['r'] not in gone]
        for c in t['cells']:
            c['r'] -= sum(1 for g in gone if g < c['r'])
        t['nrows'] -= len(gone)


def _centred_row(L, nc, sz, right):
    cols = {}
    for d, w in L:
        for c, v in d.items():
            if w[c] != c:
                return False
            cols.setdefault(c, []).extend(v)
    if len(cols) != nc or not one_row(cols, right, sz):
        return False
    ones = [_mid(v[0]['bbox']) for v in cols.values() if len(v) == 1]
    many = [sorted(_mid(s['bbox']) for s in v) for v in cols.values() if len(v) > 1]
    return any(len(v) % 2 == 0 and abs((v[0] + v[-1]) / 2 - y) <= 0.25 * sz for v in many for y in ones)


def grid_table(rows, bounds, sz, nhead, line, kind, make_seg, rules=()):
    n0 = len(bounds)
    bounds = merge_split_cols(rows, bounds)
    if nhead:
        bounds = merge_loose_cols(rows, nhead, bounds, sz)
    nc = len(bounds)
    changed = nc != n0
    nhead = first_figures(rows, nhead, bounds)
    r2 = split_at_bounds(rows, bounds, make_seg)
    if sum(len(r['segs']) for r in r2) != sum(len(r['segs']) for r in rows):
        rows, changed = r2, True
    if nc < 2 or len(rows) < 3 or nhead >= len(rows):
        return None
    body = rows[nhead:]
    L = []
    for r in body:
        d, w = {}, {}
        for s in r['segs']:
            c0, c1 = _span(bounds, s)
            d.setdefault(c0, []).append(s)
            w[c0] = max(w.get(c0, c0), c1)
        ks = sorted(d)
        for a, b in zip(ks, ks[1:]):
            w[a] = min(w[a], b - 1)
        L.append((d, w))
    bycol = {c: [i for i, (d, _) in enumerate(L) if c in d] for c in range(nc)}
    numc = {c for c, ix in bycol.items() if len(ix) >= 2 and sum(1 for i in ix if all(is_num(s['text']) for s in L[i][0][c])) >= 0.6 * len(ix)}
    right = {c: max([s['bbox'][2] for i in ix for s in L[i][0][c] if _span(bounds, s)[1] == c] or [s['bbox'][2] for i in ix for s in L[i][0][c] if L[i][1][c] == c] or [0])
             for c, ix in bycol.items()}

    wide = {c: max(s['bbox'][2] for i in ix if L[i][1][c] > c for s in L[i][0][c]) for c, ix in bycol.items() if any(L[i][1][c] > c for i in ix)}

    def top(i, c):
        return min(s['bbox'][1] for s in L[i][0][c])
    pit = [top(j, c) - top(i, c) for c, ix in bycol.items() for i, j in zip(ix, ix[1:])]
    pit = [p for p in pit if p >= 0.8 * sz]
    p0 = min(pit, default=0)
    tight = min(1.12 * p0, 1.75 * sz)
    flat = sum(1 for i in range(len(L) - 1) if any(c in L[i][0] and c in L[i + 1][0] and 0 < top(i + 1, c) - top(i, c) <= tight for c in numc)) >= 2

    def reads(i, j, c):
        return goes_on(L[i][0][c][-1]['text'], L[j][0][c][0]['text'])

    def opens_row(j):
        cs = [c for c in L[j][0] if c in L[j - 1][0]]
        low = sum(1 for c in cs if reads(j - 1, j, c))
        return 0 in L[j][0] and len(L[j][0]) >= nc - 1 and len(cs) - low >= 2 and low <= 1 and any(0 < top(j, c) - top(j - 1, c) <= tight for c in cs)
    plain = not flat and nc >= 3 and sum(1 for j in range(1, len(L)) if opens_row(j)) >= 3

    def cont(i, j, c):
        if any(_mid(body[i]['bbox']) < y < _mid(body[j]['bbox']) for y in rules):
            return False
        if flat and not goes_on(L[i][0][c][-1]['text'], L[j][0][c][0]['text']):
            return False
        if L[i][1][c] == L[j][1][c] > c and len(L[i][0]) == len(L[j][0]) == 1:
            return 0.8 * sz <= top(j, c) - top(i, c) <= tight and _wraps(max(L[i][0][c], key=lambda s: s['bbox'][2]), min(L[j][0][c], key=lambda s: s['bbox'][0]), wide[c], sz)
        return ((c not in numc or OPEN_RE.search(L[i][0][c][-1]['text'])) and 0.8 * sz <= top(j, c) - top(i, c) <= tight and L[i][1][c] == c == L[j][1][c]
                and _wraps(max(L[i][0][c], key=lambda s: s['bbox'][2]), min(L[j][0][c], key=lambda s: s['bbox'][0]), right[c], sz))
    anch = [any(c in numc for c in d) for d, _ in L]
    tcol = next((c for c in range(nc) if c not in numc and bycol[c]), None)
    topal = tcol is not None and anch[0] and all(tcol in L[i][0] for i in range(len(L)) if anch[i])

    opens = [i for i in range(len(L)) if tcol in L[i][0] and not (len(L[i][0]) == 1 and L[i][1][tcol] > tcol) and not (i and tcol in L[i - 1][0] and cont(i - 1, i, tcol))]
    full = tcol is not None and nc >= 3 and len(opens) >= 3 and sum(1 for i in opens if len(L[i][0]) >= nc - 1) >= 0.8 * len(opens)

    def linked(i, j, c):
        return not (topal and anch[j]) and not (full and j in opens) and all(cont(i, j, k) for k in L[i][0] if k in L[j][0]) and cont(i, j, c)
    padded = not flat and not plain and p0 <= 1.75 * sz and any(p > 1.18 * p0 for p in pit)
    groups = None
    if padded:
        blocks = []
        for c, ix in bycol.items():
            for q, i in enumerate(ix):
                if q and linked(ix[q - 1], i, c):
                    blocks[-1][1].extend(L[i][0][c])
                else:
                    blocks.append([c, list(L[i][0][c]), L[i][1][c]])
        bb = [union_all(s['bbox'] for s in b[1]) for b in blocks]
        def near(a, b):
            return v_overlap(bb[a], bb[b]) > 0.3 * min(bb[a][3] - bb[a][1], bb[b][3] - bb[b][1])
        nb = len(blocks)
        adj = [[k for k in range(nb) if blocks[k][0] != blocks[i][0] and near(i, k)] for i in range(nb)]
        spans = set()
        for i in range(nb):
            seen = {}
            for k in adj[i]:
                seen[blocks[k][0]] = seen.get(blocks[k][0], 0) + 1
            if any(v >= 2 for v in seen.values()):
                spans.add(i)
        comp = [-1] * nb
        k = 0
        for i in range(nb):
            if comp[i] >= 0:
                continue
            st = [i]
            comp[i] = k
            while st:
                a = st.pop()
                if a in spans:
                    continue
                for b in adj[a]:
                    if comp[b] < 0 and b not in spans:
                        comp[b] = k
                        st.append(b)
            k += 1
        g = {}
        ok = True
        for i in range(nb):
            d = g.setdefault(comp[i], {})
            if blocks[i][0] in d:
                ok = False
            d.setdefault(blocks[i][0], (blocks[i][2], []))[1].extend(blocks[i][1])
        if ok:
            groups = list(g.values())
    if groups is None and not plain and kind == 'rules' and rules and _centred_row(L, nc, sz, right):
        groups = [{c: (max(L[i][1][c] for i in ix), [s for i in ix for s in L[i][0][c]]) for c, ix in bycol.items()}]
    if groups is None:
        groups = []
        for i, (d, w) in enumerate(L):
            if groups and i and (len(d) <= nc / 2 or (0 not in d and len(d) < nc)) and all(c in L[i - 1][0] and cont(i - 1, i, c) for c in d) \
                    and (not plain or 2 * sum(1 for c in d if reads(i - 1, i, c)) >= len(d)) \
                    and not any(is_num(s['text']) and not OPEN_RE.search(L[i - 1][0][c][-1]['text']) for c, v in d.items() for s in v):
                for c, v in d.items():
                    groups[-1][c][1].extend(v)
            else:
                groups.append({c: (w[c], list(v)) for c, v in d.items()})
    items = []
    for d in groups:
        u = union_all(s['bbox'] for _, v in d.values() for s in v)
        items.append((_mid(u), d))
    items.sort(key=lambda x: x[0])
    if len(items) != len(L):
        changed = True
    if kind == 'rules' and rules and nc >= 3:
        lone = [q for q in range(len(items) - 1) if list(items[q][1]) == [0] and len(items[q + 1][1]) >= nc - 1 and 0 in items[q + 1][1]]
        if any(q == 0 or any(items[q - 1][0] < r < items[q][0] for r in rules) for q in lone):
            for q in lone:
                d = items[q][1]
                changed = changed or d[0][0] < nc - 1
                d[0] = (nc - 1, d[0][1])
    ys = [y for y, d in items if len(d) >= 2]
    pitch = median([b - a for a, b in zip(ys, ys[1:])], 0) or 1.5 * sz
    placed, drop = [], set()
    for c in range(nc - 1):
        sl = _span_labels(items, c, pitch)
        if sl and any(x[1] > 1 for x in sl):
            placed.append((c, sl))
    if len(placed) > 1:
        placed = placed[:1]
    head, nh = _head_rows(rows, nhead, nc, bounds)
    if head is None:
        return None
    if nh != nhead or any(h[2] > 1 or h[3] > 1 or _span(bounds, h[4][0])[0] != h[1] for h in head):
        changed = True
    keep = items
    if placed:
        c, sl = placed[0]
        keep = [(y, d) for y, d in items if set(d) - {c}]
        changed = True
    if not changed:
        return None
    cells, occ = [], set()

    def put(r, c, rs, cs, segs):
        cs = min(cs, nc - c)
        while cs > 1 and any((q, c + cs - 1) in occ for q in range(r, r + rs)):
            cs -= 1
        if any((q, k) in occ for q in range(r, r + rs) for k in range(c, c + cs)):
            return False
        for q in range(r, r + rs):
            for k in range(c, c + cs):
                occ.add((q, k))
        ls = sorted(segs, key=lambda s: (round(s['bbox'][1]), s['bbox'][0]))
        cells.append({'r': r, 'c': c, 'rs': rs, 'cs': cs, 'bbox': union_all(s['bbox'] for s in ls), 'paras': [[line(s) for s in ls]]})
        return True
    ok = all(put(*h) for h in head)
    if placed:
        c, sl = placed[0]
        ok = ok and all(put(nh + s, c, k, 1, v[1]) for s, k, v in sl)
    for r, (y, d) in enumerate(keep):
        for c in sorted(d):
            if placed and c == placed[0][0]:
                continue
            ok = ok and put(nh + r, c, 1, d[c][0] - c + 1, d[c][1])
    if not ok:
        return None
    nr = nh + len(keep)
    ysr = {}
    for c in cells:
        for q in range(c['r'], c['r'] + (c['rs'] if c['rs'] == 1 else 0)):
            ysr[q] = union_all([ysr[q], c['bbox']]) if q in ysr else c['bbox']
    for r in range(nr):
        yb = ysr.get(r) or (0, rows[0]['bbox'][1], 0, rows[0]['bbox'][3])
        for k in range(nc):
            if (r, k) not in occ:
                cells.append({'r': r, 'c': k, 'rs': 1, 'cs': 1, 'bbox': (bounds[k][0], yb[1], bounds[k][1], yb[3]), 'paras': [], 'hole': True})
    cells.sort(key=lambda c: (c['r'], c['c']))
    return {'bbox': union_all(s['bbox'] for r in rows for s in r['segs']), 'cells': cells, 'nrows': nr, 'ncols': nc, 'kind': kind, 'nh': nh, 'grid': True}


def split_gutter(segs, W, make_seg):
    hits = []
    for i, s in enumerate(segs):
        b = s['bbox']
        if b[0] > 0.45 * W or b[2] < 0.55 * W or s.get('rotated'):
            continue
        prev = None
        for k, c in enumerate(s.get('_chars') or ()):
            if c['text'].strip():
                if prev is not None and c['x0'] - prev['x1'] >= 0.75 * max(3.0, min(prev['size'], c['size'])) and 0.35 * W < c['x0'] < 0.65 * W:
                    hits.append((c['x0'], i, k))
                prev = c
    if not hits:
        return segs
    best, bn, bm = None, 0, 0
    for x, _, _ in hits:
        n = len({i for y, i, _ in hits if abs(y - x) <= 1.5})
        m = sum(1 for s in segs if abs(s['bbox'][0] - x) <= 1.5)
        if (n >= 3 and n + m >= 6 or m >= 8) and (n, m) > (bn, bm):
            best, bn, bm = x, n, m
    if best is None:
        return segs
    cut = {i: k for x, i, k in hits if abs(x - best) <= 1.5}
    for x, i, k in hits:
        if i not in cut and 0 <= x - best <= 2.5 * segs[i]['size']:
            cut[i] = k
    l0, r1 = min(segs[i]['bbox'][0] for i in cut), max(segs[i]['bbox'][2] for i in cut)
    for i, k in list(cut.items()):
        b, z = segs[i]['bbox'], segs[i]['size']
        t = ''.join(c['text'] for c in segs[i]['_chars'][:k]).strip()
        if b[0] - l0 > 3 * z and abs((b[0] + b[2]) - (l0 + r1)) <= 0.5 * z:
            del cut[i]
        elif t and len(t) <= 6 and t[0] not in '-\u2013\u2014' and (list_marker(t + ' x') or '').strip() == t and sum(
                1 for s in segs if s['bbox'][0] < b[0] - 3 and b[0] + 1 < s['bbox'][2] <= best and not s.get('rotated')) < 3:
            del cut[i]
    out = []
    for i, s in enumerate(segs):
        if i in cut:
            out.extend(p for p in (make_seg(s['_chars'][:cut[i]]), make_seg(s['_chars'][cut[i]:])) if p)
        else:
            out.append(s)
    return out


def page_gutter(segs, W):
    mid = sorted((s for s in segs if 0.35 * W < s['bbox'][0] < 0.7 * W and not s.get('rotated')), key=lambda s: s['bbox'][0])
    if len(mid) < 8:
        return None
    seen = None
    for s0 in mid:
        x = s0['bbox'][0]
        if seen is not None and x - seen <= 2.0:
            continue
        seen = x
        if sum(1 for s in mid if x - 0.1 <= s['bbox'][0] <= x + 2.0) < 4:
            continue
        col = [s for s in mid if x - 0.1 <= s['bbox'][0] <= x + 2.5 * s['size']]
        if len(col) < 8:
            continue
        y0, y1 = min(s['bbox'][1] for s in col), max(s['bbox'][3] for s in col)
        r1 = max(s['bbox'][2] for s in col)
        if r1 - x < 0.2 * W or sum(1 for s in col if s['bbox'][2] - x >= 0.7 * (r1 - x)) < 5:
            continue
        left = [s for s in segs if s['bbox'][2] <= x - 3 and s['bbox'][3] > y0 and s['bbox'][1] < y1]
        if len(left) < 6:
            continue
        l0 = min(s['bbox'][0] for s in left)
        if x - l0 < 0.2 * W or sum(1 for s in left if s['bbox'][2] - s['bbox'][0] >= 0.7 * (x - l0)) < 6:
            continue
        r0 = max(s['bbox'][2] for s in left)
        x = min([s['bbox'][0] for s in segs if r0 + 3 <= s['bbox'][0] < x and s['bbox'][2] > x and not s.get('rotated')], default=x)
        if r0 - l0 < 0.5 * (r1 - x):
            continue
        cross = sum(1 for s in segs if s['bbox'][0] < x - 3 < s['bbox'][2] and y0 <= _mid(s['bbox']) <= y1)
        if cross > 0.1 * (len(col) + len(left)):
            continue
        return x - 1.0, y0, y1, r0
    return None


def title_block(segs, gut, H):
    x, y0, _, r0 = gut
    segs = [s for s in segs if not s.get('rotated')]
    med = median([s['size'] for s in segs], 10.0)
    title = [s['bbox'][3] for s in segs if s['bbox'][0] < min(x, r0) - 3 and s['bbox'][2] > x + 3 and s['size'] >= 1.25 * med and _mid(s['bbox']) < 0.45 * H]
    if not title:
        return None
    t0, t1 = max(title), None
    for col in ([s for s in segs if s['bbox'][2] <= x + 3], [s for s in segs if s['bbox'][0] >= x - 3]):
        col = sorted((s for s in col if s['bbox'][1] >= t0 - 1), key=lambda s: s['bbox'][1])
        if len(col) < 3:
            continue
        w = 0.7 * (max(s['bbox'][2] for s in col) - min(s['bbox'][0] for s in col))
        wide = [s['bbox'] for s in col if s['bbox'][2] - s['bbox'][0] >= w]
        top = next((a[1] for a, b, c in zip(wide, wide[1:], wide[2:]) if b[1] - a[3] <= 0.6 * (a[3] - a[1]) and c[1] - b[3] <= 0.6 * (b[3] - b[1])), None)
        if top is None:
            continue
        up = [s for s in col if s['bbox'][3] <= top + 1 and top - s['bbox'][3] <= 1.2 * (s['bbox'][3] - s['bbox'][1]) and s.get('weight', 400) >= 600]
        top = min([top] + [s['bbox'][1] for s in up])
        t1 = top if t1 is None else min(t1, top)
    if t1 is not None:
        row = [s['bbox'] for s in segs if s['bbox'][1] < y0 + 3 < s['bbox'][3]]
        if not (any(b[2] <= x + 3 for b in row) and any(b[0] >= x - 3 for b in row)):
            t1 = min(t1, y0)
    if t1 is None or not any(t0 < _mid(s['bbox']) < t1 for s in segs):
        return None
    return t0, t1
