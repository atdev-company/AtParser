"""Page layout: containers, reading order and text blocks."""
import re
from .geom import (area, union_all, contains, frac_inside, v_overlap, h_overlap, median, list_marker,
                   numbering_kind, CAPTION_RE, is_caption_text, CAPTION_MARK_RE, DOTS, dot_wrap)
from .textgrid import CAP_RE

_list_marker_geom = list_marker
_R168_G = '\u274d\u274f\u2750\u2752\u25a3\u25fd\u25fe'


def list_marker(text):
    mk = _list_marker_geom(text)
    if mk is None:
        t = text.lstrip()
        if t[:1] in _R168_G and t[1:].strip() and _hc163('pdflistglyph2'):
            return t[0]
    return mk


def _vgaps(units, x0, x1):
    ivs = sorted((u['bbox'][0], u['bbox'][2]) for u in units)
    gaps, cur = [], x0
    for a, b in ivs:
        if a > cur:
            gaps.append((cur, a))
        cur = max(cur, b)
    return [g for g in gaps if g[0] > x0 and g[1] < x1]


_BARE_NUM_RE = re.compile(r'^\d{1,4}$')


def _stack_blocks(units):
    segs = [u for u in units if u.get('kind') == 'seg']
    if len(segs) < 4:
        return None
    idx = {id(s): i for i, s in enumerate(segs)}
    parent = list(range(len(segs)))

    def find(a):
        while parent[a] != a:
            parent[a] = parent[parent[a]]
            a = parent[a]
        return a
    srt = sorted(segs, key=lambda s: s['bbox'][1])
    for i, a in enumerate(srt):
        for b in srt[i + 1:]:
            if b['bbox'][1] - a['bbox'][3] > 2 * (a['bbox'][3] - a['bbox'][1]):
                break
            h = max(1.0, min(a['bbox'][3] - a['bbox'][1], b['bbox'][3] - b['bbox'][1]))
            gap = b['bbox'][1] - a['bbox'][3]
            if list_marker(b['text']) is not None and gap > 0:
                continue
            if -0.3 * h <= gap <= 0.8 * h and h_overlap(a['bbox'], b['bbox']) > 0.3 * min(
                    a['bbox'][2] - a['bbox'][0], b['bbox'][2] - b['bbox'][0]):
                parent[find(idx[id(a)])] = find(idx[id(b)])
    groups = {}
    for s in segs:
        groups.setdefault(find(idx[id(s)]), []).append(s)
    if all(len(g) == 1 for g in groups.values()):
        return None
    out = [u for u in units if u.get('kind') != 'seg']
    for g in groups.values():
        g.sort(key=lambda s: (s['bbox'][1], s['bbox'][0]))
        out.append({'kind': 'blk', 'bbox': union_all(s['bbox'] for s in g), 'members': g, 'size': g[0].get('size', 10)})
    return out


def _number_column(units):
    nums = [u for u in units if u.get('kind') == 'seg' and _BARE_NUM_RE.match(u['text'].strip())]
    if len(nums) < 2:
        return False
    bb = union_all(u['bbox'] for u in units)
    nb = union_all(u['bbox'] for u in nums)
    if nb[2] - nb[0] >= 0.2 * (bb[2] - bb[0]) or nb[0] < bb[0] + 0.6 * (bb[2] - bb[0]):
        return False
    paired = sum(1 for u in nums if any(
        o is not u and o['bbox'][2] < nb[0] and v_overlap(o['bbox'], u['bbox']) > 0.5 * (u['bbox'][3] - u['bbox'][1])
        for o in units))
    return paired >= 0.9 * len(nums)


def _r174_wrap_keep(us, mh):
    segs = [u for u in us if u.get('kind') == 'seg']
    if not segs or len(segs) == len(us):
        return us
    szs = sorted(u.get('size', 10) for u in segs)
    body = szs[len(szs) // 2]
    adj = {}
    for a in segs:
        if a.get('size', 10) < 1.3 * body or list_marker(a['text']) is not None:
            continue
        for b in segs:
            if b is a or abs(b.get('size', 10) - a.get('size', 10)) > 0.8 or b['bbox'][1] <= a['bbox'][1]:
                continue
            h = max(1.0, min(a['bbox'][3] - a['bbox'][1], b['bbox'][3] - b['bbox'][1]))
            gap = b['bbox'][1] - a['bbox'][3]
            if -0.3 * h <= gap <= 0.8 * h and h_overlap(a['bbox'], b['bbox']) > 0.3 * min(
                    a['bbox'][2] - a['bbox'][0], b['bbox'][2] - b['bbox'][0]) and list_marker(b['text']) is None:
                adj[id(a)] = b
    if not adj:
        return us
    key = {}
    for t in us:
        th = t['bbox'][3] - t['bbox'][1]
        if t.get('kind') not in ('box', 'figure', 'table') or th <= 2.2 * mh:
            continue
        ty = t['bbox'][1]
        for a in segs:
            b = adj.get(id(a))
            if b is None or not (a['bbox'][1] <= ty < b['bbox'][1]):
                continue
            if h_overlap(t['bbox'], a['bbox']) > 0 or h_overlap(t['bbox'], b['bbox']) > 0:
                continue
            key[id(t)] = b['bbox'][1] + 0.01
    if not key:
        return us
    return sorted(us, key=lambda u: (key.get(id(u), u['bbox'][1]), u['bbox'][0]))


def _runs_on(a, b, right):
    ab, bb = a['bbox'], b['bbox']
    h = max(1.0, min(ab[3] - ab[1], bb[3] - bb[1]))
    if abs(a['size'] - b['size']) > 0.5 or abs(a.get('weight', 400) - b.get('weight', 400)) >= 150 or not -0.5 * h <= bb[1] - ab[3] <= 1.2 * h:
        return False
    ma, mb = list_marker(a['text']), list_marker(b['text'])
    if mb is not None:
        return ma is not None and abs(ab[0] - bb[0]) <= 2
    ends = SENT_CLOSE_RE.search(a['text']) and ab[2] < right - 1.5 * a['size']
    return bb[1] - ab[3] <= 0.5 * h and not ends and (abs(ab[0] - bb[0]) <= 2 or ma is not None and 0 < bb[0] - ab[0] <= 4 * a['size'])


def _side_figures(us, mh):
    segs = [u for u in us if u.get('kind') == 'seg']
    if len(segs) < 3 or len(segs) == len(us):
        return us
    key = {}
    for t in us:
        tb = t['bbox']
        if t.get('kind') not in ('figure', 'table') or tb[3] - tb[1] <= 2.2 * mh:
            continue
        for left in (True, False):
            col = [s for s in segs if v_overlap(s['bbox'], tb) > 0.5 * (s['bbox'][3] - s['bbox'][1])
                   and (s['bbox'][2] <= tb[0] + 1 if left else s['bbox'][0] >= tb[2] - 1)]
            if len(col) < 3:
                continue
            x0 = sorted(s['bbox'][0] for s in col)[len(col) // 2]
            if sum(1 for s in col if abs(s['bbox'][0] - x0) <= 2.5 * s.get('size', 10)) < 3:
                continue
            y = max(s['bbox'][1] for s in col) + 0.01 if left else min(s['bbox'][1] for s in col) - 0.02
            if left:
                last, right = max(col, key=lambda s: s['bbox'][1]), max(s['bbox'][2] for s in col)
                for s in sorted((s for s in segs if s['bbox'][1] > last['bbox'][1] and h_overlap(s['bbox'], last['bbox']) > 0), key=lambda s: s['bbox'][1]):
                    if s['bbox'][1] < last['bbox'][1] + 0.5 * mh:
                        continue
                    if not _runs_on(last, s, right):
                        break
                    last, right = s, max(right, s['bbox'][2])
                    y = max(y, s['bbox'][1] + 0.01)
            key[id(t)] = y
            for s in segs:
                b = s['bbox']
                if is_caption_text(s['text']) and b[0] >= tb[0] - 6 and b[2] <= tb[2] + 6 and -2 <= b[1] - tb[3] <= 2.5 * (b[3] - b[1]):
                    if left:
                        low = [c['bbox'][1] for c in segs if c['bbox'][2] <= tb[0] + 1 and abs(c['bbox'][0] - x0) <= 2.5 * c.get('size', 10) and v_overlap(c['bbox'], b) > 0]
                        key[id(t)] = y = max([y] + [v + 0.01 for v in low])
                    key[id(s)] = y + 0.005
            break
    if not key:
        return us
    return sorted(us, key=lambda u: (key.get(id(u), u['bbox'][1]), u['bbox'][0]))


def _rows_order(units, _blk=True):
    if _blk and not _number_column(units):
        blks = _stack_blocks(units)
        if blks and any(b.get('kind') == 'blk' and any(
                o is not b and o.get('kind') == 'blk' and v_overlap(o['bbox'], b['bbox']) > 0 and
                h_overlap(o['bbox'], b['bbox']) <= 0
                for o in blks) for b in blks):
            res = []
            for u in _rows_order(blks, False):
                res.extend(u['members'] if u.get('kind') == 'blk' else [u])
            return res
    hs = [u['bbox'][3] - u['bbox'][1] for u in units]
    mh = median([h for h in hs if h > 0], 10.0)
    us = sorted(units, key=lambda u: (u['bbox'][1], u['bbox'][0]))
    if _hc163('pdfwrapstack'):
        us = _r174_wrap_keep(us, mh)
    if _hc163('pdfsidefig'):
        us = _side_figures(us, mh)
    rows = []
    for u in us:
        h = u['bbox'][3] - u['bbox'][1]
        tall = h > 2.2 * mh
        if rows and not tall and not rows[-1]['tall']:
            r = rows[-1]
            ref = r['units'][-1]['bbox']
            hh = min(h, ref[3] - ref[1])
            if v_overlap(ref, u['bbox']) > 0.5 * hh and all(h_overlap(x['bbox'], u['bbox']) <= 0 for x in r['units']):
                r['units'].append(u)
                continue
        if rows and not tall and rows[-1]['tall'] and (u.get('kind') == 'figure' or (
                u.get('kind') == 'seg' and all(x.get('kind') == 'box' for x in rows[-1]['units'])
                and (u['bbox'][2] - u['bbox'][0]) <= 0.5 * (rows[-1]['units'][0]['bbox'][2] - rows[-1]['units'][0]['bbox'][0]))):
            r = rows[-1]
            tb = union_all(x['bbox'] for x in r['units'])
            if (u['bbox'][1] >= tb[1] - 0.5 and u['bbox'][3] <= tb[3] + 0.5 * h and u['bbox'][2] <= tb[0] + 0.1
                    and all(h_overlap(x['bbox'], u['bbox']) <= 0 for x in r['units'])):
                r['units'].append(u)
                continue
        if rows and tall and u.get('kind') in ('figure', 'table', 'box'):
            r = rows[-1]
            if r['tall']:
                ref = r['units'][-1]['bbox']
                hh = min(h, ref[3] - ref[1])
                if v_overlap(ref, u['bbox']) > 0.8 * hh and all(h_overlap(x['bbox'], u['bbox']) <= 0 for x in r['units']):
                    r['units'].append(u)
                    continue
            elif u.get('kind') == 'figure' and all(
                    x.get('kind') == 'box' and v_overlap(x['bbox'], u['bbox']) > 0.6 * (x['bbox'][3] - x['bbox'][1]) and
                    h_overlap(x['bbox'], u['bbox']) <= 0 for x in r['units']):
                r['units'].append(u)
                continue
        rows.append({'units': [u], 'tall': tall})
    out = []
    for r in rows:
        out.extend(sorted(r['units'], key=lambda u: u['bbox'][0]))
    return out


def _tall_box_side(left, right, bb):
    H = bb[3] - bb[1]
    for one, oth in ((left, right), (right, left)):
        if len(one) == 1 and len(oth) >= 2 and one[0].get('kind') == 'box' and (one[0]['bbox'][3] - one[0]['bbox'][1]) >= max(0.6 * H, 120.0):
            return True
    return False


def _col_split(units, bb, W, sz):
    gaps = [g for g in _vgaps(units, bb[0], bb[2]) if g[1] - g[0] >= max(6.0, 0.7 * sz)]
    best = None
    for g in sorted(gaps, key=lambda g: -(g[1] - g[0])):
        left = [u for u in units if u['bbox'][2] <= g[0] + 0.1]
        right = [u for u in units if u['bbox'][0] >= g[1] - 0.1]
        if len(left) < 2 or len(right) < 2:
            if not (_hc163('pdfboxcol') and _tall_box_side(left, right, bb)):
                continue
        lb, rb = union_all(u['bbox'] for u in left), union_all(u['bbox'] for u in right)
        lw, rw = lb[2] - lb[0], rb[2] - rb[0]
        if _hc163('pdfcolover') and v_overlap(lb, rb) < 0.3 * min(lb[3] - lb[1], rb[3] - rb[1]):
            continue
        H = bb[3] - bb[1]
        short_side = (lb[3] - lb[1]) < 0.25 * H or (rb[3] - rb[1]) < 0.25 * H
        if short_side and not (min(len(left), len(right)) >= 3 and g[1] - g[0] >= 1.2 * sz):
            continue
        lists = _hc163('pdfcollist') and all(sum(1 for u in side if u.get('kind') == 'seg' and list_marker(u['text']) is not None) >= 2 for side in (left, right))
        for nar, oth, nw in ((left, right, lw),):
            if nw < 0.35 * W and not lists:
                aligned = sum(1 for u in nar if any(v_overlap(u['bbox'], r['bbox']) > 0.5 * (u['bbox'][3] - u['bbox'][1]) for r in oth))
                if aligned >= 0.7 * len(nar) and len(nar) >= 2 and all(u.get('kind') != 'table' for u in nar):
                    break
        else:
            nar = None
        if nar is not None:
            continue
        nums = [u for u in right if u.get('kind') == 'seg' and _BARE_NUM_RE.match(u['text'].strip())]
        if len(nums) >= 2 and len(nums) >= 0.8 * len(right):
            nb = union_all(u['bbox'] for u in nums)
            paired = sum(1 for u in nums if any(
                v_overlap(u['bbox'], l['bbox']) > 0.5 * (u['bbox'][3] - u['bbox'][1]) for l in left))
            if nb[2] - nb[0] < 0.2 * W and paired >= 0.9 * len(nums):
                continue
        best = (left, right)
        break
    return best


def _text_column(side, pw):
    segs = [u for u in side if u.get('kind') == 'seg']
    if len(segs) < 8:
        return False
    sb = union_all(u['bbox'] for u in side)
    if sb[2] - sb[0] < 0.25 * pw:
        return False
    ws = sorted(u['bbox'][2] - u['bbox'][0] for u in segs)
    med = ws[len(ws) // 2] / pw
    dense = sum(u['bbox'][3] - u['bbox'][1] for u in segs) >= 0.6 * (sb[3] - sb[1])
    return med >= 0.25 or (med >= 0.18 and dense)


def _hsplit(units, sz):
    if len(units) < 6:
        return None
    ys = sorted(set(round(u['bbox'][3], 1) for u in units))
    best = None
    for y in ys:
        top = [u for u in units if u['bbox'][3] <= y + 0.1]
        bot = [u for u in units if u['bbox'][3] > y + 0.1]
        if not top or not bot or any(u['bbox'][1] < y - 0.1 for u in bot):
            continue
        for part in (top, bot):
            if len(part) < 0.6 * len(units) or (best and len(part) <= len(best[2])):
                continue
            pb = union_all(u['bbox'] for u in part)
            pw = pb[2] - pb[0]
            cs = _col_split(part, pb, pw, sz) if pw > 0 else None
            if cs and all(_text_column(side, pw) for side in cs):
                best = (top, bot, part)
    return best[:2] if best else None


def _fallback(units, sz, depth):
    if _hc163('pdfhsplit'):
        hs = _hsplit(units, sz)
        if hs:
            return order_units(hs[0], depth + 1) + order_units(hs[1], depth + 1)
    return _rows_order(units)


def order_units(units, depth=0):
    if len(units) <= 1 or depth > 40:
        return list(units)
    bb = union_all(u['bbox'] for u in units)
    W = bb[2] - bb[0]
    if W <= 0:
        return _rows_order(units)
    sz = median([u.get('size', 10) for u in units if u.get('size')], 10)
    best = _col_split(units, bb, W, sz)
    if best:
        return order_units(best[0], depth + 1) + order_units(best[1], depth + 1)
    span = [u for u in units if (u['bbox'][2] - u['bbox'][0]) >= 0.55 * W]
    if span and len(span) < len(units):
        sid0 = {id(u) for u in span}
        for u in units:
            if id(u) in sid0:
                continue
            if any(v_overlap(u['bbox'], s['bbox']) > 0.3 * min(u['bbox'][3] - u['bbox'][1], s['bbox'][3] - s['bbox'][1])
                   for s in span):
                return _fallback(units, sz, depth)
        us = sorted(units, key=lambda u: u['bbox'][1])
        out, grp = [], []
        spans_sorted = sorted(span, key=lambda u: u['bbox'][1])
        sid = {id(u) for u in span}
        cuts = [u['bbox'][1] for u in spans_sorted]
        buckets = {}
        for u in us:
            if id(u) in sid:
                continue
            cy = (u['bbox'][1] + u['bbox'][3]) / 2
            k = sum(1 for c in cuts if c <= cy)
            buckets.setdefault(k, []).append(u)
        for k in range(len(spans_sorted) + 1):
            grp = buckets.get(k, [])
            if grp:
                if len(grp) == len(units):
                    return _fallback(units, sz, depth)
                out.extend(order_units(grp, depth + 1))
            if k < len(spans_sorted):
                out.append(spans_sorted[k])
        return out
    return _fallback(units, sz, depth)


_ENCLOSED_RE = re.compile(r'^\s*[\[<【〈《].{1,80}[\]>】〉》]\s*$')
_SEQ = '가나다라마바사아자차카타파하'
_NOTE_RE = re.compile(r'^\s*([<\[【〈《「『]|\S{1,3}\))')
_BRACKET_LABEL_RE = re.compile(r'^\s*\[[^\]\s]{1,10}\]')


KV_LINE_RE = re.compile(r'^\s*[^\W\d_][^\s:：\d.]{0,14}(?: [^\s:：\d.]{1,14}){0,2} ?[:：] +\S')
SENT_CLOSE_RE = re.compile(r'[.。?!:]\s*$')


def _seq_item(mk, hist, x0):
    if not mk or len(mk) != 2:
        return False
    order = _SEQ if mk[0] in _SEQ else ('abcdefghijklmnopqrstuvwxyz' if mk[0].lower() in 'abcdefghijklmnopqrstuvwxyz' else '')
    if not order:
        return False
    k = order.find(mk[0].lower() if order[0] == 'a' else mk[0])
    if k <= 0:
        return False
    for t in reversed(hist):
        m2 = list_marker(t['text'])
        if m2 and len(m2) == 2 and m2[1] in '.)' and not m2[0].isdigit():
            c = m2[0].lower() if order[0] == 'a' else m2[0]
            return m2[1] == mk[1] and order.find(c) == k - 1 and abs(t['bbox'][0] - x0) < 0.5 * t['size']
    return False


_HC163 = {}


def _hc163(name='pdflistwrap'):
    if name not in _HC163:
        try:
            from ... import structure as _st
            _HC163[name] = bool(_st.hconv({}, name))
        except Exception:  # noqa: BLE001
            _HC163[name] = False
    return _HC163[name]


_LOW_WORD_RE = re.compile(r"[a-z\u00df-\u00f6\u00f8-\u00ff]+(?:['\u2019-][a-z]+)*(?:[ ,.;:)!?]|$)")
_WORDS_RE = re.compile(r'[^\W\d_]{2,}')


def _reads_on(prev, s, right, bfirst):
    a, b = prev['text'].rstrip(), s['text'].lstrip()
    if not a or not b or not (a[-1].isalpha() or a[-1] in ',&)' or a[-1] in '-\u00ad' and a[-2:-1].isalpha()):
        return False
    pb, sb = prev['bbox'], s['bbox']
    size = max(prev['size'], s['size'])
    dsz, dw = abs(prev['size'] - s['size']), abs(prev.get('weight', 400) - s.get('weight', 400))
    if abs(sb[0] - pb[0]) > 4 * size:
        return False
    wide = pb[2] - pb[0]
    quote = b[0] in '\u2018\u201c' and b[1:2].isalpha() and a[-1].islower()
    if quote or _LOW_WORD_RE.match(b):
        if len(_WORDS_RE.findall(a)) < 4 or dsz > 0.8 or wide < 0.55 * (right - pb[0]):
            return False
        cw = (sb[2] - sb[0]) / max(1, len(s['text']))
        return dsz <= 0.5 and dw < 150 and not quote or pb[2] + len(b.split()[0]) * cw + 0.3 * size >= right
    if '\uac00' <= b[0] <= '\ud7a3' and a[-1] != ')' and ('\uac00' <= a[-1] <= '\ud7a3' or a[-1] == ',') and pb[2] >= right - 0.6 * size and wide >= 15 * size:
        item = bfirst is not None and list_marker(bfirst['text']) is not None
        return dsz <= 0.8 or dsz <= 2.5 and item and (sb[0] > pb[0] + 0.5 * size if bfirst is prev else abs(sb[0] - pb[0]) <= 0.3 * size)
    return False


def _left_of_item(s, bfirst, hist, size):
    if bfirst is None or list_marker(bfirst['text']) is None or s['bbox'][0] >= bfirst['bbox'][0] - 0.5 * size:
        return False
    x, seen = bfirst['bbox'][0], False
    for a, b in zip(hist, hist[1:]):
        if list_marker(a['text']) is not None and abs(a['bbox'][0] - x) <= 1.5 and list_marker(b['text']) is None and 0 < b['bbox'][1] - a['bbox'][1] <= 2.2 * size:
            if b['bbox'][0] < x - 0.5 * size and _LOW_WORD_RE.match(b['text'].lstrip()):
                return False
            seen = seen or x + 0.5 * size < b['bbox'][0] <= x + 4 * size
    return seen


_ROMAN_SEQ = ['(i)', '(ii)', '(iii)', '(iv)', '(v)', '(vi)', '(vii)', '(viii)', '(ix)', '(x)']


_SENT_STOP_RE = re.compile(r'[.。!?！？:：;…][)\]"”’»」』]*$')


def _over_column(prev, s, right, hist, bfirst):
    pb, sb = prev['bbox'], s['bbox']
    size = max(prev['size'], s['size'])
    a, b = prev['text'].rstrip(), s['text'].lstrip()
    if not a or not b or sb[0] < pb[2] - 1 or sb[1] > pb[1] - 1.5 * size or abs(prev['size'] - s['size']) > 0.3 or abs(prev.get('weight', 400) - s.get('weight', 400)) >= 150 \
            or prev.get('rotated') or s.get('rotated') or 'note' in prev or 'note' in s:
        return False
    if _SENT_STOP_RE.search(a) or len(a.replace(' ', '')) < (25 if ord(a[-1]) < 0x1100 else 12) or pb[2] < right - max(1.5 * size, 0.12 * (right - pb[0])):
        return False
    if list_marker(b) is not None or numbering_kind(b) in ('part', 'chapter', 'section', 'subsec', 'article') or is_caption_text(a) or is_caption_text(b) or (bfirst is not None and is_caption_text(bfirst['text'])):
        return False
    if bfirst is None or bfirst is prev:
        w = [x for x in a.split() if x[:1].isalpha() and len(x) >= 4]
        if list_marker(a) is not None or numbering_kind(a) or w and sum(1 for x in w if x[0].isupper()) >= 0.7 * len(w):
            return False
    if b[0].islower() or a[-1] in ',-\u2010\uff0c\u3001':
        return True
    return len(hist) >= 2 and bfirst is not None and bfirst is not prev and (b[0].isalnum() or ord(b[0]) >= 0x1100)


def _new_block(prev, s, right, gap_med, hist=(), bfirst=None):
    pb, sb = prev['bbox'], s['bbox']
    h = max(1.0, min(pb[3] - pb[1], sb[3] - sb[1]))
    size = max(prev['size'], s['size'])
    if v_overlap(pb, sb) > 0.5 * h:
        return sb[0] < pb[0] or sb[0] - pb[2] > 3.0 * size
    if prev.get('_row') or s.get('_row'):
        return True
    if sb[1] < pb[1]:
        return not (_hc163('pdfcoljoin') and _over_column(prev, s, right, hist, bfirst))
    gap = sb[1] - pb[3]
    if (s['text'].strip().isdigit() and len(s['text'].strip()) == 4 and _hc163('pdftitlenum') and gap <= 0.9 * size and abs(prev['size'] - s['size']) <= 0.5 and abs(prev.get('weight', 400) - s.get('weight', 400)) < 150
            and pb[2] - pb[0] >= max(6 * size, 0.8 * (right - pb[0])) and (abs(sb[0] - pb[0]) <= 3 or abs(sb[0] + sb[2] - pb[0] - pb[2]) <= 6) and prev['text'].rstrip()[-1:] not in '.!?:;' and any(c.isalpha() for c in prev['text'])):
        return False
    if gap_med is not None:
        if gap > gap_med + max(1.5, 0.2 * h) or gap > 2.5 * h:
            return True
    elif gap > max(0.9 * h, 0.7 * size):
        return True
    if h_overlap(pb, sb) <= 0:
        return True
    mk = list_marker(s['text'])
    if mk is not None and s['text'].lstrip()[:1] in DOTS and pb[2] + min(4.5, 0.6 * len(s['text'].split()[0])) * size >= right \
            and dot_wrap((bfirst or prev)['text'], prev['text'], s['text']):
        mk = None
    if mk is not None and '\u2461' <= mk[0] <= '\u2473' and pb[2] + min(4.5, 0.9 * len(s['text'].split()[0])) * size >= right and chr(ord(mk[0]) - 1) in prev['text'].strip()[1:] and _hc163('pdfinlinenum'):
        mk = None
    if mk is not None and mk in _ROMAN_SEQ[1:] and pb[2] + min(4.5, 0.6 * len(s['text'].split()[0])) * size >= right and _hc163('pdfromanpar'):
        want = _ROMAN_SEQ[_ROMAN_SEQ.index(mk) - 1]
        for o in reversed(hist):
            if want in o['text']:
                if not o['text'].lstrip().startswith(want):
                    mk = None
                break
            if o is bfirst:
                break
    if mk is not None:
        letter = len(mk) == 2 and mk[1] in '.)' and not mk[0].isdigit()
        pt = prev['text'].rstrip()
        outdent = _hc163('pdfroman') and sb[0] < pb[0] - 0.5 * size
        subitem = (letter and _hc163('pdfletterinit') and mk[0] in '가a' and sb[0] > pb[0] + 0.5 * size)
        if outdent or subitem or not (letter and pb[2] >= right - 1.5 * size and pt and pt[-1].isalpha() and not _seq_item(mk, hist, sb[0])):
            return True
    if KV_LINE_RE.match(s['text']) and KV_LINE_RE.match((bfirst or prev)['text']) and _hc163('pdfkvline'):
        t0 = s['text'].split()[0]
        room = pb[2] + len(t0) * (sb[2] - sb[0]) / max(1, len(s['text'])) + 0.3 * size < right
        if room or (KV_LINE_RE.match(prev['text']) and not t0[:1].islower()) or (SENT_CLOSE_RE.search(prev['text']) and sb[0] > pb[0] + 0.5 * size):
            return True
    if _BRACKET_LABEL_RE.match(s['text']) and pb[2] < right - 1.5 * size:
        return True
    if _ENCLOSED_RE.match(prev['text']):
        return True
    if numbering_kind(s['text']) in ('part', 'chapter', 'section', 'subsec', 'article'):
        return True
    if _hc163('pdfreadon'):
        if _reads_on(prev, s, right, bfirst):
            return False
        if _left_of_item(s, bfirst, hist, size):
            return True
    dsz = abs(prev['size'] - s['size'])
    if dsz > 0.8:
        jitter = (dsz <= 0.12 * size and abs(prev.get('weight', 400) - s.get('weight', 400)) < 150
                  and max(prev.get('size_mix', 0), s.get('size_mix', 0)) >= 0.1
                  and numbering_kind(prev['text']) not in ('part', 'chapter', 'section', 'subsec', 'article'))
        if not jitter:
            return True
    pw, sw = prev.get('weight', 400), s.get('weight', 400)
    if abs(pw - sw) >= 150 and (pw > sw or len(prev['text']) < 40):
        if not (_hc163() and bfirst is prev and list_marker(prev['text']) is not None
                and sb[0] - pb[0] > 0.5 * size and sb[0] - pb[0] < 4 * size and abs(prev['size'] - s['size']) <= 0.8
                and pb[2] >= right - 1.5 * size and list_marker(s['text']) is None):
            return True
    if pb[2] < right - 1.5 * size and not prev['text'].endswith(('-', ',')):
        toks = s['text'].split()
        cw = (sb[2] - sb[0]) / max(1, len(s['text']))
        need = (len(toks[0]) if toks else 1) * cw + 0.3 * size
        hang = (bfirst is not None and bfirst is not prev and list_marker(bfirst['text']) is not None
                and 0.5 * size < pb[0] - bfirst['bbox'][0] < 4 * size and abs(sb[0] - pb[0]) < 0.15 * size
                and not _NOTE_RE.match(s['text']))
        if (not hang and bfirst is prev and _hc163('pdfhangwrap') and list_marker(prev['text']) is not None and list_marker(s['text']) is None
                and 0.6 * size < sb[0] - pb[0] < 3.5 * size and pb[2] - pb[0] >= 15 * size and right - pb[2] - need <= 0.15 * size and abs(pw - sw) < 150
                and not SENT_CLOSE_RE.search(prev['text'])):
            hang = True
        if hang and prev['text'].rstrip().endswith(('.', '。', '?', '!')) and right - pb[2] > 0.3 * (right - pb[0]):
            hang = False
        if pb[2] + need < right and not hang:
            return True
        if sb[1] - pb[1] > 2.0 * size and pb[2] < right - 0.1 * (right - pb[0]):
            return True
    if is_caption_text(s['text']):
        return True
    return False


def _block_box(blk):
    k = next((k for k in range(1, len(blk)) if blk[k]['bbox'][1] < blk[k - 1]['bbox'][1] - 1.5 * blk[k]['size'] and blk[k]['bbox'][0] >= blk[k - 1]['bbox'][2] - 1), len(blk)) if _hc163('pdfcoljoin') else len(blk)
    return union_all(x['bbox'] for x in blk[:k])


def group_text(segs):
    blocks = []
    if not segs:
        return blocks
    n = len(segs)
    gaps = []
    for a, b in zip(segs, segs[1:]):
        g = b['bbox'][1] - a['bbox'][3]
        if -0.5 <= g < 2.0 * max(1.0, a['bbox'][3] - a['bbox'][1]) and h_overlap(a['bbox'], b['bbox']) > 0:
            gaps.append(max(0.0, g))
    gap_med = None
    if len(gaps) >= 3:
        gs = sorted(gaps)
        gap_med = gs[len(gs) // 3]
    local_right = []
    for i, s in enumerate(segs):
        r = s['bbox'][2]
        for j in range(max(0, i - 4), min(n, i + 5)):
            o = segs[j]
            if (h_overlap(o['bbox'], s['bbox']) > 0 and abs(o['bbox'][0] - s['bbox'][0]) < 4 * s['size']
                    and abs(o['size'] - s['size']) <= 0.8):
                r = max(r, o['bbox'][2])
        lim = s.get('_rl')
        if lim is not None and r > lim + 1:
            r2 = max([o['bbox'][2] for o in segs[max(0, i - 4):i + 5] if h_overlap(o['bbox'], s['bbox']) > 0
                      and abs(o['bbox'][0] - s['bbox'][0]) < 4 * s['size'] and abs(o['size'] - s['size']) <= 0.8 and o['bbox'][2] <= lim + 1])
            if r2 - s['bbox'][0] >= 12 * s['size']:
                r = r2
        local_right.append(r)
    wrap_gap = [None] * n
    for i in range(1, n):
        a, b = segs[i - 1], segs[i]
        ha = max(1.0, a['bbox'][3] - a['bbox'][1])
        g = b['bbox'][1] - a['bbox'][3]
        if (-0.5 <= g < 1.5 * ha and abs(a['size'] - b['size']) <= 0.5 and h_overlap(a['bbox'], b['bbox']) > 0
                and a['bbox'][2] >= local_right[i - 1] - 1.5 * a['size'] and len(a['text']) >= 20):
            wrap_gap[i] = max(0.0, g)

    def local_gap(i):
        s = segs[i]
        gs = sorted(wrap_gap[j] for j in range(max(1, i - 8), min(n, i + 9))
                    if wrap_gap[j] is not None and abs(segs[j]['size'] - s['size']) <= 0.5)
        return gs[len(gs) // 2] if len(gs) >= 2 else None

    for i, s in enumerate(segs):
        if blocks:
            prev = segs[i - 1]
            bfirst = blocks[-1][0]
            hist = segs[max(0, i - 12):i]
            gm = gap_med
            lg = local_gap(i)
            if lg is not None and (gm is None or lg > gm):
                gm = lg
            if not _new_block(prev, s, local_right[i - 1], gm, hist, bfirst):
                blocks[-1].append(s)
                continue
        blocks.append([s])
    return blocks


_DEC_LONE_RE = re.compile(r'^\d{1,2}\.\d{1,2}(?:\.\d{1,2})?\.?$')


def _attach_lone_markers(segs, tables=(), gut=None):
    lone = []
    for s in segs:
        t = s['text'].strip()
        if not t or len(t) > 4 and not (t in _ROMAN_SEQ and _hc163('pdfgutter')):
            continue
        mk = list_marker(t + ' x')
        if mk is None or re.sub(r'\s+', '', mk) != re.sub(r'\s+', '', t):
            if (_DEC_LONE_RE.match(t) and _hc163('pdfdecattach')
                    and not any(contains(tb['bbox'], s['bbox']) or frac_inside(s['bbox'], tb['bbox']) > 0.5 for tb in tables)):
                lone.append(s)
            continue
        lone.append(s)
    if not lone:
        return segs
    drop = set()
    for m in lone:
        mb = m['bbox']
        mh = max(1.0, mb[3] - mb[1])
        best, bd = None, None
        side = gut and gut[1] - mh <= (mb[1] + mb[3]) / 2 <= gut[2] + mh
        if side and m['text'].strip()[:1] == '(' and any(o is not m and o['bbox'][2] <= mb[0] + 1 and (o['bbox'][0] >= gut[0] - 1) == (mb[0] >= gut[0] - 1)
                                                         and v_overlap(mb, o['bbox']) >= 0.4 * min(mh, max(1.0, o['bbox'][3] - o['bbox'][1])) for o in segs):
            continue
        for o in segs:
            if o is m or id(o) in drop or o in lone:
                continue
            ob = o['bbox']
            oh = max(1.0, ob[3] - ob[1])
            if v_overlap(mb, ob) < 0.4 * min(mh, oh):
                continue
            d = ob[0] - mb[2]
            if d < -0.5 or d > 4.0 * max(m['size'], o['size']):
                continue
            if side and mb[2] <= gut[0] + 1 and ob[0] >= gut[0] - 1:
                continue
            if list_marker(o['text']) is not None:
                continue
            if m['text'].strip() and _DEC_LONE_RE.match(m['text'].strip()) and not re.match(r'^[A-Za-z]', o['text'].lstrip()):
                continue
            if bd is None or d < bd:
                best, bd = o, d
        if best is None:
            continue
        best['text'] = m['text'].strip() + ' ' + best['text']
        _x0 = best['bbox'][0] if _DEC_LONE_RE.match(m['text'].strip()) else min(mb[0], best['bbox'][0])
        best['bbox'] = (_x0, min(mb[1], best['bbox'][1]),
                        max(mb[2], best['bbox'][2]), max(mb[3], best['bbox'][3]))
        best['nchar'] = best.get('nchar', 0) + m.get('nchar', 1)
        drop.add(id(m))
    return [s for s in segs if id(s) not in drop]


def _line_units(side):
    x0, x1 = min(u['bbox'][0] for u in side), max(u['bbox'][2] for u in side)
    segs = sorted((u for u in side if u.get('kind') == 'seg' and not u.get('rotated') and u['bbox'][3] - u['bbox'][1] <= 2.5 * u['size']), key=lambda u: (u['bbox'][0], u['bbox'][1]))
    used, out = set(), []
    for a in segs:
        if id(a) in used:
            continue
        row = [a]
        for b in segs:
            p = row[-1]['bbox']
            q = b['bbox']
            if id(b) not in used and b is not a and -0.5 <= q[0] - p[2] <= 3 * max(row[-1]['size'], b['size']) and v_overlap(p, q) > 0.6 * min(p[3] - p[1], q[3] - q[1]):
                row.append(b)
        bb = union_all(u['bbox'] for u in row)
        if len(row) > 1 and bb[2] - bb[0] >= 0.6 * (x1 - x0):
            used.update(id(u) for u in row)
            m = max(row, key=lambda u: len(u['text']))
            out.append({**m, 'bbox': bb, 'text': ' '.join(u['text'] for u in row), '_m': row})
    return [u for u in side if id(u) not in used] + out if out else side


def _author_order(units):
    rows, stacks, k = sorted(units, key=lambda u: (u['bbox'][1], u['bbox'][0])), [], 0
    for k, u in enumerate(rows + [None]):
        hit = [s for s in stacks if s[0] < u['bbox'][2] and u['bbox'][0] < s[1]] if u else [0, 0]
        if len(hit) >= 2:
            break
        if hit:
            hit[0][:2] = min(hit[0][0], u['bbox'][0]), max(hit[0][1], u['bbox'][2])
            hit[0][2].append(u)
        else:
            stacks.append([u['bbox'][0], u['bbox'][2], [u]])
    if len(stacks) >= 2 and all(len(s[2]) >= 2 for s in stacks):
        return [u for s in sorted(stacks, key=lambda s: s[0]) for u in s[2]] + (order_units(rows[k:]) if rows[k:] else [])
    return order_units(units)


def _gutter_order(units, gx, r0, tblock=None):
    if tblock:
        parts = [[], [], [], []]
        x0 = min((u['bbox'][0] for u in units if not u.get('rotated')), default=0)
        for u in units:
            y = (u['bbox'][1] + u['bbox'][3]) / 2
            parts[3 if u.get('rotated') and u['bbox'][2] <= x0 + 8 else 2 if y >= tblock[1] else 1 if y > tblock[0] else 0].append(u)
        return _gutter_order(parts[0], gx, r0) + (_author_order(parts[1]) if parts[1] else []) + _gutter_order(parts[2], gx, r0) + parts[3]
    cross = [u for u in units if u['bbox'][0] < min(gx, r0) - 3 and u['bbox'][2] > gx + 3]
    if _hc163('pdftextgrid'):
        cross += _table_lines(units, cross)
    cross.sort(key=lambda u: u['bbox'][1])
    cid = {id(u) for u in cross}
    cuts = [(u['bbox'][1] + u['bbox'][3]) / 2 for u in cross]
    bands = [[] for _ in range(len(cross) + 1)]
    for u in units:
        if id(u) not in cid:
            cy = (u['bbox'][1] + u['bbox'][3]) / 2
            bands[sum(1 for c in cuts if c <= cy)].append(u)
    out = []
    for i, bd in enumerate(bands):
        if i:
            out.append(cross[i - 1])
        for side in ([u for u in bd if u['bbox'][2] <= gx + 3], [u for u in bd if u['bbox'][2] > gx + 3]):
            if side:
                for u in order_units(_line_units(side)):
                    out.extend(u.get('_m') or [u])
    return out


_NEAR_TABLE_RE = re.compile(r'^\s*(?:source|note|notes|\uc790\ub8cc|\ucd9c\ucc98|\uc8fc|\u6ce8|\u8cc7\u6599|\u51fa\u5178|\u6765\u6e90|\u8d44\u6599)\s*[:\uff1a.)]', re.I)


def _is_cap(t):
    return is_caption_text(t) or bool(CAP_RE.match(t))


def _table_lines(units, cross):
    wide, cid = [u['bbox'] for u in cross if u.get('kind') in ('table', 'figure')], {id(u) for u in cross}
    return [u for u in units if wide and u.get('kind') == 'seg' and id(u) not in cid and any(
        0 <= t[1] - u['bbox'][3] <= 2.0 * u['size'] and _is_cap(u['text']) or 0 <= u['bbox'][1] - t[3] <= 2.0 * u['size'] and (_is_cap(u['text']) or _NEAR_TABLE_RE.match(u['text']))
        for t in wide)]


def _cols_order(units, cols):
    gl = [(p[1], q[0]) for p, q in zip(cols, cols[1:])]
    def over(b):
        return any(b[0] < a - 3 and b[2] > c + 3 for a, c in gl)
    cross = [u for u in units if over(u['bbox'])]
    cross = sorted(cross + _table_lines(units, cross), key=lambda u: u['bbox'][1])
    cid = {id(u) for u in cross}
    cuts = [(u['bbox'][1] + u['bbox'][3]) / 2 for u in cross]
    bands = [[] for _ in range(len(cross) + 1)]
    for u in units:
        if id(u) not in cid:
            bands[sum(1 for c in cuts if c <= (u['bbox'][1] + u['bbox'][3]) / 2)].append(u)
    mid = [(a + c) / 2 for a, c in gl]
    out = []
    for i, bd in enumerate(bands):
        if i:
            out.append(cross[i - 1])
        side = [[] for _ in cols]
        for u in bd:
            side[sum(1 for m in mid if (u['bbox'][0] + u['bbox'][2]) / 2 > m)].append(u)
        for v in side:
            if v:
                for u in order_units(_line_units(v)):
                    out.extend(u.get('_m') or [u])
    return out


def _note_blocks(segs):
    out, used = [], set()
    rest = sorted((s for s in segs if not s.get('rotated')), key=lambda s: s['bbox'][1])
    for n in sorted((s for s in segs if 'note' in s), key=lambda s: s['note']):
        blk = [n]
        for s in rest:
            p = blk[-1]
            if 'note' in s or id(s) in used or s['bbox'][1] < p['bbox'][1] + 0.5 * p['size']:
                continue
            if s['bbox'][1] - p['bbox'][3] > 0.8 * p['size']:
                break
            if abs(s['size'] - n['size']) <= 0.5 and h_overlap(s['bbox'], n['bbox']) > 0 and s['bbox'][0] >= n['bbox'][0] - 2.5 * n['size'] \
                    and s['bbox'][0] <= n['bbox'][0] + 1.5 * n['size']:
                blk.append(s)
                used.add(id(s))
        out.append(blk)
    return out


def layout_page(page, chrome_ids):
    segs = page['segs']
    for i, s in enumerate(segs):
        s['kind'] = 'seg'
        s['_i'] = i
    chrome = [s for s in segs if s['_i'] in chrome_ids]
    notes = _note_blocks([s for s in segs if s['_i'] not in chrome_ids]) if any('note' in s for s in segs) else []
    nids = {id(s) for blk in notes for s in blk}
    body = _attach_lone_markers([s for s in segs if s['_i'] not in chrome_ids and id(s) not in nids], page['tables'],
                                 page.get('gutter') if _hc163('pdfgutter') else None)

    if _hc163('pdfcolright'):
        rgt = sorted([(u['bbox'][0], u['bbox'][1], u['bbox'][3]) for u in body] + [(c['bbox'][0], c['bbox'][1], c['bbox'][3]) for c in page['tables'] + [f for f in page['figures'] if not f.get('background')]])
        for s in body:
            b = s['bbox']
            for x, y0, y1 in rgt:
                if x >= b[2] - 1 and min(y1, b[3]) - max(y0, b[1]) > 0.5 * min(y1 - y0, b[3] - b[1]):
                    s['_rl'] = x
                    break
    containers = []
    for b in page['boxes']:
        containers.append({'kind': 'box', 'bbox': b['bbox'], 'items': []})
    for t in page['tables']:
        containers.append({'kind': 'table', 'bbox': t['bbox'], 'table': t})
    for f in page['figures']:
        if f.get('background'):
            continue
        containers.append({'kind': 'figure', 'bbox': f['bbox'], 'fig': f})
    boxes = sorted([c for c in containers if c['kind'] == 'box'], key=lambda c: area(c['bbox']))
    root = {'kind': 'root', 'items': []}
    for c in sorted(containers, key=lambda c: area(c['bbox'])):
        par = None
        for b in boxes:
            if b is c or area(b['bbox']) <= area(c['bbox']):
                continue
            if contains(b['bbox'], c['bbox'], tol=2) or (
                    c['kind'] in ('figure', 'table') and frac_inside(c['bbox'], b['bbox']) >= 0.9):
                par = b
                break
        (par or root)['items'].append(c)
    for s in body:
        par = None
        for b in boxes:
            if frac_inside(s['bbox'], b['bbox']) >= 0.85:
                par = b
                break
        if par is None:
            pass
        (par or root)['items'].append(s)

    def attach_captions(node):
        figs = [u for u in node['items'] if u.get('kind') == 'figure']
        if not figs:
            return
        segs = [u for u in node['items'] if u.get('kind') == 'seg']
        taken = set()
        all_figs = [c for c in containers if c['kind'] == 'figure']

        def row_group(f):
            fb0 = f['bbox']
            grp = [f]
            for o in all_figs:
                if o is f:
                    continue
                ob = o['bbox']
                vo = min(fb0[3], ob[3]) - max(fb0[1], ob[1])
                gap = max(ob[0] - fb0[2], fb0[0] - ob[2])
                if vo > 0.5 * min(fb0[3] - fb0[1], ob[3] - ob[1]) and gap <= 0.15 * max(fb0[2] - fb0[0], ob[2] - ob[0]):
                    grp.append(o)
            if len(grp) == 1:
                return fb0
            anchor = max(grp, key=lambda g: (round(g['bbox'][3]), -g['bbox'][0]))
            return union_all([g['bbox'] for g in grp]) if anchor is f else fb0

        for f in figs:
            fb = f['bbox']
            gb = row_group(f)
            caps = []
            edge = fb[3]
            for s in sorted(segs, key=lambda s: s['bbox'][1]):
                if id(s) in taken:
                    continue
                sb = s['bbox']
                h = sb[3] - sb[1]
                tol = max(6.0, 0.05 * (fb[2] - fb[0]))
                inside_x = sb[0] >= gb[0] - tol and sb[2] <= gb[2] + tol
                numbered = numbering_kind(s['text']) is not None and not is_caption_text(s['text'])
                start_ok = fb[3] - 1 <= sb[1] or bool(caps) or (is_caption_text(s['text']) and sb[1] >= fb[3] - 2.5 * h)
                if inside_x and start_ok and sb[1] <= edge + 1.2 * h and len(caps) < 12 and not numbered:
                    caps.append(s)
                    edge = sb[3]
            above = [s for s in segs if id(s) not in taken and s['bbox'][3] <= fb[1] + 1
                     and fb[1] - s['bbox'][3] <= 1.2 * (s['bbox'][3] - s['bbox'][1])
                     and s['bbox'][0] >= gb[0] - 6 and s['bbox'][2] <= gb[2] + 6 and is_caption_text(s['text'])]
            if len(caps) >= 2 and not (is_caption_text(caps[0]['text']) or CAPTION_MARK_RE.match(caps[0]['text'])):
                caps = []
            if len(caps) == 1 and not (is_caption_text(caps[0]['text']) or CAPTION_MARK_RE.match(caps[0]['text'])):
                cb = caps[0]['bbox']
                ch = cb[3] - cb[1]
                fw = gb[2] - gb[0]
                cc = (cb[0] + cb[2]) / 2 - (gb[0] + gb[2]) / 2
                flush = min(abs(cb[0] - gb[0]), abs(cb[2] - gb[2])) <= max(6.0, 0.03 * fw)
                if not ((abs(cc) <= 0.12 * fw or flush) and fw >= 1.5 * (cb[2] - cb[0])):
                    caps = []
                elif any(o is not caps[0] and id(o) not in taken and o['bbox'][1] >= cb[3] - 1 and o['bbox'][1] - cb[3] <= 1.0 * ch
                         and h_overlap(o['bbox'], (gb[0] - 6, 0, gb[2] + 6, 0)) > 0 for o in segs):
                    caps = []
                elif any(o['bbox'][3] <= cb[1] + 1 and cb[1] - o['bbox'][3] <= 1.0 * ch and o['bbox'][1] >= fb[1]
                         and h_overlap(o['bbox'], cb) > 0 for o in (f['fig'].get('alt') or [])):
                    caps = []
            caps = above[:1] + caps
            capids = {id(c) for c in caps}
            if caps and all(sum(1 for o in segs if id(o) not in taken and id(o) not in capids and v_overlap(o['bbox'], s['bbox']) > 0
                                and h_overlap(o['bbox'], (gb[0] - 6, 0, gb[2] + 6, 0)) > 0) == 0 for s in caps):
                for s in caps:
                    taken.add(id(s))
                f['caps'] = caps
                f['bbox'] = union_all([fb] + [s['bbox'] for s in caps])
        node['items'] = [u for u in node['items'] if id(u) not in taken]

    def build(node):
        attach_captions(node)
        items, stamp = node['items'], []
        if node is root and _hc163('pdfstamp'):
            up = [u['bbox'] for u in items if u.get('kind') in ('seg', 'table') and not u.get('rotated')]
            if up:
                x0, x1 = min(b[0] for b in up) - 2, max(b[2] for b in up) + 2
                stamp = [u for u in items if u.get('kind') == 'seg' and u.get('rotated') and u['bbox'][3] - u['bbox'][1] >= 0.2 * page['h'] and (u['bbox'][2] <= x0 or u['bbox'][0] >= x1)]
                sid = {id(u) for u in stamp}
                items = [u for u in items if id(u) not in sid]
        if node is root and page.get('gutter') and _hc163('pdfgutter'):
            ordered = _gutter_order(items, page['gutter'][0], page['gutter'][3], page.get('titleblock'))
        elif node is root and page.get('textcols') and _hc163('pdftextgrid'):
            ordered = _cols_order(items, page['textcols'])
        else:
            ordered = order_units(items)
        out, run = [], []

        def flush():
            for blk in group_text(run):
                out.append({'type': 'text', 'lines': blk, 'bbox': _block_box(blk)})
            run.clear()
        for u in ordered + order_units(stamp):
            if stamp and u.get('rotated') and any(u is s for s in stamp):
                flush()
            if u.get('kind') == 'seg':
                run.append(u)
                continue
            flush()
            if u['kind'] == 'box':
                kids = build(u)
                if kids:
                    out.append({'type': 'box', 'bbox': u['bbox'], 'kids': kids})
            elif u['kind'] == 'table' and u['table'].get('eq'):
                out.append({'type': 'text', 'bbox': u['bbox'], 'lines': u['table']['eq'], 'eq': True})
            elif u['kind'] == 'table':
                out.append({'type': 'table', 'bbox': u['bbox'], 'table': u['table']})
            elif u['kind'] == 'figure':
                caps = u.get('caps', [])
                above = [s for s in caps if s['bbox'][3] <= u['fig']['bbox'][1] + 1]
                below = [s for s in caps if s not in above]
                if above:
                    out.append({'type': 'text', 'lines': above, 'bbox': union_all(s['bbox'] for s in above), 'role': 'caption'})
                out.append({'type': 'figure', 'bbox': u['fig']['bbox'], 'fig': u['fig']})
                if below:
                    out.append({'type': 'text', 'lines': below, 'bbox': union_all(s['bbox'] for s in below), 'role': 'caption'})
        flush()
        return out
    elems = build(root)
    for blk in notes:
        elems.append({'type': 'text', 'lines': blk, 'bbox': union_all(x['bbox'] for x in blk), 'fnote': True})
    H = page['h']
    chrome_el = []
    for s in sorted(chrome, key=lambda s: (s['bbox'][1], s['bbox'][0])):
        chrome_el.append({'type': 'header' if (s['bbox'][1] + s['bbox'][3]) / 2 < H / 2 else 'footer',
                          'lines': [s], 'bbox': s['bbox']})
    return elems, chrome_el
