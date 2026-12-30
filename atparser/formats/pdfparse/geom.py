"""Geometry and text helpers with a top-left origin."""
import re
import statistics


def area(b):
    w = b[2] - b[0]
    h = b[3] - b[1]
    return (w if w > 0.0 else 0.0) * (h if h > 0.0 else 0.0)


def inter(a, b):
    return (max(a[0], b[0]), max(a[1], b[1]), min(a[2], b[2]), min(a[3], b[3]))


def inter_area(a, b):
    a0, b0 = a[0], b[0]
    a1, b1 = a[1], b[1]
    a2, b2 = a[2], b[2]
    a3, b3 = a[3], b[3]
    w = (b2 if b2 < a2 else a2) - (b0 if b0 > a0 else a0)
    h = (b3 if b3 < a3 else a3) - (b1 if b1 > a1 else a1)
    return (w if w > 0.0 else 0.0) * (h if h > 0.0 else 0.0)


def union(a, b):
    return (min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3]))


def union_all(bs):
    bs = list(bs)
    if not bs:
        return None
    x0 = min(b[0] for b in bs)
    y0 = min(b[1] for b in bs)
    x1 = max(b[2] for b in bs)
    y1 = max(b[3] for b in bs)
    return (x0, y0, x1, y1)


def expand(b, d):
    return (b[0] - d, b[1] - d, b[2] + d, b[3] + d)


def center(b):
    return ((b[0] + b[2]) / 2, (b[1] + b[3]) / 2)


def contains_pt(b, p, tol=0.0):
    return b[0] - tol <= p[0] <= b[2] + tol and b[1] - tol <= p[1] <= b[3] + tol


def contains(outer, inner, tol=1.0):
    return (outer[0] - tol <= inner[0] and outer[1] - tol <= inner[1]
            and inner[2] <= outer[2] + tol and inner[3] <= outer[3] + tol)


def frac_inside(inner, outer):
    a0, a1, a2, a3 = inner[0], inner[1], inner[2], inner[3]
    w = a2 - a0
    h = a3 - a1
    a = (w if w > 0.0 else 0.0) * (h if h > 0.0 else 0.0)
    if a <= 0:
        return 1.0 if contains_pt(outer, center(inner)) else 0.0
    b0, b1, b2, b3 = outer[0], outer[1], outer[2], outer[3]
    w = (b2 if b2 < a2 else a2) - (b0 if b0 > a0 else a0)
    h = (b3 if b3 < a3 else a3) - (b1 if b1 > a1 else a1)
    return (w if w > 0.0 else 0.0) * (h if h > 0.0 else 0.0) / a


def v_overlap(a, b):
    return min(a[3], b[3]) - max(a[1], b[1])


def h_overlap(a, b):
    return min(a[2], b[2]) - max(a[0], b[0])


def cluster_vals(vals, tol):
    vals = sorted(vals)
    out = []
    grp = []
    for v in vals:
        if grp and v - grp[-1] > tol:
            out.append(sum(grp) / len(grp))
            grp = []
        grp.append(v)
    if grp:
        out.append(sum(grp) / len(grp))
    return out


def nearest_idx(vals, v):
    best, bi = None, 0
    for i, x in enumerate(vals):
        d = abs(x - v)
        if best is None or d < best:
            best, bi = d, i
    return bi


def median(xs, default=0.0):
    xs = list(xs)
    return statistics.median(xs) if xs else default


HANGUL_RE = re.compile(r'[가-힣ㄱ-ㆎ]')
CJK_RE = re.compile(r'[぀-ヿ㐀-鿿豈-﫿]')
LATIN_RE = re.compile(r'[A-Za-zÀ-ɏ]')


def is_hangul(ch):
    return bool(ch) and bool(HANGUL_RE.match(ch))


def is_cjk(ch):
    return bool(ch) and bool(CJK_RE.match(ch))


def is_latin(ch):
    return bool(ch) and bool(LATIN_RE.match(ch))


BOLD_RE = re.compile(r'(bold|black|heavy|semibold|demibold|extrabold|ultrabold|[-,_ ](bd|b|hv|eb|sb)$)', re.I)


def font_is_bold(fontname):
    if not fontname:
        return False
    name = fontname.split('+', 1)[-1]
    return bool(BOLD_RE.search(name))


def clean_font(fontname):
    return (fontname or '').split('+', 1)[-1]


BULLET_CHARS = '•·∙●○◦▪▫■□◆◇▶▷►‣⁃–※✓✔➢➤◎◉★☆☐☑☒▸▹▻➔➜➞❖◈◼◻❑-*'
_JAMO = False
try:
    from ... import structure as _st0
    if _st0.hconv({}, 'pdflistglyph'):
        BULLET_CHARS = BULLET_CHARS[:-2] + '❍❏❐❒▣◽◾' + BULLET_CHARS[-2:]
    _JAMO = bool(_st0.hconv({}, 'pdflistjamo'))
    if _JAMO:
        BULLET_CHARS = BULLET_CHARS[:-2] + 'ㅇ' + BULLET_CHARS[-2:]
except Exception:  # noqa: BLE001
    pass
try:
    from ... import structure as _stp3
    if _stp3.hconv({}, 'pdflistglyph3'):
        BULLET_CHARS = BULLET_CHARS[:-2] + '\u30fb\u318d\u2027\u2981\u26ab\u2b24\u25ef\u2218' + BULLET_CHARS[-2:]
except Exception:  # noqa: BLE001
    pass
LIST_RE = re.compile(
    r'^\s*('
    r'[' + re.escape(BULLET_CHARS) + r'](?=\s|[^\s\-*])'
    r'|\d{1,2}[.)](?=\s|[^\d.,])'
    r'|\(\d{1,2}\)'
    r'|[①-⑳㉑-㉟㊱-㊿]'
    r'|[㉠-㉿]'
    r'|[⑴-⒇]'
    r'|[가나다라마바사아자차카타파하][.)](?=\s)'
    r'|\([가나다라마바사아자차카타파하]\)'
    r'|[a-zA-Z][.)](?=\s)'
    r'|(?:ii|iii|iv|vi|vii|viii|ix|xi|xii)[.)](?=\s)'
    r'|\([a-zA-Z]\)'
    r'|\((?:ii|iii|iv|vi|vii|viii|ix)\)'
    r'|[ⅰ-ⅿⅠ-Ⅿ][.)]?(?=\s)'
    r')'
)
try:
    from ... import structure as _st163
    if not _st163.hconv({}, 'pdfroman'):
        LIST_RE = re.compile(LIST_RE.pattern.replace(r"|(?:ii|iii|iv|vi|vii|viii|ix|xi|xii)[.)](?=\s)", ""))
except Exception:  # noqa: BLE001
    pass
try:
    from ... import structure as _stp2
    if not _stp2.hconv({}, 'pdfromanpar'):
        LIST_RE = re.compile(LIST_RE.pattern.replace(r'|\((?:ii|iii|iv|vi|vii|viii|ix)\)', ''))
except Exception:  # noqa: BLE001
    pass
DOTS = '\u00b7\u30fb\uff65\u318d\u2027\u2219'
_DOTWRAP = True
try:
    from ... import structure as _stp4
    _DOTWRAP = bool(_stp4.hconv({}, 'pdfdotwrap'))
except Exception:  # noqa: BLE001
    pass


def dot_wrap(first, prev, text):
    t, p = text.lstrip(), prev.rstrip()
    if not _DOTWRAP or t[:1] not in DOTS or not t[1:2] or not p or first.lstrip()[:1] == t[0]:
        return False
    return (p[-1].isalnum() or p[-1] in ')]*”’｣」') and (not t[1].isspace() or ' ' + t[0] + ' ' in p)


PUA_CHARS = '\ue000-\uf8ff'
PUA_RE = re.compile('[' + PUA_CHARS + ']')
BULLET_ONLY_RE = re.compile(r'^\s*[' + re.escape(BULLET_CHARS) + PUA_CHARS + r']\s*')

PLAIN_BULLET_RE = re.compile(r'[-–•·∙]')


def is_bullet_char(ch):
    return ch in BULLET_CHARS or bool(PUA_RE.match(ch))


def list_marker(text):
    t = text.lstrip()
    if t and PUA_RE.match(t[0]) and t[1:].strip():
        return t[0]
    m = LIST_RE.match(text)
    if not m:
        return None
    mk = m.group(1)
    if _JAMO and mk == 'ㅇ' and text[m.end():m.end() + 1] not in (' ', '	', ' '):
        return None
    rest = text[m.end():]
    if re.match(r'^\d', mk) and re.match(r'^\d', rest):
        return None
    if mk in ('-', '–', '−') and re.match(r'^\.?\d', rest):
        return None
    return mk


def item_marker(text):
    mk = list_marker(text)
    if mk and not re.sub(r'\s+', '', text)[len(re.sub(r'\s+', '', mk)):]:
        return None
    return mk


def marker_kind(mk):
    if mk is None:
        return None
    if is_bullet_char(mk[0]):
        return 'bullet:' + mk[0]
    if re.match(r'^\d', mk):
        return 'num' + mk[-1]
    if mk.startswith('('):
        if re.match(r'^\(\d', mk):
            return 'pnum'
        if re.match(r'^\([가나다라마바사아자차카타파하]', mk):
            return 'phan'
        return 'plat'
    o = ord(mk[0])
    if 0x2460 <= o <= 0x2473 or 0x3251 <= o <= 0x325f or 0x32b1 <= o <= 0x32bf:
        return 'circ'
    if 0x3260 <= o <= 0x327f:
        return 'circhan'
    if 0x2474 <= o <= 0x2487:
        return 'pnum'
    if re.match(r'^[가나다라마바사아자차카타파하]', mk):
        return 'han' + mk[-1]
    if re.match(r'^[ⅰ-ⅿⅠ-Ⅿ]', mk):
        return 'roman'
    return 'lat' + mk[-1]


_GLUE = True
try:
    from ... import structure as _stp1
    _GLUE = bool(_stp1.hconv({}, 'pdfgluemark'))
except Exception:  # noqa: BLE001
    pass
NUMBERING = [
    ('part', re.compile(r'^\s*제\s*\d+\s*편')),
    ('chapter', re.compile(r'^\s*제\s*\d+\s*장')),
    ('section', re.compile(r'^\s*제\s*\d+\s*절')),
    ('subsec', re.compile(r'^\s*제\s*\d+\s*관')),
    ('article', re.compile(r'^\s*제\s*\d+\s*조(의\s*\d+)?\s*[(\[【<「]')),
    ('article', re.compile(r'^\s*제\s*\d+\s*조(의\s*\d+)?\s')),
    ('roman', re.compile(r'^\s*[ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩ]+[.\s]')),
    ('chapnum', re.compile(r'^\s*(chapter|part)\s+\d+', re.I)),
    ('d3', re.compile(r'^\s*\d+\.\d+\.\d+\.?\s')),
    ('d2', re.compile(r'^\s*\d+\.\d+\.?\s')),
    ('d1', re.compile(r'^\s*\d+\.\s' if not _GLUE else r'^\s*(?:\d+\.\s|\d{1,2}\.(?=[가-힣]))')),
    ('dpar', re.compile(r'^\s*\d+\)\s')),
    ('pnum', re.compile(r'^\s*\(\d+\)\s?')),
    ('han', re.compile(r'^\s*[가나다라마바사아자차카타파하]\.\s')),
    ('phan', re.compile(r'^\s*\(?[가나다라마바사아자차카타파하]\)\s')),
    ('circ', re.compile(r'^\s*[①-⑳]')),
]
NUM_RANK = {k: i for i, k in enumerate(['part', 'chapter', 'section', 'subsec', 'chapnum', 'roman', 'd1', 'article',
                                        'd2', 'd3', 'dpar', 'pnum', 'han', 'phan', 'circ'])}


NUM_FAMILY = {'part': 'ko', 'chapter': 'ko', 'section': 'ko', 'subsec': 'ko', 'article': 'ko',
              'chapnum': 'en', 'roman': 'roman', 'd1': 'dec', 'd2': 'dec', 'd3': 'dec',
              'dpar': 'par', 'pnum': 'par', 'han': 'han', 'phan': 'han', 'circ': 'circ'}


def numbering_kind(text):
    for k, rx in NUMBERING:
        if rx.match(text):
            return k
    return None


CAPTION_RE = re.compile(
    r'^\s*(?:[<\[〈【(]\s*)?(?:그림|표|도표|사진|차트|Figure|Fig\.|Table|Chart|Exhibit)\s*'
    r'(?:\d+|[Ⅰ-Ⅻ]+|(?-i:[IVX]+(?![A-Za-z])))(?:[.\-]\d+)*'
    r'(?:\s*[.:)\]】>〉\-–—|]|\s+(?!(?-i:[a-z]))|\s*$)', re.I)
CAPTION_OPEN_RE = re.compile(r'^\s*[<\[〈【(]')
CAPTION_CLOSE_RE = re.compile(r'^[^<\[〈【()\]】>〉]*?(?:그림|표|도표|사진|차트|Figure|Fig\.|Table|Chart|Exhibit)\s*\d+\s*[\]】>〉)]', re.I)
CAPTION_MARK_RE = re.compile(r'^\s*[●○◦■□▪▶▷•·<\[〈【]')


def is_caption_text(text):
    return bool(CAPTION_RE.match(text)) and not CAPTION_CLOSE_RE.match(text)
PAGENUM_RE = re.compile(r'^\s*[-–—|·\s]*((page|p\.)\s*)?[\divxlcIVXLC]{1,5}(\s*(/|of)\s*\d{1,5})?[-–—|·\s]*$', re.I)


def norm_sig(text):
    t = re.sub(r'\s+', '', text)
    t = re.sub(r'\d+', '#', t)
    return t
