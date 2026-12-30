"""Reads meaning from glyph geometry."""
import collections
import re
import unicodedata

from .geom import clean_font, list_marker

SMALL_RATIO = (0.65, 0.88)
SIZE_EPS = 0.3
BASE_EPS = 0.3
_MONO = re.compile(r'mono|courier|consol|typewriter', re.I)
_TWO_CAPS = re.compile(r'[^\W\d_]{2}')
MARK_GAP = 0.1
MARK_OVER = 0.08
_KEY = r'(?:\d{1,3}|[A-Za-z]|[ivxIVX]{2,5}|[가-힣])'
_MARK = re.compile(r'\s*(?:[(\[（]' + _KEY + r'[)\]）]|' + _KEY + r'[)）]|(?:\d{1,3}|[A-Za-z가-힣])\.(?=[^\W\d_])|[①-⑳㉑-㉟㉠-㉻])(?=[^\s.,:;)\]）])')


def mark_end(seg):
    if seg.get('rotated'):
        return None
    m = _MARK.match(seg['text'])
    return m.end() if m else None


def mark_blank(text, glyphs, end):
    k = next((n for n, (i, _) in enumerate(glyphs) if i == end), 0)
    if not k:
        return text
    head = [c for _, c in glyphs[:k + 1]]
    gaps = [(b['x0'] - a['x1']) / max(1.0, min(a['size'], b['size'])) for a, b in zip(head, head[1:])]
    if not _alike_line(head[-2], head[-1]) or gaps[-1] < MARK_GAP or gaps[-1] < max(gaps[:-1], default=0.0) + MARK_OVER:
        return text
    return text[:end] + ' ' + text[end:]


def _alike_line(a, b):
    return abs(_base(a) - _base(b)) <= BASE_EPS * 3


def _upper_letter(ch):
    return unicodedata.category(ch) == 'Lu' and len(ch.lower()) == 1 and ch.lower() != ch


def caps_candidate(seg):
    if not seg.get('size_mix') or seg.get('rotated'):
        return False
    return any(all(map(_upper_letter, m)) for m in _TWO_CAPS.findall(seg['text']))


def glyphs_of(seg, chars):
    x0, top, x1, bottom = seg['bbox']
    inside = sorted((c for c in chars if c['x0'] >= x0 - 0.5 and c['x1'] <= x1 + 0.5 and top - 0.5 <= (c['top'] + c['bottom']) / 2 <= bottom + 0.5
                     and c.get('upright', True) and c['text'].strip()), key=lambda c: c['x0'])
    signs = [(t, c) for c in inside for t in (unicodedata.normalize('NFKC', c['text']) if '\ufb00' <= c['text'][:1] <= '\ufb06' else c['text'])
             if not t.isspace()]
    pos = [i for i, t in enumerate(seg['text']) if not t.isspace()]
    if len(signs) != len(pos) or any(seg['text'][i] != t for i, (t, _) in zip(pos, signs)):
        return None
    return [(i, c) for i, (_, c) in zip(pos, signs)]


def _base(c):
    m = c.get('matrix')
    return m[5] if m else -c['bottom']


def _alike(a, b):
    return a.get('fontname') == b.get('fontname') and abs(_base(a) - _base(b)) <= BASE_EPS


def _small_of(big, small):
    return _alike(big, small) and SMALL_RATIO[0] <= small['size'] / max(big['size'], 0.1) <= SMALL_RATIO[1]


def _shape(run):
    first, rest = run[0], run[1:]
    if all(_alike(first, c) and abs(c['size'] - first['size']) <= SIZE_EPS for c in rest):
        return 'flat'
    if _small_of(first, rest[0]) and all(_alike(rest[0], c) and abs(c['size'] - rest[0]['size']) <= SIZE_EPS for c in rest):
        return 'mixed'
    return None


def small_caps(text, glyphs):
    at = dict(glyphs)
    runs, run, lower = [], [], False
    for i, ch in enumerate(text + ' '):
        if i in at and _upper_letter(ch) and not _MONO.search(at[i].get('fontname') or ''):
            run.append(i)
            continue
        if ch.islower():
            lower = True
        if run:
            joined = (run[0] > 0 and text[run[0] - 1].islower()) or ch.islower()
            if not joined:
                runs.append(run)
            run = []
    shapes = [_shape([at[i] for i in r]) for r in runs]
    mixed = [r for r, s in zip(runs, shapes) if s == 'mixed' and len(r) >= 2]
    if not mixed:
        return text
    if lower:
        low = [i for r in mixed if len(r) >= 3 for i in r[1:]]
    else:
        big, small = at[mixed[0][0]], at[mixed[0][1]]
        low = []
        for r, s in zip(runs, shapes):
            g = at[r[0]]
            if s == 'mixed' and abs(g['size'] - big['size']) <= SIZE_EPS and abs(at[r[1]]['size'] - small['size']) <= SIZE_EPS and _alike(big, g):
                low += r[1:]
            elif s == 'flat' and _alike(big, g) and abs(g['size'] - small['size']) <= SIZE_EPS:
                low += r
            elif not (s == 'flat' and _alike(big, g) and abs(g['size'] - big['size']) <= SIZE_EPS):
                return text
        if len(low) < 2:
            return text
    if not low:
        return text
    whole = text.lower()
    if len(whole) != len(text):
        return text
    out = list(text)
    for i in low:
        out[i] = whole[i]
    return ''.join(out)


_WIDE = re.compile(r'[\u1100-\u11ff\u3040-\u30ff\u3130-\u318f\u3400-\u4dbf\u4e00-\u9fff\uac00-\ud7a3\uf900-\ufaff]')


def face_candidate(seg):
    t = seg['text']
    n = len(_WIDE.findall(t))
    return bool(n) and not seg.get('rotated') and n <= sum(not c.isspace() for c in t) - n and bool(list_marker(t.strip()))


def wide_face(glyphs):
    n = collections.Counter(c['fontname'] for _, c in glyphs if _WIDE.match(c['text']))
    top = n.most_common(1)
    return clean_font(top[0][0]) if top and top[0][1] >= 2 else None


def fix_page(d, chars_of, smallcaps=True, markgap=True, scriptface=True):
    todo = [(s, mark_end(s) if markgap else None, smallcaps and caps_candidate(s), scriptface and face_candidate(s)) for s in d.get('segs', ())]
    todo = [t for t in todo if t[1] is not None or t[2] or t[3]]
    if not todo:
        return
    chars = chars_of(d['pno'])
    for s, end, caps, face in todo:
        g = glyphs_of(s, chars)
        if g is None:
            continue
        if face:
            s['font'] = wide_face(g) or s['font']
        if caps:
            s['text'] = small_caps(s['text'], g)
        if end is not None:
            s['text'] = mark_blank(s['text'], g, end)


class Reader:
    def __init__(self, path, opener, level=None):
        self.path, self.opener, self.level, self.pdf = path, opener, level, None

    def __call__(self, pno):
        if self.pdf is None:
            self.pdf = self.opener(self.path)
        pg = self.pdf.pages[pno - 1]
        if self.level:
            try:
                self.level(pg)
            except (KeyError, TypeError, IndexError):
                pass
        try:
            pg = pg.dedupe_chars(tolerance=1)
        except Exception:  # noqa: BLE001
            pass
        return pg.chars

    def close(self):
        if self.pdf is not None:
            self.pdf.close()
            self.pdf = None
