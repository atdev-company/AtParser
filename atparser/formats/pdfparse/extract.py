"""Per-page extraction of text, graphics, tables and figures."""
import bisect
import re
import unicodedata

from pdfplumber.table import TableFinder

from .geom import (area, inter_area, union_all, expand, center, contains_pt, contains, frac_inside,
                   v_overlap, h_overlap, cluster_vals, nearest_idx, median, list_marker, is_caption_text, numbering_kind, dot_wrap)
from .fonts import page_font_weights, name_weight
from . import fakebold
fakebold.install()
from . import fastpath
fastpath.install()
from . import actualtext
actualtext.install()
from .textlines import build_rows, row_segments, chars_to_segs, rotated_segs, make_seg, resplit
from . import textgrid
from .texttable import _wraps, eq_lines, equation, no_table, join_wrapped, many_rows, grid_table, order_cols, merge_split_cols, one_row, page_gutter, split_aligned, split_gutter, title_block

NUM_CELL_RE = re.compile(r'^[\s\-–+±()%.,:/~△▲▼*\d원명건개년월일세호$€£¥]+$')


def _is_white(c):
    if c is None:
        return False
    try:
        if isinstance(c, (int, float)):
            return c >= 0.97
        vals = [float(x) for x in c]
    except Exception:
        return False
    if len(vals) == 1:
        return vals[0] >= 0.97
    if len(vals) == 3:
        return min(vals) >= 0.97
    if len(vals) == 4:
        return max(vals) <= 0.03
    return False


def _visible(o):
    stroke, fill = o.get('stroke'), o.get('fill')
    if o['object_type'] == 'line':
        return not _is_white(o.get('stroking_color')) or True
    if not stroke and not fill:
        return False
    if fill and not stroke and _is_white(o.get('non_stroking_color')):
        return False
    return True


def collect_graphics(pg):
    W, H = float(pg.width), float(pg.height)
    pa = W * H
    objs = []
    for kind, lst in (('rect', pg.rects), ('line', pg.lines), ('curve', pg.curves)):
        for o in lst:
            b = (max(0.0, float(o['x0'])), max(0.0, float(o['top'])), min(W, float(o['x1'])), min(H, float(o['bottom'])))
            if b[2] < b[0] or b[3] < b[1]:
                continue
            if not _visible(o):
                continue
            if kind != 'line' and area(b) > 0.6 * pa:
                continue
            objs.append({
                'kind': kind, 'bbox': b,
                'pts': [(float(x), float(y)) for x, y in (o.get('pts') or [])],
                'stroke': bool(o.get('stroke')) or kind == 'line',
                'fill': bool(o.get('fill')) and kind != 'line',
                'white_fill': _is_white(o.get('non_stroking_color')),
                'col': repr(o.get('non_stroking_color')),
                'lw': float(o.get('linewidth') or 0),
            })
    return objs


def _edge(x0, top, x1, bottom, orient):
    return {'object_type': 'line', 'x0': x0, 'x1': x1, 'top': top, 'bottom': bottom, 'doctop': top,
            'width': x1 - x0, 'height': bottom - top, 'orientation': orient}


def obj_edges(o):
    x0, t, x1, b = o['bbox']
    w, h = x1 - x0, b - t
    es = []
    if o['kind'] == 'rect':
        if h <= 2.5 and w > h:
            y = (t + b) / 2
            es.append(_edge(x0, y, x1, y, 'h'))
        elif w <= 2.5 and h > w:
            x = (x0 + x1) / 2
            es.append(_edge(x, t, x, b, 'v'))
        else:
            es += [_edge(x0, t, x1, t, 'h'), _edge(x0, b, x1, b, 'h'),
                   _edge(x0, t, x0, b, 'v'), _edge(x1, t, x1, b, 'v')]
    else:
        pts = o['pts']
        if len(pts) < 2:
            pts = [(x0, t), (x1, b)]
        for (ax, ay), (bx, by) in zip(pts, pts[1:]):
            if abs(ay - by) < 1.0 and abs(ax - bx) >= 2:
                y = (ay + by) / 2
                es.append(_edge(min(ax, bx), y, max(ax, bx), y, 'h'))
            elif abs(ax - bx) < 1.0 and abs(ay - by) >= 2:
                x = (ax + bx) / 2
                es.append(_edge(x, min(ay, by), x, max(ay, by), 'v'))
    return es


def _grid(cells, tol=2.5):
    xs = cluster_vals([c[0] for c in cells] + [c[2] for c in cells], tol)
    ys = cluster_vals([c[1] for c in cells] + [c[3] for c in cells], tol)
    out = []
    for c in cells:
        c0, c1 = nearest_idx(xs, c[0]), nearest_idx(xs, c[2])
        r0, r1 = nearest_idx(ys, c[1]), nearest_idx(ys, c[3])
        if c1 <= c0 or r1 <= r0:
            continue
        out.append({'r': r0, 'c': c0, 'rs': r1 - r0, 'cs': c1 - c0, 'bbox': (xs[c0], ys[r0], xs[c1], ys[r1])})
    occ = {}
    for i, c in enumerate(out):
        for r in range(c['r'], c['r'] + c['rs']):
            for k in range(c['c'], c['c'] + c['cs']):
                occ.setdefault((r, k), i)
    nr, nc = len(ys) - 1, len(xs) - 1
    for r in range(nr):
        for k in range(nc):
            if (r, k) not in occ:
                out.append({'r': r, 'c': k, 'rs': 1, 'cs': 1, 'bbox': (xs[k], ys[r], xs[k + 1], ys[r + 1]), 'hole': True})
                occ[(r, k)] = len(out) - 1
    keep, seen = [], set()
    for c in sorted(out, key=lambda c: (c['r'], c['c'], c.get('hole', False))):
        slots = {(r, k) for r in range(c['r'], c['r'] + c['rs']) for k in range(c['c'], c['c'] + c['cs'])}
        if slots & seen:
            continue
        seen |= slots
        keep.append(c)
    return keep, nr, nc, xs, ys


_CI = {}


def _chars_in(chars, b, tol=0.5):
    x0, y0, x1, y1 = b[0] - tol, b[1] - tol, b[2] + tol, b[3] + tol
    n = len(chars)
    if n >= 64:
        ent = _CI.get(id(chars))
        if ent is None or ent[0] is not chars or ent[1] != n:
            if len(_CI) > 8:
                _CI.clear()
            ent = _CI[id(chars)] = [chars, n, 0, None, None]
        ent[2] += 1
        if ent[2] >= 3:
            if ent[3] is None:
                import numpy as np
                ent[3] = np.array([(c['x0'] + c['x1']) / 2 for c in chars], dtype=np.float64)
                ent[4] = np.array([(c['top'] + c['bottom']) / 2 for c in chars], dtype=np.float64)
            cx, cy = ent[3], ent[4]
            idx = ((cx >= x0) & (cx <= x1) & (cy >= y0) & (cy <= y1)).nonzero()[0]
            return [chars[i] for i in idx.tolist()]
    return [c for c in chars if x0 <= (c['x0'] + c['x1']) / 2 <= x1 and y0 <= (c['top'] + c['bottom']) / 2 <= y1]


def cell_paragraphs(chars, keep_lines=None):
    rows = build_rows(chars)
    lines = []
    for r in rows:
        s = make_seg(r['chars'])
        if s:
            lines.append(s)
    if keep_lines is not None:
        keep_lines.extend(lines)
    paras = []
    widest = max([ln['bbox'][2] - ln['bbox'][0] for ln in lines] or [0])
    for ln in lines:
        if paras:
            prev = paras[-1][-1]
            gap = ln['bbox'][1] - prev['bbox'][3]
            toks = ln['text'].split()
            cw = (ln['bbox'][2] - ln['bbox'][0]) / max(1, len(ln['text']))
            need = min((len(toks[0]) if toks else 1) * cw, 4.5 * ln['size']) + 0.3 * ln['size']
            fits = (prev['bbox'][2] - prev['bbox'][0]) + need < widest - 1
            if ((list_marker(ln['text']) is None or dot_wrap(paras[-1][0]['text'], prev['text'], ln['text'])) and gap < 0.9 * max(ln['size'], prev['size'])
                    and not (fits and len(lines) >= 2)):
                paras[-1].append(ln)
                continue
        paras.append([ln])
    return paras


def merge_collinear(edges, orient, gap=3.5, tol=0.8):
    if orient == 'h':
        pos = lambda e: (e['top'] + e['bottom']) / 2
        lo, hi = 'x0', 'x1'
    else:
        pos = lambda e: (e['x0'] + e['x1']) / 2
        lo, hi = 'top', 'bottom'
    groups = []
    for e in sorted(edges, key=pos):
        if groups and pos(e) - groups[-1][0] <= tol:
            groups[-1][1].append(e)
        else:
            groups.append([pos(e), [e]])
    out = []
    for p, grp in groups:
        cur = None
        for e in sorted(grp, key=lambda e: e[lo]):
            if cur is not None and e[lo] <= cur[hi] + gap:
                cur[hi] = max(cur[hi], e[hi])
                continue
            if cur is not None:
                out.append(cur)
            cur = dict(e)
        out.append(cur)
    for e in out:
        e['width'] = e['x1'] - e['x0']
        e['height'] = e['bottom'] - e['top']
    return out


def open_side_edges(edges_h, edges_v):
    out = []
    hs = sorted([e for e in edges_h if e['x1'] - e['x0'] >= 20], key=lambda e: e['top'])
    for i, a in enumerate(hs):
        for b in hs[i + 1:]:
            if b['top'] - a['top'] < 2:
                continue
            if abs(a['x0'] - b['x0']) > 3 or abs(a['x1'] - b['x1']) > 3:
                continue
            x0, x1 = max(a['x0'], b['x0']), min(a['x1'], b['x1'])
            inner = [v for v in edges_v if x0 + 3 < v['x0'] < x1 - 3
                     and v['top'] <= a['top'] + 2 and v['bottom'] >= b['top'] - 2]
            if inner:
                has_l = any(abs(v['x0'] - x0) <= 3 and v['top'] <= a['top'] + 2 and v['bottom'] >= b['top'] - 2 for v in edges_v)
                has_r = any(abs(v['x0'] - x1) <= 3 and v['top'] <= a['top'] + 2 and v['bottom'] >= b['top'] - 2 for v in edges_v)
                if not has_l:
                    out.append(_edge(a['x0'], a['top'], a['x0'], b['top'], 'v'))
                if not has_r:
                    out.append(_edge(a['x1'], a['top'], a['x1'], b['top'], 'v'))
            break
    return out


def _effective_cols(cells, ncols):
    nrows = 1 + max(c['r'] + c['rs'] - 1 for c in cells)
    aside = set()
    for c in cells:
        if c['rs'] >= nrows and c['cs'] == 1 and not c['chars'] and nrows >= 2:
            aside.add(c['c'])
    return ncols - len(aside)


def _content_axes(t, images):
    rows, cols = set(), set()
    arows, acols = set(), set()
    pics = False
    for c in t['cells']:
        pic = any(contains_pt(c['bbox'], ((im['x0'] + im['x1']) / 2, (im['top'] + im['bottom']) / 2), 0.5) for im in images)
        pics = pics or pic
        if c['chars'] or pic:
            rows.update(range(c['r'], c['r'] + c['rs']))
            cols.update(range(c['c'], c['c'] + c['cs']))
            if c['chars']:
                arows.add(c['r'])
                acols.add(c['c'])
    if not pics and min(len(arows), len(acols)) < 2:
        return 1, 1
    return len(rows), len(cols)


class _Band(tuple):
    def __new__(cls, bb):
        return super().__new__(cls, tuple(bb))
    cols = ()


def _header_of_text(bb, chars, cands):
    bs = median([c['size'] for c in chars], 10.0) if chars else 10.0
    w = bb[2] - bb[0]
    tops = set()
    for c in chars:
        if c['top'] < bb[3] - 1 or c['top'] > bb[3] + 14 * bs:
            continue
        if c['x0'] < bb[0] - 0.02 * w or c['x1'] > bb[2] + 0.02 * w:
            continue
        if any(contains(o['bbox'], (c['x0'], c['top'], c['x1'], c['bottom']), tol=1) for o in cands):
            continue
        tops.add(round(c['top'] / max(1.0, 1.1 * bs)))
    near = [c for c in chars if bb[3] - 1 <= c['top'] <= bb[3] + 4 * bs and bb[0] - 0.02 * w <= c['x0'] and c['x1'] <= bb[2] + 0.02 * w]
    return bool(near) and len(tops) >= 3


def find_ruled(pg, objs, chars, W, H):
    edges_h, edges_v = [], []
    for o in objs:
        for e in obj_edges(o):
            (edges_h if e['orientation'] == 'h' else edges_v).append(e)
    edges_h = merge_collinear(edges_h, 'h')
    edges_v = merge_collinear(edges_v, 'v')
    edges_v = edges_v + open_side_edges(edges_h, edges_v)
    if not edges_h or not edges_v:
        return [], [], edges_h, edges_v, []
    settings = {'vertical_strategy': 'explicit', 'horizontal_strategy': 'explicit',
                'explicit_vertical_lines': edges_v, 'explicit_horizontal_lines': edges_h,
                'snap_tolerance': 3, 'join_tolerance': 3, 'intersection_tolerance': 3, 'edge_min_length': 3}
    try:
        tables = TableFinder(pg, settings).tables
    except Exception:
        return [], [], edges_h, edges_v, []
    images = list(getattr(pg, 'images', None) or [])
    cands = []
    for t in tables:
        cells, nr, nc, xs, ys = _grid(t.cells)
        if not cells:
            continue
        cands.append({'bbox': (xs[0], ys[0], xs[-1], ys[-1]), 'cells': cells, 'nrows': nr, 'ncols': nc})
    cands.sort(key=lambda t: -area(t['bbox']))
    accepted, boxes, headers = [], [], []
    for t in cands:
        for c in t['cells']:
            c['chars'] = _chars_in(chars, c['bbox'])
        nonempty = sum(1 for c in t['cells'] if c['chars'])
        real = [c for c in t['cells'] if not c.get('hole')]
        if t['nrows'] >= 2 and t['ncols'] >= 2 and len(real) >= 3:
            if nonempty >= 2 and (nonempty >= 0.25 * len(t['cells']) or len(t['cells']) <= 8) \
                    and _effective_cols(t['cells'], t['ncols']) >= 2 \
                    and min(_content_axes(t, images)) >= 2 \
                    and sum(1 for c in t['cells'] if c.get('hole')) < 0.25 * t['nrows'] * t['ncols']:
                t['kind'] = 'ruled'
                accepted.append(t)
                continue
            if nonempty == 0:
                continue
        if t['nrows'] == 1 and t['ncols'] >= 2 and len(real) == len(t['cells']) == nonempty \
                and (t['bbox'][3] - t['bbox'][1]) <= 0.5 * H \
                and not any(o is not t and contains(o['bbox'], t['bbox'], tol=2) for o in cands):
            rws = [build_rows(c['chars']) for c in t['cells']]
            nl = [len(r) for r in rws]
            wide = all(max(sum(1 for ch in r['chars'] if ch['text'].strip()) for r in rw) >= 3 for rw in rws)
            if wide and sum(1 for n in nl if n >= 2) >= max(2, 0.5 * len(nl)) and not _header_of_text(t['bbox'], chars, cands):
                t['kind'] = 'ruled'
                accepted.append(t)
                continue
        for c in t['cells']:
            if c['chars'] and not c.get('hole'):
                boxes.append({'bbox': c['bbox'], 'src': 'grid'})
        if t['nrows'] == 1 and t['ncols'] >= 2 and nonempty >= 2:
            hb = _Band(t['bbox'])
            hb.cols = sorted((c['bbox'][0], c['bbox'][2]) for c in t['cells'] if not c.get('hole'))
            headers.append(hb)
    tops = []
    for t in accepted:
        parent = None
        for o in accepted:
            if o is t or area(o['bbox']) <= area(t['bbox']):
                continue
            for c in o['cells']:
                if contains(c['bbox'], t['bbox'], tol=2):
                    if parent is None or area(c['bbox']) < area(parent['bbox']):
                        parent = c
        if parent is not None:
            parent.setdefault('tables', []).append(t)
            t['nested'] = True
        else:
            tops.append(t)
    boxes = [b for b in boxes if not any(contains(t['bbox'], b['bbox'], tol=1) for t in accepted)]
    return tops, boxes, edges_h, edges_v, headers


def finalize_table(t, all_chars):
    used = set()

    def walk(tb):
        for c in tb['cells']:
            for sub in c.get('tables', []):
                walk(sub)
        for c in tb['cells']:
            chs = [ch for ch in _chars_in(all_chars, c['bbox']) if id(ch) not in used]
            for sub in c.get('tables', []):
                chs = [ch for ch in chs if not contains_pt(sub['bbox'], ((ch['x0'] + ch['x1']) / 2, (ch['top'] + ch['bottom']) / 2), 0.5)]
            for ch in chs:
                used.add(id(ch))
            _segs = []
            c['paras'] = [[{'text': ln['text'], 'bbox': ln['bbox'], 'size': ln['size'], 'bold': ln['bold'], 'weight': ln['weight'],
                            'font': ln['font'], 'color': ln['color']} for ln in p] for p in cell_paragraphs(chs, _segs)]
            c['_lines'] = []
            for s in _segs:
                c['_lines'].append([_line_nc(x) for x in resplit(s, 0.2 if c.get('cs', 1) >= 2 else 0.8)])
            c.pop('chars', None)
    walk(t)
    if _hcx('pdfbandcell') and not t.get('nested'):
        split_banded_columns(t)
        split_banded_rows(t)
    split_spanning_numbers(t)
    split_unruled_columns(t)
    split_unruled_rows(t)
    for c in t['cells']:
        c.pop('_lines', None)
    mark_header(t)

    def mark_nested(tb):
        for c in tb['cells']:
            for sub in c.get('tables', []):
                mark_header(sub)
                mark_nested(sub)
    mark_nested(t)
    return used


NUMERIC_RE = re.compile(r'^[\d.,%+\-()/ ]*\d[\d.,%+\-()/ ]*$')


def split_unruled_rows(t):
    if t.get('nested'):
        return
    def lines_of(c):
        return [ln for p in c.get('paras', []) for ln in p]
    def ov(a, b):
        return v_overlap(a['bbox'], b['bbox']) > 0.5 * min(a['bbox'][3] - a['bbox'][1], b['bbox'][3] - b['bbox'][1])
    def on(ls, ref):
        return all(any(ov(l, rl) for rl in ref) for l in ls)
    def script(l):
        k = sum(1 for ch in l['text'] if '\u2e80' <= ch <= '\u9fff' or '\uac00' <= ch <= '\ud7af')
        a = sum(1 for ch in l['text'] if ch.isascii() and ch.isalpha())
        return 'K' if k > a else ('L' if a > 0 else 'N')
    def bilingual(multi):
        ok = 0
        for c in multi:
            sc = {script(l) for l in lines_of(c)}
            if sc == {'N'}:
                continue
            if not {'K', 'L'} <= sc:
                return False
            ok += 1
        return ok >= 1
    def width(c):
        return sum(l['bbox'][2] - l['bbox'][0] for l in lines_of(c))
    def is_prose(tx):
        tx = tx.strip()
        return ' ' in tx and sum(1 for ch in tx if ch.isalpha()) >= 0.5 * len(tx.replace(' ', ''))
    def one_paragraph(c):
        ls = sorted(lines_of(c), key=lambda l: l['bbox'][1])
        return len(ls) >= 2 and all(c['bbox'][2] - l['bbox'][2] < 2.5 * l['size'] and l['bbox'][2] - l['bbox'][0] >= 0.6 * (c['bbox'][2] - c['bbox'][0]) and is_prose(l['text']) for l in ls[:-1])
    def centred_label(c, dense, dref):
        if c is dense:
            return False
        ls = sorted(lines_of(c), key=lambda l: l['bbox'][1])
        if len(ls) >= len(dref):
            return False
        idx = []
        for l in ls:
            m = [i for i, rl in enumerate(dref) if ov(l, rl)]
            if not m:
                return False
            idx.append(m[0])
        return all(b - a == 1 for a, b in zip(idx, idx[1:])) and idx[0] == len(dref) - 1 - idx[-1] and idx[0] > 0
    def centred_block(c):
        ls = lines_of(c)
        if len(ls) < 2:
            return False
        sz = median([l['size'] for l in ls], 10.0)
        mid = (c['bbox'][0] + c['bbox'][2]) / 2
        letters = sum(sum(1 for ch in l['text'] if ch.isalpha()) for l in ls) / len(ls)
        tops = sorted(l['bbox'][1] for l in ls)
        tight = all(b - a < 1.75 * sz for a, b in zip(tops, tops[1:]))
        return tight and letters >= 2 and all(abs((l['bbox'][0] + l['bbox'][2]) / 2 - mid) < 0.7 * sz for l in ls)
    def mixed_sizes(c):
        sz = [l['size'] for l in lines_of(c)]
        return max(sz) > 1.25 * min(sz)
    plan = {}
    for r in range(t['nrows']):
        cells = [c for c in t['cells'] if c['r'] == r and c['rs'] == 1 and not c.get('tables')]
        multi = [c for c in cells if len(lines_of(c)) >= 2]
        if len(multi) < 2:
            continue
        if all(centred_block(c) for c in multi) or any(mixed_sizes(c) for c in multi) or any(
                l['text'].strip() and all(unicodedata.category(ch) == 'So' for ch in l['text'].strip())
                for c in multi for l in lines_of(c)):
            continue
        if bilingual(multi):
            continue
        dense = max(multi, key=lambda c: (len(lines_of(c)), width(c)))
        if one_paragraph(dense):
            continue
        dref = sorted(lines_of(dense), key=lambda l: l['bbox'][1])
        has_num = any(all(NUMERIC_RE.match(l['text'].strip()) for l in lines_of(c)) and on(lines_of(c), dref)
                      for c in multi)
        aligned = [c for c in multi if on(lines_of(c), dref) and not centred_label(c, dense, dref)
                   and (has_num or not centred_block(c))]
        if dense not in aligned:
            continue
        if len(aligned) < 2:
            continue
        others = [c for c in aligned if c is not dense]
        sparse = max(others, key=lambda c: len(lines_of(c)))
        ref = None
        if len(lines_of(sparse)) == len(dref):
            shared = all(sum(1 for c in aligned if any(ov(l, rl) for l in lines_of(c))) >= 2 for rl in dref)
            if shared:
                ref = dref
                if len(dref) == 2 and any(is_prose(l['text']) for l in dref):
                    for c in cells:
                        ls = lines_of(c)
                        if len(ls) == 1 and not any(ov(ls[0], rl) for rl in dref):
                            ref = None
        elif len(lines_of(sparse)) >= 2:
            sref = sorted(lines_of(sparse), key=lambda l: l['bbox'][1])
            first_ok = ov(sref[0], dref[0])
            skips = any(not any(ov(dl, sl) for sl in sref) for dl in dref[1:-1]) if len(dref) > 2 else False
            rest_ok = True
            if first_ok and rest_ok and skips and len(lines_of(sparse)) >= 2 and len(dref) > len(sref):
                ref = sref
                if _hcx('pdfwraprow'):
                    aidx = [next((i for i, dl in enumerate(dref) if ov(dl, sl)), None) for sl in sref]
                    if None not in aidx and all(b - a == 1 for a, b in zip(aidx, aidx[1:])):
                        ref = None
        if ref is None:
            continue
        al = [c for c in aligned if c is dense or on(lines_of(c), ref)]
        if len(al) < 2 or (len(al) < len(multi) and len(ref) < 3):
            continue
        def label_like(c):
            ls = lines_of(c)
            if len(ls) <= 2:
                return True
            h = sum(l['bbox'][3] - l['bbox'][1] for l in ls) / len(ls)
            top = min(l['bbox'][1] for l in ls) - dref[0]['bbox'][1]
            bot = dref[-1]['bbox'][3] - max(l['bbox'][3] for l in ls)
            return abs(top - bot) < 1.2 * h
        if any(not label_like(c) for c in multi if not any(c is x for x in al)):
            continue
        if sum(1 for c in al if any(is_prose(l['text']) for l in lines_of(c))) >= 2 and any(
                len(lines_of(c)) != len(ref) for c in al):
            continue
        plan[r] = (sorted(ref, key=lambda l: l['bbox'][1]), al)
    if not plan:
        return
    start, cnt, k = {}, {}, 0
    for r in range(t['nrows']):
        start[r] = k
        cnt[r] = len(plan[r][0]) if r in plan else 1
        k += cnt[r]
    out = []
    for c in t['cells']:
        r0, r1 = c['r'], c['r'] + c['rs']
        if r0 in plan and c['rs'] == 1 and not c.get('tables'):
            ref, al = plan[r0]
            ls = lines_of(c)
            if len(ls) <= 1 or not any(c is x for x in al):
                d = dict(c)
                d['r'], d['rs'] = start[r0], cnt[r0]
                out.append(d)
                continue
            groups = [[] for _ in ref]
            for l in sorted(ls, key=lambda l: l['bbox'][1]):
                h = l['bbox'][3] - l['bbox'][1]
                j = 0
                for i, rl in enumerate(ref):
                    if l['bbox'][1] >= rl['bbox'][1] - 0.3 * h:
                        j = i
                groups[j].append(l)
            for j, rl in enumerate(ref):
                mine = groups[j]
                d = dict(c)
                d['r'], d['rs'] = start[r0] + j, 1
                d['paras'] = [mine] if mine else []
                ys = [x['bbox'][1] for x in mine] + [rl['bbox'][1]]
                ye = [x['bbox'][3] for x in mine] + [rl['bbox'][3]]
                d['bbox'] = (c['bbox'][0], min(ys) - 1, c['bbox'][2], max(ye) + 1)
                if not mine:
                    d['hole'] = True
                out.append(d)
        else:
            d = dict(c)
            d['r'] = start[r0]
            d['rs'] = sum(cnt[x] for x in range(r0, r1))
            out.append(d)
    t['cells'] = sorted(out, key=lambda c: (c['r'], c['c']))
    t['nrows'] = k


def _line_nc(s):
    return {'text': s['text'], 'bbox': s['bbox'], 'size': s['size'], 'bold': s['bold'], 'weight': s.get('weight', 400),
            'font': s['font'], 'color': s['color']}


def _is_placeholder(t):
    t = t.strip()
    return 0 < len(t) <= 2 and not any(ch.isalnum() for ch in t)


def split_banded_columns(t):
    xs = cluster_vals([c['bbox'][0] for c in t['cells']] + [c['bbox'][2] for c in t['cells']], 2.5)
    if len(xs) - 1 != t['ncols']:
        return
    ref = {}
    for c in t['cells']:
        if c['cs'] == 1 and not c.get('tables') and c.get('_lines'):
            bs = [s['bbox'] for ln in c['_lines'] for s in ln]
            if bs:
                ref.setdefault(c['c'], []).append((c['r'], union_all(bs)))
    new, changed = [], False
    for c in t['cells']:
        k0, k1 = c['c'], c['c'] + c['cs']
        lines = c.get('_lines', [])
        segs = [s for ln in lines for s in ln]
        if c['cs'] < 2 or c['rs'] > 1 or c.get('tables') or len(segs) < 2:
            new.append(c)
            continue
        sz = median([s['size'] for s in segs], 10.0)
        subs, ok = {k: [] for k in range(k0, k1)}, True
        for ln in lines:
            last = None
            for s in sorted(ln, key=lambda s: s['bbox'][0]):
                m = (s['bbox'][0] + s['bbox'][2]) / 2
                k = next((k for k in range(k0, k1) if xs[k] <= m <= xs[k + 1]), None)
                if k is None or s['bbox'][0] < xs[k] - 0.3 * sz or s['bbox'][2] > xs[k + 1] + 0.3 * sz:
                    ok = False
                    break
                if last and last[0] != k and s['bbox'][0] - last[1] < sz:
                    ok = False
                    break
                if last and last[0] == k:
                    q = subs[k][-1]
                    q['text'] += ' ' + s['text']
                    q['bbox'] = union_all([q['bbox'], s['bbox']])
                else:
                    subs[k].append(dict(s))
                last = (k, s['bbox'][2])
            if not ok:
                break
        full = [k for k in subs if subs[k]]
        if not ok or len(full) < 2:
            new.append(c)
            continue
        for k in full:
            u = union_all(s['bbox'] for s in subs[k])
            if len({r for r, b in ref.get(k, []) if abs(b[0] - u[0]) <= 0.2 * sz or abs(b[2] - u[2]) <= 0.2 * sz or abs(b[0] + b[2] - u[0] - u[2]) <= 0.4 * sz}) < 2:
                ok = False
        if not ok:
            new.append(c)
            continue
        changed = True
        for k in range(k0, k1):
            new.append({'r': c['r'], 'c': k, 'rs': 1, 'cs': 1, 'bbox': (xs[k], c['bbox'][1], xs[k + 1], c['bbox'][3]),
                        'paras': [subs[k]] if subs[k] else [], 'hole': not subs[k], '_lines': [[s] for s in subs[k]]})
    if changed:
        t['cells'] = sorted(new, key=lambda c: (c['r'], c['c']))


def split_banded_rows(t):
    first, band = {}, {}
    one = {(c['r'], c['rs']) for c in t['cells'] if c['rs'] >= 2 and sum(len(p) for p in c.get('paras', [])) == 1}
    for c in t['cells']:
        if c['rs'] == 1 and not c.get('tables'):
            b = band.get(c['r'])
            band[c['r']] = (min(b[0], c['bbox'][1]), max(b[1], c['bbox'][3])) if b else (c['bbox'][1], c['bbox'][3])
            ls = [s['bbox'] for ln in c.get('_lines', []) for s in ln]
            if ls:
                first.setdefault(c['r'], []).append(min(ls, key=lambda b: b[1]))
    new, changed = [], False
    for c in t['cells']:
        rows = range(c['r'], c['r'] + c['rs'])
        ls = sorted((l for p in c.get('paras', []) for l in p), key=lambda l: l['bbox'][1])
        ok = c['rs'] >= 2 and (c['r'], c['rs']) not in one and not c.get('tables') and len(ls) >= c['rs'] and all(r in band and r in first for r in rows)
        if ok:
            subs = {r: [] for r in rows}
            for l in ls:
                m = (l['bbox'][1] + l['bbox'][3]) / 2
                r = next((r for r in rows if band[r][0] <= m <= band[r][1]), None)
                if r is None:
                    ok = False
                    break
                subs[r].append(l)
            ok = ok and all(subs[r] and any(abs(subs[r][0]['bbox'][1] - b[1]) <= 0.3 * subs[r][0]['size'] or abs(subs[r][0]['bbox'][3] - b[3]) <= 0.3 * subs[r][0]['size']
                                            for b in first[r]) for r in rows)
            if ok and c['rs'] == 2 and _wraps(ls[0], ls[1], c['bbox'][2] - 0.5 * ls[0]['size'], ls[0]['size']):
                ok = False
        if not ok:
            new.append(c)
            continue
        changed = True
        for r in rows:
            new.append({'r': r, 'c': c['c'], 'rs': 1, 'cs': c['cs'], 'bbox': (c['bbox'][0], band[r][0], c['bbox'][2], band[r][1]),
                        'paras': [subs[r]], 'hole': False, '_lines': [[l] for l in subs[r]]})
    if changed:
        t['cells'] = sorted(new, key=lambda c: (c['r'], c['c']))


def split_spanning_numbers(t):
    if t.get('nested'):
        return
    edge = {}
    for c in t['cells']:
        if c['cs'] == 1 and not c.get('tables'):
            edge.setdefault(c['c'], []).append((c['bbox'][0], c['bbox'][2]))
    cols = {k: (median([a for a, b in v]), median([b for a, b in v])) for k, v in edge.items()}
    xs = cluster_vals([c['bbox'][0] for c in t['cells']] + [c['bbox'][2] for c in t['cells']], 2.5)
    if len(xs) - 1 == t['ncols']:
        cols = {k: (xs[k], xs[k + 1]) for k in range(t['ncols'])}
    new, changed = [], False
    for c in t['cells']:
        lines = [ln for ln in c.get('_lines', [])]
        segs = [s for ln in lines for s in ln]
        k0, k1 = c['c'], c['c'] + c['cs']
        if (c['cs'] < 2 or c.get('tables') or len(segs) < 2 or max(len(ln) for ln in lines) < 2
                or not all(_is_num(s['text']) or _is_placeholder(s['text']) for s in segs)
                or sum(1 for s in segs if _is_num(s['text'])) < 0.5 * len(segs)):
            new.append(c)
            continue
        tol = 0.5 * median([s['size'] for s in segs], 10.0)
        ccols = None
        if all(k in cols for k in range(k0, k1)):
            ccols = {k: cols[k] for k in range(k0, k1)}
        elif len(lines) >= 3:
            comp = _rivers([{'segs': ln} for ln in lines], min(s['bbox'][0] for s in segs) - 1,
                           max(s['bbox'][2] for s in segs) + 1, max(4.0, 0.7 * 2 * tol), 0)
            xs = [min(s['bbox'][0] for s in segs) - 1] + [(a + b) / 2 for a, b in comp] + [max(s['bbox'][2] for s in segs) + 1]
            if len(xs) - 1 == c['cs']:
                ccols = {k0 + i: (xs[i], xs[i + 1]) for i in range(c['cs'])}
        if ccols is None:
            new.append(c)
            continue
        cols_c = ccols
        ok, assign = True, []
        for s in segs:
            hit = [k for k in range(k0, k1) if cols_c[k][0] - tol <= s['bbox'][0] and s['bbox'][2] <= cols_c[k][1] + tol]
            if len(hit) != 1:
                ok = False
                break
            assign.append(hit[0])
        if not ok or len(set(assign)) < 2:
            new.append(c)
            continue
        changed = True
        subs = {k: [] for k in range(k0, k1)}
        i = 0
        for ln in lines:
            parts = {}
            for s in ln:
                parts.setdefault(assign[i], []).append(s)
                i += 1
            for k, ss in parts.items():
                ss.sort(key=lambda s: s['bbox'][0])
                m = dict(ss[0])
                m['text'] = ' '.join(s['text'] for s in ss)
                m['bbox'] = union_all(s['bbox'] for s in ss)
                subs[k].append(m)
        for k in range(k0, k1):
            nb = (cols_c[k][0], c['bbox'][1], cols_c[k][1], c['bbox'][3])
            new.append({'r': c['r'], 'c': k, 'rs': c['rs'], 'cs': 1, 'bbox': nb,
                        'paras': [subs[k]] if subs[k] else [], 'hole': not subs[k], '_lines': [subs[k]] if subs[k] else []})
    if changed:
        t['cells'] = sorted(new, key=lambda c: (c['r'], c['c']))


def split_unruled_columns(t):
    if t.get('nested'):
        return
    xs = cluster_vals([c['bbox'][0] for c in t['cells']] + [c['bbox'][2] for c in t['cells']], 2.5)
    nc = len(xs) - 1
    if nc != t['ncols'] or any(c['c'] + c['cs'] > nc for c in t['cells']):
        return
    cuts_by_col = {}
    for k in range(nc):
        cells = [c for c in t['cells'] if c['c'] == k and c['cs'] == 1 and not c.get('tables')]
        rows = [{'segs': ln} for c in cells for ln in c.get('_lines', [])]
        if len(rows) < 3:
            continue
        sz = median([s['size'] for r in rows for s in r['segs']], 10.0)
        rv = _rivers(rows, xs[k], xs[k + 1], max(5.0, 0.7 * sz), max(0, int(0.2 * len(rows))))
        good = []
        for r0, r1 in rv:
            cut = _best_cut(rows, r0, r1)
            left = sum(1 for r in rows if any(s['bbox'][2] <= cut for s in r['segs']))
            right = sum(1 for r in rows if any(s['bbox'][0] >= cut for s in r['segs']))
            if left >= 2 and right >= 2 and left + right >= 0.6 * len(rows) + 2:
                good.append(cut)
        if good:
            cuts_by_col[k] = good
    if not cuts_by_col:
        return
    newx = []
    for k in range(nc):
        newx.append(xs[k])
        newx.extend(cuts_by_col.get(k, []))
    newx.append(xs[-1])
    first = {}
    i = 0
    for k in range(nc):
        first[k] = i
        i += 1 + len(cuts_by_col.get(k, []))
    first[nc] = i
    out = []
    for c in t['cells']:
        k0, k1 = c['c'], c['c'] + c['cs']
        if c['cs'] == 1 and k0 in cuts_by_col and not c.get('tables'):
            bounds = [newx[first[k0] + j] for j in range(len(cuts_by_col[k0]) + 2)]
            subs = [[] for _ in range(len(bounds) - 1)]
            for ln in c.get('_lines', []):
                parts = {}
                for s in ln:
                    cx = (s['bbox'][0] + s['bbox'][2]) / 2
                    j = max(0, min(len(subs) - 1, sum(1 for b in bounds[1:-1] if cx > b)))
                    parts.setdefault(j, []).append(s)
                for j, ss in parts.items():
                    ss.sort(key=lambda s: s['bbox'][0])
                    merged = dict(ss[0])
                    merged['text'] = ' '.join(s['text'] for s in ss)
                    merged['bbox'] = union_all(s['bbox'] for s in ss)
                    subs[j].append(merged)
            for j, lines in enumerate(subs):
                nb = (bounds[j], c['bbox'][1], bounds[j + 1], c['bbox'][3])
                out.append({'r': c['r'], 'c': first[k0] + j, 'rs': c['rs'], 'cs': 1, 'bbox': nb,
                            'paras': [lines] if lines else [], 'hole': not lines})
        else:
            d = dict(c)
            d['c'] = first[k0]
            d['cs'] = first[k1] - first[k0]
            out.append(d)
    t['cells'] = sorted(out, key=lambda c: (c['r'], c['c']))
    t['ncols'] = len(newx) - 1


def _fills_in(objs, b):
    return [o for o in objs if o['fill'] and not o['white_fill'] and frac_inside(b, o['bbox']) > 0.9]


_PURE_NUM_RE = re.compile(r'^[\s\-+.,\d]+$')
_YEAR_RE = re.compile(r'^(1[89]|20)\d\d\s*년?$')


def _lum(color):
    try:
        v = [float(x) for x in str(color).strip('[]').split(',')]
    except Exception:
        return None
    if len(v) == 1:
        return v[0]
    if len(v) == 3:
        return 0.3 * v[0] + 0.59 * v[1] + 0.11 * v[2]
    if len(v) == 4:
        return (1 - v[3]) * (1 - (0.3 * v[0] + 0.59 * v[1] + 0.11 * v[2]))
    return None


def _bigrams(s):
    s = re.sub(r'\s+', '', s)
    return {s[i:i + 2] for i in range(len(s) - 1)}


def mark_header(t, objs=None):
    cells = t['cells']
    t.pop('_hweak', None)
    if t['nrows'] < 2:
        return
    row0 = [c for c in cells if c['r'] == 0]
    hdr_rows = max((c['rs'] for c in row0), default=1)
    if hdr_rows >= t['nrows']:
        hdr_rows = 1

    def ctext(c):
        return ' '.join(ln['text'] for p in c.get('paras', []) for ln in p)

    def bold(c):
        lns = [ln for p in c.get('paras', []) for ln in p]
        return bool(lns) and all(ln['bold'] for ln in lns)

    def lums(cs):
        return [_lum(ln.get('color')) for c in cs for p in c.get('paras', []) for ln in p]
    head = [c for c in cells if c['r'] < hdr_rows]
    body = [c for c in cells if c['r'] >= hdr_rows]
    is_hdr = False
    if head and all(bold(c) or not ctext(c) for c in head) and not all(bold(c) or not ctext(c) for c in body):
        is_hdr = True
    else:
        hl, bl = [x for x in lums(head) if x is not None], [x for x in lums(body) if x is not None]
        if hl and bl and min(hl) >= 0.85 and sum(1 for x in bl if x >= 0.85) <= 0.2 * len(bl):
            is_hdr = True
        else:
            htxt = [c for c in head if ctext(c)]
            btxt = [c for c in body if ctext(c)]
            hn = sum(1 for c in head if NUM_CELL_RE.match(ctext(c) or 'x'))
            hpure = sum(1 for c in head if _PURE_NUM_RE.match(ctext(c) or 'x') and not _YEAR_RE.match(ctext(c).strip()))
            bn = sum(1 for c in btxt if NUM_CELL_RE.match(ctext(c)))
            looks_data = (
                sum(c['cs'] for c in row0 if ctext(c)) < 0.5 * max(t['ncols'], len(row0))
                or hpure >= 0.5 * max(1, len(htxt))
            )
            if not looks_data:
                r1 = [c for c in body if c['r'] == hdr_rows and c['rs'] == 1]
                for hc in head:
                    ht = ctext(hc)
                    if len(ht.replace(' ', '')) < 6:
                        continue
                    for bc in r1:
                        if bc['c'] == hc['c']:
                            A, B = _bigrams(ht), _bigrams(ctext(bc))
                            if A and B and len(A & B) / len(A | B) >= 0.5:
                                looks_data = True
            if looks_data:
                pass
            elif hn == 0 and bn >= 0.3 * max(1, len(btxt)):
                is_hdr = True
                t['_hweak'] = True
            elif t['nrows'] >= 3 and all(len(ctext(c)) <= 30 for c in head) and htxt:
                is_hdr = True
                t['_hweak'] = True
            elif (t['nrows'] == 2 and len(htxt) == len(head) and len(head) >= 2
                  and all(len(ctext(c)) <= 14 for c in head)
                  and sum(len(ctext(c)) for c in btxt) >= 2 * sum(len(ctext(c)) for c in head)):
                t['_hweak'] = True
                is_hdr = True
    if hdr_rows == 1 and t['nrows'] >= 3 and len([c for c in row0 if ctext(c)]) == 1 \
            and len(row0) == 1 and row0[0]['cs'] >= 2:
        r1 = [c for c in cells if c['r'] == 1]
        r1t = [c for c in r1 if ctext(c)]
        r2 = [c for c in cells if c['r'] == 2 and c['rs'] == 1]
        if (len(r1t) >= 2 and len(r1t) == len(r1) and all(len(ctext(c)) <= 30 for c in r1t)
                and not any(NUM_CELL_RE.match(ctext(c)) for c in r1t)
                and not any(c['rs'] > 1 for c in r1)):
            sim = False
            for hc in r1t:
                ht = ctext(hc)
                for bc in r2:
                    if bc['c'] == hc['c'] and len(ht.replace(' ', '')) >= 6:
                        A, B = _bigrams(ht), _bigrams(ctext(bc))
                        if A and B and len(A & B) / len(A | B) >= 0.5:
                            sim = True
            if not sim:
                for c in cells:
                    c['header'] = c['r'] < 2
                return
    if is_hdr:
        def rowcells(r):
            return [c for c in cells if c['r'] == r and ctext(c)]
        for _ in range(3):
            cur = rowcells(hdr_rows)
            nxt = rowcells(hdr_rows + 1)
            if hdr_rows + 1 >= t['nrows'] or len(cur) < 2 or not nxt:
                break
            if any(NUM_CELL_RE.match(ctext(c)) for c in cur) or any(len(ctext(c)) > 40 for c in cur):
                break
            if any(c['r'] == hdr_rows and c['rs'] > 1 for c in cells):
                break
            if len(nxt) < 2 or sum(1 for c in nxt if _PURE_NUM_RE.match(ctext(c))) < 0.6 * len(nxt):
                nn = rowcells(hdr_rows + 2)
                if (hdr_rows + 2 < t['nrows'] and len(nxt) >= 2 and len(nn) >= 2
                        and not any(NUM_CELL_RE.match(ctext(c)) for c in nxt)
                        and sum(1 for c in nn if _PURE_NUM_RE.match(ctext(c))) >= 0.6 * len(nn)):
                    hdr_rows += 1
                    continue
                break
            hdr_rows += 1
            break
    for c in cells:
        c['header'] = bool(is_hdr and c['r'] < hdr_rows)


def find_boxes(objs, segs, tables, W, H):
    pa = W * H
    boxes = []
    for o in objs:
        if o['kind'] == 'line':
            continue
        b = o['bbox']
        w, h = b[2] - b[0], b[3] - b[1]
        if w < 12 or h < 8 or area(b) > 0.6 * pa:
            continue
        if o['kind'] == 'curve' and len(o['pts']) < 4:
            continue
        if not o['stroke'] and not o['fill']:
            continue
        if any(frac_inside(b, t['bbox']) > 0.8 for t in tables):
            continue
        inside, cut = 0, False
        for s in segs:
            f = frac_inside(s['bbox'], b)
            if f >= 0.85:
                inside += 1
            elif f > 0.15:
                cut = True
                break
        if inside and not cut:
            boxes.append({'bbox': b, 'src': o['kind'], 'obj': id(o)})
    boxes += _line_frames(objs, segs, tables, W, H)
    out = []
    for bx in sorted(boxes, key=lambda x: -area(x['bbox'])):
        if any(inter_area(bx['bbox'], o['bbox']) > 0.9 * max(area(bx['bbox']), area(o['bbox'])) for o in out):
            continue
        out.append(bx)
    return out


def _line_frames(objs, segs, tables, W, H):
    if not segs:
        return []
    em = median([s['size'] for s in segs], 10.0)
    tol = max(1.5, 0.3 * em)
    V, Hh = [], []
    for o in objs:
        b = o['bbox']
        w, h = b[2] - b[0], b[3] - b[1]
        if not o['stroke'] and not (o['kind'] == 'rect' and o['fill'] and not o['white_fill']):
            continue
        if o['kind'] not in ('line', 'rect'):
            continue
        if w <= 2 and h >= 1.0 * em:
            V.append(((b[0] + b[2]) / 2, b[1], b[3]))
        elif h <= 2 and w >= 1.5 * em:
            Hh.append(((b[1] + b[3]) / 2, b[0], b[2]))
    if len(V) < 2 or not Hh:
        return []
    V = sorted(set((round(x, 1), round(t, 1), round(bt, 1)) for x, t, bt in V))
    Hh = sorted(set((round(y, 1), round(a, 1), round(c, 1)) for y, a, c in Hh))
    pa = W * H
    out = []
    _vx = [v[0] for v in V]
    _hy = [h[0] for h in Hh]
    Hl = [h for h in Hh if h[2] - h[1] >= 3 * em]
    _hyl = [h[0] for h in Hl]; _Li = [k for k, v in enumerate(V) if v[2] - v[1] >= 1.5 * em]; _VL = [V[k] for k in _Li]
    for i, (xl, tl, bl) in enumerate(V):
        _j0 = bisect.bisect_left(_vx, xl + 12 - 1e-6, i + 1)
        while _j0 < len(V) and _vx[_j0] - xl < 12:
            _j0 += 1
        for (xr, tr, br) in (V[_j0:] if bl - tl >= 1.5 * em else _VL[bisect.bisect_left(_Li, _j0):]):
            if xr - xl < 12:
                continue
            if max(bl - tl, br - tr) < 1.5 * em:
                continue
            top, bot = min(tl, tr), max(bl, br)
            lo, hi = max(tl, tr), min(bl, br)
            tabbed, tha = False, 0.0
            short = hi - lo < 0.6 * (bot - top) or bot - top < 8
            if short or abs(tl - tr) > tol:
                ty = None
                for hy, ha, hc in Hl[bisect.bisect_left(_hyl, lo - 3 * em - 1e-6):bisect.bisect_right(_hyl, lo - tol + 1e-6)]:
                    if (lo - 3 * em <= hy <= lo - tol and hc - ha >= 3 * em and ha > xl - tol and hc < xr + tol
                            and (abs(hc - xr) <= tol or abs(ha - xl) <= tol)):
                        if ty is None or hy < ty:
                            ty, tha = hy, ha
                if ty is not None and (hi - ty < 2 * em or min(tl, tr) > ty + tol):
                    ty = None
                if ty is not None and (
                        any(xl + tol < vx < xr - tol and vt <= ty + 2 * em and vb >= hi - 2 * em for vx, vt, vb in V)
                        or any(vx < min(xl, xr) - tol and min(vb, hi) - max(vt, ty) >= 0.5 * (hi - ty)
                               for vx, vt, vb in V)):
                    ty = None
                if ty is None and short:
                    continue
                if ty is not None:
                    top, bot, tabbed = ty, hi, True
            if min(bl - tl, br - tr) < 1.5 * em and not tabbed:
                continue
            def closes(y):
                return any(abs(hy - y) <= tol and ha <= xl + tol and hc >= xr - tol
                           for hy, ha, hc in Hh[bisect.bisect_left(_hy, y - tol - 1e-6):bisect.bisect_right(_hy, y + tol + 1e-6)])
            if not tabbed and not ((abs(bl - br) <= tol) and closes(bot)) and not ((abs(tl - tr) <= tol) and closes(top)):
                continue
            b = (xl, top, xr, bot)
            if area(b) > 0.6 * pa or any(frac_inside(b, t['bbox']) > 0.8 for t in tables):
                continue
            inside, cut = 0, False
            for s in segs:
                f = frac_inside(s['bbox'], b)
                if tabbed and s['bbox'][2] <= tha + tol and s['bbox'][1] < ty + tol and f > 0.15:
                    inside += f >= 0.85
                    continue
                if f >= 0.85:
                    inside += 1
                elif f > 0.15:
                    cut = True
                    break
            if inside and not cut:
                out.append({'bbox': b, 'src': 'frame'})
    return out


def _uf_clusters(items, gap):
    n = len(items)
    parent = list(range(n))

    def find(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i
    bbs = [expand(it['bbox'], gap) for it in items]
    order = sorted(range(n), key=lambda i: bbs[i][0])
    if n >= 256:
        import numpy as np
        B = np.array([bbs[i] for i in order], dtype=np.float64)
        x0s, y0s, x2s, y3s = B[:, 0], B[:, 1], B[:, 2], B[:, 3]
        ends = np.searchsorted(x0s, x2s, side='right')
        par = np.arange(n)

        def roots_of(idx):
            r = par[idx]
            while True:
                r2 = par[r]
                if (r2 == r).all():
                    return r
                r = r2
        vv = (y3s >= y0s) & (x2s >= x0s)
        vvl = vv.tolist()
        for ii in range(n - 1):
            e = int(ends[ii])
            if e <= ii + 1:
                continue
            sl = slice(ii + 1, e)
            if vvl[ii]:
                ok = vv[sl] & (y3s[sl] >= y0s[ii]) & (y0s[sl] <= y3s[ii]) & (x2s[sl] >= x0s[ii])
            else:
                ok = ((np.minimum(y3s[ii], y3s[sl]) - np.maximum(y0s[ii], y0s[sl]) >= 0)
                      & (np.minimum(x2s[ii], x2s[sl]) - np.maximum(x0s[ii], x0s[sl]) >= 0))
            hit = ok.nonzero()[0]
            if hit.size:
                idx = np.append(hit + (ii + 1), ii)
                r = roots_of(idx)
                mn = r.min()
                if (r != mn).any():
                    ur = np.unique(r)
                    par[ur[1:]] = ur[0]
                par[idx] = mn
        allr = roots_of(np.arange(n))
        labo = np.empty(n, dtype=allr.dtype)
        labo[np.array(order)] = allr
        roots = labo.tolist()
        groups = {}
        for i in range(n):
            groups.setdefault(roots[i], []).append(items[i])
        return list(groups.values())
    else:
        for ii, i in enumerate(order):
            for j in order[ii + 1:]:
                if bbs[j][0] > bbs[i][2]:
                    break
                if v_overlap(bbs[i], bbs[j]) >= 0 and h_overlap(bbs[i], bbs[j]) >= 0:
                    a, b = find(i), find(j)
                    if a != b:
                        parent[a] = b
    groups = {}
    for i in range(n):
        groups.setdefault(find(i), []).append(items[i])
    return list(groups.values())


def _is_frame(cl, bb):
    for o in cl:
        b = o['bbox']
        thin = (b[3] - b[1]) <= 3 or (b[2] - b[0]) <= 3
        if o['kind'] == 'curve' and not thin:
            if (b[2] - b[0]) > 20 and (b[3] - b[1]) > 20:
                if o['fill'] and not o['white_fill']:
                    return False
                continue
        if o['kind'] == 'rect' and not thin and not (o['fill'] and not o['white_fill']):
            continue
        if o['kind'] == 'rect' and not thin:
            return False
        near = (abs(b[0] - bb[0]) < 4 or abs(b[2] - bb[2]) < 4 or abs(b[1] - bb[1]) < 4 or abs(b[3] - bb[3]) < 4)
        if not near:
            return False
    tol = max(4.0, 0.15 * min(bb[2] - bb[0], bb[3] - bb[1]))
    hs = [o['bbox'] for o in cl if (o['bbox'][3] - o['bbox'][1]) <= 3 and (o['bbox'][2] - o['bbox'][0]) > 3]
    vs = [o['bbox'] for o in cl if (o['bbox'][2] - o['bbox'][0]) <= 3 and (o['bbox'][3] - o['bbox'][1]) > 3]
    if hs and not any(abs(b[1] - bb[1]) < tol or abs(b[3] - bb[3]) < tol for b in hs):
        return False
    if vs and not any(abs(b[0] - bb[0]) < tol or abs(b[2] - bb[2]) < tol for b in vs):
        return False
    return True


def _blank_raster(im):
    try:
        st = im.get('stream')
        w, h = im.get('srcsize') or (0, 0)
        if st is None or w * h < 1024:
            return False
        if st.attrs.get('SMask') is not None or st.attrs.get('Mask') is not None or st.attrs.get('ImageMask'):
            return False
        raw = st.rawdata
        if len(raw) > 0.02 * w * h:
            return False
        flt = str(st.attrs.get('Filter', ''))
        if 'DCT' in flt:
            import io
            from PIL import Image
            pim = Image.open(io.BytesIO(raw))
            pim.draft('RGB', (64, 64))
            ext = pim.convert('RGB').getextrema()
            return all(hi - lo <= 3 for lo, hi in ext)
        if 'Flate' in flt or 'LZW' in flt:
            data = st.get_data()
            return len(data) >= 64 and not data.replace(data[:1], b'')
        return False
    except Exception:
        return False


def _flat_masked(im):
    try:
        st = im.get('stream')
        w, h = im.get('srcsize') or (0, 0)
        if st is None or w * h < 1024 or st.attrs.get('SMask') is None or st.attrs.get('ImageMask'):
            return False
        raw = st.rawdata
        if raw is not None and len(raw) > 0.02 * w * h:
            return False
        flt = str(st.attrs.get('Filter', ''))
        if 'DCT' in flt:
            return raw is not None and _dct_blank(raw)
        if 'Flate' in flt or 'LZW' in flt:
            data = st.get_data()
            n = len(data) // int(w * h)
            n = n if 1 <= n <= 4 and len(data) == n * int(w * h) else 1
            return len(data) >= 64 and data == data[:n] * (len(data) // n)
        return False
    except Exception:  # noqa: BLE001
        return False


def _shape_on(b, objs):
    w, h = b[2] - b[0], b[3] - b[1]
    for o in objs:
        s = o['bbox']
        if o['fill'] and o['kind'] != 'line' and 0.8 * w <= s[2] - s[0] <= 1.25 * w and 0.8 * h <= s[3] - s[1] <= 1.25 * h \
                and abs(s[0] + s[2] - b[0] - b[2]) <= 2 * max(4.0, 0.1 * w) and abs(s[1] + s[3] - b[1] - b[3]) <= 2 * max(4.0, 0.1 * h):
            return True
    return False


def _render_gray(pg, scale=1.5):
    try:
        import numpy as np
        im = fastpath.gray_image(pg, int(72 * scale))
        return np.asarray(im), scale
    except Exception:
        return None


def _unpainted_segs(segs, shot):
    import numpy as np
    arr, sc = shot
    h_, w_ = arr.shape
    out = set()
    for s in segs:
        if s['nchar'] < 2:
            continue
        a0, b0, a1, b1 = [int(round(v * sc)) for v in s['bbox']]
        a0, b0, a1, b1 = max(a0, 0), max(b0, 0), min(a1, w_), min(b1, h_)
        if (a1 - a0) * (b1 - b0) < 60 or a1 - a0 < 4 or b1 - b0 < 14:
            continue
        reg = arr[b0:b1, a0:a1].astype(np.int16)
        keep = np.ones(reg.shape, bool)
        for o in segs:
            if o is s or inter_area(o['bbox'], s['bbox']) <= 0:
                continue
            c0, d0, c1, d1 = [int(round(v * sc)) for v in o['bbox']]
            c0, d0, c1, d1 = max(c0 - 1, a0), max(d0 - 1, b0), min(c1 + 1, a1), min(d1 + 1, b1)
            if c1 > c0 and d1 > d0:
                keep[d0 - b0:d1 - b0, c0 - a0:c1 - a0] = False
        px = reg[keep]
        if px.size < 60 or px.size < 0.2 * reg.size:
            continue
        bg = np.bincount(px.astype(np.uint8).ravel(), minlength=256).argmax()
        if int((np.abs(px - bg) > 12).sum()) <= 1:
            out.add(id(s))
    return out


def _unpainted_overdraw(segs, shot):
    runs_all = []
    for s in segs:
        by = {}
        for c in s.get('_chars') or []:
            if c['text'].strip():
                by.setdefault((c['fontname'], round(c['size'], 1)), []).append(c)
        if len(by) < 2:
            continue
        runs = [{'bbox': union_all((c['x0'], c['top'], c['x1'], c['bottom']) for c in cs), 'nchar': len(cs), 'chars': cs}
                for cs in by.values()]
        if any(inter_area(a['bbox'], b['bbox']) > 0.3 * min(area(a['bbox']), area(b['bbox']))
               for i, a in enumerate(runs) for b in runs[i + 1:]):
            runs_all.append(runs)
    out = set()
    for runs in runs_all:
        gh = _unpainted_segs(runs, shot)
        if len(gh) == len(runs):
            continue
        for r in runs:
            if id(r) in gh:
                out |= {id(c) for c in r['chars']}
                c0 = r['chars'][0]
                out |= {id(c) for sg in segs for c in sg.get('_chars') or []
                        if not c['text'].strip() and c['fontname'] == c0['fontname'] and round(c['size'], 1) == round(c0['size'], 1)
                        and inter_area((c['x0'], c['top'], c['x1'], c['bottom']), r['bbox']) > 0}
    return out


def _buried_chars(chars, skip):
    ch = [c for c in chars if c['text'].strip()]

    def rkey(c):
        return (c['fontname'], round(c['size'], 1), round(c['top'] / 1.5))
    rlen = None
    cell = 16.0
    todo = [c for c in ch if id(c) not in skip and c['x1'] - c['x0'] > 0 and c['bottom'] - c['top'] > 0]
    if not todo:
        return []
    thr = 1.15 * min(c['size'] for c in todo)
    grid = {}
    mxs = None
    for c in ch:
        if not c['size'] >= thr:
            continue
        if mxs is None or c['size'] > mxs:
            mxs = c['size']
        for gx in range(int(c['x0'] // cell), int(c['x1'] // cell) + 1):
            for gy in range(int(c['top'] // cell), int(c['bottom'] // cell) + 1):
                grid.setdefault((gx, gy), []).append(c)
    if not grid:
        return []
    out = []
    for c in todo:
        if 1.15 * c['size'] > mxs:
            continue
        seen = {}
        for gx in range(int(c['x0'] // cell), int(c['x1'] // cell) + 1):
            for gy in range(int(c['top'] // cell), int(c['bottom'] // cell) + 1):
                for o in grid.get((gx, gy), ()):
                    if o['size'] >= 1.15 * c['size'] and o['x0'] < c['x1'] and o['x1'] > c['x0'] and o['top'] < c['bottom'] and o['bottom'] > c['top']:
                        seen[id(o)] = o
        if not seen:
            continue
        n = hit = 0
        for i in range(4):
            for j in range(4):
                x = c['x0'] + (i + 0.5) * (c['x1'] - c['x0']) / 4
                y = c['top'] + (j + 0.5) * (c['bottom'] - c['top']) / 4
                n += 1
                if any(o['x0'] <= x <= o['x1'] and o['top'] <= y <= o['bottom'] for o in seen.values()):
                    hit += 1
        if hit >= 0.7 * n:
            if rlen is None:
                rlen = {}
                for cc in ch:
                    k = rkey(cc)
                    rlen[k] = rlen.get(k, 0) + 1
            if 2 * rlen[rkey(c)] <= max(rlen[rkey(o)] for o in seen.values()):
                out.append(c)
    return out


def _hidden_small_chars(pg, chars, body_size, W, H):
    import numpy as np
    cand = [c for c in chars if c['text'].strip() and c['size'] < 0.8 * body_size]
    cand += _buried_chars(chars, {id(c) for c in cand})
    if len(cand) < 8:
        return set()
    small = sorted(c['size'] for c in cand)[len(cand) // 10]
    sc = min(8.0, max(1.5, 20.0 / max(small, 0.1)), (3.0e7 / max(W * H, 1.0)) ** 0.5)
    try:
        im = fastpath.gray_image(pg, int(72 * sc))
        arr = np.asarray(im)
    except Exception:
        return set()
    h_, w_ = arr.shape
    sx, sy = w_ / W, h_ / H
    cand_ids = {id(c) for c in cand}
    ref = [c for c in chars if c['text'].isalnum() and c['size'] >= 0.8 * body_size][:400:max(1, len([c for c in chars if c['size'] >= 0.8 * body_size]) // 60)]
    if ref:
        good = 0
        for c in ref:
            r_ = arr[int(max(c['top'], 0) * sy):int(min(c['bottom'], H) * sy + 0.999), int(max(c['x0'], 0) * sx):int(min(c['x1'], W) * sx + 0.999)]
            if r_.size and int((np.abs(r_.astype(np.int16) - np.bincount(r_.ravel(), minlength=256).argmax()) > 12).sum()) > 1:
                good += 1
        if good < 0.85 * len(ref):
            return set()
    allb = [(c['x0'], c['top'], c['x1'], c['bottom']) for c in chars if c['text'].strip() and id(c) not in cand_ids]
    cell = max(8.0, 3 * body_size)
    grid = {}
    for i, b in enumerate(allb):
        for gx in range(int(b[0] // cell), int(b[2] // cell) + 1):
            for gy in range(int(b[1] // cell), int(b[3] // cell) + 1):
                grid.setdefault((gx, gy), []).append(i)
    status = {}
    covered = set()
    for c in cand:
        if c['size'] * min(sx, sy) < 5:
            continue
        if not c['text'].isalnum():
            status[id(c)] = 'unknown'
            continue
        cb = (c['x0'], c['top'], c['x1'], c['bottom'])
        a0, b0 = int(max(cb[0], 0) * sx), int(max(cb[1], 0) * sy)
        a1, b1 = int(min(cb[2], W) * sx + 0.999), int(min(cb[3], H) * sy + 0.999)
        if a1 - a0 < 2 or b1 - b0 < 2:
            continue
        keep = np.ones((b1 - b0, a1 - a0), bool)
        seen = set()
        for gx in range(int(cb[0] // cell), int(cb[2] // cell) + 1):
            for gy in range(int(cb[1] // cell), int(cb[3] // cell) + 1):
                seen.update(grid.get((gx, gy), ()))
        for j in seen:
            ob = allb[j]
            if inter_area(ob, cb) <= 0.08 * area(cb):
                continue
            c0, d0 = max(int(ob[0] * sx) - a0, 0), max(int(ob[1] * sy) - b0, 0)
            c1, d1 = min(int(ob[2] * sx + 0.999) - a0, a1 - a0), min(int(ob[3] * sy + 0.999) - b0, b1 - b0)
            if c1 > c0 and d1 > d0:
                keep[d0:d1, c0:c1] = False
        reg = arr[b0:b1, a0:a1]
        bg = np.bincount(reg.ravel(), minlength=256).argmax()
        ink = np.abs(reg.astype(np.int16) - bg) > 12
        if int(ink.sum()) <= 1:
            status[id(c)] = 'hidden'
        elif keep.mean() < 0.3:
            status[id(c)] = 'unknown'
            covered.add(id(c))
        else:
            status[id(c)] = 'hidden' if int((ink & keep).sum()) <= 1 else 'shown'
    if not any(v == 'hidden' for v in status.values()):
        return set()
    by = {id(c): c for c in cand}
    ids = list(status)
    parent = {i: i for i in ids}

    def find(a):
        while parent[a] != a:
            parent[a] = parent[parent[a]]
            a = parent[a]
        return a
    cs = 2.0
    g2 = {}
    for i in ids:
        c = by[i]
        g2.setdefault((int(c['x0'] // (cs * 4)), int(c['top'] // (cs * 4))), []).append(i)
    for i in ids:
        c = by[i]
        gx, gy = int(c['x0'] // (cs * 4)), int(c['top'] // (cs * 4))
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                for j in g2.get((gx + dx, gy + dy), ()):
                    if j <= i:
                        continue
                    o = by[j]
                    m = 0.6 * max(c['size'], o['size'])
                    if (o['x0'] - c['x1'] <= m and c['x0'] - o['x1'] <= m and o['top'] - c['bottom'] <= m
                            and c['top'] - o['bottom'] <= m):
                        parent[find(i)] = find(j)
    runs = {}
    for i in ids:
        runs.setdefault(find(i), []).append(i)
    out = set()
    for r in runs.values():
        if any(status[i] == 'shown' for i in r):
            shown = [by[i] for i in r if status[i] == 'shown']
            for i in r:
                if status[i] == 'hidden':
                    out.add(i)
                elif status[i] == 'unknown' and by[i]['text'].isalnum():
                    cb = (by[i]['x0'], by[i]['top'], by[i]['x1'], by[i]['bottom'])
                    if any(inter_area(cb, (o['x0'], o['top'], o['x1'], o['bottom'])) > 0.3 * area(cb) for o in shown):
                        out.add(i)
        elif any(status[i] == 'hidden' for i in r):
            out |= set(r)
        else:
            out |= {i for i in r if i in covered}
    return out


def _phantom_vector(f, segs, shot):
    import numpy as np
    arr, sc = shot
    h_, w_ = arr.shape
    x0, y0, x1, y1 = [int(round(v * sc)) for v in f['bbox']]
    x0, y0, x1, y1 = max(0, x0), max(0, y0), min(w_, x1), min(h_, y1)
    if x1 - x0 < 3 or y1 - y0 < 3:
        return False
    reg = arr[y0:y1, x0:x1].astype(np.int16)
    keep = np.ones(reg.shape, bool)
    pad = 1
    for s in segs:
        b = s['bbox']
        a0, b0, a1, b1 = [int(round(v * sc)) for v in b]
        a0, b0, a1, b1 = max(a0 - pad, x0), max(b0 - pad, y0), min(a1 + pad, x1), min(b1 + pad, y1)
        if a1 > a0 and b1 > b0:
            keep[b0 - y0:b1 - y0, a0 - x0:a1 - x0] = False
    px = reg[keep]
    if px.size < 50:
        return False
    bg = np.bincount(px.astype(np.uint8).ravel(), minlength=256).argmax()
    ink = float((np.abs(px - bg) > 12).mean())
    return ink < 0.004


def _background_marks(pg, bg_fig, segs, W, H, body_size):
    import numpy as np
    shot = _render_gray(pg)
    if not shot:
        return []
    arr, sc = shot
    body_size = min(body_size, 0.013 * H)
    a = arr.astype(np.int16)
    gx = np.abs(np.diff(a, axis=1, prepend=a[:, :1]))
    gy = np.abs(np.diff(a, axis=0, prepend=a[:1, :]))
    gm_ = np.maximum(gx, gy)
    edge = gm_ > 10
    h_, w_ = edge.shape
    pad = 2
    for s in segs:
        a0, b0, a1, b1 = [int(round(v * sc)) for v in s['bbox']]
        edge[max(0, b0 - pad):min(h_, b1 + pad), max(0, a0 - pad):min(w_, a1 + pad)] = False
    if edge.mean() > 0.03:
        return []
    blk = max(2, int(round(0.25 * body_size * sc)))
    gh, gw = h_ // blk, w_ // blk
    g = edge[:gh * blk, :gw * blk].reshape(gh, blk, gw, blk).any(axis=(1, 3))
    r = max(1, int(round(0.35 * body_size * sc / blk)))
    d = np.zeros_like(g)
    for dy in range(-r, r + 1):
        for dx in range(-r, r + 1):
            if dx * dx + dy * dy <= r * r:
                sy = slice(max(0, dy), gh + min(0, dy)); ty = slice(max(0, -dy), gh + min(0, -dy))
                sx = slice(max(0, dx), gw + min(0, dx)); tx = slice(max(0, -dx), gw + min(0, -dx))
                d[ty, tx] |= g[sy, sx]
    lab = np.zeros(d.shape, np.int32)
    out = []
    n = 0
    for y0 in range(gh):
        for x0 in range(gw):
            if d[y0, x0] and not lab[y0, x0]:
                n += 1
                st = [(y0, x0)]
                lab[y0, x0] = n
                ys, xs = [], []
                while st:
                    y, x = st.pop()
                    ys.append(y); xs.append(x)
                    for yy, xx in ((y + 1, x), (y - 1, x), (y, x + 1), (y, x - 1)):
                        if 0 <= yy < gh and 0 <= xx < gw and d[yy, xx] and not lab[yy, xx]:
                            lab[yy, xx] = n
                            st.append((yy, xx))
                gm = g[min(ys):max(ys) + 1, min(xs):max(xs) + 1]
                bx = [(min(xs) + r) * blk / sc, (min(ys) + r) * blk / sc, (max(xs) + 1 - r) * blk / sc, (max(ys) + 1 - r) * blk / sc]
                out.append((bx, float(gm.mean())))
    if len(out) > 24:
        return []
    res = []
    fb = bg_fig['bbox']
    for bx, fill in out:
        bw, bh = bx[2] - bx[0], bx[3] - bx[1]
        if bw < 3 * body_size or bh < 3 * body_size:
            continue
        if bh > 0.15 * H or bw > 0.5 * W or (max(bw, bh) > 1.6 * min(bw, bh) and fill < 0.25):
            continue
        if bx[0] <= fb[0] + 1 or bx[1] <= fb[1] + 1 or bx[2] >= fb[2] - 1 or bx[3] >= fb[3] - 1:
            continue
        if fill < 0.15:
            continue
        tx = sum(inter_area(bx, s['bbox']) for s in segs)
        if tx > 0.1 * bw * bh or any(frac_inside(s['bbox'], bx) >= 0.5 for s in segs):
            continue
        a0, b0, a1, b1 = [int(round(v * sc)) for v in bx]
        if gm_[max(0, b0):b1, max(0, a0):a1].max() < 60:
            continue
        res.append(bx)
    return res if 1 <= len(res) <= 6 else []


def _free_label(s, segs, body_size):
    sb = s['bbox']
    if s['nchar'] > 30 or s['size'] > 1.5 * body_size or sb[2] - sb[0] > 24 * s['size']:
        return False
    for o in segs:
        if o is s or not (0.7 * s['size'] < o['size'] < 1.4 * s['size']):
            continue
        ob = o['bbox']
        if 0 < max(sb[1] - ob[3], ob[1] - sb[3]) <= 0.8 * s['size'] and min(sb[2], ob[2]) - max(sb[0], ob[0]) > 0 \
                and (abs(sb[0] - ob[0]) <= 0.5 * s['size'] or abs(sb[2] - ob[2]) <= 0.5 * s['size']):
            return False
    return True


def _absorb_labels(figs, segs, tables, body_size, pa):
    elig = []
    for f in figs:
        fb = f['bbox']
        if area(fb) < 0.02 * pa:
            continue
        ins = [s for s in segs if frac_inside(s['bbox'], expand(fb, 1.5)) >= 0.7]
        if any(s['nchar'] > 40 for s in ins):
            continue
        f['_nin'] = len(ins)
        elig.append(f)
    for _ in range(3):
        claims = {}
        owned = {id(s) for s in segs if any(frac_inside(s['bbox'], expand(g['bbox'], 1.5)) >= 0.7 for g in figs)
                 or any(inter_area(s['bbox'], t['bbox']) > 0 for t in tables)}
        free = [o for o in segs if id(o) not in owned]

        def _in_column(s):
            sb, sz = s['bbox'], s['size']
            sc = (sb[0] + sb[2]) / 2
            n = 0
            for o in free:
                if o is s or o['nchar'] > 16:
                    continue
                ob = o['bbox']
                if abs((ob[1] + ob[3]) / 2 - (sb[1] + sb[3]) / 2) < 0.5 * sz or abs(ob[1] - sb[1]) > 8 * sz:
                    continue
                if abs((ob[0] + ob[2]) / 2 - sc) <= 0.5 * sz or abs(ob[0] - sb[0]) <= 0.5 * sz or abs(ob[2] - sb[2]) <= 0.5 * sz:
                    n += 1
            return n >= 2
        for fi, f in enumerate(elig):
            fb = f['bbox']
            if not f['raster'] and f.get('n', 0) >= 3:
                for s in segs:
                    sb = s['bbox']
                    if id(s) in owned or inter_area(sb, fb) < 0.3 * area(sb) or not _free_label(s, segs, body_size) or _in_column(s):
                        continue
                    claims.setdefault(id(s), []).append((0.0, fi, s, False))
            if not f['raster'] and f.get('n', 0) >= 3:
                inside_f = [o for o in segs if frac_inside(o['bbox'], expand(fb, 1.5)) >= 0.7]
                for s in segs:
                    sb = s['bbox']
                    if id(s) in owned or s['nchar'] > 24 or not _free_label(s, segs, body_size) or _in_column(s):
                        continue
                    dx = max(fb[0] - sb[2], sb[0] - fb[2], 0)
                    if not (0 < dx <= 2.0 * body_size and fb[1] <= sb[1] and sb[3] <= fb[3]):
                        continue
                    if any(v_overlap(o['bbox'], sb) >= 0.25 * min(o['bbox'][3] - o['bbox'][1], sb[3] - sb[1])
                           and max(o['bbox'][0] - sb[2], sb[0] - o['bbox'][2]) <= 6.0 * body_size for o in inside_f):
                        claims.setdefault(id(s), []).append((dx, fi, s, False))
            cand = []
            for s in segs:
                sb = s['bbox']
                if id(s) in owned or s['nchar'] > 24 or not _free_label(s, segs, body_size) or _in_column(s):
                    continue
                dy = max(fb[1] - sb[3], sb[1] - fb[3], 0)
                dx = max(fb[0] - sb[2], sb[0] - fb[2], 0)
                if dy > 2.0 * body_size or dx > 0 or inter_area(sb, fb) > 0.3 * area(sb):
                    continue
                cand.append((s, dy))
            dys = {id(s): d for s, d in cand}
            for r in _seg_rows([s for s, _ in cand]):
                if len(r['segs']) >= (2 if f['_nin'] else 3):
                    for s in r['segs']:
                        claims.setdefault(id(s), []).append((dys[id(s)], fi, s, True))
        takes = {}
        for cl in claims.values():
            d, fi, s, _ = min(cl, key=lambda c: c[0])
            takes.setdefault(fi, []).append(s)
        grew = False
        for fi, tk in takes.items():
            f = elig[fi]
            u = union_all([f['bbox']] + [s['bbox'] for s in tk])
            if area(u) > 0.4 * pa or any(inter_area(u, t['bbox']) > inter_area(f['bbox'], t['bbox']) for t in tables):
                continue
            if u != f['bbox']:
                f['bbox'], grew = u, True
        if not grew:
            break
    merged = True
    while merged:
        merged = False
        for a in elig:
            for b in elig:
                if a is b or not (a['bbox'][1] < b['bbox'][1]) or a['raster'] or b['raster']:
                    continue
                ab, bb = a['bbox'], b['bbox']
                if abs(ab[0] - bb[0]) > body_size or abs(ab[2] - bb[2]) > body_size:
                    continue
                gap = bb[1] - ab[3]
                if not (0 < gap <= 4.0 * body_size):
                    continue
                mid = [o for o in segs if o['bbox'][1] >= ab[3] - 1 and o['bbox'][3] <= bb[1] + 1
                       and o['bbox'][2] > ab[0] and o['bbox'][0] < ab[2]]
                if len(mid) > 2 or any(o['nchar'] > 24 or not _free_label(o, segs, body_size) for o in mid):
                    continue
                u = union_all([ab, bb] + [o['bbox'] for o in mid])
                if area(u) > 0.4 * pa or any(inter_area(u, t['bbox']) > 0 for t in tables):
                    continue
                a['bbox'], a['n'] = u, a.get('n', 0) + b.get('n', 0)
                figs.remove(b)
                elig.remove(b)
                merged = True
                break
            if merged:
                break
    for f in elig:
        f.pop('_nin', None)


def _sticks_out(grp, fb, body_size):
    gx0, gx1 = min(x['bbox'][0] for x in grp), max(x['bbox'][2] for x in grp)
    return gx0 <= fb[0] - 0.5 * body_size or gx1 >= fb[2] + 0.5 * body_size


def _label_row(s):
    ch = [c for c in (s.get('_chars') or []) if c['text'].strip()]
    return sum(1 for a, b in zip(ch, ch[1:]) if b['x0'] - a['x1'] >= 0.8 * s['size']) >= 2


def _img_sig(im):
    try:
        import hashlib
        raw = im['stream'].get_rawdata()
        if raw is None:
            return None
        return hashlib.md5(raw).hexdigest()[:16] + ':%sx%s' % tuple(im.get('srcsize') or (0, 0))
    except Exception:  # noqa: BLE001
        return None


def find_figures(pg, objs, tables, boxes, segs, W, H, body_size=10.0):
    pa = W * H
    figs = []
    rast = []
    for im in pg.images:
        b = (max(0.0, float(im['x0'])), max(0.0, float(im['top'])), min(W, float(im['x1'])), min(H, float(im['bottom'])))
        if b[2] - b[0] < 1 or b[3] - b[1] < 1:
            continue
        if _blank_raster(im):
            continue
        if _hcx('pdfshadow') and _shape_on(b, objs) and _flat_masked(im):
            continue
        sw_, sh_ = im.get('srcsize') or (0, 0)
        if 0 < sw_ * sh_ <= 4:
            continue
        rast.append({'bbox': b, 'kind': 'raster', 'sig': _img_sig(im)})
    _bgr = [o for o in rast if area(o['bbox']) >= 0.8 * pa]
    _top = [o for o in rast if area(o['bbox']) < 0.8 * pa and area(o['bbox']) >= 0.0015 * pa and min(o['bbox'][2] - o['bbox'][0], o['bbox'][3] - o['bbox'][1]) >= 10]
    if _bgr and _top:
        rast = [o for o in rast if o not in _bgr]
    for cl in _uf_clusters(rast, 1.5):
        bb = union_all(o['bbox'] for o in cl)
        if area(bb) < 0.0015 * pa or min(bb[2] - bb[0], bb[3] - bb[1]) < 10:
            continue
        figs.append({'bbox': bb, 'kind': 'image', 'n': len(cl), 'raster': True, 'parts': [tuple(o['bbox']) for o in cl],
                     'sig': tuple(sorted({o['sig'] or '?' for o in cl}))})
    box_objs = {b.get('obj') for b in boxes}
    pool = []
    for o in objs:
        if id(o) in box_objs:
            continue
        b = o['bbox']
        if any(frac_inside(b, expand(t['bbox'], 2)) > 0.9 for t in tables):
            continue
        if o['kind'] == 'rect' and o['white_fill'] and not o['stroke']:
            continue
        pool.append(o)
    vec = []
    for cl in _uf_clusters(pool, 3.0):
        bb = union_all(o['bbox'] for o in cl)
        w, h = bb[2] - bb[0], bb[3] - bb[1]
        if all((o['bbox'][3] - o['bbox'][1]) <= 3 for o in cl):
            continue
        if _is_frame(cl, bb):
            continue
        npts = sum(len(o['pts']) for o in cl if o['kind'] == 'curve')
        strong = not (w < 12 or h < 12 or area(bb) < 0.003 * pa or (len(cl) < 3 and npts < 10))
        if not strong and (max(w, h) < 3 or area(bb) > 0.003 * pa):
            continue
        slab = any(o['kind'] == 'rect' and o['fill'] and not o['white_fill']
                   and (o['bbox'][3] - o['bbox'][1]) > 3 and (o['bbox'][2] - o['bbox'][0]) > 3 for o in cl)
        vec.append({'bbox': bb, 'kind': 'image', 'n': len(cl), 'nv': len(cl), 'raster': False, 'parts': [], 'strong': strong, 'slab': slab})
    gap = 3.0 * body_size
    merged = True
    while merged:
        merged = False
        for i in range(len(vec)):
            for j in range(i + 1, len(vec)):
                a, b = vec[i], vec[j]
                if not (a['strong'] or b['strong']):
                    continue
                dx = max(a['bbox'][0] - b['bbox'][2], b['bbox'][0] - a['bbox'][2], 0)
                dy = max(a['bbox'][1] - b['bbox'][3], b['bbox'][1] - a['bbox'][3], 0)
                if dy > gap or dx > 0.5 * gap:
                    continue
                u = union_all([a['bbox'], b['bbox']])
                if area(u) > 0.4 * pa:
                    continue
                inside = [s for s in segs if frac_inside(s['bbox'], u) >= 0.7]
                if any(s['nchar'] > 40 for s in inside):
                    continue
                if any(inter_area(u, t['bbox']) > 0 for t in tables):
                    continue
                a['bbox'], a['n'], a['strong'] = u, a['n'] + b['n'], True
                a['nv'] = a.get('nv', 0) + b.get('nv', 0)
                a['slab'] = a.get('slab') or b.get('slab')
                del vec[j]
                merged = True
                break
            if merged:
                break
    for v in vec:
        if not v['strong'] or v['raster']:
            continue
        vb = v['bbox']
        lns = [o for o in objs if o['kind'] == 'line' and frac_inside(o['bbox'], expand(vb, 1))]
        axis = any((o['bbox'][3] - o['bbox'][1]) <= 1.5 and (o['bbox'][2] - o['bbox'][0]) >= 0.8 * (vb[2] - vb[0]) for o in lns)
        ticks = sum(1 for o in lns if (o['bbox'][2] - o['bbox'][0]) <= 1.5 and (o['bbox'][3] - o['bbox'][1]) >= 0.5 * body_size)
        tl = axis and ticks >= 2 and (vb[3] - vb[1]) <= 6.0 * body_size and (vb[2] - vb[0]) >= 6 * (vb[3] - vb[1])
        if v.get('slab') and not tl:
            continue
        if not (tl or ((vb[3] - vb[1]) <= 3.0 * body_size and (vb[2] - vb[0]) >= 8 * (vb[3] - vb[1]))):
            continue
        ob = vb
        grew = True
        while grew:
            grew = False
            for s in segs:
                sb = s['bbox']
                if s['nchar'] > 40 or s['size'] > 1.3 * body_size or (sb[2] - sb[0] > 24 * s['size'] and not _label_row(s)) or frac_inside(sb, vb) >= 0.7:
                    continue
                if any(o is not s and o['size'] > 0.7 * s['size'] and o['size'] < 1.4 * s['size']
                       and 0 < max(sb[1] - o['bbox'][3], o['bbox'][1] - sb[3]) + 0.0 <= 0.8 * s['size']
                       and min(sb[2], o['bbox'][2]) - max(sb[0], o['bbox'][0]) > 0
                       and (abs(sb[0] - o['bbox'][0]) <= 0.5 * s['size'] or abs(sb[2] - o['bbox'][2]) <= 0.5 * s['size'])
                       for o in segs):
                    continue
                dy = max(vb[1] - sb[3], sb[1] - vb[3], 0)
                if dy > 1.2 * body_size or min(vb[2], sb[2]) - max(vb[0], sb[0]) <= 0:
                    continue
                u = union_all([vb, sb])
                if u[1] < ob[1] - 7.0 * body_size or u[3] > ob[3] + 7.0 * body_size:
                    continue
                if area(u) > 0.25 * pa or any(inter_area(u, t['bbox']) > 0 for t in tables):
                    continue
                vb, grew = u, True
        if vb != v['bbox']:
            v['spine'] = True
        v['bbox'] = vb
    for v in vec:
        if v['strong']:
            v.pop('strong')
            figs.append(v)

    merged = True
    while merged:
        merged = False
        for i in range(len(figs)):
            for j in range(i + 1, len(figs)):
                a, b = figs[i]['bbox'], figs[j]['bbox']
                if inter_area(a, b) > 0.3 * min(area(a), area(b)) or contains(a, b, 2) or contains(b, a, 2):
                    figs[i]['bbox'] = union_all([a, b])
                    figs[i]['raster'] = figs[i]['raster'] or figs[j]['raster']
                    figs[i]['spine'] = figs[i].get('spine') or figs[j].get('spine')
                    figs[i]['parts'] = figs[i]['parts'] + figs[j]['parts']
                    if figs[i].get('sig') or figs[j].get('sig'):
                        figs[i]['sig'] = tuple(sorted(set(figs[i].get('sig') or ()) | set(figs[j].get('sig') or ())))
                    figs[i]['n'] += figs[j]['n']
                    figs[i]['nv'] = figs[i].get('nv', 0) + figs[j].get('nv', 0)
                    del figs[j]
                    merged = True
                    break
            if merged:
                break
    _outside = []
    for f in figs:
        _tt = [t for t in tables if frac_inside(f['bbox'], t['bbox']) > 0.9]
        if not _tt:
            _outside.append(f)
        elif f['raster']:
            _t0 = min(_tt, key=lambda t: area(t['bbox']))
            _t0.setdefault('cell_figs', []).append(tuple(f['bbox']))
            _t0['_pw'] = W
    figs = _outside
    shot = None
    kept = []
    for f in figs:
        if not f['raster'] and f['n'] >= 3 and area(f['bbox']) < 0.5 * pa:
            if shot is None:
                shot = _render_gray(pg) or False
            if shot and _phantom_vector(f, segs, shot):
                continue
        kept.append(f)
    figs = kept
    for f in figs:
        if f['raster'] or f['n'] < 20:
            continue
        fb = f['bbox']
        fh = fb[3] - fb[1]
        pr = sorted((x for x in segs if x['nchar'] >= 30 and frac_inside(x['bbox'], expand(fb, 1.5)) >= 0.7),
                    key=lambda x: x['bbox'][1])
        if len(pr) < 2:
            continue
        grp = [pr[-1]]
        for x in reversed(pr[:-1]):
            if grp[0]['bbox'][1] - x['bbox'][3] <= 0.8 * x['size']:
                grp.insert(0, x)
        gt, gb = grp[0]['bbox'][1], grp[-1]['bbox'][3]
        if len(grp) >= 2 and _sticks_out(grp, fb, body_size) and gt >= fb[1] + 0.6 * fh and gb >= fb[3] - 2.0 * body_size and gt - fb[1] >= 4 * body_size:
            f['bbox'] = (fb[0], fb[1], fb[2], gt - 1)
            continue
        grp = [pr[0]]
        for x in pr[1:]:
            if x['bbox'][1] - grp[-1]['bbox'][3] <= 0.8 * x['size']:
                grp.append(x)
        gt, gb = grp[0]['bbox'][1], grp[-1]['bbox'][3]
        if len(grp) >= 2 and _sticks_out(grp, fb, body_size) and gb <= fb[1] + 0.4 * fh and gt <= fb[1] + 2.0 * body_size and fb[3] - gb >= 4 * body_size:
            f['bbox'] = (fb[0], gb + 1, fb[2], fb[3])
    _absorb_labels(figs, segs, tables, body_size, pa)
    out = []
    for f in figs:
        fb = expand(f['bbox'], 1.5)
        ins = [s for s in segs if frac_inside(s['bbox'], fb) >= 0.7]
        nch = sum(s['nchar'] for s in ins)
        if ins and area(f['bbox']) < 0.03 * pa and not f.get('spine'):
            inline = False
            rows_h = sum(r['bbox'][3] - r['bbox'][1] for r in _seg_rows(ins))
            chip = rows_h >= 0.3 * (f['bbox'][3] - f['bbox'][1])
            for s in ins:
                sb, sz = s['bbox'], s['size']
                for o in segs:
                    if o is s or o in ins:
                        continue
                    ob = o['bbox']
                    fbb = f['bbox']
                    if not chip:
                        fbb = sb
                    if v_overlap(sb, ob) > 0.5 * min(sb[3] - sb[1], ob[3] - ob[1]) and \
                            max(ob[0] - max(sb[2], fbb[2]), min(sb[0], fbb[0]) - ob[2]) < 1.5 * sz:
                        inline = True
                        break
                if inline:
                    break
            if inline:
                continue
        wide = [s for s in ins if s['nchar'] < 30 and (s['bbox'][2] - s['bbox'][0]) >= 20 * s['size']]
        aligned = [s for s in wide if sum(1 for q in wide if abs(q['bbox'][0] - s['bbox'][0]) <= 0.5 * s['size']
                                          or abs(q['bbox'][2] - s['bbox'][2]) <= 0.5 * s['size']) >= 3]
        longlines_row = len(aligned)
        longlines = sum(1 for s in ins if s['nchar'] >= 30)
        longlines += longlines_row
        bodyish = longlines >= 3 and nch >= 150
        if ins and area(f['bbox']) > 0.5 * pa:
            bodyish, nch = True, max(nch, 501)
        if ins and not (bodyish and (area(f['bbox']) > 0.2 * pa or nch > 500 or not f['raster'])) and not f.get('spine'):
            fw0 = max(1.0, f['bbox'][2] - f['bbox'][0])
            colm = [x for x in ins if x['nchar'] >= 12]
            colm = [x for x in colm if sum(1 for q in colm if abs(q['bbox'][0] - x['bbox'][0]) <= 0.5 * x['size']) >= 4]
            prose = [x for x in ins if x['nchar'] >= 20 or x in colm
                     or (x['bbox'][2] - x['bbox'][0] >= 0.45 * fw0 and x['nchar'] >= 12)]
            pch = sum(x['nchar'] for x in prose)
            rast_dom = f['raster'] and sum(area(q) for q in f['parts']) >= 0.4 * area(f['bbox'])
            pure = pch >= 0.9 * nch and nch >= (60 if len(prose) >= 3 else 200)
            colchars = sum(x['nchar'] for x in colm)
            if len(prose) >= 2 and pch >= 0.6 * nch and (pure or (len(ins) <= 6 and not rast_dom)
                                                        or (not f['raster'] and len(colm) >= 4 and colchars >= 0.6 * nch)):
                if not rast_dom and f['n'] <= 20 * len(ins):
                    f['background'] = True
                    continue
                f['alt_segs'] = []
                out.append(f)
                continue
        if bodyish and (area(f['bbox']) > 0.2 * pa or nch > 500 or not f['raster']):
            f['background'] = True
            for pp in f['parts']:
                if f['raster'] and 0.02 * pa <= area(pp) < 0.8 * pa and min(pp[2] - pp[0], pp[3] - pp[1]) >= 40 and len(f['parts']) <= 12:
                    out.append({'bbox': tuple(pp), 'kind': 'image', 'n': 1, 'raster': True, 'parts': [tuple(pp)], 'alt_segs': [], 'mark': True})
            if f['raster'] and area(f['bbox']) > 0.5 * pa:
                for mb in _background_marks(pg, f, segs, W, H, body_size):
                    out.append({'bbox': tuple(mb), 'kind': 'image', 'n': 1, 'raster': True, 'parts': [tuple(mb)], 'alt_segs': [], 'mark': True})
                continue
            if not f['raster']:
                continue
        lrows = _seg_rows(ins) if ins else []
        if (f['raster'] and len(lrows) == 1 and nch <= 60 and area(f['bbox']) < 0.035 * pa
                and lrows[0]['bbox'][3] - lrows[0]['bbox'][1] >= 0.3 * (f['bbox'][3] - f['bbox'][1])
                and lrows[0]['bbox'][2] - lrows[0]['bbox'][0] >= 0.15 * (f['bbox'][2] - f['bbox'][0])):
            continue
        if f['raster'] and len(ins) >= 3:
            _rows = _seg_rows(ins)
            if len(_rows) >= 3:
                _r0 = _rows[0]['segs']
                _rest = [x for r in _rows[1:] for x in r['segs']]
                if (sum(x['nchar'] for x in _r0) <= 60 and min(x['size'] for x in _r0) >= 1.5 * max(x['size'] for x in _rest)
                        and min(x['size'] for x in _r0) >= 1.3 * body_size):
                    ins = _rest
                    nch = sum(x['nchar'] for x in ins)
        rast_area = sum(area(p) for p in f['parts'])
        nrows = len(_seg_rows(ins)) if ins else 0
        fw_, fh_ = f['bbox'][2] - f['bbox'][0], max(1.0, f['bbox'][3] - f['bbox'][1])
        vert = any((s['bbox'][3] - s['bbox'][1]) > 2 * (s['bbox'][2] - s['bbox'][0]) and s['nchar'] >= 3 for s in ins)
        banner = (ins and not vert and (rast_area == 0 or fw_ / fh_ >= 4) and nrows <= 2 and nch <= 80
                  and sum(r['bbox'][3] - r['bbox'][1] for r in _seg_rows(ins)) >= 0.35 * (f['bbox'][3] - f['bbox'][1])
                  and area(union_all(s['bbox'] for s in ins)) >= (0.10 if rast_area == 0 else 0.15) * area(f['bbox']))
        banner = banner or bool(ins and not vert and not f.get('background') and f['raster'] and f.get('nv', 0) < 3 and 0 < rast_area < 0.25 * area(f['bbox'])
                                and nch <= 400 and fw_ >= 3 * fh_ / 2
                                and area(union_all(s['bbox'] for s in ins)) >= 0.4 * area(f['bbox'])
                                and any(r['bbox'][2] - r['bbox'][0] >= 0.45 * fw_ for r in _seg_rows(ins)))
        banner = banner or bool(ins and not vert and not f.get('background') and len(ins) <= 2 and nch <= 60
                                and fh_ <= 8 * max(s['size'] for s in ins)
                                and max(s['size'] for s in ins) >= 1.15 * body_size
                                and (rast_area < 0.5 * area(f['bbox'])
                                     or sum(s['bbox'][3] - s['bbox'][1] for s in ins) >= 0.25 * (f['bbox'][3] - f['bbox'][1])))
        flat = (ins and not banner and not f.get('background') and f['n'] <= 3 and nrows == 1 and nch <= 80
                and area(f['bbox']) < 0.03 * pa and fh_ <= 3.5 * (_seg_rows(ins)[0]['bbox'][3] - _seg_rows(ins)[0]['bbox'][1]))
        if ins and not banner and not flat and nrows == 1 and nch <= 80 and fh_ >= 3 * (_seg_rows(ins)[0]['bbox'][3] - _seg_rows(ins)[0]['bbox'][1]):
            rb = _seg_rows(ins)[0]['bbox']
            rh = rb[3] - rb[1]
            if rb[1] - f['bbox'][1] <= 0.6 * rh or f['bbox'][3] - rb[3] <= 0.6 * rh:
                f['alt_segs'] = []
                out.append(f)
                continue
        banner = banner or flat
        if banner:
            for p in f['parts']:
                if not any(frac_inside(s['bbox'], p) > 0.5 for s in ins) and area(p) >= 0.0015 * pa:
                    out.append({'bbox': p, 'kind': 'image', 'n': 1, 'raster': True, 'parts': [p], 'alt_segs': []})
            f['as_box'] = True
            out.append(f)
            continue
        f['alt_segs'] = [] if f.get('background') else ins
        out.append(f)
    return out


def _seg_rows(segs):
    rows = []
    for s in sorted(segs, key=lambda s: (s['bbox'][1], s['bbox'][0])):
        for r in rows[-4:]:
            if v_overlap(r['bbox'], s['bbox']) >= 0.5 * min(r['bbox'][3] - r['bbox'][1], s['bbox'][3] - s['bbox'][1]):
                r['segs'].append(s)
                r['bbox'] = union_all([r['bbox'], s['bbox']])
                break
        else:
            rows.append({'bbox': s['bbox'], 'segs': [s]})
    for r in rows:
        r['segs'].sort(key=lambda s: s['bbox'][0])
    rows.sort(key=lambda r: r['bbox'][1])
    return rows


def _rivers(rows, x0, x1, min_gap, slack):
    n = int(x1 - x0) + 2
    if n <= 2:
        return []
    import numpy as np
    covn = np.zeros(n, dtype=np.int64)
    for r in rows:
        mark = np.zeros(n, dtype=bool)
        for s in r['segs']:
            a, b = int(s['bbox'][0] - x0), int(s['bbox'][2] - x0) + 1
            lo, hi = max(0, a), min(n, b)
            if lo < hi:
                mark[lo:hi] = True
        covn += mark
    cov = covn.tolist()
    out, start = [], None
    for i in range(n):
        if cov[i] <= slack:
            if start is None:
                start = i
        else:
            if start is not None:
                if start > 0 and i - start >= min_gap:
                    out.append((x0 + start, x0 + i))
                start = None
    return out


def _is_num(t):
    return bool(NUM_CELL_RE.match(t)) and any(ch.isdigit() for ch in t)


def _line(s):
    return {'text': s['text'], 'bbox': s['bbox'], 'size': s['size'], 'bold': s['bold'], 'weight': s.get('weight', 400),
            'font': s['font'], 'color': s['color']}


def build_text_table(rows, cols_bounds, kind, row_bands=None, card_from=None):
    nc = len(cols_bounds)

    def col_of(x):
        for i, (a, b) in enumerate(cols_bounds):
            if x <= b:
                return i
        return nc - 1

    def cspan(s):
        return col_of(s['bbox'][0] + 0.5), max(col_of(s['bbox'][0] + 0.5), col_of(s['bbox'][2] - 0.5))
    out_rows, spans = [], []
    if row_bands:
        allsegs = [s for r in rows for s in r['segs']]
        rgt = {}
        if _hcx('pdfgrid'):
            for s in allsegs:
                a, b = cspan(s)
                if a == b:
                    rgt[a] = max(rgt.get(a, 0), s['bbox'][2])
        for band in row_bands:
            bsegs = [s for s in allsegs if band[0] - 1 <= (s['bbox'][1] + s['bbox'][3]) / 2 <= band[1] + 1]
            if not bsegs:
                continue
            cols = {}
            for s in bsegs:
                cols.setdefault(cspan(s)[0], []).append(s)
            maxc = max(len(v) for v in cols.values())
            singles = set()
            if maxc >= 2:
                for v in cols.values():
                    if len(v) == 1:
                        singles.add(id(v[0]))
            multi = [v for v in cols.values() if len(v) >= 2]
            ref = max(multi, key=len) if multi else []
            consistent = all(
                all(any(v_overlap(s['bbox'], r['bbox']) > 0.5 * min(s['bbox'][3] - s['bbox'][1], r['bbox'][3] - r['bbox'][1])
                        for r in ref) for s in v)
                for v in multi)
            if consistent and len(multi) == 1 and singles:
                ls = sorted(multi[0], key=lambda s: s['bbox'][1])
                if (not any(list_marker(s['text']) for s in ls)
                        and all(b['bbox'][1] - a['bbox'][1] <= 1.35 * max(a['size'], b['size']) for a, b in zip(ls, ls[1:]))):
                    consistent = False
            if consistent and multi and rgt and one_row(cols, rgt, median([s['size'] for s in bsegs], 10.0)):
                consistent = False
            if not consistent:
                out_rows.append(bsegs)
                continue
            sub = _seg_rows([s for s in bsegs if id(s) not in singles])
            if not sub:
                sub, singles = _seg_rows(bsegs), set()
            base = len(out_rows)
            for r in sub:
                out_rows.append(r['segs'])
            for s in bsegs:
                if id(s) in singles:
                    spans.append((base, len(sub), s))
    else:
        groups = [[r] for r in rows]
        if card_from is not None:
            groups = groups[:card_from] + [[r for g in groups[card_from:] for r in g]]
            out_rows.extend([s for r in g for s in r['segs']] for g in groups)
            groups = []
        first_filled = sum(1 for r in rows if r['segs'][0]['bbox'][0] < cols_bounds[0][1]) / max(1, len(rows))
        if first_filled >= 0.6 and groups:
            merged = []
            for g in groups:
                r = g[0]
                if merged:
                    prev = merged[-1][-1]
                    gap = r['bbox'][1] - prev['bbox'][3]
                    h = r['bbox'][3] - r['bbox'][1]
                    if (r['segs'][0]['bbox'][0] >= cols_bounds[0][1] and gap < 0.6 * h
                            and not any(_is_num(s['text']) for s in r['segs'])):
                        merged[-1].append(r)
                        continue
                merged.append(g)
            groups = merged
        for g in groups:
            out_rows.append([s for r in g for s in r['segs']])
    occ = {}
    cells = []

    def place(ri, rs, s):
        c0, c1 = cspan(s)
        if (ri, c0) in occ:
            occ[(ri, c0)]['lines'].append(s)
            return
        c1b = c0
        while c1b + 1 <= c1 and all((r, c1b + 1) not in occ for r in range(ri, ri + rs)):
            c1b += 1
        rs_ok = rs
        while rs_ok > 1 and any((r, k) in occ for r in range(ri, ri + rs_ok) for k in range(c0, c1b + 1)):
            rs_ok -= 1
        cell = {'r': ri, 'c': c0, 'rs': rs_ok, 'cs': c1b - c0 + 1, 'lines': [s]}
        for r in range(ri, ri + rs_ok):
            for k in range(c0, c1b + 1):
                occ[(r, k)] = cell
        cells.append(cell)
    for base, k, s in spans:
        place(base, k, s)
    for ri, segs in enumerate(out_rows):
        for s in sorted(segs, key=lambda s: (s['bbox'][1], s['bbox'][0])):
            place(ri, 1, s)
    nr = len(out_rows)
    ys = []
    for segs in out_rows:
        bb = union_all(s['bbox'] for s in segs)
        ys.append((bb[1], bb[3]))
    out_cells = []
    for c in cells:
        ls = sorted(c['lines'], key=lambda s: (round(s['bbox'][1]), s['bbox'][0]))
        out_cells.append({'r': c['r'], 'c': c['c'], 'rs': c['rs'], 'cs': c['cs'],
                          'bbox': union_all(s['bbox'] for s in ls), 'paras': [[_line(s) for s in ls]]})
    for r in range(nr):
        for k in range(nc):
            if (r, k) not in occ:
                a, b = cols_bounds[k]
                out_cells.append({'r': r, 'c': k, 'rs': 1, 'cs': 1, 'bbox': (a, ys[r][0], b, ys[r][1]),
                                  'paras': [], 'hole': True})
    out_cells.sort(key=lambda c: (c['r'], c['c']))
    allb = union_all(s['bbox'] for segs in out_rows for s in segs)
    return {'bbox': allb, 'cells': out_cells, 'nrows': nr, 'ncols': nc, 'kind': kind}


def _best_cut(rows, r0, r1):
    segs = [s for r in rows for s in r['segs']]
    best, bx = None, (r0 + r1) / 2
    x = r0
    while x <= r1:
        n = sum(1 for s in segs if s['bbox'][0] < x < s['bbox'][2])
        key = (n, abs(x - (r0 + r1) / 2))
        if best is None or key < best:
            best, bx = key, x
        x += 1.0
    return bx


def _col_bounds(rivers, x0, x1, rows=None):
    bounds, a = [], x0
    for (r0, r1) in rivers:
        c = _best_cut(rows, r0, r1) if rows else (r0 + r1) / 2
        bounds.append((a, c))
        a = c
    bounds.append((a, x1))
    return bounds


def _prose_like(segs, colsegs, rivers, W):
    numfrac = sum(1 for s in segs if _is_num(s['text'])) / max(1, len(segs))
    cols = [cs for cs in colsegs if cs]
    nc = len(colsegs)
    szs = [median([s['size'] for s in cs], 0) for cs in cols]
    if szs and min(szs) > 0 and max(szs) / min(szs) >= 1.15 and numfrac < 0.5:
        return True
    if numfrac < 0.5:
        if any(len(cs) >= 3 and median([s['nchar'] for s in cs]) > 30 for cs in cols):
            return True
        if sum(1 for cs in cols if max(s['bbox'][2] - s['bbox'][0] for s in cs) >= 0.28 * W) >= 2:
            return True
        rows = _seg_rows(segs)
        if len(segs) < 0.7 * len(rows) * nc:
            return True
    if nc == 2 and len(colsegs[1]) >= 2 and len(colsegs[0]) >= 3:
        rc = sorted(colsegs[1], key=lambda s: s['bbox'][1])
        if all(re.match(r'^\d{1,4}$', s['text']) for s in rc) and not any(_is_num(s['text']) for s in colsegs[0]):
            v = [int(s['text']) for s in rc]
            if sum(1 for x, y in zip(v, v[1:]) if y >= x) >= 0.85 * (len(v) - 1) and len(set(v)) >= 2:
                if len(v) >= 3 or max(s['bbox'][2] for s in rc) - min(s['bbox'][2] for s in rc) <= 2:
                    return True
    return False


_HCX = {}


def _hcx(name):
    if name not in _HCX:
        try:
            from ... import structure as _st
            _HCX[name] = _st.hconv({}, name)
        except Exception:  # noqa: BLE001
            _HCX[name] = True
    return _HCX[name]


def _mark_runin(segs):
    for s in segs:
        if ':' not in s['text'] and '\uff1a' not in s['text']:
            continue
        ch = [c for c in s.get('_chars') or () if c['text'].strip()]
        k = next((i for i, c in enumerate(ch) if c['text'] in (':', '\uff1a')), 0)
        if 0 < k < len(ch) - 1 and min(c.get('weight', 400) for c in ch[:k]) >= max(c.get('weight', 400) for c in ch[k + 1:]) + 150:
            s['runin'] = True


def _raised(ch, i, size):
    c = ch[i]
    return c['text'].isdecimal() and c['size'] <= 0.8 * size


def mark_footnotes(segs, body_size):
    notes = {}
    for s in segs:
        if not s['text'][:1].isdecimal() or s['size'] > 0.95 * body_size or s.get('rotated'):
            continue
        ch = [c for c in s.get('_chars') or () if c['text'].strip()]
        k = 0
        while k < len(ch) and k < 4 and _raised(ch, k, s['size']):
            k += 1
        if not 1 <= k <= 3 or k >= len(ch) or ch[k]['text'].isdecimal() or ch[k]['text'] in ',;' or ch[0]['bottom'] > ch[k]['bottom'] - 0.05 * s['size']:
            continue
        n = ''.join(c['text'] for c in ch[:k])
        if n in notes or not s['text'].startswith(n) or len(ch) - k < 5:
            continue
        b = s['bbox']
        if sum(1 for o in segs if o['size'] > 0.95 * body_size and o['bbox'][1] > b[3] - 1 and len(o['text']) >= 20 and not o.get('rotated')
               and h_overlap(o['bbox'], b) > 0.3 * min(b[2] - b[0], o['bbox'][2] - o['bbox'][0])) >= 2:
            continue
        notes[n] = s
    if not notes:
        return
    hits = {}
    for s in segs:
        if any(s is x for x in notes.values()) or not any(x.isdecimal() for x in s['text']):
            continue
        ch = [c for c in s.get('_chars') or () if c['text'].strip()]
        i = 1
        while i < len(ch):
            if not _raised(ch, i, s['size']) or ch[i - 1]['text'].isdecimal():
                i += 1
                continue
            i0 = i
            while i < len(ch):
                j = i
                while j < len(ch) and _raised(ch, j, s['size']):
                    j += 1
                n = ''.join(c['text'] for c in ch[i:j])
                if n in notes and ch[i]['bottom'] <= ch[i0 - 1]['bottom'] - 0.05 * s['size']:
                    hits.setdefault(n, []).append((s, i, j - i))
                i = j
                if j + 1 < len(ch) and ch[j]['text'] == ',' and ch[j]['size'] <= 0.8 * s['size'] and _raised(ch, j + 1, s['size']):
                    i = j + 1
                else:
                    break
    ok = {n for n in notes if n in hits}
    col = sorted(notes, key=lambda n: notes[n]['bbox'][1])
    more = bool(ok)
    while more:
        more = False
        for n in col:
            if n in ok:
                continue
            for d in (-1, 1):
                m = str(int(n) + d)
                if m in ok and h_overlap(notes[m]['bbox'], notes[n]['bbox']) > 0 and (notes[m]['bbox'][1] - notes[n]['bbox'][1]) * d > 0:
                    ok.add(n)
                    more = True
                    break
    for n, s in notes.items():
        if n not in ok:
            continue
        s['text'] = '[^%s]: %s' % (n, s['text'][len(n):].lstrip())
        s['note'] = int(n)
    edits = {}
    for n in notes:
        for s, i, k in hits.get(n, ()):
            edits.setdefault(id(s), (s, []))[1].append((i, k, n))
    for s, ed in edits.values():
        t = s['text']
        pos = []
        for p, x in enumerate(t):
            if not x.isspace():
                pos.append(p)
        for i, k, n in sorted(ed, reverse=True):
            if i + k <= len(pos) and t[pos[i]:pos[i] + k] == n:
                t = t[:pos[i]].rstrip() + '[^%s]' % n + t[pos[i] + k:]
        s['text'] = t


def _vec_bullets(segs, objs):
    v2 = _hcx('pdfvecbullet2')
    dots = [o for o in objs if o['kind'] in ('curve', 'rect') and not o['white_fill'] and (
        (o['fill'] and not o['stroke']) or (v2 and o['kind'] == 'curve' and o['stroke'] and not o['fill']))]
    if len(dots) < 2:
        return
    off = 0.42 if v2 else 0.3
    hits = []
    _dx = sorted(range(len(dots)), key=lambda i: dots[i]['bbox'][2])
    _dxv = [dots[i]['bbox'][2] for i in _dx]
    for s in segs:
        if not s['text'].strip() or s['text'].lstrip()[:1] in '•·▪■●○◦-–—*':
            continue
        b = s['bbox']
        sz = max(4.0, s.get('size') or 10.0)
        for o in [dots[i] for i in sorted(_dx[bisect.bisect_left(_dxv, b[0] - 1.5 * sz - 1e-6):bisect.bisect_right(_dxv, b[0] - 0.1 * sz + 1e-6)])]:
            x0, t, x1, bt = o['bbox']
            w, h = x1 - x0, bt - t
            if not (0.15 * sz <= w <= 0.5 * sz and 0.15 * sz <= h <= 0.5 * sz) or max(w, h) > 1.6 * min(w, h):
                continue
            gap = b[0] - x1
            if gap < 0.1 * sz or gap > 1.5 * sz:
                continue
            fl = min(b[3] - b[1], 1.4 * sz)
            if abs((t + bt) / 2 - (b[1] + fl / 2)) > off * sz:
                continue
            if any(o2 is not s and x0 - 1.5 * sz <= o2['bbox'][2] <= x0 + 0.5 * sz and min(o2['bbox'][3], b[3]) - max(o2['bbox'][1], b[1]) > 0.5 * (b[3] - b[1]) for o2 in segs):
                continue
            hits.append((s, x0, o))
            break
    byx = {}
    for s, x0, o in hits:
        byx.setdefault((round(x0 / 2.0), o.get('col')), []).append((s, o))
    ok = []
    for k in list(byx):
        near = byx[k] + byx.get((k[0] - 1, k[1]), []) + byx.get((k[0] + 1, k[1]), [])
        if len({id(s) for s, o in near}) >= 2:
            ok.append(k)
    if v2 and ok:
        ref = [o['bbox'][2] - o['bbox'][0] for k in ok for s, o in byx[k]]
        cols = {k[1] for k in ok}
        for k in list(byx):
            if k not in ok and k[1] in cols and all(any(abs(o['bbox'][2] - o['bbox'][0] - w) <= 0.25 * w for w in ref) for s, o in byx[k]):
                ok.append(k)
    for k in byx:
        if k not in ok:
            continue
        for s, o in byx[k]:
            if not s['text'].startswith(('•', '◦')):
                s['text'] = ('◦ ' if o['stroke'] and not o['fill'] else '• ') + s['text']
                s['bbox'] = (min(s['bbox'][0], o['bbox'][0]),) + tuple(s['bbox'][1:])
                s['nchar'] = s.get('nchar', 0) + 2


MARKER_ONLY_RE = re.compile(r'^(?:[(（]?\d{1,3}[.)）]|[(（]?[A-Za-z][.)）]|[(（]?[ivxIVX]{1,5}[.)）]|[(（]?[가-하][.)）]|[①-⑳㉠-㉻㈀-㈜㉮-㉻]|[•·▪■□○●◦ㆍ◆◇▶▷※\-–—*])$')


def _accept_alignment(rows, rivers, W):
    nr = len(rows)
    nc = len(rivers) + 1
    if nr < 3 or nc < 2:
        return False
    multi = sum(1 for r in rows if len(r['segs']) >= 2)
    if multi < max(2, 0.6 * nr):
        return False
    segs = [s for r in rows for s in r['segs']]
    lens = [s['nchar'] for s in segs]
    if median(lens) > 30:
        return False
    bounds = _col_bounds(rivers, min(s['bbox'][0] for s in segs), max(s['bbox'][2] for s in segs))
    colsegs = [[s for s in segs if a <= (s['bbox'][0] + s['bbox'][2]) / 2 <= b] for a, b in bounds]
    numeric_col = any(cs and sum(1 for s in cs if _is_num(s['text'])) >= 0.6 * len(cs) for cs in colsegs)
    widths = [median([s['bbox'][2] - s['bbox'][0] for s in cs], 0) for cs in colsegs]
    if nc == 2 and min(widths) > 0.25 * W:
        return False
    long_cols = sum(1 for cs in colsegs if cs and (median([s['nchar'] for s in cs]) > 18
                                                   or median([s['bbox'][2] - s['bbox'][0] for s in cs]) > 0.35 * W))
    if long_cols >= 2 or (long_cols and not numeric_col):
        return False
    if nc == 2 and _hcx('pdfmarkcol') and colsegs[0] and sum(1 for s in colsegs[0] if MARKER_ONLY_RE.match(s['text'].strip())) >= 0.8 * len(colsegs[0]):
        return False
    if nc == 2 and colsegs[0] and colsegs[1] and _hcx('pdfmarkdec'):
        _tx = [s['text'].strip() for s in colsegs[0]]
        _dec = sum(1 for t in _tx if DEC_MARKER_ONLY_RE.match(t))
        _mk = sum(1 for t in _tx if MARKER_ONLY_RE.match(t) or DEC_MARKER_ONLY_RE.match(t) or (_dec and BARE_NUM_RE.match(t)))
        if _dec and _mk >= 0.8 * len(_tx) and median([s['nchar'] for s in colsegs[1]], 0) >= 6 and \
                not any(_is_num(s['text']) for s in colsegs[1]):
            return False
    if nc == 2 and not numeric_col:
        left = colsegs[0]
        if not left or median([s['nchar'] for s in left]) > 14:
            return False
        if nr < 4:
            return False
        if sum(1 for r in rows if r['segs'][0]['bbox'][2] <= bounds[0][1] + 1) < 0.8 * nr:
            return False
        for cs in colsegs:
            xs = sorted(s['bbox'][0] for s in cs)
            if not xs or sum(1 for x in xs if abs(x - median(xs)) <= 4) < 0.8 * len(xs):
                return False
    if nc >= 3 and not numeric_col:
        if multi < 0.8 * nr or nr < 4:
            return False
    return not _prose_like(segs, colsegs, rivers, W)

DEC_MARKER_ONLY_RE = re.compile(r'^\d{1,3}(?:\.\d{1,3})+\.?$')
BARE_NUM_RE = re.compile(r'^\d{1,3}$')


def _hrule_groups(edges_h, tables, W):
    rules = []
    for e in edges_h:
        if e['x1'] - e['x0'] < max(40, 0.12 * W):
            continue
        b = (e['x0'], e['top'], e['x1'], e['bottom'])
        if any(frac_inside(expand(b, 1), expand(t['bbox'], 2)) > 0.9 for t in tables):
            continue
        rules.append(b)
    rules.sort(key=lambda b: b[1])
    ded = []
    for r in rules:
        if ded and abs(r[1] - ded[-1][1]) < 2.5 and h_overlap(r, ded[-1]) > 0.8 * min(r[2] - r[0], ded[-1][2] - ded[-1][0]):
            ded[-1] = union_all([ded[-1], r])
            continue
        ded.append(r)
    groups = []
    for r in ded:
        for g in groups:
            ref = g[0]
            if abs(r[0] - ref[0]) < 6 and abs(r[2] - ref[2]) < 6:
                g.append(r)
                break
        else:
            groups.append([r])
    return [g for g in groups if len(g) >= 2]


def _plausible_rule_table(t, nrules, has_vx, width, region=None, objs=(), page=None):
    if region is not None:
        diag = sum(1 for o in objs if o['kind'] != 'rect' and frac_inside(o['bbox'], expand(region, 2)) > 0.9
                   and (o['bbox'][2] - o['bbox'][0]) > 2 and (o['bbox'][3] - o['bbox'][1]) > 2)
        if diag >= 3:
            return False
    if page is not None and nrules <= 2 and region is not None and not has_vx:
        if (region[3] - region[1]) >= 0.7 * page[1] and (region[2] - region[0]) >= 0.85 * page[0]:
            return False
    if has_vx:
        return True
    nr, nc = t['nrows'], t['ncols']
    cells = [c for c in t['cells'] if not c.get('hole')]
    if not cells or nr * nc == 0:
        return False
    cover = sum(c['rs'] * c['cs'] for c in cells) / float(nr * nc)
    lim = 0.9 if nrules <= 2 else 0.8
    if t.get('grid') and t.get('nh') and sum(c['cs'] for c in cells if c['r'] == 0) == nc:
        lim = 0.6
    if cover < lim:
        return False

    def txt(c):
        return ' '.join(l['text'] for p in c.get('paras', []) for l in p).strip()
    wide = 0
    for k in range(nc):
        cs = [c for c in cells if c['c'] == k and c['cs'] == 1]
        if len(cs) < 2:
            continue
        if all(len(txt(c)) <= 1 and not txt(c).isalnum() for c in cs):
            return False
        ws = sorted(c['bbox'][2] - c['bbox'][0] for c in cs)
        ns = sorted(len(re.sub(r'\s', '', txt(c))) for c in cs)
        q = int(0.75 * (len(cs) - 1))
        if ws[q] >= 0.3 * width and ns[q] > 18:
            wide += 1
    if wide >= 2 and (nrules >= 4 or t.get('grid') and t.get('nh')) and nc >= 3 and nr >= 3 and _hcx('pdfgrid'):
        fst = sorted(len(re.sub(r'\s', '', txt(c))) for c in cells if c['c'] == 0 and c['cs'] == 1)
        return bool(fst) and fst[len(fst) // 2] <= 15
    return wide < 2


def _title_line(s, body_size):
    t = s['text']
    if is_caption_text(t):
        return True
    return numbering_kind(t) in ('part', 'chapter', 'section', 'article', 'roman', 'd1', 'd2', 'd3') and (
        s.get('weight', 400) >= 600 or s['size'] >= 1.12 * body_size) and s['nchar'] <= 60


def _label_line_above(g, segs, used):
    x0, x1, top, bot = min(b[0] for b in g), max(b[2] for b in g), g[0][1], g[-1][1]
    ab = [s for s in segs if id(s) not in used and s['bbox'][0] >= x0 - 2 and s['bbox'][2] <= x1 + 2 and s['bbox'][3] <= top + 1
          and s['bbox'][1] >= top - 2.2 * s['size'] and not s.get('rotated')]
    if len(ab) < 2 or max(s['bbox'][1] for s in ab) - min(s['bbox'][1] for s in ab) > 0.5 * ab[0]['size']:
        return g
    if any(is_caption_text(s['text']) or s['text'].lstrip()[:1] in '(<[※' for s in ab):
        return g
    low = [s['bbox'] for s in segs if id(s) not in used and s['bbox'][0] >= x0 - 2 and s['bbox'][2] <= x1 + 2 and top - 1 <= s['bbox'][1] and s['bbox'][3] <= bot + 1]
    for s in ab:
        b = s['bbox']
        if sum(1 for o in low if abs(o[0] - b[0]) <= 2 or abs(o[2] - b[2]) <= 2 or abs((o[0] + o[2]) - (b[0] + b[2])) <= 4) < 2:
            return g
    y = min(s['bbox'][1] for s in ab) - 0.5
    return [(x0, y, x1, y)] + list(g)


def _rows_below(g, segs, used):
    x0, x1, top, bot = min(b[0] for b in g), max(b[2] for b in g), g[0][1], g[-1][1]
    ins = [s for s in segs if id(s) not in used and s['bbox'][0] >= x0 - 2 and s['bbox'][2] <= x1 + 2]
    head = [s['bbox'] for s in ins if s['bbox'][1] >= top - 1 and s['bbox'][3] <= bot + 1]
    low = [s for s in segs if s['bbox'][1] >= bot - 1 and h_overlap(s['bbox'], (x0, 0, x1, 0)) > 0 and not s.get('rotated')]
    if len(head) < 2 or not low:
        return g
    y = bot
    n = 0
    ys = [b[1] for b in g]
    lone = [sum(1 for r in _seg_rows([s for s in ins if a - 1 <= (s['bbox'][1] + s['bbox'][3]) / 2 <= b]) if len(r['segs']) >= 2) for a, b in zip(ys, ys[1:])]
    every = _hcx('pdfheadband') and len(g) >= 4 and sum(1 for k in lone if k == 1) >= 0.8 * len(lone)
    left = min(b[0] for b in head)
    for r in _seg_rows(low):
        lh = max(4.0, r['bbox'][3] - r['bbox'][1])
        if r['bbox'][1] - y > (2.5 if n == 0 else 1.6) * lh:
            break
        if every and n and (len(r['segs']) > 1 or r['segs'][0]['bbox'][0] <= left + 2 or not any(abs(o[0] - r['segs'][0]['bbox'][0]) <= 2 for o in head)):
            break
        if every and n:
            y = r['bbox'][3]
            continue
        if len(r['segs']) < 2 or any(s['bbox'][0] < x0 - 2 or s['bbox'][2] > x1 + 2 for s in r['segs']):
            return g
        if max(s['size'] for s in r['segs']) - min(s['size'] for s in r['segs']) > 0.8:
            return g
        for s in r['segs']:
            b = s['bbox']
            if not _is_num(s['text']) and not any(abs(o[0] - b[0]) <= 2 or abs(o[2] - b[2]) <= 2 or abs((o[0] + o[2]) - (b[0] + b[2])) <= 4 for o in head):
                return g
        n += 1
        y = r['bbox'][3]
    return list(g) + [(x0, y + 0.5, x1, y + 0.5)] if n else g


def _sided(a, b, objs):
    def at(x):
        for o in objs:
            q = o['bbox']
            if q[1] <= a[1] + 4 and q[3] >= b[1] - 4 and (q[2] - q[0] <= 3 and abs(q[0] - x) <= 4 or o.get('stroke') and o['kind'] == 'rect' and min(abs(q[0] - x), abs(q[2] - x)) <= 4):
                return True
        return False
    return at(a[0]) and at(a[2])


_SENT_RE = re.compile(r'[.。]\s*$')


def _figure_line(text):
    words = text.split()
    return len(words) >= 3 and 2 * sum(1 for w in words if re.search(r'\d', w) and not re.search(r'[^\W\d_]', w)) >= len(words)


def find_rule_tables(segs, edges_h, edges_v, tables, W, H, body_size, objs=()):
    out, used, absorbed = [], set(), []
    groups = []
    frame_cut = set()
    for g in _hrule_groups(edges_h, tables, W):
        g.sort(key=lambda b: b[1])
        cur = [g[0]]
        side = [_sided(a, b, objs) for a, b in zip(g, g[1:])] if _hcx('pdfgrid') else []
        for q, r in enumerate(g[1:]):
            if 0 < q < len(side) - 1 and side[q - 1] and side[q + 1] and not side[q]:
                if (q >= 2 and side[q - 2]) or (q + 2 < len(side) and side[q + 2]):
                    frame_cut.add(id(r))
                else:
                    groups.append(cur)
                    cur = [r]
                    continue
            band = (r[0] - 2, cur[-1][1], r[2] + 2, r[1])
            prose = 0
            title, under = None, False
            for row in _seg_rows([s for s in segs if frac_inside(s['bbox'], band) > 0.8]):
                if len(row['segs']) == 1 and (row['segs'][0]['bbox'][2] - row['segs'][0]['bbox'][0]) >= 0.85 * (r[2] - r[0]) \
                        and not (_hcx('pdffigrow') and _figure_line(row['segs'][0]['text'])):
                    prose += 1
                if len(row['segs']) == 1 and _hcx('pdfruletop') and (_title_line(row['segs'][0], body_size) or (len(cur) == 1 or title is not None) and not under and _SENT_RE.search(
                        row['segs'][0]['text']) and abs(row['segs'][0]['bbox'][0] - r[0]) <= 1.5 * body_size):
                    title, under = row['bbox'][3], False
                else:
                    under = True
            if title is not None and prose < 2:
                groups.append(cur)
                cur = [(r[0], title + 0.5, r[2], title + 0.5), r] if under else [r]
                continue
            if prose >= 2:
                groups.append(cur)
                cur = [r]
            else:
                cur.append(r)
        groups.append(cur)
    todo, last = groups, None
    groups = []
    while True:
        if last is not None and len(out) == last[1] and any(id(r) in frame_cut for r in last[0][1:]):
            part = [last[0][0]]
            parts = [part]
            for r in last[0][1:]:
                if id(r) in frame_cut:
                    part = []
                    parts.append(part)
                part.append(r)
            todo = [(p, False) for p in parts] + todo
        if not todo:
            break
        g = todo.pop(0)
        g, whole = g if isinstance(g, tuple) else (g, True)
        last = (g, len(out)) if whole else None
        if len(g) == 1 and _hcx('pdftabtail'):
            b0 = g[0]
            pr = [e['top'] for e in edges_h if b0[0] + 6 < e['x0'] and abs(e['x1'] - b0[2]) < 6 and e['x1'] - e['x0'] >= 0.4 * (b0[2] - b0[0])
                  and b0[1] + 6 < e['top'] < b0[1] + 6 * body_size]
            if pr:
                g = [b0, (b0[0], min(pr), b0[2], min(pr))]
        if len(g) < 2:
            continue
        if _hcx('pdfruletop'):
            g = _label_line_above(g, segs, used)
        if _hcx('pdftabtail'):
            g = _rows_below(g, segs, used)
        x0, x1 = min(b[0] for b in g), max(b[2] for b in g)
        top, bot = g[0][1], g[-1][1]
        if bot - top < 8:
            continue
        region = (x0 - 2, top - 1, x1 + 2, bot + 1)
        others = [e for e in edges_h if region[1] + 2 < e['top'] < region[3] - 2 and e['x0'] >= x0 - 2
                  and e['x1'] <= x1 + 2 and (e['x1'] - e['x0']) >= 0.2 * (x1 - x0)
                  and (e['x1'] - e['x0']) < 0.8 * (x1 - x0)]
        stacked = any(abs(a['x0'] - b2['x0']) < 4 and abs(a['x1'] - b2['x1']) < 4 and abs(a['top'] - b2['top']) > 4
                      for i, a in enumerate(others) for b2 in others[i + 1:])
        if stacked:
            continue
        orig = [s for s in segs if id(s) not in used and frac_inside(s['bbox'], region) > 0.8]
        inner = [t for t in tables if contains(region, t['bbox'], tol=3) and t not in absorbed]
        rule_ys = [b[1] for b in g] + [ed['top'] for ed in edges_h
                                       if abs(ed['x0'] - x0) <= 6 and abs(ed['x1'] - x1) <= 6]

        def _absorbable(t2):
            if t2['bbox'][2] - t2['bbox'][0] >= (x1 - x0) - 8:
                return False
            ys2 = cluster_vals([c['bbox'][1] for c in t2['cells']] + [c['bbox'][3] for c in t2['cells']], 2.5)
            if all(any(abs(y - ry) <= 3 for ry in rule_ys) for y in ys2):
                return True
            tb = t2['bbox']
            ry = cluster_vals([(c['bbox'][1] + c['bbox'][3]) / 2 for c in t2['cells']], 2.5)
            side = [s for s in orig if not frac_inside(s['bbox'], expand(tb, 1))]
            hit = sum(1 for y in ry if any(s['bbox'][1] - 1 <= y <= s['bbox'][3] + 1 for s in side))
            return len(ry) >= 3 and hit >= 0.8 * len(ry)
        if any(not _absorbable(t2) for t2 in inner):
            continue
        inner_lines = []
        for t in inner:
            for c in t['cells']:
                for p in c.get('paras', []):
                    for ln in p:
                        d = dict(ln)
                        d['nchar'] = len(re.sub(r'\s', '', ln['text']))
                        inner_lines.append(d)
        if len(orig) + len(inner_lines) < 3:
            continue
        ins = [p for s in orig for p in resplit(s)] + inner_lines
        rows = _seg_rows(ins)
        msz = median([s['size'] for s in ins], body_size)
        for k, r in enumerate(rows[1:], 1):
            if max(s['size'] for s in r['segs']) >= 1.3 * msz and len(r['segs']) == 1:
                cut_y = r['bbox'][1]
                g = [b for b in g if b[1] <= cut_y]
                bot = max(b[1] for b in g) if g else cut_y
                rows = [rr for rr in rows[:k] if rr['bbox'][3] <= bot + 1]
                ins = [s for rr in rows for s in rr['segs']]
                orig = [s for s in orig if s['bbox'][3] <= bot + 1]
                break
        if len(g) < 2 or not rows:
            continue
        if len(rows) < 2:
            continue
        sz = median([s['size'] for s in ins], body_size)
        slack = max(0, int(0.25 * len(rows)))
        rv = _rivers(rows, x0, x1, max(5.0, 0.7 * sz), slack)
        if _hcx('pdfgrid') and slack:
            rv = rv + _rivers(rows, rv[-1][1] if rv else x0, x1, max(5.0, 0.7 * sz), 0)
        if len(g) >= 3 and _hcx('pdfgrid'):
            hl = [r for r in rows if (r['bbox'][1] + r['bbox'][3]) / 2 < g[1][1]]
            if len(hl) == 1 and len(hl[0]['segs']) > len(rv) + 1:
                for mg, sl in ((0.4 * sz, slack), (max(5.0, 0.7 * sz), 0), (0.4 * sz, 0)):
                    rv2 = _rivers(rows, x0, x1, mg, sl)
                    if len(rv2) + 1 == len(hl[0]['segs']):
                        rv = rv2
                        break
        vx = [(e['x0'] + e['x1']) / 2 for e in edges_v
              if x0 + 3 < e['x0'] < x1 - 3 and e['top'] >= top - 3 and e['bottom'] <= bot + 3
              and (e['bottom'] - e['top']) >= 0.6 * (bot - top)]
        cuts = cluster_vals([_best_cut(rows, r0, r1) for r0, r1 in rv] + vx, 4.0)
        _edges = [x0] + list(cuts) + [x1]
        _used = [any(_edges[i] <= (s['bbox'][0] + s['bbox'][2]) / 2 < _edges[i + 1] + (1e-6 if i == len(_edges) - 2 else 0)
                     for r in rows for s in r['segs']) for i in range(len(_edges) - 1)]
        cuts = list(cuts)
        while cuts and not _used[0]:
            cuts.pop(0)
            _used.pop(0)
        while cuts and not _used[-1]:
            cuts.pop()
            _used.pop()
        if not cuts:
            continue
        segs_all = [s for r in rows for s in r['segs']]
        if not vx:
            if median([s['nchar'] for s in segs_all]) > 45:
                continue
            multi = sum(1 for r in rows if len(r['segs']) >= 2)
            few = multi < max(2, 0.4 * len(rows))
            if few and not (_hcx('pdfgrid') and len(g) >= 3):
                continue
        bands = None
        if len(g) == 2 and len(vx) >= 2:
            bands = [(g[0][1], g[1][1])]
        if len(g) >= 4:
            ys = [b[1] for b in g]
            cand = [(ys[i], ys[i + 1]) for i in range(len(ys) - 1)]
            cand = [c for c in cand if any(c[0] <= (r['bbox'][1] + r['bbox'][3]) / 2 <= c[1] for r in rows)]
            if len(cand) >= 3:
                bands = cand
        bounds, a = [], x0
        for c in cuts:
            bounds.append((a, c))
            a = c
        bounds.append((a, x1))
        t = None
        if _hcx('pdfgrid') and not vx and not inner:
            oc = order_cols(rows, sum(1 for r in rows if (r['bbox'][1] + r['bbox'][3]) / 2 < g[1][1]) if len(g) >= 3 and not _lone_first(rows) else _bold_head(rows), x0, x1)
            if oc is not None:
                bounds = oc
            groups_ = bands is not None and many_rows(rows, bands, bounds, sz, _hcx('pdfgrouprows'))
            if no_table(rows, bounds, 0):
                continue
            if bands is None or len(rows[0]['segs']) == 1 < len(rows[1]['segs']) or groups_:
                nh = sum(1 for r in rows if (r['bbox'][1] + r['bbox'][3]) / 2 < g[1][1]) if len(g) >= 3 and not (bands and _lone_first(rows)) else _bold_head(rows)
                t = grid_table(rows, bounds, sz, nh, _line, 'rules', make_seg, [b[1] for b in g[1:-1]])
                if t is not None and not _plausible_rule_table(t, len(g), False, x1 - x0, region, objs, (W, H)):
                    t = None
                if t is None and groups_:
                    bands = None
                if t is not None and few:
                    fr = {}
                    for c in t['cells']:
                        if any(l['text'].strip() for p in c.get('paras', []) for l in p):
                            fr[c['r']] = fr.get(c['r'], 0) + 1
                    if sum(1 for n in fr.values() if n >= 2) < max(2, 0.5 * t['nrows']):
                        t = None
            if t is None:
                bounds = merge_split_cols(rows, bounds)
        if t is None and not vx and few and not (bands and sum(1 for b0, b1 in bands if len({
                min(range(len(bounds)), key=lambda i: abs(bounds[i][0] + bounds[i][1] - s['bbox'][0] - s['bbox'][2]))
                for s in segs_all if b0 <= (s['bbox'][1] + s['bbox'][3]) / 2 <= b1}) >= 2) >= 0.6 * len(bands)):
            continue
        if t is None:
            t = build_text_table(rows, bounds, 'rules', bands)
        if not t.get('grid') and not _plausible_rule_table(t, len(g), len(vx) >= 2, x1 - x0, region, objs, (W, H)):
            continue
        if (not vx or t['nrows'] <= 3) and _hcx('pdfeqtable') and equation(t):
            t['kind'], t['eq'] = 'eq', [_line_nc(s) for s in eq_lines(rows, make_seg)]
        sb = union_all(s['bbox'] for s in ins)
        ys = [b[1] for b in g] + [y for tb in tables if h_overlap(tb['bbox'], (x0, 0, x1, 0)) > 0
                                  for y in (tb['bbox'][1], tb['bbox'][3])]
        t_top = max([y for y in ys if y <= sb[1] + 1] or [sb[1]])
        t_bot = min([y for y in ys if y >= sb[3] - 1] or [sb[3]])
        t['bbox'] = (x0, t_top, x1, t_bot)
        if t.pop('grid', None) and t.get('nh'):
            for c in t['cells']:
                c['header'] = c['r'] < t['nh']
        else:
            mark_header(t)
        t.pop('nh', None)
        out.append(t)
        for s in orig:
            used.add(id(s))
        keep_inner = [t2 for t2 in inner if contains(expand(t['bbox'], 3), t2['bbox'], tol=1)]
        absorbed.extend(keep_inner)
        if len(keep_inner) < len(inner):
            drop = {id(ln) for t2 in inner if t2 not in keep_inner for c in t2['cells']
                    for p in c.get('paras', []) for ln in p}
            if drop:
                out.pop()
                ins2 = [s for s in ins if id(s) not in drop and not any(
                    frac_inside(s['bbox'], t2['bbox']) > 0.8 for t2 in inner if t2 not in keep_inner)]
                rows2 = _seg_rows(ins2)
                if rows2:
                    t = build_text_table(rows2, bounds, 'rules', bands)
                    t['bbox'] = (x0, t_top, x1, t_bot)
                    mark_header(t)
                    out.append(t)
    return out, used, absorbed


def _lone_first(rows):
    if len(rows) < 2 or len(rows[0]['segs']) != 1 or len(rows[1]['segs']) < 2:
        return False
    x0, x1 = min(s['bbox'][0] for r in rows for s in r['segs']), max(s['bbox'][2] for r in rows for s in r['segs'])
    b = rows[0]['segs'][0]['bbox']
    return b[0] - x0 <= 0.05 * (x1 - x0) or abs((b[0] + b[2]) - (x0 + x1)) <= 0.2 * (x1 - x0)


def _bold_head(rows):
    n = 0
    for r in rows[:3]:
        if not all(s.get('weight', 400) >= 600 for s in r['segs']):
            break
        n += 1
    if not n or n >= len(rows) or all(s.get('weight', 400) >= 600 for r in rows[n:] for s in r['segs']):
        return 0
    return n


def side_column(t, segs):
    x0, y0, x1, y1 = t['bbox']
    nr, nc = t['nrows'], t['ncols']
    if nr < 3 or nc < 2 or t.get('nested'):
        return set()
    band, first, left = {}, {}, {}
    for c in t['cells']:
        ls = [l for p in c.get('paras', []) for l in p]
        if c['rs'] == 1:
            b = band.get(c['r'])
            band[c['r']] = (min(b[0], c['bbox'][1]), max(b[1], c['bbox'][3])) if b else (c['bbox'][1], c['bbox'][3])
            if ls:
                first.setdefault(c['r'], []).append(min(l['bbox'][1] for l in ls))
        if c['cs'] == 1 and ls:
            left.setdefault(c['c'], []).append(min(l['bbox'][0] for l in ls))
    side = [s for s in segs if s['bbox'][2] <= x0 + 2 and y0 - 1 <= (s['bbox'][1] + s['bbox'][3]) / 2 <= y1 + 1 and not s.get('rotated')]
    if len(side) < nr - 1 or len(band) < nr:
        return set()
    sx = median([s['bbox'][0] for s in side], 0)
    rows = {}
    for s in side:
        r = next((r for r, b in band.items() if b[0] - 1 <= (s['bbox'][1] + s['bbox'][3]) / 2 <= b[1] + 1), None)
        if r is None or abs(s['bbox'][0] - sx) > 2 or list_marker(s['text']):
            return set()
        rows.setdefault(r, []).append(s)
    if len(rows) < nr - 1 or any(r in first and min(abs(min(s['bbox'][1] for s in v) - y) for y in first[r]) > 0.4 * v[0]['size'] for r, v in rows.items()):
        return set()
    cx = {k + 1: median(v, 0) for k, v in left.items()}
    cx[0] = sx
    sz = side[0]['size']
    up = [s for s in segs if y0 - 2.2 * sz <= s['bbox'][1] and s['bbox'][3] <= y0 + 1 and s['bbox'][0] >= sx - 2 and s['bbox'][2] <= x1 + 2]
    head = {}
    for s in up:
        k = next((k for k, x in cx.items() if abs(x - s['bbox'][0]) <= 2.5), None)
        if k is None or k in head:
            head = {}
            break
        head[k] = s
    if len(head) < max(2, nc) or 0 not in head:
        head = {}
    d = 1 if head else 0
    edge = min(sx, x0) - 2
    ivs = {0: (edge, x0)}
    for c in t['cells']:
        if c['cs'] == 1:
            ivs[c['c'] + 1] = (c['bbox'][0], c['bbox'][2])
    cells = [dict(c, r=c['r'] + d, c=c['c'] + 1) for c in t['cells']]
    for r in range(nr):
        v = sorted(rows.get(r, []), key=lambda s: s['bbox'][1])
        cells.append({'r': r + d, 'c': 0, 'rs': 1, 'cs': 1, 'bbox': (edge, band[r][0], x0, band[r][1]), 'paras': [[_line_nc(s) for s in v]] if v else []})
    if head:
        hy = min(s['bbox'][1] for s in head.values())
        for k in range(nc + 1):
            a, b = ivs.get(k, (x0, x1))
            cells.append({'r': 0, 'c': k, 'rs': 1, 'cs': 1, 'bbox': (a, hy, b, y0), 'paras': [[_line_nc(head[k])]] if k in head else [], 'header': True})
        for c in cells:
            c['header'] = c['r'] == 0
        y0 = hy
    t['cells'] = sorted(cells, key=lambda c: (c['r'], c['c']))
    t['nrows'], t['ncols'] = nr + d, nc + 1
    t['bbox'] = (edge, y0, x1, y1)
    return {id(s) for v in rows.values() for s in v} | {id(s) for s in head.values()}


def _plain_head(rows, i):
    hs = rows[i]['segs']
    if any(s['nchar'] > 12 or _SENT_RE.search(s['text']) or list_marker(s['text']) for s in hs) or i and rows[i - 1]['segs'][0]['bbox'][0] == hs[0]['bbox'][0] and len(rows[i - 1]['segs']) >= 2:
        return False
    xs, keyed, wrap, prev = [s['bbox'][0] for s in hs], 0, 0, rows[i]['bbox'][3]
    if any(b - a < 3 * hs[0]['size'] for a, b in zip(xs, xs[1:])):
        return False
    for r in rows[i + 1:]:
        lh = max(4.0, r['bbox'][3] - r['bbox'][1])
        if r['bbox'][1] - prev > 1.8 * lh:
            break
        ks = [next((k for k, x in enumerate(xs) if abs(s['bbox'][0] - x) <= 2), None) for s in r['segs']]
        if None in ks or any(k + 1 < len(xs) and s['bbox'][2] > xs[k + 1] + 60 for k, s in zip(ks, r['segs'])):
            break
        if ks[0] == 0:
            if r['segs'][0]['nchar'] > 20 or len(ks) < 2:
                break
            keyed += 1
        else:
            wrap += 1
        prev = r['bbox'][3]
    return keyed >= 3 and wrap >= 1


def head_bands(objs, edges_h, segs, tables, body_size, W, bold=True):
    out = []

    def free(b):
        return not any(inter_area(b, t['bbox']) > 0.2 * max(1.0, area(b)) for t in tables) and not any(inter_area(b, o['bbox']) > 0.5 * area(b) for o in out)
    rects = sorted({tuple(round(v, 1) for v in o['bbox']) for o in objs if o['kind'] == 'rect' and o.get('fill') and not o.get('white_fill')
                    and 0.8 * body_size <= o['bbox'][3] - o['bbox'][1] <= 5 * body_size and o['bbox'][2] - o['bbox'][0] >= 1.5 * body_size}, key=lambda b: (round(b[1]), b))
    grp = []
    for b in rects:
        if grp and abs(b[1] - grp[-1][-1][1]) <= 1.5 and abs(b[3] - grp[-1][-1][3]) <= 1.5 and -1.5 <= b[0] - grp[-1][-1][2] <= 3:
            grp[-1].append(b)
        else:
            grp.append([b])
    for g in grp:
        u = union_all(g)
        if len(g) >= 2 and free(u):
            out.append({'bbox': u, 'src': 'cells'})
    rows = _seg_rows([s for s in segs if not s.get('rotated')])
    for i, r in enumerate(rows[:-1]):
        n, rb = rows[i + 1], r['bbox']
        lh = max(4.0, rb[3] - rb[1])
        if len(r['segs']) < 2 or len(n['segs']) < 2 or n['bbox'][1] - rb[3] > 1.8 * lh or any(_is_num(s['text']) for s in r['segs']):
            continue
        rule = next((e for e in edges_h if rb[3] - 0.3 * lh <= e['top'] <= rb[3] + 0.8 * lh and e['x0'] <= rb[0] + 2 and e['x1'] >= rb[2] - 2 and e['top'] <= n['bbox'][1] + 1), None)
        if rule is not None:
            b = (rule['x0'], rb[1] - 1, max(rule['x1'], rb[2] + 1), max(rb[3], rule['top']))
        elif bold and len(r['segs']) >= 3 and all(s.get('weight', 400) >= 600 for s in r['segs']) and not all(s.get('weight', 400) >= 600 for s in n['segs']):
            b = (rb[0] - 1, rb[1] - 1, max(s['bbox'][2] for q in rows for s in q['segs']) + 1, rb[3] + 0.5)
        elif bold and len(r['segs']) >= 3 and _plain_head(rows, i):
            b = (rb[0] - 1, rb[1] - 1, max(s['bbox'][2] for q in rows for s in q['segs']) + 1, rb[3] + 0.5)
        else:
            continue
        if free(b):
            out.append({'bbox': b, 'src': 'head'})
    return out


def find_band_tables(boxes, segs, W, H, body_size):
    out, used, gone = [], set(), []
    for bx in sorted(boxes, key=lambda b: b['bbox'][1]):
        bb = bx['bbox']
        w, h = bb[2] - bb[0], bb[3] - bb[1]
        if w < 0.15 * W or h > 5 * body_size or h < 0.8 * body_size:
            continue
        hs = [p for s in segs if id(s) not in used and frac_inside(s['bbox'], bb) >= 0.85 for p in resplit(s)]
        if len(hs) < 2:
            continue
        hrows = _seg_rows(hs)
        if len(hrows) > 3 or max(len(r['segs']) for r in hrows) < 2:
            continue
        if _hcx('pdftextgrid') and any(len(r['segs']) >= 2 and all(len(s['text'].strip()) == 1 and ord(s['text'].strip()) >= 0x1100 for s in r['segs']) for r in hrows):
            continue
        sz = median([s['size'] for s in hs], body_size)
        low = [s for s in segs if id(s) not in used and s['bbox'][1] >= bb[3] - 1 and s['bbox'][0] >= bb[0] - 1 and s['bbox'][2] <= bb[2] + 1]
        run, prev = [], bb[3]
        lab = sorted(s['bbox'][0] for s in hrows[-1]['segs'])
        for r in _seg_rows(low):
            lh = max(4.0, r['bbox'][3] - r['bbox'][1])
            one = r['segs'][0]
            if _hcx('pdfheadband') and len(r['segs']) == 1 and len(run) >= 2:
                if one['bbox'][0] < min(bb[0] + 4, min(s['bbox'][0] for q in run for s in q['segs'])) - 2 or (
                        one['bbox'][0] <= lab[0] + 2 and len(lab) >= 2 and one['bbox'][2] > lab[1] + sz):
                    break
            if r['bbox'][1] - prev > 1.8 * lh or max(s['size'] for s in r['segs']) >= 1.2 * sz or (
                    len(r['segs']) == 1 and one['bbox'][2] - one['bbox'][0] >= 0.6 * w):
                break
            if len(r['segs']) == 1 and one.get('weight', 400) >= 600 and one['bbox'][0] <= bb[0] + 2 * sz and len(run) >= 2 \
                    and r['bbox'][1] - prev > 0.8 * lh:
                break
            run.append(r)
            prev = max(prev, r['bbox'][3])
        while run and len(run[-1]['segs']) < 2 and len(run) > 1 and run[-1]['bbox'][1] - run[-2]['bbox'][3] > 0.5 * sz:
            one = run[-1]['segs'][0]['bbox']
            if _hcx('pdfheadband') and one[0] > lab[0] + 2 and one[1] - run[-2]['bbox'][1] <= 1.75 * sz and any(abs(s['bbox'][0] - one[0]) <= 2 for s in run[-2]['segs']):
                break
            run.pop()
        if len(run) < 2 or _hcx('pdftocform') and textgrid.only_labels([[s['text'].strip() for s in r['segs']] for r in hrows + run]):
            continue
        rows = [{'bbox': union_all(p['bbox'] for p in q), 'segs': q} for q in ([p for s in r['segs'] for p in resplit(s)] for r in run)]
        rows = hrows + rows
        rv = _rivers(rows[1:] if len(hrows) > 1 and len(hrows[0]['segs']) == 1 else rows, bb[0], bb[2], max(5.0, 0.7 * sz), 0)
        if not rv:
            continue
        bounds = merge_split_cols(rows, _col_bounds(rv, bb[0], bb[2], rows))
        bounds = order_cols(rows, len(hrows), bb[0], bb[2]) or bounds
        bounds = [b for i, b in enumerate(bounds) if any(b[0] <= (s['bbox'][0] + s['bbox'][2]) / 2 <= b[1] for r in rows for s in r['segs'])]
        nc = len(bounds)
        if nc < 2 or nc != len({min(range(nc), key=lambda i: abs((bounds[i][0] + bounds[i][1]) - (s['bbox'][0] + s['bbox'][2]))) for s in hs}):
            continue
        if no_table(rows, bounds, len(hrows)):
            continue
        t = grid_table(rows, bounds, sz, len(hrows), _line, 'aligned', make_seg) or build_text_table(rows, bounds, 'aligned')
        if not t.pop('grid', None):
            t['nh'] = len(hrows)
        nh = t.pop('nh')
        for c in t['cells']:
            c['header'] = c['r'] < nh
        filled = sum(c['rs'] * c['cs'] for c in t['cells'] if not c.get('hole'))
        if t['nrows'] - nh < 1 or filled < 0.6 * t['nrows'] * t['ncols'] or _hcx('pdfeqtable') and equation(t):
            continue
        if _hcx('pdftextgrid') and t['nrows'] - nh >= 2 and any(sum(c['rs'] for c in t['cells'] if c['r'] >= nh and c['c'] <= k < c['c'] + c['cs'] and c.get('paras')) < 2 for k in range(t['ncols'])):
            continue
        t['bbox'] = (bb[0], bb[1], bb[2], max(t['bbox'][3], bb[3]))
        out.append(t)
        ids = {id(s) for r in run for s in r['segs']} | {id(s) for s in segs if frac_inside(s['bbox'], bb) >= 0.85}
        used |= ids
        gone.append(bx)
    return out, used, gone


def _same_cols(a, b):
    def keys(r):
        return [(s['bbox'][0], s['bbox'][2], (s['bbox'][0] + s['bbox'][2]) / 2) for s in r['segs']]
    ka, kb = keys(a), keys(b)
    hit = 0
    for x in kb:
        if any(abs(x[0] - y[0]) < 4 or abs(x[1] - y[1]) < 4 or abs(x[2] - y[2]) < 4 for y in ka):
            hit += 1
    return hit >= 0.7 * max(len(ka), len(kb))


def _card_start(run, cb):
    if not _hcx('pdfcards'):
        return None
    nc = len(cb)

    def col_of(s):
        x = (s['bbox'][0] + s['bbox'][2]) / 2
        for i, (a, b) in enumerate(cb):
            if x <= b:
                return i
        return nc - 1
    for k in (0, 1):
        body = run[k:]
        if len(body) < 3:
            return None
        segs = [s for r in body for s in r['segs']]
        if any(_is_num(s['text']) for s in segs):
            continue
        if any(b['bbox'][1] - a['bbox'][3] > 0.6 * max(4.0, a['bbox'][3] - a['bbox'][1]) for a, b in zip(body, body[1:])):
            continue
        cols = {}
        for s in segs:
            cols.setdefault(col_of(s), []).append(s)
        good = 0
        ok = True
        for cs in cols.values():
            if len(cs) < 3:
                if len(cs) == 2 and good:
                    continue
                ok = False
                break
            cx = [(s['bbox'][0] + s['bbox'][2]) / 2 for s in cs]
            x0 = [s['bbox'][0] for s in cs]
            wc = sum(1 for s in cs if len(s['text'].split()) >= 3)
            if max(cx) - min(cx) > 3.0 or max(x0) - min(x0) < 4.0 or wc < 0.7 * len(cs):
                ok = False
                break
            good += 1
        if ok and good >= 2:
            return k
    return None


def find_aligned_tables(segs, W, H, body_size, anchored=False):
    out, used = [], set()
    free = [s for s in segs if not s.get('rotated')]
    rows = _seg_rows(free)
    i = 0
    while i < len(rows):
        if len(rows[i]['segs']) < 2:
            i += 1
            continue
        j = i + 1
        run = [rows[i]]
        gaps = []
        while j < len(rows):
            r = rows[j]
            prev = run[-1]
            h = max(4.0, prev['bbox'][3] - prev['bbox'][1])
            gap = r['bbox'][1] - prev['bbox'][3]
            if gaps:
                lim = max(1.8 * h, 1.5 * median(gaps, 0.0)) if anchored else max(1.8 * h, 1.35 * max(gaps))
            elif len(r['segs']) >= 3 and len(prev['segs']) >= 3 and _same_cols(prev, r):
                lim = 8 * h
            elif anchored:
                lim = 4 * h
            else:
                lim = 1.8 * h
            if gap > lim:
                break
            if len(r['segs']) >= 2:
                run.append(r)
                gaps.append(max(gap, 0))
                j += 1
                continue
            if (r['segs'][0]['nchar'] <= 20 and j + 1 < len(rows) and len(rows[j + 1]['segs']) >= 2
                    and rows[j + 1]['bbox'][1] - r['bbox'][3] <= 1.8 * h):
                run.append(r)
                j += 1
                continue
            break
        if len(run) >= 3:
            rids = [id(s) for r in run for s in r['segs']]
            if _hcx('pdfgrid'):
                run = split_aligned(run, make_seg)
            xs0 = min(s['bbox'][0] for r in run for s in r['segs'])
            xs1 = max(s['bbox'][2] for r in run for s in r['segs'])
            sz = median([s['size'] for r in run for s in r['segs']], body_size)
            rv = _rivers(run, xs0, xs1, max(6.0, 1.0 * sz), 0)
            if rv and _accept_alignment(run, rv, W):
                cb = _col_bounds(rv, xs0, xs1, run)
                if _hcx('pdfgrid') and no_table(run, cb, 0):
                    i = j
                    continue
                t = build_text_table(run, cb, 'aligned', card_from=_card_start(run, cb))
                if _hcx('pdfeqtable') and equation(t):
                    t['kind'], t['eq'] = 'eq', [_line_nc(s) for s in eq_lines(run, make_seg)]
                elif _hcx('pdfgrid'):
                    join_wrapped(t, sz)
                t['_run'], t['_bounds'], t['_oids'] = run, cb, rids
                mark_header(t)
                t['_segs'] = [s for r in run for s in r['segs']]
                out.append(t)
                used.update(rids)
                i = j
                continue
        i += 1
    return out, used


def _split_at_edges(seg, xs):
    chars = seg.get('_chars')
    if not chars:
        return [seg]
    groups, prev = [[]], None
    for c in chars:
        if prev is not None and c['text'].strip():
            gap = c['x0'] - prev['x1']
            if gap > 0.15 * max(3.0, min(prev['size'], c['size'])) and any(
                    prev['x0'] + 0.5 * (prev['x1'] - prev['x0']) < x < c['x0'] + 0.5 * (c['x1'] - c['x0']) for x in xs):
                groups.append([])
        groups[-1].append(c)
        if c['text'].strip():
            prev = c
    if len(groups) == 1:
        return [seg]
    return [x for x in (make_seg(g) for g in groups) if x]


def _rebuild_on_grid(t, xs):
    pieces = [q for s in t['_segs'] for q in _split_at_edges(s, xs[1:-1])]
    if len(pieces) == len(t['_segs']):
        return None
    nc = len(xs) - 1
    rows = _seg_rows(pieces)
    cells = {}
    for ri, r in enumerate(rows):
        for q in r['segs']:
            cx = (q['bbox'][0] + q['bbox'][2]) / 2
            k = max(0, min(nc - 1, sum(1 for x in xs if x < cx) - 1))
            cells.setdefault((ri, k), []).append(q)
    out = []
    for (ri, k), ls in cells.items():
        ls.sort(key=lambda q: (q['bbox'][1], q['bbox'][0]))
        out.append({'r': ri, 'c': k, 'rs': 1, 'cs': 1, 'bbox': union_all(q['bbox'] for q in ls),
                    'paras': [[_line(q) for q in ls]], 'header': False})
    if len({c['c'] for c in out}) < 2:
        return None
    t2 = dict(t)
    t2['cells'] = out
    t2['nrows'] = len(rows)
    t2['ncols'] = nc
    return t2


def merge_continuations(tables, segs=()):
    tables.sort(key=lambda t: t['bbox'][1])
    out = []
    for t in tables:
        if out and t['kind'] in ('aligned', 'rules') and out[-1]['kind'] == 'ruled':
            p = out[-1]
            pb, tb = p['bbox'], t['bbox']
            gap = tb[1] - pb[3]
            between = [s for s in segs if s['bbox'][1] >= pb[3] - 1 and s['bbox'][3] <= tb[1] + 1
                       and h_overlap(s['bbox'], tb) > 0]
            row_h = (tb[3] - tb[1]) / max(1, t['nrows'])
            if -2 <= gap < max(20, 1.5 * row_h) and not between and h_overlap(pb, tb) > 0.8 * (tb[2] - tb[0]):
                xs = cluster_vals([c['bbox'][0] for c in p['cells']] + [c['bbox'][2] for c in p['cells']], 2.5)
                ok = True
                mapping = {}
                for c in t['cells']:
                    if c.get('hole'):
                        continue
                    cx = (c['bbox'][0] + c['bbox'][2]) / 2
                    k = max(0, min(len(xs) - 2, sum(1 for x in xs if x < cx) - 1))
                    if mapping.get(c['c'], k) != k:
                        ok = False
                    mapping[c['c']] = k
                if (not ok or len(mapping) < 0.7 * p['ncols']) and t.get('_segs') and len(xs) - 1 == p['ncols']:
                    t2 = _rebuild_on_grid(t, xs)
                    if t2 is not None:
                        t = t2
                        mapping = {c['c']: c['c'] for c in t['cells'] if not c.get('hole')}
                        ok = True
                if ok and len(set(mapping.values())) == len(mapping) and len(mapping) >= 2:
                    base = p['nrows']
                    rows_used = {}
                    for c in t['cells']:
                        if c.get('hole'):
                            continue
                        k = mapping[c['c']]
                        rows_used.setdefault(c['r'], {})[k] = c
                    for r in sorted(rows_used):
                        for k in range(p['ncols']):
                            c = rows_used[r].get(k)
                            if c is None:
                                c = {'c': k, 'paras': [], 'hole': True,
                                     'bbox': (xs[k], tb[1], xs[k + 1], tb[3])}
                            c = dict(c)
                            c.update({'r': base + r, 'c': k, 'rs': 1, 'cs': 1, 'header': False})
                            p['cells'].append(c)
                        base += 0
                    p['nrows'] += len(rows_used)
                    order = sorted({c['r'] for c in p['cells']})
                    ren = {r: i for i, r in enumerate(order)}
                    for c in p['cells']:
                        c['r'] = ren[c['r']]
                    p['nrows'] = len(order)
                    p['bbox'] = union_all([pb, tb])
                    p['kind'] = 'ruled+text'
                    mark_header(p)
                    continue
        out.append(t)
    for t in out:
        t.pop('_segs', None)
    return out


def order_figure_text(segs):
    if not segs:
        return []
    n = len(segs)
    parent = list(range(n))

    def find(a):
        while parent[a] != a:
            parent[a] = parent[parent[a]]
            a = parent[a]
        return a
    for i in range(n):
        a = segs[i]['bbox']
        ha = a[3] - a[1]
        for j in range(i + 1, n):
            b = segs[j]['bbox']
            hb = b[3] - b[1]
            h = max(1.0, min(ha, hb))
            gap_y = max(b[1] - a[3], a[1] - b[3])
            same_row = v_overlap(a, b) > 0.5 * h
            if same_row and max(b[0] - a[2], a[0] - b[2]) <= 0.8 * h:
                parent[find(i)] = find(j)
            elif not same_row and gap_y <= 0.8 * h and h_overlap(a, b) > 0.3 * min(a[2] - a[0], b[2] - b[0]):
                parent[find(i)] = find(j)
    groups = {}
    for i in range(n):
        groups.setdefault(find(i), []).append(segs[i])
    blocks = [{'bbox': union_all(s['bbox'] for s in g), 'segs': g} for g in groups.values()]
    blocks.sort(key=lambda b: b['bbox'][1])
    rows = []
    for b in blocks:
        if rows:
            rb = rows[-1]['bbox']
            if v_overlap(rb, b['bbox']) > 0.3 * min(rb[3] - rb[1], b['bbox'][3] - b['bbox'][1]):
                rows[-1]['blocks'].append(b)
                rows[-1]['bbox'] = union_all([rb, b['bbox']])
                continue
        rows.append({'bbox': b['bbox'], 'blocks': [b]})
    out = []
    for r in rows:
        for b in sorted(r['blocks'], key=lambda b: b['bbox'][0]):
            out.extend(sorted(b['segs'], key=lambda s: (round(s['bbox'][1] / 3), s['bbox'][0])))
    return out


def _mark_checkboxes(segs, objs, tables):
    sq = []
    fills = None
    for o in objs:
        if o['kind'] not in ('rect', 'curve') or not o['stroke'] or (o['fill'] and not o['white_fill']):
            continue
        b = o['bbox']
        w, h = b[2] - b[0], b[3] - b[1]
        if w < 4 or h < 4 or abs(w - h) > 0.15 * max(w, h):
            continue
        if any(frac_inside(b, t['bbox']) > 0.5 for t in tables):
            continue
        if fills is None:
            fills = [f['bbox'] for f in objs if f['fill'] and not f['white_fill']]
        if any(abs(fb[0] - b[0]) <= 1.0 and abs(fb[1] - b[1]) <= 1.0 and abs(fb[2] - b[2]) <= 1.0 and abs(fb[3] - b[3]) <= 1.0
               for fb in fills):
            continue
        sq.append(b)
    if not sq:
        return segs
    for b in sq:
        best, bd = None, None
        for s in segs:
            sb = s['bbox']
            sz = s['size']
            if not (0.4 * sz <= b[2] - b[0] <= 2.0 * sz):
                continue
            cy = (sb[1] + sb[3]) / 2
            if not (b[1] - 0.2 * sz <= cy <= b[3] + 0.2 * sz):
                continue
            d = sb[0] - b[2]
            if d < -0.5 or d > 3.0 * sz:
                continue
            if bd is None or d < bd:
                best, bd = s, d
        if best is None or best['text'].lstrip()[:1] in '☐☑☒' or list_marker(best['text']):
            continue
        if any(o is not b and abs(o[1] - b[1]) < 1 and 0 < o[0] - b[2] < 20 * best['size'] and o[0] > best['bbox'][0] for o in sq):
            continue
        best['text'] = '☐ ' + best['text']
        best['bbox'] = (b[0], min(b[1], best['bbox'][1]), best['bbox'][2], max(b[3], best['bbox'][3]))
    return segs


def _drop_offset_copies(chars):
    import collections
    b = collections.defaultdict(list)
    for c in chars:
        if c['text'].strip():
            b[(c['text'], c['fontname'], round(c['size'], 1))].append(c)
    drop = set()

    def lum(c):
        col = c.get('non_stroking_color')
        if isinstance(col, (tuple, list)):
            col = '[' + ','.join(str(x) for x in col) + ']'
        v = _lum(col)
        return 0.5 if v is None else v
    for cs in b.values():
        if len(cs) < 2:
            continue
        cs.sort(key=lambda c: c['x0'])
        for i, a in enumerate(cs):
            if id(a) in drop:
                continue
            sz = max(1.0, a['size'])
            for o in cs[i + 1:]:
                dx = o['x0'] - a['x0']
                if dx > 0.15 * sz:
                    break
                if id(o) in drop:
                    continue
                dy = abs(o['top'] - a['top'])
                if dy <= 0.25 * sz and (dy >= 0.05 * sz or dx <= 0.1 * sz):
                    if lum(o) >= lum(a):
                        drop.add(id(o))
                    else:
                        drop.add(id(a))
                        break
    return [c for c in chars if id(c) not in drop] if drop else chars


def _level_boxes(pg):
    def odd(c):
        m = c.get('matrix')
        return m[3] > 0 and c['y0'] - m[5] < -0.75 * c['size']
    seen, bad = set(), set()
    for c in pg.chars:
        n = c['fontname']
        if n in seen:
            continue
        m = c.get('matrix')
        if m and abs(m[1]) < 1e-6 and abs(m[2]) < 1e-6 and c.get('upright'):
            seen.add(n)
            if odd(c):
                bad.add(n)
    if not bad:
        return
    for c in pg.chars:
        if c['fontname'] in bad:
            m = c.get('matrix')
            if m and abs(m[1]) < 1e-6 and abs(m[2]) < 1e-6 and c.get('upright') and odd(c):
                d = m[5] - (0.45 if c['text'] in '\u2032\u2033\u2020\u2021\u2217' else 0.25) * c['size'] - c['y0']
                c['y0'] += d
                c['y1'] += d
                for k in ('top', 'bottom', 'doctop'):
                    c[k] -= d


def extract_page(pg, pno):
    with fastpath.page_scope(pg):
        return _extract_page(pg, pno)


def _extract_page_py(pg, pno):
    W, H = float(pg.width), float(pg.height)
    try:
        pg = pg.dedupe_chars(tolerance=1)
    except Exception:
        pass
    allc = _drop_offset_copies([c for c in pg.chars if c['x1'] > 0 and c['x0'] < W and c['bottom'] > 0 and c['top'] < H])
    def _is_up(c):
        if not c.get('upright', True):
            return False
        m = c.get('matrix')
        return not (m and abs(m[0]) <= 0.25 * abs(m[1]))
    _ups = [_is_up(c) for c in allc]
    upright = [c for c, u in zip(allc, _ups) if u]
    rotated = [c for c, u in zip(allc, _ups) if not u and c['text'].strip()]
    fw = page_font_weights(pg)
    for c in allc:
        c['weight'] = fw.get(c['fontname']) or name_weight(c['fontname'])
        if c.get('render') in (1, 2) and c['weight'] < 600 and c['text'].strip():
            c['weight'] = fakebold.FB_WEIGHT
    objs = collect_graphics(pg)
    solid = [c for c in upright if c['text'].strip()]
    body_size = median([c['size'] for c in solid], 10.0)

    tables, grid_boxes, edges_h, edges_v, hdr_rows = find_ruled(pg, objs, solid, W, H)
    used = set()
    for t in tables:
        used |= finalize_table(t, upright)
    free_chars = [c for c in upright if id(c) not in used]
    _hid = _hidden_small_chars(pg, free_chars, body_size, W, H)
    if _hid:
        free_chars = [c for c in free_chars if id(c) not in _hid]
    segs = chars_to_segs(free_chars)
    if _hcx('pdfgutter'):
        segs = split_gutter(segs, W, make_seg)
    if _hcx('pdftextgrid'):
        segs = textgrid.split_cols(segs, W, make_seg)
    if segs and _hcx('pdfvecbullet'):
        _vec_bullets(segs, objs)
    if _hcx('pdfrunin'):
        _mark_runin(segs)
    if _hcx('pdffnote'):
        mark_footnotes(segs, body_size)
    rsegs = rotated_segs(rotated)
    _tb = [t['bbox'] for t in tables]
    if segs and sum(1 for o in objs if not any(frac_inside(o['bbox'], expand(b, 2)) > 0.9 for b in _tb)) >= 40:
        _shot = _render_gray(pg)
        if _shot:
            _gh = _unpainted_segs(segs + rsegs, _shot)
            if _gh and len(_gh) <= 0.25 * (len(segs) + len(rsegs)):
                segs = [x for x in segs if id(x) not in _gh]
                rsegs = [x for x in rsegs if id(x) not in _gh]
            _bad = _unpainted_overdraw(segs, _shot)
            if _bad:
                free_chars = [c for c in free_chars if id(c) not in _bad]
                segs = chars_to_segs(free_chars)

    segs = _mark_checkboxes(segs, objs, tables)
    if _hcx('pdfsidecol') and page_gutter(segs, W) is None:
        for t in tables:
            _su = side_column(t, segs)
            if _su:
                segs = [s for s in segs if id(s) not in _su]
    rtabs, rused, rabs = find_rule_tables(segs, edges_h, edges_v, tables, W, H, body_size, objs)
    if _hcx('pdftextgrid'):
        art = [(o['kind'], o['bbox'], o.get('fill') and not o.get('white_fill')) for o in objs] + [('image', (i['x0'], i['top'], i['x1'], i['bottom']), False) for i in (getattr(pg, 'images', None) or [])]
        gtabs, _ = textgrid.find_tables(segs, W, H, body_size, objs, edges_h, make_seg, _line, art=art, skip=[t['bbox'] for t in tables], edges_v=edges_v)
        gtabs, keep = textgrid.referee(gtabs, rtabs)
        if len(keep) < len(rtabs):
            gids = set().union(*(t['_ids'] for t in gtabs))
            rtabs, rused, rabs = find_rule_tables([s for s in segs if id(s) not in gids], edges_h, edges_v, tables, W, H, body_size, objs)
            rused |= gids
        else:
            rused = rused.union(*(t['_ids'] for t in gtabs))
        rtabs = rtabs + gtabs
    segs = [s for s in segs if id(s) not in rused]
    tables = [t for t in tables if not any(t is a for a in rabs)]
    tables_all = tables + rtabs

    obj_boxes = find_boxes(objs, segs, tables_all, W, H)
    boxes = [b for b in grid_boxes if not any(frac_inside(b['bbox'], t['bbox']) > 0.8 for t in rtabs)] + obj_boxes
    ded = []
    for bx in sorted(boxes, key=lambda x: -area(x['bbox'])):
        if any(inter_area(bx['bbox'], o['bbox']) > 0.9 * max(area(bx['bbox']), area(o['bbox'])) for o in ded):
            continue
        ded.append(bx)
    boxes = ded

    figs = find_figures(pg, objs, tables_all, boxes, segs, W, H, body_size)
    boxes = boxes + [{'bbox': f['bbox'], 'src': 'decor'} for f in figs if f.get('as_box')]
    figs = [f for f in figs if not f.get('as_box')]
    absorbed = set()
    for f in figs:
        for s in f.get('alt_segs', []):
            absorbed.add(id(s))
    _num_re = re.compile(r'^[-+−]?[\d.,]+%?$')
    tick_segs = []
    for f in figs:
        if f.get('background') or f.get('raster'):
            continue
        fb = f['bbox']
        for s in segs:
            if id(s) in absorbed:
                continue
            toks = s['text'].split()
            if not toks or not all(_num_re.match(t) for t in toks):
                continue
            sb = s['bbox']
            pad = 2.0 * s['size']
            if not (sb[0] >= fb[0] - pad and sb[2] <= fb[2] + pad and sb[1] >= fb[1] - 0.5 * s['size'] and sb[3] <= fb[3] + pad):
                continue
            if any(frac_inside(sb, t['bbox']) > 0.5 for t in tables_all):
                continue
            absorbed.add(id(s))
            tick_segs.append(s)
    boxes = [b for b in boxes if not any(contains(f['bbox'], b['bbox'], 2) and not f.get('background') for f in figs)]
    free_segs = [s for s in segs if id(s) not in absorbed]
    in_box = set()
    for b in boxes:
        for s in free_segs:
            if frac_inside(s['bbox'], b['bbox']) >= 0.85:
                in_box.add(id(s))
    btabs = []
    syn = head_bands(objs, edges_h, free_segs, tables_all + [f for f in figs if not f.get('background')], body_size, W,
                     page_gutter([s for s in free_segs if id(s) not in in_box], W) is None) if _hcx('pdfheadband') else []
    if (boxes or syn) and _hcx('pdfbandtab'):
        btabs, bused, bgone = find_band_tables(boxes + syn, free_segs, W, H, body_size)
        if btabs:
            free_segs = [s for s in free_segs if id(s) not in bused]
            boxes = [b for b in boxes if not any(b is g or g.get('src') == 'cells' and frac_inside(b['bbox'], g['bbox']) > 0.9 for g in bgone)]
    outer = [s for s in free_segs if id(s) not in in_box]
    gut = page_gutter(outer, W) if _hcx('pdfgutter') else None
    tcols = textgrid.page_cols([s for s in segs if id(s) not in in_box], W, True) if _hcx('pdftextgrid') else None
    if tcols and len(tcols) == 3:
        gut = None
    tblock = title_block(outer, gut, H) if gut and pno == 1 else None
    if tblock and _hcx('pdftextgrid') and (tblock[1] - tblock[0] > 0.25 * H or any(tblock[0] - 2 < t['bbox'][1] < tblock[1] for t in tables_all)):
        tblock = None
    if gut is None and tcols:
        ttabs, tused = [], set()
        for a, b in tcols:
            tt, tu = find_aligned_tables([s for s in outer if s['bbox'][0] >= a - 6 and s['bbox'][2] <= b + 6], W, H, body_size)
            ttabs += tt
            tused |= tu
        tt, tu = find_aligned_tables([s for s in outer if not any(s['bbox'][0] >= a - 6 and s['bbox'][2] <= b + 6 for a, b in tcols)], W, H, body_size)
        ttabs += tt
        tused |= tu
    elif gut is None:
        ttabs, tused = find_aligned_tables(outer, W, H, body_size)
    else:
        ttabs, tused = [], set()
        gx, gy0, gy1 = gut[:3]
        lft = [s for s in outer if s['bbox'][2] <= gx]
        rgt = [s for s in outer if s['bbox'][0] >= gx]
        if tblock:
            lft, rgt, outer = ([s for s in v if not tblock[0] < (s['bbox'][1] + s['bbox'][3]) / 2 < tblock[1]] for v in (lft, rgt, outer))
        band = {id(s) for s in lft + rgt if s['bbox'][3] > gy0 and s['bbox'][1] < gy1}
        for part in ([s for s in lft if id(s) in band], [s for s in rgt if id(s) in band], [s for s in outer if id(s) not in band]):
            tt, tu = find_aligned_tables(part, W, H, body_size)
            ttabs += tt
            tused |= tu
    for b in boxes:
        bs = [s for s in free_segs if id(s) in in_box and frac_inside(s['bbox'], b['bbox']) >= 0.85 and id(s) not in tused]
        if len(bs) >= 6:
            tt, tu = find_aligned_tables(bs, W, H, body_size)
            ttabs += tt
            tused |= tu
    if _hcx('pdftextgrid'):
        bids = {id(s) for b in boxes if b['bbox'][3] - b['bbox'][1] <= 5 * body_size for s in free_segs if frac_inside(s['bbox'], b['bbox']) >= 0.85}
        cand = [s for s in free_segs if id(s) not in in_box or id(s) in bids]
        gtabs, _ = textgrid.find_tables(cand, W, H, body_size, objs, edges_h, make_seg, _line, art=art, edges_v=edges_v)
        gtabs, keep = textgrid.referee(gtabs, [t for t in ttabs if 'eq' not in t])
        kid = {id(t) for t in keep}
        gone = [t for t in ttabs if 'eq' not in t and id(t) not in kid]
        if gtabs:
            gids = set().union(*(t['_ids'] for t in gtabs))
            tused = (tused - {id(s) for t in gone for s in t.get('_oids', ())}) | gids
            ttabs = [t for t in ttabs if not any(t is g for g in gone)] + gtabs
            boxes = [b for b in boxes if not any(contains(t['bbox'], b['bbox'], 6) for t in gtabs)]
    boxes_gone = []
    for hb in hdr_rows:
        hw = hb[2] - hb[0]
        hs = [s for s in free_segs if id(s) not in tused and frac_inside(s['bbox'], hb) >= 0.85]
        below = [s for s in free_segs if id(s) not in tused and s['bbox'][1] >= hb[3] - 1
                 and s['bbox'][0] >= hb[0] - 0.02 * hw and s['bbox'][2] <= hb[2] + 0.02 * hw]
        if not hs or len(below) < 4:
            continue
        tt, tu = find_aligned_tables(below, W, H, body_size, anchored=True)
        tt = [t for t in tt if 'eq' not in t]
        for t in tt:
            if 0 <= t['bbox'][1] - hb[3] <= 4 * body_size and t['nrows'] >= 3 and t['ncols'] >= 2:
                hrow = {'segs': sorted(hs, key=lambda x: (x['bbox'][1], x['bbox'][0])), 'bbox': union_all(x['bbox'] for x in hs)}
                t2 = build_text_table([hrow] + t['_run'], t['_bounds'], 'aligned')
                if _hcx('pdfgrid'):
                    join_wrapped(t2, body_size)
                mark_header(t2)
                ttabs = [x for x in ttabs if x is not t]
                ttabs.append(t2)
                tused |= tu | {id(s) for s in hs}
                boxes_gone.append(t2['bbox'])
                break
    for hb in hdr_rows:
        if any(contains(g, hb, 2) for g in boxes_gone) or len(getattr(hb, 'cols', ())) < 2:
            continue
        cols = list(hb.cols)
        hw = hb[2] - hb[0]
        hfig = [f for f in figs if not f.get('raster') and contains(hb, f['bbox'], 2) and area(f['bbox']) >= 0.8 * area(hb)]
        pool = free_segs + [x for f in hfig for x in f.get('alt_segs', [])]
        hs = [s for s in pool if id(s) not in tused and frac_inside(s['bbox'], hb) >= 0.85]
        if not hs or any(not any(frac_inside(s['bbox'], (a - 1, hb[1], b + 1, hb[3])) >= 0.85 for s in hs) for a, b in cols):
            continue
        cand = sorted((s for s in free_segs if id(s) not in tused and s['bbox'][1] >= hb[3] - 1
                       and s['bbox'][0] >= hb[0] - 0.02 * hw and s['bbox'][2] <= hb[2] + 0.02 * hw),
                      key=lambda s: s['bbox'][1])
        rules = [e['top'] for e in edges_h if abs(e['x0'] - hb[0]) <= 0.03 * hw + 2 and abs(e['x1'] - hb[2]) <= 0.03 * hw + 2
                 and hb[3] + 1 < e['top'] <= hb[3] + 8 * body_size]
        if not rules:
            continue
        rl = min(rules)
        body = [s for s in cand if s['bbox'][3] <= rl + 1]
        if any(s['bbox'][1] < rl < s['bbox'][3] - 1 for s in cand):
            continue
        bot = max((s['bbox'][3] for s in body), default=hb[3])
        if len(body) < len(cols) or rl - bot > 1.5 * body_size or body[0]['bbox'][1] - hb[3] > 1.5 * body_size:
            continue
        def colof(s):
            m = [i for i, (a, b) in enumerate(cols) if s['bbox'][0] >= a - 0.5 * s['size'] and s['bbox'][2] <= b + 0.5 * s['size']]
            return m[0] if len(m) == 1 else None
        cs = [colof(s) for s in body]
        if None in cs or set(cs) != set(range(len(cols))):
            continue
        hrow = {'segs': sorted(hs, key=lambda x: (x['bbox'][1], x['bbox'][0])), 'bbox': union_all(x['bbox'] for x in hs)}
        brow = {'segs': sorted(body, key=lambda x: (x['bbox'][1], x['bbox'][0])), 'bbox': union_all(x['bbox'] for x in body)}
        t2 = build_text_table([hrow, brow], cols, 'aligned', row_bands=[(hb[1], hb[3]), (hb[3], bot)])
        mark_header(t2)
        ttabs.append(t2)
        tused |= {id(s) for s in hs} | {id(s) for s in body}
        boxes_gone.append(t2['bbox'])
        figs = [f for f in figs if f not in hfig]
    boxes = [b for b in boxes if not any(contains(g, b['bbox'], 2) for g in boxes_gone)]
    free_segs = [s for s in free_segs if id(s) not in tused]
    if _hcx('pdfheadless') and free_segs and gut is None:
        ty = min([t['bbox'][1] for t in tables_all + btabs + ttabs], default=H)
        up = [r for r in _seg_rows([s for s in free_segs if s['bbox'][3] <= ty and 'note' not in s])]
        for r, r2 in zip(up, split_aligned(up, make_seg)):
            have = {id(s) for s in r2['segs']}
            for s in r['segs']:
                if id(s) not in have:
                    s['parts'] = [{k: v for k, v in p.items() if k != '_chars'} for p in r2['segs'] if p['bbox'][0] >= s['bbox'][0] - 0.1 and p['bbox'][2] <= s['bbox'][2] + 0.1]
    all_tables = merge_continuations(tables_all + btabs + ttabs, free_segs)
    for t in all_tables:
        for k in ('_run', '_bounds', '_oids', '_ids', '_score', '_holes', '_seen', '_cuts', '_segs'):
            t.pop(k, None)
    for f in figs:
        if f.get('background') or f['raster']:
            continue
        fb = expand(f['bbox'], 1.5)
        mine = [x for x in rsegs if frac_inside(x['bbox'], fb) >= 0.7]
        if mine:
            f.setdefault('alt_segs', [])
            f['alt_segs'] = list(f['alt_segs']) + mine
            rsegs = [x for x in rsegs if not any(x is m for m in mine)]
    for f in figs:
        f['alt'] = [{'text': s['text'], 'bbox': s['bbox']} for s in order_figure_text(f.pop('alt_segs', []))]
    for s in free_segs + rsegs:
        s.pop('_chars', None)
    out = {
        'pno': pno, 'w': W, 'h': H,
        'segs': free_segs + rsegs,
        'tables': all_tables,
        'boxes': [{'bbox': b['bbox'], 'src': b['src']} for b in boxes],
        'figures': figs,
        'body_size': body_size,
        'tick_stats': [{'size': s['size'], 'nchar': s['nchar'], 'weight': s.get('weight', 400), 'color': s.get('color')}
                       for s in tick_segs],
        'nchars': sum(1 for c in allc if c['text'].strip()),
        'text_layer': ''.join(c['text'] for c in allc if c['text'].strip()),
    }
    if gut is None and tcols:
        out['textcols'] = tcols
    if gut is not None:
        out['gutter'] = gut
        if tblock:
            out['titleblock'] = tblock
    return out
fastpath.install_extract(__import__('sys').modules[__name__])
from . import rsfast as _rsfast; _rsfast.install(__import__('sys').modules[__name__])


def _rsx_same(a, b, path=""):
    import math
    if isinstance(a, str) and isinstance(b, str):
        return a == b or "str %s: %r vs %r" % (path, a[:60], b[:60])
    if type(a) is not type(b):
        return "type %s: %s vs %s (%r vs %r)" % (path, type(a).__name__, type(b).__name__, str(a)[:40], str(b)[:40])
    if isinstance(a, dict):
        if list(a) != list(b):
            return "keys %s: %s vs %s" % (path, list(a)[:14], list(b)[:14])
        for k in a:
            r = _rsx_same(a[k], b[k], path + "/" + str(k))
            if r is not True:
                return r
        return True
    if isinstance(a, (list, tuple)):
        if len(a) != len(b):
            return "len %s: %d vs %d" % (path, len(a), len(b))
        for i, (x, y) in enumerate(zip(a, b)):
            r = _rsx_same(x, y, path + "[%d]" % i)
            if r is not True:
                return r
        return True
    if isinstance(a, float):
        return (a == b and math.copysign(1, a) == math.copysign(1, b)) or (a != a and b != b) or "float %s: %r vs %r" % (path, a, b)
    return a == b or "val %s: %r vs %r" % (path, a, b)


def _rsx_gray(pg):
    def gray(dpi):
        try:
            import numpy as np
            a = np.asarray(fastpath.gray_image(pg, dpi))
            if a.ndim != 2 or a.dtype != np.uint8:
                return None
            a = np.ascontiguousarray(a)
            return (int(a.shape[0]), int(a.shape[1]), int(a.ctypes.data), a)
        except Exception:  # noqa: BLE001
            return None
    return gray


_RSX_FLAGS = ('pdfcards', 'pdfmarkcol', 'pdfmarkdec', 'pdfvecbullet', 'pdfwraprow', 'pdfvecbullet2', 'pdfrunin', 'pdffnote', 'pdfgutter', 'pdfbandtab', 'pdfgrid', 'pdfruletop', 'pdftabtail', 'pdfstemv', 'pdfwordgap', 'pdfbandcell', 'pdfheadband', 'pdfheadless', 'pdfsidecol', 'pdfdotwrap', 'pdfeqtable', 'pdfbasebox', 'pdfgrouprows', 'pdftextgrid', 'pdfscripts', 'pdfrange', 'pdftocform', 'pdfshadow', 'pdfrowsplit', 'pdffigrow')


def _rsx(pg, pno):
    from ... import _nat
    rs = _nat.rs
    if rs is None or not _nat.rs_on("pdf_extract") or not hasattr(rs, "pdf_extract_page"):
        return None
    try:
        pg2 = pg.dedupe_chars(tolerance=1)
    except Exception:  # noqa: BLE001
        pg2 = pg
    try:
        from . import geom as _g
        from . import textlines as _tl
        W, H = float(pg.width), float(pg.height)
        chars = pg2.chars
        fw = page_font_weights(pg2)
        objs = collect_graphics(pg2)
        imgs = list(getattr(pg2, 'images', None) or [])
        flags = {'pdfstrayspace': bool(_tl._stray_on()), 'pdfcidbullet': bool(_tl._cidb_on()), 'pdfgluemark': bool(_g._GLUE), 'pdfradical': bool(_tl._rad_on())}
        flagsx = {k: bool(_hcx(k)) for k in _RSX_FLAGS}
        return rs.pdf_extract_page(chars, objs, imgs, W, H, fw, pno, flags, flagsx, _g.BULLET_CHARS, bool(_g._JAMO), _g.LIST_RE.pattern,
                                   _rsx_gray(pg2), lambda i, masked=False: _flat_masked(imgs[i]) if masked else _blank_raster(imgs[i]), lambda i: _img_sig(imgs[i]))
    except Exception:  # noqa: BLE001
        return None


_RSX_STAT = {'rust': 0, 'none': 0}


def _extract_page(pg, pno):
    import os as _o
    chk = _o.environ.get("ATPARSER_RSX_CHECK")
    if chk:
        g = globals()
        ob, osg = g['_blank_raster'], g['_img_sig']
        mb, ms = {}, {}
        g['_blank_raster'] = lambda im: mb[id(im)] if id(im) in mb else mb.setdefault(id(im), ob(im))
        g['_img_sig'] = lambda im: ms[id(im)] if id(im) in ms else ms.setdefault(id(im), osg(im))
        try:
            r = _rsx(pg, pno)
            if r is None:
                _RSX_STAT['none'] += 1
                return _extract_page_py(pg, pno)
            _RSX_STAT['rust'] += 1
            ref = _extract_page_py(pg, pno)
        finally:
            g['_blank_raster'], g['_img_sig'] = ob, osg
        d = _rsx_same(r, ref, "page")
        if d is not True:
            with open(chk, "a") as f:
                f.write("%s p%s: %s\n" % (getattr(getattr(pg, 'pdf', None), 'path', '?'), pno, d))
            return ref
        return r
    r = _rsx(pg, pno)
    if r is None:
        _RSX_STAT['none'] += 1
        return _extract_page_py(pg, pno)
    _RSX_STAT['rust'] += 1
    return r


_extract_page_prev = _extract_page


def _rs_extract_page(pg, pno):
    pdf = pg.pdf
    if pdf._sticky:
        return None
    from . import geom as _g
    from . import textlines as _tl
    try:
        flags = {'pdfstrayspace': bool(_tl._stray_on()), 'pdfcidbullet': bool(_tl._cidb_on()), 'pdfgluemark': bool(_g._GLUE), 'pdfradical': bool(_tl._rad_on())}
        flagsx = {k: bool(_hcx(k)) for k in _RSX_FLAGS}
        return pdf.rd.extract(pg._i, flags, flagsx, _g.BULLET_CHARS, bool(_g._JAMO), _g.LIST_RE.pattern, _rs_gray(pg), _dct_blank)
    except Exception:  # noqa: BLE001
        return None


def _rs_gray(pg):
    old = []

    def gray(dpi):
        try:
            r = fastpath.gray_raw(pg, dpi)
            if r is not None:
                return r
        except Exception:  # noqa: BLE001
            pass
        if not old:
            old.append(_rsx_gray(pg))
        return old[0](dpi)
    return gray


def _dct_blank(raw):
    import io
    from PIL import Image
    pim = Image.open(io.BytesIO(raw))
    pim.draft('RGB', (64, 64))
    ext = pim.convert('RGB').getextrema()
    return all(hi - lo <= 3 for lo, hi in ext)


def _extract_page(pg, pno):
    if getattr(pg, '_rsdoc_page', False):
        r = _rs_extract_page(pg, pno)
        if r is not None:
            return r
        pg = pg._pypage()
    if _hcx('pdfbasebox'):
        try:
            _level_boxes(pg)
        except (KeyError, TypeError, IndexError):
            pass
    return _extract_page_prev(pg, pno)
