"""Reads label and value lines of forms row by row."""
from .geom import median

_END = '.!?:;,-。．'


def _short(s, width, share, chars):
    b = s['bbox']
    return b[2] - b[0] <= share * width and len(s['text']) <= chars


def _outside(d):
    zones = [t['bbox'] for t in d['tables']] + [f['bbox'] for f in d['figures']]

    def inside(b):
        x, y = (b[0] + b[2]) / 2, (b[1] + b[3]) / 2
        return any(z[0] <= x <= z[2] and z[1] <= y <= z[3] for z in zones)
    return [s for s in d['segs'] if not s.get('rotated') and s['text'].strip() and not inside(s['bbox'])]


def _next_row(a, b):
    step = b['bbox'][1] - a['bbox'][1]
    return abs(a['size'] - b['size']) <= 0.6 and 0.9 * a['size'] <= step <= 2.5 * a['size']


def _pairs(segs, width):
    out = []
    for a in segs:
        if not _short(a, width, 0.3, 24):
            continue
        right = [b for b in segs if b is not a and abs(b['bbox'][1] - a['bbox'][1]) <= 0.3 * a['size'] and b['bbox'][0] >= a['bbox'][2]]
        b = min(right, key=lambda s: s['bbox'][0], default=None)
        if b is not None and abs(a['size'] - b['size']) <= 1.0 and _short(b, width, 0.35, 40) \
                and 0.5 * a['size'] <= b['bbox'][0] - a['bbox'][2] <= 0.4 * width:
            out.append((a, b))
    return sorted(out, key=lambda p: p[0]['bbox'][1])


def _chains(pairs):
    chains = []
    for a, b in pairs:
        for c in chains:
            x, y = c[-1]
            if _next_row(x, a) and abs(x['bbox'][0] - a['bbox'][0]) <= 3 and abs(y['bbox'][2] - b['bbox'][2]) <= 2:
                c.append((a, b))
                break
        else:
            chains.append([(a, b)])
    return [c for c in chains if len(c) >= 3 and _ragged(c)]


def _ragged(c):
    size = c[0][1]['size']
    ends, starts = [a['bbox'][2] for a, _ in c], [b['bbox'][0] for _, b in c]
    return max(ends) - min(ends) >= size and max(starts) - min(starts) >= size and not any(m in s['text'] for p in c for s in p for m in '。、，')


def _merge(a, b):
    a['text'] = a['text'].rstrip() + ' ' + b['text'].lstrip()
    u, v = a['bbox'], b['bbox']
    a['bbox'] = (min(u[0], v[0]), min(u[1], v[1]), max(u[2], v[2]), max(u[3], v[3]))
    a['nchar'] = a.get('nchar', 0) + b.get('nchar', 0)
    a['bold'] = bool(a.get('bold')) and bool(b.get('bold'))
    a['weight'] = min(a.get('weight', 400), b.get('weight', 400))
    a['_row'] = True


def _stacks(segs, width):
    runs = []
    for s in sorted(segs, key=lambda s: s['bbox'][1]):
        for r in runs:
            if _next_row(r[-1], s) and abs(r[-1]['bbox'][0] - s['bbox'][0]) <= 2:
                r.append(s)
                break
        else:
            runs.append([s])
    for r in runs:
        w = [s['bbox'][2] - s['bbox'][0] for s in r]
        if len(r) >= 5 and max(w) <= 0.3 * width and 3 * sum(x >= 0.85 * max(w) for x in w) <= len(w) \
                and not any(_sentence(s['text']) for s in r):
            yield r


def _sentence(t):
    t = t.strip()
    return t[-1] in _END or t[0].islower() or '. ' in t or '。' in t or '、' in t or '，' in t


def read_rows(d):
    segs = _outside(d)
    width = d['w']
    used, gone = set(), set()
    for c in sorted(_chains(_pairs(segs, width)), key=lambda c: median([b['bbox'][0] - a['bbox'][2] for a, b in c], 0.0)):
        free = [(a, b) for a, b in c if id(a) not in used and id(b) not in used]
        if len(free) < 3:
            continue
        for a, b in free:
            used.update((id(a), id(b)))
            _merge(a, b)
            gone.add(id(b))
    if gone:
        d['segs'] = [s for s in d['segs'] if id(s) not in gone]
        segs = [s for s in segs if id(s) not in gone]
    for r in _stacks(segs, width):
        for s in r:
            s['_row'] = True
    return d
