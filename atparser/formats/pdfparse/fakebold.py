"""Exposes the text rendering mode so that synthetic bold can be seen."""
import pdfminer.converter as _C
import pdfminer.pdfdevice as _D
import pdfplumber.page as _P

FB_WEIGHT = 650
_CUR = [0]
_done = [False]


def install():
    if _done[0]:
        return
    _done[0] = True
    _orig_rs = _D.PDFTextDevice.render_string
    _orig_rc = _C.PDFLayoutAnalyzer.render_char

    def render_string(self, textstate, seq, ncs, graphicstate):
        _CUR[0] = getattr(textstate, 'render', 0) or 0
        return _orig_rs(self, textstate, seq, ncs, graphicstate)

    def render_char(self, *a, **k):
        adv = _orig_rc(self, *a, **k)
        try:
            objs = self.cur_item._objs
            if objs:
                objs[-1].render = _CUR[0]
        except Exception:
            pass
        return adv

    _D.PDFTextDevice.render_string = render_string
    _C.PDFLayoutAnalyzer.render_char = render_char
    try:
        _P.ALL_ATTRS = set(_P.ALL_ATTRS) | {'render'}
    except Exception:
        pass
