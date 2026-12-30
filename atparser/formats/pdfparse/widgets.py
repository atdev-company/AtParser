"""Places values of form fields on the page."""
import unicodedata

from pdfminer.pdftypes import resolve1
from pdfminer.psparser import PSLiteral

_HIDDEN = 1 | 2 | 32
_PASSWORD = 1 << 13
_MULTILINE = 1 << 12
_RADIO, _PUSH = 1 << 15, 1 << 16
_MARKS = '☐☑☒✓✔✗✘■□●○◉◯▣'


def has_forms(path):
    try:
        import pypdfium2
        doc = pypdfium2.PdfDocument(str(path))
        try:
            return doc.get_formtype() != 0
        finally:
            doc.close()
    except Exception:  # noqa: BLE001
        return False


def _text(v):
    v = resolve1(v)
    if isinstance(v, PSLiteral):
        return v.name if isinstance(v.name, str) else v.name.decode('latin-1')
    if isinstance(v, bytes):
        if v[:2] in (b'\xfe\xff', b'\xff\xfe'):
            return v.decode('utf-16', 'replace')
        return v[3:].decode('utf-8', 'replace') if v[:3] == b'\xef\xbb\xbf' else v.decode('latin-1')
    if isinstance(v, list):
        return ', '.join(filter(None, (_text(x) for x in v)))
    return v if isinstance(v, str) else ''


def _inherited(d, key):
    for _ in range(8):
        if not isinstance(d, dict):
            return None
        if key in d:
            return resolve1(d[key])
        d = resolve1(d.get('Parent'))
    return None


def _squish(s):
    return ''.join(unicodedata.normalize('NFKC', s).split()).lower()


def _width(ch):
    if unicodedata.east_asian_width(ch) in 'WF':
        return 1.0
    return 0.28 if ch in ' .,:;\'|!il' else 0.5


def _field(annot):
    d = annot.get('data') or {}
    if _text(d.get('Subtype')) != 'Widget' or int(resolve1(d.get('F')) or 0) & _HIDDEN:
        return None
    kind, flags = _text(_inherited(d, 'FT')), int(_inherited(d, 'Ff') or 0)
    if kind == 'Btn':
        if flags & _PUSH:
            return None
        state = _text(d.get('AS')) or _text(_inherited(d, 'V'))
        return ('box', '☐' if state in ('', 'Off') else '☑', 0.0, False, 0)
    if kind not in ('Tx', 'Ch') or (kind == 'Tx' and flags & _PASSWORD):
        return None
    value = _text(_inherited(d, 'V')).replace('\r\n', '\n').replace('\r', '\n').strip()
    if not value:
        return None
    da = _text(_inherited(d, 'DA')).split()
    try:
        size = float(da[da.index('Tf') - 1])
    except (ValueError, IndexError):
        size = 0.0
    return ('text', value, size, kind == 'Tx' and bool(flags & _MULTILINE), int(_inherited(d, 'Q') or 0))


def _on_page(chars, box, value, kind):
    x0, top, x1, bottom = box
    near = [c for c in chars if x0 - 1 <= (c['x0'] + c['x1']) / 2 <= x1 + 1 and top - 1 <= (c['top'] + c['bottom']) / 2 <= bottom + 1]
    s = _squish(''.join(c['text'] for c in near))
    if kind == 'box':
        return any(m in s for m in _MARKS) or s in ('x', 'v')
    return _squish(value) in s


def _lines(value, box, size, multiline, align):
    x0, top, x1, bottom = box
    h, room = bottom - top, max(x1 - x0 - 4.0, 4.0)
    if size <= 0:
        size = min(10.0 if multiline else 12.0, max(4.0, 0.66 * h))
    texts = [t for t in value.split('\n') if t.strip()] if multiline else [' '.join(value.split())]
    if not multiline:
        y = [top + (h - size) / 2]
    else:
        y = [top + 2 + 1.2 * size * i for i in range(len(texts))]
    out = []
    for t, ty in zip(texts, y):
        w = sum(map(_width, t)) * size
        s = size * min(1.0, room / w) if w else size
        free = max(room - w * s / size, 0.0)
        out.append((x0 + 2 + free * {1: 0.5, 2: 1.0}.get(align, 0.0), ty, s, t))
    return out


def _char(page, text, x, top, size, width):
    H, d = float(page.height), float(page.initial_doctop)
    return {'object_type': 'char', 'page_number': page.page_number, 'fontname': 'Helvetica', 'text': text, 'size': size, 'adv': width,
            'upright': True, 'matrix': (1, 0, 0, 1, x, H - top - size), 'x0': x, 'x1': x + width, 'width': width, 'height': size,
            'top': top, 'bottom': top + size, 'doctop': d + top, 'y0': H - top - size, 'y1': H - top, 'mcid': None, 'tag': None,
            'ncs': 'DeviceGray', 'stroking_color': (0,), 'non_stroking_color': (0,)}


def field_chars(page, chars):
    out = []
    for a in page.annots:
        try:
            f = _field(a)
            if f is None:
                continue
            kind, value, size, multiline, align = f
            box = (float(a['x0']), float(a['top']), float(a['x1']), float(a['bottom']))
            if _on_page(chars, box, value, kind):
                continue
            if kind == 'box':
                s = max(4.0, min(12.0, 0.9 * (box[3] - box[1])))
                out.append(_char(page, value, (box[0] + box[2] - s) / 2, (box[1] + box[3] - s) / 2, s, s))
                continue
            for x, top, s, t in _lines(value, box, size, multiline, align):
                for ch in t:
                    w = _width(ch) * s
                    out.append(_char(page, ch, x, top, s, w))
                    x += w
        except Exception:  # noqa: BLE001
            continue
    return out


def add_field_chars(pdf):
    for page in pdf.pages:
        try:
            if not page.annots:
                continue
            chars = page.objects.get('char', [])
            extra = field_chars(page, chars)
            if extra:
                page.objects['char'] = chars + extra
        except Exception:  # noqa: BLE001
            continue
