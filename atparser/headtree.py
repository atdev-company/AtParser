"""Cleans up the heading tree of a whole document."""
import unicodedata
import collections
import difflib
import os
import re

from .trace import fire
from . import titlekin
import re as _re_hoist
_rx1 = _re_hoist.compile('(?i)^(?:toc|contents|목차|차례|inhalt|sommaire)[\\s_]*(?:20_)?(\\d)$')
_rx2 = _re_hoist.compile('(다|니다|요|함|임|됨)\\s*[.。]?\\s*$|[.。!?]\\s*$')
_rx3 = _re_hoist.compile('[.·…_\\-–\\s]{3,}\\s*\\d{0,4}\\s*$')
_rx4 = _re_hoist.compile('\\s+\\d{1,4}\\s*$')
_rx5 = _re_hoist.compile('\\W+')
_rx6 = _re_hoist.compile('[\\s.·…_\\-–]*\\d{1,4}\\s*$')
_rx7 = _re_hoist.compile('(?i)^(?:table of )?contents?$|^목\\s*차$|^차\\s*례$|^index$|^inhalt(?:sverzeichnis)?$|^sommaire$|^table des mati\\u00e8res$')
_rx8 = _re_hoist.compile('(?i)^([^\\W\\d_]{3,})[\\s.]+(?:\\d{1,3}|[ivxlc]{1,6})\\b')
_rx9 = _re_hoist.compile('^(\\d{1,2})-(\\d{1,2})\\s+(?=\\S)')
_rx10 = _re_hoist.compile('^(\\d{1,2})\\.(\\d{1,2})(?:\\.\\s*|\\s+)(?=[^\\W\\d_])')
_rx11 = _re_hoist.compile('^([^\\W\\d_]{3,15})\\s+(\\d{1,3}|[IVX]{1,4}|[A-Z])(?![\\w])\\s*(?:[:.\\-\\u2013\\u2014)]|\\s)')
_rx12 = _re_hoist.compile('[*_`\\\\]')
_rx13 = _re_hoist.compile('[^\\W\\d_]')
_rx14 = _re_hoist.compile('^[^:：\\s][^:：]{0,18}?\\s*[:：]\\s*\\S')
_rx15 = _re_hoist.compile('[:：;；,，]\\s*$')
_rx16 = _re_hoist.compile('(\\.{2,}|…)\\s*$')
_rx17 = _re_hoist.compile('\\s*(\\.{2,}|…)')
_rx18 = _re_hoist.compile('[:：\\[]')
_rx19 = _re_hoist.compile('\\w')
_rx20 = _re_hoist.compile('[.!?:;。]\\s*$')
_rx21 = _re_hoist.compile('[\\d\\W_]+')
_rx22 = _re_hoist.compile('(?:공\\s*고|공\\s*시|고\\s*시)\\s*제\\s*(?:20)?\\d')
_rx23 = _re_hoist.compile('(?:다|니다|요)\\s*\\.?$|[.:：]$')
_rx24 = _re_hoist.compile('\\d{2,4}\\s*[.년]\\s*\\d{1,2}\\s*[.월]\\s*\\d{1,2}\\s*[.일]?\\.?(?:\\s*\\(.\\))?')
_rx25 = _re_hoist.compile('^[<＜〈\\[【《]?\\s*(?:붙\\s*임|별\\s*첨|참\\s*고|첨\\s*부)')
_rx26 = _re_hoist.compile('^\\s*[\\[【〈<《「□■◆]')
_rx27 = _re_hoist.compile('[:：]')
_rx28 = _re_hoist.compile('^\\s*제\\s*목\\s*[:：]\\s*(.+)$', 16)
_rx29 = _re_hoist.compile('\\s+')
_rx30 = _re_hoist.compile('\\d')
_rx31 = _re_hoist.compile('^\\s*[(（\\[<〈]')
_rx32 = _re_hoist.compile('[\\d.!?:;。\\[\\]<>()「」]')
_rx33 = _re_hoist.compile('[《》〈〉＜＞【】]')
_rx34 = _re_hoist.compile('[\\d.!?:;。]')
_rx35 = _re_hoist.compile('(?i)^(?:목\\s*차|차\\s*례|contents|table of contents)$')
_rx36 = _re_hoist.compile('^\\s*[\\[<(【〈]?\\s*(붙\\s*임|별\\s*첨|별\\s*지|부\\s*록)\\s*\\d*')
_rx37 = _re_hoist.compile('^\\s*[<【〈]?\\s*(참\\s*고|첨\\s*부)\\s*(\\d{0,2})\\s*([>】〉]?)\\s*(.*)$')
_rx38 = _re_hoist.compile('^\\s*[<\\[(【〈]\\s*(참\\s*고|첨\\s*부)\\s*\\d{0,2}\\s*[>\\])】〉]\\s*$')
_rx39 = _re_hoist.compile('\\w+')
_rx40 = _re_hoist.compile('^[\\u2460-\\u2473\\u2776-\\u2793\\u2780-\\u2789\\u24eb-\\u24f4\\U000f0000-\\U000ffffd\\ue000-\\uf8ff]')
_rx41 = _re_hoist.compile('^(\\d{1,2}(?:[.)]\\s|\\s)|[□■◆◇○●▣❑❏]|\\d{1,2}\\.)')
_rx42 = _re_hoist.compile('[:：]\\s*$')
_rx43 = _re_hoist.compile('^\\s*\\d{1,2}[.)]\\s')
_rx44 = _re_hoist.compile('^\\s*[<〈\\[【《≪]')
_rx45 = _re_hoist.compile('[^\\W_]')
_rx46 = _re_hoist.compile('^\\s*[<(【〈（]\\s*(붙\\s*임|별\\s*첨|별\\s*지|부\\s*록|첨\\s*부)\\s*(?:\\d{1,2}(?![\\d\\w]))?\\s*[>)】〉）]\\s*[.:：]?\\s*')
_rx47 = _re_hoist.compile('^\\s*(?:(붙\\s*임|별\\s*첨|별\\s*지|부\\s*록|첨\\s*부)\\s*(?:\\d{1,2}(?![\\d\\w]))?\\s*[.:：]?\\s*)?')
_rx48 = _re_hoist.compile('^\\s*\\d+\\s*[.)]\\s*')
_rx49 = _re_hoist.compile('(다|니다|함|임|됨)\\s*[.。]?\\s*$|[.。]\\s*$')
_rx50 = _re_hoist.compile('[。!?:;]\\s*$')
_rx51 = _re_hoist.compile('[0-9\\u2460-\\u2473\\u2776-\\u2793\\u3260-\\u327f]+')
_rx52 = _re_hoist.compile('^.\\s*(?:[\\u2460-\\u2473\\u2776-\\u277f\\u2780-\\u2789\\u278a-\\u2793\\u3260-\\u327f]|\\(?\\d{1,2}[.)]|[가-하][.)]|[IVX]+[.)])')
_rx53 = _re_hoist.compile('^\\W*(contents|table of contents|목\\s*차|차\\s*례)\\W*$', 2)
_rx54 = _re_hoist.compile('^\\s*[\\u2460-\\u2473\\u2776-\\u2793\\u24eb-\\u24f4\\U000f02b1-\\U000f02c4]')
_rx55 = _re_hoist.compile('^\\s*[<＜〈【\\[《≪]')
_rx56 = _re_hoist.compile('[\\u2460-\\u2473\\u2776-\\u2793\\u24eb-\\u24f4\\U000f02b1-\\U000f02c4]')
_rx57 = _re_hoist.compile('^[^:：\\n]{1,16}?\\s[:：]\\s*\\S')
_rx58 = _re_hoist.compile('^[^:：\\s\\n]{1,16}[:：]\\s*\\S')
_rx59 = _re_hoist.compile('\\s[*※]\\s*')
_rx60 = _re_hoist.compile('\\s')
_rx61 = _re_hoist.compile('^[\\(\\[][^\\)\\]]{1,20}[\\)\\]]\\s*')
_rx62 = _re_hoist.compile('[\\(\\[（【][^\\)\\]）】]*[\\)\\]）】]')
_rx63 = _re_hoist.compile('[,，]\\s*\\S')
_rx64 = _re_hoist.compile('^[\\(（\\[][^\\)）\\]\\n]{1,24}[\\)）\\]]\\s*\\S{4,}')
_rx65 = _re_hoist.compile('(다|함|음|임|됨|님|있음|없음)[\\.\\)]?$')
_rx66 = _re_hoist.compile('\\n\\s*[\\u2460-\\u2473\\u2776-\\u2793]')
_rx67 = _re_hoist.compile('\\s*\\n\\s*')
_rx68 = _re_hoist.compile('^\\s*[□■◇◈▣◆▶▷]')
_rx69 = _re_hoist.compile('^\\s*[*※]')
_rx70 = _re_hoist.compile('^\\s*[-–·•○◦▪‧ㅇ]\\s')
_rx71 = _re_hoist.compile('[.\\)]?\\s*$')
_rx72 = _re_hoist.compile('(다|함|음|임|됨)[.)]?\\s*$')
_rx73 = _re_hoist.compile('^\\*(?!\\*)\\s*\\S')
_rx74 = _re_hoist.compile('^\\s*\\*\\s*')
_rx75 = _re_hoist.compile('^\\s*(\\d{1,2})([.)])\\s+\\S')
_rx76 = _re_hoist.compile('^\\s*\\d{1,2}[.)]\\s*')
_rx77 = _re_hoist.compile('^\\s*[*\\u203b]')
_rx78 = _re_hoist.compile('^\\s*(?:[-\\u2022]\\s*)?[\\uac00-\\ud7a3][.)]\\s')
_rx79 = _re_hoist.compile('\\S\\s+\\d{1,3}\\s*$')
_rx80 = _re_hoist.compile('[.!?\\u3002:;,)\\u2026]$|[\\ub2e4\\uc694\\ud568\\uc74c\\ub428]$')
_rx81 = _re_hoist.compile('^\\s*[\\d\\u2460-\\u2473\\u25a1\\u25cb\\u25cf\\u25a0\\u203b*\\-\\u00b7<\\[(]')
_rx82 = _re_hoist.compile('^\\s*[<＜〈《≪]')
_rx83 = _re_hoist.compile('^\\s*[\\[【]\\s*[0-9]')
_rx84 = _re_hoist.compile('^\\s*\\d{1,3}\\s*[.)]\\s+\\S')
_rx85 = _re_hoist.compile('^\\s*([A-Z])\\s*[.)]\\s+\\S')
_rx86 = _re_hoist.compile('^\\s*(?:PART|Part|SECTION|Section|CHAPTER|Chapter|BOOK|Book)\\s+(?:[IVXLC]{1,6}|[ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩ])(?![A-Za-z0-9])')
_rx87 = _re_hoist.compile('(?:section|part|chapter|annex|annexe|appendix|article|schedule|step|question|q|module|unit|lesson|week|day|figure|fig|table|exhibit|attachment|form|title|topic|case|example|phase|stage|item|clause|rule|book|volume|task|activity|session|rule|regulation)\\b', 2)
_rx88 = _re_hoist.compile('(?:[\\u2610\\u25a1\\u2612]\\s*)?(?:yes|no|n/a|unsure|not sure|male|female|true|false|don.?t know)\\b', 2)
_rx89 = _re_hoist.compile('(?:by|name|title|signature|signed|date|its|per|witness|address)\\s*:|_{3,}|\\.{5,}', 2)
_rx90 = _re_hoist.compile('toc\\s*\\d+|table of contents?\\s*\\d*', 2)
_rx91 = _re_hoist.compile("([^\\W\\d_][\\w'’&/\\-\\. ]{1,40}?):\\s+(\\S.{0,100})")
_rx92 = _re_hoist.compile('\\d+\\.')
_rx93 = _re_hoist.compile('\\d\\.\\d')
_rx94 = _re_hoist.compile('\\bpage\\s+\\d{1,4}(?:\\s+of\\s+\\d{1,4})?\\s*$', 2)
_rx95 = _re_hoist.compile('(?:귀\\s*하|귀\\s*중|배\\s*상|좌\\s*하|님\\s*께)\\s*[.:]?\\s*$|직인\\s*생략|\\((?:서\\s*명|인|날\\s*인|직\\s*인|signature|sign)\\)|^\\s*(?:\\d{4}|20\\s{0,3})\\s*[년.\\-/]\\s*(?:\\d{0,2}\\s*[월.\\-/])?\\s*(?:\\d{0,2}\\s*일?)?\\s*\\.?\\s*$', 2)
_rx96 = _re_hoist.compile('^\\s*(?:[가-하][.)]|\\d{1,2}\\)|\\(\\d{1,2}\\)|[가-하]\\))\\s*[^\\s:：]{1,6}(?:\\s[^\\s:：]{1,4}){0,3}\\s*[:：]\\s*\\S')
_rx97 = _re_hoist.compile('^(?!\\s*(?:\\d{1,3}[.)]|\\(\\d{1,3}\\)|[가-하][.)]|[A-Za-z][.)]|[IVXivx]{1,5}[.)]|제\\s*\\d))\\s*\\S.{0,28}?\\s*[:：]\\s*[_\\s/.\\-ㅡ]*$')
_rx98 = _re_hoist.compile('heading|title|제목|표제|개요|contents', 2)
_rx99 = _re_hoist.compile('\\s[:：]')
_rx100 = _re_hoist.compile('[:：]\\s*[_/.\\-ㅡ\\s]+$')
_rx101 = _re_hoist.compile('\\(\\s*[^()]{2,100}\\)')
_rx102 = _re_hoist.compile('([A-Z][A-Za-z]*(?: [A-Za-z]+){0,3}):\\s*(\\S.{0,200})')
_rx103 = _re_hoist.compile('[^\\W\\d_][^:]{2,99}?\\s*:\\s*\\d[^.!?]{3,40}')
_rx104 = _re_hoist.compile('[A-Z]{2,8}\\s?\\([A-Z]{2,6}\\)')
_rx105 = _re_hoist.compile('\\[[^\\[\\]]{1,60}\\]')
_rx106 = _re_hoist.compile('https?:|\\d\\s*:\\s*\\d|;')
_rx107 = _re_hoist.compile("([^\\W\\d_][^\\W\\d_.'’-]*(?:[ ()-]+[^\\W\\d_][^\\W\\d_.'’-]*){0,3}\\)?)\\s*[:：]\\s*(\\S.{0,300})")
_rx108 = _re_hoist.compile('please\\s+\\S+(?:\\s+\\S+){3,}', 2)

CANDIDATE_SCHEMA = 1
FAMILIES = [
    ("제N편", r"^제\s*(\d+)\s*편"), ("제N장", r"^제\s*(\d+)\s*장"), ("제N절", r"^제\s*(\d+)\s*절"),
    ("제N관", r"^제\s*(\d+)\s*관"), ("제N조", r"^제\s*(\d+)\s*조"),
    ("N.N.N", r"^(\d+)\.(\d+)\.(\d+)\.?\s"), ("N.N", r"^(\d+)\.(\d+)\.?\s"), ("N.", r"^(\d+)\.\s"),
    ("(N)", r"^\((\d+)\)"), ("N)", r"^(\d+)\)\s"), ("가.", r"^([가-하])\.\s"), ("(가)", r"^\(([가-하])\)"),
    ("A.", r"^([A-Z])\.\s"), ("R.", r"^([ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩ]+|[IVX]+)\s*\."), ("①", r"^([①-⑳])"),
    ("부표N", r"^(?:부표|별표|별첨|부록|Appendix|Annex)\s*(\d+)"),
]
_RX = [(k, re.compile(r)) for k, r in FAMILIES]
_FAM_HWP = [("가)", r"^([가-하])\)\s"), ("⑴", r"^([\u2474-\u2487])"), ("㉮", r"^([\u326e-\u327b])")]
_RX_HWP = [(k, re.compile(r)) for k, r in _FAM_HWP]
_HWPFAM = [False]
HANGUL = "가나다라마바사아자차카타파하"
ROMAN = {"Ⅰ": 1, "Ⅱ": 2, "Ⅲ": 3, "Ⅳ": 4, "Ⅴ": 5, "Ⅵ": 6, "Ⅶ": 7, "Ⅷ": 8, "Ⅸ": 9, "Ⅹ": 10,
         "I": 1, "II": 2, "III": 3, "IV": 4, "V": 5, "VI": 6, "VII": 7, "VIII": 8, "IX": 9, "X": 10}
TOC_STYLE = _rx1
SENT_END = _rx2


_PUANUM = [False]


def num_key(text, pua=False):
    s = " ".join((text or "").split())
    if pua and _PUANUM[0] and s and "\U000F02B1" <= s[0] <= "\U000F02BF":
        return "①", (ord(s[0]) - 0xF02B0,)
    for k, rx in (_RX + _RX_HWP if _HWPFAM[0] else _RX):
        m = rx.match(s)
        if not m:
            continue
        nums = []
        for g in m.groups():
            if g is None:
                continue
            if len(g) == 1 and "\u2474" <= g <= "\u2487":
                nums.append(ord(g) - 0x2474 + 1)
            elif len(g) == 1 and "\u326e" <= g <= "\u327b":
                nums.append(ord(g) - 0x326e + 1)
            elif len(g) == 1 and "①" <= g <= "⑳":
                nums.append(ord(g) - ord("①") + 1)
            elif g and all(unicodedata.decimal(ch, None) is not None for ch in g):
                nums.append(int("".join(str(unicodedata.decimal(ch)) for ch in g)))
            elif g in ROMAN:
                nums.append(ROMAN[g])
            elif len(g) == 1 and g in HANGUL:
                nums.append(HANGUL.index(g) + 1)
            elif len(g) == 1 and "①" <= g <= "⑳":
                nums.append(ord(g) - ord("①") + 1)
            elif len(g) == 1 and g.isalpha():
                nums.append(ord(g.upper()) - 64)
        return k, tuple(nums)
    return None, None


CONTAINER = {}
_SEQ, _SEQPOS = [], {}
_CONTAINER_KEEP = []


def _flat(blocks, out=None, box=0):
    if out is None:
        out = []
        CONTAINER.clear()
        del _CONTAINER_KEEP[:]
    for b in blocks:
        if b["t"] == "box":
            _CONTAINER_KEEP.append(b)
            _flat(b.get("kids", []), out, id(b))
        elif b["t"] == "p":
            _CONTAINER_KEEP.append(b)
            CONTAINER[id(b)] = box
            out.append(b)
    return out


def _seqflat(blocks):
    for b in blocks:
        if b["t"] == "box":
            _seqflat(b.get("kids", []))
        else:
            _SEQPOS[id(b)] = len(_SEQ)
            _SEQ.append(b)


def is_head(b):
    return b.get("role") == "heading" and b.get("level")


_NORM1 = _rx3
_NORM2 = _rx4
_NORM3 = _rx5


def norm(t):
    t = _NORM1.sub("", t or "")
    t = _NORM2.sub("", t)
    return _NORM3.sub("", t).lower()


LIMIT = [6]


def _set(b, lv, rule, **info):
    if lv and b.get("_parenp"):
        return
    before = b.get("level") if is_head(b) else 0
    if lv == before:
        return
    if lv:
        b["role"], b["level"] = "heading", lv
    else:
        b["role"] = "paragraph"
        b.pop("level", None)
    fire(rule, b.get("text", ""), before=before, after=lv, **info)


def _script(t):
    c = collections.Counter("arab" if "\u0600" <= ch <= "\u06ff" or "\ufb50" <= ch <= "\ufeff" else
                            "hang" if "\uac00" <= ch <= "\ud7a3" else "cjk" if "\u4e00" <= ch <= "\u9fff" else
                            "cyr" if "\u0400" <= ch <= "\u04ff" else "latn" for ch in t if ch.isalpha())
    return c.most_common(1)[0][0] if c else None


def rule_scriptmirror(heads, cfg=None, paras=None):
    cfg = cfg or {}
    if cfg.get("slides") or (cfg.get("_fmt") and cfg["_fmt"] not in FLOW_FMTS) or len(heads) < 8:
        return
    segs = []
    for h in heads:
        sc = _script(h.get("text") or "")
        if sc is None:
            continue
        if segs and segs[-1][0] == sc:
            segs[-1][1].append(h)
        else:
            segs.append((sc, [h]))
    if len(segs) < 2 or len({sc for sc, _ in segs}) != len(segs) or any(len(g) < 3 for _, g in segs):
        return
    r = segs[0][1]
    l0 = r[0]["level"]
    if any(h["level"] <= l0 for h in r[1:]):
        return
    lc = collections.Counter(h["level"] for h in r[1:]).most_common(1)[0][0]
    for sc, g in segs[1:]:
        if len({h["level"] for h in g}) != 1 or g[0]["level"] > l0:
            continue
        if not (0.7 <= (len(g) - 1) / max(1, len(r) - 1) <= 1.3):
            continue
        kids = g[1:]
        pos = {id(x): n for n, x in enumerate(paras or [])}
        n0 = pos.get(id(g[0]), -1)
        pv = next((x for x in reversed((paras or [])[:n0]) if (x.get("text") or "").strip()), None) if n0 > 0 else None
        st0, stp = g[0].get("style") or {}, (pv or {}).get("style") or {}
        if pv is not None and pv.get("t") == "p" and not is_head(pv) and not pv.get("list") and \
                _script(pv.get("text") or "") == sc and len((pv.get("text") or "").strip()) <= 100 and \
                stp.get("size") and abs(stp["size"] - (st0.get("size") or 0)) <= 0.3 and bool(stp.get("bold")) == bool(st0.get("bold")):
            _set(pv, l0, "s-scriptmirror", script=sc, why="title")
            kids = g
        for h in kids:
            _set(h, lc, "s-scriptmirror", script=sc)


def toc_entries(paras, cfg):
    ents = [(t, lv, None) for t, lv in (cfg.get("toc") or [])]
    for b in paras:
        m = TOC_STYLE.match(str((b.get("pinfo") or {}).get("style_name") or "").strip())
        if m:
            b["toc_line"] = True
            ents.append((b.get("text", ""), int(m.group(1)), b))
    return [(norm(t), lv, b) for t, lv, b in ents if norm(t)]


_TOC_NUMTAIL = _rx6


def rule_toc(paras, cfg):
    ents = toc_entries(paras, cfg)
    if len(ents) < 3:
        return
    body = [b for b in paras if not b.get("toc_line")]
    _ea0 = cfg.get("_fmt") == "epub" and _hcv2("epubtoc")
    _nb, match = {}, {}
    if _ea0:
        body = [b for b in body if not b.get("_tocl")]
        _en = {_TOC_NUMTAIL.sub("", t) for t, _, _ in ents} | {t for t, _, _ in ents}
        _nb = {id(b): norm(re.sub(r"^\s*\d+[.)]\s+", "", b.get("text", "")) if (b.get("list") and b["list"].get("ordered")) else b.get("text", "")) for b in body}
        _hit = [(not is_head(b)) and bool(_nb[id(b)]) and (_nb[id(b)] in _en or _TOC_NUMTAIL.sub("", _nb[id(b)]) in _en) for b in body]
        _skip, _i = set(), 0
        while _i < len(body):
            if _hit[_i]:
                _j = _i
                while _j < len(body) and _hit[_j]:
                    _j += 1
                if _j - _i >= 3:
                    _skip.update(id(body[_k]) for _k in range(_i, _j))
                _i = _j
            else:
                _i += 1
        body = [b for b in body if id(b) not in _skip] if _skip else body
        from .structure import hconv as _hc
        if _hc(cfg, "bookheads"):
            _toc = cfg.get("toc") or []
            _at = {b["_toc"]: b for b in reversed(body) if is_head(b) and (b.get("_toc") if b.get("_toc") is not None else len(_toc)) < len(_toc)}
            match = {id(b): (b, _toc[k][1]) for k, b in _at.items()}
            ents = [(norm(t), lv, None) for k, (t, lv) in enumerate(_toc) if k not in _at and norm(t)]
    keyed = [((_nb[id(b)] if id(b) in _nb else norm(b.get("text", ""))), b) for b in body]
    _bylen = {}
    for _n, (k, b) in enumerate(keyed):
        if k:
            _bylen.setdefault(len(k), []).append((_n, k, b))
    for t, lv, _ in ents:
        best, bb = 0.0, None
        _w = max(8, 0.5 * len(t))
        _lb = len(t)
        _Ls = [L for L in range(max(0, int(_lb - _w) - 1), int(_lb + _w) + 2) if not (L + _lb and 2.0 * min(L, _lb) / (L + _lb) < 0.9)]
        _cand = sorted((c for L in _Ls for c in _bylen.get(L, ())), key=lambda c: c[0])
        sm = difflib.SequenceMatcher(None, "", t)
        for _n, k, b in _cand:
            if id(b) in match or abs(len(k) - len(t)) > max(8, 0.5 * len(t)):
                continue
            if k == t:
                r = 1.0
            else:
                _la, _lb = len(k), len(t)
                if _la + _lb and 2.0 * min(_la, _lb) / (_la + _lb) < 0.9:
                    continue
                sm.set_seq1(k)
                if sm.real_quick_ratio() < 0.9 or sm.quick_ratio() < 0.9:
                    continue
                r = sm.ratio()
            if r > best or (_ea0 and r == best and bb is not None and is_head(b) and not is_head(bb)):
                best, bb = r, b
        if bb is not None and best >= 0.9:
            match[id(bb)] = (bb, lv)
    heads = [(b, lv) for b, lv in match.values() if is_head(b)]
    if not heads:
        return
    off = collections.Counter(b["level"] - lv for b, lv in heads).most_common(1)[0][0]
    _ea = cfg.get("_fmt") == "epub" and _hcv2("epubtoc")
    for b, lv in match.values():
        new = max(1, min(LIMIT[0], lv + off))
        if _ea and is_head(b) and b.get("outline"):
            continue
        if _ea and not is_head(b) and _hcv2("epubtoc2"):
            _bi = next((k for k, x in enumerate(body) if x is b), None)
            if _bi and _bi >= 1 and is_head(body[_bi - 1]) and body[_bi - 1].get("outline"):
                continue
        if is_head(b) or len(b.get("text", "")) <= 120 and not SENT_END.search(b.get("text", "")):
            _set(b, new, "s-toc", toc_level=lv)
    if cfg.get("toc_demote") and len(match) >= 0.8 * len(ents):
        top = max(lv for _, lv, _ in ents) + off
        for b in body:
            if is_head(b) and id(b) not in match and b["level"] <= top and num_key(b.get("text", ""))[0] is None:
                _set(b, 0, "s-toc", demote=True)


def rule_anchor(heads, cfg=None):
    if len(heads) < 3 or (cfg or {}).get("slides"):
        return
    t = heads[0]
    tsz = (t.get("style") or {}).get("size")
    if not tsz or t["level"] != 1:
        return
    rest = heads[1:]
    top = [b for b in rest if b["level"] == 1]
    small = [b for b in top if (b.get("style") or {}).get("size") and b["style"]["size"] < tsz - 0.4 and not b.get("outline")]
    if len(small) < 2 or len(small) < 0.5 * len(top):
        return
    for b in rest:
        sz = (b.get("style") or {}).get("size")
        if sz and sz < tsz - 0.4 and not b.get("outline"):
            _set(b, min(LIMIT[0], b["level"] + 1), "s-anchor", title=t.get("text", "")[:60])


_CONTENTS_RX = _rx7
_WORDNUM_RX = _rx8


def rule_titlelead(heads, cfg=None):
    cfg = cfg or {}
    from .structure import hconv as _hc0
    if cfg.get("slides") or (cfg.get("_fmt") and cfg["_fmt"] not in FLOW_FMTS) or len(heads) < (2 if _hc0(cfg, "tl1") and cfg.get("_fmt") in ("docx", "doc", "rtf") else 3):
        return
    t, rest = heads[0], heads[1:]
    if t.get("_firstsec"):
        f = lambda b: (round((b.get("style") or {}).get("size") or 0, 1), bool((b.get("style") or {}).get("bold")))  # noqa: E731
        nx = next((b for b in rest if f(b) == f(t)), None)
        if nx is not None:
            _set(t, nx["level"], "s-firstsec")
        return
    m = min(b["level"] for b in rest)
    if t["level"] <= m or m != 1:
        return
    tk, _ = num_key(t.get("text", ""))
    if tk and any(num_key(b.get("text", ""))[0] == tk for b in rest):
        return
    tsz = (t.get("style") or {}).get("size") or 0
    top = [(b.get("style") or {}).get("size") or 0 for b in rest if b["level"] == 1]
    from .structure import hconv as _hc3
    _nbig = sum(1 for x in top if x > tsz + 0.4)
    _minor = _hc3(cfg, "tlbig2") and cfg.get("_fmt") in ("odt", "docx") and 3 * _nbig <= len(top) and _src(t) in ('style', 'outline', 'attach') and tsz >= sorted(top)[len(top) // 2] - 0.4
    _one = _hc3(cfg, "tl1") and cfg.get("_fmt") in ("docx", "doc", "rtf") and 1 <= len(top) <= 2
    if _one:
        for _b in [x for x in rest if x["level"] == 1]:
            _k, _ = num_key(_b.get("text", ""))
            if _k and any(num_key(x.get("text", ""))[0] == _k and x["level"] > 1 for x in rest):
                return
    if tsz and top and tsz < max(top) - 0.4 and not _minor and not _one and not (_hc3(cfg, "tlbig") and cfg.get("_fmt") in ("odt", "docx")):
        return
    if len(top) < 3 and not _one:
        return
    ttxt = " ".join((t.get("text") or "").split())
    if _CONTENTS_RX.match(ttxt):
        return

    def _wk(x):
        m = _WORDNUM_RX.match(" ".join((x or "").split()))
        return m.group(1).lower() if m else None
    if _wk(ttxt) and any(_wk(b.get("text")) == _wk(ttxt) for b in rest):
        return
    if not (t.get("style") or {}).get("bold") and tsz and top and tsz <= min(top) + 0.4 and not t.get("outline"):
        return
    _set(t, 1, "s-titlelead", was=t["level"])
    for b in rest:
        _set(b, min(LIMIT[0], b["level"] + 1), "s-titlelead")


NN_RX = _rx9


def _nn_face(a, b):
    sa, sb = a.get("style") or {}, b.get("style") or {}
    if abs((sa.get("size") or 0) - (sb.get("size") or 0)) > 1.6 or bool(sa.get("bold")) != bool(sb.get("bold")):
        return False
    return not (sa.get("font") and sb.get("font") and sa["font"] != sb["font"])


DOT_RX = _rx10


def rule_dotfam(paras):
    rule_nnfam(paras, DOT_RX, "s-dotfam")


_HCV2 = []


def _hcv2(n):
    if not _HCV2:
        from .structure import hconv
        _HCV2.append(hconv)
        globals()['_hcv2'] = __import__("functools").partial(hconv, None)
    return _HCV2[0](None, n)


def _peer_of(a, c):
    ka, na = num_key(a.get("text", ""))
    kc, nc = num_key(c.get("text", ""))
    return bool(ka and ka == kc and na and nc and len(na) == len(nc) and na[:-1] == nc[:-1] and nc[-1] > na[-1])


_SERLBL = _rx11


def _ser_key(b):
    t = " ".join(_rx12.sub("", b.get("text") or "").split())
    m = _SERLBL.match(t)
    if not m:
        return None
    g = m.group(2)
    n = int(g) if g.isdigit() else ROMAN.get(g, ord(g) - 64 if len(g) == 1 else None)
    return (m.group(1).lower(), n) if n else None


def rule_sibx(heads, cfg=None):
    n = len(heads)
    keys = [_ser_key(b) for b in heads]
    done = set()
    i = 0
    while i < n:
        if keys[i] is None or i in done:
            i += 1
            continue
        w, last = keys[i]
        chain, j = [i], i + 1
        while j < n:
            if keys[j] and keys[j][0] == w and keys[j][1] == last + 1:
                chain.append(j)
                last += 1
                j += 1
                continue
            if heads[j]["level"] > min(heads[c]["level"] for c in chain):
                j += 1
                continue
            break
        if len(chain) >= 3:
            lv = collections.Counter(heads[c]["level"] for c in chain)
            mode = lv.most_common(1)[0][0]
            if len(lv) > 1 and lv[mode] >= 2:
                moves = []
                cs = set(chain)
                for c in chain:
                    old = heads[c]["level"]
                    if old == mode:
                        continue
                    delta = mode - old
                    kids = []
                    for q in range(c + 1, n):
                        if heads[q]["level"] <= old or q in cs:
                            break
                        kids.append(q)
                    moves.append((c, mode, "s-sibx"))
                    moves += [(q, max(1, min(LIMIT[0], heads[q]["level"] + delta)), "s-sibx") for q in kids]
                for q, l2, r in moves:
                    _set(heads[q], l2, r, key=w)
        done.update(chain)
        i = chain[-1] + 1 if len(chain) > 1 else i + 1


def rule_numpeer(heads, cfg=None):
    n = len(heads)
    info = [num_key(b.get("text", "")) for b in heads]
    for bi, b in enumerate(heads):
        k, nn = info[bi]
        if k not in ("N.", "N.N", "N.N.N") or not nn:
            continue
        lv = b["level"]
        p = q = None
        for j in range(bi - 1, -1, -1):
            if heads[j]["level"] < lv - 0 and info[j][0] == k and info[j][1] and len(info[j][1]) == len(nn) and info[j][1][:-1] == nn[:-1] and info[j][1][-1] == nn[-1] - 1:
                p = j
                break
            if heads[j]["level"] <= lv - 1 and not (info[j][0] == k):
                break
        for j in range(bi + 1, n):
            if info[j][0] == k and info[j][1] and len(info[j][1]) == len(nn) and info[j][1][:-1] == nn[:-1] and info[j][1][-1] == nn[-1] + 1:
                q = j
                break
            if heads[j]["level"] < lv and info[j][0] != k:
                break
        if os.environ.get('NPDBG'): print('NP', b.get('text'), lv, p, q)
        if p is None and q is None:
            continue
        L = heads[p]["level"] if p is not None else heads[q]["level"]
        if L < 2 or L >= lv or (p is not None and q is not None and heads[q]["level"] != L):
            continue
        ok = True
        for j in ([p] if p is not None else []) + ([q] if q is not None else []):
            _sa, _sb = b.get("style") or {}, heads[j].get("style") or {}
            if abs((_sa.get("size") or 0) - (_sb.get("size") or 0)) >= 0.3 or bool(_sa.get("bold")) != bool(_sb.get("bold")):
                ok = False
        if p is not None and any(heads[j]["level"] <= L for j in range(p + 1, bi)):
            ok = False
        if q is not None and any(heads[j]["level"] <= L for j in range(bi + 1, q)):
            ok = False
        if os.environ.get('NPDBG'): print('NP2', ok, [heads[j].get('style') for j in (p,bi,q) if j is not None])
        if not ok:
            continue
        delta = L - lv
        _set(b, L, "s-numpeer")
        for j in range(bi + 1, n):
            if heads[j]["level"] <= lv:
                break
            _set(heads[j], max(1, min(LIMIT[0], heads[j]["level"] + delta)), "s-numpeer")


def _dl_inlist(paras, n, b):
    from .structure import _FMT
    li = b.get("list") or {}
    if _FMT[0] != "doc" or not li.get("explicit") or not li.get("ordered") or li.get("level", 0) < 1 or not b.get("nkey") or b.get("outline"):
        return False
    for q in range(n - 1, -1, -1):
        c = paras[q]
        if is_head(c) and not (c.get("nkey") or (None,))[0] == b["nkey"][0]:
            return False
        lc = c.get("list") or {}
        if (c.get("nkey") or (None,))[0] == b["nkey"][0] and lc.get("explicit") and lc.get("level", 0) == li["level"] - 1:
            return True
    return False


def _FMTW():
    from .structure import _FMT
    return _FMT[0] in ("docx", "doc", "rtf", "odt", "hwp", "hwpx")


def rule_tocline(paras):
    for b in paras:
        if b.get("_tocl") and is_head(b):
            _set(b, 0, "s-tocline")


def rule_nnfam(paras, rx=None, rule="s-nnfam"):
    mem = []
    for n, b in enumerate(paras):
        t = " ".join((b.get("text") or "").split())
        m = (rx or NN_RX).match(t)
        if not m or not _rx13.search(t[m.end():]):
            continue
        if b.get("_tocnest"):
            continue
        if rx is not None and _HWPFAM[0] and _hcv2("dotfield") and _rx14.match(t[m.end():]):
            fire("s-dotfield", t[:60])
            continue
        if rx is not None and _hcv2("dldotlist") and _dl_inlist(paras, n, b):
            fire("r182-dldotlist", t[:60])
            continue
        if rx is not None:
            ex = dict(b.pop("list", None) or {}) if (b.get("list") or {}).get("explicit") else None
            ok = is_head(b) or _title_line(b, 80) and not _rx15.search(t)
            if ex is not None:
                b["list"] = ex
        else:
            ok = is_head(b) or _title_line(b, 80) and not (b.get("list") or {}).get("explicit")
        if not ok:
            continue
        mem.append((n, int(m.group(1)), int(m.group(2)), b))
    chains, cur = [], []
    for it in mem:
        if cur:
            _, a, c, b0 = cur[-1]
            ok = (it[1] == a and it[2] == c + 1) or (it[1] == a + 1 and it[2] == 1)
            if ok and rx is not None and _hcv2("nnbreak"):
                mids = [paras[q] for q in range(cur[-1][0] + 1, it[0])]
                if any(rx.match(" ".join((x.get("text") or "").split())) and not x.get("in_cell") for x in mids):
                    ok = False
            ok = ok and bool(CONTAINER.get(id(it[3]))) == bool(CONTAINER.get(id(b0))) and bool(it[3].get('in_cell')) == bool(b0.get('in_cell')) and _nn_face(it[3], b0)
            if ok:
                cur.append(it)
                continue
            chains.append(cur)
        cur = [it]
    chains.append(cur)
    for ch in chains:
        nh = sum(1 for it in ch if is_head(it[3]))
        if len(ch) < 3 and not (len(ch) >= 2 and nh >= 1):
            continue
        if ch[0][2] != 1 and ch[0][1] != 1 and nh == 0:
            pass
        first = ch[0][0]
        par = 0
        parb = None
        for q in range(first - 1, -1, -1):
            if is_head(paras[q]) and paras[q] not in [it[3] for it in ch]:
                par = paras[q]["level"]
                parb = paras[q]
                break
        lv = min(LIMIT[0], par + 1)
        from .structure import hconv as _hcn
        _nnpar = _hcn(None, "nnpar")
        if rx is not None and any(b.get("outline") and is_head(b) and b["level"] != lv for _, _, _, b in ch):
            continue
        for i, it in enumerate(ch):
            b = it[3]
            old = b["level"] if is_head(b) else 0
            end = ch[i + 1][0] if i + 1 < len(ch) else len(paras)
            sub = []
            for q in range(it[0] + 1, end):
                c = paras[q]
                if is_head(c):
                    if c["level"] < max(old, lv) and not (old == 0 and c["level"] < lv):
                        break
                    if old == 0 and par and c["level"] <= par and _nnpar:
                        break
                    if parb is not None and _hcn(None, "nnseries") and _FMTW() and c["level"] == par and num_key(c.get("text", ""))[0] == num_key(parb.get("text", ""))[0] is not None and _nn_face(c, parb):
                        break
                    if _hcn(None, "nnpeer") and parb is not None and _peer_of(parb, c):
                        break
                    sub.append(c)
            b["text"] = " ".join(b["text"].split())
            b.pop("list", None)
            _set(b, lv, rule, key="N-N")
            if sub:
                delta = lv + 1 - min(c["level"] for c in sub)
                if delta > 0:
                    for c in sub:
                        _set(c, min(LIMIT[0], c["level"] + delta), rule, why="subtree")


def rule_titlemerge(heads, paras, cfg=None):
    cfg = cfg or {}
    if cfg.get("slides") or (cfg.get("_fmt") and cfg["_fmt"] not in FLOW_FMTS) or len(heads) < 2:
        return
    a, b = heads[0], heads[1]
    pos = {id(x): n for n, x in enumerate(paras)}
    from .structure import hconv as _hc0
    if _hc0(cfg, "tmerge3") and a["level"] == 1 and pos.get(id(a), -1) >= 0 and pos[id(a)] + 1 < len(paras):
        nb = paras[pos[id(a)] + 1]
        if nb is not b and not is_head(nb) and nb.get("t") == "p" and not nb.get("list") and (nb.get("style") or {}).get("size"):
            b = nb
    if a["level"] != 1 or (is_head(b) and b["level"] != 1):
        return
    if pos.get(id(b), -9) - pos.get(id(a), 0) != 1:
        return
    if _SEQ and id(a) in _SEQPOS and id(b) in _SEQPOS and any(x["t"] != "p" for x in _SEQ[_SEQPOS[id(a)] + 1:_SEQPOS[id(b)]]):
        fire("s-titlemerge-gap", a.get("text", "")[:60])
        return
    if a.get("outline") or b.get("outline") or b.get("_nomerge") or b.get("_grp") or a.get("_alone"):
        return
    sa, sb = a.get("style") or {}, b.get("style") or {}
    if not sa.get("size") or abs(sa["size"] - sb.get("size", 0)) > 0.3 or bool(sa.get("bold")) != bool(sb.get("bold")):
        return
    if sa.get("font") and sb.get("font") and sa["font"] != sb["font"]:
        return
    ta, tb = (a.get("text") or "").strip(), (b.get("text") or "").strip()
    from .structure import hconv as _hc
    ell = _hc(cfg, "tmerge2") and (_rx16.search(ta) or _rx17.match(tb))
    if not ta or not tb or (SENT_END.search(ta.rstrip("!?")) and not ell) or len(ta) + len(tb) > 150 or _rx18.search(tb) or num_key(tb)[0] or num_key(ta)[0]:
        return
    from .structure import contents_title
    if contents_title(tb):
        return
    from .structure import ATTACH_RE, hconv
    if hconv(cfg, "mirrorhead"):
        from .structure import _script_flip
        if _script_flip(ta, tb):
            return
    if hconv(cfg, "r13guards") and (ATTACH_RE.match(ta) or ATTACH_RE.match(tb)):
        return
    if not is_head(b):
        sz = sa["size"]; others = [x.get("style", {}).get("size") or 0 for x in paras if x is not a and x is not b and x.get("t") == "p"]
        if not sa.get("bold") and not (others and sz > max(others) + 0.3):
            return
    from .structure import t2p_ok, org_line
    if _hc(cfg, "orgmast") and cfg.get("_fmt") == "odt" and t2p_ok(ta, tb) and org_line(ta, tb) and not is_head(b) and b.get("outline") is None and b.get("inh_outline") is None:
        _set(a, 0, "s-orgmast", title=tb[:60])
        _set(b, 1, "s-orgmast", title=ta[:60])
        return
    if _hc(cfg, "title2p") and cfg.get("_fmt") == "odt" and t2p_ok(ta, tb) and b.get("outline") is None and b.get("inh_outline") is None             and any(x.get("outline") == 1 or x.get("inh_outline") == 1 for x in paras):
        b["role"] = "paragraph"
        b.pop("level", None)
        b["_t2p"] = True
        fire("s-title2p", tb[:60])
        return
    if _hc(cfg, "hwpsub2") and cfg.get("_fmt") in ("hwp", "hwpx"):
        b["role"] = "paragraph"
        b.pop("level", None)
        b["_t2p"] = True
        fire("s-hwpsub2", tb[:60])
        return
    a["text"] = ta + " " + tb
    b["text"] = ""
    b["role"] = "paragraph"
    b.pop("level", None)
    fire("s-titlemerge", a["text"])


def rule_leadtitle(heads, paras, cfg=None):
    cfg = cfg or {}
    if cfg.get("slides") or (cfg.get("_fmt") and cfg["_fmt"] not in FLOW_FMTS) or len(heads) < 2:
        return
    t, rest = heads[0], heads[1:]
    if t["level"] < 2:
        return
    pos = {id(x): n for n, x in enumerate(paras)}
    pre = [x for x in paras[:pos.get(id(t), 0)] if _rx19.search(x.get("text") or "")]
    from .structure import hconv as _hcv
    if _hcv(cfg, "mastjoin"):
        pre = [x for x in pre if not x.get("masthead")]
    if pre:
        from .structure import hconv
        if not (hconv(cfg, "leadtitle3") and len(pre) <= 2 and not any(x["t"] != "p" or len((x.get("text") or "").split()) > 6
                                                                     or _rx20.search(x.get("text") or "") for x in pre)):
            return
    ttxt = " ".join((t.get("text") or "").split())
    if _CONTENTS_RX.match(ttxt) or num_key(ttxt)[0] or len(ttxt) > 150:
        return
    tl = t["level"]
    above = [b for b in rest if b["level"] < tl]
    if above:
        if True:
            n0 = pos.get(id(t), 0)
            if any(pos.get(id(b), 10 ** 6) - n0 <= 12 for b in above):
                return
            if not any(b["level"] == tl for b in rest):
                for b in rest:
                    if b["level"] > tl:
                        _set(b, max(2, b["level"] - (tl - 1)), "s-leadtitle")
            _set(t, 1, "s-leadtitle", was=tl)
            t["_lt"] = True
            return
        for b in rest:
            if b["level"] <= tl:
                _set(b, min(LIMIT[0], b["level"] + 1), "s-leadtitle")
        _set(t, 1, "s-leadtitle", was=tl)
        return
    same = any(b["level"] == tl for b in rest)
    if not same:
        for b in rest:
            _set(b, max(2, b["level"] - (tl - 1)), "s-leadtitle")
    _set(t, 1, "s-leadtitle", was=tl)


FLOW_FMTS = ("docx", "doc", "odt", "rtf", "hwp", "hwpx")


def rule_titleshift(heads, cfg=None, paras=None):
    cfg = cfg or {}
    if cfg.get("slides") or (cfg.get("_fmt") and cfg["_fmt"] not in FLOW_FMTS) or len(heads) < 2:
        return
    t = heads[0]
    if t["level"] != 1 or t.get("_lt"):
        return
    rest = heads[1:]
    first = next((i for i, b in enumerate(rest) if b["level"] == 1), None)
    if first is None:
        return
    top = [b for b in rest if b["level"] == 1]
    tk, _ = num_key(t.get("text", ""))
    if tk and any(num_key(b.get("text", ""))[0] == tk for b in top):
        return
    from .structure import hconv as _hc1
    if _hc1(cfg, "onetitle") and _parallel_part(t, top):
        return
    if t.get("_firstsec"):
        return
    tsz = (t.get("style") or {}).get("size")
    szs = [(b.get("style") or {}).get("size") for b in top]
    larger = bool(tsz) and all(z and z < tsz - 0.4 for z in szs)
    has_kids = any(b["level"] >= 2 for b in rest[:first])
    lead = False
    import os as _os
    from .structure import hconv
    if paras is not None and hconv(cfg, "tslead"):
        pos = {id(x): n for n, x in enumerate(paras)}
        n0 = pos.get(id(t), 0)
        lead = not any(_rx19.search(x.get("text") or "") and not is_head(x) and not x.get("list") and
                       not (hconv(cfg, "r15chrome") and x.get("role") in ("header", "footer", "page_header", "page_footer")) and
                       not (x.get("fhdr") and hconv(cfg, "fhdr")) for x in paras[:n0])
        if lead and tsz and any(z and z > tsz + 0.4 for z in szs):
            lead = False
        if lead and hconv(cfg, "r13guards"):
            ts = t.get("style") or {}
            if _rx21.fullmatch(t.get("text", "").strip()):
                lead = False
    if not (larger or has_kids or lead) and hconv(cfg, "r152Atsodt") and cfg.get("_fmt") == "odt" and \
            rest[0]["level"] == 1 and first == 0 and len(rest) > 1 and rest[1]["level"] >= 2 and tsz and \
            (rest[0].get("style") or {}).get("size", 0) > tsz + 0.4 and _src(rest[0]) in ("style", "outline", "attach"):
        fire("s-tsodt", rest[0].get("text", ""), title=t.get("text", "")[:40])
        lead = True
    if not (larger or has_kids or lead):
        return
    def _face(b):
        st = b.get("style") or {}
        return (round(st.get("size") or 0, 1), bool(st.get("bold")), _src(b))
    peers = {_face(b) for b in rest[:first] if b["level"] == 2 and (b.get("style") or {}).get("size")} \
        if hconv(cfg, "tspeer") else set()
    on, hold = False, None
    _ts2 = hconv(cfg, "tsface2") and cfg.get("_fmt") in ("odt", "docx") and bool(tsz)
    _tb = bool((t.get("style") or {}).get("bold"))
    _faceon = False
    def _fcs(x):
        xs = x.get("style") or {}
        return bool(xs.get("size")) and (xs["size"] > tsz + 0.4 or (abs(xs["size"] - tsz) <= 0.4 and bool(xs.get("bold")) == _tb and
                                                                    bool(xs.get("underline")) == bool((t.get("style") or {}).get("underline"))))
    if _ts2:
        _nface = sum(1 for b in top if _src(b) in ("style", "outline", "attach") and _fcs(b))
        _fs = rest[first].get("style") or {}
        _big = any(_src(b) in ("style", "outline", "attach") and (b.get("style") or {}).get("size", 0) > tsz + 0.4 for b in top)
        if not _big and _nface >= 1 and _fcs(rest[first]) and abs((_fs.get("size") or 0) - tsz) <= 0.4:
            if hconv(cfg, "tsface3") and (any(_src(b) in ("style", "outline", "attach") and 0 < (b.get("style") or {}).get("size", 0) < tsz - 0.4 for b in top) and not any(sum(1 for x in heads if norm(x.get("text", "")) == norm(b.get("text", ""))) >= 3 for b in top[1:])):
                fire("s-tsskip", rest[first].get("text", ""), title=t.get("text", "")[:30], tface=(tsz, _tb, _src(t), t.get("outline")), first=(_fs.get("size"), bool(_fs.get("bold")), _src(rest[first]), rest[first].get("outline")), sizes=sorted({(b.get("style") or {}).get("size") for b in top if (b.get("style") or {}).get("size")}), n1=len(top), nrest=len(rest))
            else:
                _ts2 = False
    for bi_, b in enumerate(rest):
        if _ts2 and not _faceon and b["level"] == 1 and _src(b) in ("style", "outline", "attach") and (b.get("style") or {}).get("size") and bi_ >= first:
            _bs = b.get("style") or {}
            if _fcs(b):
                _faceon = True
                fire("s-tsface2", b.get("text", ""), ol=(t.get("outline"), b.get("outline"), rest[first].get("outline")), title=t.get("text", "")[:40], tface=(tsz, _tb, _src(t)), bface=(_bs["size"], bool(_bs.get("bold")), _src(b)), first=rest[first].get("text", "")[:30], n1=len(top))
        if _faceon:
            continue
        if b["level"] == 1:
            on, hold = True, None
        elif on and hold is not None and b["level"] > hold:
            continue
        elif on and b["level"] >= 2 and _face(b) in peers:
            hold = b["level"]
            b["_tspeer"] = True
            fire("s-tspeer", b.get("text", ""))
            continue
        else:
            hold = None
        if on:
            _set(b, min(LIMIT[0], b["level"] + 1), "s-titleshift", title=t.get("text", "")[:60])


_PRX = r"(?i)\s*([^\W\d_]{3,12})\.?\s+(?:\d+|[IVXLC]+|[A-Z])\b"


def _parallel_part(t, top):
    pw = re.match(_PRX, t.get("text", ""))
    return bool(pw) and any((lambda m: m and m.group(1).lower() == pw.group(1).lower())(re.match(_PRX, x.get("text", ""))) for x in top)


def rule_onetitle(heads, cfg=None):
    cfg = cfg or {}
    if cfg.get("slides") or cfg.get("_fmt") not in ("odt", "docx") or len(heads) < 2:
        return
    t = heads[0]
    if t["level"] != 1:
        return
    top = [b for b in heads[1:] if b["level"] == 1]
    if not top:
        return
    first = next(i for i, b in enumerate(heads[1:]) if b["level"] == 1)
    tsz = (t.get("style") or {}).get("size")
    larger = bool(tsz) and all((b.get("style") or {}).get("size") and b["style"]["size"] < tsz - 0.4 for b in top)
    if not (larger or any(b["level"] >= 2 for b in heads[1:1 + first])):
        return
    tk, _ = num_key(t.get("text", ""))
    if tk and any(num_key(b.get("text", ""))[0] == tk for b in top):
        return
    if _parallel_part(t, top):
        return
    if any(_rx5.sub(" ", b.get("text", "")).strip().lower() == _rx5.sub(" ", t.get("text", "")).strip().lower() for b in top):
        return
    if cfg.get("_fmt") == "odt" and t.get("outline") is None and t.get("inh_outline") is None and \
            not any(b.get("outline") == 1 or b.get("inh_outline") == 1 for b in heads):
        return
    on = False
    for b in heads[1:]:
        if b["level"] == 1:
            on = True
        if on:
            _set(b, min(LIMIT[0], b["level"] + 1), "s-onetitle", title=t.get("text", "")[:40])


def rule_hwponetitle(heads, cfg=None):
    cfg = cfg or {}
    if cfg.get("slides") or len(heads) < 3:
        return
    t = heads[0]
    if t["level"] != 1 or num_key(t.get("text", ""))[0]:
        return
    top = [b for b in heads[1:] if b["level"] == 1]
    if len(top) < 2:
        return
    fams = {}
    for b in top:
        k = num_key(b.get("text", ""))[0]
        if k:
            fams[k] = fams.get(k, 0) + 1
    if not fams or max(fams.values()) < 2 or max(fams.values()) * 3 < len(top) * 2:
        return
    if _parallel_part(t, top):
        return
    tn = _rx5.sub(" ", t.get("text", "")).strip().lower()
    if any(_rx5.sub(" ", b.get("text", "")).strip().lower() == tn for b in top):
        return
    on = False
    for b in heads[1:]:
        if b["level"] == 1:
            on = True
        if on:
            _set(b, min(LIMIT[0], b["level"] + 1), "s-hwponetitle", title=t.get("text", "")[:40])


_NOTICE_NO = _rx22


def rule_noticetitle(paras):
    from .structure import BULLET_RE
    for i, b in enumerate(paras[:8]):
        t = (b.get("text") or "").strip()
        if len(t) > 70 or not _NOTICE_NO.search(t) or (is_head(b) and (b.get("outline") is not None or num_key(t)[0])):
            continue
        rest = [x for x in paras[i + 1:i + 6] if (x.get("text") or "").strip()]
        if not rest:
            return
        p = rest[0]
        pt = (p.get("text") or "").strip()
        if len(pt) > 80 or _rx23.search(pt) or "함에 있어" in pt or "\n" in pt \
                or num_key(pt)[0] or BULLET_RE.match(pt) or _rx24.fullmatch(pt):
            return
        if is_head(p) and (p.get("outline") is not None or p.get("inh_outline") is not None):
            return
        was_h1 = is_head(p) and p.get("level") == 1
        if is_head(b):
            _set(b, 0, "s-noticetitle")
            b["_parenp"] = True
        _set(p, 1, "s-noticetitle")
        if was_h1:
            return
        if len(rest) > 1:
            q = rest[1]
            qt = (q.get("text") or "").strip()
            if is_head(q) and q.get("level") == 1 and q.get("outline") is None and q.get("inh_outline") is None \
                    and not num_key(qt)[0] and not BULLET_RE.match(qt):
                _set(q, 0, "s-noticetitle")
        return


def rule_hwpprecover(heads, cfg=None, paras=None):
    cfg = cfg or {}
    if cfg.get("slides") or len(heads) < 2:
        return
    seg = heads[:6]
    m = min(b["level"] for b in seg)
    j = next(i for i, b in enumerate(seg) if b["level"] == m)
    pos = {id(b): n for n, b in enumerate(paras or [])}
    if j > 3 or (paras and pos.get(id(heads[j]), 99) > 12):
        return
    from .structure import BULLET_RE, hconv as _hct
    for b in heads[:j]:
        t = (b.get("text") or "").strip()
        if b.get("outline") is not None or b.get("inh_outline") is not None:
            continue
        if num_key(t)[0] or BULLET_RE.match(t) or _rx25.match(t) or b.get("_tabtitle") and _hct(None, "titlebox"):
            continue
        _set(b, 0, "s-hwpprecover")
        b["_parenp"] = True
    live = [b for b in heads if is_head(b)]
    if not live or live[0]["level"] <= 1:
        return
    f = live[0]
    end = next((i for i, b in enumerate(live[1:], 1) if b["level"] < f["level"]), len(live))
    if any(b["level"] == f["level"] for b in live[1:end]) or end < 2:
        return
    d = f["level"] - 1
    for b in live[:end]:
        _set(b, max(1, b["level"] - d), "s-hwpprecover", lift=d)


def rule_hwpchain(heads, cfg=None):
    cfg = cfg or {}
    if cfg.get("slides") or len(heads) < 3:
        return
    keys = [num_key(b.get("text", "")) for b in heads]
    n = len(heads)
    i = 0
    done = set()
    while i < n:
        k, nums = keys[i]
        if not k or not nums or i in done:
            i += 1
            continue
        chain = [i]
        j = i + 1
        while j < n:
            kj, nj = keys[j]
            if kj == k and nj and nj[:-1] == keys[chain[-1]][1][:-1] and nj[-1] == keys[chain[-1]][1][-1] + 1:
                chain.append(j)
                j += 1
                continue
            if kj == k:
                break
            if heads[j]["level"] > min(heads[chain[-1]]["level"], 6):
                j += 1
                continue
            break
        done.update(chain)
        if len(chain) >= 2 and not any(heads[c].get("outline") is not None for c in chain):
            lv = collections.Counter(heads[c]["level"] for c in chain)
            if len(lv) > 1:
                top = max(lv.values())
                target = min(l for l, c in lv.items() if c == top)
                moves = []
                for pos, c in enumerate(chain):
                    d = target - heads[c]["level"]
                    if not d:
                        continue
                    end = chain[pos + 1] if pos + 1 < len(chain) else n
                    sub = [x for x in range(c + 1, end) if heads[x]["level"] > heads[c]["level"]]
                    run = []
                    for x in range(c + 1, end):
                        if heads[x]["level"] > heads[c]["level"]:
                            run.append(x)
                        else:
                            break
                    moves.append((c, d, run))
                for c, d, run in moves:
                    _set(heads[c], max(1, min(LIMIT[0], heads[c]["level"] + d)), "s-hwpchain", key=k)
                    for x in run:
                        _set(heads[x], max(1, min(LIMIT[0], heads[x]["level"] + d)), "s-hwpchain", key=k, sub=True)
        i = max(i + 1, chain[-1] + 1) if len(chain) > 1 else i + 1


def rule_front(heads, cfg=None):
    cfg = cfg or {}
    if cfg.get("slides") or (cfg.get("_fmt") and cfg["_fmt"] not in FLOW_FMTS) or len(heads) < 4:
        return
    t = heads[0]
    if t["level"] != 1 or any(b["level"] == 1 for b in heads[1:]):
        return
    from .structure import hconv
    allb = cfg.get("_all_blocks") or []
    pos = {id(b): n for n, b in enumerate(allb)}
    if id(t) not in pos:
        return
    hid = {id(b) for b in heads}

    def has_body(h, nxt):
        i = pos.get(id(h))
        j = pos.get(id(nxt), len(allb)) if nxt is not None else len(allb)
        if i is None:
            return True
        for x in allb[i + 1:j]:
            if id(x) in hid or x.get("_t2p"):
                continue
            if x.get("t") != "p" or _rx19.search(x.get("text") or ""):
                return True
        return False
    tn = norm(t.get("text", ""))
    front = []
    for k in range(1, len(heads)):
        h = heads[k]
        nxt = heads[k + 1] if k + 1 < len(heads) else None
        txt = h.get("text", "")
        if num_key(txt)[0] or len(txt.split()) > 10:
            break
        if _rx26.match(txt):
            break
        if norm(txt) == tn and k <= 3 and hconv(cfg, "front_dup"):
            front.append(h)
            continue
        if has_body(h, nxt) or has_body(heads[k - 1], h):
            if front and front[-1] is heads[k - 1] and hconv(cfg, "hwpfront2") and cfg.get("_fmt") in ("hwp", "hwpx") and not has_body(heads[k - 1], h) \
                    and not _rx27.search(txt) and len(txt) <= 60 and nxt is not None and num_key(nxt.get("text", ""))[0] and len(heads) - k - 1 >= 3:
                fa, fb = heads[k - 1].get("style") or {}, h.get("style") or {}
                if fa.get("size") and abs(fa["size"] - fb.get("size", 0)) <= 0.3 and bool(fa.get("bold")) == bool(fb.get("bold")):
                    h["_front2"] = True
                    front.append(h)
                    continue
            break
        front.append(h)
    if front and norm(front[-1].get("text", "")) != tn:
        stop = next((h for h in heads[1:] if all(h is not f for f in front)), None)
        if stop is not None and hconv(cfg, "frontol") and stop.get("outline") and all(f.get("outline") for f in front) and                 all(a["outline"] < b2["outline"] for a, b2 in zip(front, front[1:] + [stop])):
            front.clear()
        elif stop is not None and stop["level"] > front[-1]["level"] and not front[-1].get("_front2"):
            front.pop()
    rest = [b for b in heads[1:] if all(b is not f for f in front)]
    if not front or len(rest) < 3:
        return
    for f in front:
        _set(f, 0, "s-front")
    ml = min(b["level"] for b in rest)
    if ml > 2:
        for b in rest:
            _set(b, max(2, b["level"] - (ml - 2)), "s-front", pull=True)


def rule_tiergap(heads, cfg=None):
    cfg = cfg or {}
    if cfg.get("slides") or (cfg.get("_fmt") and cfg["_fmt"] not in FLOW_FMTS) or len(heads) < 4:
        return
    if heads[0]["level"] != 1:
        return
    from .structure import hconv as _hc_tg
    top2 = 2
    if cfg.get("_fmt") == "odt" and _hc_tg(cfg, "tgodt") and heads[0].get("outline") is None and heads[0].get("inh_outline") is None and \
            not any(b.get("outline") == 1 or b.get("inh_outline") == 1 for b in heads):
        top2 = 3
    lv = [b["level"] for b in heads]
    cnt = collections.Counter(l for l in lv if l >= 2)
    if not cnt:
        return
    M = min(l for l, c in cnt.items() if c == max(cnt.values()))
    if M < 4 or cnt[M] < 3:
        return
    f = next(i for i, l in enumerate(lv) if l >= M)
    if any(l < M for l in lv[f:]) or not any(2 <= l < M for l in lv[:f]):
        return
    if any(lv[k + 1] < lv[k] for k in range(f - 1)):
        return
    if any(b.get("_peerfix") for b in heads[:f]) and (cfg.get("_fmt") != "odt"):
        return
    if sum(1 for l in lv[:f] if l == M - 1) < 2:
        return
    if top2 == 3 and 2 not in lv[1:f]:
        top2 = 2
    for b in heads[f:]:
        _set(b, max(top2, b["level"] - (M - top2)), "s-tiergap", was=b["level"])


_FIELDTITLE = _rx28


def rule_fieldtitle(paras, cfg=None):
    cfg = cfg or {}
    if cfg.get("slides") or cfg.get("_fmt") not in ("hwp", "hwpx"):
        return
    hits = [n for n, b in enumerate(paras[:60]) if _FIELDTITLE.match(b.get("text", "") or "")]
    if len(hits) != 1 or hits[0] >= 15:
        return
    n = hits[0]
    t = paras[n]
    body = _FIELDTITLE.match(t["text"]).group(1)
    if len(_rx13.findall(body)) < 8:
        return
    before = [b for b in paras[:n] if is_head(b)]
    if any(b["level"] >= 2 for b in before):
        return
    if is_head(t) and t["level"] == 1:
        return
    for b in before:
        tb = _rx29.sub("", b.get("text", ""))
        if len(tb) > 12 or _rx30.search(tb):
            return
    for b in before:
        _set(b, 0, "s-fieldtitle", title=t.get("text", "")[:60])
    lines = [x for x in t["text"].split("\n") if x.strip()]
    tail = None
    if len(lines) >= 2 and _rx31.match(lines[-1]):
        k = next((i for i in range(1, len(lines)) if _rx31.match(lines[i])), None)
        tail = "\n".join(lines[k:])
        lines = lines[:k]
    t["text"] = " ".join(" ".join(lines).split())
    _set(t, 1, "s-fieldtitle")
    if tail:
        def _ins(bl):
            for i, x in enumerate(bl):
                if x is t:
                    nb = {k: v for k, v in t.items() if k not in ("role", "level", "text", "outline")}
                    nb.update(t=t["t"], role="paragraph", text=tail)
                    bl.insert(i + 1, nb)
                    return True
                if x.get("t") == "box" and _ins(x.get("kids", [])):
                    return True
            return False
        _ins(cfg.get("_blocks") or [])


def rule_masthead(paras, heads, cfg=None):
    cfg = cfg or {}
    if cfg.get("slides") or (cfg.get("_fmt") and cfg["_fmt"] not in FLOW_FMTS) or len(heads) < 2:
        return
    a, b = heads[0], heads[1]
    from .structure import hconv
    if a.get("_decltitle"):
        return
    if a.get("_formtitle"):
        return
    from .structure import _own_text_sibling, _r7
    if _r7("mastown") and (num_key(b.get("text") or "")[0] or _SEQ and _own_text_sibling(a, b, _SEQ)):
        return
    m2 = hconv(cfg, "mast2")
    if m2 and a["level"] <= 2 and b["level"] <= 2 and not (a["level"] == 1 and b["level"] == 1):
        ta, tb = _rx29.sub("", a.get("text", "")), _rx29.sub("", b.get("text", ""))
        pos = {id(x): n for n, x in enumerate(x for x in paras if not (x.get("_grp") and hconv(cfg, "hwpgrp")))}
        if ta and len(ta) <= 12 and not _rx32.search(ta) and not (hconv(cfg, "brktab") and _rx33.search(ta)) and len(tb) >= max(10, 2.5 * len(ta)) \
                and pos.get(id(b), 10 ** 6) - pos.get(id(a), 0) <= 40 and not a.get("outline") and \
                not (a["level"] == 2 and b["level"] == 2) and not (b["level"] == 2 and any(x["level"] == 1 for x in heads[2:])) and \
                not (cfg.get("_fmt") in FLOW_FMTS and hconv(cfg, "mastlarge") and len(ta) > 8 and (a.get("style") or {}).get("size", 0) >= 1.25 * ((b.get("style") or {}).get("size", 0) or 99)):
            _set(a, 0, "s-masthead3", title=b.get("text", "")[:60])
            if b["level"] == 2:
                _set(b, 1, "s-masthead3", up=1)
        return
    if a["level"] != 1 or b["level"] != 1:
        return
    ta, tb = _rx29.sub("", a.get("text", "")), _rx29.sub("", b.get("text", ""))
    if not ta or len(ta) > 8 or _rx34.search(ta) or len(tb) < max(10, 2.5 * len(ta)):
        return
    pos = {id(x): n for n, x in enumerate(paras)}
    if hconv(cfg, "hwpgrp"):
        pos = {id(x): n for n, x in enumerate(x for x in paras if not x.get("_grp"))}
    if pos.get(id(b), 10 ** 6) - pos.get(id(a), 0) > 12:
        return
    from .structure import t2p_ok, org_line
    if hconv(cfg, "title2p") and not (hconv(cfg, "orgmast") and org_line(a.get("text"), b.get("text"))) and cfg.get("_fmt") == "odt" and t2p_ok(a.get("text"), b.get("text")) and pos.get(id(b), 10 ** 6) - pos.get(id(a), 0) == 1 and b.get("outline") is None             and b.get("inh_outline") is None and (a.get("style") or {}).get("size") and             abs((a.get("style") or {}).get("size", 0) - (b.get("style") or {}).get("size", 0)) <= 0.3 and             bool((a.get("style") or {}).get("bold")) == bool((b.get("style") or {}).get("bold")):
        return
    if hconv(cfg, "hwpmastsz") and cfg.get("_fmt") in ("hwp", "hwpx"):
        _sa, _sb = (a.get("style") or {}).get("size"), (b.get("style") or {}).get("size")
        if _sa and _sb and _sa >= 2.0 * _sb:
            return
    _set(a, 0, "s-masthead2", title=b.get("text", "")[:60])


_TOCTITLE = _rx35


_ATT_SS = _rx36
_ATT_SS2 = _rx37


_ATT_BARE = [False]
_ATT_BARE_RE = _rx38


def _att_any(t, wide):
    if _ATT_SS.match(t):
        return True
    if not wide:
        return False
    if _ATT_BARE[0] and _ATT_BARE_RE.match(t):
        return True
    m = _ATT_SS2.match(t)
    return bool(m and m.group(4) and m.group(4)[0] not in ":：-~)]>】〉" and not m.group(4)[0].isdigit())


def _szsib_ok(heads, bi, b, top, sz):
    if b["level"] != top["level"] or sz(b) <= 0:
        return False
    if b.get("outline") is not None and b.get("outline") == top.get("outline"):
        return False
    ti = heads.index(top)
    if not any(h["level"] > b["level"] and 0 < sz(h) < sz(b) - 0.4 for h in heads[ti + 1:bi]):
        return False
    bold = bool((b.get("style") or {}).get("bold"))
    return any(h["level"] == b["level"] and h.get("outline") is None and abs(sz(h) - sz(b)) <= 0.4 and
               bool((h.get("style") or {}).get("bold")) == bold for h in heads[:ti] if sz(h) > 0)


def rule_sizestack(heads, cfg=None):
    cfg = cfg or {}
    if cfg.get("slides") or (cfg.get("_fmt") and cfg["_fmt"] not in FLOW_FMTS):
        return
    gap = any(b.get("outline") for b in heads)

    def sz(b):
        return b.get("_famsz") or (b.get("style") or {}).get("size") or 0
    import os
    gapmode = os.environ.get("ATPARSER_SIZESTACK_GAP", "hybrid")
    from .structure import hconv as _hcs
    olsame = _hcs(cfg, "olsame")
    _szsib = _hcs(cfg, "szsib")
    szcnt = collections.Counter((b["outline"], round(sz(b), 1)) for b in heads if b.get("outline") is not None)
    numsib = _hcs(cfg, "numsibss")
    tocleaf = _hcs(cfg, "tocleafss") and cfg.get("_fmt") in ("hwp", "hwpx")
    attss = _hcs(cfg, "attachss")
    attw = _hcs(cfg, "attsib")
    _bad = set()
    if attw:
        _seen = set()
        for _i, _b in enumerate(heads):
            _k = num_key(_b.get("text", ""))[0]
            if _att_any(_b.get("text", ""), True) and not _ATT_SS.match(_b.get("text", "")) and any(
                    num_key(_h.get("text", ""))[0] in _seen for _h in heads[_i + 1:]
                    if num_key(_h.get("text", ""))[0] is not None):
                _bad.add(id(_b))
            if _k is not None:
                _seen.add(_k)

    def isatt(x):
        return _att_any(x.get("text", ""), attw) and id(x) not in _bad
    att_lv, att_seen = None, False
    lastnum = {}
    stack, opened = [], []
    for bi, b in enumerate(heads):
        while stack and not sz(stack[-1]) > sz(b) + 0.4:
            stack.pop()
        while opened and opened[-1]["level"] >= b["level"]:
            opened.pop()
        nk, nn = num_key(b.get("text", "")) if numsib else (None, None)
        sib_ok = False
        if nk is not None and nn and nk in lastnum:
            pn, pi = lastnum[nk]
            p = heads[pi]
            sib_ok = (pn and len(pn) == len(nn) and nn[-1] == pn[-1] + 1 and nn[:-1] == pn[:-1] and
                      p["level"] == b["level"] and stack and stack[-1] is not p and
                      all(h["level"] > p["level"] for h in heads[pi + 1:bi]))
        if nk is not None and nn:
            lastnum[nk] = (nn, bi)
        if sib_ok and b["level"] <= stack[-1]["level"]:
            fire("s-numsibss", b.get("text", ""))
        elif stack and b.get("_tspeer") and b["level"] <= stack[-1]["level"]:
            pass
        elif stack and b["level"] <= stack[-1]["level"] and olsame and b.get("outline") is not None and \
                b.get("outline") == stack[-1].get("outline") and b["level"] == stack[-1]["level"] and \
                szcnt[(b["outline"], round(sz(stack[-1]), 1))] == 1 and szcnt[(b["outline"], round(sz(b), 1))] >= 3:
            fire("s-olsame", b.get("text", ""))
        elif stack and attss and b["level"] <= stack[-1]["level"] and isatt(b) and \
                (attw and att_lv is not None and isatt(stack[-1]) or
                 not isatt(stack[-1])) and (att_lv is not None or
                                                                   b["level"] == stack[-1]["level"] >= 2):
            if att_lv is not None and b["level"] != att_lv:
                _set(b, att_lv, "s-attachss")
            else:
                fire("s-attachss", b.get("text", ""))
        elif stack and _szsib and _szsib_ok(heads, bi, b, stack[-1], sz):
            fire("s-szsib", b.get("text", ""))
        elif stack and b["level"] <= stack[-1]["level"]:
            _old = b["level"]
            _set(b, min(LIMIT[0], stack[-1]["level"] + 1), "s-sizestack")
            if _hcs(cfg, "sssub") and cfg.get("_fmt") in ("odt", "docx") and b["level"] > _old:
                for _h in heads[bi + 1:]:
                    if _h["level"] <= _old or not DOT_RX.match(" ".join((_h.get("text") or "").split())) or \
                            _h["level"] != _old + 1 and _h["level"] > _old + 1 and False:
                        break
                    _mj = DOT_RX.match(" ".join((_h.get("text") or "").split())).group(1)
                    if stack and re.search(r"(?<!\d)%s(?!\d)" % _mj, stack[-1].get("text") or ""):
                        break
                    if any(DOT_RX.match(" ".join((x.get("text") or "").split())) and x["level"] == _h["level"] for x in heads[:bi]):
                        break
                    _set(_h, min(LIMIT[0], _h["level"] + b["level"] - _old), "s-sssub")
        elif gap and gapmode == "hybrid" and stack and b["level"] > stack[-1]["level"] + 1:
            mid = [h for h in opened if stack[-1]["level"] < h["level"] < b["level"]]
            _gb = _hcs(cfg, "gapbold") and DOT_RX.match(" ".join((b.get("text") or "").split())) is not None and any(
                abs(sz(h) - sz(b)) <= 0.4 and not DOT_RX.match(" ".join((h.get("text") or "").split())) and not h.get("outline") for h in mid)
            if not (b.get("outline") and any(abs(sz(h) - sz(b)) <= 0.4 for h in mid)) and not _gb:
                _set(b, stack[-1]["level"] + 1, "s-sizestack", gap=True)
        if attss and not att_seen and isatt(b) and (b["level"] == 2 or _ATT_SS.match(b.get("text", ""))):
            att_seen = True
            att_lv = b["level"] if b["level"] >= 2 else None
        while stack and stack[-1]["level"] >= b["level"]:
            stack.pop()
        if not (tocleaf and _TOCTITLE.match(b.get("text", "").strip())):
            stack.append(b)
        while opened and opened[-1]["level"] >= b["level"]:
            opened.pop()
        opened.append(b)


def rule_parpeer(heads, cfg=None):
    cfg = cfg or {}
    if cfg.get("_fmt") not in ("odt", "docx") or len(heads) < 4:
        return
    def face(b):
        st = b.get("style") or {}
        return (round(st.get("size") or 0, 1), bool(st.get("bold")))
    fc = collections.Counter(face(b) for b in heads)
    def key(b):
        w = _rx39.findall((b.get("text") or "").lower())
        return tuple(w[:3]) if len(w) >= 4 else None
    kc = collections.Counter(key(b) for b in heads if key(b))
    for i, b in enumerate(heads):
        k = key(b)
        if not k or i == 0 or kc[k] < 3 or not face(b)[0] or fc[face(b)] != 1:
            continue
        peers = [h for j, h in enumerate(heads) if j != i and key(h) == k and h["level"] > b["level"]]
        if len(peers) < 2:
            continue
        lv = collections.Counter(h["level"] for h in peers).most_common(1)[0][0]
        if lv != b["level"] + 1 or heads[i - 1]["level"] != b["level"] or face(heads[i - 1])[0] >= face(b)[0]:
            continue
        if i + 1 < len(heads) and heads[i + 1]["level"] > b["level"] and key(heads[i + 1]) != k:
            continue
        _set(b, lv, "s-parpeer", peers=len(peers))


def _att_mark(t):
    return bool(_ATT_SS.match(t) or _ATT_SS2.match(t) or (_ATT_BARE[0] and _ATT_BARE_RE.match(t)))


def rule_attkid(heads):
    n = len(heads)
    i = 0
    while i < n:
        a = heads[i]
        t = a.get("text", "")
        L = a["level"]
        if L >= 2 and _att_any(t, True) and i + 1 < n and heads[i + 1]["level"] == L and not _att_mark(heads[i + 1].get("text", "")):
            j = i + 1
            while j < n and heads[j]["level"] >= L and not (heads[j]["level"] == L and _att_mark(heads[j].get("text", ""))):
                j += 1
            if all(heads[k]["level"] < LIMIT[0] for k in range(i + 1, j)):
                for k in range(i + 1, j):
                    _set(heads[k], heads[k]["level"] + 1, "s-attkid")
            i = j
            continue
        i += 1


_CIRC_H = _rx40
_CIRC_PAR = _rx41


def rule_circkid(heads):
    n = len(heads)
    i = 1
    while i < n:
        t = heads[i].get("text", "").strip()
        if _CIRC_H.match(t) and not _CIRC_H.match(heads[i - 1].get("text", "").strip()) and not (heads[i].get("_band") == "title" and heads[i - 1].get("_band") != "title"):
            p = heads[i - 1]
            L = heads[i]["level"]
            if p["level"] == L and L < LIMIT[0] and _CIRC_PAR.match(p.get("text", "").strip()):
                j = i
                while j < n and (heads[j]["level"] > L or (heads[j]["level"] == L and _CIRC_H.match(heads[j].get("text", "").strip()))):
                    j += 1
                if all(heads[k]["level"] < LIMIT[0] for k in range(i, j)):
                    for k in range(i, j):
                        _set(heads[k], heads[k]["level"] + 1, "s-circkid")
                i = j
                continue
        i += 1


def _face_lighter(x, lab):
    sx, sl = (x.get("style") or {}), (lab.get("style") or {})
    if not sx.get("size") or not sl.get("size"):
        return False
    return sx["size"] < sl["size"] - 0.4 or (abs(sx["size"] - sl["size"]) <= 0.4 and bool(sl.get("bold")) and not sx.get("bold"))


def rule_lblsib(heads, cfg=None):
    from .structure import hconv as _hc_lbl
    hs = [b for b in heads if is_head(b)]
    n = len(hs)
    for i, b in enumerate(hs):
        if not _rx42.search(b.get("text", "")) or i + 1 >= n:
            continue
        if cfg is not None and cfg.get("_fmt") == "epub" and b.get("outline") and _hc_lbl(cfg, "epubcolonh"):
            continue
        L = b["level"]
        j = i + 1
        while j < n and hs[j]["level"] > L:
            j += 1
        run = hs[i + 1:j]
        if run and sum(1 for x in run if _rx43.match(x.get("text", ""))) * 2 >= len(run):
            continue
        if run and cfg is not None and cfg.get("_fmt") == "odt" and _hc_lbl(cfg, "lblface") and                 all(_face_lighter(x, b) for x in run if x["level"] == min(y["level"] for y in run)):
            continue
        if run and min(x["level"] for x in run) > L:
            d = min(x["level"] for x in run) - L
            for x in run:
                _set(x, x["level"] - d, "s-lblsib")


def rule_sib(heads, rule="s-sib"):
    n = len(heads)
    i = 0
    while i < n:
        k, nums = num_key(heads[i].get("text", ""))
        if k is None:
            i += 1
            continue
        chain, j, last = [i], i + 1, nums
        while j < n:
            k2, n2 = num_key(heads[j].get("text", ""))
            if k2 == k and n2 and last and n2[-1] == last[-1] + 1 and n2[:-1] == last[:-1]:
                chain.append(j)
                last = n2
                j += 1
                continue
            if heads[j]["level"] > min(heads[c]["level"] for c in chain):
                j += 1
                continue
            break
        if len(chain) >= 3:
            mode = collections.Counter(heads[c]["level"] for c in chain).most_common(1)[0][0]
            for c in chain:
                b = heads[c]
                leaf = c + 1 >= n or heads[c + 1]["level"] <= b["level"]
                if not leaf and rule == "s-sibpost":
                    leaf = c + 1 in chain and heads[c + 1]["level"] == mode
                if leaf and abs(b["level"] - mode) == 1:
                    _set(b, mode, rule, key=k)
        i = max(i + 1, chain[-1] + 1) if len(chain) > 1 else i + 1


FAM_RANK = {k: n for n, (k, _) in enumerate(FAMILIES + _FAM_HWP)}


def _parent_score(c, child, first_after_prev, adjacent, body=None):
    t = " ".join((c.get("text") or "").split())
    if not t or len(t) > 80 or SENT_END.search(t) or not _rx13.search(t) or c.get("list") or \
            c.get("plain_line") or c.get("toc_line") or c.get("_tocl") or c.get("role", "paragraph") != "paragraph" or \
            t.endswith((":", "：")) or c.get("cols") or len(t.split()) > 10:
        return -1
    sc = 0
    kc, kp = num_key(child.get("text", ""))[0], num_key(t)[0]
    fam = kc is not None and kp is not None and FAM_RANK.get(kp, 99) < FAM_RANK.get(kc, 99)
    cs, ps = (child.get("style") or {}), (c.get("style") or {})
    face = fam or bool(ps.get("bold")) or bool(body and ps.get("size") and ps["size"] > 1.05 * body) or \
        bool(c.get("toc_level"))
    if not face:
        return -1
    if fam:
        sc += 2
    if ps.get("size") and cs.get("size") and ps["size"] >= cs["size"]:
        sc += 1
    if ps.get("bold"):
        sc += 1
    if first_after_prev:
        sc += 1
    if adjacent:
        sc += 1
    if c.get("toc_level"):
        sc += 3
    return sc


def rule_hfix(heads, paras=None, cfg=None):
    prev = None
    from .structure import hconv as _hcf
    _peer = _hcf(cfg, "hfixpeer") and ((cfg or {}).get("_fmt") == "odt" or (cfg or {}).get("_fmt") in ("docx", "doc", "rtf", "hwp", "hwpx") and _hcf(cfg, "hfixpeerw"))
    _jumps = []
    dotted = {}
    pos = {id(b): n for n, b in enumerate(paras or [])}
    sizes = collections.Counter()
    for c in paras or []:
        if (c.get("style") or {}).get("size") and not is_head(c):
            sizes[round(c["style"]["size"], 1)] += len(c.get("text", ""))
    body = sizes.most_common(1)[0][0] if sizes else None
    kl = collections.Counter((num_key(b.get("text", ""))[0], b["level"]) for b in heads)
    for b in heads:
        if not is_head(b):
            continue
        k, nums = num_key(b.get("text", ""))
        if k in ("N.N", "N.N.N") and nums:
            parent = dotted.get(nums[:-1])
            if parent is not None and b["level"] <= parent["level"]:
                _set(b, min(LIMIT[0], parent["level"] + 1), "s-hfix", why="dotted")
        if k in ("N.", "N.N", "N.N.N") and nums:
            dotted[nums] = b
        bracket = bool(_rx44.match(b.get("text", "")))
        if prev is not None and b["level"] > prev["level"] + 1 and not (k is not None and kl[(k, b["level"])] >= 2) \
                and not bracket:
            best, bs = None, 1
            if paras and len(_rx13.findall(b.get("text", ""))) >= 3:
                lo, hi = pos.get(id(prev), -1) + 1, pos.get(id(b), 0)
                for n in range(lo, hi):
                    if paras[n].get("_italicsub") or paras[n].get("_parenp") or (paras[n].get("_closer") and (cfg or {}).get("_fmt") in ("hwp", "hwpx")):
                        continue
                    if CONTAINER.get(id(paras[n])) != CONTAINER.get(id(b)):
                        continue
                    sc = _parent_score(paras[n], b, n == lo, n == hi - 1, body)
                    if sc > bs:
                        best, bs = paras[n], sc
            if best is not None:
                best["text"] = " ".join(best["text"].split())
                _set(best, max(prev["level"] + 1, b["level"] - 1), "s-hfix", why="parent", score=bs)
                prev = best
                if b["level"] > prev["level"] + 1:
                    _set(b, prev["level"] + 1, "s-hfix", why="jump")
            else:
                _old = b["level"]
                _set(b, prev["level"] + 1, "s-hfix", why="jump")
                if _peer and b["level"] < _old:
                    _jumps.append((b, _old))
        prev = b

    hs2 = [x for x in heads if is_head(x)]
    for b, _old in _jumps:
        i = hs2.index(b)
        run = []
        for h2 in hs2[i + 1:]:
            if h2["level"] < _old:
                break
            if h2["level"] == _old and _same_face(b, h2) and _src(b) == _src(h2) and \
                    num_key(h2.get("text", ""))[0] == num_key(b.get("text", ""))[0]:
                run.append(h2)
        if len(run) > 1 and (cfg or {}).get("_fmt") != "odt":
            for h2 in run:
                _set(h2, b["level"], "s-hfixpeer")
                h2["_peerfix"] = True
        if len(run) == 1:
            _set(run[0], b["level"], "s-hfixpeer")
            run[0]["_peerfix"] = True


def rule_hfake(paras, heads, cfg):
    from .structure import hconv as _hc
    book = cfg.get("_fmt") == "epub" and _hc(cfg, "bookheads")
    same = (lambda t: " ".join(t.split()).casefold()) if book else norm
    if not cfg.get("slides"):
        firsts = {}
        for b in paras:
            firsts.setdefault(b.get("page", 1), b)
        npages = len(firsts)
        pages = collections.defaultdict(set)
        opens = collections.defaultdict(int)
        for b in heads:
            t = same(b.get("text", ""))
            pages[t].add(b.get("page", 1))
            opens[t] += firsts.get(b.get("page", 1)) is b
        seen = set()
        for b in heads:
            t = same(b.get("text", ""))
            if t and len(pages[t]) >= 3 and len(pages[t]) >= 0.5 * npages and opens[t] == len(pages[t]):
                if t in seen and not (book and b.get("_toc") is not None):
                    _set(b, 0, "s-hfake", why="running")
                seen.add(t)
    heads = [b for b in heads if is_head(b)]
    idx = {id(b): i for i, b in enumerate(cfg.get("_all_blocks") or paras)}
    run = []
    _boxkeep = _hc(cfg, "numrunbox")

    def close():
        if len(run) >= 3:
            sent = sum(1 for b in run if SENT_END.search(b.get("text", "")) or len(b.get("text", "")) > 80)
            adjacent = sum(1 for a, b in zip(run, run[1:]) if idx[id(b)] - idx[id(a)] == 1)
            if sent >= 0.5 * len(run) and not (book and all(b.get("outline") for b in run)) or adjacent >= len(run) - 1:
                for b in run:
                    _set(b, 0, "s-hfake", why="numrun")
                    b["plain_line"] = True
        run.clear()
    for b in heads:
        if b.get("_tocref") or book and b.get("_toc") is not None:
            close()
            continue
        if b.get("sheet_name") and _hc(cfg, "sheetnumrun") and cfg.get("_fmt") in ("xls", "xlsx", "ods"):
            close()
            continue
        if (b.get("hinfo") or {}).get("inh"):
            close()
            continue
        if _boxkeep and (b.get("hinfo") or {}).get("src") == "box":
            close()
            continue
        k, nums = num_key(b.get("text", ""))
        if k in ("N.", "N)", "(N)", "①") and nums and run and num_key(run[-1].get("text", ""))[0] == k and \
                nums[-1] == num_key(run[-1].get("text", ""))[1][-1] + 1 and b["level"] == run[-1]["level"]:
            run.append(b)
            continue
        close()
        if k in ("N.", "N)", "(N)", "①") and nums:
            run.append(b)
    close()
    for b in heads:
        if is_head(b) and not _rx45.search(b.get("text", "")):
            _set(b, 0, "s-hfake", why="empty")
    if _hc(cfg, "attdup"):
        from .structure import ATTACH_RE
        _br = _rx46
        _pl = _rx47

        def _title(t, rx):
            m = rx.match(t or "")
            if not m:
                return ""
            r = _rx48.sub("", (t or "")[m.end():])
            return norm(r)
        hs = [b for b in paras if is_head(b)]
        for i, b in enumerate(hs):
            tb = _title(b.get("text", ""), _br)
            if len(tb) < 6:
                continue
            for c in hs[i + 1:]:
                tc = _title(c.get("text", ""), _pl)
                if not _br.match(c.get("text", "")) and tc and difflib.SequenceMatcher(None, tb, tc).ratio() >= 0.9:
                    _set(b, 0, "s-attdup", why="listed")
                    break
    if cfg.get("small_heads", False):
        sizes = collections.Counter()
        for b in paras:
            sz = (b.get("style") or {}).get("size")
            if sz and not is_head(b):
                sizes[round(sz, 1)] += len(b.get("text", ""))
        body = sizes.most_common(1)[0][0] if sizes else None
        for b in heads:
            sz = (b.get("style") or {}).get("size")
            if body and sz and is_head(b) and not b.get("outline") and not b.get("slide_title") and sz < 0.8 * body \
                    and not _rx44.match(b.get("text", "")):
                _set(b, 0, "s-hfake", why="small")


FAM_KEYS = ("N.", "N)", "(N)", "가.", "(가)", "①", "R.", "A.")
OPEN_BR = "<〈[【《≪"


def _src(b):
    return (b.get("hinfo") or {}).get("src")


def _same_face(a, b):
    sa, sb = a.get("style") or {}, b.get("style") or {}
    if abs((sa.get("size") or 0) - (sb.get("size") or 0)) >= 0.3 or bool(sa.get("bold")) != bool(sb.get("bold")):
        return False
    return not (sa.get("font") and sb.get("font") and sa["font"] != sb["font"])


def _title_line(b, maxlen=80, msent_ok=False):
    t = " ".join((b.get("text") or "").split())
    return bool(t) and len(t) <= maxlen and "\n" not in (b.get("text") or "").strip() and \
        not _rx49.search(t) and b.get("role", "paragraph") == "paragraph" and \
        not b.get("plain_line") and not b.get("_lp") and (msent_ok or not b.get("_msent")) and not b.get("toc_line") and not b.get("_tocl") and not b.get("cols") and not (b.get("list") or {}).get("explicit")


def rule_solohead(paras, cfg=None):
    if not paras:
        return
    from .structure import hconv
    if any(is_head(b) for b in paras) and not hconv(cfg, "leadcaps"):
        return
    b = next((x for x in paras if (x.get("text") or "").strip() and not x.get("_mast") and
              x.get("role", "paragraph") not in ("header", "footer", "comment", "footnote", "endnote")), None)
    if b is None or CONTAINER.get(id(b)) or b.get("list") or b.get("role", "paragraph") != "paragraph":
        return
    t = " ".join(b["text"].split())
    st = b.get("style") or {}
    plain = False
    if not st.get("bold"):
        if not hconv(cfg, "plainsolo") or any(is_head(x) for x in paras) or not (15 <= len(t) <= 150) or len(t.split()) < 3:
            return
        plain = True
    if len(t) > 200 or "\n" in b["text"].strip() or _rx50.search(t) or \
            (t.endswith(".") and not _is_caps(t)):
        return
    sizes = collections.Counter()
    for c in paras:
        if (c.get("style") or {}).get("size"):
            sizes[round(c["style"]["size"], 1)] += len(c.get("text", ""))
    body = sizes.most_common(1)[0][0] if sizes else None
    if plain:
        if cfg.get("_blocks"):
            from .structure import body_style
            body = body_style(cfg["_blocks"])[0]
        if not (body and (st.get("size") or 0) >= 1.15 * body - 0.01):
            return
    elif not (_is_caps(t) or (body and (st.get("size") or 0) > body + 0.5)):
        return
    if is_head(b) or (len(paras) < 3 and not (plain and any(x["t"] == "table" for x in cfg.get("_blocks") or []))):
        return
    hs = [x for x in paras if is_head(x)]
    if hs:
        pos = {id(x): n for n, x in enumerate(paras)}
        if pos[id(hs[0])] < pos[id(b)] or min(x["level"] for x in hs) != 1 or not _is_caps(t) or len(t.split()) < 3:
            return
        h1 = [x for x in hs if x["level"] == 1]
        _ctr = lambda x: ((x.get("pinfo") or {}).get("align") or "").upper() in ("CENTER", "CENTRE")
        lc2 = hconv(cfg, "leadcaps2") and _ctr(b) and len(h1) >= 2 and \
            all(not _ctr(x) and not _is_caps(" ".join((x.get("text") or "").split())) and
                ((x.get("style") or {}).get("size") or 0) <= (st.get("size") or 0) + 0.1 for x in h1)
        if not lc2 and any(x["level"] == 1 and num_key(x.get("text", ""), True)[0] is None for x in hs):
            return
        for x in hs:
            _set(x, min(LIMIT[0], x["level"] + 1), "s-leadcaps")
    b["text"] = t
    _set(b, 1, "s-solohead")


def _boldline(b, maxlen=300):
    t = " ".join((b.get("text") or "").split())
    st = b.get("style") or {}
    return bool(t) and len(t) <= maxlen and "\n" not in (b.get("text") or "").strip() and st.get("bold") and \
        b.get("role", "paragraph") == "paragraph" and not b.get("plain_line") and not b.get("_tocl") and not b.get("toc_line") and not b.get("cols")


def rule_famfill(paras, famlong=False):
    pos = {id(b): n for n, b in enumerate(paras)}
    heads = [b for b in paras if is_head(b)]
    for h in heads:
        if not is_head(h):
            continue
        k, nums = num_key(h.get("text", ""), True)
        if k not in FAM_KEYS or not nums:
            continue
        for step in (1, -1):
            cur, cn = h, nums
            n = pos[id(h)] + step
            while 0 <= n < len(paras):
                c = paras[n]
                if is_head(c) and c["level"] <= cur["level"]:
                    k2, n2 = num_key(c.get("text", ""), True)
                    if k2 == k and n2 and n2[:-1] == cn[:-1] and n2[-1] == cn[-1] + step:
                        cur, cn = c, n2
                        n += step
                        continue
                    break
                k2, n2 = num_key(c.get("text", ""), True)
                if k2 == k and n2:
                    if n2[:-1] == cn[:-1] and n2[-1] == cn[-1] + step and not is_head(c) and \
                            (_title_line(c) or (famlong and (h.get("hinfo") or {}).get("src") == "bold" and _boldline(c))) and \
                            _same_face(c, h) and CONTAINER.get(id(c)) == CONTAINER.get(id(h)):
                        c["text"] = " ".join(c["text"].split())
                        c.pop("list", None)
                        _set(c, h["level"], "s-famfill", key=k)
                        cur, cn = c, n2
                        n += step
                        continue
                    break
                n += step


def rule_famgap(paras):
    heads = [b for b in paras if is_head(b)]
    pos = {id(b): n for n, b in enumerate(paras)}
    hk = []
    for h in heads:
        k, nums = num_key(h.get("text", ""), True)
        if k in FAM_KEYS and nums and len(nums) == 1:
            hk.append((h, k, nums[0]))
    for (h, k, n), (h2, k2, m) in zip(hk, hk[1:]):
        if k2 != k or m - n < 2 or h["level"] != h2["level"] or CONTAINER.get(id(h)) != CONTAINER.get(id(h2)):
            continue
        seg = paras[pos[id(h)] + 1:pos[id(h2)]]
        if any(is_head(c) and c["level"] <= h["level"] for c in seg):
            continue
        mem = [(c, num_key(c.get("text", ""), True)) for c in seg]
        mem = [(c, nk[1][0]) for c, nk in mem if nk[0] == k and nk[1] and len(nk[1]) == 1]
        if [x for _, x in mem] != list(range(n + 1, m)):
            continue
        if not all(_title_line(c, 160, msent_ok=True) and CONTAINER.get(id(c)) == CONTAINER.get(id(h)) and not is_head(c) for c, _ in mem):
            continue
        for c, _ in mem:
            c["text"] = " ".join(c["text"].split())
            c.pop("list", None)
            _set(c, h["level"], "s-famgap", key=k)
            c["_famsz"] = (h.get("style") or {}).get("size")


def rule_bigsec(paras, allb):
    idx = {id(b): n for n, b in enumerate(allb)}
    box_of = CONTAINER
    for n, b in enumerate(paras):
        if is_head(b) or box_of.get(id(b)) or not _title_line(b, 60):
            continue
        k, nums = num_key(b.get("text", ""))
        if k not in FAM_KEYS or not nums or nums[-1] != 1:
            continue
        prev = next((paras[q] for q in range(n - 1, -1, -1) if is_head(paras[q])), None)
        mem, last = [b], nums
        for c in paras[n + 1:]:
            if is_head(c) and (prev is None or c["level"] <= prev["level"]):
                break
            k2, n2 = num_key(c.get("text", ""))
            if k2 == k and n2 and n2[:-1] == last[:-1] and n2[-1] == last[-1] + 1 and not box_of.get(id(c)):
                if not _title_line(c, 60) or is_head(c) or not _same_face(c, b):
                    break
                mem.append(c)
                last = n2
        if len(mem) < 2:
            continue
        big = 0
        for j, m in enumerate(mem[:-1]):
            a, z = idx.get(id(m)), idx.get(id(mem[j + 1]))
            if a is None or z is None:
                break
            np_, nh, objs = 0, 0, set()
            for x in allb[a + 1:z]:
                if x["t"] == "p":
                    if box_of.get(id(x)):
                        objs.add(box_of[id(x)])
                    elif is_head(x):
                        nh += 1
                    elif (x.get("text") or "").strip():
                        np_ += 1
                elif x["t"] in ("table", "figure", "multi"):
                    objs.add(id(x))
            if (np_ >= 3 and objs) or nh >= 2:
                big += 1
        if big < max(1, (len(mem) - 1 + 1) // 2):
            continue
        lv = min(LIMIT[0], (prev["level"] if prev is not None else 0) + 1)
        for m in mem:
            m["text"] = " ".join(m["text"].split())
            m.pop("list", None)
            _set(m, lv, "s-bigsec", key=k, sections=big)


def _face_eq(a, b):
    sa, sb = a.get("style") or {}, b.get("style") or {}
    return bool(sa.get("size")) and bool(sb.get("size")) and abs(sa["size"] - sb["size"]) < 0.3 and bool(sa.get("bold")) == bool(sb.get("bold")) \
        and _src(b) in ("style", "bold", "outline")


_ANGLES = ("<", "\uff1c", "\u3008", "\u2329", "\u27e8")


def _one_look(a, b):
    sa, sb = a.get("style") or {}, b.get("style") or {}
    return bool(sa.get("size") and sb.get("size")) and abs(sa["size"] - sb["size"]) < 0.3 and bool(sa.get("bold")) == bool(sb.get("bold"))


def rule_encl(paras, bullets=False, circ=False, bul=False, samesib=False, bul2=False, bul3=False):
    anchor = None
    anchor_b = None
    base = None
    stack = []
    lastbr = 99
    pend = []
    seenshp = set()
    lastbul = None
    from .structure import BRACKET_RE, _r7
    faces = {}
    for b in paras:
        if not is_head(b):
            continue
        src = _src(b)
        if pend and not (src == "circ" and b["level"] >= lastbr):
            nb = src in ("bracket", "box") or (src in ("style", "bold") and BRACKET_RE.match(b.get("text") or ""))
            if not (nb and len(pend) >= 2):
                anchor = pend[-1]["level"]
                base = None
                stack = []
            pend = []
        if src in ("style", "bold") and BRACKET_RE.match(b.get("text") or ""):
            src = "bracket"
        if src in ("bracket", "box"):
            if anchor is None and base is None:
                continue
            if samesib and src == "box" and anchor_b is not None and base is None and not stack and _face_eq(b, anchor_b):
                _set(b, anchor_b["level"], "s-odtsamesib")
                anchor, anchor_b = b["level"], b
                continue
            t = (b.get("text") or "").lstrip()
            kind = ("br" + t[0]) if t[:1] in OPEN_BR else "box"
            if t[:1] in _ANGLES and _r7("anglekind"):
                kind = next((k for k in stack if k[2:] in _ANGLES and k in faces and _one_look(b, faces[k])), kind)
                faces[kind] = b
            _shp = _rx51.sub("N", (_rx29.split(t[1:].strip())[:1] or [""])[0])
            _par = "N" in _shp and _shp in seenshp
            if "N" in _shp:
                seenshp.add(_shp)
            if bul3 and lastbul is not None and kind != "box" and not _par and not _rx52.match(t):
                _set(b, min(LIMIT[0], lastbul + 1), "s-encl", kind=kind + "-sub")
                continue
            lastbul = None
            if kind == "box":
                d = 0
            elif kind in stack:
                d = stack.index(kind)
                del stack[d + 1:]
            else:
                stack.append(kind)
                d = len(stack) - 1
            lv = min(LIMIT[0], (base if base is not None else anchor) + 1 + d)
            _set(b, lv, "s-encl", kind=kind)
            lastbr = lv
        elif circ and src == "circ" and stack and b["level"] >= lastbr:
            pend.append(b)
            continue
        elif bul and src == "bullet" and stack and base is None and b["level"] >= lastbr:
            if (bullets or bul2) and anchor is not None:
                _set(b, min(LIMIT[0], anchor + 1 + len(stack)), "s-encl", kind="bullet")
                lastbul = b["level"]
            continue
        elif src == "bullet":
            _big = False
            if bullets and anchor is not None and anchor_b is not None:
                from .structure import _FMT, hconv as _hcv
                _sb_, _sa_ = (b.get("style") or {}).get("size"), (anchor_b.get("style") or {}).get("size")
                _big = _FMT[0] in ("hwp", "hwpx") and _hcv({"_fmt": _FMT[0]}, "hwpbulbig") and bool(_sb_ and _sa_) and _sb_ >= 1.15 * _sa_
                if _big:
                    fire("s-hwpbulbig", b.get("text", "")[:60])
            if bullets and anchor is not None and not _big:
                _set(b, min(LIMIT[0], anchor + 1), "s-encl", kind="bullet")
            base = b["level"]
            stack = []
            lastbul = None
        else:
            anchor = b["level"]
            anchor_b = b
            base = None
            stack = []
            lastbul = None


def candidates(paras):
    out = []
    n = len(paras)
    for i, b in enumerate(paras):
        st = b.get("style") or {}
        k, nums = num_key(b.get("text", ""))
        out.append({"i": i, "text": b.get("text", ""), "is_heading": bool(is_head(b)), "level": b.get("level") if is_head(b) else 0,
                    "style": {"size": st.get("size"), "bold": bool(st.get("bold")), "font": st.get("font")},
                    "num_family": k, "num": list(nums) if nums else None,
                    "outline_level": b.get("outline"), "toc_level": b.get("toc_level"),
                    "page": b.get("page", 1), "position": round(i / max(1, n - 1), 4),
                    "bbox": b.get("bbox"), "slide_title": bool(b.get("slide_title")),
                    "context": {"prev": [x.get("text", "")[:200] for x in paras[max(0, i - 2):i]],
                                "next": [x.get("text", "")[:200] for x in paras[i + 1:i + 3]]}})
    return out


def apply_model(paras, model, guard=None):
    import os
    g = set((guard if guard is not None else os.environ.get("ATPARSER_HM_GUARD", HM_GUARD)).split(",")) - {""}
    levels = model(candidates(paras))
    for b, lv in zip(paras, levels or []):
        if lv is None:
            continue
        lv = int(lv)
        if "outline" in g and is_head(b) and b.get("outline") is not None:
            continue
        if "promote" in g and not is_head(b) and lv > 0:
            continue
        if "demote" in g and is_head(b) and lv == 0:
            continue
        _set(b, lv, "s-hmodel")


HM_GUARD = "promote"


def _is_caps(t):
    al = [c for c in t if c.isalpha()]
    L = [c for c in al if c.lower() != c.upper()]
    if len(L) < 3 or len(L) < 0.8 * len(al):
        return None
    return all(c.isupper() for c in L)


def rule_capstier(heads, cfg=None):
    cfg = cfg or {}
    if cfg.get("slides") or (cfg.get("_fmt") and cfg["_fmt"] not in FLOW_FMTS) or len(heads) < 4:
        return
    def face(b):
        st = b.get("style") or {}
        return (b["level"], round(st.get("size") or 0, 1), bool(st.get("bold")))
    groups = collections.OrderedDict()
    for i, b in enumerate(heads):
        groups.setdefault(face(b), []).append(i)
    for fc, idx in groups.items():
        if len(idx) < 4 or fc[0] < 1:
            continue
        caps = [_is_caps(heads[i].get("text", "")) for i in idx]
        if None in caps:
            continue
        if not caps[0] or sum(caps) < 2 or caps.count(False) < 2:
            continue
        trans = sum(1 for a, b in zip(caps, caps[1:]) if a and not b)
        if trans < 2:
            continue
        L = fc[0]
        if any(heads[i].get("outline") for i in idx):
            continue
        move = set()
        for i, c in zip(idx, caps):
            if c:
                continue
            move.add(i)
            for j in range(i + 1, len(heads)):
                if heads[j]["level"] <= L:
                    break
                move.add(j)
        for j in sorted(move):
            _set(heads[j], min(LIMIT[0], heads[j]["level"] + 1), "s-capstier")

TOC_TITLE_RE = _rx53


def rule_tocleaf(heads, cfg=None):
    for k, h in enumerate(heads):
        if not TOC_TITLE_RE.match((h.get("text") or "").strip()) or not h.get("level"):
            continue
        rest = heads[k + 1:]
        if not rest or rest[0]["level"] <= h["level"]:
            continue
        d = rest[0]["level"] - h["level"]
        for x in rest:
            if x["level"] <= h["level"]:
                break
            x["level"] = max(h["level"], x["level"] - d)
        fire("s-tocleaf", h["text"], lifted=d)


_CIRC_ANY = _rx54
_BRK_T = _rx55
_CIRC_MULTI = _rx56


def _circ_fam(t):
    m = _CIRC_ANY.match(t or "")
    if not m:
        return None
    c = ord(m.group(0).strip()[0])
    if 0x2460 <= c <= 0x2473:
        return 1
    if 0x2776 <= c <= 0x277F or 0x24EB <= c <= 0x24F4:
        return 2
    if 0x2780 <= c <= 0x2789:
        return 3
    if 0x278A <= c <= 0x2793:
        return 4
    return 5


def _circ_num(t):
    m = _CIRC_ANY.match(t or "")
    if not m:
        return None
    c = ord(m.group(0).strip()[0])
    for lo, hi, base in ((0x2460, 0x2473, 1), (0x2776, 0x277F, 1), (0x24EB, 0x24F4, 11), (0x2780, 0x2789, 1),
                         (0x278A, 0x2793, 1), (0xF02B1, 0xF02C4, 1)):
        if lo <= c <= hi:
            return c - lo + base
    return None


def _circ_field(t):
    m = _CIRC_ANY.match(t or "")
    body = (t or "")[m.end():].strip() if m else (t or "").strip()
    return bool(_rx57.match(body) or _rx58.match(body))


def _circ_sentform(t):
    m = _CIRC_ANY.match(t or "")
    body = (t or "")[m.end():].strip() if m else (t or "").strip()
    from .structure import hconv as _hcs2
    _c2 = _hcs2(None, "circsent2")
    if _c2:
        body = _rx59.split(body, maxsplit=1)[0].strip()
    flat0 = _rx60.sub("", body) if _c2 else None
    body = _rx61.sub("", body) if len(_rx60.sub("", body)) >= 40 else body
    flat = _rx60.sub("", (t or "")[m.end():]) if m else _rx60.sub("", t or "")
    if _c2:
        flat = flat0
    if re.search(r"(다|함|음|임|됨|님|있음|없음)[\.\)]?$" if _c2 else r"(다|함|음|임|됨|있음|없음)[\.\)]?$", body.rstrip()):
        return True
    if len(flat) >= 40:
        return True
    if _c2:
        body = _rx62.sub("", body)
        if len(_rx60.sub("", body)) < 25:
            return False
    return bool(_rx63.search(body))


_CIRC_LAB = _rx64


def _circ_body(t):
    m = _CIRC_ANY.match(t or "")
    return (t or "")[m.end():].strip() if m else (t or "").strip()


def _circ_sentstrong(t):
    body = _circ_body(t)
    body = _rx59.split(body, maxsplit=1)[0].strip()
    if _rx65.search(body.rstrip()):
        return True
    return False


def _circ_own(b, kids, allb, first, i, end_run, left):
    from .structure import BULLET_RE
    f = _circ_fam(b.get("text"))
    if len(_rx60.sub("", _circ_body(b.get("text")))) > 60:
        return []
    kids = [x for x in kids if not (x["t"] == "p" and not is_head(x) and _circ_fam(x.get("text")) == f and len(_CIRC_MULTI.findall(x.get("text") or "")) > 1)]
    if not end_run:
        return kids

    def glyph(x):
        m = BULLET_RE.match(x.get("text") or "") if x["t"] == "p" else None
        return m.group(1) if m else None
    before = set()
    for x in reversed(allb[:first]):
        if x["t"] == "p" and is_head(x):
            break
        before.add(glyph(x))
    outer = before - {glyph(x) for x in allb[first + 1:i]} - {None}
    for n, x in enumerate(kids):
        if x["t"] == "p" and not is_head(x) and (glyph(x) in outer or glyph(x) is None and not x.get("list") and _circ_fam(x.get("text")) is None and left(x) <= left(b) and (x.get("text") or "").strip()):
            return kids[:n]
    return kids


def rule_circrole(paras, allb, fam=False, last=False, seq=False, restart=False):
    from .structure import hconv as _hcs0
    _cs0 = _hcs0(None, "circsent")
    _cs2 = _hcs0(None, "circsent2")
    _csf = (1, 2, 3, 4, 5) if _cs2 else (2, 4)
    pos = {id(b): i for i, b in enumerate(allb)}
    def circ(b):
        t = (b.get("text") or "")
        return b["t"] == "p" and b.get("role", "paragraph") in ("paragraph", "heading") and not (b.get("_band") == "title" and is_head(b)) and \
            _CIRC_ANY.match(t) and len(_CIRC_MULTI.findall(t)) < 2 and ("\n" not in t.strip() or (_cs0 and _circ_fam(t) in _csf and
                                                                         not _rx66.search(t) and (_circ_sentform(t.split("\n")[0]) or (_cs2 and _circ_sentform(_rx67.sub(" ", t.strip()))))))
    def left(b):
        return (b.get("pinfo") or {}).get("left", 0) or 0
    cands = [b for b in paras if id(b) in pos and circ(b)]
    _nohead = set()
    if hconv_early(None, "numrolelist"):
        from .structure import contents_ids
        _nohead = _plain_list_circ(cands, allb) | (contents_ids(allb) & {id(b) for b in cands}) | {id(b) for b in cands if b.get("_tocl")}
    from .structure import hconv as _hcf2
    _cf2 = _hcf2(None, "circfam2")
    hconv_cs = _hcf2(None, "circsent")
    first_seen = {}
    for b in cands:
        first_seen.setdefault(_circ_fam(b.get("text")), pos[id(b)])
    def same_or_anc(x, f):
        g = _circ_fam(x.get("text"))
        return g is not None and (not fam or g == f or first_seen.get(g, 1 << 30) < first_seen.get(f, 1 << 30))
    parent_of = {}
    kidlv_of = {}
    hinted = set()
    dec = {}
    order = []
    first_of = {}
    own = _hcf2(None, "circown")
    for b in cands:
        i = pos[id(b)]
        plv = None
        plv_hint = None
        plv_kid0 = None
        f = _circ_fam(b.get("text"))
        prev_c = next((c for c in reversed(order) if pos[id(c)] < i and (not fam or _circ_fam(c.get("text")) == f)), None)
        if prev_c is not None:
            clv = prev_c["level"] if is_head(prev_c) else (parent_of[id(prev_c)] or 1) + 1
            between = [x for x in allb[pos[id(prev_c)] + 1:i] if x["t"] == "p" and is_head(x) and
                       not _BRK_T.match(x.get("text") or "")]
            _sib = _hcf2(None, "r156Asib") and dec[id(prev_c)][0]
            if all(x["level"] > clv or (_sib and x["level"] >= clv and _rx68.match(x.get("text") or "")) for x in between):
                plv = parent_of[id(prev_c)]
                plv_kid0 = kidlv_of.get(id(prev_c))
        first_of[id(b)] = first_of[id(prev_c)] if plv is not None else i
        if plv is None and fam and _cf2:
            a = next((c for c in reversed(order) if pos[id(c)] < i and _circ_fam(c.get("text")) != f and
                      first_seen.get(_circ_fam(c.get("text")), 1 << 30) < first_seen.get(f, 1 << 30)), None)
            if a is not None and _cs2 and _circ_sentform(a.get("text")) and not _circ_field(a.get("text")):
                a = None
            if a is not None and dec[id(a)][0] and (_circ_num(b.get("text")) == 1 or (prev_c is not None and id(prev_c) in hinted)):
                alv = (parent_of[id(a)] + 1) if parent_of[id(a)] else 2
                between = [x for x in allb[pos[id(a)] + 1:i] if x["t"] == "p" and is_head(x) and not _BRK_T.match(x.get("text") or "")]
                if not between:
                    plv_hint = alv
                    hinted.add(id(b))
                    fire("s-circfam2", b.get("text", "")[:60], parent=a.get("text", "")[:30])
        if plv is None:
            hs = [x for x in reversed(allb[:i]) if x["t"] == "p" and is_head(x) and
                  not (_CIRC_ANY.match(x.get("text") or "") and x.get("_band") != "title" and
                       (not fam or not first_seen.get(_circ_fam(x.get("text")), 1 << 30) < first_seen.get(f, 1 << 30)))]
            nb = [x for x in hs if not _BRK_T.match(x.get("text") or "")]
            if nb or hs:
                plv = (nb or hs)[0]["level"]
        plv_kid = plv if plv_kid0 is None else plv_kid0
        if plv_hint is not None:
            plv = plv_hint
        parent_of[id(b)] = plv
        kidlv_of[id(b)] = plv_kid
        order.append(b)
        def _scan(skipbrk):
            kids, end_run, seq_cut = [], True, False
            for x in allb[i + 1:]:
                if x["t"] == "break" or (x["t"] == "p" and not (x.get("text") or "").strip() and not x.get("list")):
                    continue
                if x["t"] == "p" and circ(x):
                    if same_or_anc(x, f):
                        end_run = False
                        if (seq or _seqA) and _circ_fam(x.get("text")) == f and _circ_num(x.get("text")) != (_circ_num(b.get("text")) or 0) + 1:
                            end_run = seq_cut = True
                        break
                    kids.append(x)
                    continue
                if x["t"] == "p" and is_head(x) and (plv_kid is None or x["level"] <= plv_kid):
                    if skipbrk and _BRK_T.match(x.get("text") or ""):
                        kids.append(x)
                        continue
                    break
                kids.append(x)
            return kids, end_run, seq_cut
        _seqA = _hcf2(None, "r156Aseq")
        kids, end_run, seq_cut = _scan(False)
        if _hcf2(None, "r156Abrk") and end_run:
            k2, e2, s2 = _scan(True)
            if not e2:
                kids, end_run, seq_cut = k2, e2, s2
                fire("s-r156Abrk", b.get("text", "")[:60])
        child = False
        after = kids
        if own:
            kids = _circ_own(b, kids, allb, first_of[id(b)], i, end_run, left)
        for x in kids:
            if x["t"] in ("table", "figure") or (x["t"] == "p" and (is_head(x) or (fam and circ(x)))):
                child = True
            elif x["t"] == "p" and _rx69.match(x.get("text") or ""):
                continue
            elif x["t"] == "p" and (x.get("list") or left(x) > left(b) or not end_run or
                                    (seq_cut and _rx70.match(x.get("text") or ""))):
                child = True
        if last and not child and end_run and order[:-1]:
            prev_sib = next((c for c in reversed(order[:-1]) if not fam or _circ_fam(c.get("text")) == f), None)
            if prev_sib is not None and dec[id(prev_sib)][0] and not dec[id(prev_sib)][1] and \
                    parent_of[id(prev_sib)] == plv and \
                    any(x["t"] == "p" and (x.get("text") or "").strip() and not _rx69.match(x.get("text") or "")
                        for x in after):
                child = True
        if child:
            from .structure import hconv as _hp
            nonnote = [x for x in kids if not (x["t"] == "p" and (_rx69.match(x.get("text") or "") or not (x.get("text") or "").strip() and not x.get("list")))]
            single = len(nonnote) == 1 and nonnote[0]["t"] == "p" and not is_head(nonnote[0]) and not circ(nonnote[0])
            tx = b.get("text") or ""
            ev = None
            if _hp(None, "r156Afld") and _circ_field(tx):
                ev = "fld"
            elif _hp(None, "r156Alab") and _CIRC_LAB.match(_circ_body(tx)):
                ev = "lab"
            elif _hp(None, "r156Asent") and _circ_sentstrong(tx):
                ev = "sent"
            elif _hp(None, "r156Aone") and single:
                ev = "one"
            if ev:
                child = False
                b["_pilist"] = ev
                fire("s-r156Aitem", tx[:60], ev=ev)
            elif _hp(None, "r156Aprot") and (len(nonnote) >= 2 or any(x["t"] in ("table", "figure") or is_head(x) for x in nonnote)):
                if not end_run:
                    b["_pihead"] = True
                else:
                    _ps = next((c for c in reversed(order[:-1]) if _circ_fam(c.get("text")) == f), None)
                    if _ps is not None and _ps.get("_pihead"):
                        b["_pihead"] = True
        if plv_hint is not None and not child:
            plv = plv_kid
            parent_of[id(b)] = plv_kid
            hinted.discard(id(b))
        dec[id(b)] = (child, end_run, plv, i)
    runs, cur = [], []
    for b in cands:
        cur.append(b)
        if dec[id(b)][1]:
            runs.append(cur)
            cur = []
    if cur:
        runs.append(cur)
    sibrun, sublv = {}, {}
    if hconv_cs:
        for run in runs:
            ded = [b for b in run if _circ_fam(b.get("text")) in _csf and not _circ_field(b.get("text"))]
            subs = []
            for dedf in ([ded] if not _cs2 else [[b for b in ded if _circ_fam(b.get("text")) == f] for f in sorted({_circ_fam(b.get("text")) for b in ded})]):
                cur = []
                for b in dedf:
                    n1 = _circ_num(b.get("text"))
                    n0 = _circ_num(cur[-1].get("text")) if cur else None
                    if cur and n0 is not None and n1 is not None and n1 <= n0:
                        subs.append(cur)
                        cur = []
                    cur.append(b)
                if cur:
                    subs.append(cur)
            for sub in subs:
                ns = sum(1 for b in sub if _circ_sentform(b.get("text")) or not dec[id(b)][0])
                if ns * 2 > len(sub):
                    for b in sub:
                        if b.get("_pihead"):
                            continue
                        sibrun[id(b)] = sub
                        b["_csrun"] = id(sub)
                        if dec[id(b)][0]:
                            dec[id(b)] = (False,) + dec[id(b)][1:]
                            if _cs2:
                                b["_csflip"] = True
                            fire("s-circsent", b.get("text", "")[:60])
    if _nohead:
        for run in runs:
            for ff in sorted({_circ_fam(b.get("text")) for b in run}):
                grp = [b for b in run if _circ_fam(b.get("text")) == ff]
                if not any(id(b) in _nohead and dec[id(b)][0] for b in grp):
                    continue
                for b in grp:
                    if id(b) not in _nohead:
                        continue
                    if id(b) not in sibrun:
                        sibrun[id(b)] = grp
                        b["_csrun"] = id(grp)
                    if dec[id(b)][0]:
                        dec[id(b)] = (False,) + dec[id(b)][1:]
                        b["_csflip"] = True
                        fire("s-circlist", b.get("text", "")[:60])
    if _hcf2(None, "r156Afld") or _hcf2(None, "r156Alab") or _hcf2(None, "r156Asent") or _hcf2(None, "r156Aone"):
        for run in runs:
            forced = [b for b in run if b.get("_pilist") and id(b) not in sibrun]
            for ff in sorted({_circ_fam(b.get("text")) for b in forced}):
                grp = [b for b in forced if _circ_fam(b.get("text")) == ff]
                for b in grp:
                    sibrun[id(b)] = grp
                    b["_csrun"] = id(grp)
                    if is_head(b):
                        b["_csflip"] = True
    if restart:
        sub = []
        for run in runs:
            byf = {}
            for b in run:
                byf.setdefault(_circ_fam(b.get("text")), []).append(b)
            for xs in byf.values():
                cur = [xs[0]]
                for prv, b in zip(xs, xs[1:]):
                    n0, n1 = _circ_num(prv.get("text")), _circ_num(b.get("text"))
                    if n0 is not None and n1 is not None and n1 <= n0:
                        sub.append(cur)
                        cur = []
                    cur.append(b)
                if len(cur) < len(run):
                    sub.append(cur)
        runs = runs + [r for r in sub if r]
    for run in runs:
        if len(run) >= 3 and not dec[id(run[-1])][0] is False and all(not dec[id(x)][0] for x in run[:-1]):
            t = dec[id(run[-1])]
            dec[id(run[-1])] = (False,) + t[1:]
    if own:
        for run in runs:
            grp = [b for b in run if not dec[id(b)][0]]
            key = next((b["_csrun"] for b in grp if b.get("_csrun")), None)
            for b in grp if key is not None else ():
                if not b.get("_csrun"):
                    b["_csrun"] = key
                    sibrun.setdefault(id(b), next((sibrun[id(x)] for x in grp if id(x) in sibrun), grp))
    for b in cands:
        child, end_run, plv, i = dec[id(b)]
        if child:
            lv = min(LIMIT[0], (plv + 1) if plv else 2)
            if b.get("list"):
                b.pop("list", None)
            if not is_head(b) or b["level"] != lv:
                b["role"], b["level"] = "heading", lv
                b.setdefault("hinfo", {"src": "circ", "fam": None})
                fire("s-circrole", b.get("text", "")[:80], kind="heading", level=lv)
        else:
            if is_head(b):
                b["role"] = "paragraph"
                b.pop("level", None)
            if not b.get("list"):
                prev = next((p for p in reversed(allb[:i]) if p["t"] == "p" and (p.get("text") or "").strip() and not circ(p)), None)
                lv = prev["list"]["level"] + 1 if prev is not None and prev.get("list") and left(b) > left(prev) else 0
                if id(b) in sibrun:
                    key = id(sibrun[id(b)])
                    if key not in sublv:
                        lvs = []
                        for m in sibrun[id(b)]:
                            if m.get("list"):
                                continue
                            pm = next((p for p in reversed(allb[:dec[id(m)][3]]) if p["t"] == "p" and (p.get("text") or "").strip() and not circ(p)), None)
                            lvs.append(pm["list"]["level"] + 1 if pm is not None and pm.get("list") and left(m) > left(pm) else 0)
                        sublv[key] = min(lvs) if lvs else lv
                    lv = sublv[key]
                b["list"] = {"level": lv, "ordered": False, "marker": ""}
                fire("s-circrole", b.get("text", "")[:80], kind="list", level=lv)

def rule_clausecirc(paras, allb):
    pos = {id(b): i for i, b in enumerate(allb)}
    def left(b):
        return (b.get("pinfo") or {}).get("left", 0) or 0
    for b in paras:
        i = pos.get(id(b))
        if i is None or b["t"] != "p" or not is_head(b):
            continue
        t = b.get("text") or ""
        n = _circ_num(t)
        if n is None or n < 2 or _circ_fam(t) != 1 or "\n" in t.strip() or len(_CIRC_MULTI.findall(t)) >= 2:
            continue
        if not _circ_sentform(t) or _circ_field(t) or not _rx71.search(t) or not _rx72.search(t.strip()):
            continue
        prev, found = None, None
        for x in reversed(allb[max(0, i - 12):i]):
            if x["t"] != "p":
                if x["t"] in ("table", "figure"):
                    pass
                continue
            xt = x.get("text") or ""
            if not xt.strip():
                continue
            if is_head(x):
                if _circ_num(xt) is None or _circ_num(xt) == n - 1:
                    break
                continue
            if prev is None:
                prev = x
            mm = [(_circ_num(c), c) for c in _CIRC_MULTI.findall(xt)]
            if any(k == n - 1 for k, _ in mm):
                found = x
                break
        if found is None:
            continue
        b["role"] = "paragraph"
        b.pop("level", None)
        lv = found["list"]["level"] if found.get("list") else 0
        b["list"] = {"level": lv, "ordered": False, "marker": ""}
        fire("s-clausecirc", t[:60])


def rule_sumcirc(paras, allb):
    TOP = "◈◇■□◆"
    seen_title, on = False, None
    for i, m in enumerate(allb):
        if m["t"] == "p" and is_head(m) and m.get("level") == 1:
            if seen_title and hconv_early(None, "itemrun"):
                return
            seen_title, on = True, m.get("page")
            continue
        if m["t"] != "p" or not (m.get("text") or "").strip():
            continue
        if seen_title and on is not None and (m.get("page") or on) > on and hconv_early(None, "itemrun"):
            return
        t = (m.get("text") or "").lstrip()
        if not (seen_title and t[:1] in TOP):
            if is_head(m) or m.get("list"):
                return
            continue
        if any(x["t"] == "p" and x.get("list") and (x.get("text") or "").lstrip()[:1] in TOP for x in allb[:i]):
            return
        box = CONTAINER.get(id(m))
        if not box:
            return
        ml = (m.get("pinfo") or {}).get("left", 0) or 0
        run, circ = [], []
        for x in allb[i + 1:]:
            if x["t"] != "p":
                break
            xt = (x.get("text") or "").strip()
            if not xt:
                continue
            if CONTAINER.get(id(x)) != box or ((x.get("pinfo") or {}).get("left", 0) or 0) < ml or xt[:1] in TOP:
                break
            run.append(x)
            if _CIRC_ANY.match(xt) and len(_CIRC_MULTI.findall(xt)) < 2 and "\n" not in xt:
                circ.append(x)
        if len(circ) < 2:
            return
        if not m.get("list"):
            m["list"] = {"level": 0, "ordered": False, "marker": ""}
        base = m["list"].get("level", 0)
        f0 = _circ_fam((circ[0].get("text") or "").strip())
        for x in run:
            xt = (x.get("text") or "").strip()
            if x in circ and _circ_fam(xt) == f0:
                lv = base + 1
            elif _rx73.match(xt):
                lv = base + 2
                x["text"] = _rx74.sub("", x["text"])
            else:
                lv = base + 2
            if is_head(x):
                x["role"] = "paragraph"
                x.pop("level", None)
            x["list"] = {"level": lv, "ordered": False, "marker": "", "explicit": True}
            fire("s-sumcirc", (x.get("text") or "")[:40], level=lv)
        return


_NUMROLE_RE = _rx75


_MARKED = re.compile(r"\s*(?:[-\u2013\u2022\u00b7\u25cb\u25cf\u25aa*]|\(?(?:\d{1,2}|[a-zA-Z]|[ivx]{1,4}|[\uac00-\ud7a3])[.)]|[\u2460-\u2473])\s*\S")


def _title_run(run, allb):
    from .structure import is_question
    if all(b.get("_tocl") for b in run):
        return False
    if sum(1 for b in run if is_question(b.get("text"))) >= 2 or sum(1 for b in run if CONTAINER.get(id(b))) * 2 > len(run):
        return True
    ids, sz = {id(b) for b in run}, lambda b: (b.get("style") or {}).get("size", 0) or 0
    under = [sz(x) for x in allb if x["t"] == "p" and id(x) not in ids and not is_head(x) and (x.get("text") or "").strip() and sz(x)]
    return bool(under) and min(sz(b) for b in run) >= collections.Counter(under).most_common(1)[0][0] + 1


def _plain_list_circ(cands, allb):
    look = lambda b: ((b.get("style") or {}).get("size", 0) or 0, bool((b.get("style") or {}).get("bold")))  # noqa: E731
    pos = {id(b): i for i, b in enumerate(allb)}
    ids = {id(b) for b in cands}
    runs = []
    for b in cands:
        i = pos[id(b)]
        between = allb[pos[id(runs[-1][-1])] + 1:i] if runs else []
        if runs and _circ_fam(runs[-1][-1].get("text")) == _circ_fam(b.get("text")) and all(
                x["t"] == "break" or (x["t"] == "p" and not is_head(x) and (id(x) in ids or not (x.get("text") or "").strip() or (
                    len(x["text"].strip()) <= 60 and not SENT_END.search(x["text"].strip()) and (x.get("list") or _MARKED.match(x["text"]))))) for x in between):
            runs[-1].append(b)
        else:
            runs.append([b])
    out = set()
    for run in runs:
        size = max(look(b)[0] for b in run)
        if len(run) < 2 or any(look(b)[1] or len((b.get("text") or "").strip()) > 60 for b in run) or _title_run(run, allb):
            continue
        if sum(1 for x in allb if x["t"] == "p" and is_head(x) and id(x) not in ids and (look(x)[1] or look(x)[0] >= size + 1)) >= 2:
            out |= {id(b) for b in run}
    return out


def _short_sublist_run(run, allb, sibs):
    look = lambda b: ((b.get("style") or {}).get("size", 0) or 0, bool((b.get("style") or {}).get("bold")))  # noqa: E731
    size = max(look(x[0])[0] for x in run)
    if any(look(x[0])[1] for x in run) or any(len((x[0].get("text") or "").strip()) > 60 for x in run) or _title_run([x[0] for x in run], allb):
        return False
    if sum(1 for x in allb if x["t"] == "p" and is_head(x) and id(x) not in sibs and (x.get("_authlv") or look(x)[1] or look(x)[0] >= size + 1)) < 2:
        return False
    for k, (b, n, st, i, plv) in enumerate(run):
        for x in allb[i + 1:]:
            if id(x) in sibs:
                break
            t = (x.get("text") or "").strip() if x["t"] == "p" else ""
            if x["t"] == "break" or (x["t"] == "p" and not t):
                continue
            ok = x["t"] == "p" and not is_head(x) and len(t) <= 60 and not SENT_END.search(t) and (x.get("list") or _MARKED.match(t))
            if not ok:
                if k == len(run) - 1:
                    break
                return False
    return True


def rule_numrole(paras, allb, last=True, v2=False, lead=False):
    pos = {id(b): i for i, b in enumerate(allb)}
    def left(b):
        return (b.get("pinfo") or {}).get("left", 0) or 0
    def cand(b):
        t = b.get("text") or ""
        return b["t"] == "p" and b.get("role", "paragraph") == "paragraph" and not b.get("list") and \
            _NUMROLE_RE.match(t) and "\n" not in t.strip()
    cs = [b for b in paras if id(b) in pos and cand(b)]
    from .structure import contents_ids
    _toc = contents_ids(allb) | {id(b) for b in allb if b.get("_tocl")} if hconv_early(None, "numrolelist") else set()
    runs, cur = [], []
    def parent_lv(i):
        hs = [x for x in reversed(allb[:i]) if x["t"] == "p" and is_head(x)]
        return hs[0]["level"] if hs else None
    for b in cs:
        m = _NUMROLE_RE.match(b["text"])
        n, st = int(m.group(1)), m.group(2)
        i = pos[id(b)]
        if cur:
            pb, pn, pst, pi, plv = cur[-1]
            brk = st != pst or n != pn + 1
            if not brk:
                brk = any(x["t"] == "p" and is_head(x) and (plv is None or x["level"] <= plv) for x in allb[pi + 1:i])
            if brk:
                runs.append(cur)
                cur = []
        if not cur:
            cur.append((b, n, st, i, parent_lv(i)))
        else:
            cur.append((b, n, st, i, cur[-1][4]))
    if cur:
        runs.append(cur)
    for run in runs:
        if len(run) < 2:
            continue
        sibs = {id(x[0]) for x in run}
        gov = []
        if v2:
            lens = sorted(len(_rx76.sub("", x[0]["text"]).strip()) for x in run)
            if lens[len(lens) // 2] > 70 or lens[-1] > 110:
                continue
        for b, n, st, i, plv in run:
            child = False
            first = True
            for x in allb[i + 1:]:
                if x["t"] == "break" or (x["t"] == "p" and not (x.get("text") or "").strip() and not x.get("list")):
                    continue
                if id(x) in sibs:
                    break
                if x["t"] == "p" and is_head(x) and (plv is None or x["level"] <= plv):
                    break
                if x["t"] in ("table", "figure"):
                    child = True
                elif x["t"] == "p":
                    if _rx77.match(x.get("text") or ""):
                        continue
                    child = True
                    if v2 and first and _rx78.match(x.get("text") or ""):
                        child = False
                        break
                first = False
            gov.append(child)
        body = gov[:-1]
        if not body or sum(body) < 0.6 * len(body):
            continue
        if hconv_early(None, "numrolelist"):
            if any(id(x[0]) in _toc for x in run):
                fire("s-numroletoc", run[0][0].get("text", "")[:60], n=len(run))
                continue
            if _short_sublist_run(run, allb, sibs):
                fire("s-numrolelist", run[0][0].get("text", "")[:60], n=len(run))
                continue
        if sum(1 for b, *_ in run if _rx79.search(b["text"])) * 2 >= len(run):
            continue
        ph = next((x for x in reversed(allb[:run[0][3]]) if x["t"] == "p" and is_head(x)), None)
        if ph is not None and _rx5.sub("", ph.get("text") or "") in ("목차", "차례", "contents", "tableofcontents", "목록"):
            continue
        if last and not gov[-1]:
            pass
        off = 0
        if v2 and lead:
            j = run[0][3] - 1
            while j >= 0 and allb[j]["t"] == "break" or (j >= 0 and allb[j]["t"] == "p" and not (allb[j].get("text") or "").strip() and not allb[j].get("list")):
                j -= 1
            ld = allb[j] if j >= 0 else None
            lt = (ld.get("text") or "").strip() if ld is not None and ld["t"] == "p" else ""
            if ld is not None and ld["t"] == "p" and ld.get("role", "paragraph") == "paragraph" and not ld.get("list") and \
                    0 < len(lt) <= 20 and "\n" not in lt and not _rx80.search(lt) and \
                    not _rx81.match(lt) and id(ld) in pos:
                plv0 = run[0][4]
                llv = min(5, (plv0 + 1) if plv0 else 2)
                ld["role"], ld["level"] = "heading", llv
                ld.setdefault("hinfo", {"src": "numrole", "fam": None})
                fire("s-numrole", lt[:80], kind="heading", level=llv)
                off = 1
        for b, n, st, i, plv in run:
            lv = min(LIMIT[0], (plv + 1) if plv else 2) + off
            lv = min(LIMIT[0], lv)
            b["role"], b["level"] = "heading", lv
            b.setdefault("hinfo", {"src": "numrole", "fam": None})
            fire("s-numrole", b.get("text", "")[:80], kind="heading", level=lv)
            kids = []
            for x in allb[i + 1:]:
                if id(x) in sibs:
                    break
                if x["t"] == "p" and is_head(x):
                    if plv is not None and x["level"] <= plv + off:
                        break
                    if (x.get("hinfo") or {}).get("src") == "attach" and hconv_early(None, "numroleatt"):
                        break
                    kids.append(x)
            if kids:
                m = min(x["level"] for x in kids)
                if m <= lv:
                    for x in kids:
                        x["level"] = min(LIMIT[0], x["level"] + lv + 1 - m)


def rule_numrun(paras, allb):
    pos = {id(b): i for i, b in enumerate(allb)}
    seq = []
    for b in allb:
        if b["t"] == "p" and (b.get("text") or "").strip():
            seq.append(b)
        elif b["t"] != "p" and b["t"] != "break":
            seq.append(b)
    i = 0
    while i < len(seq):
        run, n0 = [], None
        j = i
        while j < len(seq):
            x = seq[j]
            if x["t"] != "p":
                break
            t = x.get("text") or ""
            m = _NUMROLE_RE.match(t)
            if not m or "\n" in t.strip():
                break
            n = int(m.group(1))
            if run and n != n0 + 1:
                break
            if not run and n != 1:
                break
            run.append(x)
            n0 = n
            j += 1
        if len(run) >= 3:
            plain = [x for x in run if not is_head(x) and not x.get("list")]
            heads = [x for x in run if is_head(x)]
            if plain and heads and all((x.get("hinfo") or {}).get("src") in ("style", None) for x in heads):
                for x in heads:
                    x["role"] = "paragraph"
                    x.pop("level", None)
                    fire("s-numrun", (x.get("text") or "")[:60])
        i = max(j, i + 1)


def rule_leafrun(allb, minrun=2):
    seq = [b for b in allb if (b["t"] == "p" and (b.get("text") or "").strip()) or (b["t"] not in ("p", "break"))]
    n, i = 0, 0
    while i < len(seq):
        b = seq[i]
        if not (b["t"] == "p" and is_head(b)):
            i += 1
            continue
        L = b["level"]
        j = i
        while j + 1 < len(seq) and seq[j + 1]["t"] == "p" and is_head(seq[j + 1]) and seq[j + 1]["level"] == L:
            j += 1
        run = seq[i:j + 1]
        nxt = seq[j + 1] if j + 1 < len(seq) else None
        ok = len(run) >= minrun and (nxt is None or (nxt["t"] == "p" and is_head(nxt) and nxt["level"] < L))
        if ok:
            ok = all(len((x.get("text") or "").strip()) <= 200 and "\n" not in (x.get("text") or "").strip() and not x.get("_parenp")
                     and (x.get("hinfo") or {}).get("src") != "outline" for x in run)
        if ok:
            k = i - 1
            while k >= 0:
                y = seq[k]
                if y["t"] == "p" and is_head(y):
                    if y["level"] < L:
                        break
                    if y["level"] == L:
                        ok = False
                        break
                k -= 1
        if ok:
            for x in run:
                x["role"] = "paragraph"
                x.pop("level", None)
                fire("s-hwpleafrun", (x.get("text") or "")[:60])
                n += 1
        i = j + 1
    return n


def rule_circbox(paras):
    from .structure import BRACKET_RE
    orig = {id(x): x["level"] for x in paras if is_head(x)}
    res = {}
    def circ(x):
        t = x.get("text") or ""
        return bool(_CIRC_ANY.match(t)) and len(_CIRC_MULTI.findall(t)) < 2
    hit = []
    for i, c in enumerate(paras):
        if not (is_head(c) and circ(c)):
            continue
        res[id(c)] = None
        box = CONTAINER.get(id(c))
        if not box:
            continue
        B = None
        for j in range(i - 1, -1, -1):
            x = paras[j]
            if not is_head(x) or orig[id(x)] > orig[id(c)]:
                continue
            if circ(x):
                B = res.get(id(x))
            else:
                B = x
            break
        if B is None or not (_src(B) in ("bracket", "box") or (_src(B) in ("style", "bold") and BRACKET_RE.match(B.get("text") or "")))                 or CONTAINER.get(id(B)) != box or c["level"] > B["level"]:
            continue
        res[id(c)] = B
        hit.append((i, c, B, box))
    cnt = collections.Counter(id(h[2]) for h in hit)
    for i, c, B, box in hit:
        if cnt[id(B)] < 2:
            continue
        old, lv = c["level"], min(LIMIT[0], B["level"] + 1)
        d = lv - old
        sub = []
        for j in range(i + 1, len(paras)):
            x = paras[j]
            if is_head(x):
                if x["level"] <= old or CONTAINER.get(id(x)) != box:
                    break
                sub.append(x)
        _set(c, lv, "s-circbox", title=B.get("text", "")[:60])
        for x in sub:
            _set(x, min(LIMIT[0], x["level"] + d), "s-circbox")


def rule_brkcirc(paras, allb):
    pos = {id(b): i for i, b in enumerate(allb)}
    from .structure import hconv as _hcv, ATTACH_RE as _ATT
    _sq = _hcv(None, "brkcirc2")
    _BR = r"^\s*([<＜〈《≪].*[>＞〉》≫]|\[[^\[\]]*\]|【[^【】]*】)\s*$" if _sq else r"^\s*[<＜〈《≪].*[>＞〉》≫]\s*$"
    def _isbrk(x):
        t = x.get("text") or ""
        if not re.match(_BR, t):
            return False
        if _sq and not _rx82.match(t):
            if _ATT.match(t) or _rx83.match(t):
                return False
            k = pos.get(id(x))
            if k is None or (k > 0 and allb[k - 1]["t"] in ("table", "figure")):
                return False
        return True
    heads = [x for x in paras if is_head(x)]
    orig = {id(x): x["level"] for x in heads}
    _b3 = _hcv(None, "brkcirc3")
    moved_b3 = set()
    def _sz(x):
        return float((x.get("style") or {}).get("size") or 0)
    def circ(x):
        t = x.get("text") or ""
        return bool(_CIRC_ANY.match(t)) and len(_CIRC_MULTI.findall(t)) < 2
    hit = []
    for k, c in enumerate(heads):
        if not circ(c) or k == 0:
            continue
        B = heads[k - 1]
        if circ(B) or not _isbrk(B):
            continue
        if B["level"] > c["level"]:
            if not (_b3 and _sz(B) >= _sz(c) > 0):
                continue
        if id(B) not in pos or id(c) not in pos or any(x["t"] in ("table", "figure") for x in allb[pos[id(B)] + 1:pos[id(c)]]):
            continue
        hit.append((k, c, B))
    cnt = collections.Counter(id(h[2]) for h in hit)
    for k, c, B in hit:
        if cnt[id(B)] < 1:
            continue
        if _b3 and B["level"] > c["level"]:
            _j = k - 2
            while _j >= 0 and orig[id(heads[_j])] > orig[id(c)]:
                _j -= 1
            if _j >= 0 and circ(heads[_j]) and orig[id(heads[_j])] == orig[id(c)] and id(heads[_j]) not in moved_b3:
                continue
        run = [c]
        if _b3 and B["level"] > c["level"]:
            brk = lambda x, _B=B: _isbrk(x) and _sz(x) >= _sz(_B) - 0.5
        elif _hcv(None, "nextnumber"):
            brk = lambda x, _l=orig[id(c)]: _isbrk(x) and orig[id(x)] <= _l
        else:
            brk = _isbrk
        for x in heads[k + 1:]:
            if brk(x):
                break
            if circ(x) and orig[id(x)] == orig[id(c)]:
                run.append(x)
            elif orig[id(x)] <= orig[id(c)]:
                break
        if len(run) < 2:
            continue
        old, lv = c["level"], min(LIMIT[0], B["level"] + 1)
        d = lv - old
        for x in heads[k:]:
            if orig[id(x)] < old or (x is not c and orig[id(x)] == old and not circ(x)) or (x is not c and brk(x)):
                break
            _set(x, min(LIMIT[0], orig[id(x)] + d), "s-brkcirc", title=B.get("text", "")[:60])
            moved_b3.add(id(x))


def rule_angchild(paras):
    from .structure import ANGLE_T_RE
    ang = lambda x: bool(ANGLE_T_RE.match(x.get("text") or ""))
    plain = lambda x: bool(re.match(r"[0-9A-Za-z가-힣(" + ("") + r"]", (x.get("text") or "").lstrip())) and not ang(x)
    hs = [x for x in paras if is_head(x)]
    orig = {id(x): x["level"] for x in hs}
    run = None
    for k, h in enumerate(hs):
        if not ang(h):
            if run and orig[id(h)] <= run[0]:
                run = None
            continue
        if run and orig[id(h)] == run[0]:
            new = run[1]
        elif k and plain(hs[k - 1]) and orig[id(hs[k - 1])] == orig[id(h)] :
            new = min(LIMIT[0], h["level"] + 1)
            run = (orig[id(h)], new)
        else:
            run = None
            continue
        d = new - orig[id(h)]
        old = orig[id(h)]
        _set(h, new, "s-angchild")
        for j in range(k + 1, len(hs)):
            x = hs[j]
            if orig[id(x)] <= old:
                break
            _set(x, min(LIMIT[0], orig[id(x)] + d), "s-angchild")


_OPT_Q = _rx84
_OPT_A = _rx85


_ROMPART = _rx86


def rule_bandsib(heads, cfg=None):
    from .structure import hconv as _hc2
    cfg = cfg or {}
    last_b, last_nb = None, None
    for b in heads:
        if not b.get("_banner"):
            last_nb = b
            last_b = None
            continue
        L = b["level"]
        if last_b is not None:
            tgt = last_b["level"]
        elif last_nb is not None and last_nb["level"] >= 2:
            p = last_nb
            psz = (p.get("style") or {}).get("size") or 0
            bsz = (b.get("style") or {}).get("size") or 0
            if num_key(b.get("text", ""))[0] is not None:
                tgt = L
            elif num_key(p.get("text", ""))[0] is not None or (_hc2(cfg, "bandroman") and _ROMPART.match(p.get("text", ""))):
                tgt = p["level"] + 1
            elif psz > bsz + 0.4 and _src(p) in ("style", "bold"):
                tgt = p["level"]
            else:
                tgt = L
        else:
            tgt = L
        if tgt != L and 1 < tgt <= 6:
            _set(b, tgt, "s-bandsib", before_peer=last_b is not None)
        last_b = b

    def _fc(x):
        st = x.get("style") or {}
        return (round(st.get("size") or 0, 1), bool(st.get("bold")), _src(x))
    lv_by = collections.defaultdict(set)
    for b in heads:
        if b.get("_banner"):
            lv_by[_fc(b)].add(b["level"])
    for b in heads:
        if not b.get("_banner") and _fc(b)[0] and len(lv_by.get(_fc(b), ())) == 1:
            t = next(iter(lv_by[_fc(b)]))
            if b["level"] > t >= 2:
                _set(b, t, "s-bandsib", why="face")


def rule_optnest(heads):
    i = 1
    n = len(heads)
    while i < n:
        q = heads[i - 1]
        L = q["level"]
        if not (_OPT_Q.match(q.get("text") or "") and heads[i]["level"] == L and L < 6):
            i += 1
            continue
        run, j, exp = [], i, "A"
        while j < n:
            h = heads[j]
            if h["level"] > L:
                j += 1
                continue
            m = _OPT_A.match(h.get("text") or "") if h["level"] == L else None
            if not m or m.group(1) != exp:
                break
            run.append(j)
            exp = chr(ord(exp) + 1)
            j += 1
        if len(run) < 3 or run[0] != i:
            i += 1
            continue
        end = j
        last = run[-1]
        if end < n and heads[end]["level"] == L and not _OPT_Q.match(heads[end].get("text") or "") and not _OPT_A.match(heads[end].get("text") or "") \
                and _nn_face(heads[end], heads[last]) and (end + 1 >= n or heads[end + 1]["level"] < L or _OPT_Q.match(heads[end + 1].get("text") or "")):
            end += 1
            while end < n and heads[end]["level"] > L:
                end += 1
        for k in range(i, end):
            _set(heads[k], min(LIMIT[0], heads[k]["level"] + 1), "s-optnest")
        i = end
    return


def hconv_early(cfg, name):
    if not _HCV2:
        from .structure import hconv
        _HCV2.append(hconv)
    return _HCV2[0](cfg, name)


_RTF_STRUCT = _rx87
_RTF_OPT = _rx88
_RTF_SIGN = _rx89


def rule_rtfdemote(paras, cfg):
    from .structure import HEADSTYLE_RE
    import collections
    szs = collections.Counter()
    for b in paras:
        if not is_head(b) and len((b.get("text") or "").strip()) >= 50 and (b.get("style") or {}).get("size"):
            szs[b["style"]["size"]] += 1
    if not szs:
        for b in paras:
            if (b.get("style") or {}).get("size"):
                szs[b["style"]["size"]] += 1
    body = szs.most_common(1)[0][0] if szs else 0
    heads = [b for b in paras if is_head(b)]
    first = heads[0] if heads else None
    idx = {id(b): i for i, b in enumerate(paras)}

    def demote(b, rule):
        _set(b, 0, rule)
        b["_parenp"] = True
    for b in heads:
        t = (b.get("text") or "").strip()
        pi = b.get("pinfo") or {}
        sz = (b.get("style") or {}).get("size") or 0
        sn = (pi.get("style_name") or "").strip()
        if _rx90.fullmatch(sn):
            demote(b, "s-rtftoc")
            continue
        if b.get("outline") or HEADSTYLE_RE.search(sn):
            continue
        small = not sz or not body or sz <= body + 0.5
        m = _rx91.fullmatch(t)
        if m and small and b is not first and len(m.group(1).split()) <= 5 and not _RTF_STRUCT.match(m.group(1)) and not _rx30.search(m.group(1))                 and not m.group(2).rstrip().endswith(":") and not _rx92.match(t) and not (hconv_early(cfg, "wordlabel") and titlekin.count_label(t)):
            demote(b, "s-rtflabelval")
            continue
        i = idx.get(id(b), -1)
        nxt = paras[i + 1] if 0 <= i + 1 < len(paras) else None
        if small and nxt is not None and _RTF_SIGN.match((nxt.get("text") or "").strip()) and len(t.split()) <= 8 and not _rx93.search(t):
            demote(b, "s-rtfsignparty")
            continue
        if small and t.endswith("?") and nxt is not None and len((nxt.get("text") or "").split()) <= 14 and _RTF_OPT.match((nxt.get("text") or "").strip()):
            demote(b, "s-rtfformq")
            continue
        if _rx94.search(t):
            demote(b, "s-rtfpagechrome")
            continue


def rule_hcompact(heads):
    stack = []
    for b in heads:
        o = b["level"]
        while stack and stack[-1][0] >= o:
            stack.pop()
        n = o if not stack else min(LIMIT[0], stack[-1][1] + 1)
        stack.append((o, n))
        if n != o:
            _set(b, n, "s-hcompact", was=o)


_DXCHROME = _rx95


_DXFIELD = _rx96


def rule_dxfield(heads):
    for b in heads:
        if b.get("_authlv") or not is_head(b):
            continue
        if _DXFIELD.match((b.get("text") or "").strip()):
            _set(b, 0, "s-dxfield")


_DXLABEL = _rx97
_HEADSTY = _rx98


def rule_dxlabel(heads):
    for b in heads:
        if not is_head(b):
            continue
        if b.get("_authlv") and _HEADSTY.search((b.get("pinfo") or {}).get("style_name") or ""):
            continue
        t = (b.get("text") or "").strip()
        if "\n" not in t and _DXLABEL.match(t) and (_rx99.search(t) or _rx100.search(t)):
            _set(b, 0, "s-dxlabel")


def rule_dxchrome(heads):
    for b in heads:
        if b.get("_authlv") or not is_head(b):
            continue
        t = (b.get("text") or "").strip()
        if _DXCHROME.search(t):
            _set(b, 0, "s-dxchrome")


_SERIES = re.compile(r"(\(?)(\d{1,2}|[IVXLC]{1,6}|[ivxlc]{1,6}|[A-Z]|[a-z]|[\uac00-\ud7a3])([.)]+)(?=\s)")


def rule_series(paras, cfg=None):
    from .emit import _bold_title, _let_next

    def mark(b):
        m = _SERIES.match((b.get("text") or "").strip())
        return m and (m.group(1) + m.group(3), "0" if m.group(2).isdigit() else "A" if m.group(2).isupper() else "a", m.group(2))

    def follows(a, c):
        return a[:2] == c[:2] and (int(c[2]) == int(a[2]) + 1 if a[1] == "0" else _let_next(a[2].lower(), c[2].lower()))
    paras = [b for b in paras if not b.get("in_cell")]
    if not any(is_head(b) for b in paras):
        return
    ms = [mark(b) for b in paras]
    for i, (b, m) in enumerate(zip(paras, ms)):
        li = b.get("list") or {}
        if m is None or is_head(b) or b.get("_tocl") or not li.get("explicit") or not li.get("ordered") or b.get("role", "paragraph") != "paragraph" or not _bold_title(b):
            continue
        near = []
        for step in (range(i - 1, -1, -1), range(i + 1, len(paras))):
            top, j = 9, None
            for k in step:
                if ms[k] and (follows(ms[k], m) if k < i else follows(m, ms[k])):
                    j = k
                    break
                if ms[k] and ms[k][:2] == m[:2] and ms[k][2] == m[2]:
                    break
                if is_head(paras[k]):
                    top = min(top, paras[k]["level"])
            near.append((j, top))
        j, top = near[0] if near[0][0] is not None or m[2].lower() not in ("1", "a", "i", "\uac00") else near[1]
        if j is None or not is_head(paras[j]) or j > i and top < paras[j]["level"]:
            if not any(k is not None and paras[k].get("list") for k, _ in near):
                b["_notitem"] = True
            continue
        b.pop("list", None)
        b["role"], b["level"] = "heading", paras[j]["level"]
        fire("s-series", (b.get("text") or "")[:60], level=b["level"])


def rule_declared(paras, cfg=None):
    if not any(b.get("_decl") for b in paras):
        return
    if hconv_early(cfg, "decl"):
        for b in paras:
            if b.get("role", "paragraph") == "paragraph" and b.get("_authlv") and b.get("hinfo") and not b.get("_parenp") and not b.get("in_cell") \
                    and not b.get("list") and 0 < len((b.get("text") or "").strip()) <= (300 if hconv_early(cfg, "declall") else 150) and "\n" not in (b.get("text") or "").strip():
                _set(b, min(LIMIT[0], b["_authlv"]), "s-declared-keep")
    declared = [b for b in paras if b.get("_authlv") and is_head(b) and (b.get("text") or "").strip() and not b.get("in_cell")]
    if len(declared) < 2:
        return
    for b in paras:
        if is_head(b) and not b.get("_authlv") and not b.get("is_title") and not b.get("_peer") and hconv_early(cfg, "decl"):
            _set(b, 0, "s-declared")
            b["_parenp"] = True
    if hconv_early(cfg, "decllit"):
        for b in declared:
            if is_head(b):
                _set(b, min(LIMIT[0], b["_authlv"]), "s-declared-level")
        if any(b.get("_peer") for b in paras):
            from . import declpeer
            declpeer.levels([b for b in paras if is_head(b)], 10.0)
        if (cfg or {}).get("_fmt") in ("docx", "doc", "rtf", "odt") and hconv_early(cfg, "decltop"):
            from . import declpeer
            declpeer.order_top(paras, [b for b in paras if is_head(b)], 10.0, _set)
            return
        t = next((n for n, b in enumerate(paras) if is_head(b) and b.get("is_title")), None)
        if t is not None and not paras[t].get("_authlv") and hconv_early(cfg, "decltitover") and min(b["_authlv"] for b in declared) == 1:
            for b in paras[t + 1:]:
                if is_head(b):
                    _set(b, min(LIMIT[0], b["level"] + 1), "s-decltitover")


def rule_authored(heads, cfg, first_text=None):
    heads = [b for b in heads if is_head(b)]
    auth = [b for b in heads if b.get("_authlv")]
    if len(auth) < 2 or len(auth) * 3 < len(heads):
        return
    base = min(b["_authlv"] for b in auth)
    new = {}
    stack = []
    for b in auth:
        o = b["_authlv"] - base + 1
        while stack and stack[-1][0] >= o:
            stack.pop()
        n = 1 if not stack else min(LIMIT[0], stack[-1][1] + 1)
        stack.append((o, n))
        new[id(b)] = n
    _dx = (cfg or {}).get("_fmt") in ("docx", "doc")
    if len(auth) >= ((2 if hconv_early(cfg, "odtauthonly2") else 3) if (not _dx and hconv_early(cfg, "odtauthonly3")) else 5) and hconv_early(cfg, "dxauthonly" if _dx else "odtauthonly") \
            and (_dx or not hconv_early(cfg, "odtlooksty")):
        for b in [x for x in heads if id(x) not in new
                  and not (not _dx and hconv_early(cfg, "odtauthonlyk") and (x.get("outline") or x.get("inh_outline") or (x.get("hinfo") or {}).get("src") == "outline"))
                  and not (not _dx and x.get("title_builtin") and hconv_early(cfg, "odttitlex"))]:
            _set(b, 0, "s-odtauthonly")
            if not _dx:
                b["_dem"] = True
        heads = [b for b in heads if id(b) in new or (b.get("role") == "heading" and b.get("level"))]
    ds = []
    cur = None
    for b in heads:
        if id(b) in new:
            cur = new[id(b)] - b["level"]
        ds.append(cur)
    nxt = None
    for k in range(len(heads) - 1, -1, -1):
        if ds[k] is None:
            ds[k] = nxt
        elif id(heads[k]) in new:
            nxt = new[id(heads[k])] - heads[k]["level"]
    for b, d in zip(heads, ds):
        if id(b) in new:
            _set(b, new[id(b)], "s-odtauth")
        elif d is not None:
            _set(b, max(1, min(LIMIT[0], b["level"] + d)), "s-odtauth", inferred=True)
    if first_text is not None and hconv_early(cfg, "dxauthtitle" if _dx else "odtauthtitle"):
        hs = [b for b in heads if is_head(b)]
        if hs and hs[0] is first_text and hs[0]["level"] == 1 and sum(1 for b in hs[1:] if b["level"] == 1) >= 2:
            for b in hs[1:]:
                _set(b, min(LIMIT[0], b["level"] + 1), "s-odtauthtitle")


def cleanup(blocks, cfg=None):
    from .structure import hconv as _hca
    _ATT_BARE[0] = bool(_hca(cfg, "attdiv") and (cfg or {}).get("_fmt") in ("hwp", "hwpx"))
    LIMIT[0] = 12 if (cfg or {}).get("_fmt") in ("hwp", "hwpx") and _hca(cfg, "deeplevels") else 6
    cfg = cfg or {}
    if cfg.get("no_heading_cleanup"):
        return blocks
    import os
    on = set((cfg.get("heading_rules") or os.environ.get("ATPARSER_HT_RULES") or "toc,hfake,sib,hfix").split(","))
    paras = _flat(blocks)
    del _SEQ[:]
    _SEQPOS.clear()
    if cfg.get("_fmt") == "odt" and _hca(cfg, "odttmgap") or cfg.get("_fmt") in FLOW_FMTS and _hca(cfg, "tablegap"):
        _seqflat(blocks)
    allb = []

    def _all(bl):
        for b in bl:
            if b["t"] == "box":
                _all(b.get("kids", []))
            else:
                allb.append(b)
    _all(blocks)
    cfg = dict(cfg, _all_blocks=allb)
    from .structure import hconv as _hcp
    _PUANUM[0] = _hcp(cfg, "puanum")
    _HWPFAM[0] = bool(_hcp(cfg, "hwpfam") and cfg.get("_fmt") in ("hwp", "hwpx"))
    if "toc" in on:
        rule_toc(paras, cfg)
    if "hfake" in on:
        rule_hfake(paras, [b for b in paras if is_head(b)], cfg)
    if hconv_early(cfg, "odtparen") and cfg.get("_fmt") in ("odt", "docx", "doc", "rtf"):
        for b in paras:
            if is_head(b) and _rx101.fullmatch((b.get("text") or "").strip()):
                if hconv_early(cfg, "subpara") and cfg.get("_fmt") == "odt" and (b.get("outline") is not None or b.get("inh_outline") is not None) \
                        and sum(1 for x in paras if is_head(x) and paras.index(x) < paras.index(b)) == 1:
                    continue
                _set(b, 0, "s-odtparen")
                b["_parenp"] = True
    if hconv_early(cfg, "labelpara") and cfg.get("_fmt") in ("docx", "doc", "rtf"):
        _LBL_WORDS = {"subject", "to", "from", "cc", "date", "ref", "reference", "your ref", "our ref"}
        for b in paras:
            if not is_head(b):
                continue
            t = (b.get("text") or "").strip()
            m = _rx102.fullmatch(t)
            if cfg.get("_fmt") == "rtf" and not b.get("outline") and hconv_early(cfg, "rtflblval") and _rx103.fullmatch(t):
                _set(b, 0, "s-rtflblval")
                b["_parenp"] = True
                continue
            if _rx104.fullmatch(t) or (
                    m and (_rx105.fullmatch(m.group(2)) or m.group(1).lower() in _LBL_WORDS)):
                _set(b, 0, "s-labelpara")
                b["_parenp"] = True
                continue
            if hconv_early(cfg, "labelpara2") and cfg.get("_fmt") in ("docx", "doc") and b.get("outline") is None and b.get("inh_outline") is None \
                    and not _rx106.search(t) and any(is_head(x) for x in paras[:paras.index(b)]):
                m2 = _rx107.fullmatch(t)
                if m2 and len(m2.group(1)) <= 30:
                    _set(b, 0, "s-labelpara2")
                    b["_parenp"] = True
    if hconv_early(cfg, "pleasepara") and cfg.get("_fmt") in ("docx", "doc", "rtf", "odt"):
        for b in paras:
            if not is_head(b):
                continue
            t = (b.get("text") or "").strip()
            if _rx108.match(t) and not t.endswith(":"):
                _set(b, 0, "s-pleasepara")
                b["_parenp"] = True
    if cfg.get("_fmt") == "rtf" and hconv_early(cfg, "rtfdemote"):
        rule_rtfdemote(paras, cfg)
    if "anchor" in on:
        rule_anchor([b for b in paras if is_head(b)], cfg)
    from .structure import hconv
    if hconv(cfg, "fieldtitle"):
        rule_fieldtitle(paras, dict(cfg, _blocks=blocks))
    if hconv(cfg, "masthead"):
        rule_masthead(paras, [b for b in paras if is_head(b)], cfg)
    if hconv(cfg, "titlelead"):
        rule_titlelead([b for b in paras if is_head(b)], cfg)
    if hconv(cfg, "titlemerge"):
        rule_titlemerge([b for b in paras if is_head(b)], paras, cfg)
    if hconv(cfg, "leadtitle2"):
        rule_leadtitle([b for b in paras if is_head(b)], paras, cfg)
    if hconv(cfg, "titleshift"):
        rule_titleshift([b for b in paras if is_head(b)], cfg, paras)
    if hconv(cfg, "front"):
        rule_front([b for b in paras if is_head(b)], cfg)
    if hconv(cfg, "nnfam") and not cfg.get("slides"):
        rule_nnfam(paras)
    if hconv(cfg, "dotfam") and not cfg.get("slides"):
        rule_dotfam(paras)
    if "sib" in on:
        rule_sib([b for b in paras if is_head(b)])
    if hconv(cfg, "bigsec") and not cfg.get("slides"):
        rule_bigsec(paras, allb)
    if hconv(cfg, "famfill") and not cfg.get("slides"):
        rule_famfill(paras, famlong=hconv(cfg, "famlong") and cfg.get("_fmt") in ("docx", "doc", "odt", "rtf"))
    if hconv(cfg, "famgap") and not cfg.get("slides"):
        rule_famgap(paras)
    if hconv(cfg, "solohead") and not cfg.get("slides") and cfg.get("_fmt") in FLOW_FMTS:
        rule_solohead(paras, dict(cfg, _blocks=blocks))
    if "hfix" in on:
        rule_hfix([b for b in paras if is_head(b)], paras, cfg)
    if hconv(cfg, "sizestack"):
        rule_sizestack([b for b in paras if is_head(b)], cfg)
        if hconv(cfg, "sibpost") and "sib" in on and not cfg.get("slides") and cfg.get("_fmt") in FLOW_FMTS:
            rule_sib([b for b in paras if is_head(b)], "s-sibpost")
    if hconv(cfg, "onetitle"):
        rule_onetitle([b for b in paras if is_head(b)], cfg)
    if hconv(cfg, "attkid") and cfg.get("_fmt") in ("hwp", "hwpx"):
        rule_attkid([b for b in paras if is_head(b)])
    if hconv(cfg, "circkid") and cfg.get("_fmt") in ("hwp", "hwpx"):
        rule_circkid([b for b in paras if is_head(b)])
    if hconv(cfg, "circrole") and cfg.get("_fmt") in ("hwp", "hwpx"):
        rule_circrole(paras, allb, fam=hconv(cfg, "circfam"), last=hconv(cfg, "circlast"), seq=hconv(cfg, "circseq"), restart=hconv(cfg, "circrestart"))
    if hconv(cfg, "clausecirc") and cfg.get("_fmt") in ("hwp", "hwpx"):
        rule_clausecirc(paras, allb)
    if hconv(cfg, "sumcirc") and cfg.get("_fmt") in ("hwp", "hwpx"):
        rule_sumcirc(paras, allb)
    if hconv(cfg, "capstier"):
        rule_capstier([b for b in paras if is_head(b)], cfg)
    if hconv(cfg, "encl"):
        rule_encl(paras, bullets=hconv(cfg, "encl_bullet"), circ=hconv(cfg, "enclcirc"), bul=hconv(cfg, "enclbul") or ((hconv(cfg, "enclbul2") or hconv(cfg, "enclbul3")) and cfg.get("_fmt") in ("hwp", "hwpx")), bul2=(hconv(cfg, "enclbul2") or hconv(cfg, "enclbul3")) and cfg.get("_fmt") in ("hwp", "hwpx"), bul3=hconv(cfg, "enclbul3") and cfg.get("_fmt") in ("hwp", "hwpx"), samesib=hconv(cfg, "odtsamesib") and cfg.get("_fmt") == "odt")
    if hconv(cfg, "circbox") and cfg.get("_fmt") in ("hwp", "hwpx"):
        rule_circbox(paras)
    if hconv(cfg, "brkcirc") and cfg.get("_fmt") in ("hwp", "hwpx"):
        rule_brkcirc(paras, allb)
    if hconv(cfg, "angchild") and cfg.get("_fmt") in ("hwp", "hwpx"):
        rule_angchild(paras)
    if (hconv(cfg, "numrole") or hconv(cfg, "numrole2")) and cfg.get("_fmt") in ("hwp", "hwpx"):
        rule_numrole(paras, allb, v2=hconv(cfg, "numrole2"), lead=hconv(cfg, "numlead"))
    if hconv(cfg, "numrun") and cfg.get("_fmt") in ("hwp", "hwpx"):
        rule_numrun(paras, allb)
    if hconv(cfg, "lblsib") and not cfg.get("slides"):
        rule_lblsib([b for b in paras if is_head(b)], cfg)
    if hconv(cfg, "tiergap"):
        rule_tiergap([b for b in paras if is_head(b)], cfg)
    if hconv(cfg, "tocleaf"):
        rule_tocleaf([b for b in paras if is_head(b)], cfg)
    from .structure import hconv as _hc2
    if _hc2(cfg, "scriptmirror"):
        rule_scriptmirror([b for b in paras if is_head(b)], cfg, paras)
    if _hc2(cfg, "tocreflv"):
        hs = [b for b in paras if is_head(b)]
        if sum(1 for b in hs if b["level"] == 1) == 1:
            for b in hs:
                if b.get("_tocref") and b["level"] > 2:
                    _set(b, 2, "s-tocreflv")
    if _hc2(cfg, "optnest") and cfg.get("_fmt") in ("odt", "docx", "doc", "rtf"):
        rule_optnest([b for b in paras if is_head(b)])
    if _hc2(cfg, "bandsib") and cfg.get("_fmt") in ("odt", "docx", "doc", "rtf"):
        rule_bandsib([b for b in paras if is_head(b)], cfg)
    if _hc2(cfg, "sibx") and cfg.get("_fmt") in ("odt", "docx", "doc", "rtf"):
        rule_sibx([b for b in paras if is_head(b)], cfg)
    if _hc2(cfg, "r152Anumpeer") and cfg.get("_fmt") in ("odt", "docx", "doc", "rtf"):
        rule_numpeer([b for b in paras if is_head(b)], cfg)
    if _hc2(cfg, "noticetitle") and cfg.get("_fmt") in ("hwp", "hwpx") and not cfg.get("slides"):
        rule_noticetitle(paras)
    if _hc2(cfg, "hwpchain") and cfg.get("_fmt") in ("hwp", "hwpx") and not cfg.get("slides"):
        rule_hwpchain([b for b in paras if is_head(b)], cfg)
    if _hc2(cfg, "hwpprecover") and cfg.get("_fmt") in ("hwp", "hwpx") and not cfg.get("slides"):
        rule_hwpprecover([b for b in paras if is_head(b)], cfg, paras)
    if _hc2(cfg, "hwponetitle") and cfg.get("_fmt") in ("hwp", "hwpx") and not cfg.get("slides"):
        rule_hwponetitle([b for b in paras if is_head(b)], cfg)
    if _hc2(cfg, "samelook") and cfg.get("_fmt") in ("hwp", "hwpx") and not cfg.get("slides"):
        from . import hwplevel
        hwplevel.rule_samelook([b for b in paras if is_head(b)], _set)
    if _hc2(cfg, "hwpleafrun") and cfg.get("_fmt") in ("hwp", "hwpx") and not cfg.get("slides"):
        rule_leafrun(allb)
    if _hc2(cfg, "r151Bcompact") and cfg.get("_fmt") in ("hwp", "hwpx") and not cfg.get("slides"):
        rule_hcompact([b for b in paras if is_head(b)])
    if _hc2(cfg, "samelook") and cfg.get("_fmt") in ("hwp", "hwpx") and not cfg.get("slides"):
        hwplevel.settle([b for b in paras if is_head(b)], allb, _set)
    if _hc2(cfg, "sameclass") and cfg.get("_fmt") in ("hwp", "hwpx") and not cfg.get("slides"):
        from . import hwpclass, hwplevel
        from .structure import BULLET_RE, TOP_BULLETS
        if _hc2(cfg, "famgap") and _hc2(cfg, "famgap2"):
            rule_famgap(paras)
        _new = hwpclass.same_class(allb, lambda b: CONTAINER.get(id(b), 0), BULLET_RE, TOP_BULLETS, _set)
        if _hc2(cfg, "samenumber"):
            _new += hwpclass.same_number(allb, lambda b: CONTAINER.get(id(b), 0), _set)
        if _hc2(cfg, "raised"):
            _new += hwpclass.raised(allb, BULLET_RE, TOP_BULLETS, _set)
        if _new and _hc2(cfg, "samelook"):
            hwplevel.settle([b for b in paras if is_head(b)], allb, _set)
    if _hc2(cfg, "titlebox") and cfg.get("_fmt") in ("hwp", "hwpx") and not cfg.get("slides"):
        from .hwplevel import rule_titlebox
        rule_titlebox([b for b in paras if is_head(b)], _set)
    if _hc2(cfg, "lastannex") and cfg.get("_fmt") in ("hwp", "hwpx") and not cfg.get("slides"):
        from .hwplevel import rule_lastannex
        rule_lastannex([b for b in paras if is_head(b)], allb, _set)
    if LIMIT[0] > 6:
        LIMIT[0] = 6
        for b in paras:
            if is_head(b) and b["level"] > 6:
                _set(b, 6, "s-deeplevels")
    if _hc2(cfg, "hwxformrow") and cfg.get("_fmt") == "hwpx":
        _last = 0
        for b in paras:
            if is_head(b) and not b.get("_rulea_h"):
                _last = b["level"]
            elif b.get("_rulea_h") and b.get("role", "paragraph") == "paragraph":
                if _last and b.get("_tabname"):
                    fire("s-tabname", b["text"][:60])
                    continue
                _set(b, min(LIMIT[0], _last + 1), "s-hwxformrow-h")
    if callable(cfg.get("heading_model")):
        apply_model(paras, cfg["heading_model"], cfg.get("hm_guard"))
    return blocks

from . import rsinfer as _rsinfer
_rsinfer.install_headtree(globals())
