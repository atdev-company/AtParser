"""Groups characters into rows and segments."""
import bisect
import collections
import re
import unicodedata

from .geom import font_is_bold, clean_font, median, BULLET_CHARS

CTRL_RE = re.compile(r"[\x00-\x08\x0b-\x1f\x7f\ufffd]")
SPACE_GAP = 0.2
ORPHAN_GAP = 3.0
SPLIT_GAP = 1.2


def _row_of(rows, c, scys=None):
    h = c['bottom'] - c['top']
    for r in reversed(rows[-12:]):
        ov = min(r['bottom'], c['bottom']) - max(r['top'], c['top'])
        if ov >= 0.5 * min(h, r['bottom'] - r['top']) and ov > 0:
            rh = r['bottom'] - r['top']
            cys = r.get('cys')
            if cys and len(cys) >= 2 and 0.7 < h / max(rh, 0.1) < 1 / 0.7:
                sc = scys.get(id(r)) if scys is not None else None
                d = (c['top'] + c['bottom']) / 2 - (sc if sc is not None and len(sc) == len(cys) else sorted(cys))[len(cys) // 2]
                if abs(d) > 0.5 * min(h, rh):
                    continue
            return r
    return None


def _split_island(ch):
    sol = [c for c in ch if c['text'].strip()]
    if len(sol) < 6:
        return None
    hs = sorted(c['bottom'] - c['top'] for c in sol)
    h = max(hs[len(hs) // 2], 0.1)
    rest = [c for c in ch if not 0.6 * h <= c['bottom'] - c['top'] <= 1.6 * h]
    ch = [c for c in ch if 0.6 * h <= c['bottom'] - c['top'] <= 1.6 * h]
    sol = [c for c in ch if c['text'].strip()]
    n = len(sol)
    if n < 6:
        return None
    cy = [(c['top'] + c['bottom']) / 2 for c in sol]
    flips = sum(1 for i in range(n - 1) if abs(cy[i + 1] - cy[i]) > 0.45 * h)
    if flips < max(3, 0.15 * n):
        return None
    xs = [(c['x0'] + c['x1']) / 2 for c in sol]
    mx, my = sum(xs) / n, sum(cy) / n
    sxx = sum((x - mx) ** 2 for x in xs)
    syy = sum((y - my) ** 2 for y in cy)
    sxy = sum((x - mx) * (y - my) for x, y in zip(xs, cy))
    if sxx > 0 and (syy - sxy * sxy / sxx) / n < (0.3 * h) ** 2 and syy / n > (0.5 * h) ** 2:
        return None
    order = sorted(range(n), key=lambda i: cy[i])
    groups = [[order[0]]]
    for a, b in zip(order, order[1:]):
        if cy[b] - cy[a] > 0.35 * h:
            groups.append([])
        groups[-1].append(b)
    groups = [g for g in groups if len(g) >= max(3, 0.1 * n)]
    if len(groups) < 2 or sum(len(g) for g in groups) < 0.6 * n:
        return None
    cents = [sum(cy[i] for i in g) / len(g) for g in groups]
    parts = [[] for _ in groups]
    for c in ch:
        y = (c['top'] + c['bottom']) / 2
        parts[min(range(len(cents)), key=lambda j: abs(cents[j] - y))].append(c)
    return [p for p in parts if any(c['text'].strip() for c in p)], rest


def _mk_row(chars):
    ps = [c for c in chars if c['text'].strip()]
    chars.sort(key=lambda c: c['x0'])
    return {'top': min(c['top'] for c in ps), 'bottom': max(c['bottom'] for c in ps), 'chars': chars,
            'cys': [(c['top'] + c['bottom']) / 2 for c in ps]}


def _split_interleaved(rows):
    out = []
    for r in rows:
        ch = r['chars']
        sol = sorted((c for c in ch if c['text'].strip()), key=lambda c: c['x0'])
        if len(sol) < 6:
            out.append(r)
            continue
        cuts, reach = [], sol[0]['x1']
        for c in sol[1:]:
            if c['x0'] - reach > 2.5 * max(c["size"], 1.0):
                cuts.append(c['x0'])
            reach = max(reach, c['x1'])
        isl = [[] for _ in range(len(cuts) + 1)]
        for c in ch:
            isl[sum(1 for x in cuts if c['x0'] >= x - 1e-6)].append(c)
        keep, news, left = [], [], []
        for g in isl:
            res = _split_island(g)
            if res is None:
                left.append(g)
            else:
                news.extend(res[0])
                keep.extend(res[1])
        if news and _rowsplit_on():
            _split_alike(news, left, keep)
        else:
            keep.extend(c for g in left for c in g)
        if not news:
            out.append(r)
            continue
        if any(c['text'].strip() for c in keep):
            out.append(_mk_row(keep))
        out.extend(_mk_row(p) for p in news)
    return out


def _split_alike(news, left, keep):
    def mid(c):
        return (c['top'] + c['bottom']) / 2

    hs = sorted(c['bottom'] - c['top'] for p in news for c in p if c['text'].strip())
    h = max(hs[len(hs) // 2], 0.1)
    levels = []
    for y in sorted(sorted(mid(c) for c in p if c['text'].strip())[sum(1 for c in p if c['text'].strip()) // 2] for p in news):
        if not levels or y - levels[-1] > 0.35 * h:
            levels.append(y)
    for g in left:
        parts, rest = [[] for _ in levels], []
        for c in g:
            j = min(range(len(levels)), key=lambda j: abs(levels[j] - mid(c)))
            on_line = 0.6 * h <= c['bottom'] - c['top'] <= 1.6 * h and abs(levels[j] - mid(c)) <= 0.3 * h
            (parts[j] if on_line else rest).append(c)
        solid = [p for p in parts if any(c['text'].strip() for c in p)]
        if len(solid) < 2:
            keep.extend(g)
            continue
        news.extend(solid)
        keep.extend(c for p in parts if p not in solid for c in p)
        keep.extend(rest)


_ROWSPLIT = []


def _rowsplit_on():
    if not _ROWSPLIT:
        try:
            from ... import structure as _st
            _ROWSPLIT.append(_st.hconv({}, 'pdfrowsplit'))
        except Exception:  # noqa: BLE001
            _ROWSPLIT.append(True)
    return _ROWSPLIT[0]


def build_rows(chars):
    solid = [c for c in chars if c['text'].strip()]
    spaces = [c for c in chars if not c['text'].strip()]
    solid.sort(key=lambda c: (round(c['top'], 1), c['x0']))
    rows = []
    scys = {}
    hmax = {}
    for c in solid:
        r = _row_of(rows, c, scys)
        if r is None:
            r = {'top': c['top'], 'bottom': c['bottom'], 'chars': []}
            rows.append(r)
            rows.sort(key=lambda r: r['top'])
        r['chars'].append(c)
        cy_ = (c['top'] + c['bottom']) / 2
        r.setdefault('cys', []).append(cy_)
        _sc = scys.get(id(r))
        if _sc is None:
            scys[id(r)] = [cy_]
        else:
            bisect.insort(_sc, cy_)
        hc_ = c['bottom'] - c['top']
        hm_ = hmax.get(id(r))
        hmax[id(r)] = hm_ = hc_ if hm_ is None or hc_ > hm_ else hm_
        if c['bottom'] - c['top'] >= hm_ * 0.8:
            r['top'] = min(r['top'], c['top']) if len(r['chars']) > 1 else c['top']
            r['bottom'] = max(r['bottom'], c['bottom'])
    for s in spaces:
        cy = (s['top'] + s['bottom']) / 2
        best = None
        for r in rows:
            if r['top'] - 1 <= cy <= r['bottom'] + 1:
                cc = r.get('cys') or [(r['top'] + r['bottom']) / 2]
                dist = abs(cy - sorted(cc)[len(cc) // 2])
                if best is None or dist < best[0]:
                    best = (dist, r)
        if best is not None:
            best[1]['chars'].append(s)
    for r in rows:
        r['chars'].sort(key=lambda c: c['x0'])
    rows = _split_interleaved(rows)
    rows.sort(key=lambda r: (r['top'], r['chars'][0]['x0'] if r['chars'] else 0))
    return rows


CID_RE = re.compile(r'^\(cid:\d+\)$')


_WGAP = []


def _wgap_on():
    if not _WGAP:
        try:
            from ... import structure as _st
            _WGAP.append(_st.hconv({}, 'pdfwordgap'))
        except Exception:  # noqa: BLE001
            _WGAP.append(True)
    return _WGAP[0]


def _valley(gs):
    s = sorted(gs)
    k = sum(1 for g in s if g <= 0.05)
    n = len(s)
    if k < 0.6 * n or n - k < 2 or not 0.1 <= s[k] < SPACE_GAP or s[k] - s[k - 1] < 0.07:
        return None
    return (s[k] + max(s[k - 1], 0.0)) / 2


def _line_space_gap(chars):
    if any(not c['text'].strip() for c in chars):
        return SPACE_GAP
    gs = []
    prev = None
    for c in chars:
        if prev is not None:
            gs.append((c['x0'] - prev['x1']) / max(1.0, min(prev['size'], c['size'])))
        prev = c
    if len(gs) >= 8 and _wgap_on():
        v = _valley(gs)
        if v is not None:
            return v
    if len(gs) < 20:
        return SPACE_GAP
    lo = sorted(g for g in gs if g < 0.13)
    cand = [g for g in gs if 0.15 <= g < SPACE_GAP]
    hi = [g for g in gs if SPACE_GAP <= g < 0.6]
    if not cand or len(hi) < 2 or len(lo) < 0.7 * len(gs):
        return SPACE_GAP
    if lo[int(0.95 * (len(lo) - 1))] > 0.07 or any(0.07 < g < 0.15 for g in gs):
        return SPACE_GAP
    if min(hi) - max(cand) > 0.06 or max(cand) - min(cand) > 0.03:
        return SPACE_GAP
    return min(cand) - 0.01


STRAY_GAP = 0.02
_STRAY = []


def _stray_on():
    if not _STRAY:
        try:
            from ... import structure as _st
            _STRAY.append(_st.hconv({}, 'pdfstrayspace'))
        except Exception:  # noqa: BLE001
            _STRAY.append(True)
    return _STRAY[0]


_RADICAL = dict(zip('\u2e81\u2e85\u2e87\u2e89\u2e92\u2e93\u2e94\u2e95\u2ea0\u2ea9\u2ebb\u2ebd\u2ec1\u2ec4\u2ec5\u2ec6\u2ec9\u2ecb\u2ed1\u2ed3\u2ed4\u2ed8\u2ed9\u2eda\u2edb\u2edc\u2edd\u2ee2\u2ee3\u2ee4\u2ee5\u2ee6\u2ee7\u2ee8\u2ee9\u2eea\u2eec\u2eee\u2eef\u2ef0\u2ef1\u2ef2',
                    '\u5382\u4ebb\u51e0\u5202\u5df3\u5e7a\u5f51\u5f50\u6c11\u738b\u807f\u81fc\u864e\u897f\u89c1\u89d2\u8d1d\u8f66\u9577\u957f\u95e8\u9752\u97e6\u9875\u98ce\u98de\u98df\u9a6c\u9aa8\u9b3c\u9c7c\u9e1f\u5364\u9ea6\u9ec4\u9efe\u9f50\u9f7f\u7adc\u9f99\u9f9c\u4e80'))


def _unradical(t):
    return ''.join(_RADICAL.get(c) or unicodedata.normalize('NFKC', c) if '\u2e80' <= c <= '\u2fd5' else c for c in t)


_RADON = []


def _rad_on():
    if not _RADON:
        try:
            from ... import structure as _st
            _RADON.append(_st.hconv({}, 'pdfradical'))
        except Exception:  # noqa: BLE001
            _RADON.append(False)
    return _RADON[0]


def make_seg(chars):
    solid = [c for c in chars if c['text'].strip()]
    if not solid:
        return None
    sizes = [c['size'] for c in solid]
    size = median(sizes, 10.0)
    out = []
    prev = None
    pend_space = False
    sp_sz = None
    dropped = False
    space_gap = _line_space_gap(chars)
    for c in chars:
        t = c['text']
        if not t.strip():
            pend_space = True
            sp_sz = c.get('size')
            continue
        sep = False
        if prev is not None:
            gap = c['x0'] - prev['x1']
            sz = max(1.0, min(prev['size'], c['size']))
            if (pend_space and gap <= STRAY_GAP * sz and sp_sz and abs(sp_sz - sz) > 0.15 * sz and _stray_on()):
                pend_space = False
            if pend_space or gap > space_gap * sz:
                sep = True
                if out and out[-1] != ' ':
                    out.append(' ')
        if CID_RE.match(t):
            if (prev is None or sep) and c is not chars[-1]:
                t = '•'
            else:
                dropped = True
                prev = c
                pend_space = False
                continue
        if '\ufb00' <= t[:1] <= '\ufb06':
            t = unicodedata.normalize('NFKC', t)
        elif '\u2e80' <= t[:1] <= '\u2fd5' and _rad_on():
            t = _unradical(t)
        out.append(t)
        prev = c
        pend_space = False
    text = CTRL_RE.sub(' ', ''.join(out))
    if dropped:
        text = re.sub(r'\(\s*\)|\[\s*\]', '', text)
    text = re.sub(r' {2,}', ' ', text).strip()
    fonts = collections.Counter(c['fontname'] for c in solid)
    font = fonts.most_common(1)[0][0]
    weight = median([c.get('weight', 400) for c in solid], 400)
    col = solid[len(solid) // 2].get('non_stroking_color')
    big = [c for c in solid if c['size'] >= size * 0.8] or solid
    return {
        'bbox': (min(c['x0'] for c in solid), min(c['top'] for c in big),
                 max(c['x1'] for c in solid), max(c['bottom'] for c in big)),
        'text': text,
        'size': round(size, 2),
        'bold': weight >= 600,
        'weight': weight,
        'font': clean_font(font),
        'color': _color_str(col),
        'nchar': len(solid),
        'size_mix': round(sum(1 for z in sizes if abs(z - size) > 0.8) / len(sizes), 3),
        '_chars': chars,
        'tsp': not chars[-1]['text'].strip(),
    }


def resplit(seg, gap_em=0.6):
    chars = seg.get('_chars')
    if not chars:
        return [seg]
    groups, prev = [[]], None
    for c in chars:
        if prev is not None and c['text'].strip():
            gap = c['x0'] - prev['x1']
            if gap > gap_em * max(3.0, min(prev['size'], c['size'])):
                groups.append([])
        groups[-1].append(c)
        if c['text'].strip():
            prev = c
    if len(groups) == 1:
        return [seg]
    out = [make_seg(g) for g in groups]
    return [s for s in out if s]


def _color_str(c):
    if c is None:
        return '[0.0]'
    if isinstance(c, (int, float)):
        return '[%s]' % float(c)
    try:
        return '[' + ', '.join(str(round(float(x), 3)) for x in c) + ']'
    except Exception:
        return '[0.0]'


TONE_GAP = 0.8


def _lum(c):
    col = c.get('non_stroking_color')
    try:
        if isinstance(col, (int, float)):
            return float(col)
        col = [float(x) for x in col]
    except Exception:
        return None
    if len(col) == 1:
        return col[0]
    if len(col) == 3:
        return 0.3 * col[0] + 0.59 * col[1] + 0.11 * col[2]
    if len(col) == 4:
        return 1 - min(1.0, 0.3 * col[0] + 0.59 * col[1] + 0.11 * col[2] + col[3])
    return None


def _tone_jump(a, b):
    la, lb = _lum(a), _lum(b)
    return la is not None and lb is not None and abs(la - lb) >= 0.6


def row_segments(row, split=True):
    chars = row['chars']
    groups = [[]]
    prev = None
    padded = False
    gaps = []
    for c in chars:
        if not c['text'].strip():
            padded = True
        elif prev is not None and split:
            gap = c['x0'] - prev['x1']
            sz = max(4.0, min(prev['size'], c['size']))
            if (gap > SPLIT_GAP * sz and gap > 6) or (gap > TONE_GAP * sz and gap > 4 and _tone_jump(prev, c) and c["text"] in BULLET_CHARS):
                groups.append([])
                gaps.append((gap / sz, padded))
        if c['text'].strip():
            prev = c
            padded = False
        groups[-1].append(c)
    if len(groups) > 1:
        solid_n = [sum(1 for x in g if x['text'].strip()) for g in groups]
        merged = [groups[0]]
        mn = [solid_n[0]]
        for k in range(1, len(groups)):
            em, pad = gaps[k - 1]
            if pad and mn[-1] == 1 and solid_n[k] == 1 and em <= ORPHAN_GAP:
                merged[-1] = merged[-1] + groups[k]
                mn[-1] += 1
            else:
                merged.append(groups[k])
                mn.append(solid_n[k])
        groups = merged
    if len(groups) > 1 and _cidb_on():
        g0 = [c for c in groups[0] if c['text'].strip()]
        if len(g0) == 1 and CID_RE.match(g0[0]['text']):
            nxt = [c for c in groups[1] if c['text'].strip()]
            if nxt and 0 <= nxt[0]['x0'] - g0[0]['x1'] <= 4.0 * max(4.0, g0[0]['size']) and not CID_RE.match(nxt[0]['text']):
                groups[0] = [dict(c, text='•') if c is g0[0] else c for c in groups[0]]
    segs = []
    for g in groups:
        s = make_seg(g)
        if s:
            segs.append(s)
    return segs


_CIDB = []


def _cidb_on():
    if not _CIDB:
        try:
            from ... import structure as _st
            _CIDB.append(bool(_st.hconv({}, 'pdfcidbullet')))
        except Exception:  # noqa: BLE001
            _CIDB.append(False)
    return _CIDB[0]


def chars_to_segs(chars, split=True):
    segs = []
    for r in build_rows(chars):
        segs.extend(row_segments(r, split=split))
    return segs


ROT_SPACE_GAP = 0.2
ROT_SPLIT_GAP = 1.2


def _rot_frame(c):
    m = c.get('matrix')
    if m and (abs(m[0]) + abs(m[1])) > 0:
        a, b = float(m[0]), float(m[1])
        nrm = (a * a + b * b) ** 0.5
        u, n = (a / nrm, -b / nrm), (b / nrm, a / nrm)
    else:
        nrm, u, n = 0.0, (0.0, 1.0), (1.0, 0.0)
    cross = (c['x1'] - c['x0']) if abs(u[1]) >= abs(u[0]) else (c['bottom'] - c['top'])
    return max(nrm if nrm >= 3.0 else 0.0, cross, 1.0), u, n


def _rot_lines(chars):
    items = []
    for c in chars:
        em, u, n = _rot_frame(c)
        cx, cy = (c['x0'] + c['x1']) / 2, (c['top'] + c['bottom']) / 2
        items.append({'c': c, 'em': em, 'p': cx * u[0] + cy * u[1], 't': cx * n[0] + cy * n[1],
                      'dir': (u[1] > 0, u[0] > 0) if abs(u[1]) >= abs(u[0]) else (u[0] > 0, u[1] > 0),
                      'ax': abs(u[1]) >= abs(u[0]), 'u': u,
                      'tilt': (u[0] / u[1] if abs(u[1]) >= abs(u[0]) else u[1] / u[0])})
    lines = []
    for key in {(it['ax'], it['dir']) for it in items}:
        same = sorted((it for it in items if (it['ax'], it['dir']) == key), key=lambda it: it['tilt'])
        tg = [[same[0]]]
        for it in same[1:]:
            if it['tilt'] - tg[-1][-1]['tilt'] > 0.03:
                tg.append([])
            tg[-1].append(it)
        for grp in tg:
            grp.sort(key=lambda it: it['t'])
            cur = [grp[0]]
            for it in grp[1:]:
                ems = median([x['em'] for x in cur[-8:]], 10.0)
                if it['t'] - cur[-1]['t'] > 0.35 * ems:
                    lines.append(cur)
                    cur = []
                cur.append(it)
            lines.append(cur)
    out = []
    for ln in lines:
        ln.sort(key=lambda it: it['p'])
        cur = [ln[0]]
        for it in ln[1:]:
            prev = cur[-1]
            ems = max(prev['em'], it['em'])
            gap = _rot_gap(prev, it)
            if gap > ROT_SPLIT_GAP * ems and gap > 6:
                out.append(cur)
                cur = []
            it['gap'] = gap
            it['sp'] = gap > ROT_SPACE_GAP * ems
            cur.append(it)
        out.append(cur)
    return out


def _rot_extent(it):
    c = it['c']
    u = it['u']
    w, h = c['x1'] - c['x0'], c['bottom'] - c['top']
    ux, uy = abs(u[0]), abs(u[1])
    ext = (h - it['em'] * ux) / max(uy, 1e-3) if uy >= ux else (w - it['em'] * uy) / max(ux, 1e-3)
    return max(ext, 0.0)


def _rot_gap(a, b):
    return (b['p'] - a['p']) - (_rot_extent(a) + _rot_extent(b)) / 2


def rotated_segs(chars):
    if not chars:
        return []
    segs = []
    for cur in _rot_lines(chars):
        parts = []
        for it in cur:
            if it.get('sp') and parts:
                parts.append(' ')
            parts.append(it['c']['text'])
        text = CTRL_RE.sub(' ', ''.join(parts))
        if any('\ufb00' <= ch <= '\ufb06' for ch in text):
            text = unicodedata.normalize('NFKC', text)
        if any('\u2e80' <= ch <= '\u2fd5' for ch in text) and _rad_on():
            text = _unradical(text)
        text = ' '.join(text.split())
        if not text:
            continue
        solid = [it['c'] for it in cur]
        segs.append({
            'bbox': (min(c['x0'] for c in solid), min(c['top'] for c in solid),
                     max(c['x1'] for c in solid), max(c['bottom'] for c in solid)),
            'text': text, 'size': round(median([c['size'] for c in solid], 10.0), 2),
            'bold': False, 'weight': 400, 'font': clean_font(solid[0]['fontname']), 'color': '[0.0]',
            'nchar': len(solid), 'rotated': True,
        })
    return segs


def _nat_cid(t):
    return bool(CID_RE.match(t))


def _nat_fin(s, dropped):
    text = CTRL_RE.sub(' ', s)
    if dropped:
        text = re.sub(r'\(\s*\)|\[\s*\]', '', text)
    return re.sub(r' {2,}', ' ', text).strip()


def _nat_tone_bullet(a, b):
    return _tone_jump(a, b) and b["text"] in BULLET_CHARS


def _nat_nfkc(t):
    return unicodedata.normalize('NFKC', t)
