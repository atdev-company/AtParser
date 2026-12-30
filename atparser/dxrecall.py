"""Recovers headings and levels of Word files without heading styles."""
import collections
import os
import re

from . import trace as tr
import re as _re_hoist
_rx1 = _re_hoist.compile('(?:[.。!?…;,]|다|요|니다|까|죠)\\s*$')
_rx2 = _re_hoist.compile('(?:함|음|임|됨|함\\.|함)\\s*$')
_rx3 = _re_hoist.compile('[:：]\\s*\\S')
_rx4 = _re_hoist.compile('[.…·_\\-–\\s]{3,}\\s*\\d{0,4}\\s*$|\\s\\d{1,4}\\s*$')
_rx5 = _re_hoist.compile('^\\s*(?:\\d{4}\\s*[.\\-/년]|20\\s{0,3}년|\\d{1,2}\\s*월|(?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]*\\.?\\s+\\d)', 2)
_rx6 = _re_hoist.compile('^[○●◎•·∙◦▪▫※\\-–—*ㅇ▶▷►➢➤⇒⇨]\\s')
_rx7 = _re_hoist.compile('(?:귀\\s*하|귀\\s*중|직인|\\(인\\)|\\(서명\\)|\\(날인\\)|대표\\s*이사|대표자|서명|날인)\\s*[.:]?\\s*$')
_rx8 = _re_hoist.compile('^제\\s*(\\d+)\\s*편(?:[ \\t]+|(?=[(\\[]))(.*)$')
_rx9 = _re_hoist.compile('^제\\s*(\\d+)\\s*장(?:[ \\t]+|(?=[(\\[]))(.*)$')
_rx10 = _re_hoist.compile('^제\\s*(\\d+)\\s*절(?:[ \\t]+|(?=[(\\[]))(.*)$')
_rx11 = _re_hoist.compile('^제\\s*(\\d+)\\s*조(?:\\s*의\\s*\\d+)?\\s*(.*)$')
_rx12 = _re_hoist.compile('^([IVX]{1,5}|[ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩ])\\s*[.)]\\s*(.*)$')
_rx13 = _re_hoist.compile('^\\d{1,2}\\.\\d{1,2}\\.(\\d{1,2})\\.?\\s+(.*)$')
_rx14 = _re_hoist.compile('^\\d{1,2}\\.(\\d{1,2})\\.?\\s+(.*)$')
_rx15 = _re_hoist.compile('^(\\d{1,2})\\.\\s+(?!\\d)(.*)$')
_rx16 = _re_hoist.compile('^([가나다라마바사아자차카타파하])\\.\\s*(.*)$')
_rx17 = _re_hoist.compile('^(\\d{1,2})\\)\\s*(.*)$')
_rx18 = _re_hoist.compile('^\\((\\d{1,2})\\)\\s*(.*)$')
_rx19 = _re_hoist.compile('^([가나다라마바사아자차카타파하])\\)\\s*(.*)$')
_rx20 = _re_hoist.compile('^\\(([가나다라마바사아자차카타파하])\\)\\s*(.*)$')
_rx21 = _re_hoist.compile('^([A-Z])\\.\\s+(.*)$')
_rx22 = _re_hoist.compile('^((?:i|ii|iii|iv|v|vi|vii|viii|ix|x))[.)]\\s+(.*)$')
_rx23 = _re_hoist.compile('^([a-z])[.)]\\s+(.*)$')
_rx24 = _re_hoist.compile('^([①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳])\\s*(.*)$')
_rx25 = _re_hoist.compile('^([□■◆◇▣❖◈◉])\\s*(.*)$')
_rx26 = _re_hoist.compile('\\s+')
_rx27 = _re_hoist.compile('(?:[.。]|다\\.?|요\\.)\\s*$')
_rx28 = _re_hoist.compile('[a-z)][.]\\s*$')
_rx29 = _re_hoist.compile('[-–\\s\\d/]*')

_DBG = bool(os.environ.get('ATPARSER_DXDBG'))
_ROM = {"i": 1, "ii": 2, "iii": 3, "iv": 4, "v": 5, "vi": 6, "vii": 7, "viii": 8, "ix": 9, "x": 10, "xi": 11, "xii": 12}
_UROM = {"Ⅰ": 1, "Ⅱ": 2, "Ⅲ": 3, "Ⅳ": 4, "Ⅴ": 5, "Ⅵ": 6, "Ⅶ": 7, "Ⅷ": 8, "Ⅸ": 9, "Ⅹ": 10}
_HAN = "가나다라마바사아자차카타파하"
_CIRC = "①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳"
BOXES = "□■◆◇▣❖◈◉▶▷■"
RANK = {"pyeon": 1, "jang": 2, "jeol": 3, "gwan": 4, "jo": 5, "roman": 10, "upper": 11, "dec": 12, "dec2": 13, "dec3": 14,
        "han": 15, "paren": 16, "parenp": 17, "hanparen": 18, "hanparenp": 19, "lower": 20, "lroman": 21, "circ": 22}

_END = _rx1
_END_SOFT = _rx2
_FIELD = _rx3
_TOCTAIL = _rx4
_DATE = _rx5
BULLET_LEAD = _rx6
_SIGN = _rx7

_PATS = [
    ("pyeon", _rx8),
    ("jang", _rx9),
    ("jeol", _rx10),
    ("jo", _rx11),
    ("roman", _rx12),
    ("dec3", _rx13),
    ("dec2", _rx14),
    ("dec", _rx15),
    ("han", _rx16),
    ("paren", _rx17),
    ("parenp", _rx18),
    ("hanparen", _rx19),
    ("hanparenp", _rx20),
    ("upper", _rx21),
    ("lroman", _rx22),
    ("lower", _rx23),
    ("circ", _rx24),
    ("box", _rx25),
]


def parse(one):
    for fam, rx in _PATS:
        m = rx.match(one)
        if not m:
            continue
        tok, rest = m.group(1), m.group(2).strip()
        if fam in ("roman",):
            n = _UROM.get(tok) or _ROM.get(tok.lower())
        elif fam in ("han", "hanparen", "hanparenp"):
            n = _HAN.index(tok) + 1
        elif fam == "upper":
            n = ord(tok) - 64
        elif fam == "lower":
            n = ord(tok) - 96
        elif fam == "lroman":
            n = _ROM.get(tok)
        elif fam == "circ":
            n = _CIRC.index(tok) + 1
        elif fam == "box":
            n = None
        else:
            n = int(tok)
        if fam == "roman" and rest[:1].islower() and tok.isascii():
            continue
        return fam, n, rest
    return None


def _one(b):
    return _rx26.sub(" ", (b.get("text") or "").replace("\n", " ")).strip()


def _ko(t):
    return sum(1 for c in t if "가" <= c <= "힣") >= max(1, len(t) // 4)


def title_like(rest, fam=None, strict=False):
    t = rest.strip()
    if not t or len(t) > (40 if strict else 56) or (strict and not _ko(t) and len(t.split()) > 8):
        return False
    if _TOCTAIL.search(t):
        return False
    body = t.rstrip(": ：")
    if (_END.search(body) and not (body.endswith(("요", "까")) and len(body) <= 8 and " " not in body[-3:])) or (_END_SOFT.search(body) and len(body) > 14):
        return False
    if _FIELD.search(t):
        return False
    if not _ko(t) and len(t.split()) > 10:
        return False
    return True


def _is_cell(b):
    return bool(b.get("in_cell"))


def _norm_face(b, body_sz):
    st = b.get("style") or {}
    return (round(st.get("size", body_sz) * 2) / 2, bool(st.get("bold")), (b.get("pinfo") or {}).get("align") == "CENTER")


def _key(b, fam):
    ls = b.get("list") or {}
    if fam and b.get("nkey") and (ls.get("explicit") or not ls):
        return (fam, b["nkey"][1], b["nkey"][0])
    return (fam, 0, None)


def _rank(key):
    return RANK.get(key[0])


def _cmp(a, b):
    if a[2] is not None and a[2] == b[2]:
        return a[1] - b[1]
    ra, rb = RANK.get(a[0]), RANK.get(b[0])
    if ra is None or rb is None:
        return None
    if a[0] == b[0]:
        return a[1] - b[1]
    return ra - rb


def _hc_list():
    from .structure import hconv
    return hconv(None, "numrolelist")


def run(blocks, cfg, walk, body_sz, body_bold):
    items = [b for b in walk(blocks) if b.get("t") in ("p", "table", "figure", "multi")]
    paras = [b for b in items if b.get("t") == "p" and not _is_cell(b)]
    if len([1 for b in paras if b.get("_authlv")]) >= 3:
        return 0
    idx = {id(b): k for k, b in enumerate(items)}
    is_h = lambda b: bool(b.get("role") == "heading" and b.get("level"))  # noqa: E731
    _first = next((b for b in paras if is_h(b)), None)
    for b in paras:
        _st = b.get("style") or {}
        if b is _first or not is_h(b) or b.get("_authlv") or b.get("is_title") or "\n" in (b.get("text") or "").strip() or \
                (_st.get("bold") and not body_bold) or _st.get("size", body_sz) >= body_sz + 0.9 or (b.get("pinfo") or {}).get("align") == "CENTER":
            continue
        one = _one(b)
        pr = parse(one)
        rest = (pr[2] if pr else one).strip()
        ko = _ko(rest)
        if len(rest) >= (22 if ko else 40) and (_rx27.search(rest) if ko else _rx28.search(rest) and len(rest.split()) >= 7):
            b["role"] = "paragraph"
            b.pop("level", None)
            tr.fire("s-dxsent", one)
    exist = [b for b in paras if is_h(b)]
    info = {}
    for b in paras:
        if (b.get("role", "paragraph") != "paragraph" and not is_h(b)) or b.get("_cover") or b.get("_mast") or b.get("_authlv") or b.get("_tocl"):
            continue
        one = _one(b)
        if not one or "\n" in (b.get("text") or "").strip():
            continue
        pr = parse(one)
        if pr:
            info[id(b)] = pr

    def has_content(b):
        k = idx[id(b)]
        pf = info[id(b)][0] if id(b) in info else None
        lenient = pf == "box" or _one(b).rstrip().endswith((":", "："))
        n = 0
        for x in items[k + 1:k + 10]:
            if x.get("t") != "p":
                return True
            if _is_cell(x):
                continue
            t = _one(x)
            if not t:
                continue
            xf = info[id(x)][0] if id(x) in info else None
            if xf is not None:
                if xf == pf or RANK.get(xf, 50) <= RANK.get(pf, 50):
                    return n > 0
                return n > 0 or lenient or RANK.get(pf, 50) <= 10 or title_like(info[id(x)][2])
            if is_h(x):
                return n > 0
            lm = (x.get("list") or {}).get("marker") or BULLET_LEAD.match(t)
            if lm and len(t) < 90:
                return n > 0 or lenient
            n += 1
            if len(t) >= 18 or n >= 2:
                return True
        return False

    def cue(b):
        st = b.get("style") or {}
        return (bool(st.get("bold")) and not body_bold) or st.get("size", body_sz) >= body_sz + 0.9 or (b.get("pinfo") or {}).get("align") == "CENTER"

    def cue2(b):
        st = b.get("style") or {}
        return (bool(st.get("bold")) and not body_bold) or st.get("size", body_sz) >= body_sz + 1.6 or (b.get("pinfo") or {}).get("align") == "CENTER"

    groups = collections.defaultdict(list)
    for b in paras:
        if id(b) in info and not b.get("_lp"):
            groups[_key(b, info[id(b)][0])].append(b)
    new = {}
    for key, bs in groups.items():
        fam = key[0]
        runs, cur, prev = [], [], None
        for b in bs:
            n = info[id(b)][1]
            if cur and n is not None and prev is not None and n <= prev:
                runs.append(cur); cur = []
            cur.append(b); prev = n
        if cur:
            runs.append(cur)
        accepted_any = any(is_h(b) for b in bs)
        deferred = []
        for r in runs:
            if _hc_list():
                from .headtree import _short_sublist_run
                segs = [[]]
                for b in r:
                    if is_h(b):
                        segs.append([])
                    else:
                        segs[-1].append(b)
                lst = set()
                for sg in segs:
                    if len(sg) >= 2 and _short_sublist_run([(b, None, None, idx[id(b)], None) for b in sg], items, {id(b) for b in sg}):
                        lst |= {id(b) for b in sg}
                        tr.fire("s-numrolelist", _one(sg[0]), n=len(sg))
                if lst:
                    r = [b for b in r if id(b) not in lst]
                    if not r:
                        continue
            good = []
            for b in r:
                rest = info[id(b)][2]
                if is_h(b):
                    good.append((b, True)); continue
                ok = title_like(rest, fam, strict=not cue(b))
                if ok and fam != "jo" and not cue2(b) and "list" in ((b.get("pinfo") or {}).get("style_name") or "").lower():
                    ok = False
                if ok and (b.get("list") or {}).get("explicit") and not cue(b):
                    ok = _prose_next(items, idx, b)
                good.append((b, ok and (True if fam == "jo" else (cue(b) or has_content(b)))))
            ng = sum(1 for _, o in good if o)
            if _DBG: print('RUN', key, [(_one(b)[:12], o) for b, o in good], file=__import__('sys').stderr)
            if len(r) >= 2 and ng >= 2 and ng >= 0.6 * len(r) and sum(1 for b, o in good if o and (is_h(b) or has_content(b))) >= 0.6 * ng:
                for b, o in good:
                    if o and not is_h(b):
                        new[id(b)] = (b, key)
                accepted_any = True
            elif len(r) == 1 and good[0][1] and not is_h(good[0][0]):
                deferred.append(good[0][0])
            elif len(r) >= 2 and any(is_h(b) for b in r):
                for b, o in good:
                    if o and not is_h(b):
                        new[id(b)] = (b, key)
        if accepted_any or len(deferred) >= 2:
            for b in deferred:
                if cue(b) or has_content(b):
                    new[id(b)] = (b, key)
    ctr = []
    nonempty = [b for b in paras if _one(b)]
    if len(nonempty) >= 8:
        first_body = next((k for k, b in enumerate(nonempty) if len(_one(b)) >= 40 and (b.get("pinfo") or {}).get("align") != "CENTER"), 0)
        for k, b in enumerate(nonempty):
            if k == 0 or (k < first_body - 1) or (k == first_body - 1 and first_body < 3) or b.get("role") != "paragraph" or id(b) in new or b.get("list") \
                    or b.get("_cover") or b.get("_mast") or id(b) in info:
                continue
            one = _one(b)
            if (b.get("pinfo") or {}).get("align") != "CENTER" or len(one) > 34 or _END.search(one) or _DATE.match(one) or _SIGN.search(one) or _FIELD.search(one) \
                    or _rx29.fullmatch(one) or "\n" in (b.get("text") or "").strip():
                continue
            nx = nonempty[k + 1] if k + 1 < len(nonempty) else None
            if nx is None or _is_cell(nx) or (((nx.get("pinfo") or {}).get("align") == "CENTER") and len(_one(nx)) < 40) or len(_one(nx)) < 12:
                continue
            ctr.append(b)
        if len(ctr) < 2 or len(ctr) > 0.45 * len(nonempty):
            ctr = []
    for b in ctr:
        new[id(b)] = (b, ("ctr", 0))
    if not new and not any(info.get(id(b)) for b in exist):
        return 0
    cand = [b for b in paras if id(b) in new or is_h(b)]
    title = exist[0] if exist and exist[0].get("level") == 1 and not any(e.get("level") == 1 for e in exist[1:]) and cand and cand[0] is exist[0] else None
    base = 2 if title is not None else 1
    stack = []
    lvl = {}
    face_lv = {}
    top_rank = min([r for r in (_rank(k) for k in ([v[1] for v in new.values()] + [_key(b, info[id(b)][0]) for b in exist if id(b) in info])) if r is not None], default=None)
    SUB = 15
    for b in cand:
        face = _norm_face(b, body_sz)
        if b is title:
            stack = [[("T", 0, None), 1, face, -1]]
            continue
        isnew = id(b) in new
        if isnew:
            key = new[id(b)][1]
        elif id(b) in info:
            key = _key(b, info[id(b)][0])
        else:
            key = ("L", 0, None)
        rk = _rank(key)
        if rk is None and key[0] == "ctr" and face in face_lv and not b.get("_authlv"):
            lv = face_lv[face]
            while stack and stack[-1][1] >= lv:
                stack.pop()
            stack.append([key, lv, face, idx[id(b)]])
            lvl[id(b)] = min(6, lv)
            continue
        if not isnew:
            cur = b["level"]
            if b.get("_authlv"):
                lv = cur
            else:
                lv = cur
                if rk is not None:
                    same = next((s for s in stack if s[0] == key), None)
                    if same is not None:
                        lv = same[1]
                    else:
                        par = None
                        for s in reversed(stack):
                            c_ = _cmp(s[0], key)
                            if c_ is not None and c_ < 0:
                                par = s
                                break
                            if s[0][0] == "L" and rk >= SUB and s[1] >= cur and not any(_rank(x[0]) is not None for x in stack[stack.index(s) + 1:]) \
                                    and any(x.get("t") != "p" or (_one(x) and not is_h(x) and not _is_cell(x)) for x in items[s[3] + 1:idx[id(b)]] if not (x.get("t") == "p" and _is_cell(x))):
                                par = s
                                break
                        if par is not None and cur <= par[1]:
                            lv = par[1] + 1
            while stack and stack[-1][1] >= lv:
                stack.pop()
            stack.append([key, lv, face, idx[id(b)]])
            lvl[id(b)] = min(6, lv)
            if rk is None:
                face_lv.setdefault(face, lv)
            continue
        same = None
        if key[0] == "ctr":
            same = next((s for s in stack if s[2] == face and s[0][0] != "T"), None)
        else:
            same = next((s for s in stack if s[0] == key), None)
        if same is not None:
            lv = same[1]
            while stack and stack[-1][1] > lv:
                stack.pop()
            if stack and stack[-1][1] == lv:
                stack.pop()
        else:
            while stack and _cmp(stack[-1][0], key) is not None and _cmp(stack[-1][0], key) > 0:
                stack.pop()
            if rk is not None and rk <= 10 and top_rank is not None and rk <= top_rank:
                while stack and stack[-1][0][0] != "T":
                    stack.pop()
            elif stack and stack[-1][0][0] == "ctr" and stack[-1][2] == face and rk is not None:
                stack.pop()
            lv = (stack[-1][1] + 1) if stack else base
        stack.append([key, lv, face, idx[id(b)]])
        lvl[id(b)] = min(6, lv)
        if rk is None:
            face_lv.setdefault(face, lv)
    n_new = 0
    for b in cand:
        if id(b) not in lvl:
            continue
        was = b.get("level") if is_h(b) else 0
        if was != lvl[id(b)]:
            if id(b) in new:
                b.pop("list", None)
                n_new += 1
            b["role"], b["level"] = "heading", lvl[id(b)]
            tr.fire("s-dxrecall", b.get("text", ""), before=was, after=lvl[id(b)])
    return n_new


def _prose_next(items, idx, b):
    k = idx[id(b)]
    for x in items[k + 1:k + 4]:
        if x.get("t") != "p":
            return True
        t = _one(x)
        if t:
            return len(t) >= 25 and not (x.get("list") or {}).get("marker")
    return False


def title_lead(blocks, cfg, walk, body_sz, body_bold):
    paras = [b for b in walk(blocks) if b.get("t") == "p" and not _is_cell(b)]
    heads = [b for b in paras if b.get("role") == "heading" and b.get("level")]
    if len(heads) < 2 or any(b.get("is_title") for b in heads):
        return 0
    if any(b.get("_authlv") for b in heads) and min(b["level"] for b in heads) > 1:
        return 0
    h1 = [b for b in heads if b["level"] == 1]
    if len(h1) < 2 or min(b["level"] for b in heads) != 1:
        return 0
    first_h = heads[0]
    items = [b for b in walk(blocks) if b.get("t") in ("p", "table", "figure", "multi")]
    cand = None
    for b in items:
        if b is first_h:
            return 0
        if b.get("t") != "p":
            continue
        if _is_cell(b) or not _one(b):
            continue
        cand = b
        break
    if cand is None or cand.get("role", "paragraph") != "paragraph" or cand.get("list") or cand.get("_cover") or cand.get("_mast"):
        return 0
    one = _one(cand)
    st = cand.get("style") or {}
    cue_ = (bool(st.get("bold")) and not body_bold) or st.get("size", body_sz) >= body_sz + 0.9 or (cand.get("pinfo") or {}).get("align") == "CENTER"
    if not cue_ or "\n" in (cand.get("text") or "").strip() or len(one) > 120 or len(one) < 2:
        return 0
    if _END.search(one) or (_DATE.match(one) and len(one) <= 30) or _SIGN.search(one) or _FIELD.search(one) or _TOCTAIL.search(one) or parse(one):
        return 0
    for b in heads:
        b["level"] = min(6, b["level"] + 1)
    cand["role"], cand["level"] = "heading", 1
    tr.fire("s-dxtitle", one[:60])
    return 1


def peer_runs(blocks, walk, minrun=3):
    items = [b for b in walk(blocks) if b.get("t") in ("p", "table", "figure", "multi") and not (b.get("t") == "p" and not _one(b) and not b.get("in_cell"))]
    is_h = lambda b: bool(b.get("t") == "p" and b.get("role") == "heading" and b.get("level") and not _is_cell(b))  # noqa: E731
    n, k = 0, 0
    while k < len(items):
        if not is_h(items[k]):
            k += 1
            continue
        j = k
        while j + 1 < len(items) and is_h(items[j + 1]) and items[j + 1]["level"] == items[k]["level"]:
            j += 1
        run = items[k:j + 1]
        if len(run) >= minrun and not any(b.get("_authlv") for b in run) and sum(1 for b in run if parse(_one(b))) >= 0.6 * len(run):
            for b in run:
                b["role"] = "paragraph"
                b.pop("level", None)
                tr.fire("s-dxpeers", b.get("text", ""))
                n += 1
        k = j + 1
    return n

from . import rsinfer as _rsinfer
_rsinfer.install_dxrecall(globals())
