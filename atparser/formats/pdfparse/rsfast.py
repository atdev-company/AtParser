# SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
# SPDX-FileCopyrightText: Copyright (c) 2004-2016 Yusuke Shinyama
# SPDX-FileCopyrightText: Copyright (c) 2015 Jeremy Singer-Vine
# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
# Contains parts derived from pdfminer.six (MIT, (c) Yusuke Shinyama) and pdfplumber (MIT, (c) Jeremy Singer-Vine). See THIRD_PARTY_NOTICES.
"""Installs the Rust versions of page-level kernels."""
from ... import _nat
from . import fastpath as F


class _TB:
    __slots__ = ("cells",)

    def __init__(self, cells):
        self.cells = cells


_FIND_RULED_SRC = '''
def _rsf_find_ruled(pg, objs, chars, W, H):
    _rr = _rsf_k(objs)
    if _rr is None:
        return _rsf_orig(pg, objs, chars, W, H)
    edges_h, edges_v, _tc = _rr
    if not edges_h or not edges_v or _tc is None:   # (the original returns here, or TableFinder raises and it returns the same)
        return [], [], edges_h, edges_v, []
    tables = [_rsf_TB(c) for c in _tc]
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
                continue  # empty grid: vector graphic, handled by figure detection
        # a single ruled row whose every cell is a multi-line text column is a table row (e.g. a table continued from
        # the previous page), not a set of boxes: single-line cells are labels / banners and stay boxes. Rows nested in
        # a bigger grid are layout, and a row heading an unruled body is left to the anchored header logic.
        if t['nrows'] == 1 and t['ncols'] >= 2 and len(real) == len(t['cells']) == nonempty \
                and (t['bbox'][3] - t['bbox'][1]) <= 0.5 * H \
                and not any(o is not t and contains(o['bbox'], t['bbox'], tol=2) for o in cands):
            rws = [build_rows(c['chars']) for c in t['cells']]
            nl = [len(r) for r in rws]
            # every cell holds a text column (not a lone glyph such as a drop cap)
            wide = all(max(sum(1 for ch in r['chars'] if ch['text'].strip()) for r in rw) >= 3 for rw in rws)
            if wide and sum(1 for n in nl if n >= 2) >= max(2, 0.5 * len(nl)) and not _header_of_text(t['bbox'], chars, cands):
                t['kind'] = 'ruled'
                accepted.append(t)
                continue
        # degenerate grid (1 row or 1 column, or mostly empty): each text cell is a box, not a table
        for c in t['cells']:
            if c['chars'] and not c.get('hole'):
                boxes.append({'bbox': c['bbox'], 'src': 'grid'})
        if t['nrows'] == 1 and t['ncols'] >= 2 and nonempty >= 2:
            hb = _Band(t['bbox'])
            hb.cols = sorted((c['bbox'][0], c['bbox'][2]) for c in t['cells'] if not c.get('hole'))
            headers.append(hb)  # a lone ruled row may be the header of a table whose body is not ruled
    # nesting: a table entirely inside a cell of a bigger table becomes that cell's child
    tops = []
    for t in accepted:  # big first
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
    # boxes that are inside an accepted table cell are just cell padding frames -> drop
    boxes = [b for b in boxes if not any(contains(t['bbox'], b['bbox'], tol=1) for t in accepted)]
    return tops, boxes, edges_h, edges_v, headers
'''


def install(E):
    rs = _nat.rs
    if rs is None or F._N is None or not F._NAT or not hasattr(rs, "pdf_collect_graphics"):
        return

    def reg(owner, name, new):
        F._NAT[(owner, name)] = (getattr(owner, name), new)
        if F._NSTATE[0]:
            setattr(owner, name, new)

    if _nat.rs_on("pdf_gfx"):
        orig_cg = E.collect_graphics
        k_cg = rs.pdf_collect_graphics

        def collect_graphics(pg):
            r = k_cg(pg.rects, pg.lines, pg.curves, float(pg.width), float(pg.height))
            return orig_cg(pg) if r is None else r
        reg(E, "collect_graphics", collect_graphics)

    if _nat.rs_on("pdf_frames"):
        orig_lf = E._line_frames
        k_lf = rs.pdf_line_frames

        def _line_frames(objs, segs, tables, W, H):
            r = k_lf(objs, segs, tables, W, H) if segs else None
            return orig_lf(objs, segs, tables, W, H) if r is None else r
        reg(E, "_line_frames", _line_frames)

    if _nat.rs_on("pdf_ruled"):
        ns = E.__dict__
        ns["_rsf_k"], ns["_rsf_orig"], ns["_rsf_TB"] = rs.pdf_ruled_edges, E.find_ruled, _TB
        exec(compile(_FIND_RULED_SRC, "<rsfast.find_ruled>", "exec"), ns)
        reg(E, "find_ruled", ns.pop("_rsf_find_ruled"))

    if _nat.rs_on("pdf_objs") and hasattr(rs, "pdf_parse_objects"):
        import pdfplumber.page as P
        orig_po = P.Page.parse_objects
        k_po = rs.pdf_parse_objects
        NChar = F._N.NChar

        def parse_objects(self):
            r = k_po(self.layout._objs, NChar, lambda it: list(self.iter_layout_objects([it])))
            return orig_po(self) if r is None else r
        reg(P.Page, "parse_objects", parse_objects)

    if _nat.rs_on("pdf_tok") and hasattr(rs, "pdf_nextobject"):
        import pdfminer.psparser as PS
        import pdfminer.pdfinterp as PI
        from pdfminer import settings
        from pdfminer.utils import choplist
        CP = PI.PDFContentParser
        PSKeyword, PSLiteral, PSTypeError, PSSyntaxError, PSException = PS.PSKeyword, PS.PSLiteral, PS.PSTypeError, PS.PSSyntaxError, PS.PSException
        literal_name = PS.literal_name
        KAB, KAE, KDB, KDE, KPB, KPE = (PS.KEYWORD_ARRAY_BEGIN, PS.KEYWORD_ARRAY_END, PS.KEYWORD_DICT_BEGIN, PS.KEYWORD_DICT_END,
                                        PS.KEYWORD_PROC_BEGIN, PS.KEYWORD_PROC_END)
        KBI, KID = CP.KEYWORD_BI, CP.KEYWORD_ID

        def special(self, pos, token):
            if type(token) is PSKeyword:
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

        _consts = (PS.PSBaseParser._parse_main, PS.KWD, PS.LIT, KAB, KAE, KDB, KDE, KPB, KPE, KBI, KID, PSLiteral, PSKeyword, special)
        k_no = rs.pdf_nextobject

        def nextobject(self):
            return k_no(self, _consts)
        if CP.flush is PI.PDFContentParser.flush and CP.do_keyword.__qualname__ == "PDFContentParser.do_keyword":
            reg(CP, "nextobject", nextobject)
