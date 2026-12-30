# SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
# SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
# SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
# Contains parts derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine). See THIRD_PARTY_NOTICES.
"""Faster replacements for hot spots of the PDF libraries."""
import threading
import itertools
from operator import itemgetter

_done = [False]
_TOK = {}
VERIFIED = {'pdfplumber': '0.11.10', 'pdfminer': '20260107'}


def _versions_ok():
    try:
        import pdfplumber
        import pdfminer
        return pdfplumber.__version__ == VERIFIED['pdfplumber'] and pdfminer.__version__ == VERIFIED['pdfminer']
    except Exception:  # noqa: BLE001
        return False


def _patch_dedupe():
    import pdfplumber.utils as U
    import pdfplumber.utils.text as T
    cluster_objects = T.cluster_objects

    def buckets(items, name, tol):
        vals = sorted({it[name] for it in items})
        cid = {}
        k = 0
        last = None
        for v in vals:
            if last is not None and not (v <= (last + tol)):
                k += 1
            cid[v] = k
            last = v
        out = [[] for _ in range(k + 1)]
        for it in items:
            out[cid[it[name]]].append(it)
        return out

    def dedupe_chars(chars, tolerance=1, extra_attrs=("fontname", "size")):
        key = itemgetter(*("upright", "text"), *(extra_attrs or tuple()))
        pos_key = itemgetter("doctop", "x0")
        out = []
        sorted_chars = sorted(chars, key=key)
        for grp, grp_chars in itertools.groupby(sorted_chars, key=key):
            grp_chars = list(grp_chars)
            if len(grp_chars) == 1:
                out.append(grp_chars[0])
                continue
            if tolerance == 0:
                for y_cluster in cluster_objects(grp_chars, itemgetter("doctop"), tolerance):
                    for x_cluster in cluster_objects(y_cluster, itemgetter("x0"), tolerance):
                        out.append(sorted(x_cluster, key=pos_key)[0])
                continue
            xs = [c["x0"] for c in grp_chars]
            if not any(x != x for x in xs):
                xs.sort()
                prev = xs[0]
                for x in xs[1:]:
                    if x <= prev + tolerance:
                        break
                    prev = x
                else:
                    out.extend(grp_chars)
                    continue
            for y_cluster in buckets(grp_chars, "doctop", tolerance):
                if len(y_cluster) == 1:
                    out.append(y_cluster[0])
                    continue
                for x_cluster in buckets(y_cluster, "x0", tolerance):
                    out.append(x_cluster[0] if len(x_cluster) == 1 else min(x_cluster, key=pos_key))
        pos = {id(c): i for i, c in enumerate(chars)}
        return sorted(out, key=lambda c: pos[id(c)])

    T.dedupe_chars = dedupe_chars
    U.dedupe_chars = dedupe_chars


class FChar2:
    __slots__ = ('attr',)

    def _get_mcid(self):
        return self.attr['mcid']

    def _set_mcid(self, v):
        self.attr['mcid'] = v

    def _get_tag(self):
        return self.attr['tag']

    def _set_tag(self, v):
        self.attr['tag'] = v

    def _get_render(self):
        return self.attr['render']

    def _set_render(self, v):
        self.attr['render'] = v
    mcid = property(_get_mcid, _set_mcid)
    tag = property(_get_tag, _set_tag)
    render = property(_get_render, _set_render)


PAGE = [None]


class page_scope:
    def __init__(self, pg):
        self.pg = pg

    def __enter__(self):
        pg = self.pg
        try:
            mb = pg.mediabox
            PAGE[0] = (pg.page_number, pg.pdf.unicode_norm, pg.height, mb[0], mb[1], pg.initial_doctop, pg.pdf.laparams is None, pg.bbox, mb)
        except Exception:  # noqa: BLE001
            PAGE[0] = None
        return self

    def __exit__(self, *a):
        PAGE[0] = None
        return False


class FChar(__import__('pdfminer.layout', fromlist=['LTChar']).LTChar):
    pass


def _patch_process_object():
    import pdfplumber.page as P
    resolve_all = P.resolve_all
    LTChar, LTTextContainer, LTCurve = P.LTChar, P.LTTextContainer, P.LTCurve
    normalize_unicode, resolve_and_decode, fix_fontname_bytes = P.normalize_unicode, P.resolve_and_decode, P.fix_fontname_bytes
    lt_pat = P.lt_pat
    re_sub = P.re.sub
    kinds = {}
    SIMPLE = (float, int, str, bool, type(None))
    OKM = (int, type(None))
    OKT = (str, type(None))
    kinds[FChar] = 'char'
    kinds[FChar2] = 'char'
    ncs_cache = {}

    def page_consts(self):
        c = self.__dict__.get('_fp_po')
        bbox, mb = self.bbox, self.mediabox
        if c is None or c[0] is not bbox or c[1] is not mb:
            h = self.height
            c = self._fp_po = (bbox, mb, h, mb[0], mb[1], mb[1] + h, self.initial_doctop, self.page_number)
        return c

    def process_object(self, obj):
        cls = obj.__class__
        if cls is FChar2:
            return obj.attr
        c = self.__dict__.get('_fp_po')
        if c is None or c[0] is not self.bbox or c[1] is not self.mediabox:
            c = page_consts(self)
        _, _, H, mb_x0, mb_top, mb_y, doctop0, pno = c
        d = obj.__dict__
        if cls is FChar:
            fn = d['fontname']
            nm = d['ncs'].name
            mcid = d['mcid']
            tag = d['tag']
            if type(fn) is str and type(nm) is str and type(mcid) in OKM and type(tag) in OKT:
                v = ncs_cache.get(nm)
                if v is None:
                    v = ncs_cache[nm] = resolve_and_decode(nm)
                text = d['_text']
                if self.pdf.unicode_norm is not None:
                    text = normalize_unicode(self.pdf.unicode_norm, text)
                gs = d['graphicstate']
                sc = gs.scolor
                nc = gs.ncolor
                y0 = d['y0']
                y1 = d['y1']
                x0 = d['x0']
                x1 = d['x1']
                top = (H - y1) + mb_top
                if mb_x0 != 0:
                    x0 += mb_x0
                    x1 += mb_x0
                return {'matrix': d['matrix'], 'fontname': fn, 'adv': d['adv'], 'upright': d['upright'], 'x0': x0, 'y0': y0,
                        'x1': x1, 'y1': y1, 'width': d['width'], 'height': d['height'], 'size': d['size'],
                        'render': d['render'], 'mcid': mcid, 'tag': tag, 'object_type': 'char', 'page_number': pno,
                        'ncs': v, 'text': text, 'stroking_color': sc if isinstance(sc, tuple) else (sc,),
                        'non_stroking_color': nc if isinstance(nc, tuple) else (nc,), 'top': top,
                        'bottom': (H - y0) + mb_top, 'doctop': doctop0 + top}
        kind = kinds.get(cls)
        if kind is None:
            kind = kinds[cls] = re_sub(lt_pat, "", cls.__name__).lower()
        all_attrs = P.ALL_ATTRS
        attr = {}
        is_curve = isinstance(obj, LTCurve)
        for k, v in d.items():
            if k in all_attrs:
                t = type(v)
                if t in SIMPLE:
                    attr[k] = v
                elif t is tuple and all(type(e) in SIMPLE for e in v):
                    attr[k] = v
                elif k == 'pts' and is_curve:
                    attr[k] = None
                else:
                    attr[k] = resolve_all(v)

        attr["object_type"] = kind
        attr["page_number"] = pno

        for cs in ["ncs", "scs"]:
            if hasattr(obj, cs):
                attr[cs] = resolve_and_decode(getattr(obj, cs).name)

        if isinstance(obj, (LTChar, LTTextContainer)):
            text = obj.get_text()
            attr["text"] = (
                normalize_unicode(self.pdf.unicode_norm, text)
                if self.pdf.unicode_norm is not None
                else text
            )

        if isinstance(obj, LTChar):
            gs = obj.graphicstate
            attr["stroking_color"] = (
                gs.scolor if isinstance(gs.scolor, tuple) else (gs.scolor,)
            )
            attr["non_stroking_color"] = (
                gs.ncolor if isinstance(gs.ncolor, tuple) else (gs.ncolor,)
            )
            if isinstance(attr["fontname"], bytes):
                attr["fontname"] = fix_fontname_bytes(attr["fontname"])

        elif is_curve:
            if 'pts' in attr:
                attr["pts"] = [(mb_x0 + p[0], mb_y - p[1]) for p in obj.pts]
            else:
                attr["pts"] = list(map(self.point2coord, attr["pts"]))
            attr["path"] = [(seg[0], *[(mb_x0 + p[0], mb_y - p[1]) for p in seg[1:]]) for seg in obj.original_path]
            attr["dash"] = obj.dashing_style

        if "y0" in attr:
            attr["top"] = (H - attr["y1"]) + mb_top
            attr["bottom"] = (H - attr["y0"]) + mb_top
            attr["doctop"] = doctop0 + attr["top"]

        if "x0" in attr and mb_x0 != 0:
            attr["x0"] = attr["x0"] + mb_x0
            attr["x1"] = attr["x1"] + mb_x0

        return attr

    P.Page.process_object = process_object


class _QuietLog:
    __slots__ = ('_l',)

    def __init__(self, lg):
        self._l = lg

    def debug(self, *a, **k):
        return None

    def __getattr__(self, name):
        return getattr(self._l, name)


def _patch_logs():
    import logging
    import importlib
    for name in ('psparser', 'pdfinterp', 'converter', 'pdffont', 'pdfdocument', 'pdfparser', 'pdfpage', 'cmapdb', 'encodingdb'):
        try:
            m = importlib.import_module('pdfminer.' + name)
        except Exception:  # noqa: BLE001
            continue
        lg = getattr(m, 'log', None)
        if isinstance(lg, logging.Logger) and not lg.isEnabledFor(logging.DEBUG):
            m.log = _QuietLog(lg)


def _patch_tokenizer():
    import re
    import pdfminer.psparser as PS
    MAIN = PS.PSBaseParser._parse_main
    PSEOF = PS.PSEOF
    KWD, LIT = PS.KWD, PS.LIT
    KDB, KDE = PS.KEYWORD_DICT_BEGIN, PS.KEYWORD_DICT_END
    HEX_PAIR, SPC = PS.HEX_PAIR, PS.SPC
    FAST = re.compile(rb"""\s*(?:
        ([-+\d]\d*\.\d*|\.\d*)(?=\D)
       |([-+\d]\d*)(?=[^\d.])
       |([A-Za-z][^#/%\[\]()<>{}\s]*)(?=[#/%\[\]()<>{}\s])
       |(/[^#/%\[\]()<>{}\s]*)(?=[/%\[\]()<>{}\s])
       |(\([^()\\]*\))
       |(<[0-9a-fA-F\s]*>)(?=[^>])
       |([\[\]{}])
       |(<<)
       |(>>)
    )""", re.X)
    fast_match = FAST.match
    orig_nexttoken = PS.PSBaseParser.nexttoken
    bytes_fromhex = bytes.fromhex

    def nexttoken(self):
        if self.eof:
            raise PSEOF("Unexpected EOF")
        toks = self._tokens
        while not toks:
            buf = self.buf
            cp = self.charpos
            if cp < len(buf) and self._parse1.__func__ is MAIN:
                m = fast_match(buf, cp)
                if m is not None:
                    g = m.lastindex
                    j = m.start(g)
                    e = m.end(g)
                    tok = None
                    if g <= 2:
                        try:
                            tok = float(buf[j:e]) if g == 1 else int(buf[j:e])
                        except ValueError:
                            self.charpos = e
                            continue
                        self.charpos = e
                    elif g == 3:
                        raw = buf[j:e]
                        if raw == b"true":
                            tok = True
                        elif raw == b"false":
                            tok = False
                        else:
                            tok = KWD(raw)
                        self.charpos = e
                    elif g == 4:
                        raw = buf[j + 1:e]
                        try:
                            name = str(raw, "utf-8")
                        except Exception:  # noqa: BLE001
                            name = raw
                        tok = LIT(name)
                        self.charpos = e
                    elif g == 5:
                        tok = buf[j + 1:e - 1]
                        self.charpos = e
                    elif g == 6:
                        hx = SPC.sub(b"", buf[j + 1:e - 1])
                        if len(hx) % 2:
                            m = None
                        else:
                            tok = bytes_fromhex(hx.decode("ascii"))
                            self.charpos = e
                    elif g == 7:
                        tok = KWD(buf[j:e])
                        self.charpos = e
                    elif g == 8:
                        tok = KDB
                        self.charpos = e
                    else:
                        tok = KDE
                        self.charpos = e
                    if m is not None:
                        self._curtokenpos = self.bufpos + j
                        return (self._curtokenpos, tok)
            try:
                changed_stream = self.fillbuf()
                if changed_stream and self._curtoken:
                    self._parse1(b"\n", 0)
                else:
                    self.charpos = self._parse1(self.buf, self.charpos)
            except PSEOF:
                self.charpos = self._parse1(b"\n", 0)
                self.eof = True
                if not toks:
                    raise
        return toks.pop(0)

    PS.PSBaseParser.nexttoken = nexttoken
    PS.PSBaseParser._orig_nexttoken = orig_nexttoken
    _TOK.update(match=fast_match, MAIN=MAIN, KWD=KWD, LIT=LIT, SPC=SPC)


def _patch_content_parser():
    import pdfminer.psparser as PS
    import pdfminer.pdfinterp as PI
    from pdfminer import settings
    from pdfminer.utils import choplist
    PSLiteral, PSKeyword, PSTypeError, PSSyntaxError, PSException = PS.PSLiteral, PS.PSKeyword, PS.PSTypeError, PS.PSSyntaxError, PS.PSException
    literal_name = PS.literal_name
    KAB, KAE, KDB, KDE, KPB, KPE = (PS.KEYWORD_ARRAY_BEGIN, PS.KEYWORD_ARRAY_END, PS.KEYWORD_DICT_BEGIN,
                                    PS.KEYWORD_DICT_END, PS.KEYWORD_PROC_BEGIN, PS.KEYWORD_PROC_END)
    CP = PI.PDFContentParser
    KBI, KID = CP.KEYWORD_BI, CP.KEYWORD_ID
    if CP.flush is not PI.PDFContentParser.flush or CP.do_keyword.__qualname__ != 'PDFContentParser.do_keyword':
        return
    SIMPLE = (int, float, str, bytes, bool)

    def nextobject(self):
        results = self.results
        nexttoken = self.nexttoken
        while not results:
            (pos, token) = nexttoken()
            t = type(token)
            if t in SIMPLE or t is PSLiteral:
                self.curstack.append((pos, token))
            elif t is PSKeyword:
                if token is KAB:
                    self.start_type(pos, "a")
                elif token is KAE:
                    try:
                        self.push(self.end_type("a"))
                    except PSTypeError:
                        if settings.STRICT:
                            raise
                elif token is KDB:
                    self.start_type(pos, "d")
                elif token is KDE:
                    try:
                        (pos, objs) = self.end_type("d")
                        if len(objs) % 2 != 0:
                            error_msg = f"Invalid dictionary construct: {objs!r}"
                            raise PSSyntaxError(error_msg)
                        d = {literal_name(k): v for (k, v) in choplist(2, objs) if v is not None}
                        self.push((pos, d))
                    except PSTypeError:
                        if settings.STRICT:
                            raise
                elif token is KPB:
                    self.start_type(pos, "p")
                elif token is KPE:
                    try:
                        self.push(self.end_type("p"))
                    except PSTypeError:
                        if settings.STRICT:
                            raise
                elif token is KBI or token is KID:
                    self.do_keyword(pos, token)
                else:
                    self.curstack.append((pos, token))
            elif isinstance(token, (int, float, bool, str, bytes, PSLiteral)):
                self.curstack.append((pos, token))
            else:
                self.do_keyword(pos, token)
                raise PSException
            if self.context:
                continue
            objs = self.curstack
            self.curstack = []
            results.extend(objs)
        return results.pop(0)

    CP.nextobject = nextobject


def _patch_execute():
    import pdfminer.psparser as PS
    import pdfminer.pdfinterp as PI
    from pdfminer import settings
    PSKeyword, PSEOF = PS.PSKeyword, PS.PSEOF
    keyword_name = PI.keyword_name
    PDFContentParser, stream_value = PI.PDFContentParser, PI.stream_value
    log = PI.log
    PDFInterpreterError = PI.PDFInterpreterError
    fast_match, MAIN, KWD, LIT, SPC = _TOK['match'], _TOK['MAIN'], _TOK['KWD'], _TOK['LIT'], _TOK['SPC']
    KBI, KID = PDFContentParser.KEYWORD_BI, PDFContentParser.KEYWORD_ID
    bytes_fromhex = bytes.fromhex

    def execute(self, streams):
        valid_streams = []
        self.stream_ids.clear()
        for obj in streams:
            stream = stream_value(obj)
            if stream.objid is None:
                log.warning("Execute called on non-indirect object (inline image?) %r", stream)
                continue
            if stream.objid in self.parent_stream_ids:
                log.warning("Refusing to execute circular reference to content stream %d", stream.objid)
            else:
                valid_streams.append(stream)
                self.stream_ids.add(stream.objid)
        try:
            parser = PDFContentParser(valid_streams)
        except PSEOF:
            return
        table = {}
        traw = {}
        nextobject = parser.nextobject
        while True:
            if (parser._parse1.__func__ is MAIN and not parser.context and not parser.results
                    and not parser.curstack and not parser._tokens and not parser.eof):
                buf = parser.buf
                cp = parser.charpos
                if cp < len(buf):
                    while True:
                        m = fast_match(buf, cp)
                        if m is None:
                            break
                        g = m.lastindex
                        if g > 6:
                            break
                        j = m.start(g)
                        e = m.end(g)
                        if g == 3:
                            raw = buf[j:e]
                            ent = traw.get(raw)
                            if ent is None:
                                if raw == b"true":
                                    self.argstack.append(True)
                                elif raw == b"false":
                                    self.argstack.append(False)
                                else:
                                    kw = KWD(raw)
                                    if kw is KBI or kw is KID:
                                        break
                                    ent = table.get(kw)
                                    if ent is None:
                                        name = keyword_name(kw)
                                        method = "do_{}".format(name.replace("*", "_a").replace('"', "_w").replace("'", "_q"))
                                        if hasattr(self, method):
                                            func = getattr(self, method)
                                            ent = table[kw] = (name, func, func.__code__.co_argcount - 1)
                                        else:
                                            ent = table[kw] = (name, None, 0)
                                    traw[raw] = ent
                            if ent is not None:
                                name, func, nargs = ent
                                if func is not None:
                                    if nargs:
                                        st = self.argstack
                                        ln = len(st)
                                        if ln >= nargs:
                                            args = st[ln - nargs:]
                                            del st[ln - nargs:]
                                            func(*args)
                                        else:
                                            del st[:]
                                    else:
                                        func()
                                elif settings.STRICT:
                                    error_msg = f"Unknown operator: {name!r}"
                                    raise PDFInterpreterError(error_msg)
                        elif g <= 2:
                            try:
                                v = float(buf[j:e]) if g == 1 else int(buf[j:e])
                            except ValueError:
                                cp = e
                                continue
                            self.argstack.append(v)
                        elif g == 4:
                            raw = buf[j + 1:e]
                            try:
                                name = str(raw, "utf-8")
                            except Exception:  # noqa: BLE001
                                name = raw
                            self.argstack.append(LIT(name))
                        elif g == 5:
                            self.argstack.append(buf[j + 1:e - 1])
                        else:
                            hx = SPC.sub(b"", buf[j + 1:e - 1])
                            if len(hx) % 2:
                                break
                            self.argstack.append(bytes_fromhex(hx.decode("ascii")))
                        cp = e
                    parser.charpos = cp
            try:
                (_, obj) = nextobject()
            except PSEOF:
                break
            if isinstance(obj, PSKeyword):
                ent = table.get(obj)
                if ent is None:
                    name = keyword_name(obj)
                    method = "do_{}".format(name.replace("*", "_a").replace('"', "_w").replace("'", "_q"))
                    if hasattr(self, method):
                        func = getattr(self, method)
                        ent = table[obj] = (name, func, func.__code__.co_argcount - 1)
                    else:
                        ent = table[obj] = (name, None, 0)
                name, func, nargs = ent
                if func is not None:
                    if nargs:
                        args = self.pop(nargs)
                        if len(args) == nargs:
                            func(*args)
                    else:
                        func()
                elif settings.STRICT:
                    error_msg = f"Unknown operator: {name!r}"
                    raise PDFInterpreterError(error_msg)
            else:
                self.push(obj)

    PI.PDFPageInterpreter.execute = execute


def _patch_decode_text():
    import pdfplumber.page as P
    import pdfplumber.utils.pdfinternals as I
    orig = I.decode_text
    cache = {}

    def decode_text(s):
        t = type(s)
        if t is str or t is bytes:
            r = cache.get(s)
            if r is None:
                r = orig(s)
                if len(cache) < 20000:
                    cache[s] = r
            return r
        return orig(s)

    I.decode_text = decode_text
    P.decode_text = decode_text
    try:
        import pdfplumber.utils as U
        U.decode_text = decode_text
    except Exception:  # noqa: BLE001
        pass


_pdfium = _Image = None
_FAST = [False]
_RS = {}


class render_scope:
    def __init__(self, path):
        self.path = path

    def __enter__(self):
        _RS.clear()
        if isinstance(self.path, str) and _done[0] and self.path:
            import pathlib
            _RS.update(path=str(pathlib.Path(self.path)), doc=None, pages={})
        return self

    def __exit__(self, *a):
        try:
            for pg in _RS.get('pages', {}).values():
                try:
                    pg.close()
                except Exception:  # noqa: BLE001
                    pass
            if _RS.get('doc') is not None:
                _RS['doc'].close()
        except Exception:  # noqa: BLE001
            pass
        _RS.clear()
        return False


def _patch_render():
    global _pdfium, _Image
    import pathlib
    import pdfplumber.display as D
    import pypdfium2 as _pdfium
    from PIL import Image as _Image
    _FAST[0] = True
    orig = D.get_page_image
    pypdfium2 = D.pypdfium2
    MalformedPDFException = D.MalformedPDFException

    def get_page_image(stream, path, page_ix, resolution, password, antialias=False):
        if not _RS or password is not None or not path or str(path) != _RS.get('path'):
            return orig(stream, path, page_ix, resolution, password, antialias)
        try:
            doc = _RS['doc']
            if doc is None:
                try:
                    doc = _RS['doc'] = pypdfium2.PdfDocument(path, password=password)
                except pypdfium2.PdfiumError as e:
                    raise MalformedPDFException(e)
            page = _RS['pages'].get(page_ix)
            if page is None:
                page = _RS['pages'][page_ix] = doc.get_page(page_ix)
            img = page.render(
                scale=resolution / 72,
                no_smoothtext=not antialias,
                no_smoothpath=not antialias,
                no_smoothimage=not antialias,
                prefer_bgrx=True,
            ).to_pil()
            return img.convert("RGB")
        except MalformedPDFException:
            raise
        except Exception:  # noqa: BLE001
            return orig(stream, path, page_ix, resolution, password, antialias)

    D.get_page_image = get_page_image


def _patch_render_string():
    import pdfminer.converter as C
    import pdfminer.layout as L
    import pdfminer.pdfdevice as PD
    import pdfminer.pdffont as PF
    import pdfplumber.page as P
    from . import fakebold
    if not fakebold._done[0]:
        return
    Agg = P.PDFPageAggregatorWithMarkedContent
    orig_rsh = Agg.render_string_horizontal
    if (orig_rsh is not PD.PDFTextDevice.render_string_horizontal or Agg.render_char is not P.PDFPageAggregatorWithMarkedContent.render_char
            or Agg.tag_cur_item is not P.PDFPageAggregatorWithMarkedContent.tag_cur_item):
        return
    LTChar, LTContainer = L.LTChar, L.LTContainer
    PDFUnicodeNotDefined = PF.PDFUnicodeNotDefined
    new_char = object.__new__
    FC = FChar
    FC2 = FChar2
    CUR = fakebold._CUR
    resolve_and_decode, normalize_unicode = P.resolve_and_decode, P.normalize_unicode
    ncs2 = {}
    OKM = (int, type(None))
    OKT = (str, type(None))
    logger = PD.logger
    mark_cls = Agg

    def render_string_horizontal(self, seq, matrix, pos, font, fontsize, scaling, charspace, wordspace, rise, dxscale, ncs,
                                 graphicstate):
        ci = self.cur_item
        if (type(self) is not mark_cls or font.is_vertical() or type(ci).add is not LTContainer.add
                or self.render_char.__func__ is not mark_cls.render_char):
            return orig_rsh(self, seq, matrix, pos, font, fontsize, scaling, charspace, wordspace, rise, dxscale, ncs,
                            graphicstate)
        n0 = len(ci._objs)
        try:
            return fused(self, ci, seq, matrix, pos, font, fontsize, scaling, charspace, wordspace, rise, dxscale, ncs,
                         graphicstate)
        except Exception:  # noqa: BLE001
            del ci._objs[n0:]
            return orig_rsh(self, seq, matrix, pos, font, fontsize, scaling, charspace, wordspace, rise, dxscale, ncs,
                            graphicstate)

    def fused(self, ci, seq, matrix, pos, font, fontsize, scaling, charspace, wordspace, rise, dxscale, ncs, graphicstate):
        (x, y) = pos
        needcharspace = False
        a, b, c, d, e, f = matrix
        objs = ci._objs
        fname = font.fontname
        descent = font.get_descent() * fontsize
        bt = descent + rise
        tp = bt + fontsize
        fc = font.__dict__.get('_fp_cache')
        if fc is None:
            fc = font._fp_cache = {}
        render = CUR[0]
        mcid = self.cur_mcid
        tag = self.cur_tag
        pg = PAGE[0]
        direct = False
        if (pg is not None and pg[0] == self.pageno and pg[6] and self.laparams is None and type(fname) is str
                and type(ncs.name) is str and type(mcid) in OKM and type(tag) in OKT):
            direct = True
            _, unorm, H, mb_x0, mb_top, doctop0, _, _, _ = pg
            pno = pg[0]
            nm = ncs.name
            ncsv = ncs2.get(nm)
            if ncsv is None:
                ncsv = ncs2[nm] = resolve_and_decode(nm)
            sc = graphicstate.scolor
            nc = graphicstate.ncolor
            sct = sc if isinstance(sc, tuple) else (sc,)
            nct = nc if isinstance(nc, tuple) else (nc,)
            upr = a * d * scaling > 0 and b * c <= 0
        for obj in seq:
            if isinstance(obj, (int, float)):
                x -= obj * dxscale
                needcharspace = True
            elif isinstance(obj, bytes):
                for cid in font.decode(obj):
                    if needcharspace:
                        x += charspace
                    ent = fc.get(cid)
                    if ent is None:
                        try:
                            text = font.to_unichr(cid)
                            assert isinstance(text, str), str(type(text))
                            cacheable = True
                        except PDFUnicodeNotDefined:
                            text = self.handle_undefined_char(font, cid)
                            cacheable = False
                        textwidth = font.char_width(cid)
                        font.char_disp(cid)
                        ent = (text, textwidth)
                        if cacheable:
                            fc[cid] = ent
                    else:
                        text, textwidth = ent
                    m4 = x * a + y * c + e
                    m5 = x * b + y * d + f
                    adv = textwidth * fontsize * scaling
                    left1 = a * 0 + c * bt + m4
                    bottom1 = b * 0 + d * bt + m5
                    right1 = a * adv + c * bt + m4
                    bottom2 = b * adv + d * bt + m5
                    right2 = a * adv + c * tp + m4
                    top1 = b * adv + d * tp + m5
                    left2 = a * 0 + c * tp + m4
                    top2 = b * 0 + d * tp + m5
                    x0 = min(left1, left2, right1, right2)
                    y0 = min(bottom1, bottom2, top1, top2)
                    x1 = max(left1, left2, right1, right2)
                    y1 = max(bottom1, bottom2, top1, top2)
                    if x1 < x0:
                        (x0, x1) = (x1, x0)
                    if y1 < y0:
                        (y0, y1) = (y1, y0)
                    height = y1 - y0
                    if direct:
                        top = (H - y1) + mb_top
                        item = new_char(FC2)
                        item.attr = {
                            'matrix': (a, b, c, d, m4, m5), 'fontname': fname, 'adv': adv, 'upright': upr,
                            'x0': x0 + mb_x0 if mb_x0 != 0 else x0, 'y0': y0, 'x1': x1 + mb_x0 if mb_x0 != 0 else x1, 'y1': y1,
                            'width': x1 - x0, 'height': height, 'size': height, 'render': render, 'mcid': mcid, 'tag': tag,
                            'object_type': 'char', 'page_number': pno, 'ncs': ncsv,
                            'text': normalize_unicode(unorm, text) if unorm is not None else text,
                            'stroking_color': sct, 'non_stroking_color': nct, 'top': top, 'bottom': (H - y0) + mb_top,
                            'doctop': doctop0 + top}
                        objs.append(item)
                        x += adv
                        if cid == 32 and wordspace:
                            x += wordspace
                        needcharspace = True
                        continue
                    item = new_char(FC)
                    item.__dict__ = {
                        '_text': text, 'matrix': (a, b, c, d, m4, m5), 'fontname': fname, 'ncs': ncs,
                        'graphicstate': graphicstate, 'adv': adv, 'upright': a * d * scaling > 0 and b * c <= 0,
                        'x0': x0, 'y0': y0, 'x1': x1, 'y1': y1, 'width': x1 - x0, 'height': height,
                        'bbox': (x0, y0, x1, y1), 'size': height, 'render': render, 'mcid': mcid, 'tag': tag}
                    objs.append(item)
                    x += adv
                    if cid == 32 and wordspace:
                        x += wordspace
                    needcharspace = True
            else:
                logger.warning(
                    "Cannot render horizontal string because "
                    "%r is not a valid int, float or bytes.",
                    obj,
                )
        return (x, y)

    Agg.render_string_horizontal = render_string_horizontal


def _patch_paint_path():
    import re
    import pdfminer.converter as C
    import pdfminer.layout as L
    import pdfplumber.page as P
    Agg = P.PDFPageAggregatorWithMarkedContent
    orig = C.PDFLayoutAnalyzer.paint_path
    if (Agg.paint_path is orig or Agg.tag_cur_item is not P.PDFPageAggregatorWithMarkedContent.tag_cur_item
            or Agg.__mro__[1] is not C.PDFPageAggregator or C.PDFPageAggregator.paint_path is not orig):
        return
    LTLine, LTRect, LTCurve, LTContainer = L.LTLine, L.LTRect, L.LTCurve, L.LTContainer
    SPLIT = re.compile(r"m[^m]+")
    LINE_SHAPES = {"mlh", "ml"}
    RECT_SHAPES = {"mlllh", "mllll"}
    mark_cls = Agg

    def build(self, gstate, stroke, fill, evenodd, path, shape):
        a, b, c, d, e, f = self.ctm
        pts = []
        first = path[0][-2:]
        for p in path:
            x, y = p[-2:] if p[0] != "h" else first
            pts.append((a * x + c * y + e, b * x + d * y + f))
        tpath = []
        for op in path:
            o = str(op[0])
            if len(op) == 3:
                v1 = float(op[1])
                v2 = float(op[2])
                tpath.append((o, (a * v1 + c * v2 + e, b * v1 + d * v2 + f)))
            else:
                tp = [o]
                for v1, v2 in zip(op[1::2], op[2::2], strict=False):
                    v1 = float(v1)
                    v2 = float(v2)
                    tp.append((a * v1 + c * v2 + e, b * v1 + d * v2 + f))
                tpath.append(tuple(tp))
        if len(shape) > 3 and shape[-2:] == "lh" and pts[-2] == pts[0]:
            shape = shape[:-2] + "h"
            pts.pop()
        if shape in LINE_SHAPES:
            return LTLine(gstate.linewidth, pts[0], pts[1], stroke, fill, evenodd, gstate.scolor, gstate.ncolor,
                          original_path=tpath, dashing_style=gstate.dash)
        if shape in RECT_SHAPES:
            (x0, y0), (x1, y1), (x2, y2), (x3, y3), _ = pts
            is_closed_loop = pts[0] == pts[4]
            has_square_coordinates = (x0 == x1 and y1 == y2 and x2 == x3 and y3 == y0) or (y0 == y1 and x1 == x2 and y2 == y3 and x3 == x0)
            if is_closed_loop and has_square_coordinates:
                return LTRect(gstate.linewidth, (*pts[0], *pts[2]), stroke, fill, evenodd, gstate.scolor, gstate.ncolor,
                              tpath, gstate.dash)
        return LTCurve(gstate.linewidth, pts, stroke, fill, evenodd, gstate.scolor, gstate.ncolor, tpath, gstate.dash)

    def paint_path(self, *args, **kwargs):
        if (len(args) != 5 or kwargs or type(self) is not mark_cls or type(self.cur_item).add is not LTContainer.add):
            orig(self, *args, **kwargs)
            self.tag_cur_item()
            return
        gstate, stroke, fill, evenodd, path = args
        try:
            shape = "".join(x[0] for x in path)
        except Exception:  # noqa: BLE001
            orig(self, *args)
            self.tag_cur_item()
            return
        if shape[:1] != "m":
            pass
        elif shape.count("m") > 1:
            for m in SPLIT.finditer(shape):
                self.paint_path(gstate, stroke, fill, evenodd, path[m.start(0):m.end(0)])
        else:
            try:
                item = build(self, gstate, stroke, fill, evenodd, path, shape)
            except Exception:  # noqa: BLE001
                orig(self, *args)
            else:
                self.cur_item.add(item)
        self.tag_cur_item()

    Agg.paint_path = paint_path


class gc_scope:
    _lock = threading.Lock()
    _depth = 0
    _old = None

    def __enter__(self):
        import gc
        with gc_scope._lock:
            if gc_scope._depth == 0:
                gc_scope._old = gc.get_threshold()
                if gc_scope._old[0] < 10000:
                    gc.set_threshold(10000, 10, 10)
            gc_scope._depth += 1
        return self

    def __exit__(self, *a):
        import gc
        with gc_scope._lock:
            gc_scope._depth -= 1
            if gc_scope._depth == 0:
                gc.set_threshold(*gc_scope._old)
        return False


def gray_image(pg, resolution):
    if _FAST[0] and _RS:
        try:
            if (not isinstance(resolution, bool) and isinstance(resolution, (int, float)) and resolution
                    and pg.pdf.password is None and pg.bbox == pg.cropbox
                    and str(pg.pdf.path) == _RS.get('path') and pg.cropbox[2] - pg.cropbox[0] != 0):
                ix = pg.page_number - 1
                doc = _RS['doc']
                if doc is None:
                    doc = _RS['doc'] = _pdfium.PdfDocument(pg.pdf.path, password=None)
                page = _RS['pages'].get(ix)
                if page is None:
                    page = _RS['pages'][ix] = doc.get_page(ix)
                return _gray_fast(page, ix, resolution)
        except Exception:  # noqa: BLE001
            pass
    return pg.to_image(resolution=resolution).original.convert('L')


def install():
    if _done[0]:
        return
    _done[0] = True
    if not _versions_ok():
        return
    _patch_dedupe()
    _patch_process_object()
    _patch_logs()
    _patch_decode_text()
    _patch_render()
    _patch_tokenizer()
    _patch_content_parser()
    _patch_execute()
    _patch_render_string()
    _patch_paint_path()
    _patch_cmap(); _patch_psparse(); _patch_chars()

_N = None
_NAT = {}
_NSTATE = [False]
NPAGE = [None]


def native_available():
    return _N is not None


def set_native(on):
    if not _NAT or _NSTATE[0] == bool(on):
        return
    _NSTATE[0] = bool(on)
    i = 1 if on else 0
    for (owner, name), pair in _NAT.items():
        setattr(owner, name, pair[i])


def run_page(fn, pg, p):
    if _N is None or not _NAT:
        return fn(pg, p)
    set_native(True)
    try:
        return fn(pg, p)
    except _RECOVER:  # noqa: BLE001
        set_native(False)
        try:
            pg.flush_cache()
        except Exception:  # noqa: BLE001
            pass
        return fn(pg, p)


def install_extract(E):
    if _N is None or not _NAT:
        return
    uf = _N.uf_clusters
    orig = E._uf_clusters

    def _uf_clusters(items, gap):
        r = uf(items, gap, 'bbox')
        return r if r is not None else orig(items, gap)

    _NAT[(E, '_uf_clusters')] = (orig, _uf_clusters)
    if _NSTATE[0]:
        E._uf_clusters = _uf_clusters
    _install_textlines(E)


def _install_textlines(E):
    if not hasattr(_N, 'chars_to_segs'):
        return
    from . import textlines as TL
    _N.tl_init((TL._nat_cid, TL._nat_fin, TL.clean_font, TL._color_str, TL._nat_tone_bullet, TL._stray_on, TL._cidb_on,
                TL._nat_nfkc))
    NI = NotImplemented
    nb, nm, nr, nc = _N.build_rows, _N.make_seg, _N.row_segments, _N.chars_to_segs
    o_br, o_ms, o_rs, o_cs = TL.build_rows, TL.make_seg, TL.row_segments, TL.chars_to_segs

    def tight(r):
        return TL._rowsplit_on() and any(b['top'] < a['bottom'] for a, b in zip(r, r[1:]))

    def build_rows(chars):
        r = nb(chars)
        return o_br(chars) if r is NI or tight(r) else r

    def squeezed(chars):
        if any('\u2e80' <= c['text'][:1] <= '\u2fd5' for c in chars) and TL._rad_on():
            return True
        if len(chars) < 9 or not TL._wgap_on() or any(not c['text'].strip() for c in chars):
            return False
        return TL._valley([(c['x0'] - p['x1']) / max(1.0, min(p['size'], c['size'])) for p, c in zip(chars, chars[1:])]) is not None

    def make_seg(chars):
        if squeezed(chars):
            return o_ms(chars)
        r = nm(chars)
        return o_ms(chars) if r is NI else r

    def regap(segs):
        return [o_ms(s['_chars']) if squeezed(s.get('_chars') or ()) else s for s in segs]

    def row_segments(row, split=True):
        r = nr(row, split)
        return o_rs(row, split=split) if r is NI else regap(r)

    def chars_to_segs(chars, split=True):
        if TL._rowsplit_on():
            r = nb(chars)
            if r is NI or tight(r):
                return o_cs(chars, split)
        r = nc(chars, split)
        return o_cs(chars, split=split) if r is NI else regap(r)

    if hasattr(_N, 'buried_chars') and hasattr(E, '_buried_chars'):
        o_bc, nbc = E._buried_chars, _N.buried_chars

        def _buried_chars(chars, skip):
            r = nbc(chars, skip)
            return o_bc(chars, skip) if r is NI else r

        _NAT[(E, '_buried_chars')] = (o_bc, _buried_chars)
        if _NSTATE[0]:
            E._buried_chars = _buried_chars
    for name, orig, new in (('build_rows', o_br, build_rows), ('make_seg', o_ms, make_seg), ('row_segments', o_rs, row_segments),
                            ('chars_to_segs', o_cs, chars_to_segs)):
        for owner in (TL, E):
            if getattr(owner, name, None) is orig:
                _NAT[(owner, name)] = (orig, new)
                if _NSTATE[0]:
                    setattr(owner, name, new)


def _gray_fast(page, ix, resolution):
    g = _RS.get('gray')
    if g is not None and g[0] == ix and g[1] == resolution and type(g[1]) is type(resolution):
        return g[2]
    bm = page.render(scale=resolution / 72, no_smoothtext=True, no_smoothpath=True, no_smoothimage=True, prefer_bgrx=True,
                     bitmap_maker=_bitmap_maker)
    if _N is not None:
        import numpy as np
        arr = np.frombuffer(_gray_out(bm), np.uint8).reshape(bm.height, bm.width)
        _RS['gray'] = (ix, resolution, arr)
        return arr
    im = _Image.frombuffer('RGBX', (bm.width, bm.height), bm.buffer, 'raw', 'BGRX', bm.stride, 1)
    return im.convert('L')


def _patch_cmap():
    if _N is None or not hasattr(_N, 'cmap_parse'):
        return
    from ... import _nat as _nt
    if 'cmap' in _nt.OFF:
        return
    import io
    import pdfminer.cmapdb as CD
    from pdfminer.psparser import LIT, KWD
    orig_run = CD.CMapParser.run
    FUM, BIO, CMP, cmap_parse = CD.FileUnicodeMap, io.BytesIO, CD.CMapParser, _N.cmap_parse

    def run(self):
        cm = self.cmap
        fp = self.fp
        if (type(self) is CMP and type(cm) is FUM and type(fp) is BIO and type(cm.cid2unichr) is dict and not self.buf
                and self.charpos == 0 and not self._tokens and not self.eof and self._in_cmap and not self._warnings and fp.tell() == 0):
            r = cmap_parse(fp.getvalue(), cm.cid2unichr, LIT, KWD)
            if r is not None:
                for k, v in r:
                    cm.set_attr(k, v)
                return
        return orig_run(self)

    CD.CMapParser.run = run


def _patch_psparse():
    if _N is None or not hasattr(_N, 'parse_obj'):
        return
    from ... import _nat as _nt
    if 'psparse' in _nt.OFF:
        return
    import functools
    import io
    import mmap
    import pdfminer.pdfdocument as PD
    from pdfminer import settings
    from pdfminer.pdfparser import PDFParser
    from pdfminer.pdftypes import PDFObjRef
    from pdfminer.psparser import LIT, KWD
    D = PD.PDFDocument
    orig_gp, orig_go = D._getobj_parse, D._get_objects
    parse_obj, parse_stream = _N.parse_obj, _N.parse_stream
    NI = NotImplemented
    BR = io.BufferedReader
    KSTREAM = PDFParser.KEYWORD_STREAM
    partial = functools.partial

    def _getobj_parse(self, pos, objid):
        p = self._parser
        fp = p.fp
        if type(fp) is BR and not settings.STRICT and type(p) is PDFParser and type(pos) is int and type(objid) is int:
            mm = p.__dict__.get('_atparser_mm')
            if mm is None:
                try:
                    mm = mmap.mmap(fp.fileno(), 0, access=mmap.ACCESS_READ)
                except (ValueError, OSError):
                    mm = False
                p._atparser_mm = mm
            if mm:
                r = parse_obj(mm, pos, objid, LIT, KWD, partial(PDFObjRef, p.doc))
                if r is NI:
                    return orig_gp(self, pos, objid)
                if type(r) is tuple:
                    dic, kwpos = r
                    try:
                        p.curstack = [(kwpos, dic)]
                        p.context = []
                        p.curtype = None
                        p.results = []
                        p.do_keyword(kwpos, KSTREAM)
                        (_, obj) = p.nextobject()
                        return obj
                    except Exception:  # noqa: BLE001
                        return orig_gp(self, pos, objid)
                return r
        return orig_gp(self, pos, objid)

    def _get_objects(self, stream):
        if not settings.STRICT:
            try:
                n = stream["N"]
                data = stream.get_data()
            except BaseException:  # noqa: BLE001
                return orig_go(self, stream)
            if type(data) is bytes:
                r = parse_stream(data, LIT, KWD, partial(PDFObjRef, self))
                if r is not NI:
                    return (r, n)
        return orig_go(self, stream)

    D._orig_getobj_parse, D._orig_get_objects = orig_gp, orig_go
    D._getobj_parse = _getobj_parse
    D._get_objects = _get_objects


_BP = {'pid': 0, 'mm': None, 'cap': 0}
_BP_MAX = 64 << 20


def _bitmap_maker(width, height, format, rev_byteorder=False):
    from pypdfium2._helpers.bitmap import PdfBitmap
    try:
        import ctypes
        import mmap
        import pypdfium2.internal as _pi
        need = width * height * _pi.BitmapTypeToNChannels[format]
        pid = _os.getpid()
        if _BP['pid'] != pid:
            _BP.update(pid=pid, mm=None, cap=0)
        mm = _BP['mm']
        if mm is None or _BP['cap'] < need:
            mm = mmap.mmap(-1, need, flags=mmap.MAP_PRIVATE | mmap.MAP_ANONYMOUS | mmap.MAP_POPULATE)
            if need <= _BP_MAX:
                _BP['mm'], _BP['cap'] = mm, need
        buf = (ctypes.c_ubyte * need).from_buffer(mm)
        return PdfBitmap.new_native(width, height, format, rev_byteorder, buffer=buf)
    except Exception:  # noqa: BLE001
        return PdfBitmap.new_native(width, height, format, rev_byteorder)


def _gray_out(bm):
    try:
        import mmap
        n = bm.width * bm.height
        mm = mmap.mmap(-1, n, flags=mmap.MAP_PRIVATE | mmap.MAP_ANONYMOUS | mmap.MAP_POPULATE)
        _N.gray_bgrx(bm.buffer, bm.width, bm.height, bm.stride, mm)
        return memoryview(mm).toreadonly()
    except Exception:  # noqa: BLE001
        return _N.gray_bgrx(bm.buffer, bm.width, bm.height, bm.stride)


def _patch_chars():
    if _N is None or not hasattr(_N, 'dedupe_chars'):
        return
    from ... import _nat as _nt
    if 'chars' in _nt.OFF:
        return
    import pdfplumber.utils as U
    import pdfplumber.utils.text as T
    orig = U.dedupe_chars
    nd = _N.dedupe_chars
    NI = NotImplemented
    default_attrs = ("fontname", "size")

    def dedupe_chars_n(chars, tolerance=1, extra_attrs=default_attrs):
        if type(tolerance) is int and tolerance == 1 and extra_attrs == default_attrs:
            r = nd(chars)
            if r is not NI:
                return r
        return orig(chars, tolerance, extra_attrs)

    for owner in (T, U):
        if getattr(owner, 'dedupe_chars', None) is orig:
            _NAT[(owner, 'dedupe_chars')] = (orig, dedupe_chars_n)
            if _NSTATE[0]:
                owner.dedupe_chars = dedupe_chars_n


_orig_install_extract = install_extract


def install_extract(E):
    _orig_install_extract(E)
    if _N is None or not hasattr(_N, 'drop_offset_copies') or not hasattr(E, '_drop_offset_copies'):
        return
    from ... import _nat as _nt
    if 'chars' in _nt.OFF:
        return
    orig = E._drop_offset_copies
    ndo = _N.drop_offset_copies
    NI = NotImplemented

    def lum(c):
        col = c.get('non_stroking_color')
        if isinstance(col, (tuple, list)):
            col = '[' + ','.join(str(x) for x in col) + ']'
        v = E._lum(col)
        return 0.5 if v is None else v

    def _drop_offset_copies(chars):
        r = ndo(chars, lum)
        return orig(chars) if r is NI else r

    _NAT[(E, '_drop_offset_copies')] = (orig, _drop_offset_copies)
    if _NSTATE[0]:
        E._drop_offset_copies = _drop_offset_copies


def _recover():
    try:
        from ... import _nat
        pe = getattr(_nat.rs, "PanicException", None)
    except Exception:  # noqa: BLE001
        pe = None
    return (Exception, pe) if pe is not None else (Exception,)


_RECOVER = _recover()


def gray_raw(pg, resolution):
    if not (_FAST[0] and _RS and _N is not None):
        return None
    if (isinstance(resolution, bool) or not isinstance(resolution, (int, float)) or not resolution or pg.pdf.password is not None
            or pg.bbox != pg.cropbox or str(pg.pdf.path) != _RS.get('path') or pg.cropbox[2] - pg.cropbox[0] == 0):
        return None
    ix = pg.page_number - 1
    g = _RS.get('grayraw')
    if g is not None and g[0] == ix and g[1] == resolution and type(g[1]) is type(resolution):
        return g[2]
    doc = _RS['doc']
    if doc is None:
        doc = _RS['doc'] = _pdfium.PdfDocument(pg.pdf.path, password=None)
    page = _RS['pages'].get(ix)
    if page is None:
        page = _RS['pages'][ix] = doc.get_page(ix)
    bm = page.render(scale=resolution / 72, no_smoothtext=True, no_smoothpath=True, no_smoothimage=True, prefer_bgrx=True,
                     bitmap_maker=_bitmap_maker)
    import ctypes
    import mmap
    n = bm.width * bm.height
    mm = mmap.mmap(-1, n, flags=mmap.MAP_PRIVATE | mmap.MAP_ANONYMOUS | mmap.MAP_POPULATE)
    _N.gray_bgrx(bm.buffer, bm.width, bm.height, bm.stride, mm)
    buf = (ctypes.c_ubyte * n).from_buffer(mm)
    r = (int(bm.height), int(bm.width), ctypes.addressof(buf), (mm, buf))
    _RS['grayraw'] = (ix, resolution, r)
    return r
