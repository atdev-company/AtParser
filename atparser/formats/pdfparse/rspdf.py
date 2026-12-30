"""Front end of the Rust PDF interpreter."""
import os
import pathlib

_RS = [None]


def _rs():
    from ... import _nat
    rs = _nat.rs
    if rs is None or not _nat.rs_on("pdf_interp") or not hasattr(rs, "pdf4_open"):
        return None
    return rs


class RsPage:
    _rsdoc_page = True

    def __init__(self, pdf, i, geom):
        self.pdf = pdf
        self._i = i
        self.page_number = i + 1
        self.width, self.height, self.mediabox, self.cropbox, self.rotation, self.initial_doctop = geom
        self.bbox = self.mediabox
        self._py = None

    def _pypage(self):
        return self.pdf._py_page(self._i)

    def __getattr__(self, name):
        if name.startswith('__') or name in ('_py', '_i', 'pdf'):
            raise AttributeError(name)
        return getattr(self.pdf._py_pdf().pages[self._i], name)

    def flush_cache(self):
        p = self.pdf._pypdf
        if p is not None:
            try:
                p.pages[self._i].flush_cache()
            except Exception:  # noqa: BLE001
                pass


class RsPdf:
    def __init__(self, path, rd):
        self.path = pathlib.Path(path)
        self.password = None
        self.unicode_norm = None
        self.laparams = None
        self.rd = rd
        self._pypdf = None
        self._sticky = False
        self.pages = [RsPage(self, i, rd.page_geom(i)) for i in range(rd.npages())]
        self._meta = None

    def _py_pdf(self):
        if self._pypdf is None:
            from . import doc as D
            self._pypdf = D._open_pdf_py(str(self.path))
        return self._pypdf

    def _py_page(self, i):
        first = not self._sticky
        pdf = self._py_pdf()
        if first:
            self._sticky = True
            try:
                for oid in self.rd.decoded_image_ids():
                    try:
                        pdf.doc.getobj(oid).get_data()
                    except Exception:  # noqa: BLE001
                        pass
            except Exception:  # noqa: BLE001
                pass
        return pdf.pages[i]

    @property
    def metadata(self):
        if self._meta is None:
            m = self.rd.metadata()
            if m is None:
                m = self._py_pdf().metadata
            self._meta = m
        return self._meta

    @property
    def doc(self):
        return self._py_pdf().doc

    def close(self):
        p, self._pypdf = self._pypdf, None
        if p is not None:
            try:
                p.close()
            except Exception:  # noqa: BLE001
                pass

    def __enter__(self):
        return self

    def __exit__(self, *a):
        self.close()
        return False


_PRIMED = [False]


def _prime_pdfium():
    _PRIMED[0] = True
    if os.environ.get('ATPARSER_PDFIUM_PRIME', '1') == '0':
        return
    try:
        from . import fastpath as F
        if not F._FAST[0] or F._N is None:
            return
        import ctypes
        import mmap
        objs = [b"<</Type/Catalog/Pages 2 0 R>>", b"<</Type/Pages/Kids[3 0 R]/Count 1>>",
                b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 20 20]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>",
                b"<</Length 29>>\nstream\nBT /F1 8 Tf 2 2 Td (Hg) Tj ET\nendstream", b"<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>"]
        out = b"%PDF-1.4\n"
        offs = []
        for i, o in enumerate(objs):
            offs.append(len(out))
            out += b"%d 0 obj\n" % (i + 1) + o + b"\nendobj\n"
        x = len(out)
        out += (b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1) + b"".join(b"%010d 00000 n \n" % o for o in offs)
                + b"trailer\n<</Size %d/Root 1 0 R>>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, x))
        doc = F._pdfium.PdfDocument(out)
        try:
            pg = doc.get_page(0)
            bm = pg.render(scale=1.5, no_smoothtext=True, no_smoothpath=True, no_smoothimage=True, prefer_bgrx=True, bitmap_maker=F._bitmap_maker)
            n = bm.width * bm.height
            mm = mmap.mmap(-1, n, flags=mmap.MAP_PRIVATE | mmap.MAP_ANONYMOUS | mmap.MAP_POPULATE)
            F._N.gray_bgrx(bm.buffer, bm.width, bm.height, bm.stride, mm)
            buf = (ctypes.c_ubyte * n).from_buffer(mm)
            ctypes.addressof(buf)
            del buf, bm
            pg.close()
        finally:
            doc.close()
    except Exception:  # noqa: BLE001
        pass


def open_rs(path):
    rs = _rs()
    if rs is None or not isinstance(path, (str, os.PathLike)):
        return None
    try:
        import pdfminer
        cm = os.path.join(os.path.dirname(pdfminer.__file__), 'cmap')
        rd = rs.pdf4_open(str(path), cm)
    except Exception:  # noqa: BLE001
        return None
    if rd is None:
        return None
    from . import actualtext
    if actualtext.on() and hasattr(rd, 'set_actualtext'):
        rd.set_actualtext()
    if not _PRIMED[0]:
        _prime_pdfium()
    return RsPdf(path, rd)


def outline(pdf, py_outline):
    r = pdf.rd.outline()
    if r is None:
        return py_outline(pdf._py_pdf())
    return [(int(a), b, c) for a, b, c in r]
