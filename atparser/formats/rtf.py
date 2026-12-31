"""Reader for RTF files."""
import re
import re as _re_hoist
_rx1 = _re_hoist.compile('[\ud800-\udfff]')
_rx2 = _re_hoist.compile('^[ \\t]*(\\d{1,3})(?:\\.(\\d{1,3}))?[ ]*\\t+')
_rx3 = _re_hoist.compile('^\\s*([=\\-_~*#+^])\\1{2,}\\s*$')
_rx4 = _re_hoist.compile('^[ \\u00a0]*((?:[•·▪◦○●■□–\\-—*➢➤✓✔►‣⁃◆◇➔→]|\\(?\\d{1,3}(?:\\.\\d{1,3})*[.)]?|\\(?[A-Za-z][.)]|\\([ivxIVX]{1,5}\\)|[ivxIVX]{1,5}[.)]))\\t+([^\\t].*)$', 16)
_rx5 = _re_hoist.compile('\\\\[a-zA-Z]+-?\\d* ?')
_rx6 = _re_hoist.compile('[\\r\\n]+')
_rx7 = _re_hoist.compile('\\d{1,3}')
_rx8 = _re_hoist.compile('[A-Za-z]')
_rx9 = _re_hoist.compile('\\(?[ivxIVX]{1,5}\\)?')
_rx10 = _re_hoist.compile('[.)]')
_rx11 = _re_hoist.compile('\\t+')
_rx12 = _re_hoist.compile('(?:heading|제목)\\s*(\\d)$', 2)
_rx13 = _re_hoist.compile('\\s*(?:heading|제목)\\s*(\\d)\\s*$', 2)
_rx14 = _re_hoist.compile('(?:title|제목)$', 2)
_rx15 = _re_hoist.compile('^(?:\\d{1,3}(?:\\.\\d{1,3})*|[A-Za-z]|[ivxIVX]{1,5})[.)]?$')
_rx16 = _re_hoist.compile('\\d|[.)]')
_rx17 = _re_hoist.compile('%(\\d)')
_rx18 = _re_hoist.compile('^\\(?(\\d{1,4})[.)]?$')
_rx19 = _re_hoist.compile('^[\\(\\[]?\\w{1,4}[.)\\]]$')
_rx20 = _re_hoist.compile('^[•·▪◦○●■□–\\-]$')
_rx21 = _re_hoist.compile('^\\d{1,3}(?:(?:\\.\\d{1,3})+\\.?)?$')
_rx22 = _re_hoist.compile('HYPERLINK\\s+"([^"]+)"')
_rx23 = _re_hoist.compile('HYPERLINK\\s+((?:https?|ftp|mailto):\\S+)')
_rx24 = _re_hoist.compile('\\s*EQ\\b')
_rx25 = _re_hoist.compile('\\\\o(?:\\\\[a-z]{2})*\\s*\\(\\s*\\\\s\\\\up\\s*\\d+\\s*\\(([^()]*)\\)\\s*,\\s*([^()]*?)\\s*\\)', 16)
_rx26 = _re_hoist.compile('[\x80-ÿ]+')
_rx27 = _re_hoist.compile('\\s+')
_rx28 = _re_hoist.compile('\\bpage\\s+\\d+(\\s+of\\s+\\d+)?\\b|\\b\\d+\\s+of\\s+\\d+\\b', 2)
_rx29 = _re_hoist.compile('\\s*\\bpage\\s+\\d+(\\s+of\\s+\\d+)?\\s*$', 2)
_rx30 = _re_hoist.compile('[^\\W\\d_]')

_SURR = _rx1

from .. import fcache as _fc
from .. import figvlm
from .. import tabstops
from ..trace import fire
from .hwpx import _clean


_HCONV = []


def _hc(name):
    if not _HCONV:
        from ..structure import hconv
        _HCONV.append(hconv)
        globals()['_hc'] = __import__("functools").partial(hconv, None)
    return _HCONV[0](None, name)

_FACE = re.compile(rb"\{\\f(\d+)((?:\\[^{};\s\\]*|\{[^{}]*\}|\s)*[^{};\\]*);")
_FACE_CODE = re.compile(rb"\{[^{}]*\}|\\[a-z]+-?\d* ?|\\[^a-z]")
SKIP_DEST = {"fonttbl", "colortbl", "stylesheet", "info", "listtable", "listoverridetable", "revtbl", "rsidtbl",
             "generator", "xmlnstbl", "themedata", "colorschememapping", "latentstyles", "datastore", "pgdsctbl",
             "fldinst", "bkmkstart", "bkmkend", "nonshppict", "object", "objdata", "pnseclvl", "pntext", "pntxta",
             "pntxtb", "mmathPr", "wgrffmtfilter", "passwordhash", "xform", "falt", "panose", "fname", "template",
             "docvar", "userprops", "operator", "comment", "atrfstart", "atrfend", "atnid", "atnauthor", "annotation",
             "atndate", "atnref", "atnparent", "listtext", "shpinst", "sp", "sn", "sv", "blipuid", "ftnsep",
             "ftnsepc", "aftnsep", "aftnsepc", "background", "fchars", "lchars", "do", "pict", "shppict", "header",
             "footer", "headerl", "headerr", "headerf", "footerl", "footerr", "footerf", "footnote", "field", "fldrslt",
             "nesttableprops", "nonesttables"}
TEXT_DEST = ("fldrslt", "footnote", "header", "footer", "shptxt", "listtext")
SPECIAL = {"emdash": "—", "endash": "–", "bullet": "•", "lquote": "‘", "rquote": "’", "ldblquote": "“",
           "rdblquote": "”", "emspace": " ", "enspace": " ", "qmspace": " ", "tab": "\t", "line": "\n", "~": " ",
           "_": "-", "-": ""}
CHARSET_CP = {0: "cp1252", 1: "cp1252", 2: "cp1252", 77: "mac_roman", 128: "cp932", 129: "cp949", 130: "johab",
              134: "gbk", 136: "big5", 161: "cp1253", 162: "cp1254", 163: "cp1258", 177: "cp1255", 178: "cp1256",
              186: "cp1257", 204: "cp1251", 222: "cp874", 238: "cp1250"}
TOKEN = re.compile(rb"\\([a-zA-Z]+)(-?\d+)? ?|\\'([0-9a-fA-F]{2})|\\(.)|([{}])|(\r\n|\r|\n)|([^\\{}\r\n]+)", re.S)


_MARGNUM = _rx2


def _strip_margin_nums(raw):
    if raw.count("\n") < 3:
        return raw
    lines = raw.split("\n")
    ms = [_MARGNUM.match(l) for l in lines]
    nz = [i for i, l in enumerate(lines) if l.strip()]
    idx = [i for i in nz if ms[i]]
    if len(idx) < 4 or len(idx) < 0.75 * len(nz):
        return raw
    keys = [(int(ms[i].group(1)), None if ms[i].group(2) is None else int(ms[i].group(2))) for i in idx]
    dec = sum(1 for k in keys if k[1] is not None)
    if dec and dec != len(keys):
        return raw
    if not dec and len(keys) < 10:
        return raw
    ok = 0
    for (a1, b1), (a2, b2) in zip(keys, keys[1:]):
        if (b1 is None and a2 == a1 + 1) or (b1 is not None and ((a2 == a1 and b2 == b1 + 1) or (a2 == a1 + 1 and b2 <= 1))):
            ok += 1
    if ok < 0.8 * (len(keys) - 1):
        return raw
    bodies = [lines[i][ms[i].end():].strip() for i in idx]
    wraps = sum(1 for x, y in zip(bodies, bodies[1:]) if x and y and x[-1] not in ".:;?!)\"”’" and y[0].islower())
    if wraps < 2 or wraps < 0.2 * (len(bodies) - 1):
        return raw
    fire("r-rtfmarginnum", bodies[0])
    return "\n".join(l[ms[i].end():] if ms[i] else l for i, l in enumerate(lines))


_ASCIIRULE = _rx3

_PSEUDOFN = [False]


def _brd_vis(spec):
    ws = re.findall(rb"\\(brdr[a-z]+)(-?\d*)", spec)
    names = [w for w, n in ws]
    if b"brdrtbl" in names:
        return None
    if not names or any(w in (b"brdrnil", b"brdrnone", b"brdrhidden") for w in names):
        return False
    if any(w == b"brdrw" and n == b"0" for w, n in ws):
        return False
    return any(w not in (b"brdrw", b"brdrcf", b"brdrsh", b"brdrframe", b"brdrsp") for w in names)


_TYPED_TAB = _rx4
_BSIDE = {"clbrdrl": ("cl", "l"), "clbrdrr": ("cl", "r"), "clbrdrt": ("cl", "t"), "clbrdrb": ("cl", "b"),
          "trbrdrl": ("tr", "l"), "trbrdrr": ("tr", "r"), "trbrdrt": ("tr", "t"), "trbrdrb": ("tr", "b"),
          "trbrdrh": ("tr", "h"), "trbrdrv": ("tr", "v")}


class State:
    __slots__ = ("ul", "bold", "italic", "size", "font", "uc", "dest", "style", "hidden", "caps", "fs_set", "b_set", "sup", "pib")

    def __init__(self):
        self.bold = self.italic = self.hidden = self.caps = self.sup = self.ul = False
        self.size = 12.0
        self.fs_set = self.b_set = False
        self.font = None
        self.uc = 1
        self.dest = None
        self.style = None
        self.pib = False

    def copy(self):
        s = State.__new__(State)
        s.ul = self.ul
        s.bold = self.bold
        s.italic = self.italic
        s.size = self.size
        s.font = self.font
        s.uc = self.uc
        s.dest = self.dest
        s.style = self.style
        s.hidden = self.hidden
        s.caps = self.caps
        s.fs_set = self.fs_set
        s.b_set = self.b_set
        s.sup = self.sup
        s.pib = self.pib
        return s


_HF_OPEN = re.compile(rb"\{\\(header|footer)[rf]?(?![a-z])")
_HF_CTL = re.compile(rb"\\[a-zA-Z]+-?\d* ?|\\'[0-9a-fA-F]{2}|\\.|[{}\r\n]")


def _group_end(data, i):
    depth, n = 0, len(data)
    while i < n:
        c = data[i]
        if c == 0x5C:
            i += 2
            continue
        if c == 0x7B:
            depth += 1
        elif c == 0x7D:
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    return -1


_VIS_TOK = re.compile(rb"\\\*|\\([a-zA-Z]+)-?\d* ?|\\'[0-9a-fA-F]{2}|\\.|([{}])|([^\\{}\r\n]+)")
_VIS_SKIP = {b"pict", b"shppict", b"nonshppict", b"object", b"objdata", b"fonttbl", b"colortbl", b"stylesheet", b"sp", b"sn", b"sv",
             b"shpinst", b"shprslt", b"do", b"fldinst", b"listtext", b"pntext", b"bin", b"info", b"panose", b"blipuid"}


def _visible_chars(body):
    n, depth, skip, first = 0, 0, None, False
    for m in _VIS_TOK.finditer(body):
        w, br, txt = m.groups()
        if br == b"{":
            depth += 1
            first = True
            continue
        if br == b"}":
            depth -= 1
            if skip is not None and depth < skip:
                skip = None
            continue
        if skip is None and (m.group(0) == b"\\*" or (first and w in _VIS_SKIP)):
            skip = depth
        first = False
        if skip is None and txt is not None:
            n += len(txt.strip())
    return n


def _hoist_heavy_hf(data):
    out, tail, last, done = [], [], 0, set()
    for m in _HF_OPEN.finditer(data):
        kind = m.group(1)
        if m.start() < last or kind in done:
            continue
        end = _group_end(data, m.start())
        if end < 0:
            continue
        body = data[m.end():end - 1]
        nchar = _visible_chars(body)
        if not (nchar > 300 or (body.count(b"\\cell") >= 4 and nchar > 60)):
            continue
        done.add(kind)
        out.append(data[last:m.start()])
        if kind == b"header":
            out.append(b"{" + body + b"}")
        else:
            tail.append(b"{" + body + b"}")
        last = end
    if not done:
        return data
    out.append(data[last:])
    res = b"".join(out)
    k = res.rstrip().rfind(b"}")
    return res[:k] + b"".join(tail) + res[k:] if tail and k > 0 else res


class RtfReader:
    def __init__(self, data):
        from ..rtfmath import replace_mmath
        if _hc("rtfhfbody"):
            data = _hoist_heavy_hf(data)
        data, self.eqs = replace_mmath(data)
        if _hc("rtfbslnl"):
            data = re.sub(rb"(\\\\)|\\(?:\r\n|\r|\n)", lambda m: m.group(1) or b"\\par ", data)
        self.data = data
        self.cp = "cp1252"
        self.deftab = 36.0
        self.faces = {}
        self.cp_explicit = False
        self.fonts = {}
        self.styles = {}
        self.blocks = []
        self.chrome = []
        self.page = 1
        self.fn = 0
        self.en = 0
        self.notes = []
        self.endnotes = []
        self.warnings = []
        self.header_cands = []
        self.hfpics, self.tail = [], []

    def _based_outline(self, sty):
        seen = 0
        cur = self.styles.get(sty.get("based")) if sty else None
        while cur is not None and seen < 8:
            if cur.get("outline"):
                return cur["outline"]
            m = _rx12.match(cur.get("name") or "")
            if m:
                return int(m.group(1))
            cur = self.styles.get(cur.get("based"))
            seen += 1
        return None

    def tables(self):
        d = self.data
        m = re.search(rb"\\ansicpg(\d+)", d[:4000])
        if m:
            self.cp = "cp" + m.group(1).decode()
            self.cp_explicit = True
        self.symbol_fonts = set()
        for fm in _FACE.finditer(d[:200000]):
            self.faces.setdefault(int(fm.group(1)), _FACE_CODE.sub(b"", fm.group(2)).decode("latin-1").strip().lower())
        for fm in re.finditer(rb"\{\\f(\d+)[^{};]*?\\fcharset(\d+)([^{};]*)", d[:200000]):
            self.fonts[int(fm.group(1))] = CHARSET_CP.get(int(fm.group(2)))
            name = fm.group(3).decode("latin-1", "replace").lower()
            if int(fm.group(2)) == 2 or any(w in name for w in ("wingdings", "symbol", "webdings")):
                self.symbol_fonts.add(int(fm.group(1)))
        i = d.find(b"{\\stylesheet")
        if i >= 0:
            depth, j = 0, i
            while j < len(d):
                if d[j:j + 1] == b"{" and d[j - 1:j] != b"\\":
                    depth += 1
                elif d[j:j + 1] == b"}" and d[j - 1:j] != b"\\":
                    depth -= 1
                    if depth == 0:
                        break
                j += 1
            for grp in re.findall(rb"\{([^{}]*)\}", d[i + 12:j]):
                sm = re.match(rb"\s*\\s(\d+)", grp)
                if not sm:
                    continue
                ol = re.search(rb"\\outlinelevel(\d)", grp)
                name = _rx5.sub("", grp.decode("latin-1", "replace")).strip(" ;")
                if _hc("rtfstyname2"):
                    name = _rx6.sub("", name).strip(" ;\t")
                al = re.search(rb"\\q([lcrj])(?![a-z])", grp)
                fs = re.search(rb"\\fs(\d+)" if _hc("rtfstylefs") else rb"(?<![a-z])\\fs(\d+)", grp)
                bd = re.search(rb"\\b(?![a-z])(0)?", grp)
                bo = re.search(rb"\\sbasedon(\d+)", grp)
                self.styles[int(sm.group(1))] = {"name": name, "outline": int(ol.group(1)) + 1 if ol else None,
                                                 "align": al.group(1).decode() if al else None,
                                                 "fs": int(fs.group(1)) / 2.0 if fs else None,
                                                 "b": (bd.group(1) is None) if bd else None,
                                                 "based": int(bo.group(1)) if bo else None}
            for k, v in self.styles.items():
                seen, cur = set(), v
                while cur and cur.get("based") is not None and cur["based"] not in seen and (v["fs"] is None or v["b"] is None):
                    seen.add(cur["based"])
                    cur = self.styles.get(cur["based"])
                    if cur:
                        v["fs"] = v["fs"] if v["fs"] is not None else cur.get("fs")
                        v["b"] = v["b"] if v["b"] is not None else cur.get("b")

    def table_styles(self):
        self.tstyles = {}
        for m in re.finditer(rb"\{\\\*\\ts(\d+)\\tsrowd([^{}]*)\}", self.data):
            d = {}
            for sm in re.finditer(rb"\\tsbrdr([tblrhv])((?:\\brdr[a-z]+-?\d*)*)", m.group(2)):
                d[sm.group(1).decode()] = _brd_vis(sm.group(2))
            self.tstyles[int(m.group(1))] = d

    def list_table(self):
        from ..rtfmath import uc_at, uc_index
        d = self.data
        ucs = uc_index(d)
        lists = {}
        for lm in re.finditer(rb"\{\\list\\list(?:template|simple|hybrid)?.*?\\listid(-?\d+)", d):
            body = lm.group(0)
            levels = []
            for lv in re.finditer(rb"\{\\listlevel(.*?)\{\\leveltext([^}]*)\}", body, re.S):
                nfc = re.search(rb"\\levelnfc(\d+)", lv.group(1))
                st = re.search(rb"\\levelstartat(\d+)", lv.group(1))
                raw = re.sub(rb"\\leveltemplateid-?\d+", b"", lv.group(2)).strip()
                chars = []
                uc, skip = uc_at(ucs, lv.start(2)), 0
                for t in re.finditer(rb"\\'([0-9a-fA-F]{2})|\\uc(\d+) ?|\\u(-?\d+) ?|([^\\;])", raw):
                    if t.group(2):
                        uc = int(t.group(2))
                        continue
                    # the \uc fallback after \u; \'00..\'08 are level numbers, never fallback bytes
                    if skip and (int(t.group(1), 16) >= 0x20 if t.group(1) else t.group(4) is not None):
                        skip -= 1
                        continue
                    skip = 0
                    if t.group(1):
                        chars.append(("hex", int(t.group(1), 16)))
                    elif t.group(3):
                        v = int(t.group(3))
                        chars.append(("ch", chr(v if v >= 0 else v + 65536)))
                        skip = uc
                    elif t.group(4) and t.group(4).strip():
                        chars.append(("ch", t.group(4).decode("latin-1")))
                tpl = ""
                for k, (kind, v) in enumerate(chars[1:] if chars and chars[0][0] == "hex" else chars):
                    tpl += ("%%%d" % (v + 1)) if kind == "hex" and v < 9 else (v if kind == "ch" else chr(v))
                levels.append((int(nfc.group(1)) if nfc else 0, int(st.group(1)) if st else 1, tpl))
            lists[lm.group(1)] = levels
        out = {}
        for om in re.finditer(rb"\\listoverride\\listid(-?\d+).*?\\ls(\d+)", d):
            if om.group(1) in lists:
                out[int(om.group(2))] = lists[om.group(1)]
        return out

    @staticmethod
    def _enc():
        from ..structure import hconv
        return hconv(None, "encfix")

    def _ctbl_hex(self, n):
        cl = getattr(self, "_ctbl", None)
        if cl is None:
            cl = self._ctbl = []
            m = re.search(rb"\{\\colortbl(.*?)\}", self.data, re.S)
            if m:
                for ent in m.group(1).split(b";")[:-1]:
                    rgb = [re.search(rb"\\" + k + rb"(\d+)", ent) for k in (b"red", b"green", b"blue")]
                    cl.append("#%02x%02x%02x" % tuple(int(x.group(1)) if x else 0 for x in rgb) if all(rgb) else None)
        h = cl[n] if 0 <= n < len(cl) else None
        return None if h in (None, "#ffffff") else h

    def _cpbytes(self, b):
        for cp in ((self.cp,) if self.cp != "cp1252" else ()) + ("cp1252",):
            try:
                return b.decode(cp)
            except UnicodeDecodeError:
                continue
        return b.decode("latin-1")

    def decode_bytes(self, b, st):
        if st.font in getattr(self, "symbol_fonts", ()):
            from .docx import SYM
            return "".join(SYM.get(0xF000 | x, "•") if x > 0x20 else chr(x) for x in b)
        cp = (self.fonts.get(st.font) if st.font is not None else None) or self.cp
        if cp == "cp1252" and self.cp != "cp1252" and self.cp_explicit and self._enc():
            cp = self.cp
        try:
            return b.decode(cp)
        except (UnicodeDecodeError, LookupError):
            return b.decode("cp1252", "replace")

    def run(self):
        self.tables()
        self.tstyles = {}
        if _hc("rtfbv"):
            self.table_styles()
        try:
            self.lists = self.list_table()
        except Exception:  # noqa: BLE001
            self.lists = {}
        self.list_cnt = {}
        self.nshp = 0
        st = State()
        stack = []
        para = {"text": [], "sizes": {}, "links": [], "outline": None, "list": None, "intbl": False, "style": None, "itap": 0}
        ctx = {}
        pend_bytes = b""
        skip = 0
        field = None
        fstack = []
        listtext = None
        note_stack = []
        npar, shape = 0, {"n": 0, "from": (), "at": {}}

        def flush_bytes():
            nonlocal pend_bytes
            if pend_bytes:
                add(self.decode_bytes(pend_bytes, st))
                pend_bytes = b""

        def add(s):
            if not s or st.hidden:
                return
            if st.dest == "listtext":
                nonlocal listtext
                listtext = (listtext or "") + s
                return
            if st.dest == "fldinst":
                if fstack:
                    fstack[-1]["inst"] += s
                return
            if st.dest is not None and st.dest not in ("fldrslt", "footnote", "header", "footer", "shptxt"):
                return
            if st.caps:
                s = s.upper()
            if st.sup and _PSEUDOFN[0] and _rx7.fullmatch(s.strip()):
                from ..structure import sup_wrap
                s = sup_wrap(s)
            target = note_stack[-1]["para"] if note_stack else para
            target["text"].append(s)
            if st.ul and s.strip():
                target["ulc"] = target.get("ulc", 0) + len(s.strip())
            if s.strip():
                target["tot"] = target.get("tot", 0) + len(s.strip())
                target["itc"] = target.get("itc", 0) + (len(s.strip()) if st.italic else 0)
            k = (st.size, st.bold)
            target["sizes"][k] = target["sizes"].get(k, 0) + len(s.strip())
            if s.strip():
                target["face"] = st.font
            _lb = target.setdefault("lb", [[0, 0]])
            if s == "\n":
                _lb.append([0, 0])
            else:
                _lb[-1][0 if st.bold else 1] += len(s.strip())

        def _typed_marker_tab(raw, p):
            m = _TYPED_TAB.match(raw)
            if not m:
                return raw
            mk, rest = m.group(1), m.group(2)
            if "\t" in rest.strip("\t ") or not rest.strip():
                return raw
            r0 = rest.strip()[0]
            if not (r0.isalpha() or r0 in "(“\"'‘[«"):
                return raw
            if _rx7.fullmatch(mk):
                if not (p.get("fi", 0) < 0 and p.get("left", 0) > 0):
                    return raw
                mk += "."
            elif _rx8.fullmatch(mk) or _rx9.fullmatch(mk) and not _rx10.search(mk):
                return raw
            fire("r-rtftypedtab", mk)
            return mk + " " + rest.strip()

        lstack = []
        gaps = {}

        def clear(p):
            p["text"], p["sizes"], p["links"] = [], {}, []
            p["ulc"] = p["itc"] = p["tot"] = 0
            p["lb"] = [[0, 0]]
            p["outline"], p["listtext"], p["ilvl"] = None, None, 0
            p["ls"] = None

        def end_para(p, sink):
            raw = "".join(p["text"])
            if _SURR.search(raw):
                raw = raw.encode("utf-16-le", "surrogatepass").decode("utf-16-le", "replace")
            if "\t" in raw and _hc("rtfmarginnum"):
                raw = _strip_margin_nums(raw)
            lt = p.get("listtext")
            if (lt is None or p.get("ls")) and "".join(p["text"]).strip():
                lstack.clear()
            if lt is None and not p.get("ls") and _hc("rtftypedtab"):
                raw = _typed_marker_tab(raw, p)
            txt = _clean(raw)
            if txt.strip() and _hc("rtfasciirule") and lt is None and not p.get("ls") and not p.get("outline") and _ASCIIRULE.match(txt):
                fire("r-rtfasciirule", txt)
                txt = ""
            cut = p.pop("cut", None)
            if cut is not None and (not txt.strip() or sink and sink[-1] is cut and txt[:1].islower()):
                if txt.strip():
                    cut["text"] += " " + txt.strip()
                    cut["links"] = (cut.get("links") or []) + p["links"] or None
                clear(p)
                return
            if cut is not None:
                fire("r-rtfpagecut", "%s | %s" % (cut["text"][-60:], txt[:60]))
            face = {}
            if p.get("tot") and _hc("rtfface"):
                face = {"italic": p.get("itc", 0) >= 0.9 * p["tot"], "underline": p.get("ulc", 0) >= 0.9 * p["tot"] and not p["links"]}
            if _hc("rtfulhead") and p.get("tot") and p.get("ulc") == p.get("tot") and not p["links"] and p["sizes"] and not any(k_[1] for k_ in p["sizes"]) \
                    and len(txt.split()) <= 12 and not txt.rstrip().endswith((".", ",", ";")):
                p["sizes"] = {(k_[0], True): v_ for k_, v_ in p["sizes"].items()}
                p["lb"] = [[sum(x_[0] + x_[1] for x_ in p.get("lb", [[0, 0]])), 0]]
                if face:
                    face["ulbold"] = True
            if txt.strip():
                sz = max(p["sizes"], key=p["sizes"].get) if p["sizes"] else (12.0, False)
                b = {"t": "p", "text": txt, "role": "paragraph", "style": {"size": sz[0], "bold": sz[1], **face},
                     "page": self.page, "links": p["links"] or None, "pinfo": {"left": p.get("left", 0), "align": {"c": "CENTER", "j": "JUSTIFY", "r": "RIGHT", "l": "LEFT"}.get(
                         p.get("align") or (self.styles.get(p.get("style")) or {}).get("align") or "l", "LEFT")}}
                _lead = len(raw) - len(raw.lstrip(" \u00a0"))
                if _lead and lt is None and not p.get("ls") and _hc("rtflead"):
                    b["pinfo"]["left"] += 110 * _lead
                if "\t" in raw.rstrip("\t ") and lt is None and not p.get("ls"):
                    if "\t" in raw.strip("\t "):
                        b["cols"] = [_clean(x) for x in _rx11.split(raw.strip())]
                    _l, _f = p.get("left", 0) / 20.0, p.get("fi", 0) / 20.0
                    b["tabs"] = tabstops.stated(raw, _rx11, p.get("tx") or set(), self.deftab, _l + _f, _l if _f < 0 else None, self.faces.get(p.get("face"), ""))
                sty = self.styles.get(p.get("style"))
                if sty and sty.get("name") and _hc("rtfstyname"):
                    b["pinfo"]["style_name"] = sty["name"]
                ol = p.get("outline") or (sty or {}).get("outline")
                if not ol and sty:
                    m = _rx12.match(sty["name"])
                    if not m and _hc("rtfstyname2") and "," in sty["name"]:
                        for _al in sty["name"].split(","):
                            m = _rx13.match(_al)
                            if m:
                                break
                    if m:
                        ol = int(m.group(1))
                    elif _hc("rtfbased") and self._based_outline(sty):
                        ol = self._based_outline(sty)
                    elif _rx14.match(sty["name"]):
                        ol = 1
                        b["is_title"] = True
                        fire("r-rtftitle", txt)
                if ol:
                    b["outline"] = min(6, ol)
                    if not b.get("is_title"):
                        b["_authlv"] = b["outline"]
                    if lt is not None and _hc("rtfnum"):
                        mk = lt.strip()
                        if _rx15.match(mk) and _rx16.search(mk):
                            b["text"] = mk + " " + txt
                            fire("r-rtfnum", b["text"])
                elif lt is None and p.get("ls") and self.lists.get(p["ls"]):
                    levels = self.lists[p["ls"]]
                    lv = min(p.get("ilvl", 0), len(levels) - 1)
                    nfc, start, tpl = levels[lv]
                    if nfc == 23 or (nfc == 255 and tpl.strip()):
                        b["list"] = {"level": lv, "ordered": False, "marker": tpl.strip() or "•", "explicit": True}
                    elif nfc != 255:
                        cnt = self.list_cnt.setdefault(p["ls"], {})
                        cnt[lv] = cnt.get(lv, start - 1) + 1
                        for k in list(cnt):
                            if k > lv:
                                del cnt[k]
                        from .. import numfmt
                        f = {0: "DIGIT", 1: "ROMAN_CAPITAL", 2: "ROMAN_SMALL", 3: "LATIN_CAPITAL", 4: "LATIN_SMALL",
                             24: "HANGUL_SYLLABLE", 25: "HANGUL_JAMO", 18: "CIRCLED_DIGIT"}.get(nfc, "DIGIT")
                        mk = _rx17.sub(lambda mm: numfmt.fmt(cnt.get(int(mm.group(1)) - 1, 1), f), tpl) or "%d." % cnt[lv]
                        b["list"] = {"level": lv, "ordered": True, "marker": mk.strip(), "explicit": True}
                        b["text"] = mk.strip() + " " + txt
                elif lt is not None:
                    mk = lt.strip()
                    if p.get("ls") and _hc("rtfpn"):
                        mn = _rx18.match(mk)
                        if mn:
                            self.list_cnt.setdefault(p["ls"], {})[p.get("ilvl", 0)] = int(mn.group(1))
                    ordered = bool(_rx19.match(mk)) and not _rx20.match(mk)
                    if not ordered and _hc("rtfnum") and _rx21.match(mk):
                        ordered = True
                        fire("r-rtfnum", txt)
                    _lvl = p.get("ilvl", 0)
                    if not p.get("ls") and _hc("rtfpn"):
                        lf = p.get("left", 0)
                        while lstack and lstack[-1] > lf + 100:
                            lstack.pop()
                        if not lstack or lf > lstack[-1] + 100:
                            lstack.append(lf)
                        _lvl = len(lstack) - 1
                    b["list"] = {"level": _lvl, "ordered": ordered, "marker": mk or "•", "explicit": True}
                    if ordered:
                        b["text"] = mk + " " + txt
                if p.get("ls") and _hc("rtfnum"):
                    b["nkey"] = (p["ls"], p.get("ilvl", 0))
                _pcs = None
                if _hc("lnsplitx") and not b.get("outline") and not b.get("list") and "cols" not in b and lt is None and "\n" in raw.strip():
                    rl = raw.split("\n")
                    lbs = p.get("lb") or []
                    if len(rl) == len(lbs):
                        n_ = len(rl)
                        cand = []
                        for k in range(n_):
                            t_ = rl[k].strip()
                            lbk = lbs[k]
                            if not (lbk[0] > 0 and lbk[1] == 0 and 2 <= len(t_) <= 80 and len(t_.split()) <= 12
                                    and not t_.endswith((".", ",", ";", ":")) and not t_[:1].islower()):
                                continue
                            if k == 0 or rl[k - 1].strip() or not any(x.strip() for x in rl[:k]):
                                continue
                            if k + 1 < n_ and rl[k + 1].strip() and lbs[k + 1][0] > 0:
                                continue
                            cand.append(k)
                        if cand:
                            _pcs, a = [], 0
                            for k in cand + [n_]:
                                if k > a:
                                    bd = "\n".join(x.strip() for x in rl[a:k]).strip()
                                    if bd:
                                        _pcs.append(dict(b, text=_clean(bd), style=dict(b["style"], bold=False)))
                                if k < n_:
                                    _pcs.append(dict(b, text=_clean(rl[k].strip()), style=dict(b["style"], bold=True)))
                                a = k + 1
                            fire("s-lnsplitx", txt[:60])
                at, n = gaps.get(id(sink), (-1, 0))
                (_pcs[0] if _pcs else b)["gap"] = n if at == len(sink) else 0
                if _pcs:
                    sink.extend(_pcs)
                else:
                    sink.append(b)
            else:
                at, n = gaps.get(id(sink), (-1, 0))
                gaps[id(sink)] = (len(sink), n + 1 if at == len(sink) else 1)
            clear(p)

        def cx(d):
            if d not in ctx:
                ctx[d] = {"row": [], "merges": [], "flags": set(), "table": [], "kids": [], "shades": [], "cur": None, "bds": [], "cb": {}, "tb": {}, "bsel": None}
            return ctx[d]

        def pdepth():
            return para["itap"] if para["itap"] else (1 if para["intbl"] else 0)

        def tdepth():
            return max(2, para["itap"]) if st.dest == "nestprops" else 1

        def flush_nested(d):
            for k in sorted((k for k in ctx if k > d), reverse=True):
                c = ctx[k]
                if c["table"]:
                    blk = build_table(c["table"])
                    c["table"] = []
                    if blk:
                        cx(k - 1)["kids"].append(blk)
                        fire("r-rtfnest", "", depth=k)

        def cell_end(d=1):
            flush_nested(d)
            c = cx(d)
            end_para(para, c["kids"])
            c["row"].append(list(c["kids"]))
            c["kids"].clear()

        def row_end(d=1):
            c = cx(d)
            cells = []
            for i, kids in enumerate(c["row"]):
                m, x = c["merges"][i] if i < len(c["merges"]) else ("", None)
                cells.append({"kids": kids, "hm": m, "x": x, "shade": c["shades"][i] if i < len(c["shades"]) else None,
                              "bd": c["bds"][i] if i < len(c["bds"]) else {}, "tb": dict(self.tstyles.get(c.get("tsn"), {}), **c["tb"])})
            if cells:
                c["table"].append(cells)
            c["row"] = []

        def split_grids(rows):
            xs_all = [c["x"] for r in rows for c in r if c["x"] is not None]
            tol = 0.02 * (max(xs_all) - min(xs_all)) if xs_all else 0
            groups, cur = [], []
            for r in rows:
                if cur:
                    a = [c["x"] for c in cur[-1] if c["x"] is not None][:-1]
                    b = [c["x"] for c in r if c["x"] is not None][:-1]
                    if len(a) >= 2 and len(b) >= 2 and not any(abs(x - y) <= tol for x in a for y in b):
                        groups.append(cur)
                        cur = []
                cur.append(r)
            groups.append(cur)
            return groups

        def close_table():
            flush_nested(1)
            c = cx(1)
            for g in split_grids(c["table"]):
                blk = build_table(g)
                if blk:
                    self.blocks.append(blk)
            c["table"] = []

        def build_table(table):
            if not table:
                return None
            xs = sorted({c["x"] for cells in table for c in cells if c["x"] is not None})
            if len(xs) > 2:
                tol = (0.03 if _hc("rtfsliver3") else 0.015) * (xs[-1] - min(0, xs[0]))
                rep, groups = {}, [[xs[0]]]
                for x in xs[1:]:
                    if x - groups[-1][-1] <= tol:
                        groups[-1].append(x)
                    else:
                        groups.append([x])
                for g in groups:
                    for x in g:
                        rep[x] = g[-1]
                for cells in table:
                    for c in cells:
                        if c["x"] is not None:
                            c["x"] = rep[c["x"]]
                xs = sorted(set(rep.values()))
            grid, occ, open_v = [], set(), {}
            _v0 = {}
            _bvon = _hc("rtfbv")
            for r, cells in enumerate(table):
                out_row, c = [], 0
                if _bvon:
                    for k_, cell_ in enumerate(cells):
                        cb_, tb_ = cell_.get("bd") or {}, cell_.get("tb") or {}
                        n_ = len(cells)
                        lft = cb_["l"] if "l" in cb_ else tb_.get("l" if k_ == 0 else "v", False)
                        rgt = cb_["r"] if "r" in cb_ else tb_.get("r" if k_ == n_ - 1 else "v", False)
                        top = cb_["t"] if "t" in cb_ else tb_.get("t" if r == 0 else "h", False)
                        bot = cb_["b"] if "b" in cb_ else tb_.get("b" if r == len(table) - 1 else "h", False)
                        cell_["bv"] = (bool(lft), bool(rgt), bool(top), bool(bot))
                prev = None
                vprev = None
                left = None
                for cell in cells:
                    m = cell["hm"]
                    span = 1
                    if _hc("rtfslivervm") and prev is None and vprev is not None and _hc("rtfsliver") and cell["x"] is not None and xs and left is not None \
                            and cell["x"] <= left and "clvmrg" not in m and "clmrg" not in m:
                        vprev["kids"].extend(cell["kids"])
                        continue
                    if _hc("rtfsliver") and cell["x"] is not None and xs and left is not None and cell["x"] <= left and \
                            prev is not None and "clvmrg" not in m:
                        prev["kids"].extend(cell["kids"])
                        continue
                    if cell["x"] is not None and xs:
                        lo = left if left is not None else -10 ** 9
                        span = max(1, sum(1 for x in xs if lo < x <= cell["x"]))
                        left = cell["x"]
                    if "clmrg" in m and prev is not None:
                        prev["cs"] += 1
                        if _bvon and prev.get("bv") and cell.get("bv"):
                            prev["bv"] = (prev["bv"][0], cell["bv"][1], prev["bv"][2], prev["bv"][3])
                        prev["kids"].extend(cell["kids"])
                        c += 1
                        continue
                    if "clvmrg" in m and c in open_v:
                        open_v[c]["rs"] += 1
                        if _bvon and open_v[c].get("bv") and cell.get("bv"):
                            open_v[c]["bv"] = (open_v[c]["bv"][0], open_v[c]["bv"][1], open_v[c]["bv"][2], cell["bv"][3])
                        if _hc("rtfvmdup"):
                            _seen = _v0.setdefault(id(open_v[c]), {k_["text"].strip() for k_ in open_v[c]["kids"] if k_.get("t") == "p"})
                            _new = [k for k in cell["kids"] if not (k.get("t") == "p" and k["text"].strip() in _seen)]
                            if len(_new) != len(cell["kids"]):
                                fire("r-rtfvmdup", "")
                            open_v[c]["kids"].extend(_new)
                        else:
                            open_v[c]["kids"].extend(k for k in cell["kids"])
                        vprev = open_v[c]
                        prev = None
                        c += span
                        continue
                    x = {"r": r, "c": c, "rs": 1, "cs": span, "header": False, "kids": cell["kids"]}
                    if _bvon:
                        x["bv"] = cell["bv"]
                    if cell.get("shade") and _hc("rtfshade"):
                        x["shade"] = cell["shade"]
                        if _bvon:
                            x["fill"] = cell["shade"]

                    if "clvmgf" in m:
                        open_v[c] = x
                    else:
                        open_v.pop(c, None)
                    out_row.append(x)
                    prev = x
                    vprev = None
                    c += span
                grid.append(out_row)
            grid = [g for g in grid if g] or grid
            for i, g in enumerate(grid):
                for x in g:
                    x["r"] = i
            return {"t": "table", "rows": grid, "ncols": max((x["c"] + x["cs"] for g in grid for x in g), default=0),
                    "kind": "native", "page": self.page}

        for m in TOKEN.finditer(self.data):
            word, num, hexb, sym, brace, nl, text = m.groups()
            if hexb is not None:
                if skip:
                    skip -= 1
                    continue
                pend_bytes += bytes([int(hexb, 16)])
                continue
            flush_bytes()
            if skip and (brace is not None or word is not None or sym is not None) and _hc("rtfuskip"):
                skip = 0
            if brace == b"{":
                stack.append(st.copy())
                continue
            if brace == b"}":
                if st.dest == "fldrslt" and fstack and fstack[-1].get("res") is st.dest:
                    pass
                closing = st.dest
                prev = stack.pop() if stack else State()
                if closing == "fldinst" and prev.dest != "fldinst" and fstack:
                    pass
                if closing == "field" and prev.dest != "field" and fstack:
                    f = fstack.pop()
                    mm = _rx22.search(f["inst"])
                    if not mm and _hc("rtflinkbare"):
                        mm = _rx23.search(f["inst"])
                    tgt = note_stack[-1]["para"] if note_stack else para
                    if "BUTTON" in f["inst"] and not "".join(tgt["text"])[f["start"]:].strip():
                        from .docx import button_text
                        tgt["text"].append(button_text(f["inst"]))
                    if "FORMCHECKBOX" in f["inst"].upper() and not "".join(tgt["text"])[f["start"]:].strip():
                        from ..structure import hconv
                        if hconv(None, "rtfchk"):
                            fire("r-rtfchk", "")
                            tgt["text"].append("\u2610")
                    if _hc("rtfeqruby") and not "".join(tgt["text"])[f["start"]:].strip() and _rx24.match(f["inst"]):
                        m2 = _rx25.search(f["inst"])
                        if m2 and m2.group(2).strip():
                            fire("r-rtfeqruby", "")
                            tgt["text"].append(m2.group(2).strip())
                    if mm:
                        lt = "".join(tgt["text"])[f["start"]:].strip()
                        if lt:
                            tgt["links"].append((lt, mm.group(1)))
                if closing in ("footnote",) and prev.dest != "footnote" and note_stack:
                    nb = note_stack.pop()
                    tmp = []
                    end_para(nb["para"], tmp)
                    txt = " ".join(b["text"] for b in nb["done"] + tmp).strip()
                    (self.notes if not nb["end"] else self.endnotes).append(
                        {"t": "p", "text": "%s: %s" % (nb["mark"], txt), "role": "footnote" if not nb["end"] else "endnote",
                         "style": {}, "page": self.page})
                if closing == "shptxt" and prev.dest != "shptxt" and note_stack:
                    nb = note_stack.pop()
                    tmp = []
                    end_para(nb["para"], tmp)
                    sb = nb["done"] + tmp
                    if sb:
                        fire("r-rtfshp", sb[0].get("text", ""))
                        l_, t_, r_, b_ = (shape["at"].get(k) for k in ("shpleft", "shptop", "shpright", "shpbottom"))
                        for b in sb:
                            b["shp"] = shape["n"]
                            if None not in (l_, t_, r_, b_):
                                b["at"] = (shape["from"], l_, t_, r_ - l_, b_ - t_)
                        self.nshp = getattr(self, "nshp", 0) + 1
                        for b in sb:
                            b["_shp"] = self.nshp
                        if para["intbl"]:
                            cx(pdepth())["kids"].extend(sb)
                        else:
                            close_table()
                            end_para(para, self.blocks)
                            self.nshp += 1
                            for b in sb:
                                b["_shp"] = self.nshp
                            self.blocks.extend(sb)
                if closing in ("header", "footer") and prev.dest not in ("header", "footer") and note_stack:
                    nb = note_stack.pop()
                    tmp = []
                    end_para(nb["para"], tmp)
                    t = "\n".join(b["text"] for b in nb["done"] + tmp).strip()
                    if t:
                        self.chrome.append({"t": "p", "text": t, "role": closing, "style": {}, "page": 1})
                    if closing == "header" and not self.header_cands:
                        self.header_cands = [b for b in nb["done"] + tmp if b["t"] == "p"]
                if closing == "listtext" and prev.dest != "listtext":
                    para["listtext"] = listtext or ""
                    listtext = None
                if closing == "pict" and prev.dest != "pict":
                    pass
                st = prev
                continue
            if nl is not None:
                continue
            if text is not None:
                if skip:
                    n = min(skip, len(text))
                    text = text[n:]
                    skip -= n
                if st.dest in SKIP_DEST and st.dest not in ("fldrslt", "fldinst", "footnote", "header", "footer", "listtext", "field"):
                    continue
                add(self.decode_bytes(text, st))
                continue
            if sym is not None:
                s = sym.decode("latin-1")
                if s == "*":
                    st.dest = st.dest or "*"
                    if st.dest == "*" or (st.dest in TEXT_DEST and _hc("rtfignor")):
                        st.dest = "__ignorable"
                    continue
                if s in "\\{}":
                    add(s)
                elif s in SPECIAL:
                    add(SPECIAL[s])
                continue
            w = word.decode("ascii")
            n = int(num) if num is not None else None
            if st.dest == "__ignorable":
                if w == "atparsereq" and n is not None and n < len(self.eqs) and self.eqs[n]:
                    if "".join(para["text"]).strip() or para["intbl"]:
                        add("$%s$" % self.eqs[n])
                    else:
                        self.blocks.append({"t": "eq", "latex": self.eqs[n], "display": True, "page": self.page})
                    st.dest = "skip"
                    continue
                if w == "shpinst" and _hc("rtfshp"):
                    st.dest = stack[-1].dest if stack and stack[-1].dest in TEXT_DEST else None
                    continue
                if w in ("fldinst", "footnote"):
                    st.dest = stack[-1].dest if stack else None
                elif w == "nesttableprops":
                    st.dest = "nestprops"
                    cx(max(2, para["itap"]))["merges"] = []
                    cx(max(2, para["itap"]))["flags"].clear()
                    continue
                else:
                    st.dest = "skip"
                    continue
            if w in ("bkmkstart", "bkmkend") and _hc("rtfstar"):
                st.dest = "skip"
                continue
            if w == "nonesttables":
                st.dest = "skip"
                continue
            if w == "pict" and st.dest not in ("nonshppict", "pict", "fonttbl", "stylesheet", "listtable"):
                alt = ""
                am = re.match(rb"\s*\{\\\*\\picprop.*?\{\\sn wzDescription\}\{\\sv ?((?:[^{}\\]|\\[^{}])*)\}",
                              self.data[m.end():m.end() + 4000], re.S)
                if am:
                    from ..rtfmath import _parse, uc_at, uc_index
                    if getattr(self, "_ucs", None) is None:
                        self._ucs = uc_index(self.data)
                    node, _ = _parse(b"{" + am.group(1) + b"}", 0, uc=uc_at(self._ucs, m.end() + am.start(1)))
                    alt = "".join(k for k in node[1] if isinstance(k, str))
                    if self._enc():
                        alt = _rx26.sub(lambda mm: self._cpbytes(mm.group(0).encode("latin-1")), alt)
                    alt = _clean(alt).strip()
                self._npict = getattr(self, "_npict", 0) + 1
                _fig = {"t": "figure", "kind": "image", "alt": alt, "src": ("rtf:pict/%d" % self._npict) if _hc("figstd") else None, "page": self.page}
                _wh = [re.search(rb"\\" + k + rb"(\d+)", self.data[m.end():m.end() + 600]) for k in (b"picwgoal", b"pichgoal")]
                if all(_wh) and 0 < 10 * int(_wh[1].group(1)) <= int(_wh[0].group(1)):
                    _fig["_bar"] = True
                if st.dest in ("sp", "sn", "sv"):
                    for s in stack:
                        s.pib = True
                if st.dest == "shprslt" and st.pib and _hc("rtfshprslt"):
                    pass
                elif _hc("rtfcellpict") and pdepth() and not note_stack:
                    _d = pdepth()
                    end_para(para, cx(_d)["kids"])
                    cx(_d)["kids"].append(_fig)
                elif note_stack and figvlm.media.get() is not None and _hc("docxpics") and any(s.dest in ("header", "footer") for s in (st, *stack)):
                    _foot = any(s.dest == "footer" for s in (st, *stack))
                    _pic = self.data[m.end():_group_end(self.data, self.data.rfind(b"{", 0, m.start()))]
                    if _pic not in self.hfpics:
                        self.hfpics.append(_pic)
                        (self.tail if _foot else self.blocks).append(dict(_fig, aside="tail" if _foot else "head"))
                else:
                    self.blocks.append(_fig)
                fire("r-rtfpict", "")
                st.dest = "pict"
                continue
            if w == "pntext" and st.dest is None and _hc("rtfpn"):
                st.dest = "listtext"
                listtext = ""
                continue
            if st.dest == "skip" or (st.dest == "pict" and w != "pict") or st.dest in ("fonttbl", "colortbl", "stylesheet",
                                                                                      "info", "listtable", "listoverridetable",
                                                                                      "nonshppict", "object", "themedata",
                                                                                      "latentstyles", "datastore", "xmlnstbl",
                                                                                      "rsidtbl", "generator", "revtbl", "pnseclvl",
                                                                                      "annotation", "comment", "atnid", "atnauthor",
                                                                                      "ftnsep", "ftnsepc", "aftnsep", "aftnsepc",
                                                                                      "sp", "sn", "sv", "shpinst", "shprslt",
                                                                                      "pntext", "pntxta", "pntxtb"):
                continue
            if w in ("fonttbl", "colortbl", "stylesheet", "info", "listtable", "listoverridetable", "nonshppict", "object",
                     "themedata", "latentstyles", "datastore", "xmlnstbl", "rsidtbl", "generator", "revtbl", "pnseclvl",
                     "annotation", "ftnsep", "ftnsepc", "aftnsep", "aftnsepc", "sp", "sn", "sv", "shprslt",
                     "pntext", "pntxta", "pntxtb"):
                st.dest = w
                continue
            if w == "field":
                st.dest = "field" if st.dest is None else st.dest
                tgt = note_stack[-1]["para"] if note_stack else para
                fstack.append({"inst": "", "start": len("".join(tgt["text"]))})
                continue
            if w == "fldinst":
                st.dest = "fldinst"
                continue
            if w == "fldrslt":
                st.dest = "fldrslt"
                continue
            if w == "listtext":
                st.dest = "listtext"
                listtext = ""
                continue
            if w in ("footnote",):
                end = False
                tgt = note_stack[-1]["para"] if note_stack else para
                if not note_stack:
                    pass
                st.dest = "footnote"
                note_stack.append({"para": {"text": [], "sizes": {}, "links": []}, "done": [], "end": False, "mark": ""})
                continue
            if w == "ftnalt" and note_stack:
                note_stack[-1]["end"] = True
                continue
            if w in ("header", "footer", "headerl", "headerr", "headerf", "footerl", "footerr", "footerf"):
                st.dest = "header" if w.startswith("header") else "footer"
                note_stack.append({"para": {"text": [], "sizes": {}, "links": []}, "done": [], "end": False, "mark": ""})
                continue
            if w == "chftn":
                if note_stack and st.dest == "footnote":
                    if not note_stack[-1]["mark"]:
                        if note_stack[-1]["end"]:
                            self.en += 1
                            note_stack[-1]["mark"] = "[^e%d]" % self.en
                        else:
                            self.fn += 1
                            note_stack[-1]["mark"] = "[^%d]" % self.fn
                        para["text"].append(note_stack[-1]["mark"])
                continue
            if w in ("shp", "shpgrp"):
                st.pib = False
            if w[:3] == "shp" and not note_stack and st.dest is None:
                if w == "shp":
                    shape = {"n": shape["n"] + 1, "from": (npar,), "at": {}}
                elif w in ("shpleft", "shptop", "shpright", "shpbottom"):
                    shape["at"][w] = n
                elif w[:5] in ("shpbx", "shpby"):
                    shape["from"] += (w,)
            if w == "shptxt" and _hc("rtfshp") and not note_stack and st.dest is None:
                st.dest = "shptxt"
                note_stack.append({"para": {"text": [], "sizes": {}, "links": []}, "done": [], "end": False, "mark": ""})
                continue
            if w == "shptxt" and _hc("rtfshptxt") and not note_stack and not para["intbl"] and "".join(para["text"]).strip():
                close_table()
                end_para(para, self.blocks)
                continue
            if w == "par":
                if note_stack:
                    end_para(note_stack[-1]["para"], note_stack[-1]["done"])
                    continue
                npar += 1
                if para["intbl"]:
                    d = pdepth()
                    flush_nested(d)
                    end_para(para, cx(d)["kids"])
                    continue
                close_table()
                if self.blocks and self.blocks[-1].get("t") == "table" and not "".join(para["text"]).strip():
                    self.blocks[-1]["_gapafter"] = self.blocks[-1].get("_gapafter", 0) + 1
                end_para(para, self.blocks)
                if self.notes:
                    self.blocks.extend(self.notes)
                    self.notes = []
                continue
            if w in ("qc", "ql", "qr", "qj") and not st.dest:
                para["align"] = w[1]
                continue
            if w == "pard":
                if note_stack and st.dest in ("footnote", "header", "footer", "shptxt") and _hc("rtfnotepard"):
                    continue
                if st.dest == "listtext" and _hc("rtflisttext"):
                    continue
                para["align"] = None
                para["itap"] = 0
                para["intbl"] = False
                para["outline"] = None
                para["style"] = None
                para["ilvl"] = 0
                para["ls"] = None
                para["fi"] = 0
                para["left"] = 0
                para["tx"] = set()
                para.pop("tq", None)
                continue
            if w == "intbl":
                para["intbl"] = True
                continue
            if w == "itap":
                para["itap"] = n or 0
                para["intbl"] = bool(n)
                continue
            if w == "cell":
                cell_end(1)
                continue
            if w == "nestcell":
                cell_end(max(2, para["itap"]))
                continue
            if w == "row":
                row_end(1)
                continue
            if w == "nestrow":
                row_end(max(2, para["itap"]))
                continue
            if w == "trowd":
                c = cx(tdepth())
                c["merges"] = []
                c["flags"].clear()
                c["shades"] = []
                c["cur"] = None
                c["bds"], c["cb"], c["tb"], c["bsel"], c["tsn"] = [], {}, {}, None, None
                continue
            if w == "ts" and _hc("rtfbv") and st.dest is None:
                cx(tdepth())["tsn"] = n
                continue
            if w in _BSIDE and _hc("rtfbv"):
                c = cx(tdepth())
                c["bsel"] = _BSIDE[w]
                (c["tb"] if w.startswith("trbrdr") else c["cb"]).setdefault(_BSIDE[w][1], True)
                continue
            if w.startswith("brdr") and _hc("rtfbv"):
                c = cx(tdepth())
                if c["bsel"]:
                    d_ = c["tb"] if c["bsel"][0] == "tr" else c["cb"]
                    if w == "brdrtbl":
                        d_.pop(c["bsel"][1], None)
                    elif w in ("brdrnil", "brdrnone", "brdrhidden"):
                        d_[c["bsel"][1]] = False
                    elif w == "brdrw" and n == 0:
                        d_[c["bsel"][1]] = False
                    elif w not in ("brdrw", "brdrcf", "brdrsh", "brdrframe", "brdrsp"):
                        d_[c["bsel"][1]] = True
                continue
            if w == "clcbpat" and n and _hc("rtfshade"):
                cx(tdepth())["cur"] = self._ctbl_hex(n)
                continue
            if w in ("clmgf", "clmrg", "clvmgf", "clvmrg"):
                cx(tdepth())["flags"].add(w)
                continue
            if w == "cellx":
                c = cx(tdepth())
                c["merges"].append((" ".join(sorted(c["flags"])), n or 0))
                c["shades"].append(c["cur"])
                c["bds"].append(dict(c["cb"]))
                c["cb"], c["bsel"] = {}, None
                c["cur"] = None
                c["flags"].clear()
                continue
            if w == "s":
                if note_stack and st.dest in ("footnote", "header", "footer", "shptxt") and _hc("rtfnotepard"):
                    continue
                para["style"] = n
                sty = self.styles.get(n)
                if sty:
                    if not st.fs_set and sty.get("fs"):
                        st.size = sty["fs"]
                    if not st.b_set and sty.get("b") is not None:
                        st.bold = sty["b"]
                continue
            if w == "outlinelevel":
                para["outline"] = (n or 0) + 1 if n is not None and n < 9 else None
                continue
            if w == "ilvl":
                para["ilvl"] = n or 0
                continue
            if w == "ls":
                para["ls"] = n
                continue
            if w == "li":
                para["left"] = n or 0
                continue
            if w in ("tqc", "tqr", "tqdec", "tx"):
                if w == "tx":
                    para.setdefault("tx", set()).add(((n or 0) / 20.0, para.pop("tq", "l")))
                else:
                    para["tq"] = w[2]
                continue
            if w == "deftab":
                self.deftab = (n or 720) / 20.0
                continue
            if w == "fi":
                para["fi"] = n or 0
                continue
            if w in ("page", "column"):
                if _hc("rtfpagecut") and not note_stack and st.dest is None and not pdepth() and "".join(para["text"]).strip():
                    _ol = para["outline"]
                    close_table()
                    end_para(para, self.blocks)
                    para["outline"], para["cut"] = _ol, self.blocks[-1]
                if w == "page":
                    self.page += 1
                continue
            if w in ("sect",):
                close_table()
                end_para(para, self.blocks)
                continue
            if w == "caps":
                st.caps = n != 0
                continue
            if w in ("super", "up"):
                st.sup = n != 0 if w == "super" else (6 if n is None else n) > 0
                continue
            if w in ("nosupersub", "sub", "dn"):
                st.sup = False
                continue
            if w == "plain":
                st.bold = st.italic = st.hidden = st.caps = st.sup = st.ul = False
                st.size = 12.0
                st.fs_set = st.b_set = False
                sty = self.styles.get(para.get("style"))
                if sty and sty.get("fs"):
                    st.size = sty["fs"]
                if sty and sty.get("b"):
                    st.bold = True
                continue
            if w in ("ul", "uld", "uldb", "ulw", "ulth") and _hc("rtfulhead"):
                st.ul = n != 0
                continue
            if w in ("ulnone", "ulc") and _hc("rtfulhead"):
                st.ul = False
                continue
            if w == "b":
                st.bold = n != 0
                st.b_set = True
                continue
            if w == "i":
                st.italic = n != 0
                continue
            if w in ("v", "deleted"):
                st.hidden = n != 0
                continue
            if w == "fs":
                st.size = (n or 24) / 2.0
                st.fs_set = True
                continue
            if w == "f":
                st.font = n
                continue
            if w == "uc":
                st.uc = n if n is not None else 1
                continue
            if w == "u":
                if n is None or not -65536 <= n <= 0x10FFFF:
                    continue
                v = n if n >= 0 else n + 65536
                if 0xF000 <= v <= 0xF0FF:
                    from .docx import SYM
                    add(SYM.get(v, "•"))
                else:
                    add(chr(v))
                skip = st.uc
                continue
            if w in SPECIAL:
                add(SPECIAL[w])
                continue
        flush_bytes()
        close_table()
        end_para(para, self.blocks)
        self.blocks.extend(self.notes)
        self.blocks.extend(self.endnotes)
        self.blocks.extend(dict(b, page=self.page) for b in self.tail)
        merged = []
        for b in self.blocks:
            if merged and b["t"] == "p" and b.get("is_title") and merged[-1]["t"] == "p" and merged[-1].get("is_title") \
                    and len(merged[-1]["text"]) + len(b["text"]) <= 120 \
                    and (not _hc("rtfstyname2") or abs((merged[-1].get("style") or {}).get("size", 12) - (b.get("style") or {}).get("size", 12)) < 0.1):
                merged[-1]["text"] = merged[-1]["text"].rstrip() + " " + b["text"].lstrip()
                continue
            if merged and _hc("rtfstyname2") and b["t"] == "p" and b.get("is_title") and merged[-1]["t"] == "p" and merged[-1].get("is_title"):
                b.pop("outline", None)
                b.pop("is_title", None)
            merged.append(b)
        self.blocks = merged
        cnt = {}
        for b in self.blocks:
            if b["t"] == "p" and b.get("role") == "paragraph":
                k = round((b.get("style") or {}).get("size", 12.0) * 2) / 2
                cnt[k] = cnt.get(k, 0) + len(b["text"].strip())
        body = max(cnt, key=cnt.get) if cnt else 12.0
        top = max([(b.get("style") or {}).get("size", 0) for b in self.blocks
                   if b["t"] == "p" and b.get("role") == "paragraph" and len(b["text"]) <= 150] or [0])
        titles = []
        flat = _rx27.sub("", "".join(b.get("text", "") for b in self.blocks if b["t"] == "p"))
        for b in self.header_cands:
            if (b.get("style") or {}).get("size", 0) >= max(1.5 * body, top) and len(b["text"]) <= 150 and b["text"].strip() \
                    and _rx27.sub("", b["text"]) not in flat:
                titles.append(dict(b, outline=1, page=1, role="paragraph"))
                fire("r-headtitle", b["text"])
        if _hc("rtfpagechrome"):
            self.blocks = _drop_page_chrome(self.blocks)
        return self.chrome + titles + self.blocks


_PGNUM = _rx28
_PGTAIL = _rx29


def _chrome_key(b):
    if b.get("t") != "p" or b.get("cols") is None and len(b.get("text", "")) > 200:
        return None
    t = _rx27.sub(" ", b.get("text", "")).strip().lower()
    t = _PGNUM.sub("page #", t)
    return t if _rx30.search(t) else None


def _drop_page_chrome(blocks):
    pages = {}
    for i, b in enumerate(blocks):
        pages.setdefault(b.get("page", 1), []).append(i)
    order = sorted(pages)
    cand = {}
    for pi in range(1, len(order)):
        cur, prev = pages[order[pi]], pages[order[pi - 1]]
        if order[pi] != order[pi - 1] + 1:
            continue
        for L in (3, 2, 1):
            ks = [_chrome_key(blocks[i]) for i in cur[:L]]
            if len(cur) < L or None in ks:
                continue
            pk = [_chrome_key(blocks[i]) for i in prev[:L + 3]]
            hit = next((o for o in range(0, len(pk) - L + 1) if pk[o:o + L] == ks), None)
            if hit is not None:
                cand[order[pi]] = (L, prev[hit], tuple(ks))
                break
    drop, strip = set(), set()
    byrun = {}
    for pg, (L, ref, ks) in cand.items():
        byrun.setdefault((L, ks), []).append((pg, ref))
    for (L, ks), lst in byrun.items():
        if len(lst) < 2:
            continue
        for pg, ref in lst:
            drop.update(pages[pg][:L])
            strip.update(range(ref, ref + L))
            fire("r-rtfpagechrome", blocks[pages[pg][0]].get("text", "")[:60], n=L)
    if not drop:
        return blocks
    out = []
    for i, b in enumerate(blocks):
        if i in drop:
            continue
        if i in strip and _PGTAIL.search(b.get("text", "")):
            b = dict(b, text=_PGTAIL.sub("", b["text"]))
        out.append(b)
    return out


def _fix_merges(blocks):
    return blocks


def read(path):
    data = _fc.read(path)
    from ..structure import hconv
    _PSEUDOFN[0] = hconv(None, "pseudofn")
    r = RtfReader(data)
    blocks = r.run()
    return {"blocks": blocks, "meta": {"title": None, "author": None, "creation date": None, "modification date": None},
            "n_pages": r.page, "page_wh": None, "comments": [], "warnings": r.warnings}
