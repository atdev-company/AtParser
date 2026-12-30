"""Applies replacement text declared for marked content."""
from __future__ import annotations

import unicodedata
from collections import Counter

MAX_GLYPHS = 4
MAX_TEXT = 8


def on():
    from ... import structure
    return structure.hconv({}, 'pdfactualtext')


def span_text(raw):
    if not isinstance(raw, bytes):
        return None
    try:
        if raw.startswith(b'\xfe\xff'):
            t = raw[2:].decode('utf-16-be')
        elif raw.startswith(b'\xef\xbb\xbf'):
            t = raw[3:].decode('utf-8')
        elif all(32 <= b < 127 for b in raw):
            t = raw.decode('ascii')
        else:
            return None
    except UnicodeDecodeError:
        return None
    if not t.strip() or len(t) > MAX_TEXT or any(c in '\xad\ufffd' or unicodedata.category(c) == 'Cc' for c in t):
        return None
    return t


def _anchor(m):
    return m is not None and len(m) == 1 and m != '\ufffd' and unicodedata.category(m) != 'Cc'


def _rest(vals, i, mapped, text):
    pre, post = ''.join(vals[:i]), ''.join(vals[i + 1:])
    if len(text) <= len(pre) + len(post) or not text.startswith(pre) or not text.endswith(post):
        return None
    x = text[len(pre):len(text) - len(post)]
    if not x.strip() or (mapped is not None and not (mapped.startswith(x) or mapped.endswith(x))):
        return None
    return x


def _values(glyphs, learned):
    vals = [learned.get(k, m if _anchor(m) else None) for k, m, _ in glyphs]
    return vals, [i for i, v in enumerate(vals) if v is None]


def learn(spans):
    learned = {}
    while True:
        votes = {}
        for glyphs, text in spans:
            vals, unk = _values(glyphs, learned)
            if len(unk) != 1:
                continue
            i = unk[0]
            x = _rest(vals, i, glyphs[i][1], text)
            if x is not None:
                votes.setdefault(glyphs[i][0], Counter())[x] += 1
        new = {}
        for k, c in votes.items():
            x, n = c.most_common(1)[0]
            if 2 * n > sum(c.values()):
                new[k] = x
        if not new:
            return learned
        learned.update(new)


def rewrite(glyphs, text, learned):
    shown = [learned.get(k, s) for k, _, s in glyphs]
    if unicodedata.normalize('NFKC', ''.join(shown)) == unicodedata.normalize('NFKC', text):
        return None
    vals, unk = _values(glyphs, learned)
    if len(unk) != 1:
        return None
    i = unk[0]
    x = _rest(vals, i, glyphs[i][1], text)
    if x is None:
        return None
    vals[i] = x
    return vals


def _mapped(font, cid):
    um = getattr(font, 'unicode_map', None)
    try:
        shown = font.to_unichr.__wrapped__(cid) if hasattr(font.to_unichr, '__wrapped__') else font.to_unichr(cid)
    except Exception:  # noqa: BLE001
        return None, '(cid:%d)' % cid
    if um is not None:
        try:
            return um.get_unichr(cid), shown
        except KeyError:
            return None, shown
    return shown, shown


class _Spans:
    def __init__(self):
        self.stack = []

    def begin(self, props, n_objs):
        ent = None
        if isinstance(props, dict) and 'ActualText' in props and not any(self.stack):
            t = span_text(_resolve(props['ActualText']))
            if t is not None:
                ent = (t, [], n_objs)
        self.stack.append(ent)

    def glyphs(self, font, seq):
        for ent in self.stack:
            if ent is not None:
                if len(ent[1]) <= MAX_GLYPHS:
                    ent[1].extend((font, cid) for b in seq if isinstance(b, bytes) for cid in font.decode(b))
                return

    def end(self):
        return self.stack.pop() if self.stack else None


def _resolve(v):
    from pdfminer.pdftypes import resolve1
    return resolve1(v)


def _records(pairs):
    return [((id(f), cid),) + _mapped(f, cid) for f, cid in pairs]


def _set_text(o, t):
    a = getattr(o, 'attr', None)
    if isinstance(a, dict):
        a['text'] = t
    else:
        o._text = t


def _state(dev):
    s = dev.__dict__.get('_actual')
    if s is None:
        s = dev._actual = _Spans()
    return s


def install():
    import pdfplumber.page as P
    Agg = P.PDFPageAggregatorWithMarkedContent
    if getattr(Agg, '_actualtext', False):
        return
    Agg._actualtext = True
    begin, end, rs = Agg.begin_tag, Agg.end_tag, Agg.render_string

    def begin_tag(self, tag, props=None):
        begin(self, tag, props)
        if on():
            item = getattr(self, 'cur_item', None)
            _state(self).begin(props, len(item._objs) if item is not None else 0)

    def render_string(self, textstate, seq, ncs, graphicstate):
        rs(self, textstate, seq, ncs, graphicstate)
        s = self.__dict__.get('_actual')
        if s is not None and s.stack and textstate.font is not None:
            s.glyphs(textstate.font, seq)

    def end_tag(self):
        end(self)
        s = self.__dict__.get('_actual')
        ent = s.end() if s is not None else None
        if ent is None:
            return
        text, pairs, start = ent
        objs = self.cur_item._objs[start:]
        if not 0 < len(pairs) <= MAX_GLYPHS or len(objs) != len(pairs):
            return
        new = rewrite(_records(pairs), text, {})
        if new is not None:
            for o, t in zip(objs, new):
                _set_text(o, t)

    Agg.begin_tag, Agg.end_tag, Agg.render_string = begin_tag, end_tag, render_string


def prepare(pdf):
    if not on() or getattr(pdf, '_actualtext_done', False):
        return
    pdf._actualtext_done = True
    try:
        _prepare(pdf)
    except Exception:  # noqa: BLE001
        pass


def _prepare(pdf):
    from pdfminer.pdfdevice import PDFTextDevice
    from pdfminer.pdfinterp import PDFPageInterpreter
    from pdfminer.pdfpage import PDFPage
    from pdfminer.pdftypes import resolve1, stream_value
    pages = []
    for p in PDFPage.create_pages(pdf.doc):
        try:
            if any(b'ActualText' in stream_value(c).get_data() for c in p.contents):
                pages.append(p)
        except Exception:  # noqa: BLE001
            continue
    if not pages:
        return
    spans, fonts = [], {}

    class Collector(PDFTextDevice):
        def __init__(self, rsrcmgr):
            super().__init__(rsrcmgr)
            self.s = _Spans()

        def begin_tag(self, tag, props=None):
            self.s.begin(props, 0)

        def end_tag(self):
            ent = self.s.end()
            if ent is not None and 0 < len(ent[1]) <= MAX_GLYPHS:
                spans.append((ent[1], ent[0]))

        def render_string(self, textstate, seq, ncs, graphicstate):
            if textstate.font is not None:
                self.s.glyphs(textstate.font, seq)

    rm = pdf.rsrcmgr
    for p in pages:
        dev = Collector(rm)
        try:
            PDFPageInterpreter(rm, dev).process_page(p)
        except Exception:  # noqa: BLE001
            continue
    cached = {id(f) for f in getattr(rm, '_cached_fonts', {}).values()}
    recs = []
    for pairs, text in spans:
        if all(id(f) in cached and not any(isinstance(w, str) for w in getattr(f, 'widths', {})) for f, _ in pairs):
            fonts.update((id(f), f) for f, _ in pairs)
            recs.append((_records(pairs), text))
    learned = learn(recs)
    today = {k: s for glyphs, _ in recs for k, _, s in glyphs}
    by_font = {}
    for (fid, cid), t in learned.items():
        if today.get((fid, cid)) != t:
            by_font.setdefault(fid, {})[cid] = t
    for fid, new in by_font.items():
        _override(fonts[fid], new)


def _override(font, new):
    orig = font.to_unichr

    def to_unichr(cid):
        t = new.get(cid)
        return t if t is not None else orig(cid)

    to_unichr.__wrapped__ = orig
    font.to_unichr = to_unichr
    font.__dict__.pop('_fp_cache', None)
