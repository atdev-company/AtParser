# SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
# SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
# SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
# Contains parts derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine). See THIRD_PARTY_NOTICES.
"""Document-level stage of the PDF parser."""
import contextlib
import collections
import html
import json
import multiprocessing as mp
import os
import re
import unicodedata
import time

import pdfplumber

from .fieldrows import read_rows
from .extract import extract_page, _seg_rows, _level_boxes
from . import fastpath, typeset
from .layout import layout_page
from .texttable import _wraps, goes_on, is_num
from .geom import (NUM_FAMILY, cluster_vals, median, list_marker, item_marker, marker_kind, numbering_kind, NUM_RANK, CAPTION_RE, is_caption_text, PAGENUM_RE, norm_sig,
                   is_hangul, is_cjk, is_latin, BULLET_ONLY_RE, BULLET_CHARS, PUA_RE, PLAIN_BULLET_RE, is_bullet_char, union_all, frac_inside, area, DOTS)

_HC = {}


from ...figvlm import figvlm_on, small as _small  # noqa: E402


def _marks_small():
    return figvlm_on() or _small.get() is not None


def _full_scan_load(self, parser):
    from pdfminer.pdfdocument import PDFXRefFallback, LITERAL_OBJSTM, PDFStream, stream_value, PDFStreamParser, PSEOF
    parser.seek(0)
    while 1:
        try:
            (pos, line_bytes) = parser.nextline()
        except PSEOF:
            break
        if line_bytes.startswith(b"trailer"):
            try:
                parser.seek(pos)
                self.load_trailer(parser)
            except Exception:  # noqa: BLE001
                pass
            continue
        m = PDFXRefFallback.PDFOBJ_CUE.match(line_bytes.decode("latin-1"))
        if not m:
            continue
        objid, genno = int(m.group(1)), int(m.group(2))
        self.offsets[objid] = (None, pos, genno)
        try:
            parser.seek(pos)
            (_, obj) = parser.nextobject()
            if isinstance(obj, PDFStream) and obj.get("Type") is LITERAL_OBJSTM:
                stream = stream_value(obj)
                n = stream.get("N", 0)
                p1 = PDFStreamParser(stream.get_data())
                objs = []
                try:
                    while 1:
                        objs.append(p1.nextobject()[1])
                except PSEOF:
                    pass
                for index in range(min(n, len(objs) // 2)):
                    self.offsets[objs[index * 2]] = (objid, index, 0)
            elif isinstance(obj, PDFStream) and obj.get("Type") is not None and getattr(obj.get("Type"), "name", "") == "XRef":
                for k in ("Root", "Info", "Encrypt", "ID"):
                    if k in obj.attrs:
                        self.trailer[k] = obj.attrs[k]
        except Exception:  # noqa: BLE001
            continue


def _open_pdf(path):
    pdf = pdfplumber.open(path)
    try:
        n = len(pdf.pages)
    except Exception:  # noqa: BLE001
        n = 0
    if n or not _hc('pdfrepair'):
        return pdf
    try:
        from pdfminer import pdfdocument as _pd
        old_find, old_load = _pd.PDFDocument.find_xref, _pd.PDFXRefFallback.load
        try:
            def _nf(self, parser):
                raise _pd.PDFNoValidXRef("forced rescan")
            _pd.PDFDocument.find_xref = _nf
            _pd.PDFXRefFallback.load = _full_scan_load
            pdf2 = pdfplumber.open(path)
            n2 = len(pdf2.pages)
        finally:
            _pd.PDFDocument.find_xref, _pd.PDFXRefFallback.load = old_find, old_load
        if n2:
            pdf.close()
            return pdf2
        pdf2.close()
    except Exception:  # noqa: BLE001
        pass
    return pdf


def _hc(name):
    if name not in _HC:
        try:
            from ... import structure as _st
            _HC[name] = _st.hconv({}, name)
        except Exception:  # noqa: BLE001
            _HC[name] = True
    return _HC[name]


UNIT_NOTE_RE = re.compile(r'^\s*[\(\[<＜]?\s*단\s*위\s*[:：]')


def _typeset(d, reader):
    caps, gap, face = _hc('pdfsmallcaps'), _hc('pdfmarkgap'), _hc('pdfscriptface')
    if not (caps or gap or face):
        return
    try:
        typeset.fix_page(d, reader, smallcaps=caps, markgap=gap, scriptface=face)
    except Exception:  # noqa: BLE001
        import traceback
        traceback.print_exc()


def _work(args):
    path, pages = args
    out = []
    reader = typeset.Reader(path, _open_pdf_py, _level_boxes if _hc('pdfbasebox') else None)
    with fastpath.gc_scope(), _open_pdf(path) as pdf, fastpath.render_scope(path), contextlib.closing(reader):
        for p in pages:
            t0 = time.time()
            try:
                d = fastpath.run_page(extract_page, pdf.pages[p - 1], p)
                if _hc('pdffieldrows'):
                    read_rows(d)
            except Exception as e:
                import traceback
                traceback.print_exc()
                d = _fallback_page(pdf.pages[p - 1], p, repr(e))
            _typeset(d, reader)
            d['secs'] = time.time() - t0
            out.append(d)
            pdf.pages[p - 1].flush_cache() if hasattr(pdf.pages[p - 1], 'flush_cache') else None
    return out


def _fallback_page(pg, p, err):
    from .textlines import chars_to_segs
    segs = chars_to_segs([c for c in pg.chars])
    return {'pno': p, 'w': float(pg.width), 'h': float(pg.height), 'segs': segs, 'tables': [], 'boxes': [],
            'figures': [], 'body_size': 10.0, 'nchars': sum(1 for c in pg.chars if c['text'].strip()),
            'text_layer': ''.join(c['text'] for c in pg.chars if c['text'].strip()), 'error': err}


def extract_all(path, pages=None, workers=4):
    with _open_pdf(path) as pdf:
        n = len(pdf.pages)
        meta = dict(pdf.metadata or {})
        outline = _outline(pdf)
    pages = pages or list(range(1, n + 1))
    if workers <= 1 or len(pages) < 4 or mp.current_process().daemon:
        res = _work((path, pages))
    else:
        chunks = [pages[i::workers] for i in range(workers)]
        ctx = mp.get_context('fork')
        with ctx.Pool(workers) as pool:
            res = [d for part in pool.map(_work, [(path, c) for c in chunks if c]) for d in part]
    res.sort(key=lambda d: d['pno'])
    return res, n, meta, outline


def _dest_page(pdf, pm, dest, action):
    from pdfminer.pdftypes import resolve1
    try:
        d = resolve1(dest) if dest is not None else None
        if d is None and action is not None:
            a = resolve1(action)
            d = resolve1(a.get('D')) if hasattr(a, 'get') else None
        if isinstance(d, (bytes, str)):
            d = resolve1(pdf.doc.get_dest(d if isinstance(d, bytes) else d.encode()))
        if hasattr(d, 'get') and 'D' in d:
            d = resolve1(d['D'])
        if isinstance(d, (list, tuple)) and d:
            ref = d[0]
            if isinstance(ref, int):
                return ref + 1
            return pm.get(getattr(ref, 'objid', None))
    except Exception:
        pass
    return None


def _outline(pdf):
    out = []
    try:
        pm = {p.page_obj.pageid: i + 1 for i, p in enumerate(pdf.pages)}
        for (level, title, dest, action, *_rest) in pdf.doc.get_outlines():
            if title:
                out.append((int(level), str(title).strip(), _dest_page(pdf, pm, dest, action)))
    except Exception:
        pass
    return out


def _edge_rows(pg):
    segs = pg['segs']
    out = {'top': set(), 'bot': set()}
    if len(segs) < 3:
        return out
    for side in ('top', 'bot'):
        sgn = 1 if side == 'top' else -1
        key = (lambda s: s['bbox'][1]) if side == 'top' else (lambda s: -s['bbox'][3])
        order = sorted(range(len(segs)), key=lambda i: key(segs[i]))
        f = segs[order[0]]['bbox']
        row = [i for i in order if segs[i]['bbox'][1] < f[3] and segs[i]['bbox'][3] > f[1]]
        rest = [i for i in order if i not in row]
        if not rest:
            continue
        sz = max(segs[i]['size'] for i in row)
        if side == 'top':
            gap = min(segs[i]['bbox'][1] for i in rest) - max(segs[i]['bbox'][3] for i in row)
        else:
            gap = min(segs[i]['bbox'][1] for i in row) - max(segs[i]['bbox'][3] for i in rest)
        if gap >= 1.2 * sz:
            out[side] = set(row)
    return out


_ENCL_RE = re.compile(r'^\s*[\[<【]?\s*(?:붙\s*임|별\s*첨|첨\s*부|참\s*고|부\s*록|별\s*지|annex|appendix|attachment|enclosure|exhibit)\s*(?:\d{1,2}|[A-Z])\s*[\]>】.]?\s*$', re.I)
_PAGE_TAIL_RE = re.compile(r'(?:^|[\s|·/–-])(?:page|p\.)?\s*(\d{1,3})(?:\s*(?:/|of)\s*\d{1,3})?\s*(?:쪽|페이지|면|页|頁|ページ)?\s*[-–]?\s*$', re.I)
_FORM_TAG_RE = re.compile(r'^\s*[\[<(【〔■□]|별지|서식|별표|양식|^\s*(?:form|annex|appendix|attachment|schedule)\b', re.I)


def _short_doc_chrome(pages, chrome):
    w = collections.Counter()
    for pg in pages:
        for s in pg['segs']:
            if 0.11 * pg['h'] <= (s['bbox'][1] + s['bbox'][3]) / 2 <= 0.89 * pg['h']:
                w[round(s['size'] * 2) / 2] += s['nchar']
    if not w:
        return
    tot, acc, body = sum(w.values()), 0, 10.0
    for k in sorted(w):
        acc += w[k]
        if acc * 2 >= tot:
            body = k
            break
    for pg in pages:
        edge = _edge_rows(pg)
        for side in ('top', 'bot'):
            for i in edge[side]:
                s = pg['segs'][i]
                b, t = s['bbox'], s['text'].strip()
                if not t or len(t) > 60 or (b[3] > 0.09 * pg['h'] if side == 'top' else b[1] < 0.91 * pg['h']):
                    continue
                m = _PAGE_TAIL_RE.search(t)
                if side == 'bot' and m and int(m.group(1)) == pg['pno'] and s['size'] <= body + 0.5:
                    chrome[pg['pno']].add(i)
                elif s['size'] <= 0.88 * body and 'note' not in s and not (_FORM_TAG_RE.search(t) or SENT_END_RE.search(t) or list_marker(t) or numbering_kind(t)):
                    chrome[pg['pno']].add(i)


def detect_chrome(pages):
    n = len(pages)
    cands = collections.defaultdict(list)
    per_page = {}
    ext = set()
    side_ids = set()
    glued = set()
    for pg in pages:
        H, W = pg['h'], pg['w']
        ids = []
        edge = _edge_rows(pg)
        for i, s in enumerate(pg['segs']):
            b = s['bbox']
            cy, cx = (b[1] + b[3]) / 2, (b[0] + b[2]) / 2
            band = None
            if cy < 0.11 * H:
                band = 'top'
            elif cy > 0.89 * H:
                band = 'bot'
            elif cy < 0.25 * H and i in edge['top']:
                band = 'top'
                ext.add((pg['pno'], i))
            elif cy > 0.75 * H and i in edge['bot']:
                band = 'bot'
                ext.add((pg['pno'], i))
            elif cx < 0.12 * W or cx > 0.88 * W:
                band = 'side'
            if band is None or len(s['text']) > 120:
                continue
            if band == 'side' and any(o is not s and (o['bbox'][1] + o['bbox'][3]) / 2 > b[1] and
                                      (o['bbox'][1] + o['bbox'][3]) / 2 < b[3] for o in pg['segs']):
                continue
            ids.append(i)
            if band == 'side':
                side_ids.add((pg['pno'], i))
            elif _hc('pdfchromebody') and i not in edge[band] and CLAUSE_HEAD_RE.match(s['text']) and not TOC_RE.search(s['text']):
                glued.add((pg['pno'], i))
            cands[(band, norm_sig(s['text']))].append((pg['pno'], cy, i, s['text']))
        per_page[pg['pno']] = ids
    chrome = collections.defaultdict(set)
    min_rep = max(3, int(0.2 * n)) if n >= 6 else max(2, n)
    seg_of = {pg['pno']: pg['segs'] for pg in pages}
    sig_pages = {k: len({o[0] for o in v}) for k, v in cands.items()}

    def _row_mates_repeat(pno, i):
        b = seg_of[pno][i]['bbox']
        if b[2] - b[0] <= b[3] - b[1]:
            return True
        for j, o in enumerate(seg_of[pno]):
            if j == i:
                continue
            cyo = (o['bbox'][1] + o['bbox'][3]) / 2
            if b[1] < cyo < b[3]:
                for band in ('top', 'bot', 'side'):
                    if sig_pages.get((band, norm_sig(o['text'])), 0) >= 3:
                        break
                else:
                    return False
        return True

    for (band, sig), occ in cands.items():
        if not sig:
            continue
        ys = sorted(o[1] for o in occ)
        best = []
        for y in ys:
            grp = [o for o in occ if abs(o[1] - y) <= 4]
            if len({o[0] for o in grp}) > len({o[0] for o in best}):
                best = grp
        npg = len({o[0] for o in best})
        if npg >= min_rep or (3 <= n <= 5 and npg == n - 1 and min(o[0] for o in best) == 2 and _hc('pdfchrome2') and _same_label(best)
                              and all(_row_mates_repeat(o[0], o[2]) for o in best)):
            for (p, _, i, _t) in best:
                if (p, i) in glued:
                    continue
                chrome[p].add(i)
        elif (n >= 6 and npg >= 3 and len(sig) <= 60 and not SENT_END_RE.search(occ[0][3])
              and not list_marker(occ[0][3]) and _consecutive(sorted({o[0] for o in best}))
              and all(_row_mates_repeat(o[0], o[2]) for o in best)):
            first = min(o[0] for o in best)
            sz = {o[0]: seg_of[o[0]][o[2]]['size'] for o in best}
            later = sorted(v for p, v in sz.items() if p != first)
            med = later[len(later) // 2]
            keep_first = sz[first] > 1.15 * med or band == 'side'
            for (p, _, i, _t) in best:
                if p != first or not keep_first:
                    chrome[p].add(i)
    slots = collections.defaultdict(set)
    for pg in pages:
        for i in chrome.get(pg['pno'], ()):
            s_ = pg['segs'][i]
            if s_['text'].strip() and not PAGENUM_RE.match(s_['text']):
                cy = (s_['bbox'][1] + s_['bbox'][3]) / 2
                for edge in (0, 2):
                    slots[(round(cy / 2), round(s_['size'] * 2), edge, round(s_['bbox'][edge]))].add(pg['pno'])
    for pg in pages:
        for i in per_page[pg['pno']]:
            s_ = pg['segs'][i]
            if i in chrome.get(pg['pno'], ()) or len(s_['text']) > 60 or SENT_END_RE.search(s_['text']):
                continue
            cy = (s_['bbox'][1] + s_['bbox'][3]) / 2
            for edge in (0, 2):
                for dy in (-1, 0, 1):
                    k = (round(cy / 2) + dy, round(s_['size'] * 2), edge, round(s_['bbox'][edge]))
                    if len(slots.get(k, ())) >= min_rep:
                        chrome[pg['pno']].add(i)
    if n >= 3:
        vslots = collections.defaultdict(list)
        body_sz = None
        if _hc('pdfvarytitle'):
            _w = collections.Counter()
            for pg in pages:
                for s_ in pg['segs']:
                    _cy = (s_['bbox'][1] + s_['bbox'][3]) / 2
                    if 0.11 * pg['h'] <= _cy <= 0.89 * pg['h']:
                        _w[round(s_['size'] * 2) / 2] += s_['nchar']
            if _w:
                _tot, _acc = sum(_w.values()), 0
                for _k in sorted(_w):
                    _acc += _w[_k]
                    if _acc * 2 >= _tot:
                        body_sz = _k
                        break
        label = collections.Counter(re.sub(r'\s+', '', s_['text']) for pg in pages for s_ in pg['segs'] if len(s_['text']) <= 40 and _ENCL_RE.match(s_['text'])) if _hc('pdfchrome2') else {}
        for pg in pages:
            H = pg['h']
            edge = _edge_rows(pg)
            for i in per_page[pg['pno']]:
                s_ = pg['segs'][i]
                if label and label.get(re.sub(r'\s+', '', s_['text'])) == 1:
                    continue
                b = s_['bbox']
                cy = (b[1] + b[3]) / 2
                side = 'top' if cy < 0.11 * H else 'bot' if cy > 0.89 * H else None
                if side is None or i in chrome.get(pg['pno'], ()):
                    continue
                if i not in edge[side] and not (side == 'top' and body_sz and s_['size'] <= 0.88 * body_sz and _hc('pdfrunhead')
                                                and not any(o['bbox'][1] < b[1] - 1 for o in pg['segs'])):
                    continue
                t = s_['text'].strip()
                if not t or len(t) > 60 or SENT_END_RE.search(t):
                    continue
                if body_sz and side == 'top' and s_['size'] >= 1.3 * body_sz:
                    continue
                for anchor, x in (('l', b[0]), ('r', b[2]), ('c', (b[0] + b[2]) / 2)):
                    vslots[(side, round(cy / 2), round(s_['size'] * 2), anchor, round(x / 2))].append((pg['pno'], i))
        need = max(3, (n + 1) // 2)
        for k, occ in vslots.items():
            pn = {p for p, _ in occ}
            if len(pn) >= need:
                for p, i in occ:
                    chrome[p].add(i)
    ext_nums = []

    def title_end(pg, s):
        b, big = s['bbox'], pg.get('body_size') or 10.0
        return s['size'] >= 1.15 * big and any(o is not s and abs(o['size'] - s['size']) <= 0.5 and -1 <= b[1] - o['bbox'][3] <= 0.9 * s['size'] and o['bbox'][2] - o['bbox'][0] >= 6 * s['size']
                                               and (abs(o['bbox'][0] - b[0]) <= 3 or abs(o['bbox'][0] + o['bbox'][2] - b[0] - b[2]) <= 6) for o in pg['segs'])
    for pg in pages:
        for i in per_page[pg['pno']]:
            if PAGENUM_RE.match(pg['segs'][i]['text']) and len(pg['segs'][i]['text']) <= 15 and not (_hc('pdftitlenum') and title_end(pg, pg['segs'][i])):
                if (pg['pno'], i) in ext:
                    b = pg['segs'][i]['bbox']
                    ext_nums.append((pg['pno'], i, (b[1] + b[3]) / 2))
                else:
                    chrome[pg['pno']].add(i)
    for (p0, i0, y0) in ext_nums:
        if len({q for (q, _j, y) in ext_nums if abs(y - y0) <= 4}) >= min_rep:
            chrome[p0].add(i0)
    if n <= 2 and _hc('pdfchrome1'):
        _short_doc_chrome(pages, chrome)
    for pg in pages:
        ch = chrome.get(pg['pno'])
        if not ch:
            continue
        H, segs = pg['h'], pg['segs']
        bandy = lambda b: (b[1] + b[3]) / 2 < 0.11 * H or (b[1] + b[3]) / 2 > 0.89 * H
        tr = toc_rows(pg)
        body = [(a, b) for a, b in tr if not bandy((0, a, 0, b))]
        if len(body) < 4:
            continue
        for i in list(ch):
            s_ = segs[i]
            b = s_['bbox']
            if not (re.match(r'^\d{1,4}$', s_['text']) and (b[1], b[3]) in tr):
                continue
            if not any(abs(b[2] - segs[j]['bbox'][2]) < 0.5 * s_['size'] and re.match(r'^\d{1,4}$', segs[j]['text'])
                       and (segs[j]['bbox'][1], segs[j]['bbox'][3]) in body for j in range(len(segs)) if j != i):
                continue
            mates = [o for k, o in enumerate(segs) if k != i and min(o['bbox'][3], b[3]) - max(o['bbox'][1], b[1]) > 0]
            if mates and not any(segs.index(o) in ch for o in mates):
                ch.discard(i)
    for pg in pages:
        ch = chrome.get(pg['pno'])
        if not ch:
            continue
        rest = [i for i, s_ in enumerate(pg['segs']) if i not in ch and s_['text'].strip()]
        side = [i for i in ch if (pg['pno'], i) in side_ids]
        if not rest and side:
            for i in side:
                ch.discard(i)
    return chrome


def _consecutive(pnos, max_gap=2):
    run = best = 1
    for a, b in zip(pnos, pnos[1:]):
        run = run + 1 if b - a <= max_gap else 1
        best = max(best, run)
    return best >= 3


def drop_repeated_figures(pages):
    n = len(pages)
    if n < 6:
        return
    def key(f):
        return (tuple(round(v / 4) for v in f['bbox']), f.get('sig'))
    cnt = collections.Counter()
    for pg in pages:
        for f in pg['figures']:
            cnt[key(f)] += 1
    lim = max(3, int(0.2 * n))
    for pg in pages:
        keep = []
        for f in pg['figures']:
            if cnt[key(f)] >= lim and not f.get('alt'):
                continue
            keep.append(f)
        pg['figures'] = keep


KO_FINAL = set('은는이가을를에의와과로도만서고며면다요게여해한된될할및등')
TOK_STRIP = '.,;:!?()[]{}<>「」『』“”"\'‘’·…~-–—*/|%'


def _tok(t):
    return t.strip(TOK_STRIP)


DATE_TAIL_RE = re.compile(r'\d+[.\-/]\d+$')
LEADER_TAIL_RE = re.compile(r'[.·…]{3,}\s*\d+$')


_JOSA_RE = re.compile(r'^(?:[은는을를의에와로](?=\s|$)|[다요까죠][.?!。](?=\s|$))')


class Lexicon:
    def __init__(self):
        self.uni = collections.Counter()
        self.bi = collections.Counter()
        self.c1 = collections.Counter()
        self.c2 = collections.Counter()
        self.d1 = collections.Counter()
        self.d2 = collections.Counter()
        self._starts = None
        self._att = None
        self._tsp = None
        self._ends = [0, 0]
        self._cal = [0, 0]

    def add_line(self, text):
        comp, sp = [], []
        pend = False
        for ch in text:
            if ch.isspace():
                pend = True
                continue
            comp.append(ch)
            sp.append(pend)
            pend = False
        for j in range(1, len(comp)):
            if '0' <= comp[j - 1] <= '9' and is_hangul(comp[j]):
                self.d1[(comp[j], sp[j])] += 1
                if j + 1 < len(comp) and is_hangul(comp[j + 1]):
                    self.d2[(comp[j] + comp[j + 1], sp[j])] += 1
            if is_hangul(comp[j - 1]) and is_hangul(comp[j]):
                self.c1[(comp[j - 1], comp[j], sp[j])] += 1
                if j >= 2 and j + 1 < len(comp):
                    self.c2[(comp[j - 2] + comp[j - 1], comp[j] + comp[j + 1], sp[j])] += 1
        toks = [_tok(t) for t in text.split()]
        toks = [t for t in toks if t]
        inner = toks[1:-1]
        for t in inner:
            self.uni[t] += 1
        for a, b in zip(toks[:-1], toks[1:]):
            self.bi[(a, b)] += 1

    def note_line_end(self, seg):
        t = seg.get('tsp')
        if t is not None and seg['text'] and is_hangul(seg['text'][-1]):
            self._ends[0 if t else 1] += 1

    def calibrate_tsp(self, segs):
        cand = [s for s in segs if s.get('tsp') and s['text'] and is_hangul(s['text'][-1])]
        starts = [s for s in segs if s['text'] and is_hangul(s['text'][0])]
        for a in cand:
            sz = max(1.0, a['size'])
            best = None
            for b in starts:
                dy = b['bbox'][1] - a['bbox'][3]
                if b is not a and -0.3 * sz <= dy <= 1.2 * sz and abs(b['bbox'][0] - a['bbox'][0]) <= 3 * sz:
                    if best is None or dy < best[0]:
                        best = (dy, b)
            if best is None:
                continue
            self._tsp = None
            sep = self.join(a['text'], best[1]['text'], True)[2]
            self._cal[0 if sep == ' ' else 1] += 1
        self._tsp = None

    def tsp_informative(self):
        yes, no = self._ends
        n = yes + no
        if not (n >= 50 and 0.05 <= yes / n <= 0.85):
            return False
        ag, dis = self._cal
        return ag + dis < 30 or ag >= 0.93 * (ag + dis)

    def starts_word(self, ch):
        if self._starts is None:
            self._starts = collections.Counter()
            for (x, y, sp), n in self.c1.items():
                if sp:
                    self._starts[y] += n
        return self._starts[ch]

    def attach(self, piece):
        if self._att is None:
            self._att = [collections.Counter(), collections.Counter()]
            for (_x, y, sp), n in self.c1.items():
                self._att[0][(y, sp)] += n
            for (_x, y, sp), n in self.c2.items():
                self._att[1][(y, sp)] += n
        k = 0 if len(piece) < 2 else 1
        key = piece[:1] if k == 0 else piece[:2]
        return self._att[k][(key, False)], self._att[k][(key, True)]

    _SUFFIXY = ('ing', 'ings', 'ed', 'ly', 'ness', 'ment', 'ments', 'tion', 'tions', 'sion', 'ity', 'ive', 'ous',
                'able', 'ible', 'ance', 'ence', 'ize', 'ise', 'ical', 'ally', 'ful', 'less', 'ship', 'ters', 'ates')

    def _is_compound(self, left, right):
        if '-' in left:
            return True
        if len(left) < 4 or len(right) < 4 or not left.isalpha():
            return False
        if right.lower() in self._SUFFIXY or right.lower().endswith(('tion', 'tions', 'ment', 'ments')) and len(right) <= 6:
            return False
        return self.uni[left] >= 1 or self.uni[left.lower()] >= 1

    def join(self, a_line, b_line, full=True):
        a, b = a_line.rstrip(), b_line.lstrip()
        if not a or not b:
            return a, b, ''
        ca, cb = a[-1], b[0]
        if ca in '-­' and len(a) >= 2 and is_latin(a[-2]) and is_latin(cb):
            left = _tok(a.split()[-1][:-1])
            right = _tok(b.split()[0])
            whole = left + right
            if cb.islower() and self.uni[whole] == 0 and self.uni[left + '-' + right] == 0 and self._is_compound(left, right):
                return a, b, ''
            if cb.islower() and (self.uni[whole] >= self.uni[left + '-' + right] or self.uni[whole] + self.uni[left + '-' + right] == 0):
                return a[:-1], b, ''
            return a, b, ''
        if is_hangul(ca) and is_hangul(cb):
            A = _tok(a.split()[-1])
            B = _tok(b.split()[0])
            if not A or not B:
                return a, b, ' '
            if self._tsp and self.tsp_informative():
                return a, b, ' '
            if _hc('pdfjosa') and full and _JOSA_RE.match(b):
                return a, b, ''
            joined = self.uni[A + B]
            split = self.bi[(A, B)]
            if joined > split:
                return a, b, ''
            if split > 0:
                return a, b, ' '
            if full:
                na, ns_ = self.attach(B)
                if na + ns_ >= 20:
                    if na >= 0.9 * (na + ns_) and len(A) >= 2 and A[-1] not in KO_FINAL and len(B) <= 3:
                        return a, b, ''
                    if na <= 0.1 * (na + ns_):
                        return a, b, ' '
            if len(A) >= 2 and len(B) >= 2:
                nj, ns = self.c2[(A[-2:], B[:2], False)], self.c2[(A[-2:], B[:2], True)]
                if nj + ns >= 2:
                    return a, b, ('' if nj > ns else ' ')
            if A[-1] in KO_FINAL and len(A) >= 2 and len(B) >= 3 and self.starts_word(B[0]) >= 2:
                return a, b, ' '
            nj, ns = self.c1[(A[-1], B[0], False)], self.c1[(A[-1], B[0], True)]
            if nj + ns >= 4 and (nj >= 2 * ns or ns >= 2 * nj):
                return a, b, ('' if nj > ns else ' ')
            if not full:
                return a, b, ' '
            if A[-1] in KO_FINAL and len(B) >= 2 and len(A) >= 2:
                return a, b, ' '
            ka, kb = self.uni[A] > 0, self.uni[B] > 0
            if ka and kb:
                return a, b, ' '
            if not ka and not kb:
                return a, b, ''
            if (not ka and len(A) == 1) or (not kb and len(B) == 1):
                return a, b, ''
            return a, b, ' '
        if full and '0' <= ca <= '9' and is_hangul(cb):
            run = re.match(r'[가-힣]+', b)
            if (run and len(run.group()) <= 4 and not DATE_TAIL_RE.search(a.split()[-1])
                    and not LEADER_TAIL_RE.search(a)):
                seen = False
                for cnt, key in ((self.d2, b[:2]), (self.d1, b[:1])):
                    nj, ns = cnt[(key, False)], cnt[(key, True)]
                    if nj + ns >= 3:
                        seen = True
                        if nj >= 0.85 * (nj + ns):
                            return a, b, ''
                        break
                if (not seen and not self._tsp and len(run.group()) <= 3
                        and len(re.search(r'\d+$', a).group()) <= 3):
                    g = sum(n for (_y, sp), n in self.d1.items() if not sp)
                    t = g + sum(n for (_y, sp), n in self.d1.items() if sp)
                    if t >= 100 and g >= 0.92 * t:
                        return a, b, ''
        if is_cjk(ca) and is_cjk(cb):
            return a, b, ''
        if ca in '([{<“‘「『/' or cb in ')]}>,.;:!?”’」』%':
            return a, b, ''
        return a, b, ' '

    def join_lines(self, lines):
        if not lines:
            return ''
        if isinstance(lines[0], dict):
            right = max(l['bbox'][2] for l in lines)
            full = []
            for l in lines:
                cw = (l['bbox'][2] - l['bbox'][0]) / max(1, len(l['text']))
                full.append(right - l['bbox'][2] <= max(1.2 * cw, 0.6 * l.get('size', 10)))
            texts = [l['text'] for l in lines]
            tsp = [l.get('tsp') for l in lines]
        else:
            texts, full = lines, [True] * len(lines)
            tsp = [None] * len(lines)
        acc = texts[0].strip()
        for i, ln in enumerate(texts[1:], 1):
            ln = ln.strip()
            if not ln:
                continue
            self._tsp = tsp[i - 1]
            a, b, sep = self.join(acc, ln, full[i - 1])
            acc = a + sep + b
        return acc


TOC_RE = re.compile(r'(\.{3,}|·{3,}|…{2,}|_{3,}|-{4,})\s*\d+\s*$|\s{3,}\d+\s*$')
CLAUSE_HEAD_RE = re.compile(r'^\s*제\s*\d+\s*조(의\s*\d+)?(\s|[(\[【<「]|$)')
SENT_END_RE = re.compile(r'(다|요|음|함|임|니다|습니다)\s*[.。]\s*$|[.。]\s*$')


def chromatic(col):
    try:
        v = [float(x) for x in col.strip('[]').split(',')][:3]
    except Exception:
        return False
    return len(v) >= 3 and max(v) - min(v) >= 0.25


BRACKET_TAG_RE = re.compile(r'^\[\s*[^\[\]\d\s][^\[\]]{0,18}\]$')


def _light(col):
    try:
        v = [float(x) for x in col.strip('[]').split(',')]
    except Exception:
        return False
    return len(v) in (1, 3) and min(v) >= 0.9


def accent_label(blk, body_size, page_body):
    lines = blk['lines']
    if len(lines) != 1:
        return False
    l0 = lines[0]
    text = l0['text'].strip()
    if len(text) < 2 or len(text) > 50 or SENT_END_RE.search(text) or re.search(r'://|www\.|@', text):
        return False
    col = l0.get('color')
    if BRACKET_TAG_RE.match(text) and l0['size'] >= page_body * 0.9 and l0['size'] >= body_size * 0.8:
        return True
    if not col or col == BODY_COLOR[0]:
        return False
    if _light(col) and BODY_COLOR[0] and not _light(BODY_COLOR[0]):
        return l0['size'] >= page_body * 0.8 and l0['size'] >= body_size * 0.8
    return bool(chromatic(col) and l0['size'] >= page_body * 1.05 and l0['size'] >= body_size * 0.9)


from .fakebold import FB_WEIGHT


def heading_candidate(blk, body_size, body_bold, page_body=None):
    lines = blk['lines']
    text = ' '.join(l['text'] for l in lines).strip()
    if not text or len(lines) > 3 or len(text) > 100:
        return None
    if not re.search(r'[A-Za-z가-힣぀-鿿]', text):
        return None
    if TOC_RE.search(text):
        return None
    size = max(l['size'] for l in lines)
    weight = min(l.get('weight', 400) for l in lines)
    bold = weight >= 600 or weight >= body_bold + 150
    nk = numbering_kind(text)
    if nk is None and BARE_SEC_RE.match(text):
        nk = 'd1'
    if SYM_BULLET_STYLES[0] and len(lines) <= 3:
        t0 = lines[0]['text'].lstrip()
        if (t0 and (PUA_RE.match(t0[0]) or (PLAIN_BULLET_RE.match(t0[0]) and list_marker(t0))) and nk not in ('d1', 'd2', 'd3', 'roman')
                and (round(lines[0]['size'] * 2) / 2, lines[0].get('weight', 400)) in SYM_BULLET_STYLES[0]):
            return None
    big = size >= body_size * 1.12 and size - body_size >= 1.0
    if not big and nk is None and any(l.get('runin') for l in lines) and _hc('pdfrunin'):
        return None
    strong = weight >= body_bold + 150
    if SENT_END_RE.search(text) and not (big and size >= body_size * 1.4):
        return None
    if list_marker(text) and not (big or strong) and nk not in ('d1', 'd2', 'd3', 'roman'):
        return None
    fb = (not big) and all(l.get('weight', 400) == FB_WEIGHT for l in lines)
    if fb and nk is None:
        t0 = text[0]
        if not (t0.isalnum() or t0 in '[“‘「『"\'') or text.count('[') > 1 or text.count('(') != text.count(')'):
            return None
    if re.search(r'(귀하|귀중|님께)\s*$', text) and len(text) <= 40 and nk is None:
        return None
    if len(lines) >= 2 and nk is None and re.search(r'[,，]\s', text) and size < body_size * 1.4 and len(text) >= 40:
        return None
    if (strong and not big and nk is None and page_body and size < 0.85 * page_body and size < 0.85 * body_size
            and not list_marker(text)):
        return None
    if big or (strong and len(text) <= 70):
        return {'size': size, 'bold': bold, 'nk': nk, 'fb': fb}
    if nk in ('part', 'chapter', 'section', 'subsec', 'article', 'chapnum') and len(lines) == 1 and len(text) <= 50:
        return {'size': size, 'bold': bold, 'nk': nk}
    if page_body and accent_label(blk, body_size, page_body):
        return {'size': size, 'bold': True, 'nk': None, 'accent': True}
    if (nk is None and len(lines) == 1 and _hc('pdfitlabel') and text.endswith(':') and 2 <= len(text) <= 40
            and len(text.split()) <= 4 and re.match(r'[A-Z\u00c0-\u00de]', text) and not re.search(r'\d|://|@', text)
            and re.search(r'(?i)ital|obli', lines[0].get('font') or '') and weight < 600
            and abs(size - body_size) <= 0.1 * body_size):
        return {'size': size, 'bold': False, 'nk': None, 'itlabel': True}
    return None


BARE_SEC_RE = re.compile(r'^\s*\d{1,2}\s+(?=[A-Z\u00c0-\u00de\uac00-\ud7a3])')
NUMTOK_RE = re.compile(r'제\s*\d+\s*(?:편|장|절|관|조)(?:\s*의\s*\d+)?|^\s*[(\[]?\d+(?:\.\d+)*[.)\]]?(?=\s|$)')
MATH_RE = re.compile('[=∈∉∝≤≥≠≈∑∏∫∂∇⊂⊆⊃∀∃\U0001D400-\U0001D7FF]')


def _wide(c):
    return '\uac00' <= c <= '\ud7a3' or '\u4e00' <= c <= '\u9fff' or '\u3040' <= c <= '\u30ff' or '\u2160' <= c <= '\u217f'


NOTE_LEAD_RE = re.compile(r'^\s*(?:[*※]|ㅇ\s|-\s)')
DATE_ONLY_RE = re.compile(r'^\s*[(\[]?\s*(?:\d{4}|[\'’‘]\d{2})\s*(?:[.\-/]|년)\s*\d{1,2}\s*(?:[.\-/]|월)\s*\d{1,2}\s*[.일]?\s*'
                          r'(?:[(（]\s*[월화수목금토일]\s*(?:요일)?\s*[)）])?\s*(?:\d{1,2}\s*:\s*\d{2}(?:\s*[AaPp][Mm])?)?\s*[)\]]?\s*$')


KEYVAL_RE = re.compile(r'^(.{1,40}?)\s*[:：]\s*(\S.*)$')


PRICE_RE = re.compile(r'^\s*[$€£¥₩]\s*\d[\d.,\s]*$')


def _formula_bit(body):
    toks = body.split()
    if not toks or len(toks) > 12:
        return False
    if _hc('pdfcjkitem') and sum(1 for c in body if '\u3040' <= c <= '\u30ff' or '\u4e00' <= c <= '\u9fff') >= 2:
        return False
    return all(len(re.sub(r'[^A-Za-zÀ-ɏͰ-Ͽ가-힣]', '', t)) <= 1 for t in toks)


CLOSING_RE = re.compile(r'(?:^|[\s.])끝\s*\.?\s*$|^\s*[-–—]\s.*\S\s*[-–—]\s*$|[(（]\s*(?:인|印|章|직인|서명|sign(?:ed|ature)?|seal)\s*[)）]\s*$', re.I)
_REL_RE = re.compile(r'[=√∑∫≤≥±×÷−+<>]')


def _formula_line(text):
    ws = re.findall(r'[^\W\d_]+', text)
    if any(len(w) >= 3 or sum(2 if _wide(c) else 1 for c in w) >= 3 for w in ws):
        return False
    if _REL_RE.search(text):
        return True
    return len(ws) >= 2 and '&' not in text and all(len(w) == 1 and w.islower() for w in ws)


def not_title_text(text, big):
    if DATE_ONLY_RE.match(text):
        return True
    if _hc('pdfnohead') and (CLOSING_RE.search(text) or _formula_line(text)):
        return True
    _kv = KEYVAL_RE.match(text)
    if _kv:
        _v = [c for c in _kv.group(2) if not c.isspace()]
        if _v and sum(c.isdigit() for c in _v) >= 0.4 * len(_v):
            return True
    if big:
        return False
    w = sum(2 if _wide(c) else 1 for c in text if c.isalpha() or _wide(c))
    if w < 2 or MATH_RE.search(text):
        return True
    rest = NUMTOK_RE.sub('', text)
    ns = [c for c in rest if not c.isspace()]
    return bool(ns) and sum(c.isdigit() for c in ns) >= 0.4 * len(ns) and not numbering_kind(text)


def _wraps_on(elems, i, e, body_size):
    if len(e['lines']) != 1 or i + 1 >= len(elems) or elems[i + 1]['type'] != 'text':
        return False
    l, nx = e['lines'][0], elems[i + 1]
    t = l['text'].strip()
    sz = l['size']
    if not t or t[-1] in ':：.。!?)]）』」' or SENT_END_RE.search(t):
        return False
    nl = nx['lines'][0]
    n0 = nl['text'].lstrip()[:1]
    if n0.isupper() or n0.isdigit():
        return False
    if abs(nl['size'] - sz) > 0.12 * sz or nl.get('weight', 400) >= l.get('weight', 400):
        return False
    eb, nb = l['bbox'], nx['bbox']
    if not (0 <= nb[1] - eb[3] <= 0.8 * sz):
        return False
    right = max(x['bbox'][2] for x in nx['lines'])
    if len(nx['lines']) < 2 and nx['lines'][0]['bbox'][2] < eb[2] - sz:
        return False
    if not (eb[2] >= right - sz and nb[0] - 0.5 * sz <= eb[0] <= nb[0] + 4 * sz):
        return False
    full = [len(x['text'].strip()) for x in nx['lines'][:-1]] or [len(nx['lines'][0]['text'].strip())]
    if len(t) < 0.85 * median(full, 0):
        return False
    if len(nx['lines']) >= 2:
        lead = median([b2['bbox'][1] - b1['bbox'][3] for b1, b2 in zip(nx['lines'], nx['lines'][1:])], 0)
        return nb[1] - eb[3] <= lead + 0.15 * sz
    return True


def _size_buckets(sizes, tol=0.35):
    rep = {}
    for grp in _groups(sorted(set(sizes)), tol):
        r = max(grp)
        for s in grp:
            rep[s] = r
    return rep


def _groups(vals, tol):
    out = []
    for v in vals:
        if out and v - out[-1][-1] <= tol:
            out[-1].append(v)
        else:
            out.append([v])
    return out


TOC_TITLE_RE2 = re.compile(r'^\s*(?:약\s*관\s*)?(?:목\s*차|차\s*례|contents|table\s+of\s+contents)\s*$', re.I)
_CLAUSE_NUM_RE = re.compile(r'^\s*제\s*(\d+)\s*([편장절관조])(?!\s*의)')
PART_WORD_RE = re.compile(r'(?:특약|약관|부록|별첨|별표|규정|규약|appendix|annex|rider|terms)', re.I)
_CLAUSE_KINDS = ('part', 'chapter', 'section', 'subsec', 'article')


def _part_titles(laid, cands):
    heads = {id(c[0]): c[1] for c in cands}
    seq = []

    def walk(es, pno):
        for e in es:
            if e['type'] == 'box':
                walk(e['kids'], pno)
            elif e['type'] == 'text':
                seq.append((pno, e))
    for pg, elems, _ in laid:
        walk(elems, pg['pno'])
    cidx = {id(c[0]): i for i, c in enumerate(cands)}
    txt = [' '.join(l['text'] for l in e['lines']).strip() for _, e in seq]

    skip = set()
    for k, t in enumerate(txt):
        if TOC_TITLE_RE2.match(t):
            for j in range(k + 1, len(seq)):
                if seq[j][0] != seq[k][0] or len(txt[j]) >= 40:
                    break
                if id(seq[j][1]) in heads and heads[id(seq[j][1])].get('nk') in _CLAUSE_KINDS:
                    if j + 1 < len(seq) and seq[j + 1][0] == seq[j][0] and len(txt[j + 1]) >= 40 and id(seq[j + 1][1]) not in heads:
                        break
                    skip.add(id(seq[j][1]))

    def is_clause(k):
        return id(seq[k][1]) in heads and id(seq[k][1]) not in skip and heads[id(seq[k][1])].get('nk') in _CLAUSE_KINDS

    last, starts = {}, []
    for k, (pno, e) in enumerate(seq):
        if not is_clause(k):
            continue
        m = _CLAUSE_NUM_RE.match(txt[k])
        if not m:
            continue
        n, kd = int(m.group(1)), m.group(2)
        if not starts or (n == 1 and last.get(kd, 0) >= 1) or n < last.get(kd, 0):
            starts.append((k, n == 1))
        last[kd] = n
    if len(starts) < 2:
        return
    if os.environ.get('PARTDBG'):
        import sys
        print('STARTS', [(k, one, txt[k], [txt[j] for j in range(max(0,k-6),k)]) for k, one in starts], file=sys.stderr)
    parts = []
    for k, one in starts:
        chain, toc = [], []
        j = k - 1
        mk0 = _CLAUSE_NUM_RE.match(txt[k])
        need = int(mk0.group(1)) - 1 if (mk0 and not one) else 0
        while j >= 0:
            pj, ej = seq[j]
            if seq[k][0] - pj > (8 if need else 3):
                break
            if id(ej) in skip:
                pass
            elif id(ej) in heads:
                if is_clause(j):
                    mj, mk = _CLAUSE_NUM_RE.match(txt[j]), _CLAUSE_NUM_RE.match(txt[k])
                    if mj and mk and mj.group(2) != mk.group(2) and int(mj.group(1)) == 1                             and '편장절관조'.index(mj.group(2)) < '편장절관조'.index(mk.group(2)):
                        j -= 1
                        continue
                    break
                (toc if TOC_TITLE_RE2.match(txt[j]) else chain).append(j)
            elif need:
                mm = _CLAUSE_NUM_RE.match(txt[j])
                if mm and mm.group(2) == mk0.group(2) and int(mm.group(1)) == need:
                    need -= 1
            elif len(txt[j]) >= 40:
                break
            j -= 1
        if need:
            chain, toc = [], []
        chain.reverse()
        if chain and (one or toc or any(PART_WORD_RE.search(txt[j]) for j in chain)):
            if not any(c[0][0] == chain[0] for c in parts):
                parts.append((chain, toc, k))
    if len(parts) < 2:
        return
    pinfo = lambda j: heads[id(seq[j][1])]
    doc_title = None
    first_chain = parts[0][0]
    firstpos = next((k for k in range(len(seq)) if is_clause(k)), None)
    if parts[0][2] == firstpos or True:
        keys, dist = set(), []
        for j in first_chain:
            kk = _olkey(txt[j])
            if kk not in keys:
                keys.add(kk)
                dist.append(j)
        others = parts[1:]
        if len(dist) == 2 and (pinfo(dist[0])['level'] < pinfo(dist[1])['level'] or (
                PART_WORD_RE.search(txt[dist[1]]) and pinfo(dist[0])['size'] >= pinfo(dist[1])['size'] * 1.1)):
            doc_title = dist[0]
            parts[0] = (dist[1:], parts[0][1], parts[0][2])
        elif len(dist) == 1 and parts[0][2] == firstpos and len(others) >= 2                 and pinfo(dist[0])['level'] < min(pinfo(c[0][0])['level'] for c in others)                 and pinfo(dist[0])['size'] >= 1.1 * median([pinfo(c[0][0])['size'] for c in others]):
            doc_title = dist[0]
            parts = others
    ok_parts = []
    for chain, toc, k in parts:
        ci = pinfo(k)
        for n_, j in enumerate(chain):
            pj = pinfo(j)
            if pj['level'] < ci['level'] or pj['size'] >= 1.15 * ci['size']:
                ok_parts.append((chain[n_:], toc, k))
                break
    parts = ok_parts
    if len(parts) < 2:
        return
    titles = [c[0][0] for c in parts]
    tidx = [cidx[id(seq[t][1])] for t in titles]
    ends = []
    for n_, (chain, toc, k) in enumerate(parts):
        nxt = parts[n_ + 1] if n_ + 1 < len(parts) else None
        if nxt is None:
            ends.append(len(cands))
        else:
            ends.append(min(cidx[id(seq[j][1])] for j in nxt[0] + nxt[1]))
    own = [cands[t][1]['level'] for t in tidx]
    for i, t in enumerate(tidx):
        tkey = _olkey(txt[titles[i]])
        for q in range(t + 1, ends[i]):
            ci = cands[q]
            tx = ' '.join(l['text'] for l in ci[0]['lines'])
            if ci[1].get('nk') not in _CLAUSE_KINDS and ci[1]['level'] <= own[i] and _olkey(tx) != tkey                     and not TOC_TITLE_RE2.match(tx) and id(ci[0]) not in skip:
                ends[i] = q
                break
    own, cmin = [], []
    if os.environ.get('PARTDBG'):
        import sys
        print('PARTS', [(txt[c[0][0]], [txt[j] for j in c[0][1:]], [txt[j] for j in c[1]]) for c in parts], 'DOC', doc_title and txt[doc_title], file=sys.stderr)
    for i, t in enumerate(tidx):
        own.append(cands[t][1]['level'])
        cl = [cands[q][1]['level'] for q in range(t + 1, ends[i]) if cands[q][1].get('nk') in _CLAUSE_KINDS and id(cands[q][0]) not in skip]
        cmin.append(min(cl) if cl else None)
    keep = [i for i, c in enumerate(cmin) if c is not None]
    if len(keep) < 2:
        return
    parts = [parts[i] for i in keep]
    titles, tidx, ends, own, cmin = ([x[i] for i in keep] for x in (titles, tidx, ends, own, cmin))
    fine = [o for o, c in zip(own, cmin) if o < c]
    ref = collections.Counter(fine).most_common(1)[0][0] if fine else None
    if fine:
        ref = min(v for v, n_ in collections.Counter(fine).items() if n_ == collections.Counter(fine).most_common(1)[0][1])
    fin = [o if o < c else max(1, min(c - 1, ref) if ref else c - 1) for o, c in zip(own, cmin)]
    if doc_title is not None:
        d = cands[cidx[id(seq[doc_title][1])]][1]['level']
        fin = [max(f, d + 1) if o > d else o for f, o in zip(fin, own)]
    fin = [min(f, 5) for f in fin]
    for i, t in enumerate(tidx):
        span = range(t + 1, ends[i])
        if not len(span):
            continue
        tkey = _olkey(txt[titles[i]])
        rest = [q for q in span if cands[q][1].get('nk') not in _CLAUSE_KINDS and _olkey(' '.join(l['text'] for l in cands[q][0]['lines'])) == tkey
                and cands[q][1]['level'] <= cmin[i] + 1 and q - t <= 6]
        toch = [q for q in span if cands[q][1].get('nk') not in _CLAUSE_KINDS and TOC_TITLE_RE2.match(' '.join(l['text'] for l in cands[q][0]['lines']))]
        req = fin[i] + 1 + (1 if rest else 0)
        delta = 0
        if cmin[i] < req:
            delta = req - cmin[i]
        elif fin[i] < own[i] and cmin[i] > req:
            delta = req - cmin[i]
        lv = [cands[q][1]['level'] for q in span if id(cands[q][0]) not in skip]
        if delta > 0 and max(lv) + delta > 6:
            delta = max(0, 6 - max(lv))
        if os.environ.get('PARTDBG'):
            import sys
            print('SPAN', txt[titles[i]], 'own', own[i], 'cmin', cmin[i], 'fin', fin[i], 'req', req, 'delta', delta, 'rest', len(rest), 'toc', len(toch), file=sys.stderr)
        special = set(rest) | set(toch)
        for q in span:
            if q in special or id(cands[q][0]) in skip:
                continue
            cands[q][1]['level'] = min(6, max(1, cands[q][1]['level'] + delta))
        for q in rest:
            cands[q][1]['level'] = fin[i] + 1
        for q in toch:
            if q not in rest:
                cands[q][1]['level'] = max(cands[q][1]['level'], fin[i] + 1)
        cands[t][1]['level'] = fin[i]

_FIRST_ORD_RE = re.compile(r'^\s*(?:1[.)]\s|\(1\)\s?|Ⅰ[.\s]|가[.)]\s|\(?가\)\s)')


def _opens_after_content(cands, i):
    lv = cands[i][1]['level']
    if lv == 1:
        return True
    j = i - 1
    while j >= 0 and cands[j][1]['level'] == lv and cands[j][1].get('nk') is None:
        if TOC_TITLE_RE2.match(' '.join(l['text'] for l in cands[j][0]['lines'])):
            return True
        j -= 1
    return j >= 0 and cands[j][1]['level'] >= lv


def _inverted_titles(cands):
    n = len(cands)
    hits = []
    for i in range(n - 1):
        info, info2 = cands[i][1], cands[i + 1][1]
        if info.get('nk') is not None or info2.get('nk') not in ('part', 'chapter', 'section', 'subsec') \
                or info2['level'] >= info['level'] or info2['level'] < 2:
            continue
        t1 = ' '.join(l['text'] for l in cands[i][0]['lines'])
        t2 = ' '.join(l['text'] for l in cands[i + 1][0]['lines'])
        m = _CLAUSE_NUM_RE.match(t2)
        if not m or int(m.group(1)) != 1 or len(t1) > 80 or TOC_TITLE_RE2.match(t1) or is_caption_text(t1) or TOC_RE.search(t1):
            continue
        hits.append(i)
    if len(hits) < 3:
        return
    for i in hits:
        cands[i][1]['level'] = cands[i + 1][1]['level'] - 1


def _run_parents(cands):
    n = len(cands)
    hits = []
    for i in range(n - 1):
        info, info2 = cands[i][1], cands[i + 1][1]
        if info.get('nk') is not None or info2.get('nk') not in _CLAUSE_KINDS or info2['level'] != info['level'] or info['level'] >= 6:
            continue
        t1 = ' '.join(l['text'] for l in cands[i][0]['lines'])
        t2 = ' '.join(l['text'] for l in cands[i + 1][0]['lines'])
        m = _CLAUSE_NUM_RE.match(t2)
        if not m or int(m.group(1)) != 1 or len(t1) > 80 or TOC_TITLE_RE2.match(t1) or is_caption_text(t1) or TOC_RE.search(t1):
            continue
        hits.append(i)
    if len(hits) < 3:
        return
    for i in hits:
        L0, nk = cands[i][1]['level'], cands[i + 1][1]['nk']
        j = i + 1
        while j < n:
            ij = cands[j][1]
            if ij['level'] > L0 or (ij['level'] == L0 and ij.get('nk') in _CLAUSE_KINDS):
                j += 1
            else:
                break
        span = [cands[q][1] for q in range(i + 1, j)]
        if span and max(x['level'] for x in span) < 6:
            for x in span:
                x['level'] += 1


def _title_runs(cands):
    n = len(cands)
    i = 0
    while i < n - 1:
        e, info = cands[i]
        e2, info2 = cands[i + 1]
        t2 = ' '.join(l['text'] for l in e2['lines'])
        t1 = ' '.join(l['text'] for l in e['lines'])
        if info.get('nk') is None and info2.get('nk') in ('d1', 'roman', 'han', 'dpar', 'pnum', 'phan') \
                and info2['level'] == info['level'] and info['level'] < 6 and _FIRST_ORD_RE.match(t2) \
                and not TOC_TITLE_RE2.match(t1) and not is_caption_text(t1) \
                and _opens_after_content(cands, i):
            L0, nk = info['level'], info2['nk']
            j = i + 1
            while j < n:
                ij = cands[j][1]
                if ij['level'] > L0 or (ij['level'] == L0 and ij.get('nk') == nk):
                    j += 1
                else:
                    break
            span = [cands[q][1] for q in range(i + 1, j)]
            if max(x['level'] for x in span) < 6:
                for x in span:
                    x['level'] += 1
            i = j
            continue
        i += 1


def _stack_next(seq, q):
    if q + 1 >= len(seq):
        return False
    p, e = seq[q], seq[q + 1]
    if e.get('type') != 'text' or p.get('type') != 'text' or not (p.get('bbox') and e.get('bbox')):
        return False
    sz = max(l['size'] for l in p['lines'])
    gap = e['bbox'][1] - p['bbox'][3]
    ca, cb = (p['bbox'][0] + p['bbox'][2]) / 2, (e['bbox'][0] + e['bbox'][2]) / 2
    cent = abs(ca - cb) < 0.5 * sz
    if not 0 <= gap < (1.1 if cent else 0.8) * sz:
        return False
    al = abs(p['bbox'][0] - e['bbox'][0]) < 0.5 * sz or abs(p['bbox'][2] - e['bbox'][2]) < 0.5 * sz
    return (al or cent) and max(l['size'] for l in e['lines']) <= 1.05 * sz


def _leaf_runs(laid, cands, olmap, minrun=2):
    ids = {id(c[0]): c[1] for c in cands}
    seq = []

    def walk(es):
        for e in es:
            if e['type'] == 'box':
                walk(e['kids'])
            else:
                seq.append(e)
    for _, es, _ in laid:
        walk(es)
    n = len(seq)
    orph = []
    for i, e in enumerate(seq):
        info = ids.get(id(e))
        if info is None or info.get('nk') is not None or e.get('toc'):
            continue
        nx = seq[i + 1] if i + 1 < n else None
        ni = ids.get(id(nx)) if nx is not None else None
        if nx is not None and (ni is None or ni['level'] > info['level']):
            continue
        t = ' '.join(l['text'] for l in e['lines'])
        if len(t) > 120 or len(e['lines']) > 2 or _olkey(t) in olmap \
                or len({round(l['size']) for l in e['lines']}) > 1:
            continue
        orph.append(i)
    drop, k = set(), 0
    while k < len(orph):
        m = k
        while m + 1 < len(orph) and orph[m + 1] == orph[m] + 1:
            m += 1
        if m - k + 1 >= (minrun if min(ids[id(seq[q])]['level'] for q in orph[k:m + 1]) >= 3 else minrun + 1):
            drop.update(id(seq[q]) for q in orph[k:m + 1])
        k = m + 1
    if drop:
        for x in seq:
            if id(x) in drop:
                x['role'] = 'paragraph'
                x.pop('hinfo', None)
        cands[:] = [c for c in cands if id(c[0]) not in drop]
    return len(drop)


_LONE_KEEP = re.compile(r'^\s*[\(\[<（「『【①-⓿■-●※★☆▶▷•\-·*]')


def _lone_heads(laid, cands, olmap, body_size):
    ids = {id(c[0]): c[1] for c in cands}
    seq = []

    def walk(es):
        for e in es:
            if e['type'] == 'box':
                walk(e['kids'])
            else:
                seq.append(e)
    for _, es, _ in laid:
        walk(es)
    n = len(seq)
    drop = set()
    first = next((x for x in seq if x.get('type') == 'text' and (id(x) in ids or x.get('role') in ('paragraph', 'list item'))), None)
    first = first if first is not None and id(first) in ids else None
    for i, e in enumerate(seq):
        info = ids.get(id(e))
        if info is None or info.get('nk') is not None or e.get('toc') or 'level' not in info or e is first:
            continue
        nx = seq[i + 1] if i + 1 < n else None
        ni = ids.get(id(nx)) if nx is not None else None
        if nx is None or ni is None or 'level' not in ni or ni['level'] > info['level']:
            continue
        t = ' '.join(l['text'] for l in e['lines'])
        if len(t) > 120 or len(e['lines']) != 1 or _olkey(t) in olmap or _stack_next(seq, i)                 or _LONE_KEEP.match(t) or t.rstrip().endswith(('?', '？')):
            continue
        nw = len(t.split())
        if (info['size'] <= body_size * 1.12 and nw >= 2) or (nw >= 6 and not info.get('bold')):
            drop.add(id(e))
    if drop:
        for x in seq:
            if id(x) in drop:
                x['role'] = 'paragraph'
                x.pop('hinfo', None)
        cands[:] = [c for c in cands if id(c[0]) not in drop]
    return len(drop)


def _title_sublines(laid, cands, olmap):
    ids = {id(c[0]): c[1] for c in cands}
    seq = []

    def walk(es, p):
        for e in es:
            if e['type'] == 'box':
                walk(e['kids'], p)
            elif e['type'] != 'figure' and not e.get('fnote'):
                seq.append((p, e))
    for p, (_, es, _c) in enumerate(laid):
        walk(es, p)

    def cand(k):
        i = ids.get(id(seq[k][1])) if k < len(seq) else None
        return i if i is not None and 'level' in i else None

    def free(k):
        i = cand(k)
        return i is not None and i.get('nk') is None and not seq[k][1].get('toc') and _olkey(_head_text(seq[k][1])) not in olmap
    drop = []
    if _hc('pdfsubtitle') and len(seq) >= 3 and cand(0) and free(1) and cand(2) and cand(1)['size'] < cand(0)['size'] - 0.5 and cand(2)['level'] <= cand(1)['level'] \
            and len(seq[1][1]['lines']) <= 2:
        drop.append(seq[1][1])
    n = len(seq) - 1
    end = next((e for e in reversed(laid[-1][1]) if not e.get('fnote')), None) if laid else None
    if n >= 2 and end is not None and end['type'] != 'figure' and free(n) and any(p == seq[n][0] and not cand(k) for k, (p, _) in enumerate(seq[:n])):
        drop.append(seq[n][1])
    for e in drop:
        _drop_head(e, cands)


_CONT_END = re.compile(r"(?:[,\u3001\uff0c]|\s(?:or|and))\s*$", re.I)
_CONT_LOW = re.compile(r"^\(?[a-z][a-z'\u2019-]*\s+\S")


def _cont_heads(cands, olmap):
    drop = set()
    for blk, info in cands:
        if info.get('nk') is not None or blk.get('toc'):
            continue
        t = ' '.join(l['text'] for l in blk['lines']).strip()
        if not t or _olkey(t) in olmap:
            continue
        if _CONT_END.search(t) or (_CONT_LOW.match(t) and t.isascii() and len(t.split()) >= 4):
            drop.add(id(blk))
    if drop:
        for blk, _ in cands:
            if id(blk) in drop:
                blk['role'] = 'paragraph'
                blk.pop('hinfo', None)
        cands[:] = [c for c in cands if id(c[0]) not in drop]
    return len(drop)


def _always_under(cands, k, up, size_of):
    seen = False
    for _, info in cands:
        if info['key'] == up:
            seen = True
        elif info['key'] == k:
            if not seen:
                return False
        elif size_of(info['key']) > size_of(up) + 0.35:
            seen = False
    return True


def assign_levels(cands, outline, n_pages=10):
    olmap = outline_map(outline)
    if not cands:
        return
    rep = _size_buckets([info['size'] for _, info in cands])
    by_nk = collections.defaultdict(list)
    for blk, info in cands:
        if info['nk'] and not (info.get('boxlabel') and _hc('pdfboxhead')):
            by_nk[(info['nk'], round(rep[info['size']] / 3))].append(rep[info['size']])
    fam_rec = {NUM_FAMILY.get(k[0]) for k, v in by_nk.items() if len(v) >= 2}
    nk_size = {k: median(v) for k, v in by_nk.items() if len(v) >= 2 or (NUM_FAMILY.get(k[0]) in fam_rec and NUM_FAMILY.get(k[0]))}
    cnt = collections.Counter()
    for blk, info in cands:
        if info['nk'] and (info['nk'], round(rep[info['size']] / 3)) in nk_size and not (info.get('boxlabel') and _hc('pdfboxhead')):
            info['key'] = ('N', info['nk'], round(rep[info['size']] / 3))
        else:
            if info.get('boxlabel') and _hc('pdfboxhead'):
                info['key'] = ('S', rep[info['size']], info['bold'], 'bx')
            elif info.get('itlabel') and _hc('pdfitlevel'):
                info['key'] = ('S', rep[info['size']], info['bold'], 'it')
            else:
                info['key'] = ('S', rep[info['size']], info['bold'])
        cnt[info['key']] += 1

    def size_of(k):
        return nk_size[(k[1], k[2])] if k[0] == 'N' else k[1]

    def sort_key(k):
        return (-round(size_of(k) * 2) / 2, 0 if (k[0] == 'N' or k[2]) else 1, NUM_RANK.get(k[1], 99) if k[0] == 'N' else 50)
    order = sorted(cnt, key=sort_key)
    for fam in set(NUM_FAMILY.values()):
        slots = [i for i, k in enumerate(order) if k[0] == 'N' and NUM_FAMILY.get(k[1]) == fam]
        numbered = sorted([order[i] for i in slots], key=lambda k: (NUM_RANK.get(k[1], 99), -size_of(k)))
        for i, k in zip(slots, numbered):
            order[i] = k
    frequent = [k for k in order if cnt[k] >= 2 or n_pages <= 3] or order
    lvl, shift = {}, 0
    if order[0] not in frequent:
        lvl[order[0]] = 1
        shift = 1
        _tk = cands[0][1]['key']
        if _tk not in frequent and _tk not in lvl and size_of(_tk) >= size_of(frequent[0]) + 1.0:
            lvl[_tk] = 1
    cur, prev = shift, None
    for k in frequent:
        if prev is None:
            cur += 1
        elif size_of(k) < size_of(prev) - 1.0:
            cur += 1
        elif (size_of(k) <= size_of(prev) - 0.4 and cnt[k] >= 2 and cnt[prev] >= 2 and k[0] == prev[0] == 'S' and k[2] == prev[2] and len(k) == len(prev) == 3
              and _hc('pdfhalfpt') and _always_under(cands, k, prev, size_of)):
            cur += 1
        elif (prev[0] == 'N' and k[0] == 'N' and _hc('pdfladder') and NUM_RANK.get(prev[1], 99) <= 10
              and 11 <= NUM_RANK.get(k[1], 99) <= 13):
            cur += 1
        if prev is not None and k[0] == 'N':
            fam = [lvl[f] for f in lvl if f[0] == 'N' and f[1] != k[1] and NUM_FAMILY.get(f[1]) == NUM_FAMILY.get(k[1])]
            if fam and cur <= max(fam):
                cur = max(fam) + 1
        lvl[k] = cur
        prev = k
    for k in order:
        if k in lvl:
            continue
        if k[0] == 'N':
            fam = [f for f in frequent if f[0] == 'N' and NUM_FAMILY.get(f[1]) == NUM_FAMILY.get(k[1])
                   and NUM_RANK.get(f[1], 99) < NUM_RANK.get(k[1], 99)]
            if fam:
                lvl[k] = max(lvl[f] for f in fam) + 0.5
                continue
        cand = [f for f in frequent if size_of(f) <= size_of(k)]
        lvl[k] = lvl[cand[0]] if cand else len(frequent) + shift
    if _hc('pdfitlevel'):
        for k in [k for k in lvl if k[0] == 'S' and len(k) > 3]:
            up = [lvl[f] for f in lvl if f[0] == 'S' and f != k and size_of(f) >= size_of(k) - 0.01 and (f[2] or size_of(f) > size_of(k) + 0.01)]
            if up and lvl[k] <= max(up):
                lvl[k] = max(up) + 0.5
    if _hc('pdfboxhead'):
        for k in [k for k in lvl if k[0] == 'S' and len(k) > 3 and k[3] == 'bx']:
            up = [lvl[f] for f in lvl if f[0] == 'S' and f != k and (len(f) < 4 or f[3] != 'bx') and size_of(f) >= size_of(k) - 0.01
                  and (f[2] or size_of(f) > size_of(k) + 0.01)]
            if up and lvl[k] <= max(up):
                lvl[k] = max(up) + 0.5
    matched = []
    for blk, info in cands:
        info['level'] = lvl[info['key']]
        if olmap:
            ol = olmap.get(_olkey(' '.join(l['text'] for l in blk['lines'])))
            if ol:
                matched.append((info, ol))
    consistent_outline = False
    if len(matched) >= 3:
        top = max(rep[info['size']] for info, _ in matched)
        base = 1 if any(rep[info['size']] > top for _, info in cands) else 0
        votes = collections.defaultdict(collections.Counter)
        for info, ol in matched:
            votes[info['key']][ol + base] += 1
        voted = [votes[k].most_common(1)[0][0] for k in order if k in votes]
        consistent = (len(set(voted)) >= 2 and all(a <= b for a, b in zip(voted, voted[1:]))
                      and len({ol for _, ol in matched}) >= 2)
        if (not consistent and len({ol for _, ol in matched}) >= 2 and len(matched) >= max(3, 0.5 * len(cands))
                and max(size_of(k) for k in votes) - min(size_of(k) for k in votes) <= 1.0):
            consistent = True
        consistent_outline = consistent
        if consistent:
            key_lvl, cur = {}, base
            for k in order:
                if k in votes:
                    key_lvl[k] = votes[k].most_common(1)[0][0]
                    cur = key_lvl[k]
                else:
                    key_lvl[k] = cur + 1
            for blk, info in cands:
                info['level'] = key_lvl[info['key']]
            for info, ol in matched:
                info['level'] = ol + base
            if base and _hc('pdftitleroot'):
                t0 = cands[0][1]
                if rep[t0['size']] > top and not any(t0 is info for info, _ in matched):
                    t0['level'] = 1
                    for _, i1 in cands[1:4]:
                        if rep[i1['size']] != rep[t0['size']] or i1['bold'] != t0['bold'] or i1['nk'] or any(i1 is info for info, _ in matched):
                            break
                        i1['level'] = 1
    if not consistent_outline:
        _contextual_levels(cands, lvl)
        for _, info in cands:
            info['level'] = info.pop('depth')
    used = sorted({info['level'] for _, info in cands})
    ren = {v: min(6, i + 1) for i, v in enumerate(used)}
    for _, info in cands:
        info['level'] = ren[info['level']]


def _repeat_rank(cands, lvl):
    first = {}
    for i, (blk, info) in enumerate(cands):
        nxt = cands[i + 1][1] if i + 1 < len(cands) else None
        k = _olkey(' '.join(l['text'] for l in blk['lines']))
        info.pop('rr', None)
        if len(k) < 4:
            continue
        r = lvl[info['key']]
        if k in first and first[k] < r and nxt is not None and nxt['nk'] in STRUCT_KINDS and NUM_RANK.get(nxt['nk'], 99) <= NUM_RANK['article']:
            info['rr'] = first[k]
        else:
            first.setdefault(k, r)


def _rk(info, lvl):
    return info.get('rr', lvl[info['key']])


def _contextual_levels(cands, lvl):
    main = [c for c in cands if not c[1].get('tab')]
    _contextual_levels_core(main, lvl)
    cur, tabd = 0, None
    for blk, info in cands:
        if info.get('tab'):
            if tabd is None:
                tabd = cur + 1
            info['depth'] = tabd
        else:
            cur, tabd = info['depth'], None


def _contextual_levels_core(cands, lvl):
    _repeat_rank(cands, lvl)
    stack = []
    for blk, info in cands:
        r = _rk(info, lvl)
        while stack and stack[-1] >= r:
            stack.pop()
        info['depth'] = len(stack) + 1
        stack.append(r)
    _unify_structural_depths(cands, lvl)
    last = {}
    for i, (blk, info) in enumerate(cands):
        if 'rr' in info:
            k = _olkey(' '.join(l['text'] for l in blk['lines']))
            j = last.get(k)
            if j is not None and info['depth'] <= cands[j][1]['depth'] and all(
                    c[1]['depth'] > cands[j][1]['depth'] for c in cands[j + 1:i]):
                info['depth'] = cands[j][1]['depth'] + 1
        last[_olkey(' '.join(l['text'] for l in blk['lines']))] = i
    for (b1, i1), (b2, i2) in zip(cands, cands[1:]):
        x, y = b1['bbox'], b2['bbox']
        if not (lvl[i2['key']] < lvl[i1['key']] and i2['size'] > i1['size']):
            continue
        h = min(x[3] - x[1], y[3] - y[1])
        same_row = min(x[3], y[3]) - max(x[1], y[1]) >= 0.6 * h and 0 <= y[0] - x[2] <= 12 * i1['size']
        stacked = 0 <= y[1] - x[3] <= 0.8 * i1['size'] and min(x[2], y[2]) - max(x[0], y[0]) > 0
        if same_row or stacked:
            i1['depth'] = i2['depth']


STRUCT_KINDS = ('part', 'chapter', 'section', 'subsec', 'article', 'chapnum')


def _unify_structural_depths(cands, lvl):
    seen = collections.defaultdict(collections.Counter)
    for blk, info in cands:
        if info['nk'] in STRUCT_KINDS:
            seen[info['nk']][info['depth']] += 1
    kinds = [k for k in sorted(seen, key=lambda k: NUM_RANK.get(k, 99)) if sum(seen[k].values()) >= 3]
    if not any(len(seen[k]) >= 2 for k in kinds):
        return
    U, prev = {}, 0
    for k in kinds:
        tot = sum(seen[k].values())
        U[k] = max(min(d for d, c in seen[k].items() if c >= 0.25 * tot), prev + 1)
        prev = U[k]
    stack, pos = [], []
    for blk, info in cands:
        r = _rk(info, lvl)
        while stack and stack[-1] >= r:
            stack.pop()
        pos.append(len(stack))
        stack.append(r)
    n = len(cands)
    orig = [info['depth'] for _, info in cands]
    title_lvl1 = sum(1 for _, c in cands if c['depth'] == 1) <= 3
    want = [None] * n
    for i in range(n):
        nk = cands[i][1]['nk']
        if nk in U:
            want[i] = U[nk]
            continue
        for j in range(i + 1, n):
            if pos[j] <= pos[i]:
                break
            if cands[j][1]['nk'] in U:
                want[i] = U[cands[j][1]['nk']] - (pos[j] - pos[i])
                if title_lvl1:
                    want[i] = max(want[i], 2)
                break
    stack = []
    for i, (blk, info) in enumerate(cands):
        while len(stack) > pos[i]:
            stack.pop()
        nk_i = info['nk']
        shift = stack[-1][0] if stack else 0
        if want[i] is not None and 1 <= want[i] < orig[i]:
            floor = stack[-1][1] + 1 if stack and (stack[-1][2] or (_hc('pdfunifloor') and nk_i not in U)) else 1
            w = max(want[i], floor)
            shift = w - orig[i] if w < orig[i] else (stack[-1][0] if stack else 0)
        elif want[i] is not None and want[i] >= orig[i]:
            shift = 0
        info['depth'] = max(1, orig[i] + shift)
        stack.append((shift, info['depth'], want[i] is not None and nk_i not in U and 1 <= want[i] < orig[i]))


CURP=[0]
def _olkey(t):
    t = unicodedata.normalize('NFKC', t)
    t = re.sub(r'^\s*(?:(?:\d+(?:\.\d+)*\.?|[IVXivx]+\.|[IVX]+(?=\s))\s*|제\s*\d+\s*[편장절관조]\s*)', '', t)
    return re.sub(r'\W+', '', t).lower()


def outline_map(outline):
    olmap = {}
    for lvl, title, *_ in outline:
        key = _olkey(title)
        if key and len(key) >= 2 and key not in olmap:
            olmap[key] = lvl
    return olmap


def pdf_bbox(b, H):
    return [round(b[0], 3), round(H - b[3], 3), round(b[2], 3), round(H - b[1], 3)]


_LEADER_RE = re.compile(r'\s*(?:[.\u2026\u00b7]\s?){6,}\s*(?=(?:\d{1,4}|[ivxlc]{1,6})(?:\s|$))')


def esc(t):
    return html.escape(t, quote=False)


class Builder:
    def __init__(self, pages, lex, n_pages):
        self.pages = pages
        self.lex = lex
        self.next_id = 1
        self.n_pages = n_pages

    def nid(self):
        i = self.next_id
        self.next_id += 1
        return i

    def text_of(self, lines):
        t = self.lex.join_lines(lines)
        return _LEADER_RE.sub(' ... ', t) if _hc('pdfleader') and ('....' in t or '. . . .' in t or '\u2026\u2026' in t or '\u00b7\u00b7\u00b7\u00b7' in t) else t

    def text_el(self, blk, pno, H, typ, extra=None):
        lines = blk['lines']
        el = {'type': typ, 'id': self.nid(), 'page number': pno, 'bounding box': pdf_bbox(blk['bbox'], H),
              'font': lines[0].get('font', ''), 'font size': lines[0].get('size', 0),
              'text color': lines[0].get('color', '[0.0]'), 'content': self.text_of(lines)}
        if extra:
            el.update(extra)
        return el

    def table_el(self, t, pno, H):
        rows = {}
        for c in t['cells']:
            rows.setdefault(c['r'], []).append(c)
        jrows = []
        for r in sorted(rows):
            jcells = []
            for c in sorted(rows[r], key=lambda c: c['c']):
                kids = []
                for p in c.get('paras', []):
                    if not p:
                        continue
                    txt = self.lex.join_lines(p)
                    mk = item_marker(txt)
                    kids.append({'type': 'list item' if mk else 'paragraph', 'id': self.nid(), 'page number': pno,
                                 'bounding box': pdf_bbox(union_all(l['bbox'] for l in p), H),
                                 'font': p[0].get('font', ''), 'font size': p[0].get('size', 0), 'content': txt})
                for sub in c.get('tables', []):
                    kids.append(self.table_el(sub, pno, H))
                cb = c['bbox']
                for fb in t.get('cell_figs', []):
                    cx, cy = (fb[0] + fb[2]) / 2, (fb[1] + fb[3]) / 2
                    if cb[0] <= cx <= cb[2] and cb[1] <= cy <= cb[3]:
                        W = t.get('_pw')
                        im = {'type': 'image', 'id': self.nid(), 'page number': pno, 'bounding box': pdf_bbox(fb, H),
                              'image kind': 'raster', 'content': '', '_top': fb[1],
                              '_rel': '%.3f,%.3f,%.3f,%.3f' % (max(0, fb[0] / W), max(0, fb[1] / H), min(1, fb[2] / W), min(1, fb[3] / H)) if W else None}
                        at = len(kids)
                        for i, k in enumerate(kids):
                            kt = k.get('_top', H - k['bounding box'][3] if k.get('bounding box') else 0)
                            if kt > fb[1]:
                                at = i
                                break
                        kids.insert(at, im)
                jcells.append({'type': 'table cell', 'id': self.nid(), 'page number': pno,
                               'bounding box': pdf_bbox(c['bbox'], H), 'row number': c['r'] + 1,
                               'column number': c['c'] + 1, 'row span': c['rs'], 'column span': c['cs'],
                               'is_header': bool(c.get('header')), 'kids': kids})
            jrows.append({'type': 'table row', 'row number': r + 1, 'id': self.nid(), 'cells': jcells})
        return {'type': 'table', 'id': self.nid(), 'page number': pno, 'bounding box': pdf_bbox(t['bbox'], H),
                'number of rows': t['nrows'], 'number of columns': t['ncols'], 'table kind': t.get('kind', ''),
                'rows': jrows, '_hweak': bool(t.get('_hweak'))}


def toc_rows(page):
    out = []
    W, H = page['w'], page['h']
    segs = page['segs']
    if not segs:
        return out
    right = max(s['bbox'][2] for s in segs)
    for s in segs:
        b = s['bbox']
        if not (re.match(r'^\d{1,4}$', s['text']) and b[0] > 0.6 * W and b[2] >= 0.85 * right):
            continue
        row = [o for o in segs if o is not s and min(o['bbox'][3], b[3]) - max(o['bbox'][1], b[1]) > 0]
        if any(o['bbox'][0] >= b[2] for o in row):
            continue
        left = [o for o in row if o['bbox'][2] < b[0]]
        if not left or any(re.match(r'^[\d.,%\-]{1,9}$', o['text']) for o in left):
            continue
        out.append((b[1], b[3]))
    return out


def toc_page_styles(elems, toc):
    flat = []

    def rec(es):
        for e in es:
            if e['type'] == 'box':
                rec(e['kids'])
            elif e['type'] == 'text':
                flat.append(e)
    rec(elems)
    rows = []
    for e in flat:
        t = ' '.join(l['text'] for l in e['lines'])
        if TOC_RE.search(t):
            rows.append(e)
        elif toc and len(e['lines']) == 1:
            cy = (e['bbox'][1] + e['bbox'][3]) / 2
            if any(a - 1 <= cy <= b + 1 for a, b in toc) and not re.match(r'^\d{1,4}$', t.strip()):
                rows.append(e)
    if len(rows) < 4:
        return None, None
    styles = [(max(l['size'] for l in e['lines']), min(l.get('weight', 400) for l in e['lines'])) for e in rows]
    if _hc('pdftocmulti'):
        ys = sorted((e['bbox'][1], e['bbox'][3]) for e in rows)
        gaps = [b[0] - a[1] for a, b in zip(ys, ys[1:])]
        pitch = median([b[1] - a[1] for a, b in zip(ys, ys[1:]) if b[1] > a[1]] or [12])
        spans, lo, hi = [], ys[0][0], ys[0][1]
        for (y0, y1), g in zip(ys[1:], gaps):
            if g > max(3 * pitch, 40):
                spans.append((lo, hi))
                lo = y0
            hi = max(hi, y1)
        spans.append((lo, hi))
        return styles, spans
    return (styles, (min(e['bbox'][1] for e in rows), max(e['bbox'][3] for e in rows)))


def _toc_label_span(span, prev_toc):
    if not span:
        return None
    if isinstance(span, list):
        return [((-1e9 if prev_toc and i == 0 and a < 160 else a), b) for i, (a, b) in enumerate(span)]
    return (-1e9 if prev_toc else span[0], span[1])


BODY_COLOR = [None]
SYM_BULLET_STYLES = [set()]


def _sym_bullet_styles(raw):
    per = collections.defaultdict(lambda: collections.defaultdict(int))
    tot = collections.Counter()
    for pg in raw:
        for s in pg['segs']:
            t = s['text'].lstrip()
            k = (round(s['size'] * 2) / 2, s.get('weight', 400))
            tot[k] += 1
            if t and (PUA_RE.match(t[0]) or PLAIN_BULLET_RE.match(t[0])) and t[1:].strip():
                per[k][pg['pno']] += 1
    out = set()
    for k, pages in per.items():
        n = sum(pages.values())
        if n < 4:
            continue
        if sum(v for v in pages.values() if v >= 2) >= 0.5 * n or n >= 0.4 * tot[k]:
            out.add(k)
    return out
PREV_TOC = [False]
STATUTE = [False]
PREV_TAIL = [[]]


def _style(l):
    return (round(l.get('size', 0)), l.get('weight', 400) >= 600, l.get('font', ''), l.get('color', ''))


def _prev_sibling(elems, i, e, mkind):
    ctx = elems[max(0, i - 20):i]
    if i < 20:
        ctx = PREV_TAIL[0] + ctx
    sz = e['lines'][0]['size']
    for pv in reversed(ctx):
        if pv['type'] in ('table', 'figure'):
            continue
        if pv['type'] != 'text':
            break
        if pv['bbox'][3] > e['bbox'][1] + 1 and pv in elems:
            continue
        if pv['bbox'][0] > e['bbox'][0] + 0.8 * sz:
            continue
        if (pv.get('role') in ('list item', 'heading') and pv.get('mkind', marker_kind(list_marker(
                ' '.join(l['text'] for l in pv['lines']).strip()))) == mkind
                and abs(pv['bbox'][0] - e['bbox'][0]) <= 1.5 * sz):
            return pv
        return None
    return None


def _list_sibling_before(elems, i, e, mkind):
    pv = _prev_sibling(elems, i, e, mkind)
    return pv is not None and pv.get('role') == 'list item'


def _heads_a_series(elems, i, e, mkind):
    pv = _prev_sibling(elems, i, e, mkind)
    if pv is not None:
        return pv.get('role') == 'heading'
    ctx = elems[max(0, i - 3):i]
    if i < 3:
        ctx = PREV_TAIL[0][-3:] + ctx
    for q in reversed(ctx):
        if q['type'] != 'text':
            continue
        return q.get('role') == 'heading' and q['bbox'][0] <= e['bbox'][0] + 0.5 * e['lines'][0]['size']
    return False


def lines_same_style(a, b):
    return _style(a['lines'][0]) == _style(b['lines'][0])


def _fragment_children(elems, i, e, nxt):
    sz = e['lines'][0]['size']
    kids = []
    for x in elems[i + 1:]:
        if x['type'] != 'text':
            break
        if x['bbox'][0] < e['bbox'][0] + 0.5 * sz:
            break
        kids.append(x)
    if len(kids) < (1 if _hc('pdffragkids') else 2):
        return False
    for x in kids:
        t = ' '.join(l['text'] for l in x['lines']).strip()
        if len(x['lines']) != 1 or SENT_END_RE.search(t) or len(t) > 40:
            return False
    return True


def _label_with_children(elems, i, e, text, mk):
    if len(e['lines']) != 1 or len(text) > 40 or marker_kind(mk) is None:
        return False
    paren = marker_kind(mk).endswith(')')
    if marker_kind(mk).startswith(('bullet', 'circ', 'pnum', 'phan', 'plat')):
        return False
    if paren and not _heads_a_series(elems, i, e, marker_kind(mk)):
        return False
    body = text[len(mk):]
    if any(ch in body for ch in ':;,') or SENT_END_RE.search(text) or body.rstrip().endswith('.'):
        return False
    sz = e['lines'][0]['size']
    if marker_kind(mk) == 'num.' and _hc('pdfrestart1'):
        ph = next((x for x in reversed((PREV_TAIL[0] if i < 20 else []) + elems[max(0, i - 40):i]) if x['type'] == 'text' and x.get('role') == 'heading'), None)
        hi = (ph or {}).get('hinfo') or {}
        if hi.get('nk') in ('d1', 'd2', 'd3') and (hi.get('size', 0) >= sz + 0.8 or max(l.get('weight', 400) for l in ph['lines']) >= e['lines'][0].get('weight', 400) + 150):
            return False
    nxt = None
    for j in range(i + 1, min(len(elems), i + 4)):
        x = elems[j]
        if x['type'] != 'text':
            if x['type'] in ('table', 'figure', 'box'):
                return False
            continue
        if x['bbox'][1] < e['bbox'][3] - 1:
            continue
        nxt = x
        break
    pv = _prev_sibling(elems, i, e, marker_kind(mk))
    if nxt is None:
        return (i == len(elems) - 1 and pv is not None and pv.get('role') == 'heading')
    nm = list_marker(' '.join(l['text'] for l in nxt['lines']).strip())
    if not nm or marker_kind(nm) == marker_kind(mk) or not _marker_is_initial(nm):
        return False
    if nxt['bbox'][0] < e['bbox'][0] + 0.5 * sz:
        return False
    if (paren or _hc('pdffragkids')) and lines_same_style(e, nxt) and _fragment_children(elems, i, e, nxt):
        return False
    if is_bullet_char(nm[0]) and lines_same_style(e, nxt):
        return False
    for j in range(i + 1, min(len(elems), i + 14)):
        x = elems[j]
        if x['type'] != 'text' or x['bbox'][1] < e['bbox'][3] - 1:
            continue
        xt = ' '.join(l['text'] for l in x['lines']).strip()
        xm = list_marker(xt)
        if x.get('role') == 'heading' or not xm or marker_kind(xm) != marker_kind(mk) or abs(x['bbox'][0] - e['bbox'][0]) > 0.5 * sz:
            continue
        if SENT_END_RE.search(xt) or len(x['lines']) > 1 or len(xt) - len(xm) > 40:
            return False
    if pv is not None and pv.get('role') != 'heading':
        return False
    ctx = elems[max(0, i - 6):i]
    if i < 6:
        ctx = PREV_TAIL[0][-6:] + ctx
    for pv in reversed(ctx):
        if pv['type'] != 'text':
            continue
        if pv['bbox'][1] < e['bbox'][3] - 1 and pv['bbox'][3] > e['bbox'][1]:
            continue
        if pv.get('role') == 'list item' and pv['bbox'][0] < e['bbox'][0] - 0.5 * sz:
            return False
        break
    return True


def numbered_title(elems, i, e, body_size=10.0, body_weight=400, page_body=None):
    lines = e['lines']
    text = ' '.join(l['text'] for l in lines).strip()
    mk = list_marker(text)
    nk = numbering_kind(text)
    if not mk or is_bullet_char(mk[0]) or len(lines) > 2 or len(text) > 60 or SENT_END_RE.search(text):
        return None
    if page_body:
        body_size = page_body
    if _label_with_children(elems, i, e, text, mk):
        return {'size': max(l['size'] for l in lines), 'bold': lines[0].get('weight', 400) >= 600,
                'nk': None if marker_kind(mk).endswith(')') else (nk or marker_kind(mk))}
    for q in range(i - 1, max(-1, i - 7), -1):
        pe = elems[q]
        if pe['type'] != 'text':
            continue
        if pe.get('role') == 'heading':
            break
        if pe.get('role') == 'list item' and pe.get('mkind') == marker_kind(mk):
            return None
        if pe.get('role') == 'list item':
            break
    if _list_sibling_before(elems, i, e, marker_kind(mk)):
        return None
    nxt = None
    j = i
    for j in range(i + 1, min(len(elems), i + 7)):
        if elems[j]['type'] == 'text':
            if elems[j]['bbox'][1] < e['bbox'][3] - 1:
                continue
            if _hc('pdfunit') and len(elems[j]['lines']) == 1 and UNIT_NOTE_RE.match(elems[j]['lines'][0]['text']):
                continue
            nxt = elems[j]
            break
        if elems[j]['type'] in ('table', 'figure', 'box'):
            if elems[j]['bbox'][3] <= e['bbox'][1]:
                continue
            break
    chip = False
    if nxt is not None and _light(nxt['lines'][0].get('color')):
        nxt, chip = None, True
    if nxt is None:
        l0 = lines[0]
        right = max(x['bbox'][2] for x in elems if x['type'] in ('text', 'table', 'box', 'figure'))
        last = (i == len(elems) - 1 and len(lines) == 1 and not any(ch in text[len(mk):] for ch in ':.,;')
                and not marker_kind(mk).startswith(('circ', 'pnum', 'phan', 'plat'))
                and (e['bbox'][2] <= e['bbox'][0] + 0.8 * (right - e['bbox'][0])
                     or l0.get('size', 0) >= body_size * 1.1))
        if (j > i or i == len(elems) - 1) and (last or chip or elems[j]['type'] in ('table', 'figure', 'box')) and (
                l0.get('weight', 400) >= body_weight + 150 or l0.get('size', 0) >= body_size * 1.1
                or (BODY_COLOR[0] and l0.get('color') != BODY_COLOR[0] and l0.get('size', 0) >= body_size)
                or (i < len(elems) - 1 and elems[j]['type'] == 'table' and len(lines) == 1 and len(text) <= 24
                    and not any(ch in text[len(mk):] for ch in ':.,;'))):
            return {'size': max(l['size'] for l in lines), 'bold': l0.get('weight', 400) >= 600,
                    'nk': nk or marker_kind(mk)}
        return None
    nt = nxt['lines'][0]['text']
    if marker_kind(list_marker(nt)) == marker_kind(mk):
        return None
    s0, s1 = _style(lines[0]), _style(nxt['lines'][0])
    chain = False
    m0 = re.match(r'^\(?(\d+)', text)
    if m0 and s0 == s1 and BODY_COLOR[0] and s0[3] != BODY_COLOR[0] and s0[0] >= round(body_size):
        chain = bool(re.match(r'^\(?%s\s*[-.]\s*\d' % m0.group(1), nt))
    if not chain and (s0 == s1 or s0[0] < s1[0]):
        return None
    if s0[:3] == s1[:3] and BODY_COLOR[0] and s0[3] == BODY_COLOR[0]:
        return None
    accent = bool(BODY_COLOR[0]) and s0[3] != BODY_COLOR[0] and s1[3] == BODY_COLOR[0] and s0[0] >= s1[0]
    if len(' '.join(l['text'] for l in nxt['lines'])) < len(text) and not accent and not chain:
        return None
    return {'size': max(l['size'] for l in lines), 'bold': s0[1], 'nk': nk or marker_kind(mk)}


def _leads_content(elems, i, e, after=()):
    n = sum(len(l['text']) for l in e['lines'])
    seq = list(elems[i + 1:i + 3])
    if len(seq) < 2:
        h = e['bbox'][3] - e['bbox'][1]
        seq += [x for x in list(after)[:2 - len(seq)] if 0 <= x['bbox'][1] - e['bbox'][3] <= 2 * h + 1]
    elems = [None] * (i + 1) + seq
    for j in range(i + 1, len(elems)):
        x = elems[j]
        if x['type'] in ('table', 'figure', 'box'):
            return True
        if x['type'] == 'text':
            if x['bbox'][1] < e['bbox'][3] - 1:
                continue
            m = sum(len(l['text']) for l in x['lines'])
            if m >= 1.5 * n or len(x['lines']) >= 2:
                return True
            return j + 1 < len(elems) and elems[j + 1]['type'] in ('table', 'figure', 'box')
    return False


def _beside_value(elems, i, e):
    n = sum(len(l['text']) for l in e['lines'])
    b = e['bbox']
    for j in range(max(0, i - 2), min(len(elems), i + 3)):
        x = elems[j]
        if j == i or x['type'] not in ('text', 'box'):
            continue
        xb = x['bbox']
        if xb[0] >= b[2] and min(b[3], xb[3]) - max(b[1], xb[1]) > 0.5 * (b[3] - b[1]):
            m = sum(len(l['text']) for l in x['lines']) if x['type'] == 'text' else 99
            if m >= n:
                return True
    return False


def _field_row(elems, i, e):
    b = e['bbox']
    vals = []
    for j in range(max(0, i - 3), min(len(elems), i + 4)):
        x = elems[j]
        if j == i or x['type'] != 'text':
            continue
        xb = x['bbox']
        if xb[0] >= b[2] and min(b[3], xb[3]) - max(b[1], xb[1]) > 0.5 * (b[3] - b[1]):
            vals.append(x)
    if not vals or not all(len(x['lines']) == 1 and len(x['lines'][0]['text'].strip()) <= 25 for x in vals):
        return False
    return len(' '.join(l['text'] for l in e['lines']).strip()) <= max(len(x['lines'][0]['text'].strip()) for x in vals)


def _colour_run(elems, i, e):
    col = e['lines'][0].get('color')
    for j in (i - 1, i + 1):
        if 0 <= j < len(elems) and elems[j]['type'] == 'text' and elems[j].get('lines') \
                and elems[j]['lines'][0].get('color') == col \
                and not (elems[j]['bbox'][1] < e['bbox'][3] - 1 and elems[j]['bbox'][3] > e['bbox'][1] + 1) \
                and (len(elems[j]['lines']) >= 2 or sum(len(l['text']) for l in elems[j]['lines']) > 50
                     or min(abs(elems[j]['bbox'][1] - e['bbox'][3]), abs(e['bbox'][1] - elems[j]['bbox'][3]))
                     <= e['bbox'][3] - e['bbox'][1]):
            return True
    return False


def _is_first_marker(mk):
    c = re.sub(r'[^\w\u2460-\u24ff\u3200-\u32ff\u2160-\u217f]', '', mk or '')[:1]
    return not c or c in '1aA가ㄱⅠⅰ①⑴' or not (c.isalnum() or '\u2460' <= c <= '\u32ff')


def _tab_label(elems, i, e, after=()):
    b = e['bbox']
    h = b[3] - b[1]
    w = b[2] - b[0]
    if i + 1 < len(elems):
        u = elems[i + 1]
    elif after:
        u = after[0]
    else:
        return False
    if u['type'] not in ('box', 'text') or not u.get('bbox'):
        return False
    ub = u['bbox']
    if ub[1] < b[1] - 0.5 * h or ub[1] > b[3] + 1.5 * h:
        return False
    if abs(ub[0] - b[0]) > 1.5 * h and not (u['type'] == 'text' and ub[0] > b[0]):
        return False
    if ub[0] > b[2]:
        return False
    if (ub[2] - ub[0]) < 1.25 * w + 3 * h:
        return False
    def _nl(x):
        if x['type'] == 'text':
            return len(x.get('lines', ()))
        return sum(_nl(k) for k in x.get('kids', ()) if k['type'] in ('text', 'box'))
    return _nl(u) >= 4 or (u['type'] == 'text' and i + 2 < len(elems) and elems[i + 2]['type'] == 'text'
                           and _nl(u) + _nl(elems[i + 2]) >= 4)


def _on_tab(frame, i, e):
    if not frame or i != 0 or len(e['lines']) != 1:
        return False
    h = e['bbox'][3] - e['bbox'][1]
    return abs(e['bbox'][1] - frame[1]) <= 0.35 * h and e['bbox'][0] <= frame[0] + 3 * h


def _scoped_label(elems, i, e, body_size, body_bold, page_body, before):
    if i + 1 >= len(elems) or elems[i + 1]['type'] not in ('box', 'text'):
        return False
    u = elems[i + 1]
    if u['bbox'][1] < e['bbox'][3] - 1 and u['bbox'][0] >= e['bbox'][2]:
        return False
    pv = elems[i - 1] if i > 0 else before
    if pv is not None and pv['type'] == 'text' and len(pv.get('lines', ())) <= 2 \
            and 0 <= e['bbox'][1] - pv['bbox'][3] <= 4 * (e['bbox'][3] - e['bbox'][1]):
        _nz = lambda t: re.sub(r'[\s\W_]+', '', t)
        lt = _nz(' '.join(l['text'] for l in e['lines']))
        if lt and lt in _nz(' '.join(l['text'] for l in pv['lines'])):
            return False
    def _nlines(x):
        if x['type'] == 'text':
            return len(x.get('lines', ()))
        return sum(_nlines(k) for k in x.get('kids', ()) if k['type'] in ('text', 'box'))
    if _nlines(u) < 4:
        return False
    k = i + 2
    _u0 = ''
    if u['type'] == 'text' and u.get('lines'):
        _u0 = u['lines'][0]['text']
    elif u['type'] == 'box':
        _t = [x for x in u.get('kids', ()) if x['type'] == 'text' and x.get('lines')]
        _u0 = _t[0]['lines'][0]['text'] if _t else ''
    _uk = {marker_kind(list_marker(_u0))} if list_marker(_u0) else set()
    def _own(x):
        mk = list_marker(x['lines'][0]['text'])
        if marker_kind(mk) in _uk or _is_first_marker(mk):
            _uk.add(marker_kind(mk))
            return True
        return False
    while k < len(elems) and elems[k]['type'] == 'text' and elems[k].get('lines') \
            and list_marker(elems[k]['lines'][0]['text']) and elems[k]['bbox'][0] >= e['bbox'][0] - 1 \
            and _own(elems[k]) \
            and not heading_candidate(elems[k], body_size, body_bold, page_body):
        k += 1
    if k >= len(elems):
        return True
    n = elems[k]
    if n['type'] != 'text':
        return True
    if not n.get('lines'):
        return True
    if len(n['lines']) == 1 and not list_marker(n['lines'][0]['text']) and n['bbox'][0] >= e['bbox'][0] - 1:
        return True
    c = n['lines'][0].get('color')
    if c and _light(c) and len(n['lines']) == 1:
        return True
    return bool(heading_candidate(n, body_size, body_bold, page_body) or numbered_title(elems, k, n, body_size, body_bold, page_body))


def _join_toc_rows(elems):
    i = 1
    while i < len(elems):
        e, p = elems[i], elems[i - 1]
        if e['type'] == 'box':
            _join_toc_rows(e['kids'])
        if (e['type'] == 'text' and p['type'] == 'text' and e.get('toc') and p.get('toc') and len(e['lines']) == 1
                and len(p['lines']) == 1 and re.match(r'^\d{1,4}$', e['lines'][0]['text'].strip())
                and not re.match(r'^\d{1,4}$', p['lines'][0]['text'].strip())
                and min(e['bbox'][3], p['bbox'][3]) - max(e['bbox'][1], p['bbox'][1]) > 0.5 * (e['bbox'][3] - e['bbox'][1])):
            p['lines'] = [dict(p['lines'][0], text=p['lines'][0]['text'].rstrip() + '  ' + e['lines'][0]['text'].strip(),
                               bbox=union_all([p['lines'][0]['bbox'], e['lines'][0]['bbox']]))]
            p['bbox'] = union_all([p['bbox'], e['bbox']])
            del elems[i]
            continue
        i += 1


def _mark_bands(elems):
    flat = []
    for x in elems:
        if x['type'] == 'box' and len(x.get('kids') or []) == 1:
            x = x['kids'][0]
        if x['type'] == 'text' and len(x['lines']) == 1 and len(x['lines'][0]['text'].strip()) <= 20:
            flat.append(x)
    for e in flat:
        a = e['bbox']
        st = _style(e['lines'][0])
        n = 0
        for x in flat:
            if x is e:
                continue
            b = x['bbox']
            if min(a[3], b[3]) - max(a[1], b[1]) >= 0.7 * min(a[3] - a[1], b[3] - b[1]) and _style(x['lines'][0]) == st:
                n += 1
        if n >= 2:
            e['band'] = True


_VAL_WORDS = set('january february march april may june july august september october november december jan feb mar apr jun jul aug sep sept oct nov dec monday tuesday wednesday thursday friday saturday sunday mon tue tues wed thu thur thurs fri sat sun st nd rd th at to and m bn k mn million billion thousand trillion pct percent per cent'.split())


def _r162_value_line(text):
    if not re.search(r'\d', text):
        return False
    toks = re.findall(r'[^\W\d_]+', text.lower())
    return all(t in _VAL_WORDS for t in toks) and len(text) <= 60


def _r162_filter(elems, i, e, info, body_size, body_bold, page_body, after):
    lines = e['lines']
    text = ' '.join(l['text'] for l in lines).strip()
    size = max(l['size'] for l in lines)
    if _hc('pdfvalueline') and _r162_value_line(text):
        return None
    if info.get('accent') or info.get('itlabel') or info.get('nk') or e.get('band'):
        return info
    if info.get('fb') or not info.get('bold') or numbering_kind(text):
        return info
    if _hc('pdfsmallbold') and len(lines) == 1 and size < 0.95 * body_size:
        return None
    if (_hc('pdfleadbold') and len(lines) == 1 and size < 1.12 * body_size and len(text) <= 70
            and not _leads_content(elems, i, e, after)):
        nx = elems[i + 1] if i + 1 < len(elems) else None
        if not (nx and nx['type'] == 'text' and nx['bbox'][1] >= e['bbox'][3] - 1 and heading_candidate(nx, body_size, body_bold, page_body)):
            return None
    return info


def _r165_flat(elems, out):
    for e in elems:
        if e['type'] == 'box':
            _r165_flat(e['kids'], out)
        else:
            out.append(e)
    return out


def _r165_label_cluster(elems, cands, body_size, page_body):
    flat = _r165_flat(elems, [])
    groups = {}
    for k, e in enumerate(flat):
        if e['type'] != 'text' or e.get('role') != 'heading' or len(e['lines']) != 1:
            continue
        h = e.get('hinfo') or {}
        if h.get('nk') or h.get('accent') or h.get('tab') or h.get('itlabel') or e.get('band'):
            continue
        t = e['lines'][0]['text'].strip()
        if numbering_kind(t) or len(t) > 60 or any(_wide(c) for c in t) or t[:1] in '□■○●◆◇▶▷※ㅇ-•':
            continue
        n = len(t)
        lead = False
        soft = False
        for x in flat[k + 1:k + 4]:
            if x['type'] in ('table', 'figure'):
                lead = True
                soft = _hc('pdflabelbody') and x['type'] == 'figure'
                break
            if x['type'] != 'text':
                continue
            if x['bbox'][1] < e['bbox'][3] - 1:
                continue
            m = sum(len(l['text']) for l in x['lines'])
            lead = (_hc('pdflabelform') and x.get('role') != 'heading' and e['lines'][0]['size'] >= 1.05 * x['lines'][0]['size']) or m >= 1.5 * n or len(x['lines']) >= 2 or bool(list_marker(x['lines'][0]['text'])) or x.get('role') == 'heading' and (x.get('hinfo') or {}).get('size', 0) < h.get('size', 0) - 0.4
            if lead and _hc('pdflabelbody') and not (_hc('pdflabelform') and x.get('role') != 'heading' and e['lines'][0]['size'] >= 1.05 * x['lines'][0]['size']) and x.get('role') != 'heading' and not list_marker(x['lines'][0]['text']) and m < 60 and len(x['lines']) <= 3:
                if _hc('pdflabelindent') and x['bbox'][0] >= e['bbox'][0] + 2 * e['lines'][0]['size'] and e['lines'][0].get('weight', 400) >= 600 and x['lines'][0].get('weight', 400) < 600:
                    break
                soft = True
            break
        if lead and not (soft and not e['lines'][0].get('italic') and e['lines'][0]['size'] <= 1.03 * (page_body or body_size or 0)):
            continue
        key = (round(e['lines'][0]['size'] * 2), e['lines'][0].get('weight', 400) >= 600)
        groups.setdefault(key, []).append(e)
    for g in groups.values():
        if len(g) >= 3:
            for e in g:
                e['role'] = 'paragraph'
                e.pop('hinfo', None)
                cands[:] = [c for c in cands if c[0] is not e]


_AXTOK = re.compile(r'^[-\u2212+]?\$?\d+(?:[.,]\d+)*%?$')


def _r176_axis(elems, cands):
    flat = _r165_flat(elems, [])
    for k, e in enumerate(flat):
        if e['type'] != 'text' or e.get('role') != 'heading' or len(e['lines']) != 1:
            continue
        h = e.get('hinfo') or {}
        if h.get('nk') or h.get('accent') or h.get('tab') or h.get('itlabel') or e.get('band'):
            continue
        t = e['lines'][0]['text'].strip()
        if numbering_kind(t) or len(t) > 40 or re.search(r'\d', t):
            continue
        hit = False
        for x in flat[k + 1:k + 4]:
            if x['type'] != 'text':
                break
            xt = ' '.join(l['text'] for l in x['lines']).split()
            if len(xt) >= 3 and all(_AXTOK.match(w) for w in xt):
                hit = True
                break
            if not (len(x['lines']) == 1 and len(xt) <= 4):
                break
        if hit:
            e['role'] = 'paragraph'
            e.pop('hinfo', None)
            cands[:] = [c for c in cands if c[0] is not e]


def _r165_capsub(elems, i, e, body_size):
    if len(e['lines']) != 1 or i + 1 >= len(elems):
        return None
    l = e['lines'][0]
    t = l['text'].strip()
    letters = [c for c in t if c.isalpha()]
    if not (3 <= len(t) <= 40 and len(t.split()) <= 5 and len(letters) >= 3 and t == t.upper() and not re.search(r'\d|[.:;!?,]$', t)):
        return None
    wt = l.get('weight', 400)
    if wt < 600 or numbering_kind(t) or list_marker(t):
        return None
    nx = elems[i + 1]
    if nx['type'] != 'text' or nx['bbox'][1] < e['bbox'][3] - 1 or nx['bbox'][1] - e['bbox'][3] > 1.5 * l['size']:
        return None
    nl = nx['lines'][0]
    if nl.get('weight', 400) >= wt or l['size'] < 0.5 * nl['size'] or abs(nx['bbox'][0] - e['bbox'][0]) > 0.5 * l['size']:
        return None
    nt = ' '.join(x['text'] for x in nx['lines']).strip()
    if not (len(nx['lines']) >= 2 or len(nt) >= 25 or list_marker(nt)):
        return None
    return {'size': l['size'], 'bold': True, 'nk': None}


_R168_GLYPHS = '❍❏❐❒▣◽◾'


def _r168_glyph_parent(elems, i, e):
    if not e['lines'][0]['text'].strip()[1:].strip():
        return False
    g = e['lines'][0]['text'][0]
    pg = chr(0xF0F0 + _R168_GLYPHS.index(g))
    sz = max(l['size'] for l in e['lines'])
    for j in range(i + 1, min(len(elems), i + 4)):
        n = elems[j]
        if n['type'] != 'text':
            continue
        nt = n['lines'][0]['text']
        if nt[:1] == g:
            return True
        if list_marker(nt) and n['bbox'][0] >= e['bbox'][0] + 0.4 * sz:
            return True
        break
    for j in range(i - 1, max(-1, i - 4), -1):
        p = elems[j]
        if p['type'] != 'text':
            continue
        if p['lines'][0]['text'][:1] in (g, pg):
            return True
        break
    return False


def classify_blocks(elems, body_size, body_bold, cands, toc=(), page_body=None, tstyles=None, after=(), toc_labels=None, top=True, before=None, tab=None):
    _mark_bands(elems)
    for i, e in enumerate(elems):
        if e['type'] == 'box':
            classify_blocks(e['kids'], body_size, body_bold, cands, toc, page_body, tstyles, list(elems[i + 1:i + 3]) + list(after), toc_labels, False,
                            elems[i - 1] if i > 0 else before, e['bbox'])
            continue
        if e['type'] != 'text':
            continue
        if e.get('fnote') or e.get('eq'):
            e['role'] = 'paragraph'
            continue
        if toc and len(e['lines']) == 1:
            cy = (e['bbox'][1] + e['bbox'][3]) / 2
            if any(a - 1 <= cy <= b + 1 for a, b in toc):
                e['role'] = 'paragraph'
                e['toc'] = True
                continue
        if tstyles and e.get('role') != 'caption':
            t = ' '.join(l['text'] for l in e['lines']).strip()
            sz = max(l['size'] for l in e['lines'])
            wt = min(l.get('weight', 400) for l in e['lines'])
            if TOC_RE.search(t) or (
                    len(e['lines']) <= 2 and len(t) <= 100 and (numbering_kind(t) or list_marker(t))
                    and any(abs(sz - a) <= 0.6 and abs(wt - b) <= 150 for a, b in tstyles)):
                e['role'] = 'paragraph'
                e['toc'] = True
                continue
        if toc_labels and e.get('role') != 'caption' and len(e['lines']) <= 2:
            cy = (e['bbox'][1] + e['bbox'][3]) / 2
            if any(a < cy < b for a, b in (toc_labels if isinstance(toc_labels, list) else [toc_labels])):
                e['role'] = 'paragraph'
                e['toc'] = True
                continue
        text = e['lines'][0]['text']
        if e.get('role') == 'caption':
            nb = [elems[j] for j in (i - 1, i + 1) if 0 <= j < len(elems) and elems[j]['type'] == 'figure']
            e['link'] = nb[0] if nb else None
            continue
        if is_caption_text(text) and (len(' '.join(l['text'] for l in e['lines'])) <= 320 or len(e['lines']) <= 12):
            nb = [elems[j] for j in (i - 1, i + 1) if 0 <= j < len(elems)]
            if any(x['type'] in ('table', 'figure') for x in nb):
                e['role'] = 'caption'
                tgt = None
                if i + 1 < len(elems) and elems[i + 1]['type'] in ('table', 'figure'):
                    tgt = elems[i + 1]
                elif i - 1 >= 0 and elems[i - 1]['type'] in ('table', 'figure'):
                    tgt = elems[i - 1]
                e['link'] = tgt
                continue
        info = heading_candidate(e, body_size, body_bold, page_body)
        if not info and _hc('pdfcapsub'):
            info = _r165_capsub(elems, i, e, body_size)
        if info:
            info = _r162_filter(elems, i, e, info, body_size, body_bold, page_body, after)
        if info and not info.get('nk') and e.get('band') and not numbering_kind(' '.join(l['text'] for l in e['lines']).strip()):
            info = None
        if info and info.get('itlabel'):
            _nx = elems[i + 1] if i + 1 < len(elems) else None
            _nt = ' '.join(l['text'] for l in _nx['lines']).strip() if _nx and _nx['type'] == 'text' else ''
            _short = (_hc('pdfitshort') and _nx is not None and len(_nx['lines']) == 1 and 8 <= len(_nt) < 40
                      and re.match(r'[A-Z\u00c0-\u00de]', _nt) and len(_nt.split()) >= 2)
            if not (_nt and (len(_nt) >= 40 or _short) and re.search(r'[.!?]["\u201d\u2019)]?$', _nt)
                    and not list_marker(_nt)):
                info = None
        if info and info.get('fb') and info.get('nk') not in ('part', 'chapter', 'section', 'subsec', 'article', 'chapnum') and not _leads_content(elems, i, e, after):
            info = None
        if info and info.get('accent') and not (_on_tab(tab, i, e) and _light(e['lines'][0].get('color'))) and not (_leads_content(elems, i, e, after) and not _colour_run(elems, i, e)):
            info = None
        if info and info.get('accent') and _light(e['lines'][0].get('color')) and not (_beside_value(elems, i, e) or _on_tab(tab, i, e) or _tab_label(elems, i, e, after) or _scoped_label(elems, i, e, body_size, body_bold, page_body, before)):
            info = None
        if info and info.get('accent') and _light(e['lines'][0].get('color')) and _tab_label(elems, i, e, after) \
                and not _beside_value(elems, i, e):
            info['tab'] = True
        if not info:
            info = numbered_title(elems, i, e, body_size, body_bold, page_body)
        if info:
            _t = ' '.join(l['text'] for l in e['lines']).strip()
            _big = max(l['size'] for l in e['lines']) >= body_size * 1.12
            if not_title_text(_t, _big):
                info = None
            elif _hc('pdfcaphead') and not _big and (is_caption_text(_t) or CJK_CAPTION_RE.match(_t)):
                info = None
            elif _hc('pdfeqline') and not info.get('nk') and not info.get('bold') and EQ_IN_TEXT_RE.search(_t) and not numbering_kind(_t):
                info = None
            elif not _big and not info.get('nk') and not numbering_kind(_t) and _wraps_on(elems, i, e, body_size):
                info = None
            elif NOTE_LEAD_RE.match(_t) or _t[:1] in DOTS and _hc('pdfdotwrap'):
                info = None
            elif (info.get('fb') or (not _big and not info.get('nk') and not numbering_kind(_t))) and _field_row(elems, i, e):
                info = None
        if info and not info.get('nk') and len(e['lines']) == 1 and _hc('pdftabcap') and e['lines'][0]['size'] < 1.12 * body_size and _ANGLE_RE.match(e['lines'][0]['text']) \
                and (i + 1 == len(elems) or elems[i + 1]['type'] != 'text'):
            e['cap*'] = True
        if info and not info.get('nk') and len(e['lines']) == 1 and i + 1 < len(elems) and elems[i + 1]['type'] == 'table' and _hc('pdftabcap'):
            _l, _tb = e['lines'][0], elems[i + 1]['bbox']
            if (_l['size'] < 1.12 * body_size and not numbering_kind(_l['text']) and 0 <= _tb[1] - _l['bbox'][3] <= 1.5 * _l['size']
                    and abs((_l['bbox'][0] + _l['bbox'][2]) - (_tb[0] + _tb[2])) <= 0.06 * (_tb[2] - _tb[0]) and _l['bbox'][0] >= _tb[0] + 2 * _l['size']):
                e['cap*'] = True
        if info:
            e['role'] = 'heading'
            e['hinfo'] = info
            cands.append((e, info))
            continue
        mk = list_marker(text)
        if not mk and _hc('pdflistglyph2') and text[:1] in _R168_GLYPHS and _r168_glyph_parent(elems, i, e):
            _pg = chr(0xF0F0 + _R168_GLYPHS.index(text[0]))
            e['lines'][0]['text'] = _pg + text[1:]
            text = e['lines'][0]['text']
            mk = list_marker(text)
        if mk and len(e['lines']) == 1:
            mk = item_marker(text)
        if mk and is_bullet_char(mk[0]) and len(e['lines']) == 1 and _formula_bit(text[len(mk):]):
            mk = None
        if mk == '\u203b' and _hc('pdfnotepar') and not any(
                0 <= j < len(elems) and elems[j]['type'] == 'text' and elems[j]['lines'][0]['text'].lstrip()[:1] == '\u203b' for j in (i - 1, i + 1)):
            mk = None
        if mk:
            e['role'] = 'list item'
            e['mkind'] = marker_kind(mk)
            if mk in _BALLOT and _hc('pdfcheckbox'):
                e['mkind'] = 'bullet:\u2610'
            continue
        e['role'] = 'paragraph'
    if _hc('pdflabelpair'):
        _label_pairs(elems, cands)
    if _hc('pdfsigline'):
        _signature_lines(elems, cands)
    _demote_lone_letter_items(elems)
    _demote_heading_series(elems, cands)
    _demote_bold_runs(elems, cands, body_size, page_body)
    _promote_outdented_titles(elems, cands)
    _figure_titles(elems, cands)
    list_heads(elems, cands, top)
    if _hc('pdfboxhead'):
        _r169_box_heads(elems, cands)
    if _hc('pdfsubhead'):
        _subhead_labels(elems, cands)
    if _hc('pdfsecrun'):
        _section_label_runs(elems, cands)


_R169_TOP = '□■◆◇▣❏❑◼◻'
_R169_LOW = '○●◎ㅇ-•·∙▪▫‣*'


def _r169_box_heads(elems, cands):
    for i, e in enumerate(elems):
        if e['type'] != 'text' or e.get('role') != 'list item' or len(e['lines']) != 1:
            continue
        t = e['lines'][0]['text'].strip()
        if t[:1] not in _R169_TOP:
            continue
        body = t[1:].strip()
        if not body or len(body) > 40 or SENT_END_RE.search(t) or any(ch in body for ch in ':;,') or not_title_text(t, False):
            continue
        n = elems[i + 1] if i + 1 < len(elems) else None
        if not n or n['type'] != 'text' or n.get('role') != 'list item':
            continue
        nt = n['lines'][0]['text'].strip()
        if nt[:1] not in _R169_LOW or n['bbox'][0] < e['bbox'][0] - 0.5 * e['lines'][0]['size']:
            continue
        nested = False
        for q in range(i - 1, -1, -1):
            pv = elems[q]
            if pv['type'] != 'text' or pv.get('role') != 'list item':
                break
            if pv['bbox'][0] < e['bbox'][0] - 0.5 * e['lines'][0]['size']:
                nested = True
                break
        if nested:
            continue
        info = {'size': max(l['size'] for l in e['lines']), 'bold': e['lines'][0].get('weight', 400) >= 600,
                'nk': e.get('mkind'), 'boxlabel': True}
        e['role'] = 'heading'
        e['hinfo'] = info
        cands.append((e, info))


def _label_pairs(elems, cands):
    def lab(e):
        if e['type'] != 'text' or len(e['lines']) != 1 or e.get('role') not in ('heading', 'paragraph'):
            return False
        l = e['lines'][0]
        t = l['text'].strip()
        return l.get('weight', 400) >= 600 and len(t) <= 24 and not numbering_kind(t) and not list_marker(t)

    def val(e, p):
        if e['type'] != 'text' or len(e['lines']) != 1 or e.get('role') != 'paragraph':
            return False
        l, a = e['lines'][0], p['lines'][0]
        t = l['text'].strip()
        return (l.get('weight', 400) < 600 and len(t) <= 60 and not SENT_END_RE.search(t) and abs(l['size'] - a['size']) <= 0.12 * a['size']
                and abs(l['bbox'][0] - a['bbox'][0]) <= 0.5 * a['size'] and 0 <= l['bbox'][1] - a['bbox'][3] <= 1.2 * a['size'])
    i, n = 0, len(elems)
    while i + 1 < n:
        k = i
        while k + 1 < n and lab(elems[k]) and val(elems[k + 1], elems[k]):
            k += 2
        if k - i >= 4:
            for q in range(i, k, 2):
                e = elems[q]
                if e.get('role') == 'heading':
                    e['role'] = 'paragraph'
                    e.pop('hinfo', None)
                    cands[:] = [c for c in cands if c[0] is not e]
        i = max(k, i + 1)


def _issuer_line(laid, cands):
    if not laid or not cands:
        return
    flat = [e for e in laid[0][1] if e['type'] != 'figure'][:2]
    if len(flat) < 2 or any(e['type'] != 'text' or e.get('role') != 'heading' or (e.get('hinfo') or {}).get('nk') for e in flat):
        return
    a, b = flat
    if len(a['lines']) == 1 and len(a['lines'][0]['text'].strip()) <= 40 and max(l['size'] for l in b['lines']) >= a['lines'][0]['size'] + 0.5:
        sa, sb, p, q = a['lines'][0]['size'], max(l['size'] for l in b['lines']), a['bbox'], b['bbox']
        if sa >= 0.85 * sb and 0 <= q[1] - p[3] <= sb and (abs(p[0] + p[2] - q[0] - q[2]) <= sb or abs(p[0] - q[0]) <= 0.3 * sb):
            b['lines'] = a['lines'] + b['lines']
            b['bbox'] = union_all([p, q])
            cands[:] = [c for c in cands if c[0] is not a]
            laid[0][1].remove(a)
            return
        a['role'] = 'paragraph'
        a.pop('hinfo', None)
        cands[:] = [c for c in cands if c[0] is not a]


def _drop_head(e, cands):
    e['role'] = 'paragraph'
    e.pop('hinfo', None)
    cands[:] = [c for c in cands if c[0] is not e]


def _head_text(e):
    return ' '.join(l['text'] for l in e['lines']).strip()


_ANGLE_RE = re.compile(r'^\s*[<〈＜].{2,60}[>〉＞]\s*$')
_CAPTION_LIKE_RE = re.compile(r'^\s*[<〈＜《\[［【〔(（].*[>〉＞》\]］】〕)）]\s*$|[(（]\s*(?:단위|unit)\b[^)）]*[)）]\s*$', re.I)


_LETTER_HEAD_RE = re.compile(r'^([A-Z])(?:\.\d{1,2})*\.?\s+[^\W\d_]')


def _off_margin_heads(laid, cands):
    on = {id(c[0]) for c in cands}
    left, off, first = [], [], True
    letters = {m.group(1) for m in (_LETTER_HEAD_RE.match(_head_text(c[0])) for c in cands) if m}
    for pg, elems, _c in laid:
        tx = [e for e in elems if e['type'] == 'text']
        if not tx or pg['w'] > pg['h']:
            continue
        px0, px1 = min(e['bbox'][0] for e in tx), max(e['bbox'][2] for e in tx)
        gut = pg.get('gutter')
        above = False
        for k, e in enumerate(elems):
            if e['type'] != 'text':
                continue
            if id(e) in on:
                b, sz, t = e['bbox'], max(l['size'] for l in e['lines']), _head_text(e)
                x0, x1 = px0, px1
                if gut and b[0] >= gut[0] - 1:
                    x0 = gut[0]
                elif gut and b[2] <= gut[3] + 1:
                    x1 = gut[3]
                if b[0] - x0 <= 0.5 * sz:
                    left.append((sz, t))
                elif not first and len(e['lines']) == 1 and b[0] - x0 >= 3 * sz and not (e.get('hinfo') or {}).get('nk') and not (len(letters) >= 2 and _LETTER_HEAD_RE.match(t)) \
                        and (abs(b[0] + b[2] - x0 - x1) <= 2 * sz or abs(b[2] - x1) <= 0.5 * sz):
                    nx = elems[k + 1]['type'] if k + 1 < len(elems) else 'text'
                    off.append((e, sz, e['lines'][0].get('weight', 400) >= 600, t, pg['pno'],
                                above or nx != 'text' and bool(is_caption_text(t) or _CAPTION_LIKE_RE.search(t))))
                above = True
            first = False
    if len({t for _, t in left}) < 3:
        return
    top = max(s for s, _ in left)
    for e, sz, bold, t, pno, ok in off:
        same = [(u, p, o) for _, s, b, u, p, o in off if abs(s - sz) <= 0.3 and b == bold]
        n = len({u for u, _, _ in same})
        if ok and (t[:1].isalnum() or all(o for u, p, o in same if p == pno and u[:1] == t[:1])) and (n == 1 and sz <= top + 0.1 or n == 2 and sz < top - 0.3):
            _drop_head(e, cands)


CJK_CAPTION_RE = re.compile(r'^\s*(?:[图圖図表]|图表|図表|写真)\s*\d+(?:[.\-]\d+)*(?:\s*[.:：、)]|\s+\S)')
EQ_IN_TEXT_RE = re.compile(r'(?:^|\s)[^\W\d_][\w\']{0,2}(?:\([^()]{1,6}\))?\s*=\s')
LABEL_LINE_RE = re.compile(r'^[^\W\d_][^\d:：|]{0,23}[:：]\s*\S')


def _lead_labels(laid, cands, body_size):
    if not body_size or len({_head_text(e) for e, i in cands if i['size'] >= body_size + 1.5}) < 3:
        return
    ids, near = {id(c[0]) for c in cands}, {}

    def walk(es):
        for k, e in enumerate(es):
            if e['type'] == 'box':
                walk(e['kids'])
            elif id(e) in ids:
                near[id(e)] = (es[k - 1] if k else None, es[k + 1] if k + 1 < len(es) else None)
    for _, es, _c in laid:
        walk(es)

    def style(e):
        l = e['lines'][0]
        return round(max(x['size'] for x in e['lines']) * 2), l.get('weight', 400) >= 600

    def label(e, i):
        if len(e['lines']) != 1 or i.get('nk') or i['size'] > body_size + 0.6:
            return False
        t = _head_text(e)
        return t[-1:] in (':', '：') or t.count(' | ') >= 2 or bool(LABEL_LINE_RE.match(t) and len(re.split(r'[:：]', t)[0].split()) <= 2)
    labs = [(e, i) for e, i in cands if label(e, i)]
    lid = {id(e) for e, _ in labs}
    looks = collections.Counter(style(e) for e, _ in cands if id(e) not in lid)
    for e, i in labs:
        up, dn = near.get(id(e), (None, None))
        text = (dn is not None and dn['type'] == 'text' and dn.get('role') == 'paragraph' and (len(dn['lines']) >= 2 or len(_head_text(dn)) >= 50)
                and not list_marker(_head_text(e)) and not dn['lines'][0]['text'].lstrip()[:1].islower())
        if text and looks[style(e)] >= 2 and (up is None or up['type'] == 'text') and _head_text(e).count(' | ') < 2:
            continue
        _drop_head(e, cands)


def _signature_lines(elems, cands):
    flat = [x for x in elems if x['type'] != 'figure']
    for i, e in enumerate(flat):
        if i == 0 or e['type'] != 'text' or e.get('role') != 'heading' or len(e['lines']) != 1 or (e.get('hinfo') or {}).get('nk'):
            continue
        p = flat[i - 1]
        if p['type'] != 'text' or len(p['lines']) != 1 or not DATE_ONLY_RE.match(p['lines'][0]['text']):
            continue
        a, b, sz = p['bbox'], e['bbox'], max(l['size'] for l in e['lines'])
        if not 0 <= b[1] - a[3] <= 4 * sz or (abs((a[0] + a[2]) - (b[0] + b[2])) > 2 * sz and abs(a[2] - b[2]) > sz):
            continue
        n = flat[i + 1] if i + 1 < len(flat) else None
        if n is not None and not (n['type'] == 'text' and n.get('role') == 'heading'):
            continue
        e['role'] = 'paragraph'
        e.pop('hinfo', None)
        cands[:] = [c for c in cands if c[0] is not e]


def _page_break_items(laid, cands, body_size):
    def flat(es):
        return [e for e in es if e['type'] != 'figure' and not e.get('fnote')]

    def plain(e):
        if e['type'] != 'text' or len(e['lines']) != 1 or e.get('role') not in ('heading', 'list item'):
            return None
        l = e['lines'][0]
        mk = list_marker(l['text'].strip())
        if not mk or l.get('weight', 400) >= 600 or l['size'] > body_size + 0.6:
            return None
        return marker_kind(mk), _marker_value(mk), mk

    def item(e, kind):
        if e.get('role') == 'heading':
            _drop_head(e, cands)
            e['role'] = 'list item'
            e['mkind'] = kind

    def goes_on(p, e, a, b):
        return (a[0] == b[0] and a[1] is not None and b[1] == a[1] + 1 and abs(p['bbox'][0] - e['bbox'][0]) <= e['lines'][0]['size']
                and abs(p['lines'][0]['size'] - e['lines'][0]['size']) <= 0.3)
    prev = []
    for _, elems, _c in laid:
        cur = flat(elems)
        if prev and cur and prev[-1]['type'] == 'text':
            a, b = plain(prev[-1]), plain(cur[0])
            if a and b and prev[-1].get('role') == 'heading' and goes_on(prev[-1], cur[0], a, b):
                item(prev[-1], a[0])
            tail = prev[-8:]
            for e in cur:
                k = plain(e)
                if not k or tail[-1].get('role') != 'list item':
                    break
                if e.get('role') == 'heading':
                    if not (any(p.get('role') == 'list item' and plain(p) and goes_on(p, e, plain(p), k) for p in tail)
                            or (_marker_is_initial(k[2]) and e['bbox'][0] > tail[-1]['bbox'][0] + 0.8 * e['lines'][0]['size'])):
                        break
                    item(e, k[0])
                tail = tail[1:] + [e]
        prev = cur or prev


def _label_text(e):
    return ' '.join(l['text'] for l in e['lines']).strip()


def _short_label(e, mk):
    t = _label_text(e)
    body = t[len(mk):].strip()
    if len(e['lines']) != 1 or not body or len(body) > 40 or SENT_END_RE.search(t) or any(ch in body for ch in ':;,'):
        return False
    return not not_title_text(t, False)


def _promote_label(e, cands):
    t = _label_text(e)
    info = {'size': max(l['size'] for l in e['lines']), 'bold': e['lines'][0].get('weight', 400) >= 600,
            'nk': numbering_kind(t) or e.get('mkind')}
    e['role'] = 'heading'
    e['hinfo'] = info
    cands.append((e, info))


def _in_clause(elems, i):
    for q in range(i - 1, max(-1, i - 40), -1):
        p = elems[q]
        if p['type'] == 'box' and len(p.get('kids', [])) == 1:
            p = p['kids'][0]
        if p['type'] != 'text':
            return False
        t = _label_text(p)
        mk = list_marker(t)
        k = marker_kind(mk) if mk else None
        if k in ('num.', 'han.', 'hanth', 'phan') or (k or '').startswith('han'):
            continue
        return k == 'circ'
    return False


def _subhead_labels(elems, cands):
    elems = [(x['kids'][0] if x['type'] == 'box' and len(x.get('kids', [])) == 1 and x['kids'][0]['type'] == 'text' else x)
             for x in elems]
    for i, e in enumerate(elems):
        if not _is_item(e) or e.get('mkind') not in ('num.',):
            continue
        t = _label_text(e)
        mk = list_marker(t)
        if not mk or not _short_label(e, mk):
            continue
        if _hc('pdfclauseitem') and _in_clause(elems, i):
            continue
        nxt = None
        for x in elems[i + 1:i + 3]:
            if x['type'] != 'text':
                break
            if x['bbox'][1] < e['bbox'][3] - 1:
                continue
            nxt = x
            break
        if nxt is None or nxt.get('role') != 'heading' or not nxt['hinfo'].get('nk'):
            continue
        nm = list_marker(_label_text(nxt))
        if not nm or marker_kind(nm) == e['mkind'] or not _marker_is_initial(nm) or not (nxt['hinfo'].get('nk') or '').startswith('han'):
            continue
        _promote_label(e, cands)
        sty = _style(e['lines'][0])
        for q in range(i - 1, -1, -1):
            p = elems[q]
            if p['type'] != 'text':
                continue
            if p.get('role') == 'heading' and p.get('mkind', marker_kind(list_marker(_label_text(p)))) == e['mkind']:
                break
            if not _is_item(p) or p.get('mkind') != e['mkind']:
                continue
            if abs(p['bbox'][0] - e['bbox'][0]) > 1.5 * e['lines'][0]['size']:
                break
            pm = list_marker(_label_text(p))
            if pm and _short_label(p, pm) and _style(p['lines'][0])[:2] == sty[:2]:
                _promote_label(p, cands)


def _section_label_runs(elems, cands):
    groups = {}
    for i, e in enumerate(elems):
        if _is_item(e) and e.get('mkind') in ('num.', 'han.'):
            groups.setdefault(e['mkind'], []).append(i)
    for kind, idx in groups.items():
        run = []
        for i in idx:
            e = elems[i]
            t = _label_text(e)
            mk = list_marker(t)
            if not mk or not _short_label(e, mk):
                if run:
                    pass
                continue
            if run and abs(e['bbox'][0] - elems[run[0]]['bbox'][0]) > 1.5 * e['lines'][0]['size']:
                continue
            run.append(i)
        if len(run) < 2:
            continue
        vals = [_marker_value(list_marker(_label_text(elems[i]))) for i in run]
        if None in vals or vals[0] != 1 or vals != list(range(1, len(vals) + 1)):
            continue
        ok = True
        for a, b in zip(run, run[1:] + [len(elems)]):
            seg = []
            for x in elems[a + 1:b]:
                if x['type'] != 'text':
                    if seg:
                        break
                    continue
                if x.get('role') == 'heading':
                    break
                if x['bbox'][1] >= elems[a]['bbox'][3] - 1:
                    seg.append(x)
            if not seg:
                ok = False
                break
            sent = any((SENT_END_RE.search(_label_text(x)) and len(_label_text(x)) >= 20) or len(x['lines']) >= 2 for x in seg)
            if not sent:
                ok = False
                break
            la = elems[a]
            s0 = _style(la['lines'][0])
            if not (seg[0]['bbox'][0] >= la['bbox'][0] + 0.5 * la['lines'][0]['size']
                    or _style(seg[0]['lines'][0])[:2] != s0[:2]):
                ok = False
                break
        if not ok:
            continue
        sz = [elems[i]['lines'][0]['size'] for i in run]
        if len({_style(elems[i]['lines'][0])[:2] for i in run}) != 1:
            continue
        for i in run:
            if elems[i].get('role') != 'heading':
                _promote_label(elems[i], cands)


ITEM_KINDS = ('num.', 'num)', 'pnum', 'han.', 'han)', 'phan', 'circ', 'circhan')


def _figure_titles(elems, cands):
    drop = set()
    top = max((l['size'] for x in elems if x['type'] == 'text' for l in x['lines']), default=0)
    for k in range(len(elems) - 1):
        e, f = elems[k], elems[k + 1]
        if e['type'] != 'text' or e.get('role') != 'heading' or f['type'] != 'figure' or len(e['lines']) > 2:
            continue
        if max(l['size'] for l in e['lines']) >= top - 0.5 or not any(x['type'] == 'text' for x in elems[:k]):
            _fb = f['bbox']
            _lab = sum(1 for x in elems if x['type'] == 'text' and x is not e and x['bbox'][1] >= _fb[1] - 2 and x['bbox'][3] <= _fb[3] + 2
                       and len(' '.join(l['text'] for l in x['lines'])) <= 24 and len(x['lines']) == 1)
            if _lab < 3:
                continue
        t = ' '.join(l['text'] for l in e['lines']).strip()
        if numbering_kind(t) or list_marker(t):
            continue
        eb, fb = e['bbox'], f['bbox']
        fw = fb[2] - fb[0]
        lh = max(1.0, e['lines'][-1]['bbox'][3] - e['lines'][-1]['bbox'][1])
        ce, cf = (eb[0] + eb[2]) / 2, (fb[0] + fb[2]) / 2
        if (fw > 0 and 0 <= fb[1] - eb[3] <= 2.5 * lh and eb[2] - eb[0] < 0.8 * fw and abs(ce - cf) <= 0.1 * fw
                and eb[0] > fb[0] + 0.03 * fw):
            e['role'] = 'caption'
            e['link'] = f
            e.pop('hinfo', None)
            drop.add(id(e))
    figs = [x for x in elems if x['type'] == 'figure']
    for e in elems:
        if e['type'] != 'text' or e.get('role') != 'heading' or id(e) in drop:
            continue
        t = ' '.join(l['text'] for l in e['lines']).strip()
        if numbering_kind(t):
            continue
        eb = e['bbox']
        sz = max(l['size'] for l in e['lines'])
        for f in figs:
            fb = f['bbox']
            _m = max(3 * sz, 0.25 * (fb[2] - fb[0]))
            if eb[1] >= fb[1] - 0.25 * sz and eb[3] <= fb[3] + 0.25 * sz and eb[0] >= fb[0] - _m and eb[2] <= fb[2] + _m \
                    and max(l['size'] for l in e['lines']) < top - 0.5:
                e['role'] = 'paragraph'
                e.pop('hinfo', None)
                drop.add(id(e))
                break
    if drop:
        cands[:] = [c for c in cands if id(c[0]) not in drop]


def _promote_outdented_titles(elems, cands):
    tx = [k for k, e in enumerate(elems) if e['type'] == 'text']
    for n_, k in enumerate(tx):
        e = elems[k]
        if e.get('role') != 'list item' or e.get('mkind') not in ITEM_KINDS or len(e['lines']) != 1:
            continue
        t = e['lines'][0]['text'].strip()
        if len(t) > 60 or SENT_END_RE.search(t) or t.endswith((':', ',', ';')):
            continue
        if n_ + 1 >= len(tx) or tx[n_ + 1] != k + 1:
            continue
        nx = elems[k + 1]
        pv = elems[tx[n_ - 1]] if n_ > 0 else None
        if nx.get('role') != 'paragraph' or (pv is not None and pv.get('role') == 'list item'):
            continue
        sz = e['lines'][0]['size']
        lh = max(1.0, e['bbox'][3] - e['bbox'][1])
        if not (nx['bbox'][0] < e['bbox'][0] - 0.5 * sz and 0 <= nx['bbox'][1] - e['bbox'][3] <= 2.5 * lh):
            continue
        if len(nx['lines']) < 2 and len(nx['lines'][0]['text']) < 2 * len(t):
            continue
        info = {'size': sz, 'bold': e['lines'][0].get('weight', 400) >= 600,
                'nk': numbering_kind(t) or e['mkind']}
        e['role'] = 'heading'
        e['hinfo'] = info
        e.pop('mkind', None)
        cands.append((e, info))


def _demote_heading_series(elems, cands):
    groups, cur = [], []
    for k, e in enumerate(elems):
        if e['type'] != 'text':
            if len(cur) >= 2:
                groups.append(cur)
            cur = []
            continue
        t = ' '.join(l['text'] for l in e['lines']).strip()
        mk = list_marker(t)
        kind = marker_kind(mk) if mk else None
        v = _marker_value(mk) if mk else None
        if kind not in ITEM_KINDS or v is None or e.get('role') not in ('heading', 'list item'):
            if len(cur) >= 2:
                groups.append(cur)
            cur = []
            continue
        cur.append((k, kind, v))
    if len(cur) >= 2:
        groups.append(cur)
    drop = set()
    for g in groups:
        bykind = collections.defaultdict(list)
        for k, kind, v in g:
            e = elems[k]
            bykind[(kind, round(e['lines'][0]['size']), round(e['bbox'][0] / max(1.0, 0.5 * e['lines'][0]['size'])))].append((k, v))
        for kind, seq in bykind.items():
            if len(seq) < 2:
                continue
            heads = [k for k, _ in seq if elems[k].get('role') == 'heading']
            if not heads:
                continue
            ok = all(b[1] == a[1] + 1 for a, b in zip(seq, seq[1:]))
            if not ok:
                continue
            gaps_ok = True
            for (ka, _), (kb, _) in zip(seq, seq[1:]):
                a, b = elems[ka], elems[kb]
                lh = max(1.0, a['lines'][-1]['bbox'][3] - a['lines'][-1]['bbox'][1])
                prev = elems[kb - 1] if kb - 1 >= 0 else a
                if not (0 <= b['bbox'][1] - prev['bbox'][3] <= 2.5 * lh) or b['bbox'][1] < a['bbox'][3]:
                    gaps_ok = False
                    break
                for x in elems[ka + 1:kb]:
                    if x['bbox'][0] < a['bbox'][0] + 0.5 * a['lines'][0]['size'] or len(x['lines']) > 1 \
                            or len(x['lines'][0]['text']) > 80:
                        gaps_ok = False
                        break
                if not gaps_ok:
                    break
            if not gaps_ok:
                continue
            for k, _ in seq:
                e = elems[k]
                if e.get('role') == 'heading':
                    e['role'] = 'list item'
                    e['mkind'] = kind[0]
                    e.pop('hinfo', None)
                    drop.add(id(e))
            for k, kd, _v in g:
                e = elems[k]
                if seq[0][0] < k < seq[-1][0] and e.get('role') == 'heading' \
                        and e['bbox'][0] > elems[seq[0][0]]['bbox'][0] + 0.5 * e['lines'][0]['size']:
                    e['role'] = 'list item'
                    e['mkind'] = kd
                    e.pop('hinfo', None)
                    drop.add(id(e))
    for g in groups:
        for (ka, kda, _), (kb, kdb, _) in zip(g, g[1:]):
            if kb != ka + 1 or kda != kdb:
                continue
            a, b = elems[ka], elems[kb]
            lh = max(1.0, a['lines'][-1]['bbox'][3] - a['lines'][-1]['bbox'][1])
            if not (0 <= b['bbox'][1] - a['bbox'][3] <= 0.8 * lh) or b['bbox'][0] < a['bbox'][0] + 0.5 * a['lines'][0]['size']:
                continue
            for e in (a, b):
                if e.get('role') == 'heading':
                    t = ' '.join(l['text'] for l in e['lines']).strip()
                    e['role'] = 'list item'
                    e['mkind'] = marker_kind(list_marker(t))
                    e.pop('hinfo', None)
                    drop.add(id(e))
    runs, cur = [], []
    for e in elems:
        t = ' '.join(l['text'] for l in e['lines']).strip() if e['type'] == 'text' else ''
        if t and t[0] in '-–•·∙▪‣⁃' and list_marker(t) and e.get('role') in ('heading', 'list item'):
            if cur:
                a = cur[-1]
                lh = max(1.0, a['lines'][-1]['bbox'][3] - a['lines'][-1]['bbox'][1])
                if not (0 <= e['bbox'][1] - a['bbox'][3] <= 1.5 * lh) or abs(e['lines'][0]['size'] - a['lines'][0]['size']) > 2.5:
                    runs.append(cur)
                    cur = []
            cur.append(e)
        else:
            runs.append(cur)
            cur = []
    runs.append(cur)
    for r in runs:
        if len(r) < 2:
            continue
        for e in r:
            if e.get('role') == 'heading':
                t = ' '.join(l['text'] for l in e['lines']).strip()
                e['role'] = 'list item'
                e['mkind'] = marker_kind(list_marker(t))
                e.pop('hinfo', None)
                drop.add(id(e))
    if drop:
        cands[:] = [c for c in cands if id(c[0]) not in drop]


def _demote_bold_runs(elems, cands, body_size, page_body):
    ref = page_body or body_size

    def plain(e):
        if e['type'] != 'text' or e.get('role') != 'heading' or len(e['lines']) != 1:
            return False
        h = e.get('hinfo') or {}
        return (not h.get('nk') and not h.get('accent') and not h.get('tab')
                and max(l['size'] for l in e['lines']) < ref * 1.12)
    i = 0
    while i < len(elems):
        if plain(elems[i]):
            j = i
            while j < len(elems) and plain(elems[j]):
                j += 1
            if j - i >= 3:
                for e in elems[i:j]:
                    e['role'] = 'paragraph'
                    e.pop('hinfo', None)
                    cands[:] = [c for c in cands if c[0] is not e]
            i = j
        else:
            i += 1


_ROMAN_VAL = {'i': 1, 'ii': 2, 'iii': 3, 'iv': 4, 'v': 5, 'vi': 6, 'vii': 7, 'viii': 8, 'ix': 9, 'x': 10, 'xi': 11, 'xii': 12}


def _roman_step(m1, m2):
    if m1 and m2 and m1[0] == m2[0] == '(' and _hc('pdfromanpar'):
        m1, m2 = m1[1:], m2[1:]
    a = _ROMAN_VAL.get((m1 or '').rstrip('.)').lower())
    b = _ROMAN_VAL.get((m2 or '').rstrip('.)').lower())
    return bool(a and b and abs(a - b) == 1 and (m1[:1].islower() and m2[:1].islower()))


def _demote_lone_letter_items(elems):
    texts = [e for e in elems if e['type'] == 'text']
    for k, e in enumerate(texts):
        mkd = e.get('mkind')
        if e.get('role') != 'list item' or not mkd or not mkd.startswith('lat'):
            continue
        mk = list_marker(e['lines'][0]['text'])
        letters = re.findall(r'[A-Za-z]', mk or '')
        if not letters:
            continue
        c = ord(letters[0].lower())
        ok = False
        for j in range(max(0, k - 3), min(len(texts), k + 4)):
            if j == k or texts[j].get('role') != 'list item' or texts[j].get('mkind') != mkd:
                continue
            m2 = list_marker(texts[j]['lines'][0]['text'])
            l2 = re.findall(r'[A-Za-z]', m2 or '')
            if l2 and abs(ord(l2[0].lower()) - c) == 1:
                ok = True
                break
            if _hc('pdfroman') and _roman_step(mk, m2):
                ok = True
                break
        if not ok and _hc('pdfroman') and k + 1 < len(texts) and texts[k + 1].get('role') == 'list item' \
                and texts[k + 1].get('mkind') and texts[k + 1].get('mkind') != mkd and _marker_is_initial(mk):
            ok = True
            e['keep163'] = True
        if not ok and k and _hc('pdfletsub') and _marker_is_initial(mk):
            pv = texts[k - 1]
            ok = pv.get('role') == 'list item' and pv.get('mkind') != mkd and e['bbox'][0] > pv['bbox'][0] + 0.8 * e['lines'][0]['size'] \
                and pv['bbox'][1] < e['bbox'][1]
        if not ok and k < 3 and _hc('pdfletsub'):
            for q in PREV_TAIL[0][-8:]:
                m2 = list_marker(q['lines'][0]['text'])
                if m2 and marker_kind(m2) == mkd and ord(re.findall(r'[A-Za-z]', m2)[0].lower()) == c - 1:
                    ok = True
        if not ok:
            e['role'] = 'paragraph'
            e.pop('mkind', None)


def _marker_is_initial(mk):
    if not mk:
        return False
    if is_bullet_char(mk[0]):
        return True
    m = re.match(r'^\(?(\d+)', mk)
    if m:
        return int(m.group(1)) == 1
    if mk[0] == '①' or mk[0] == '⑴' or mk[0] == '㉮' or mk[0] == '㈀':
        return True
    return bool(re.match(r'^\(?(가|a|A|Ⅰ|ⅰ|i|I)(?![가-힣a-zA-Z])', mk))


def _heads_in_run(run, cands, only=None):
    for p in range(len(run)):
        if only is not None and p != only:
            continue
        k0 = run[p]['mkind']
        sub = run[p + 1:]
        if not sub or not k0 or k0.startswith('bullet'):
            continue
        if run[p].get('keep163'):
            continue
        kid = sub[0]['mkind']
        if kid == k0 or not kid or kid.startswith('bullet'):
            continue
        n_kid = 0
        for x in sub:
            if x['mkind'] != kid:
                break
            n_kid += 1
        text = ' '.join(l['text'] for l in run[p]['lines']).strip()
        nt = ' '.join(l['text'] for l in sub[0]['lines'])
        siblings = n_kid >= 2 and not any(x['mkind'] == k0 for x in run[:p] + sub[n_kid:])
        peers = any(x['mkind'] == k0 for x in run[:p] + sub[n_kid:])
        definition = ':' in nt if peers else (':' in nt or bool(SENT_END_RE.search(nt)))
        if peers and not definition:
            continue
        if peers:
            others = [x for x in run[:p] + sub[n_kid:] if x['mkind'] == k0]
            if any((':' in ' '.join(l['text'] for l in x['lines']) or SENT_END_RE.search(' '.join(l['text'] for l in x['lines'])))
                   for x in others):
                continue
        starts = _marker_is_initial(list_marker(nt))
        if (starts
                and sub[0]['bbox'][0] >= run[p]['bbox'][0] - 0.5 * run[p]['lines'][0]['size']
                and (siblings or definition) and len(text) <= 40
                and len(run[p]['lines']) == 1 and not SENT_END_RE.search(text) and ':' not in text):
            if not_title_text(text, False):
                continue
            info = {'size': max(l['size'] for l in run[p]['lines']), 'bold': run[p]['lines'][0].get('weight', 400) >= 600,
                    'nk': numbering_kind(text) or k0}
            run[p]['role'] = 'heading'
            run[p]['hinfo'] = info
            cands.append((run[p], info))


def _is_item(e):
    return e['type'] == 'text' and e.get('role') == 'list item'


def _cross_page_heads(pages, cands):
    run = []
    for elems in pages:
        for e in elems:
            if _is_item(e):
                run.append(e)
            elif e['type'] == 'text' and e.get('role') == 'paragraph':
                continue
            elif run:
                _heads_in_run(run, cands)
                run = []
    if run:
        _heads_in_run(run, cands)


def _flat_leaves(es, out):
    for e in es:
        if e['type'] == 'box':
            _flat_leaves(e['kids'], out)
        elif e['type'] == 'text' and e.get('lines'):
            out.append(e)
    return out


def _has_heading(es):
    for e in es:
        if e['type'] == 'box':
            if _has_heading(e['kids']):
                return True
        elif e['type'] == 'text' and e.get('role') == 'heading':
            return True
    return False


def _centred_title(laid, cands):
    for pg, elems, _ in laid:
        leaves = [e for e in elems if e['type'] in ('text', 'table', 'figure', 'box')]
        if not leaves:
            continue
        W, H = pg.get('w'), pg.get('h')
        for k, e in enumerate(leaves[:3]):
            if e['type'] != 'text' or e.get('role') != 'paragraph' or e.get('toc'):
                return
            t = ' '.join(l['text'] for l in e['lines']).strip()
            b = e['bbox']
            if (W and H and len(e['lines']) == 1 and 2 <= len(t) <= 60 and not SENT_END_RE.search(t) and t[-1] not in ':：,;'
                    and not list_marker(t) and not is_caption_text(t) and not not_title_text(t, False) and not numbering_kind(t)
                    and abs((b[0] + b[2]) / 2 - W / 2) <= 0.05 * W and b[1] <= 0.4 * H and (b[2] - b[0]) <= 0.8 * W):
                nx = leaves[k + 1] if k + 1 < len(leaves) else None
                if nx is not None and nx['type'] == 'text' and nx.get('role') == 'paragraph' \
                        and abs(nx['bbox'][0] - b[0]) < 0.5 * e['lines'][0]['size']:
                    return
                info = {'size': e['lines'][0]['size'], 'bold': e['lines'][0].get('weight', 400) >= 600, 'nk': None}
                e['role'] = 'heading'
                e['hinfo'] = info
                cands.append((e, info))
                return
            if len(t) > 40 or len(e['lines']) > 1:
                return
        return


def _continue_head_series(pages, cands):
    leaves = []
    for elems in pages:
        _flat_leaves(elems, leaves)
    _series_pass(leaves, 1, cands)


def _series_pass(leaves, step, cands):
    last = {}
    for e in leaves:
        role = e.get('role')
        t = ' '.join(l['text'] for l in e['lines']).strip()
        mk = list_marker(t)
        if not mk or is_bullet_char(mk[0]):
            continue
        kd = marker_kind(mk)
        v = _marker_value(mk)
        if v is None:
            continue
        sz = max(l['size'] for l in e['lines'])
        if role == 'heading':
            last[kd] = (v, sz, e['bbox'][0])
            continue
        if role != 'list item' or kd not in last:
            continue
        pv, psz, px = last[kd]
        if (v == pv + step and abs(sz - psz) <= 0.6 and abs(e['bbox'][0] - px) <= 0.5 * sz and len(e['lines']) <= 2
                and len(t) <= 60 and not SENT_END_RE.search(t) and ':' not in t and not not_title_text(t, False)):
            info = {'size': sz, 'bold': e['lines'][0].get('weight', 400) >= 600, 'nk': numbering_kind(t) or kd}
            e['role'] = 'heading'
            e['hinfo'] = info
            e.pop('mkind', None)
            cands.append((e, info))
            last[kd] = (v, sz, e['bbox'][0])
        else:
            del last[kd]


_STOP_END = '.?!。:;'


def _edge_leaf(elems, last):
    e = elems[-1 if last else 0] if elems else None
    while e is not None and e['type'] == 'box':
        kids = e.get('kids') or []
        e = kids[-1 if last else 0] if kids else None
    return e if e is not None and e['type'] == 'text' else None


def _leaf_lines(elems):
    for e in elems:
        if e['type'] == 'box':
            yield from _leaf_lines(e.get('kids') or [])
        elif e['type'] == 'text':
            yield from e['lines']


def _left_edge(elems, size):
    xs = sorted(l['bbox'][0] for l in _leaf_lines(elems) if abs(l['size'] - size) <= 0.5)
    return xs[int(0.1 * (len(xs) - 1))] if xs else 0.0


def _drop_floats(elems, last):
    i = len(elems) if last else 0
    while 0 < i if last else i < len(elems):
        e = elems[i - 1] if last else elems[i]
        if not (e['type'] == 'figure' or (e['type'] == 'text' and (e.get('role') == 'caption' or e.get('fnote')))):
            break
        i += -1 if last else 1
    return elems[:i] if last else elems[i:]


def _flat_elems(elems):
    for e in elems:
        yield e
        if e['type'] == 'box':
            yield from _flat_elems(e.get('kids') or [])


def _cross_page_paras(laid, body_size, lex):
    rights, tops, widths = [], [], []
    for pg, elems, _ in laid:
        flow = [e for e in elems if e['type'] == 'text']
        for e in flow:
            for l in e['lines']:
                if abs(l['size'] - body_size) <= 0.5:
                    rights.append(l['bbox'][2])
                    widths.append(l['bbox'][2] - l['bbox'][0])
        if elems and elems[0]['type'] == 'text':
            tops.append(elems[0]['bbox'][1])
    if len(rights) < 50 or not tops:
        return
    rights.sort()
    R = rights[int(0.9 * (len(rights) - 1))]
    widths.sort()
    W = widths[int(0.9 * (len(widths) - 1))]
    tops.sort()
    T = tops[len(tops) // 2]
    out = []
    for k in range(len(laid) - 1):
        ea, eb = laid[k][1], laid[k + 1][1]
        if not ea or not eb:
            continue
        a, b = _edge_leaf(_drop_floats(ea, True), True), _edge_leaf(_drop_floats(eb, False), False)
        if a is None or b is None or a.get('role') not in ('paragraph', 'list item') \
           or b.get('role') not in ('paragraph', 'list item') or a.get('toc') or b.get('toc'):
            continue
        la, lb = a['lines'][-1], b['lines'][0]
        ta, tb = la['text'].rstrip(), lb['text'].lstrip()
        if not ta or not tb or ta[-1] in _STOP_END:
            continue
        sz = max(1.0, la['size'])
        if abs(la['size'] - lb['size']) > 0.5 or la.get('weight', 400) != lb.get('weight', 400):
            continue
        if b.get('role') == 'list item' or item_marker(tb) or tb[:1] in '※*#' or re.match(r'^제\s*\d+\s*조', tb):
            continue
        def _same_col(l, ref):
            ov = min(l['bbox'][2], ref['bbox'][2]) - max(l['bbox'][0], ref['bbox'][0])
            return ov > 0.5 * min(l['bbox'][2] - l['bbox'][0], ref['bbox'][2] - ref['bbox'][0])
        edge = max([l['bbox'][2] for l in _leaf_lines(ea)
                    if abs(l['size'] - la['size']) <= 0.5 and _same_col(l, la)] or [R])
        own = [l['bbox'][2] for l in a['lines'][:-1] if abs(l['size'] - la['size']) <= 0.5]
        own1 = [l['bbox'][2] for l in a['lines'][:-1] if abs(l['size'] - la['size']) <= 0.5
                and l['bbox'][2] - l['bbox'][0] >= 0.5 * W]
        if len(own) >= 2 or own1:
            edge = min(edge, max(own))
        for o in _flat_elems(ea):
            if o['type'] in ('figure', 'table', 'box') and o['bbox'][0] >= la['bbox'][2] - 0.5 * sz \
               and o['bbox'][1] < la['bbox'][3] and o['bbox'][3] > la['bbox'][1] and o['bbox'][0] < edge:
                edge = o['bbox'][0]
        if la['bbox'][2] < edge - 1.5 * sz:
            w1 = (tb.split() or [''])[0]
            cw = (lb['bbox'][2] - lb['bbox'][0]) / max(1, len(tb))
            if la['bbox'][2] + (len(w1) + 1) * cw < edge - 0.5 * sz:
                continue
        Tb = max([T] + [o['bbox'][3] for o in eb[:len(eb) - len(_drop_floats(eb, False))]])
        if b['bbox'][1] > Tb + 3 * sz:
            continue
        dxs = (lb['bbox'][0] - a['lines'][0]['bbox'][0], lb['bbox'][0] - la['bbox'][0])
        shift = _left_edge(eb, lb['size']) - _left_edge(ea, la['size'])
        dxs = dxs + (dxs[0] - shift, dxs[1] - shift)
        def _ok(d):
            return not (max(d) < -0.5 * sz or min(d) > 2.5 * sz)
        if not (_ok(dxs[:2]) or _ok(dxs[2:])):
            left_b = min([l['bbox'][0] for l in _leaf_lines(eb) if abs(l['size'] - lb['size']) <= 0.5] or [1e9])
            if not (abs(lb['bbox'][0] - la['bbox'][0]) > 3 * sz and lb['bbox'][0] <= left_b + 2.5 * sz
                    and la['bbox'][0] > left_b + 3 * sz and la['bbox'][0] > left_b + 0.25 * (edge - left_b)
                    and la['bbox'][2] - la['bbox'][0] >= 0.5 * W):
                continue
        out.append((k, a, b))
    for k, a, b in out:
        a['xnext'] = True
        b['xprev'] = True
        a['xtext'] = lex.join_lines(a['lines'] + b['lines'])


def list_heads(elems, cands, top=False):
    i = 0
    while i < len(elems):
        e = elems[i]
        if _is_item(e):
            j = i + 1
            while j < len(elems) and _is_item(elems[j]):
                j += 1
            if not top:
                _heads_in_run(elems[i:j], cands)
            i = j
            continue
        i += 1


def _marker_value(mk):
    if not mk or mk[0] in BULLET_CHARS:
        return None
    m = re.search(r'\d+', mk)
    if m:
        return int(m.group())
    c = mk.strip('(). ')[:1]
    if c and c in '가나다라마바사아자차카타파하':
        return '가나다라마바사아자차카타파하'.index(c) + 1
    o = ord(mk[0])
    if 0x2460 <= o <= 0x2473:
        return o - 0x2460 + 1
    if 0x3251 <= o <= 0x325f:
        return o - 0x3251 + 21
    if 0x2474 <= o <= 0x2487:
        return o - 0x2474 + 1
    return None


_O_BUL_RE = re.compile(r'^o\s+\S')


def _same_label(occ):
    nums = [(p, re.findall(r'\d+', t)) for p, _, _, t in occ]
    return not any(c.isalpha() for c in occ[0][3]) or len({tuple(v) for _, v in nums}) == 1 or all(str(p) in v for p, v in nums)


def _o_bullets(raw):
    hits = [s for pg in raw for s in pg['segs'] if _O_BUL_RE.match(s['text'])]
    for s in hits:
        if sum(1 for o in hits if abs(o['bbox'][0] - s['bbox'][0]) <= 0.5 * s['size']) >= 2:
            s['obul'] = True
    for s in hits:
        if s.pop('obul', None):
            s['text'] = '\u25cb' + s['text'][1:]


_BALLOT = ('☐', '☑', '☒')
_BOXES = [False]


def _real_boxes(raw):
    def lines(t):
        for c in t['cells']:
            for p in c.get('paras', []):
                for l in p:
                    yield l['text']
            for s in c.get('tables', []):
                yield from lines(s)
    tx = [s['text'] for pg in raw for s in pg['segs']] + [x for pg in raw for t in pg['tables'] for x in lines(t)]
    return any('☑' in t or '☒' in t or t.count('☐') >= 2 for t in tx)
_GLUED_RE = re.compile(r'^\s*([가나다라마바사아자차카타파하](?=[.)])|[a-zA-Z](?=\)))([.)])([^\s.)])')
_GLUED_ANY_RE = re.compile(r'^\s*([가나다라마바사아자차카타파하](?=[.)])|[a-zA-Z](?=\)))([.)])')
_GLUE_SEQ = ('가나다라마바사아자차카타파하', 'abcdefghijklmnopqrstuvwxyz', 'ABCDEFGHIJKLMNOPQRSTUVWXYZ')


def _glued_markers(raw):
    lines = []
    for pg in raw:
        for s in pg['segs']:
            m = _GLUED_ANY_RE.match(s['text'])
            if m:
                lines.append((s, m))
    if not any(_GLUED_RE.match(s['text']) for s, _ in lines):
        return
    groups = []
    for s, m in lines:
        seq = next(q for q in _GLUE_SEQ if m.group(1) in q)
        for g in groups:
            if g[0] == seq and g[1] == m.group(2) and abs(g[2] - s['bbox'][0]) <= 0.5 * s['size']:
                g[3].append((s, seq.index(m.group(1))))
                break
        else:
            groups.append((seq, m.group(2), s['bbox'][0], [(s, seq.index(m.group(1)))]))
    for _, _, _, g in groups:
        for i, (s, v) in enumerate(g):
            if (i and g[i - 1][1] == v - 1) or (i + 1 < len(g) and g[i + 1][1] == v + 1):
                m = _GLUED_RE.match(s['text'])
                if m:
                    s['text'] = s['text'][:m.end(2)] + ' ' + s['text'][m.end(2):]


def _count_li(lists):
    return sum(1 + _count_li(li.get('kids') or []) for lst in lists for li in lst['list items'])


_EDGE = 0.3


def _nest_lists(B, items, pno, H, seed=None):
    class L:
        def __init__(self):
            self.nodes = []
            self.last = None
            self.x = None
    roots, path = [], []

    def new_in(parent_path):
        c = L()
        if parent_path:
            parent_path[-1][1].nodes[-1][1]['kids'].append(c)
        else:
            roots.append(c)
        return c
    _rom = set()
    if _hc('pdfroman'):
        mks = [list_marker(x['lines'][0]['text']) for x in items]
        for q, m1 in enumerate(mks):
            if m1 and (m1[0].islower() or m1[0] == '(' and m1[1:2].islower()) and any(0 <= r < len(mks) and _roman_step(m1, mks[r]) for r in (q - 1, q + 1)):
                _rom.add(q)
    if seed and not _rom and _hc('pdfladdercarry'):
        _k0, _x0 = items[0]['mkind'], items[0]['bbox'][0]
        _sz0 = max(l['size'] for l in items[0]['lines'])
        _ix = next((x for x, (sk, sx) in enumerate(seed) if sk == _k0), None)
        if _ix is not None and _ix > 0 and abs(seed[_ix][1] - _x0) <= 1.5 * _sz0:
            for sk, sx in seed[:_ix + 1]:
                ph = L()
                ph.nodes.append((None, {'kids': []}))
                ph.x = sx
                if path:
                    path[-1][1].nodes[-1][1]['kids'].append(ph)
                else:
                    roots.append(ph)
                path.append((sk, ph))
        elif _ix is None and _hc('pdfcarryx'):
            _lv = [(sk, sx) for sk, sx in seed if sx < _x0 - 0.8 * _sz0]
            if _lv and _x0 - _lv[-1][1] <= 5 * _sz0 and _marker_is_initial(list_marker(items[0]['lines'][0]['text'])):
                for sk, sx in _lv:
                    ph = L()
                    ph.nodes.append((None, {'kids': []}))
                    ph.x = sx
                    if path:
                        path[-1][1].nodes[-1][1]['kids'].append(ph)
                    else:
                        roots.append(ph)
                    path.append((sk, ph))
    if seed and not path and not _rom and _hc('pdfladderlow') and items[0]['mkind'] and seed[-1][0] != items[0]['mkind'] \
            and not any(sk == items[0]['mkind'] for sk, _ in seed):
        _g0, _gs = items[0]['mkind'][-1:], seed[-1][0][-1:]
        _sz0 = max(l['size'] for l in items[0]['lines'])
        if items[0]['mkind'].startswith('bullet:') and seed[-1][0].startswith('bullet:') and _gs in _R169_TOP \
                and _g0 in _R169_LOW and items[0]['bbox'][0] >= seed[-1][1] - 0.5 * _sz0:
            for sk, sx in seed:
                ph = L()
                ph.nodes.append((None, {'kids': []}))
                ph.x = sx
                if path:
                    path[-1][1].nodes[-1][1]['kids'].append(ph)
                else:
                    roots.append(ph)
                path.append((sk, ph))
    stars, big = set(), B.__dict__.get('_carry_size') if seed else None
    if _hc('pdfstarnote'):
        for q, x in enumerate(items):
            z = max(l['size'] for l in x['lines'])
            if x['mkind'] == 'bullet:*' and big is not None and z <= 0.93 * big:
                stars.add(q)
            else:
                big = z
        B._carry_size = big
    by_ind = False
    if _hc('pdfbulind'):
        _in = [x for q, x in enumerate(items) if q not in stars] or items
        _ex = cluster_vals([x['bbox'][0] for x in _in], 0.35 * max(l['size'] for l in _in[0]['lines']))
        _ce = [x['bbox'][0] + x['bbox'][2] for x in _in]
        by_ind = len(_in) >= 3 and 2 <= len(_ex) <= max(3, len(_in) // 2) and len(_ex) < len(_in) and not (len(_ex) >= 2 and max(_ce) - min(_ce) <= 4)
    for q, it in enumerate(items):
        if path and path[-1][0] == 'note*' and q not in stars:
            path.pop()
        if q in stars:
            if q == 0 and seed:
                roots, path = [], []
                for sk, sx in seed:
                    ph = L()
                    ph.nodes.append((None, {'kids': []}))
                    ph.x = sx
                    if path:
                        path[-1][1].nodes[-1][1]['kids'].append(ph)
                    else:
                        roots.append(ph)
                    path.append((sk, ph))
            if not path or path[-1][0] != 'note*':
                c = new_in(path)
                path.append(('note*', c))
            c = path[-1][1]
            el = B.text_el(it, pno, H, 'list item')
            el['kids'] = []
            c.nodes.append((it, el))
            it['_depth'] = len(path) - 1
            continue
        k = it['mkind']
        mk = list_marker(it['lines'][0]['text'])
        init = _marker_is_initial(mk)
        v = _marker_value(mk)
        if q in _rom:
            k = 'romanlow'
            if not any(pk == k for pk, _ in path):
                x0, sz = it['bbox'][0], max(l['size'] for l in it['lines'])
                keep = 0
                if path and path[-1][1].nodes and path[-1][1].nodes[-1][0]['bbox'][0] < x0 - 0.5 * sz:
                    for lv, (_, cl) in enumerate(path):
                        if cl.nodes and cl.nodes[-1][0]['bbox'][0] < x0 - 0.5 * sz:
                            keep = lv + 1
                del path[keep:]
                c = new_in(path)
                path.append((k, c))
                el = B.text_el(it, pno, H, 'list item')
                el['kids'] = []
                c.nodes.append((it, el))
                c.last = None
                it['_depth'] = len(path) - 1
                continue
        idx = next((x for x, (pk, _) in enumerate(path) if pk == k), None)
        if idx is not None and by_ind and k:
            x0, sz = it['bbox'][0], max(l['size'] for l in it['lines'])
            xs = [(pc.nodes[-1][0]['bbox'][0] if pc.nodes and pc.nodes[-1][0] is not None else None) for _, pc in path]
            pv = items[q - 1]['bbox'] if q else None
            up = max((x for x in range(len(path)) if xs[x] is not None and xs[x] < x0 - 0.8 * sz), default=None)
            same = [x for x in range(len(path)) if path[x][0] == k and xs[x] is not None]
            near = min(same, key=lambda x: (abs(xs[x] - x0), -x)) if same else idx
            if same and abs(xs[near] - x0) <= 0.8 * sz:
                idx = near
            elif up is not None and up >= max(same, default=idx) and x0 - xs[up] <= 5 * sz and pv is not None and it['bbox'][1] > pv[1] and init:
                del path[up + 1:]
                idx = None
            if idx is None:
                c = new_in(path)
                path.append((k, c))
                el = B.text_el(it, pno, H, 'list item')
                el['kids'] = []
                c.nodes.append((it, el))
                c.last = v
                it['_depth'] = len(path) - 1
                continue
        if idx is not None:
            del path[idx + 1:]
            c = path[idx][1]
            if init and v == 1 and c.last and c.last > 1:
                del path[idx:]
                c = new_in(path)
                path.append((k, c))
        elif not path or not init:
            path.clear()
            c = new_in(path)
            path.append((k, c))
        else:
            if _hc('pdflistx') and not _rom:
                x0, sz = it['bbox'][0], max(l['size'] for l in it['lines'])
                xs = [(pc.nodes[-1][0]['bbox'][0] if pc.nodes and pc.nodes[-1][0] is not None else pc.x) for _, pc in path]
                if xs[-1] is not None and xs[-1] > x0 + _EDGE * sz and q and it['bbox'][1] > items[q - 1]['bbox'][1]:
                    while path and xs[len(path) - 1] is not None and xs[len(path) - 1] > x0 + _EDGE * sz:
                        path.pop()
                    if path and xs[len(path) - 1] is not None and abs(xs[len(path) - 1] - x0) <= _EDGE * sz:
                        path.pop()
            if _rom and path and path[-1][0] == 'romanlow':
                path.clear()
            c = new_in(path)
            path.append((k, c))
        el = B.text_el(it, pno, H, 'list item')
        el['kids'] = []
        c.nodes.append((it, el))
        c.last = v
        it['_depth'] = len(path) - 1

    def build(c):
        real = [(i, el) for i, el in c.nodes if i is not None]
        promoted = []
        for i, el in c.nodes:
            if i is None:
                for x in el['kids']:
                    promoted.extend(build(x))
        if not real:
            return promoted
        its = [i for i, _ in real]
        els = []
        for _, el in real:
            kk = []
            for x in el['kids']:
                kk.extend(build(x))
            el['kids'] = kk
            els.append(el)
        allb = [i['bbox'] for i in its] + [x for el in els for kid in el['kids'] for x in [kid['_bb']]]
        d = {'type': 'list', 'id': B.nid(), 'page number': pno, 'bounding box': pdf_bbox(union_all(allb), H),
             'numbering style': 'unordered' if all(i['mkind'] and i['mkind'].startswith('bullet') for i in its) else 'ordered',
             'number of list items': len(els), 'list items': els, '_bb': union_all(allb)}
        return [d] + promoted
    out = [d for c in roots for d in build(c)]
    if _hc('pdfnoteflat'):
        for it in items:
            if it['mkind'] == 'bullet:※':
                it['_depth'] = 0
    B._carry = [(pk, ([n[0]['bbox'][0] for n in pc.nodes if n[0] is not None] or [pc.x or 0])[-1]) for pk, pc in path if pk != 'note*']

    def strip(d):
        d.pop('_bb', None)
        for li in d['list items']:
            for kid in li['kids']:
                strip(kid)
    for d in out:
        strip(d)
    return out


class _MD(str):
    alt = None


def _md(text, alt):
    m = _MD(text)
    m.alt = alt
    return m


BAR_END_RE = re.compile(r'[｜|│¦]\s*$')


def _merge_title_splits(B, elems):
    out = []
    for e in elems:
        p = out[-1] if out else None
        if (p is not None and e['type'] == 'text' and p['type'] == 'text' and e.get('role') == 'heading'
                and p.get('role') == 'heading' and e.get('hinfo') and p.get('hinfo')):
            ta, tb = B.text_of(p['lines']), B.text_of(e['lines'])
            sz = max(l['size'] for l in p['lines'])
            gap = e['bbox'][1] - p['bbox'][3]
            bar = BAR_END_RE.search(ta) is not None and gap < 0.8 * sz
            stacked = False
            ca, cb = (p['bbox'][0] + p['bbox'][2]) / 2, (e['bbox'][0] + e['bbox'][2]) / 2
            cent = abs(ca - cb) < 0.5 * sz
            if not bar and 0 <= gap < (1.1 if cent else 0.8) * sz and not numbering_kind(ta) and not numbering_kind(tb):
                left = abs(p['bbox'][0] - e['bbox'][0]) < 0.5 * sz
                if _hc('pdftitleright') and abs(p['bbox'][2] - e['bbox'][2]) < 0.5 * sz:
                    left = True
                stacked = ((left or cent) and e['hinfo']['level'] == p['hinfo']['level']
                           and (0.75 * sz if _hc('pdftabcap') else 0) <= max(l['size'] for l in e['lines']) <= 1.05 * sz
                           and len(p['lines']) + len(e['lines']) <= 4)
            if bar or stacked:
                p['lines'] = list(p['lines']) + list(e['lines'])
                p['bbox'] = (min(p['bbox'][0], e['bbox'][0]), min(p['bbox'][1], e['bbox'][1]),
                             max(p['bbox'][2], e['bbox'][2]), max(p['bbox'][3], e['bbox'][3]))
                continue
        out.append(e)
    elems[:] = out


def to_json_md(B, elems, pno, W, H, top=True):
    jout, mout = [], []
    _merge_title_splits(B, elems)
    i = 0
    while i < len(elems):
        e = elems[i]
        t = e['type']
        if t == 'text' and e.get('role') == 'list item':
            items = []
            while i < len(elems) and elems[i]['type'] == 'text' and elems[i].get('role') == 'list item':
                items.append(elems[i])
                i += 1
            md, mdx = [], []
            _seed = None
            if top and _hc('pdfladdercarry') and all(x.get('xprev') for x in elems[:i - len(items)]):
                _cr = getattr(B, '_carry_pg', None)
                if _cr and _cr[0] == pno - 1:
                    _seed = _cr[1]
            _s0 = i - len(items)
            if top and _seed is None and _hc('pdfladderlow') and _s0 and _s0 <= 2:
                _cr = getattr(B, '_carry_pg', None)
                if _cr and _cr[0] == pno - 1 and _cr[1] and items[0]['mkind'] \
                        and not any(sk == items[0]['mkind'] for sk, _ in _cr[1]) \
                        and all(x['type'] == 'text' and x.get('role') == 'paragraph' and x['bbox'][0] > _cr[1][-1][1] + 0.5 * max(l['size'] for l in x['lines'])
                                for x in elems[:_s0]) and sum(len(x['lines']) for x in elems[:_s0]) <= 2:
                    _seed = _cr[1]
            if top and _seed is None and _hc('pdfladderpara'):
                _lp = getattr(B, '_carry_pp', None)
                if _lp and _lp[0] == pno and _lp[1] < _s0 and _s0 - _lp[1] <= 2 and all(
                        x['type'] == 'text' and x.get('role') == 'paragraph' for x in elems[_lp[1]:_s0]) \
                        and sum(len(x['lines']) for x in elems[_lp[1]:_s0]
                                if not (_hc('pdfstarnote') and x['lines'][0]['text'].lstrip()[:1] == '\u203b')) <= 2:
                    _seed = _lp[2]
            _nl = _nest_lists(B, items, pno, H, _seed)
            if top:
                B._carry_pg = (pno, B._carry) if all(x.get('fnote') for x in elems[i:]) else None
                B._carry_pp = (pno, i, B._carry)
            if _hc('pdfdropguard') and _count_li(_nl) != len(items):
                for _it in items:
                    _it['_depth'] = 0
                _nl = [{'type': 'list', 'id': B.nid(), 'page number': pno, 'bounding box': pdf_bbox(union_all([x['bbox'] for x in items]), H),
                        'numbering style': 'ordered', 'number of list items': len(items),
                        'list items': [dict(B.text_el(x, pno, H, 'list item'), kids=[]) for x in items]}]
            jout.extend(_nl)
            for it in items:
                txt0 = B.text_el(it, pno, H, 'list item')['content']
                ind = '' if (STATUTE[0] and not _hc('pdfclause')) else '  ' * min(it.get('_depth', 0), 7 if _hc('pdfdeepind') else 3)
                for txt, acc in ((txt0, md), (it.get('xtext') or txt0, mdx)):
                    if it['mkind'] and it['mkind'][7:] in _BALLOT and _hc('pdfcheckbox') and _BOXES[0]:
                        acc.append(ind + '- ' + esc(txt.lstrip()))
                    elif it['mkind'] and it['mkind'].startswith('bullet'):
                        acc.append(ind + '- ' + esc(BULLET_ONLY_RE.sub('', txt, count=1)))
                    elif it['mkind'] and (it['mkind'].startswith(('lat', 'plat', 'roman')) and not STATUTE[0]
                                          or it['mkind'].startswith(('han', 'phan')) and _hc('pdflisthan')):
                        acc.append(ind + '- ' + esc(txt))
                    else:
                        acc.append(ind + esc(txt))
            kinds = {it['mkind'] for it in items}
            style = 'unordered' if all(k and k.startswith('bullet') for k in kinds) else 'ordered'
            sep = '\n' if style == 'unordered' or not STATUTE[0] or _hc('pdfclause') else '\n\n'
            mout.append(_md(sep.join(md), sep.join(mdx)))
            continue
        i += 1
        if t == 'text':
            role = e.get('role', 'paragraph')
            if role == 'heading':
                lv = e['hinfo']['level']
                el = B.text_el(e, pno, H, 'heading', {'heading level': lv, 'level': 'H%d' % lv})
                el['content'] = PUA_RE.sub('', el['content']).strip() or el['content']
                jout.append(el)
                mout.append('#' * lv + ' ' + esc(el['content']))
            elif role == 'caption':
                el = B.text_el(e, pno, H, 'caption')
                if e.get('link') is not None:
                    e['link'].setdefault('_captions', []).append(el)
                jout.append(el)
                mout.append(esc(el['content']))
            else:
                el = B.text_el(e, pno, H, 'paragraph')
                jout.append(el)
                mout.append(_md(esc(el['content']), '' if e.get('xprev') else esc(e.get('xtext') or el['content'])))
        elif t == 'box':
            kj, km = to_json_md(B, e['kids'], pno, W, H, False)
            jout.append({'type': 'text block', 'id': B.nid(), 'page number': pno,
                         'bounding box': pdf_bbox(e['bbox'], H), 'kids': kj})
            mout.extend(km)
        elif t == 'table':
            el = B.table_el(e['table'], pno, H)
            e['_json'] = el
            jout.append(el)
            mout.append(table_html(el))
        elif t == 'figure':
            f = e['fig']
            alt = B.lex.join_lines([a['text'] for a in f.get('alt', [])]) if f.get('alt') else ''
            el = {'type': 'image', 'id': B.nid(), 'page number': pno, 'bounding box': pdf_bbox(f['bbox'], H),
                  'image kind': 'raster' if f.get('raster') else 'vector', 'content': alt}
            ocr = bool(f.get('ocr_needed'))
            if ocr:
                el['text layer'] = 'absent'
            e['_json'] = el
            jout.append(el)
            b = f['bbox']
            rel = '%.3f,%.3f,%.3f,%.3f' % (max(0, b[0] / W), max(0, b[1] / H), min(1, b[2] / W), min(1, b[3] / H))
            if (_hc('pdficonfig') and not alt.strip() and not ocr
                    and (b[2] - b[0]) * (b[3] - b[1]) < float(os.environ.get('ATPARSER_ICONFIG_AREA', '0.01')) * W * H):
                if f.get('raster') and _marks_small():
                    mout.append('<figure data-kind="image" data-bbox="%s" data-minor="1"></figure>' % rel)
                continue
            if _hc('pdffigtext') and not f.get('raster') and not ocr and _figtext_lines(f):
                mout.append('<figure data-kind="image" data-bbox="%s"></figure>' % rel)
                mout.extend(esc(t) for t in _figtext_lines(f))
                continue
            mout.append('<figure data-kind="image" data-bbox="%s"%s>%s</figure>'
                        % (rel, ' data-ocr="needed"' if ocr else '', esc(alt)))
    for e in elems:
        if e.get('_json') is not None and e.get('_captions'):
            for c in e['_captions']:
                c['linked content id'] = e['_json']['id']
    return jout, mout


FIGLAB_MARK_RE = re.compile(r'^[\u25b6\u25ba\u25cf\u25cb\u25a0\u25a1\u25c6\u25c7\u2022\u00b7\u2219\-]\s*')


def _grid_like(f):
    al = [a for a in (f.get('alt') or []) if a['text'].strip()]
    if len(al) < 12:
        return False
    hit = 0
    for a in al:
        b = a['bbox']
        h = max(1.0, b[3] - b[1])
        cy = (b[1] + b[3]) / 2
        r = c = 0
        for o in al:
            if o is a:
                continue
            ob = o['bbox']
            if abs((ob[1] + ob[3]) / 2 - cy) <= 0.5 * h:
                r += 1
            if min(abs(ob[0] - b[0]), abs(ob[2] - b[2]), abs((ob[0] + ob[2]) / 2 - (b[0] + b[2]) / 2)) <= 0.5 * h:
                c += 1
        if r >= 3 and c >= 3:
            hit += 1
    return hit >= 0.7 * len(al)


def _figtext_lines(f):
    alt = [a['text'].strip() for a in (f.get('alt') or []) if a['text'].strip()]
    if not alt:
        return []
    word = [t for t in alt if sum(ch.isalpha() for ch in t) >= 2]
    rows = [t for t in alt if len(t.split()) >= 4]
    if _grid_like(f) and len(alt) >= 12:
        return [FIGLAB_MARK_RE.sub('', t) or t for t in alt]
    one = sum(1 for t in alt if len(t.split()) == 1) / len(alt)
    if not (len(rows) >= 3 or (len(word) >= 3 and len(word) >= 0.4 * len(alt) and one < 0.9)):
        return []
    return [FIGLAB_MARK_RE.sub('', t) or t for t in alt]


def _cell_html(cell):
    parts = []
    for k in cell['kids']:
        if k['type'] == 'table':
            parts.append(table_html(k))
        elif k['type'] == 'image':
            if k.get('_rel'):
                parts.append('<figure data-kind="image" data-bbox="%s"></figure>' % k['_rel'])
        else:
            parts.append(esc(k.get('content', '')))
    return '<br>'.join(p for p in parts if p)


def table_html(t):
    out = ['<table>']
    cmp_ = _hc('pdfcompact')
    for row in t['rows']:
        if not cmp_:
            out.append('  <tr>')
        cs = []
        for c in row['cells']:
            tag = 'th' if c.get('is_header') else 'td'
            attrs = ''
            if c['row span'] > 1:
                attrs += ' rowspan="%d"' % c['row span']
            if c['column span'] > 1:
                attrs += ' colspan="%d"' % c['column span']
            cs.append('<%s%s>%s</%s>' % (tag, attrs, _cell_html(c), tag))
        if cmp_:
            out.append('<tr>' + ''.join(cs) + '</tr>')
        else:
            out.extend('    ' + x for x in cs)
            out.append('  </tr>')
    out.append('</table>')
    return '\n'.join(out)


def _col_widths(t):
    xs = sorted({round(v, 1) for r in t['rows'] for c in r['cells'] for v in (c['bounding box'][0], c['bounding box'][2])})
    m = []
    for x in xs:
        if not m or x - m[-1] > 2.0:
            m.append(x)
    return [b - a for a, b in zip(m, m[1:])], m


def _grid_offset(xa, xb, tol):
    if min(len(xa), len(xb)) < 3 or max(len(xa), len(xb)) > 2 * min(len(xa), len(xb)):
        return None
    for d in (xa[0] - xb[0], xa[-1] - xb[-1]):
        ea = [x for x in xa]
        eb = [x + d for x in xb]
        if all(any(abs(x - y) <= tol for y in eb) for x in ea) or all(any(abs(x - y) <= tol for y in ea) for x in eb):
            return d
    return None


def _cell_text(c):
    return ' '.join(_cell_html(c).split()) if c.get('kids') else ''


def _row_texts(row):
    return [re.sub(r'\s+', '', _cell_text(c)) for c in row['cells']]


def _carry_first_row(A, B, off, xa, xb):
    row0 = B['rows'][0]['cells']
    if len(row0) < 2 or all(_cell_text(c) for c in row0) or not any(_cell_text(c) for c in row0):
        return False
    cov = [c for r in A['rows'] for c in r['cells'] if r['row number'] + c['row span'] - 1 >= A['rows'][-1]['row number']]
    if off is None:
        off = xa[0] - xb[0]
    for c in row0:
        if _cell_text(c):
            continue
        x0, x1 = c['bounding box'][0] + off, c['bounding box'][2] + off
        for a in cov:
            o = min(a['bounding box'][2], x1) - max(a['bounding box'][0], x0)
            if o / max(1e-6, min(a['bounding box'][2] - a['bounding box'][0], x1 - x0)) >= 0.8 and _cell_text(a):
                return True
    return False


CONTPG = set()


def _join_cont(page_mds, marker):
    if not CONTPG:
        return page_mds
    out = []
    for p, m in page_mds:
        if out and p in CONTPG and m.startswith('<table>\n') and out[-1][1].endswith('</table>'):
            pp, pm = out[-1]
            out[-1] = (pp, pm[:-len('</table>')].rstrip('\n') + '\n' + ('<!-- page %d -->\n' % p if marker else '') + m[len('<table>\n'):])
            continue
        out.append((p, m))
    return out


def _continue_tables(kids, page_mds, body_size, B_, page_mds_x=None, sizes=None):
    by = collections.defaultdict(list)
    for k in kids:
        if k['type'] not in ('header', 'footer'):
            by[k['page number']].append(k)
    if len(by) < 2:
        return
    lows = sorted(min(k['bounding box'][1] for k in v) for v in by.values())
    highs = sorted(max(k['bounding box'][3] for k in v) for v in by.values())
    ref_bot = lows[int(0.15 * (len(lows) - 1))]
    ref_top = highs[int(0.85 * (len(highs) - 1))]
    tol = 3.0 * body_size
    refs = {}
    if sizes and _hc('pdfcontpage'):
        cls = collections.defaultdict(list)
        for pno, v in by.items():
            if pno in sizes:
                cls[sizes[pno]].append(pno)
        for sz, pl in cls.items():
            if len(pl) >= 3 and len(cls) > 1:
                lo = sorted(min(k['bounding box'][1] for k in by[q]) for q in pl)
                hi = sorted(max(k['bounding box'][3] for k in by[q]) for q in pl)
                for q in pl:
                    refs[q] = (lo[int(0.15 * (len(lo) - 1))], hi[int(0.85 * (len(hi) - 1))])
    md_of = {pno: i for i, (pno, _) in enumerate(page_mds)}
    tabref = None
    if _hc('pdfcontpage'):
        pairs = [(by[q][-1], by[q + 1][0]) for q in by if q + 1 in by]
        pairs = [(a, b) for a, b in pairs if a['type'] == 'table' and b['type'] == 'table']
        if len(pairs) >= 3:
            ab = sorted(a['bounding box'][1] for a, _ in pairs)
            bt = sorted(b['bounding box'][3] for _, b in pairs)
            m = len(pairs)
            lo, hi = ab[0], bt[-1]
            if sum(1 for x in ab if x <= lo + tol) >= max(3, 0.6 * m) and sum(1 for x in bt if x >= hi - tol) >= max(3, 0.6 * m):
                tabref = (lo, hi)
    for p in sorted(by):
        if p + 1 not in by:
            continue
        A, B = by[p][-1], by[p + 1][0]
        if A['type'] != 'table' or B['type'] != 'table' or not A['rows'] or not B['rows']:
            continue
        rb, rt = (refs[p][0], refs[p + 1][1]) if p in refs and p + 1 in refs and sizes[p] == sizes[p + 1] else (ref_bot, ref_top)
        if A['bounding box'][1] - rb > tol or rt - B['bounding box'][3] > tol:
            if not (tabref and tabref[0] <= A['bounding box'][1] <= tabref[0] + tol and tabref[1] - tol <= B['bounding box'][3] <= tabref[1]):
                continue
        wa, xa = _col_widths(A)
        wb, xb = _col_widths(B)
        W = max(A['bounding box'][2] - A['bounding box'][0], B['bounding box'][2] - B['bounding box'][0])
        off = _grid_offset(xa, xb, 0.02 * W)
        same = off is not None
        ha = A['rows'][0]['cells'][0].get('is_header')
        hb = B['rows'][0]['cells'][0].get('is_header')
        rep = bool(ha and hb and _row_texts(A['rows'][0]) == _row_texts(B['rows'][0]))
        if hb and not rep and same and ha and B.get('_hweak') and _hc('pdfcontweak'):
            B['_oldhtml'] = table_html(B)
            for c in B['rows'][0]['cells']:
                c['is_header'] = False
            hb = False
            B['_unheaded'] = True
        elif hb and not rep:
            if not (_hc('pdfcontrow') and same and _carry_first_row(A, B, off, xa, xb)):
                continue
            B['_oldhtml'] = table_html(B)
            for r_ in B['rows']:
                if r_['row number'] <= max((c['row span'] for c in B['rows'][0]['cells']), default=1) and any(c.get('is_header') for c in r_['cells']):
                    for c in r_['cells']:
                        c['is_header'] = False
            hb = False
            B['_unheaded'] = True
        if not (rep or same):
            continue
        if off is None:
            off = xa[0] - xb[0]
        B['continues table'] = A['id']
        if not hb and not rep and _hc('pdfcontmerge'):
            CONTPG.add(p + 1)
        bi = 1 if hb else 0
        if bi >= len(B['rows']):
            continue
        old_html = B.pop('_oldhtml', None) or table_html(B)
        cov = [c for r in A['rows'] for c in r['cells'] if r['row number'] + c['row span'] - 1 >= A['rows'][-1]['row number']]
        changed = bool(B.pop('_unheaded', False))
        for c in B['rows'][bi]['cells']:
            if _cell_text(c):
                continue
            x0, x1 = c['bounding box'][0] + off, c['bounding box'][2] + off
            cand, best = None, 0.0
            for a in cov:
                o = min(a['bounding box'][2], x1) - max(a['bounding box'][0], x0)
                f = o / max(1e-6, min(a['bounding box'][2] - a['bounding box'][0], x1 - x0))
                if f >= 0.8 and f > best:
                    cand, best = a, f
            if cand is not None and _cell_text(cand) and not (c['column number'] > 1 and _hc('pdfcarryfig') and is_num(_cell_text(cand))):
                c['kids'] = [dict(k, **{'page number': B['page number'], 'id': B_.nid()}) for k in cand['kids']]
                c['inherited'] = True
                changed = True
        if changed:
            i = md_of.get(p + 1)
            if i is not None:
                pn, md = page_mds[i]
                page_mds[i] = (pn, md.replace(old_html, table_html(B), 1))
                if page_mds_x is not None and i < len(page_mds_x):
                    pnx, mdx = page_mds_x[i]
                    page_mds_x[i] = (pnx, mdx.replace(old_html, table_html(B), 1))


def reset_state():
    CURP[0] = 0
    BODY_COLOR[0] = None
    SYM_BULLET_STYLES[0] = set()
    PREV_TOC[0] = False
    STATUTE[0] = False
    PREV_TAIL[0] = []
    CONTPG.clear()


def build(path, pages=None, workers=4):
    reset_state()
    t0 = time.time()
    raw, n, meta, outline = extract_all(path, pages, workers)
    t1 = time.time()
    if _rsd(path, raw, n, meta, outline, t0, t1): return _RSD_OUT[0]
    drop_repeated_figures(raw); chrome = detect_chrome(raw)
    sizes = collections.Counter()
    weights = collections.Counter()
    for pg in raw:
        for s in pg['segs'] + pg.get('tick_stats', []):
            sizes[round(s['size'] * 2) / 2] += s['nchar']
            weights[s.get('weight', 400)] += s['nchar']
    _flow_n = sum(sizes.values())
    _tbl_sizes, _tbl_weights = collections.Counter(), collections.Counter()

    def _cell_stats(t):
        for c in t['cells']:
            for p_ in c.get('paras', []):
                for l in p_:
                    n_ = len(l['text'].strip())
                    _tbl_sizes[round(l['size'] * 2) / 2] += n_
                    _tbl_weights[l.get('weight', 400)] += n_
            for sub in c.get('tables', []):
                _cell_stats(sub)
    for pg in raw:
        for t in pg['tables']:
            _cell_stats(t)
    if sum(_tbl_sizes.values()) > 3 * max(_flow_n, 1):
        sizes.update(_tbl_sizes)
        weights.update(_tbl_weights)
    body_size = sizes.most_common(1)[0][0] if sizes else 10.0
    body_bold = weights.most_common(1)[0][0] if weights else 400
    colors = collections.Counter()
    for pg in raw:
        for s in pg['segs'] + pg.get('tick_stats', []):
            colors[s.get('color')] += s['nchar']
    BODY_COLOR[0] = colors.most_common(1)[0][0] if colors else None
    if _hc('pdfgluemark'):
        _glued_markers(raw)
    if _hc('pdfobullet'):
        _o_bullets(raw)
    lex = Lexicon()
    for pg in raw:
        for s in pg['segs']:
            lex.add_line(s['text'])
            lex.note_line_end(s)
        for t in pg['tables']:
            _lex_table(lex, t)
    for pg in raw:
        lex.calibrate_tsp(pg['segs'])
    SYM_BULLET_STYLES[0] = _sym_bullet_styles(raw)
    _BOXES[0] = _real_boxes(raw)
    if _hc('pdfheadless'):
        _headless_tables(raw, chrome)
    laid = []
    cands = []
    for pg in raw:
        _toc = toc_rows(pg)
        if len(_toc) >= 4 and pg['tables']:
            _nr = sorted(round(x['bbox'][2]) for x in pg['segs'] if re.match(r'^\d{1,4}$', x['text'])
                         and any(a - 1 <= (x['bbox'][1] + x['bbox'][3]) / 2 <= b + 1 for a, b in _toc))
            _edge = _nr[len(_nr) // 2]

            def _is_toc_tbl(t):
                if t.get('kind') != 'aligned' or t['ncols'] != 2:
                    return False
                last = [c for c in t['cells'] if c['c'] == 1]
                return len(last) == t['nrows'] and all(
                    abs(c['bbox'][2] - _edge) <= 2 and re.match(r'^\d{1,4}$', ''.join(
                        x['text'] for p_ in c['paras'] for x in p_).strip()) for c in last)
            _drop = [t for t in pg['tables'] if _is_toc_tbl(t)]
            if _drop:
                for t in _drop:
                    for c in sorted(t['cells'], key=lambda c: (c['r'], c['c'])):
                        pg['segs'].extend(dict(x) for p_ in c['paras'] for x in p_)
                pg['tables'] = [t for t in pg['tables'] if t not in _drop]
                _toc = toc_rows(pg)
        elems, chrome_el = layout_page(pg, chrome.get(pg['pno'], set()))
        if len(_toc) < 4:
            _toc = []
        _ts, _span = toc_page_styles(elems, _toc)
        classify_blocks(elems, body_size, body_bold, cands, _toc, pg.get('body_size'), _ts,
                        toc_labels=_toc_label_span(_span, PREV_TOC[0]))
        if _hc('pdflabelcluster'):
            _r165_label_cluster(elems, cands, body_size, pg.get('body_size'))
        if _hc('pdfaxislabel'):
            _r176_axis(elems, cands)
        _join_toc_rows(elems)
        PREV_TOC[0] = _ts is not None
        PREV_TAIL[0] = [x for x in elems if x['type'] == 'text' and not x.get('fnote')][-20:]
        laid.append((pg, elems, chrome_el))
    if _hc('pdfissuer'):
        _issuer_line(laid, cands)
    if _hc('pdfleadlabel'):
        _lead_labels(laid, cands, body_size)
    if _hc('pdfcarryitem'):
        _page_break_items(laid, cands, body_size)
    if not any(_has_heading(_e) for _, _e, _ in laid):
        _centred_title(laid, cands)
    _cross_page_heads([e for _, e, _ in laid], cands)
    _continue_head_series([e for _, e, _ in laid], cands)
    _arts = set()

    def _count_articles(es):
        for e in es:
            if e['type'] == 'box':
                _count_articles(e['kids'])
            elif e['type'] == 'text' and e.get('lines') and numbering_kind(e['lines'][0]['text']) == 'article':
                m = re.match(r'^\s*제\s*(\d+)\s*조', e['lines'][0]['text'])
                if m:
                    _arts.add(int(m.group(1)))
    for _, _es, _ in laid:
        _count_articles(_es)
    STATUTE[0] = len(_arts) >= 3
    _cross_page_paras(laid, body_size, lex)
    olmap = outline_map(outline)
    olpages = collections.defaultdict(list)
    for _l, _t, _p in outline:
        olpages[_olkey(_t)].append(_p)
    if len(olmap) >= 3:
        def at_bookmark(key, pno):
            ps = olpages.get(key) or [None]
            return any(q is None or abs(q - pno) <= 1 for q in ps)

        def heading_keys(es, acc):
            for e in es:
                if e['type'] == 'box':
                    heading_keys(e['kids'], acc)
                elif e['type'] == 'text' and e.get('role') == 'heading':
                    acc.add(_olkey(' '.join(l['text'] for l in e['lines'])))
            return acc

        def text_key(e):
            return _olkey(' '.join(l['text'] for l in e['lines']))

        nhead = collections.Counter()

        def count_heads(es):
            for e in es:
                if e['type'] == 'box':
                    count_heads(e['kids'])
                elif e['type'] == 'text' and e.get('role') == 'heading':
                    nhead[text_key(e)] += 1
        for _pg, _es, _ in laid:
            count_heads(_es)
        once = _hc('pdfolonce')

        def promote(es, have):
            for e in es:
                if e['type'] == 'box':
                    promote(e['kids'], have)
                elif (e['type'] == 'text' and e.get('role') in ('paragraph', 'list item') and len(e['lines']) <= 2
                      and not e.get('toc')):
                    t = ' '.join(l['text'] for l in e['lines'])
                    k = _olkey(t)
                    if len(t) <= 100 and k in olmap and k not in have and at_bookmark(k, CURP[0]) and not PRICE_RE.match(t) \
                            and not (once and nhead[k] >= len(olpages[k])):
                        nhead[k] += 1
                        e['role'] = 'heading'
                        e['hinfo'] = {'size': max(l['size'] for l in e['lines']), 'bold': True, 'nk': numbering_kind(t)}
                        cands.append((e, e['hinfo']))

        def join_split(es):
            ok_role = ('heading', 'paragraph', 'list item')
            i = 0
            while i < len(es):
                e = es[i]
                if e['type'] == 'box':
                    join_split(e['kids'])
                elif e['type'] == 'text' and e.get('role') in ok_role and not e.get('toc'):
                    for j in range(i + 1, min(i + 4, len(es))):
                        f = es[j]
                        if f['type'] != 'text' or f.get('role') not in ok_role or f.get('toc') \
                           or 'heading' not in (e.get('role'), f.get('role')):
                            continue
                        a, b = e['bbox'], f['bbox']
                        h = min(a[3] - a[1], b[3] - b[1])
                        size = max(l['size'] for l in e['lines'] + f['lines'])
                        if min(a[3], b[3]) - max(a[1], b[1]) < 0.6 * h or not 0 <= b[0] - a[2] <= 12 * size:
                            continue
                        t = ' '.join(l['text'] for l in e['lines'] + f['lines'])
                        k = _olkey(t)
                        if len(t) <= 100 and k in olmap and at_bookmark(k, CURP[0]) \
                           and text_key(e) != k and text_key(f) != k:
                            e['lines'] = e['lines'] + f['lines']
                            e['bbox'] = [min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3])]
                            e['role'] = 'heading'
                            e['hinfo'] = {'size': max(l['size'] for l in e['lines']), 'bold': True,
                                          'nk': numbering_kind(t)}
                            cands[:] = [c for c in cands if c[0] is not f and c[0] is not e]
                            cands.append((e, e['hinfo']))
                            del es[j]
                            break
                i += 1
        for _pg, elems, _ in laid:
            CURP[0] = _pg['pno']
            promote(elems, heading_keys(elems, set()))
            join_split(elems)
    if _hc('pdfrowjoin'):
        _join_cut_rows(laid)
    for _pg, _es, _ in laid:
        _table_title_rows(_es, cands)
    pos = {}

    def _walk(es):
        for e in es:
            pos.setdefault(id(e), len(pos))
            if e['type'] == 'box':
                _walk(e['kids'])
    for _, elems, _ in laid:
        _walk(elems)
    cands.sort(key=lambda c: pos.get(id(c[0]), len(pos)))
    _repeated_labels(laid, cands, n)
    if _hc('pdfheadcont'):
        _cont_heads(cands, olmap)
    _snap = {id(c[0]): dict(c[1]) for c in cands} if _hc('pdfleafrun') else None
    assign_levels(cands, outline, n)
    if _snap is not None and _leaf_runs(laid, cands, olmap):
        for _c in cands:
            _c[1].clear()
            _c[1].update(_snap[id(_c[0])])
        assign_levels(cands, outline, n)
    if _hc('pdfparts'):
        _part_titles(laid, cands)
    if _hc('pdftitlerun'):
        _title_runs(cands)
    if _hc('pdfrunparent'):
        _run_parents(cands)
    if _hc('pdfinvtitle'):
        _inverted_titles(cands)
    if _hc('pdflonehead'):
        _lone_heads(laid, cands, olmap, body_size)
    if _hc('pdftabcap'):
        for e, _ in list(cands):
            if e.pop('cap*', None):
                _drop_head(e, cands)
    if _hc('pdfoffmargin'):
        _off_margin_heads(laid, cands)
    if _hc('pdfendhead'):
        _end_heads(laid, cands)
    if _hc('pdfnohead'):
        _title_sublines(laid, cands, olmap)
    _web_capture_window(laid)
    B = Builder(raw, lex, n)
    _mark_raster_text_pages(laid)
    kids, page_mds, page_mds_x, soft = [], [], [], set()
    for pg, elems, chrome_el in laid:
        W, H, pno = pg['w'], pg['h'], pg['pno']
        for c in chrome_el:
            if c['type'] == 'header':
                kids.append(B.text_el(c, pno, H, 'header'))
        jout, mout = to_json_md(B, elems, pno, W, H)
        kids.extend(jout)
        for c in chrome_el:
            if c['type'] == 'footer':
                kids.append(B.text_el(c, pno, H, 'footer'))
        page_mds.append((pno, '\n\n'.join(m for m in mout if m.strip())))
        page_mds_x.append((pno, '\n\n'.join(a for a in (getattr(m, 'alt', None) if getattr(m, 'alt', None) is not None
                                                          else m for m in mout) if a.strip())))
        lead = _edge_leaf(elems, False)
        if lead is not None and lead.get('xprev'):
            soft.add(pno)
    _continue_tables(kids, page_mds, body_size, B, page_mds_x, {pg['pno']: (round(pg['w']), round(pg['h'])) for pg, _, _ in laid})
    doc = {'file name': os.path.basename(path), 'number of pages': n,
           'author': meta.get('Author'), 'title': meta.get('Title'),
           'creation date': meta.get('CreationDate'), 'modification date': meta.get('ModDate'),
           'kids': kids}
    return doc, page_mds, page_mds_x, soft, raw, laid, (t0, t1)


def doc_md(page_mds_x):
    return '\n\n'.join(m for _, m in _join_cont(page_mds_x, False) if m) + '\n'


def convert(path, out_dir, pages=None, workers=4, page_md=None, log=print):
    doc, page_mds, page_mds_x, soft, raw, laid, (t0, t1) = build(path, pages, workers)
    os.makedirs(out_dir, exist_ok=True)
    stem = os.path.splitext(os.path.basename(path))[0]
    with open(os.path.join(out_dir, stem + '.json'), 'w', encoding='utf-8') as f:
        json.dump(_jsonable(doc), f, ensure_ascii=False, indent=1)
    with open(os.path.join(out_dir, stem + '.md'), 'w', encoding='utf-8') as f:
        f.write(doc_md(page_mds_x))
    if page_md:
        write_page_md(page_mds, page_md, soft)
    stats = {'pages': len(raw), 'extract_s': round(t1 - t0, 1), 'total_s': round(time.time() - t0, 1),
             'page_s_max': round(max((p['secs'] for p in raw), default=0), 2),
             'errors': [p['pno'] for p in raw if p.get('error')]}
    log(json.dumps(stats))
    with open(os.path.join(out_dir, stem + '.layout.json'), 'w', encoding='utf-8') as f:
        json.dump(_jsonable([_diag(pg, elems, chrome_el) for pg, elems, chrome_el in laid]), f, ensure_ascii=False)
    return doc, page_mds, stats


def _web_capture_window(laid):
    seq = []

    def walk(es):
        for e in es:
            if e['type'] == 'box':
                walk(e['kids'])
            else:
                seq.append((es, e))
    for _pg, es, _ in laid:
        walk(es)
    tx = [k for k, (_, e) in enumerate(seq) if e['type'] == 'text']
    if len(tx) < 30:
        return

    def short(e):
        t = ' '.join(l['text'] for l in e['lines']).strip()
        return len(e['lines']) == 1 and len(t) <= 26 and not SENT_END_RE.search(t)
    nav = set()
    run = []
    for k in tx + [None]:
        if k is not None and short(seq[k][1]):
            run.append(k)
            continue
        if len(run) >= 6:
            nav.update(run)
        run = []
    if STATUTE[0] or 2 * sum(1 for _p, _e, _ in laid if _p['w'] > _p['h']) >= len(laid):
        return
    if len(nav) < 40 or len(nav) < 0.4 * len(tx) or not any(k in nav for k in tx[:40]):
        return
    _guard = _hc('pdfdropguard')
    if sum(1 for k in nav if seq[k][1].get('role') == 'list item'
           and not (_guard and not str(seq[k][1].get('mkind') or '').startswith('bullet'))) < 0.5 * len(nav):
        return
    drop = set()
    heads = [k for k in tx if seq[k][1].get('role') == 'heading' and k not in nav]
    if heads:
        top = max(max(l['size'] for l in seq[k][1]['lines']) for k in heads)
        start = next(k for k in heads if max(l['size'] for l in seq[k][1]['lines']) >= top - 0.5)
        before = [k for k in tx if k < start]
        if before and sum(1 for k in before if k in nav) >= 0.5 * len(before):
            drop.update(range(0, start))
        for h in [k for k in tx if k > start and seq[k][1].get('role') == 'heading']:
            nxt = [k for k in tx if k > h][:15]
            if len(nxt) >= 8 and sum(1 for k in nxt if k in nav) >= 0.6 * len(nxt):
                drop.update(range(h, len(seq)))
                break
    run = []
    for k in tx + [None]:
        if k is not None and k in nav:
            run.append(k)
            continue
        if len(run) >= 5:
            drop.update(run)
        run = []
    if len(drop) >= len(seq):
        return
    if _guard:
        def _nch(k):
            return sum(len(l['text']) for l in seq[k][1].get('lines') or [])
        tot = sum(_nch(k) for k in tx)
        if tot and sum(_nch(k) for k in drop if k in set(tx)) > 0.5 * tot:
            return
    for k in drop:
        es, e = seq[k]
        e['_web_drop'] = True
    for _pg, es, _ in laid:
        _strip_marked(es)


def _strip_marked(es):
    es[:] = [e for e in es if not e.get('_web_drop')]
    for e in es:
        if e['type'] == 'box':
            _strip_marked(e['kids'])


def _headless_tables(raw, chrome):
    def lines(c):
        return [l for p in c.get('paras', []) for l in p if l['text'].strip()]
    for P, N in zip(raw, raw[1:]):
        cp, cn = chrome.get(P['pno'], set()), chrome.get(N['pno'], set())
        tabs = [t for t in P['tables'] if not t.get('nested')]
        if not tabs or not N['segs']:
            continue
        t = max(tabs, key=lambda t: t['bbox'][3])
        nc = t['ncols']
        if nc < 2 or t['nrows'] < 3 or any(s['bbox'][1] >= t['bbox'][3] - 1 for i, s in enumerate(P['segs']) if i not in cp and 'note' not in s):
            continue
        cols = []
        for k in range(nc):
            cs = [c for c in t['cells'] if c['c'] == k and c['cs'] == 1 and lines(c)]
            if len(cs) < 2:
                break
            ls = [l['bbox'] for c in cs for l in lines(c)]
            cols.append((median([b[0] for b in ls], 0), median([b[2] for b in ls], 0), median([(b[0] + b[2]) / 2 for b in ls], 0),
                         min(c['bbox'][0] for c in cs), max(c['bbox'][2] for c in cs), max(b[2] for b in ls)))
        if len(cols) < nc:
            continue
        if any(a[3] < b[5] - 1 for b, a in zip(cols, cols[1:])):
            continue
        cols = [(a[0], a[1], a[2], min(a[3], a[0] - 1), max(a[4], a[5]), a[5]) for a in cols]
        cols = [a[:4] + (cols[k + 1][3] if k + 1 < nc else a[4],) + a[5:] for k, a in enumerate(cols)]
        keyed = sum(1 for r in range(1, t['nrows']) if any(c['c'] == 0 and c['r'] == r and lines(c) for c in t['cells'])) >= 0.8 * (t['nrows'] - 1)
        sz = median([l['size'] for c in t['cells'] for l in lines(c)], 10.0)
        body = [s for i, s in enumerate(N['segs']) if i not in cn and 'note' not in s and not s.get('rotated')]
        run, prev = [], None
        for r in _seg_rows(body):
            lh = max(4.0, r['bbox'][3] - r['bbox'][1])
            if prev is not None and r['bbox'][1] - prev > 2.2 * lh:
                break
            d = {}
            for s in [p for s in r['segs'] for p in s.get('parts') or [s]]:
                b = s['bbox']
                k = next((k for k, c in enumerate(cols) if c[3] - 2 <= b[0] and b[2] <= c[4] + 2
                          and (abs(b[0] - c[0]) <= 2.5 or abs(b[2] - c[1]) <= 2.5 or abs((b[0] + b[2]) / 2 - c[2]) <= 2.5)), None)
                if k is None or k in d or abs(s['size'] - sz) > 0.6:
                    d = None
                    break
                d[k] = s
            if not d:
                break
            run.append((r, d))
            prev = r['bbox'][3]
        def reads_on(a, b, k):
            return (b['bbox'][1] - a['bbox'][1] <= 1.75 * sz and a.get('bold') == b.get('bold') and _wraps(a, b, cols[k][5], sz)
                    and a['text'].strip()[-1:] not in ('.', ':', ';', '!', '?') and goes_on(a['text'], b['text']))
        while run and list(run[-1][1]) == [0] and not (len(run) > 1 and 0 in run[-2][1] and reads_on(run[-2][1][0], run[-1][1][0], 0)):
            run.pop()
        if len(run) < 2 or sum(1 for _, d in run if len(d) >= 2) < 1:
            continue
        top = run[0][0]['bbox'][1]
        if any(x['bbox'][1] < top + 1 for x in N['tables'] + [f for f in N['figures'] if not f.get('background')]):
            continue
        rows = []
        for r, d in run:
            if rows and (0 not in d if keyed else len(d) == 1 and 0 not in d) or rows and 0 in d and all(k in rows[-1] and reads_on(rows[-1][k][-1], s, k) for k, s in d.items()):
                for k, s in d.items():
                    rows[-1].setdefault(k, []).append(s)
            elif rows and list(d) == [0] and 0 in rows[-1] and _wraps(rows[-1][0][-1], d[0], cols[0][5], sz) and d[0]['bbox'][1] - rows[-1][0][-1]['bbox'][1] <= 1.75 * sz:
                rows[-1][0].append(d[0])
            else:
                rows.append({k: [s] for k, s in d.items()})
        cells = []
        for q, d in enumerate(rows):
            y0, y1 = min(s['bbox'][1] for v in d.values() for s in v), max(s['bbox'][3] for v in d.values() for s in v)
            for k in range(nc):
                cells.append({'r': q, 'c': k, 'rs': 1, 'cs': 1, 'bbox': (cols[k][3], y0, cols[k][4], y1),
                              'paras': [[{a: s.get(a) for a in ('text', 'bbox', 'size', 'bold', 'weight', 'font', 'color')} for s in d[k]]] if k in d else []})
        gone = {id(s) for r, _ in run for s in r['segs']}
        bb = (cols[0][3], top, cols[-1][4], max(r['bbox'][3] for r, _ in run))
        N['tables'].append({'bbox': bb, 'nrows': len(rows), 'ncols': nc, 'cells': cells, 'kind': 'aligned'})
        N['boxes'] = [b for b in N['boxes'] if frac_inside(b['bbox'], bb) < 0.9 and not (frac_inside(bb, b['bbox']) > 0.9 and area(b['bbox']) <= 1.5 * area(bb))]
        keep = [i for i, s in enumerate(N['segs']) if id(s) not in gone]
        chrome[N['pno']] = {j for j, i in enumerate(keep) if i in cn}
        N['segs'] = [N['segs'][i] for i in keep]


def _join_cut_rows(laid):
    def lines(c):
        return [l for p in c.get('paras', []) for l in p if l['text'].strip()]

    def row(t, r):
        return {c['c']: c for c in t['cells'] if c['r'] <= r < c['r'] + c['rs']}

    def texts(t, r):
        return [re.sub(r'\s+', '', ''.join(l['text'] for l in lines(c))) for _, c in sorted(row(t, r).items())]
    for (_, ea, _x), (_, eb, _y) in zip(laid, laid[1:]):
        a = next((e for e in reversed(ea) if not e.get('fnote')), None)
        b = eb[0] if eb else None
        if a is None or b is None or a['type'] != 'table' or b['type'] != 'table':
            continue
        A, T = a['table'], b['table']
        if A['ncols'] != T['ncols'] or A['ncols'] < 2 or A['nrows'] < 2 or A.get('nested') or T.get('nested'):
            continue
        h = 0
        while h < min(3, A['nrows'] - 1, T['nrows'] - 1) and any(texts(T, h)) and texts(T, h) == texts(A, h):
            h += 1
        ra, rb = row(A, A['nrows'] - 1), row(T, h)
        if any(c['rs'] > 1 or c['cs'] > 1 or c.get('tables') for c in list(ra.values()) + list(rb.values())):
            continue
        fill = [k for k in rb if lines(rb[k])]
        if not fill or not any(k in ra and lines(ra[k]) for k in range(A['ncols']) if k not in fill):
            continue
        ok = True
        for k in fill:
            la = lines(ra[k]) if k in ra else []
            if not la:
                ok = False
                break
            p, q = la[-1], lines(rb[k])[0]
            tp, tq = p['text'].strip(), q['text'].strip()
            right = max(l['bbox'][2] for c in A['cells'] if c['c'] == k and c['cs'] == 1 for l in lines(c))
            if (is_num(tp) or is_num(tq) or SENT_END_RE.search(tp) or abs(p['size'] - q['size']) > 0.3 or not (tq[:1].islower() or len(tp) >= 12 or _wide(tq[:1]))
                    or not _wraps(p, q, right, p['size'])):
                ok = False
                break
        if not ok:
            continue
        for k in fill:
            ra[k]['paras'][-1].extend(lines(rb[k]))
        if T['nrows'] - 1 <= h:
            del eb[0]
            continue
        T['cells'] = [dict(c, r=c['r'] - 1) if c['r'] > h else c for c in T['cells'] if c['r'] != h]
        T['nrows'] -= 1


_LABEL_NO_RE = re.compile(r'^\s*[^\W\d_]+\s*(?:\d{1,3}|[A-Z]|[IVX]{1,5})(?:[.:)\s]|$)')


def _data_banner(t, lines, txt, cands):
    if _LABEL_NO_RE.match(txt):
        return False
    size = max(l['size'] for l in lines)
    heads = [i['size'] for e, i in cands if i.get('size')]
    if heads and size >= min(heads) - 0.3:
        return False
    rows, cols, tx = set(), set(), []
    for c in t['cells']:
        x = ' '.join(l['text'] for p in c.get('paras') or () for l in p).strip()
        if c['r'] and x:
            rows.add(c['r'])
            cols.add(c['c'])
            tx.append(x)
    return len(rows) >= 2 and len(cols) >= 2 and len(tx) >= 0.6 * (t['nrows'] - 1) * t['ncols'] and max(len(x) for x in tx) <= 150 and sorted(len(x) for x in tx)[len(tx) // 2] <= 40 and not any(is_bullet_char(x[0]) for x in tx)


def _end_heads(laid, cands):
    if len({_head_text(c[0]) for c in cands}) < 3:
        return
    on = {id(c[0]): c for c in cands}
    es = [(pg, e) for pg, elems, _c in laid for e in elems if not e.get('fnote')]
    tail, n = [], 0
    for pg, e in reversed(es):
        t = _head_text(e) if e['type'] == 'text' else ''
        if pg['w'] > pg['h'] or e['type'] != 'text' or len(e['lines']) > 2 or len(t) > 80 or n > 5:
            break
        n += 1
        if id(e) not in on:
            tail.append(e)
            continue
        cols = [c[0] for c in pg.get('textcols') or ()] or ([pg['gutter'][0]] if pg.get('gutter') else [])
        lim = max([x for x in cols if x <= e['bbox'][0] + 3], default=-1e9)
        x0 = min(o['bbox'][0] for p, o in es if p is pg and o['type'] == 'text' and o['bbox'][0] >= lim - 3)
        if (e.get('hinfo') or {}).get('nk') or tail and (e['bbox'][0] - x0 < 3 * e['lines'][0]['size'] or abs(tail[-1]['bbox'][0] - e['bbox'][0]) <= 3):
            break
        _drop_head(e, cands)
        tail.append(e)


def _table_title_rows(elems, cands):
    i = 0
    while i < len(elems):
        e = elems[i]
        if e['type'] == 'box':
            _table_title_rows(e['kids'], cands)
        if e['type'] != 'table':
            i += 1
            continue
        t = e['table']
        row0 = [c for c in t['cells'] if c['r'] == 0]
        full = [c for c in row0 if c.get('paras') and any(ln['text'].strip() for p_ in c['paras'] for ln in p_)]
        if t.get('ncols', 1) < 2 and t.get('nrows', 1) > 1 or len(full) != 1 or full[0].get('cs', 1) != t['ncols'] \
                or full[0].get('rs', 1) != 1:
            i += 1
            continue
        c = full[0]
        lines = [ln for p_ in c['paras'] for ln in p_ if ln['text'].strip()]
        txt = ' '.join(ln['text'] for ln in lines).strip()
        mk = list_marker(txt)
        numbered = bool(numbering_kind(txt)) or (mk is not None and not is_bullet_char(mk[0]))
        bold = all(ln.get('weight', 400) >= 600 for ln in lines)
        if len(lines) > 2 or len(txt) > 80 or SENT_END_RE.search(txt) or txt.endswith(':') or not (numbered or bold and not _hc('pdftitlecell') and not (_hc('pdfbanner') and _data_banner(t, lines, txt, cands))) \
                or not re.search(r'[A-Za-z가-힣]', txt) or not_title_text(txt, False):
            i += 1
            continue
        h = {'type': 'text', 'lines': lines, 'bbox': c['bbox'], 'role': 'heading'}
        h['hinfo'] = {'size': max(ln['size'] for ln in lines), 'bold': bold, 'nk': numbering_kind(txt) or (marker_kind(mk) if numbered else None)}
        cands.append((h, h['hinfo']))
        if t['nrows'] <= 1:
            elems[i] = h
        else:
            t['cells'] = [dict(x, r=x['r'] - 1) for x in t['cells'] if x['r'] > 0]
            t['nrows'] -= 1
            t['bbox'] = (t['bbox'][0], c['bbox'][3], t['bbox'][2], t['bbox'][3])
            e['bbox'] = t['bbox']
            elems.insert(i, h)
            i += 1
        i += 1


def _repeated_labels(laid, cands, n):
    if n < 4:
        return
    occ = collections.defaultdict(list)

    def _clause_like(x):
        return x is not None and x['type'] == 'text' and bool(x.get('lines')) and bool(CLAUSE_HEAD_RE.match(' '.join(l['text'] for l in x['lines'])))

    def walk(es, pg):
        for k, e in enumerate(es):
            if e['type'] == 'box':
                walk(e['kids'], pg)
            elif e['type'] == 'text' and e.get('role') == 'heading':
                t = re.sub(r'\s+', '', ' '.join(l['text'] for l in e['lines']))
                if not t or len(t) > 40:
                    continue
                if (_hc('pdfchromebody') and _clause_like(e)
                        and not _clause_like(es[k + 1] if k + 1 < len(es) else None) and not _clause_like(es[k - 1] if k else None)):
                    continue
                W, H = pg['w'], pg['h']
                b = e['bbox']
                occ[(t, round(b[0] / (0.02 * W)), round(b[1] / (0.02 * H)))].append((pg['pno'], e))
    for pg, es, _ in laid:
        walk(es, pg)
    drop = set()
    for k, v in occ.items():
        pages = {p for p, _ in v}
        if len(pages) >= 3 and len(pages) >= 0.25 * n:
            for _, e in v:
                e['role'] = 'paragraph'
                e.pop('hinfo', None)
                drop.add(id(e))
    if drop:
        cands[:] = [c for c in cands if id(c[0]) not in drop]


def page_md_text(page_mds, soft=()):
    out = []
    page_mds = _join_cont(page_mds, True)
    for i, (p, m) in enumerate(page_mds):
        out.append(('\n' if i and p in soft else '\n\n' if i else '') + '<!-- page %d -->\n%s' % (p, m))
    return ''.join(out) + '\n'


def write_page_md(page_mds, path, soft=()):
    os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
    with open(path, 'w', encoding='utf-8') as f:
        f.write(page_md_text(page_mds, soft))


def _lex_table(lex, t):
    for c in t['cells']:
        for p in c.get('paras', []):
            for l in p:
                lex.add_line(l['text'])
        for sub in c.get('tables', []):
            _lex_table(lex, sub)


def _mark_raster_text_pages(laid):
    cnt = sorted(pg['nchars'] for pg, _, _ in laid if pg['nchars'] > 0)
    med = cnt[len(cnt) // 2] if cnt else 0
    for pg, elems, _ in laid:
        if pg['nchars'] > 0.03 * med:
            continue
        pa = pg['w'] * pg['h']
        for e in elems:
            if e['type'] != 'figure':
                continue
            f = e['fig']
            b = f['bbox']
            if f.get('raster') and (b[2] - b[0]) * (b[3] - b[1]) >= 0.5 * pa:
                f['ocr_needed'] = True


def _diag(pg, elems, chrome_el):
    def simp(e):
        d = {'type': e['type'], 'bbox': e['bbox'], 'role': e.get('role')}
        if e['type'] == 'box':
            d['kids'] = [simp(k) for k in e['kids']]
        if e['type'] == 'table':
            d['cells'] = [c['bbox'] for c in e['table']['cells']]
            d['kind'] = e['table'].get('kind')
        if e['type'] == 'text':
            d['text'] = e['lines'][0]['text'][:40]
        return d
    return {'pno': pg['pno'], 'w': pg['w'], 'h': pg['h'], 'elems': [simp(e) for e in elems],
            'chrome': [c['bbox'] for c in chrome_el], 'nchars': pg['nchars'], 'text_layer': pg['text_layer']}


def _jsonable(o):
    if isinstance(o, dict):
        return {k: _jsonable(v) for k, v in o.items() if not k.startswith('_')}
    if isinstance(o, (list, tuple)):
        return [_jsonable(v) for v in o]
    if isinstance(o, float):
        return round(o, 3)
    return o


_RSD_OUT = [None]
_RSD_HC = ['pdfaxislabel', 'pdfboxhead', 'pdfcapsub', 'pdfchromebody', 'pdfclause', 'pdfclauseitem', 'pdfcompact', 'pdfcontmerge', 'pdfcontpage', 'pdfcontrow', 'pdfcontweak', 'pdfdeepind', 'pdfdropguard', 'pdffigtext', 'pdfheadcont', 'pdficonfig', 'pdfinvtitle', 'pdfitlabel', 'pdfitlevel', 'pdfitshort', 'pdflabelbody', 'pdflabelcluster', 'pdflabelform', 'pdflabelindent', 'pdfladder', 'pdfladdercarry', 'pdfladderlow', 'pdfladderpara', 'pdfleadbold', 'pdfleafrun', 'pdflistglyph2', 'pdflisthan', 'pdflonehead', 'pdfnoteflat', 'pdfparts', 'pdfrepair', 'pdfroman', 'pdfrunparent', 'pdfsecrun', 'pdfsmallbold', 'pdfsubhead', 'pdftitleright', 'pdftitlerun', 'pdftocmulti', 'pdfunifloor', 'pdfunit', 'pdfvalueline', 'pdfvarytitle',
           'pdfgluemark', 'pdfnotepar', 'pdfrunin', 'pdfsigline', 'pdfbulind', 'pdfrestart1', 'pdftitleroot', 'pdfhalfpt', 'pdfjosa', 'pdfromanpar', 'pdftitlecell', 'pdflistx', 'pdfcheckbox',
           'pdfobullet', 'pdfissuer', 'pdflabelpair', 'pdftabcap', 'pdfnohead', 'pdfchrome2', 'pdfchrome1', 'pdffragkids', 'pdfcarryx', 'pdfcjkitem', 'pdfletsub', 'pdfoffmargin', 'pdfleadlabel', 'pdfeqline', 'pdfcarryitem', 'pdfolonce', 'pdfcaphead', 'pdfbandcell', 'pdfrowjoin', 'pdfsubtitle', 'pdfheadless', 'pdfstarnote', 'pdfdotwrap', 'pdfinlinenum', 'pdfrunhead', 'pdfleader', 'pdftitlenum', 'pdfbanner', 'pdfendhead', 'pdfcarryfig']
_RSD_HC163 = ['pdfboxcol', 'pdfdecattach', 'pdfhsplit', 'pdfletterinit', 'pdflistglyph2', 'pdflistwrap', 'pdfroman', 'pdfwrapstack',
              'pdfhangwrap', 'pdfcolover', 'pdfkvline', 'pdfgutter', 'pdfsidefig', 'pdfcolright', 'pdfcollist', 'pdfreadon', 'pdftextgrid', 'pdfcoljoin', 'pdftitlenum', 'pdfstamp']


def _rsd_core(raw, n, file_name, outline):
    from ... import _nat
    rs = _nat.rs
    if rs is None or not _nat.rs_on("pdf_doc") or not hasattr(rs, "pdf_doc_stage"):
        return None
    import os as _o
    from . import geom as _g
    from . import layout as _l
    flags = {k: bool(_hc(k)) for k in _RSD_HC}
    f163 = {k: bool(_l._hc163(k)) for k in _RSD_HC163}
    try:
        return rs.pdf_doc_stage(raw, n, file_name, outline, flags, f163, _g.BULLET_CHARS, bool(_g._JAMO), _g.LIST_RE.pattern,
                                float(_o.environ.get('ATPARSER_ICONFIG_AREA', '0.01')), _marks_small())
    except Exception:  # noqa: BLE001
        return None


def _rsd(path, raw, n, meta, outline, t0, t1):
    r = _rsd_core(raw, n, os.path.basename(path), outline)
    if r is None:
        return False
    d, pm, pmx, soft = r
    mv = (meta.get('Author'), meta.get('Title'), meta.get('CreationDate'), meta.get('ModDate'))
    if any(not (v is None or type(v) in (str, int, bool)) for v in mv):
        return False
    d['author'], d['title'] = mv[0], mv[1]
    d['creation date'], d['modification date'] = mv[2], mv[3]
    _RSD_OUT[0] = (d, pm, pmx, set(soft), raw, None, (t0, t1))
    _RSD_JSON[0] = d
    return True


_RSD_JSON = [None]


def _jfast(d):
    if d is _RSD_JSON[0]:
        _RSD_JSON[0] = None
        return dict(d)
    return json.loads(json.dumps(_jsonable(d), ensure_ascii=False))


_open_pdf_bare = _open_pdf


def _open_pdf(path):
    from . import actualtext
    pdf = _open_pdf_bare(path)
    actualtext.prepare(pdf)
    return pdf


_open_pdf_py = _open_pdf


def _open_pdf(path):
    from . import rspdf as _rp
    from . import widgets as _wg
    if _hc('pdfforms') and isinstance(path, (str, os.PathLike)) and _wg.has_forms(path):
        pdf = _open_pdf_py(path)
        _wg.add_field_chars(pdf)
        return pdf
    r = _rp.open_rs(path)
    if r is not None:
        return r
    return _open_pdf_py(path)


_outline_py = _outline


def _outline(pdf):
    if getattr(pdf, 'rd', None) is not None:
        from . import rspdf as _rp
        return _rp.outline(pdf, _outline_py)
    return _outline_py(pdf)
