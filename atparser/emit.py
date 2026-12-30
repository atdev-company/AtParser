"""Turns the intermediate representation into JSON and Markdown."""
import html
import json
import os
import re
from . import _nat as _NAT
from . import compactmd
import re as _re_hoist
def _hcv_q(name):
    from .structure import hconv
    return hconv(None, name)


_rxcl = re.compile(r"^\s*(?:\d{1,3}|[A-Za-z])[.)]\s+")
_rx1 = _re_hoist.compile('^(?P<ind> *)(?P<mk>[-*+]\\s+|\\d{1,3}[.)]\\s+|\\(?[a-zA-Z][.)]\\s+)(?P<tx>.*)$')
_rx2 = _re_hoist.compile('^\\(?[a-zA-Z][.)]\\s')
_rx3 = _re_hoist.compile('^\\(?\\d{1,3}[.)]\\s')
_rx4 = _re_hoist.compile('^\\d+(?:\\.\\d+)+\\.?\\s')
_rx5 = _re_hoist.compile('\\d')
_rx6 = _re_hoist.compile('\\(?[a-zA-Z][.)]')
_rx7 = _re_hoist.compile('^\\(?[aA][.)]')
_rx8 = _re_hoist.compile('[\U000f02b1-\U000f02c4]')
_rx9 = _re_hoist.compile('^(?P<ind> *)(?P<b>[-*+]\\s+)?(?P<c>[\\u2460-\\u2473\\u3260-\\u326d]\\s*\\S.*)$')
_rx10 = _re_hoist.compile('[\\u2460-\\u2473]')
_rx11 = _re_hoist.compile('^(?P<ind> *)(?P<n>\\d{1,2}[.)]\\s+\\S.*)$')
_rx12 = _re_hoist.compile('^(?P<ind> *)(?P<h>[\\uac00-\\ud7a3][.)]\\s+\\S.*)$')
_rx13 = _re_hoist.compile('(?m)^ {0,3}[\\u2460-\\u2473]')
_rx14 = _re_hoist.compile('\\n[ \\t]*\\n')
_rx15 = _re_hoist.compile('^ {1,3}(?=[\\u2460-\\u2473])')
_rx16 = _re_hoist.compile('^(\\d{1,2}(?:\\.\\d{1,2})+)(?:\\.|:)?\\s+(?!\\s*[\\u2013\\u2014-])\\S')
_rx17 = _re_hoist.compile('(\\s\\d{1,3}(/\\d{1,3})?|[.\\u2026]{3,}\\s*\\d*)\\s*$')
_rx18 = _re_hoist.compile('&amp;(?!#?\\w+;)')
_rx19 = _re_hoist.compile('\\$([^$\\n]*\\\\[^$\\n]*)\\$')
_rx20 = _re_hoist.compile('(?m)^(\\s*)>')
_rx21 = _re_hoist.compile('^(?:(?:https?|ftp|mailto):\\S*|www\\.\\S+|\\S+@\\S+\\.\\S+|[\\w-]+(?:\\.[\\w-]+)+(?:[/?#]\\S*)?)$', 2)
_rx22 = _re_hoist.compile('링크|주소|사이트|홈페이지|웹|\\burl\\b|\\blinks?\\b|\\bwebsite\\b|\\bsite\\b|\\baddress\\b|\\bhttps?\\b', 2)
_rx23 = _re_hoist.compile('\\[([^\\[\\]]*)\\]\\((\\S+?)\\)(\\s*)\\[([^\\[\\]]*)\\]\\(\\2\\)')
_rx24 = _re_hoist.compile('^\\s*(?:[^\\w\\s(\\"\'\\[]|\\d{1,3}[.)\\s]|\\(\\d{1,3}\\)|[\\uac00-\\ud7a3A-Za-z][.)]\\s|\\(\\w\\)|[\\u2160-\\u217f\\u2460-\\u2473])')
_rx25 = _re_hoist.compile('^[ \\t]*(?:[-*+][ \\t]|\\d{1,3}[.)][ \\t])')
_rx26 = _re_hoist.compile('^\\s*[(\\[〈<【][^()\\[\\]〈〉<>【】]{1,15}[)\\]〉>】]')
_rx27 = _re_hoist.compile('(다|니다|세요|해요|어요|아요|에요|예요|습니까|시오|음|함|됨)\\s*[.。!?]\\s*[\\"”’\')]*\\s*$|[.。]\\s*$')
_rx28 = _re_hoist.compile('[\U000f0000-\U000ffffd]\\s*\\S')
_rx29 = _re_hoist.compile('^[\U000f0000-\U000ffffd]\\s*')
_rx30 = _re_hoist.compile('^(?:#{1,6}(?:\\s|$)|[-*+](?:\\s|$)|\\d{1,3}[.)](?:\\s|$)|>|\\|)')
_rx31 = _re_hoist.compile('\\s*<br>\\s*')
_rx32 = _re_hoist.compile('\\s+')
_rx33 = _re_hoist.compile('^\\s*(?:[\\u203b\\uff0a*]\\s*\\S.*|.*\\[\\s*별지\\s*제?\\s*\\d+\\s*호(?:\\s*의\\s*\\d+)?\\s*서식\\s*\\].*|\\(\\s*[앞뒤]\\s*쪽\\s*\\))\\s*$', 16)
_rx34 = _re_hoist.compile('^(?:table|tab\\.|tabel|tabla|tabela|tabelle|tableau|\\u8868|\\ud45c)\\s*[\\dIVXivx]+\\b', 2)
_rx35 = _re_hoist.compile('^\\s*\\(?([a-zA-Z]|[ivxIVX]{1,4})[.)]\\s')
_rx36 = _re_hoist.compile('\\n(?=\\s*(?:[\\u2460-\\u2473\\u3260-\\u327f\\u2776-\\u277f]|\\([^()]{1,30}\\)\\s*\\S|\\d{1,2}[.)]\\s))')
_rx37 = _re_hoist.compile('\\n(?=\\s*(?:[\\u2460-\\u2473\\u3260-\\u327f\\u2776-\\u277f]|\\([^()]{1,30}\\)\\s*\\S|\\d{1,2}[.)]\\s|[\\u2780-\\u2793\\u261e\\u21b3*\\ue000-\\uf8ff\\U000f0000-\\U000ffffd]\\s*\\S))')
_rx38 = _re_hoist.compile('\\s*[\\u2780-\\u2793\\u261e\\u21b3*\\ue000-\\uf8ff\\U000f0000-\\U000ffffd]')
_rx39 = _re_hoist.compile('\\s*[^\\s:\\uff1a()\\d][^\\s:\\uff1a()]{1,14}(?:\\([^()\\n]{1,25}\\))?\\s*[:\\uff1a]\\s*\\S')
_rx40 = _re_hoist.compile('\\s*[\\u2460-\\u2473\\u3260-\\u327f\\u2776-\\u277f]')
_rx41 = _re_hoist.compile('[\\u2192\\u21d2~,]\\s*$')
_rx42 = _re_hoist.compile('[\\u261e\\u21b3*\\ue000-\\uf8ff\\U000f0000-\\U000ffffd]')
_rx43 = _re_hoist.compile('\\d{1,3}')
_rx44 = _re_hoist.compile('\\d{1,3}\\s+\\S')
_rx45 = _re_hoist.compile('^[\\ue000-\\uf8ff]+\\s*(?=\\S)')
_rx46 = _re_hoist.compile('\\S\\s?[-\\u2013]\\s*$')
_rx47 = _re_hoist.compile('\\s*[-\\u2013]')
_rx48 = _re_hoist.compile('[-\\u2013]\\s*$')
_rx49 = _re_hoist.compile('\\s{0,3}#{1,6}(\\s|$)')
_rx50 = _re_hoist.compile('^(\\s*)(\\d{1,3})[.)]\\s')
_rx51 = _re_hoist.compile('^(\\s*)- (\\d{1,3})\\.\\d{1,3}(?![\\d.])')
_rx52 = _re_hoist.compile('#{1,6} \\S')

BULLET_CHARS = "•·∙◦‣⁃○●◎◇◆□■▪▫▶▷►▸➢➤⇒⇨➔➜➙➛➝➞✓✔※★☆❍❏❑▣◈◉-–—*+ㅇ"


_HCV = []


def _hcv(name):
    if not _HCV:
        from .structure import hconv
        _HCV.append(hconv)
        globals()['_hcv'] = __import__("functools").partial(hconv, None)
    return _HCV[0](None, name)


_NS_ITEM = _rx1
_NS_ALPHA = _rx2
_NS_NUM = _rx3
_NS_DOT = _rx4


def _ns_kind(t, mk):
    t = t.strip()
    if _NS_ALPHA.match(t):
        return "alpha"
    if _NS_DOT.match(t):
        return "dot"
    if _NS_NUM.match(t) or _rx5.match(mk):
        return "num"
    if _rx6.match(mk):
        return "alpha"
    return "bul"


def _ns_lead(t):
    t = t.rstrip()
    return t.endswith((":", "\uff1a")) and len(t.split()) >= 3


def nest_items(items, lead, alpha):
    n = len(items)

    def bump(a, b):
        for k in range(a, b):
            items[k]["lvl"] += 1
    if alpha:
        i = 0
        while i < n - 1:
            if items[i]["kind"] == "num":
                L = items[i]["lvl"]
                j = i + 1
                if items[j]["lvl"] == L and items[j]["kind"] == "alpha" and _rx7.match(items[j]["tx"].strip()):
                    k = j
                    while k < n and (items[k]["lvl"] > L or (items[k]["lvl"] == L and items[k]["kind"] == "alpha")):
                        k += 1
                    bump(j, k)
                    i = j
                    continue
            i += 1
    if lead:
        i = 0
        while i < n - 1:
            if _ns_lead(items[i]["tx"]) and items[i]["kind"] == "num" and items[i + 1]["lvl"] < items[i]["lvl"]:
                tg = items[i + 1]["lvl"]
                ok = not (i and items[i - 1]["kind"] == "num" and items[i - 1]["lvl"] != tg)
                j = i + 1
                while ok and j < n and items[j]["lvl"] == tg and items[j]["kind"] != "num":
                    j += 1
                if ok and j < n and items[j]["kind"] in ("num", items[i + 1]["kind"]) and items[j]["kind"] != "bul" and items[j]["lvl"] != tg:
                    ok = False
                if ok:
                    items[i]["lvl"] = tg
            if _ns_lead(items[i]["tx"]) and items[i + 1]["lvl"] == items[i]["lvl"] and \
                    not (items[i + 1]["tx"].rstrip().endswith((":", "\uff1a")) and not _ns_lead(items[i + 1]["tx"])):
                L = items[i]["lvl"]
                K = items[i]["kind"]
                fk = items[i + 1]["kind"]
                k = i + 1
                while k < n and items[k]["lvl"] >= L:
                    if K != "bul" and items[k]["kind"] == K:
                        break
                    if items[k]["lvl"] == L:
                        if fk != "bul" and items[k]["kind"] != fk:
                            break
                        if K != "bul" and items[k]["kind"] == K:
                            break
                        if _ns_lead(items[k]["tx"]) and (fk == "bul" or items[k]["kind"] != fk):
                            break
                    k += 1
                if k < n and items[k]["lvl"] != L and ((K != "bul" and items[k]["kind"] == K) or (fk != "bul" and items[k]["kind"] == fk)):
                    i += 1
                    continue
                if k > i + 1:
                    bump(i + 1, k)
            i += 1


def nest_pages(pages, order, lead, alpha):
    seq = [(p, k) for p in order for k in range(len(pages.get(p, [])))]
    run = []

    def flush():
        if len(run) >= 2 or (run and "\n" in pages[run[0][0]][run[0][1]]):
            its = []
            for (p, k, lines) in run:
                for ln in lines:
                    m = _NS_ITEM.match(ln)
                    its.append({"lvl": len(m.group("ind")) // 2, "tx": m.group("tx"), "kind": _ns_kind(m.group("tx"), m.group("mk")),
                                "m": m, "p": p, "k": k, "ln": ln})
            old = [x["lvl"] for x in its]
            nest_items(its, lead, alpha)
            if [x["lvl"] for x in its] != old:
                by = {}
                for x in its:
                    by.setdefault((x["p"], x["k"]), []).append("  " * x["lvl"] + x["ln"].lstrip(" ") if x["lvl"] != len(x["m"].group("ind")) // 2 else x["ln"])
                for (p, k), ls in by.items():
                    pages[p][k] = "\n".join(ls)
        run.clear()
    for (p, k) in seq:
        t = pages[p][k]
        lines = t.split("\n")
        if t.strip() and all(_NS_ITEM.match(ln) for ln in lines) and not t.lstrip().startswith("<"):
            run.append((p, k, lines))
        else:
            flush()
    flush()


PUA_CIRC = _rx8


_CL_CIRC0 = _rx9


def _own_sign(text):
    from .formats.html import hconv_html
    from .formats.webctl import NUMBER_SIGN, SIGNWORD
    from .structure import _FMT
    return _FMT[0] == "html" and hconv_html("signword") and (NUMBER_SIGN if text.lstrip()[:1] == "#" else SIGNWORD).match(text) is not None


def _fenced(text, lang):
    f = "`" * max([3] + [len(m) + 1 for m in re.findall(r"(?m)^\s*(`{3,})", text)])
    return [f + (lang or "")] + text.strip("\n").split("\n") + [f]


class _CLM:
    def match(self, ln):
        m = _CL_CIRC0.match(ln)
        if m and m.group("b") and m.group("ind"):
            return None
        if m and _rx10.search(m.group("c")[1:]):
            return None
        return m


_CL_CIRC = _CLM()
_CL_NUM = _rx11
_CL_HAN = _rx12


def _clause_split(mds):
    res = []
    for b in mds:
        lines = b.split("\n")
        if len(lines) < 2 or b.lstrip().startswith(("#", "<", "|")):
            res.append(b)
            continue
        for k in range(1, len(lines)):
            m = _CL_CIRC.match(lines[k])
            if m and len(m.group("ind")) >= 2 and not _CL_CIRC.match(lines[k - 1]) and (
                    _CL_NUM.match(lines[k - 1]) or _CL_HAN.match(lines[k - 1]) or lines[k - 1].lstrip().startswith("- ")):
                n = len(m.group("ind"))
                res.append("\n".join(lines[:k]))
                res.extend(_clause_split(["\n".join(x[n:] if x.startswith(" " * n) else x for x in lines[k:])]))
                break
        else:
            res.append(b)
    return res


def clause_pages(pages):
    order = sorted(pages)
    flat = [(p, b) for p in order for b in pages[p]]
    outb = clause_blocks([b for _, b in flat], keep=[p for p, _ in flat])
    res = {p: [] for p in order}
    for p, b in outb:
        res[p].append(b)
    return res


def clause_blocks(mds, keep=None):
    pgs = keep
    mds = _clause_split(mds) if keep is None else mds
    if keep is not None:
        sp = []
        sp_p = []
        for p, b in zip(keep, mds):
            parts = _clause_split([b])
            sp.extend(parts)
            sp_p.extend([p] * len(parts))
        mds, pgs = sp, sp_p
    out, run, seen_num = [], None, False
    outp = []
    for bi, b in enumerate(mds):
        pg = pgs[bi] if pgs else None
        lines = b.split("\n")
        if not b.strip() or b.lstrip().startswith(("#", "<", "|")):
            run = None
            out.append(b)
            outp.append(pg)
            continue
        m0 = _CL_CIRC.match(lines[0])
        if m0 and not lines[0].lstrip().startswith("#"):
            nl = []
            for ln in lines:
                m = _CL_CIRC.match(ln)
                nl.append(m.group("ind") + m.group("c") if m else ln)
            if run is None:
                run = []
                out.append(run)
                outp.append(pg)
            run.extend(nl)
            seen_num = any(_CL_NUM.match(x) and x.startswith(" ") for x in nl)
            continue
        if run is not None and all(_CL_NUM.match(x) or _CL_HAN.match(x) or x.startswith("  ") for x in lines) \
                and (_CL_NUM.match(lines[0]) or _CL_HAN.match(lines[0])):
            for ln in lines:
                if ln.startswith(" "):
                    run.append("  " + ln)
                elif _CL_NUM.match(ln):
                    seen_num = True
                    run.append("  " + ln)
                else:
                    run.append(("    " if seen_num else "  ") + ln)
            continue
        run = None
        out.append(b)
        outp.append(pg)
    res = ["\n".join(x) if isinstance(x, list) else x for x in out]
    return list(zip(outp, res)) if keep is not None else res


def clause_text(md):
    if not _rx13.search(md):
        return md
    bl = [b for b in _rx14.split(md.replace("\r", "")) if b.strip()]
    bl = ["\n".join(_rx15.sub("", x.rstrip()) for x in b.split("\n")) for b in bl]
    return "\n\n".join(clause_pages({1: bl})[1]) + "\n"


_ATOM = frozenset((int, float, bool, type(None)))


def _puacirc_sub(m):
    return chr(0x2460 + ord(m.group(0)) - 0xF02B1)


def _fmt_now():
    from .structure import _FMT
    return _FMT[0]


def _puacirc(o):
    c = o.__class__
    if c is dict:
        out = {}
        for k, v in o.items():
            vc = v.__class__
            if vc is str:
                out[k] = PUA_CIRC.sub(_puacirc_sub, v) if PUA_CIRC.search(v) else v
            elif vc in _ATOM:
                out[k] = v
            else:
                out[k] = _puacirc(v)
        return out
    if c is list:
        out = []
        ap = out.append
        for v in o:
            vc = v.__class__
            if vc is str:
                ap(PUA_CIRC.sub(_puacirc_sub, v) if PUA_CIRC.search(v) else v)
            elif vc in _ATOM:
                ap(v)
            else:
                ap(_puacirc(v))
        return out
    if isinstance(o, str):
        return PUA_CIRC.sub(lambda m: chr(0x2460 + ord(m.group(0)) - 0xF02B1), o) if PUA_CIRC.search(o) else o
    if isinstance(o, list):
        return [_puacirc(x) for x in o]
    if isinstance(o, tuple):
        return tuple(_puacirc(x) for x in o)
    if isinstance(o, dict):
        return {k: _puacirc(v) for k, v in o.items()}
    return o


DOTNUM = _rx16
DOT_TOC = _rx17


def _dotted(t):
    t = (t or "").strip()
    m = DOTNUM.match(t)
    if not m or DOT_TOC.search(t) or "\n" in t:
        return None
    return m.group(1).count(".")


def _hxfmt():
    from .structure import _FMT as _F4
    return _F4[0] == "hwpx"


def _FMT_ODT():
    from .structure import _FMT as _F3
    return _F3[0] == "odt"


def esc(t):
    return html.escape(t or "", quote=False)


_ATTR = r"""(?:\s+[A-Za-z_:][\w.:-]*(?:\s*=\s*(?:[^\s"'=<>`&]+|'[^']*'|"[^"]*"))?)"""
_TAGOPEN = re.compile(r"&lt;(?=[A-Za-z][A-Za-z0-9-]*" + _ATTR + r"*\s*/?&gt;|/[A-Za-z][A-Za-z0-9-]*\s*&gt;|!--|[?!][A-Za-z])")


_TAGOPEN_NOAT = re.compile(_TAGOPEN.pattern.replace("&lt;(?=", r"&lt;(?![^\s&<>]+ at [^\s&<>]+&gt;)(?=", 1))


_AMP = _rx18


def bare_amp(s):
    from .structure import hconv, _FMT
    if "&amp;" in s and ((_FMT[0] in ("odp", "ppt", "pptx") and hconv(None, "ampbare")) or (_FMT[0] in ("hwp", "hwpx") and hconv(None, "hwampbare")) or (_FMT[0] in ("html", "epub", "eml") and hconv(None, "webamp")) or (_FMT[0] in ("docx", "doc", "odt", "rtf") and hconv(None, "wordampbare"))):
        return _AMP.sub("&", s)
    return s


def lit_lt(s):
    from .structure import hconv, _FMT
    s = bare_amp(s)
    if "&amp;" in s and "$" in s and _FMT[0] in ("epub", "html") and hconv(None, "mathtex"):
        s = _rx19.sub(lambda m: "$" + m.group(1).replace("&amp;", "&") + "$", s)
    if "&" not in s or not hconv(None, "ltlit"):
        return s
    s = (_TAGOPEN_NOAT if hconv(None, "ltmailat") else _TAGOPEN).sub("\x00", s)
    s = s.replace("&lt;", "<").replace("\x00", "&lt;").replace("&gt;", ">")
    return _rx20.sub(r"\1&gt;", s)


def _hc_mp():
    from .structure import hconv
    return hconv(None, "mailtoplain")


_URLISH = _rx21


_LINKWORD = _rx22


def _label_link(lt, url):
    from .structure import hconv, _FMT
    if _FMT[0] != "docx" or not hconv(None, "linklabelplain"):
        return False
    t = lt.strip()
    if _LINKWORD.search(t):
        return False
    return not _URLISH.match(t) and url.strip().lower().startswith(("http", "mailto:", "ftp"))


_LB_BULLETS = "-\u2013\u2022\u00b7\u25aa\u25e6\u2023"
_LB_OWN = re.compile("[%s\u25a0\u25a1\u25cb\u25cf\u25b6\u25b7\u25ba\u203b][ \\t\\xa0\\u3000]+(?=\\S)" % re.escape(_LB_BULLETS))

def md_inline(text, links=None):
    s = esc(text)
    pos = 0
    for lt, url in links or ():
        if not lt or not url or url.strip() == lt.strip():
            continue
        if url.strip().lower().startswith("mailto:") and url.strip()[7:].split("?")[0].strip() == lt.strip() and _hc_mp():
            continue
        if _label_link(lt, url):
            continue
        e = esc(lt.strip())
        i = s.find(e, pos)
        if i < 0:
            continue
        if _hcv("linkword") and __import__("atparser.structure", fromlist=["_FMT"])._FMT[0] in ("html", "epub", "eml", "msg") and ((e[:1].isascii() and e[:1].isalnum()) or (e[-1:].isascii() and e[-1:].isalnum())):
            j = i
            while j >= 0:
                lo = s[j - 1] if j > 0 else " "
                hi = s[j + len(e)] if j + len(e) < len(s) else " "
                if not ((e[:1].isascii() and e[:1].isalnum() and lo.isalnum() and lo.isascii()) or (e[-1:].isascii() and e[-1:].isalnum() and hi.isalnum() and hi.isascii())):
                    i = j
                    break
                j = s.find(e, j + 1)
        rep = "[%s](%s)" % (e, url.replace(" ", "%20").replace(")", "%29"))
        s = s[:i] + rep + s[i + len(e):]
        pos = i + len(rep)
    if links and len(links) > 1:
        from .structure import hconv, _FMT
        if hconv(None, "linkmerge") and _FMT[0] in ("odp", "odt", "ods", "ppt", "pptx", "xls", "xlsx"):
            _lm = _rx23
            while True:
                s2 = _lm.sub(lambda m: "[%s%s%s](%s)" % (m.group(1), m.group(3), m.group(4), m.group(2)), s)
                if s2 == s:
                    break
                s = s2
    return s


_CAPNO = _rx24
LIST_MARK = _rx25
LABEL_LINE = _rx26


def _join_wraps(txt):
    from .structure import BULLET_RE, ENUM_RE, NOTE_RE
    lines = txt.split("\n")
    out = [lines[0]]
    for ln_ in lines[1:]:
        if not ln_.strip():
            continue
        prev = out[-1].rstrip()
        wrap = prev[-1:].isalpha() and ln_.strip()[:1].isalpha()
        if not wrap and prev[-1:] in ",，":
            from .structure import hconv, _FMT
            if hconv(None, "wrapcomma") and _FMT[0] in ("hwp", "hwpx"):
                wrap = True
        if not wrap or BULLET_RE.match(ln_) or ENUM_RE.match(ln_) or NOTE_RE.match(ln_) or LABEL_LINE.match(ln_):
            out.append(ln_)
        else:
            out[-1] = out[-1].rstrip() + " " + ln_.strip()
    return "\n".join(out)


_SUBHEAD_SENT = _rx27


def _subhead_run(blocks, i, j, sd_ok=False):
    from .structure import hconv
    if not hconv(None, "subhead") or j - i < 2:
        return False
    from .structure import _FMT, SLIDE_FMTS
    if _FMT[0] in SLIDE_FMTS and hconv(None, "slidedash") and blocks[i].get("page", 1) != 1:
        return False
    if hconv(None, "sumdash") and _FMT[0] in ("hwp", "hwpx") and not sd_ok:
        return False
    k = i - 1
    while k >= 0 and (blocks[k]["t"] == "break" or (blocks[k]["t"] == "p" and blocks[k].get("role") in ("header", "footer", "comment"))):
        k -= 1
    if k < 0 or blocks[k]["t"] != "p" or blocks[k].get("role") != "heading" or blocks[k].get("level") != 1:
        return False
    for it in blocks[i:j]:
        li = it["list"]
        if li.get("ordered") or li.get("level", 0) != 0 or li.get("note") or str(li.get("marker", "-")) not in ("-", "–", "—"):
            return False
    if _FMT[0] in ("docx", "doc", "rtf", "odt", "hwp", "hwpx") and hconv(None, "dashitem") and all(re.search(r"\S\s*[-\u2013\u2014]$", (it.get("text") or "").strip()) for it in blocks[i:j]):
        return False
    last = j if hconv(None, "subheadall") else j - 1
    return not any(_SUBHEAD_SENT.search(it.get("text", "").strip()) for it in blocks[i:last])


def _subshort_n(blocks, i, j, sd_ok=False):
    from .structure import hconv, _FMT
    if not hconv(None, "subshort") or _FMT[0] not in ("hwp", "hwpx") or (hconv(None, "sumdash") and not sd_ok):
        return 0
    k = i - 1
    while k >= 0 and (blocks[k]["t"] == "break" or (blocks[k]["t"] == "p" and blocks[k].get("role") in ("header", "footer", "comment"))):
        k -= 1
    kb = blocks[k] if k >= 0 else None
    while kb is not None and kb["t"] == "box":
        kids = [x for x in kb.get("kids", []) if x["t"] != "break"]
        kb = kids[-1] if kids else None
    if kb is None or kb["t"] != "p" or kb.get("role") != "heading" or kb.get("level") != 1:
        return 0
    n = 0
    for it in blocks[i:j]:
        li = it["list"]
        tx = re.sub(r"^[%s]\s*" % re.escape(BULLET_CHARS), "", it.get("text", "").strip(), count=1)
        if li.get("ordered") or li.get("level", 0) != 0 or li.get("note") or str(li.get("marker", "-")) not in ("-", "\u2013", "\u2014") \
                or len(tx) > 60 or _SUBHEAD_SENT.search(tx):
            break
        n += 1
    if n == 0:
        return 0
    if n < j - i:
        return n
    m = j
    while m < len(blocks) and blocks[m]["t"] == "break":
        m += 1
    if m < len(blocks) and blocks[m]["t"] == "p" and blocks[m].get("role") == "heading":
        return 0
    return n


def _let_indent(hist, near, txt, level, it, items):
    m = _LETK.match(txt)
    if m is None or not hist:
        return "  " * max(0, level)
    shape, mark = (m.group(1), m.group(3)), m.group(2).lower()
    k = next((n for n, x in enumerate(items) if x is it), 0)
    q = _LETK.match((items[k + 1].get("text") or "").strip()) if k + 1 < len(items) else None
    roman = mark == "i" and q is not None and (q.group(1), q.group(3)) == shape and q.group(2).lower() == "ii"
    low, other, done = 99, None, set()
    for d, x, r in reversed(hist[-400:]) if not roman else ():
        q = _LETK.match(x)
        if q is not None and (q.group(1), q.group(3)) == shape and d <= low and q.group(2).isupper() == m.group(2).isupper():
            a = q.group(2).lower()
            if a == mark:
                done.add(d)
            elif d not in done and _let_next(a, mark):
                if r is None or r == level:
                    return "  " * d
                other = d if other is None else other
        low = min(low, d)
    if other is not None:
        return "  " * other
    if not near:
        return "  " * max(0, level)
    d, prev, _ = hist[-1]
    if mark in ("a", "i", "\uac00") and level <= d:
        left = lambda x: (x.get("pinfo") or {}).get("left") or 0  # noqa: E731
        if prev.rstrip().endswith((":", "\uff1a")) or k and left(it) >= left(items[k - 1]) + 9:
            return "  " * (d + 1)
    return "  " * min(max(0, level), d + 1)


_MDITEM = re.compile(r" *(?:-|\d{1,9}[.)]) ")


def _let_before(hist, new):
    m = _LETK.match(new[1])
    low, done = 99, set()
    for d, x, _ in reversed(hist[-400:]) if m else ():
        q = _LETK.match(x)
        if d <= low and q is not None and (q.group(1), q.group(3)) == (m.group(1), m.group(3)) and q.group(2).isupper() == m.group(2).isupper():
            a = q.group(2).lower()
            if a == m.group(2).lower():
                done.add(d)
            elif d not in done and _let_next(a, m.group(2).lower()):
                return d
        low = min(low, d)
    return None


def _bold_title(it):
    t = (it.get("text") or "").strip()
    return bool((it.get("style") or {}).get("bold")) and len(t) <= 80 and "\n" not in t and not _TITLE_END.search(t)


_TITLE_END = re.compile(r"[.,;:!\u3002\uff1a\uff1b]$|[;,]\s*(?:and/or|and|or)$", re.I)
_LETK = re.compile(r"(\(?)([A-Za-z]{1,5}|[\uac00-\ud7a3])([.)]+)(?=\s|$)")
_KO_ORD = "\uac00\ub098\ub2e4\ub77c\ub9c8\ubc14\uc0ac\uc544\uc790\ucc28\uce74\ud0c0\ud30c\ud558"
_ROMAN = {r: n + 1 for n, r in enumerate("i ii iii iv v vi vii viii ix x xi xii xiii xiv xv xvi xvii xviii xix xx".split())}


def _let_next(a, b):
    if len(a) == 1 and len(b) == 1 and a in _KO_ORD and b in _KO_ORD:
        return _KO_ORD.index(b) == _KO_ORD.index(a) + 1
    if len(a) == 1 and len(b) == 1 and a.isascii() and b.isascii() and ord(b) == ord(a) + 1:
        return True
    return a in _ROMAN and b in _ROMAN and _ROMAN[b] == _ROMAN[a] + 1


class Emitter:
    def __init__(self, page_size=None):
        self.next_id = 1
        self.page_size = page_size

    def nid(self):
        i = self.next_id
        self.next_id += 1
        return i

    def text_el(self, b, typ):
        st = b.get("style") or {}
        el = {"type": typ, "id": self.nid(), "page number": b.get("page", 1), "bounding box": b.get("bbox"),
              "font": st.get("font", ""), "font size": st.get("size", 0), "text color": st.get("color", "[0.0]"),
              "content": b.get("text", "")}
        if st.get("bold"):
            el["bold"] = True
        if b.get("links"):
            el["links"] = [{"text": t, "uri": u} for t, u in b["links"]]
        return el

    def cell_kids(self, cell):
        kids = []
        for k in cell.get("kids", []):
            kids.extend(self.block_json(k))
        return kids

    def table_el(self, t):
        from .tablegrid import canon_rows
        t = dict(t, rows=canon_rows(t["rows"]))
        jrows = []
        ncols = 0
        for ri, row in enumerate(t["rows"]):
            jcells = []
            for c in row:
                ncols = max(ncols, c["c"] + c.get("cs", 1))
                jcells.append({"type": "table cell", "id": self.nid(), "page number": t.get("page", 1),
                               "bounding box": c.get("bbox"), "row number": c["r"] + 1, "column number": c["c"] + 1,
                               "row span": c.get("rs", 1), "column span": c.get("cs", 1),
                               "is_header": bool(c.get("header")), "kids": self.cell_kids(c)})
            jrows.append({"type": "table row", "row number": ri + 1, "id": self.nid(), "cells": jcells})
        el = {"type": "table", "id": self.nid(), "page number": t.get("page", 1), "bounding box": t.get("bbox"),
              "number of rows": len(t["rows"]), "number of columns": t.get("ncols") or ncols,
              "table kind": t.get("kind", "native"), "rows": jrows}
        return el

    def block_json(self, b):
        t = b["t"]
        if t == "p":
            role = b.get("role", "paragraph")
            if role == "heading":
                el = self.text_el(b, "heading")
                el["heading level"] = b["level"]
                el["level"] = "H%d" % b["level"]
                return [el]
            if b.get("list"):
                el = self.text_el(b, "list item")
                el["kids"] = []
                return [el]
            return [self.text_el(b, role if role != "title" else "heading")]
        if t == "table":
            return [self.table_el(b)]
        if t == "figure":
            el = {"type": "image", "id": self.nid(), "page number": b.get("page", 1), "bounding box": b.get("bbox"),
                  "image kind": b.get("kind", "image"), "content": b.get("alt", "")}
            if b.get("src"):
                el["source"] = b["src"]
            out = [el]
            if b.get("data"):
                d = dict(b["data"])
                d.setdefault("page", b.get("page", 1))
                d.setdefault("kind", "chart data")
                out.append(self.table_el(d))
            return out
        if t == "eq":
            return [{"type": "formula", "id": self.nid(), "page number": b.get("page", 1),
                     "bounding box": b.get("bbox"), "content": b.get("latex") or b.get("script", "")}]
        if t == "box":
            kids = []
            for k in b.get("kids", []):
                kids.extend(self.block_json(k))
            return [{"type": "text block", "id": self.nid(), "page number": b.get("page", 1),
                     "bounding box": b.get("bbox"), "kids": kids}]
        return []

    def cell_md(self, cell):
        parts = []
        for k in cell.get("kids", []):
            if k["t"] == "table":
                self._nest = getattr(self, "_nest", 0) + 1
                try:
                    parts.append(self.table_md(k))
                finally:
                    self._nest -= 1
            elif k["t"] == "p":
                if k.get("role") in ("header", "footer", "comment"):
                    continue
                tx = k.get("text", "")
                if tx[:1] >= "\U000f0000" and not ("\U000f02b1" <= tx[:1] <= "\U000f02bf"):
                    from .structure import hconv, _FMT
                    if hconv(None, "puacell") and _FMT[0] in ("hwp", "hwpx") and _rx28.match(tx):
                        tx = _rx29.sub("", tx)
                if (k.get("list") or {}).get("ordered") and tx[:1].isalnum():
                    from .structure import hconv, _FMT
                    if _FMT[0] in ("html", "epub", "eml", "msg") and hconv(None, "celllist"):
                        tx = _rxcl.sub("", tx, count=1)
                parts.append(md_inline(tx, k.get("links")).replace("\n", "<br>"))
            elif k["t"] == "figure":
                parts.append(self.figure_md(k))
            elif k["t"] == "eq":
                parts.append(self.eq_md(k, inline=True))
            elif k["t"] == "box":
                parts.append(self.cell_md({"kids": k.get("kids", [])}))
        return "<br>".join(p for p in parts if p)

    _ONEROW_LEAD = _rx30

    def _onerow_text(self, row):
        if any(c.get("rs", 1) > 1 for c in row):
            return ""
        parts = []
        for c in row:
            for k in c.get("kids", []):
                if k["t"] not in ("p", "eq") or (k["t"] == "p" and k.get("role") in ("heading", "caption", "title")):
                    if k["t"] == "p" and k.get("role") in ("header", "footer", "comment"):
                        continue
                    return ""
            x = self.cell_md(c)
            if "<table" in x or "<figure" in x:
                return ""
            x = _rx31.sub(" ", x)
            x = _rx32.sub(" ", x).strip()
            if x:
                parts.append(x)
        if not parts:
            return ""
        s = lit_lt(" ".join(parts))
        if self._ONEROW_LEAD.match(s):
            s = chr(92) + s
        return s

    def _fill_keep(self, rr):
        ncol = max((c["c"] + c.get("cs", 1) for row in rr for c in row), default=0)
        keep = set()
        for j in range(ncol):
            st = [(row, c) for row in rr for c in row if c["c"] == j and c.get("cs", 1) == 1]
            if not st or not all(not self.cell_md(c).strip() for _r, c in st) or len(st) < max(2, len(rr) // 3):
                continue
            good = 0
            for row, e in st:
                lf = [c for c in row if c["c"] + c.get("cs", 1) == j]
                if not lf:
                    continue
                lf = lf[0]
                tx = _rx31.sub(" ", self.cell_md(lf)).strip()
                if not tx or len(tx) > 30 or "<table" in tx or "<figure" in tx or not lf.get("w") or e.get("w", 0) < 0.5 * lf["w"]:
                    continue
                ll = [c for c in row if c["c"] + c.get("cs", 1) == lf["c"]]
                if ll and not (not self.cell_md(ll[0]).strip() and ll[0]["c"] in keep):
                    continue
                good += 1
            if good * 2 >= len(st):
                keep.add(j)
        return keep

    def _hwp_squeeze(self, rr, do_rows, do_cols, fill=False):
        from . import cellgap
        rr = [[dict(c) for c in row] for row in rr]
        def empty(c):
            return not self.cell_md(c).strip()
        if do_rows:
            i = len(rr) - 2
            while i >= 1:
                row = rr[i]
                if row and all(c.get("rs", 1) == 1 and empty(c) for c in row) and                         any(k + c.get("rs", 1) > i for k in range(i) for c in rr[k]):
                    for k in range(i):
                        for c in rr[k]:
                            if k + c.get("rs", 1) > i:
                                c["rs"] = c.get("rs", 1) - 1
                    del rr[i]
                i -= 1
        if do_cols:
            ncol = max((c["c"] + c.get("cs", 1) for row in rr for c in row), default=0)
            _fk = self._fill_keep(rr) if fill else set()
            j = ncol - 1
            while j >= 0 and ncol > 2:
                if j in _fk:
                    j -= 1
                    continue
                start = [c for row in rr for c in row if c["c"] == j and c.get("cs", 1) == 1]
                if start and all(empty(c) for c in start) and (len(start) >= max(2, len(rr) // 3) or cellgap.too_narrow(start, len(rr))):
                    new = []
                    for row in rr:
                        nr = []
                        for c in row:
                            if c["c"] == j and c.get("cs", 1) == 1:
                                continue
                            if c["c"] <= j < c["c"] + c.get("cs", 1):
                                c["cs"] = c.get("cs", 1) - 1
                            elif c["c"] > j:
                                c["c"] -= 1
                            nr.append(c)
                        new.append(nr)
                    if all(new):
                        rr = new
                        ncol -= 1
                j -= 1
        return rr

    def table_md(self, t):
        from .tablegrid import canon_rows
        from .structure import hconv, _FMT
        t = dict(t, rows=canon_rows(t["rows"], keepcols=bool(t.get("_keepcols"))))
        _sr1 = t.get("_srcrows")
        if _sr1 is None:
            _sr1 = len(t["rows"])
        if hconv(None, "edgeblank") and _FMT[0] in ("hwp", "hwpx"):
            rr = t["rows"]
            def _blank(row):
                return all(c.get("rs", 1) == 1 and not self.cell_md(c).strip() for c in row)
            while len(rr) > 1 and _blank(rr[0]):
                rr = rr[1:]
            _kt = 0
            if hconv(None, "hwkeeptail") and _FMT[0] == "hwp" and not getattr(self, "_nest", 0):
                _kt = 0
                while _kt < len(rr) - 1 and _blank(rr[len(rr) - 1 - _kt]):
                    _kt += 1
                rr, _tl = (rr[:len(rr) - _kt], rr[len(rr) - _kt:]) if _kt else (rr, [])
            while len(rr) > 1 and _blank(rr[-1]) and not _kt and \
                    not any(c.get("rs", 1) > len(rr) - 1 - i for i, row in enumerate(rr[:-1]) for c in row):
                rr = rr[:-1]
            if hconv(None, "hwpemptyrow") and len(rr) > 1:
                cov = set()
                for i, row in enumerate(rr):
                    for c in row:
                        for k in range(i + 1, i + c.get("rs", 1)):
                            cov.add(k)
                if (hconv(None, "hwpsplit") or hconv(None, "hwpsplit2")) and not getattr(self, "_nest", 0):
                    ncol = max((c["c"] + c.get("cs", 1) for row in rr for c in row), default=1)
                    cuts = [i for i, row in enumerate(rr) if 0 < i < len(rr) - 1 and i not in cov and _blank(row)
                            and (hconv(None, "hwpsplit2") or (len(row) == 1 and row[0].get("cs", 1) >= ncol))]
                    from .structure import _FMT as _FM211
                    if cuts and _FM211[0] == "hwpx" and hconv(None, "hwxsplitedge"):
                        _full = lambda row: len(row) >= 2 and all(self.cell_md(c).strip() for c in row)
                        cuts = [i for i in cuts if not (i == 1 and _full(rr[0])) and not (i == len(rr) - 2 and _full(rr[-1]))]
                    if cuts:
                        parts, a = [], 0
                        for i in cuts + [len(rr)]:
                            seg = rr[a:i]
                            if seg:
                                parts.append(seg)
                            a = i + 1
                        if len(parts) >= 3 and sum(len(x) == 1 for x in parts) * 2 > len(parts):
                            parts = []
                        if len(parts) >= 2:
                            from .trace import fire
                            fire("s-hwpsplit", "", parts=len(parts))
                            return "\n\n".join(self.table_md(dict(t, rows=pt)) for pt in parts)
                keep = [row for i, row in enumerate(rr) if i in cov or not _blank(row)]
                if keep:
                    rr = keep
            if _kt:
                rr = rr + _tl
            if (hconv(None, "hwpcovrow") or hconv(None, "hwpemptycol")) and len(rr) > 1:
                _kg = hconv(None, "hwkeepgrid")
                _kgc = False
                if _kg:
                    _cl = [c for row in rr for c in row]
                    _kgc = bool(_cl) and 4 * sum(1 for c in _cl if self.cell_md(c).strip()) <= len(_cl)
                rr = self._hwp_squeeze(rr, hconv(None, "hwpcovrow") and not (_kg and _kgc),
                                       hconv(None, "hwpemptycol") and not t.get("_slv") and not hconv(None, "r153Bnosq") and not _kgc,
                                       fill=bool(hconv(None, "hwxkeepecol") and _hxfmt()))
            t["rows"] = rr
            from .structure import _FMT as _FM_UN
            if hconv(None, "hwunwrap") and not getattr(self, "_nest", 0) and not t.get("caption") and \
                    all(len(row) == 1 and row[0]["c"] == 0 and row[0].get("rs", 1) == 1 for row in rr):
                _tx = [self.cell_md(row[0]) for row in rr]
                if not any("<table" in x or "<figure" in x for x in _tx) and any(x.strip() for x in _tx):
                    from .trace import fire
                    fire("s-hwunwrap", " | ".join(x for x in _tx if x.strip())[:80], rows=len(rr))
                    return "\n\n".join(_rx31.sub("\n", x).strip() for x in _tx if x.strip())
                if hconv(None, "hwunwrapnest") and _FM_UN[0] == "hwp" and any("<table" in x for x in _tx) and not any("<figure" in x for x in _tx):
                    _kids = [k for row in rr for k in row[0].get("kids", []) if not (k["t"] == "p" and (not k.get("text", "").strip() or k.get("role") in ("header", "footer", "comment")))]
                    _np = [k for k in _kids if k["t"] == "p"]
                    if all(k["t"] in ("p", "table") for k in _kids) and len(_np) >= 4 and sum(len(k.get("text", "")) for k in _np) >= 200:
                        from .trace import fire
                        fire("s-hwunwrapnest", " | ".join(x for x in _tx if x.strip())[:80], rows=len(rr))
                        _o = []
                        for k in _kids:
                            if k["t"] == "p":
                                _o.append(md_inline(k.get("text", ""), k.get("links")).replace("\n", "\n"))
                            else:
                                _o.append(self.table_md(k))
                        return "\n\n".join(x for x in _o if x.strip())
        lead_note = ""
        if hconv(None, "hwformnote") and _FMT[0] in ("hwp", "hwpx") and not getattr(self, "_nest", 0) and \
                not t.get("caption") and len(t["rows"]) >= 2:
            _NOTE = _rx33
            rr, notes = t["rows"], []
            while len(rr) - len(notes) >= 2 and len(notes) < 3:
                row = rr[len(notes)]
                if any(c.get("rs", 1) != 1 for c in row):
                    break
                tx = [self.cell_md(c) for c in row]
                ne = [x for x in tx if x.strip()]
                if not ne or any("<table" in x or "<figure" in x for x in ne) or \
                        not all(_NOTE.match(_rx31.sub(" ", x)) for x in ne):
                    break
                notes.append(" ".join(_rx31.sub(" ", x).strip() for x in ne))
            if notes:
                from .trace import fire
                fire("s-hwformnote", " | ".join(notes)[:80], rows=len(notes))
                t = dict(t, rows=rr[len(notes):])
                lead_note = "\n\n".join(notes) + "\n\n"
        cap = ""
        if hconv(None, "capfold") and _FMT[0] == "pptx" and len(t["rows"]) >= 2 and len(t["rows"][0]) == 1:
            c0 = t["rows"][0][0]
            tx = self.cell_md(c0).strip()
            if c0.get("cs", 1) >= 2 and c0.get("rs", 1) == 1 and "<br>" not in tx and \
                    _rx34.match(tx):
                cap, t["rows"] = tx + "\n\n", t["rows"][1:]
                from .trace import fire
                fire("s-capfold", tx[:40])
        from .structure import hconv as _hcc, _FMT as _FC
        if t.get("kind") == "sheet" and _tform():
            _st = self._sheet_table(t, _sr1)
            return lead_note + cap + _st if lead_note or cap else _st
        if (_FC[0] in ("ppt", "pptx") and _hcc(None, "ragcompact")) or (_FC[0] in ("hwp", "hwpx") and _hcc(None, "hwcompact")) or (_FC[0] == "pdf" and _hcc(None, "pdfcompact")) or (_FC[0] in ("csv", "tsv") and _hcc(None, "csvcompact")) or (_FC[0] == "odp" and _hcc(None, "odpcompact")) or (_FC[0] == "rtf" and _hcc(None, "rtfcompact")) or (_FC[0] in ("xls", "xlsx", "ods") and _hcc(None, "xlscompact")) or (_FC[0] == "docx" and _hcc(None, "dxrowline")):
            if hconv(None, "onerowtext") and len(t["rows"]) == 1 and not getattr(self, "_nest", 0) and not t.get("caption") and _sr1 <= 1 and not (t.get("_field") and hconv(None, "fieldrowgrid")) and not (t.get("ruled") and any(k.get("list") for c in t["rows"][0] for k in c["kids"])):
                _o1 = self._onerow_text(t["rows"][0])
                if _o1:
                    from .trace import fire
                    fire("s-onerowtext", _o1[:80], cells=len(t["rows"][0]))
                    return lead_note + cap + _o1
            out = ["<table>"]
            for row in t["rows"]:
                cs = []
                for c in row:
                    tag = "th" if c.get("header") else "td"
                    attrs = ""
                    if c.get("rs", 1) > 1:
                        attrs += ' rowspan="%d"' % c["rs"]
                    if c.get("cs", 1) > 1:
                        attrs += ' colspan="%d"' % c["cs"]
                    cs.append("<%s%s>%s</%s>" % (tag, attrs, self.cell_md(c), tag))
                out.append("<tr>" + "".join(cs) + "</tr>")
            out.append("</table>")
            return lead_note + cap + "\n".join(out)
        if hconv(None, "onerowtext") and len(t["rows"]) == 1 and not getattr(self, "_nest", 0) and not t.get("caption")                 and _sr1 <= 1 and not (t.get("_field") and hconv(None, "fieldrowgrid")) and not (t.get("ruled") and any(k.get("list") for c in t["rows"][0] for k in c["kids"])):
            _o1 = self._onerow_text(t["rows"][0])
            if _o1:
                from .trace import fire
                fire("s-onerowtext", _o1[:80], cells=len(t["rows"][0]))
                return lead_note + cap + _o1
        out = ["<table>"]
        for row in t["rows"]:
            out.append("  <tr>")
            for c in row:
                tag = "th" if c.get("header") else "td"
                attrs = ""
                if c.get("rs", 1) > 1:
                    attrs += ' rowspan="%d"' % c["rs"]
                if c.get("cs", 1) > 1:
                    attrs += ' colspan="%d"' % c["cs"]
                out.append("    <%s%s>%s</%s>" % (tag, attrs, self.cell_md(c), tag))
            out.append("  </tr>")
        out.append("</table>")
        return lead_note + cap + ("\n".join(out) if not _tform() else compactmd._tight("\n".join(out)))

    def _sheet_table(self, t, srcrows):
        from .structure import hconv
        rows = t["rows"]
        if len(rows) == 1 and hconv(None, "onerowtext") and not getattr(self, "_nest", 0) and srcrows <= 1:
            x = self._onerow_text(rows[0])
            if x:
                return x
        cell, heads, texts, span = self.cell_md, [], [], False
        for row in rows:
            texts.append([cell(c) for c in row])
            head = False
            for c in row:
                if c.get("rs", 1) > 1 or c.get("cs", 1) > 1:
                    span = True
                if c.get("header"):
                    head = True
            heads.append([bool(c.get("header")) for c in row] if head else None)

        def html():
            out = ["<table>"]
            for row, h, x in zip(rows, heads, texts):
                if span and any(c.get("rs", 1) > 1 or c.get("cs", 1) > 1 for c in row):
                    out.append("<tr>" + "".join("<%s%s%s>%s</%s>" % (g, ' rowspan="%d"' % c["rs"] if c.get("rs", 1) > 1 else "", ' colspan="%d"' % c["cs"] if c.get("cs", 1) > 1 else "", v, g)
                                                for c, v in zip(row, x) for g in ("th" if c.get("header") else "td",)) + "</tr>")
                elif h:
                    out.append("<tr>" + "".join("<th>%s</th>" % v if k else "<td>%s</td>" % v for k, v in zip(h, x)) + "</tr>")
                else:
                    out.append("<tr><td>" + "</td><td>".join(x) + "</td></tr>")
            out.append("</table>")
            return "\n".join(out)
        cap, lim = t.get("cap_id") is not None, compactmd.CAPTION_LIMIT
        if span or cap and (len(rows) > lim or sum(sum(map(len, x)) + 3 * len(x) for x in texts) > lim + 200):
            return html()
        p = compactmd.pipe_rows(heads, texts, False, True)
        return html() if p is None or cap and len(p) > lim else compactmd.Pipe(p, html)

    def figure_md(self, b):
        from .structure import hconv as _hcf, _FMT as _FM
        if (_FM[0] in ("ppt", "pptx") and _hcf(None, "ragfig")) or (_FM[0] in ("hwp", "hwpx") and _hcf(None, "hwfig")) or (_FM[0] == "odp" and _hcf(None, "odpfig")):
            _fs = ' data-src="%s"' % esc(b["src"]).replace('"', "&quot;") if (b.get("src") and _hcf(None, "figstd")) else ""
            _fs += ' data-minor="1"' if b.get("minor") else ""
            s = '<figure data-kind="%s"%s>%s</figure>' % (b.get("kind", "image") if _hcf(None, "ragkeepkind") else "image", _fs,
                                                       esc(b.get("alt", "")).replace("\n", " ") if _hcf(None, "ragkeepalt") else "")
            if b.get("kind") == "chart" and _hcf(None, "ragnochart"):
                return self.table_md(b["data"]) if b.get("data") else ""
            if b.get("data") and _hcf(None, "ragnofig"):
                return self.table_md(b["data"])
            if b.get("data") and not (_hcf(None, "ragchart") and b.get("_dupvis")) \
                    and not (_hcf(None, "ragchartnodata") and b.get("kind") == "chart"):
                s += "\n\n" + self.table_md(b["data"])
            return s
        attrs = ' data-kind="%s"' % b.get("kind", "image")
        bb, ps = b.get("bbox"), (self.page_size or {}).get(b.get("page", 1))
        if bb and ps:
            W, H = ps
            attrs += ' data-bbox="%.3f,%.3f,%.3f,%.3f"' % (max(0, bb[0] / W), max(0, (H - bb[3]) / H),
                                                          min(1, bb[2] / W), min(1, (H - bb[1]) / H))
        if b.get("src"):
            attrs += ' data-src="%s"' % esc(b["src"]).replace('"', "&quot;")
        if b.get("minor"):
            attrs += ' data-minor="1"'
        s = "<figure%s>%s</figure>" % (attrs, esc(b.get("alt", "")).replace("\n", " "))
        if b.get("data"):
            s += "\n\n" + self.table_md(b["data"])
        return s

    def eq_md(self, b, inline=False):
        x = (b.get("latex") or b.get("script") or "").strip()
        if not x:
            return ""
        if inline or not b.get("display", True):
            return "$%s$" % x
        return "$$\n%s\n$$" % x

    def _quote_list(self, run, md):
        qd = run[0].get("quoted") if run else None
        if not qd or not _hcv_q("quoteprefix"):
            return md
        qd = qd if isinstance(qd, int) and not isinstance(qd, bool) else 1
        qp = "> " * qd
        return "\n".join((qp + ln).rstrip() for ln in md.split("\n"))

    def list_md(self, items):
        md = []
        LET = _rx35
        letter_run = sum(1 for it in items if it["list"].get("ordered") and LET.match(it.get("text", ""))) >= 2
        from .structure import hconv as _hc, _FMT as _FL
        if _hc(None, "lbsplit"):
            LBM = _rx36
            GLB = None
            if _hc(None, "lbsplit2"):
                LBM = _rx37
                GLB = _rx38
            LBL3 = None
            if _hc(None, "lbsplit3"):
                LBL3 = _rx39
                LBM = re.compile(LBM.pattern[:-2] + r"|[^\s:\uff1a()\d][^\s:\uff1a()]{1,14}(?:\([^()\n]{1,25}\))?\s*[:\uff1a]\s*\S))")
            OWN, LBM0 = None, LBM
            if _hc(None, "lbsplit4"):
                OWN = _LB_OWN
                LBM = re.compile(LBM.pattern + r"|\n(?=[ \t\xa0\u3000]*%s)" % _LB_OWN.pattern)
            nit = []
            for it in items:
                tx = it.get("text", "")
                parts = (LBM0 if it.get("fence") is not None or it.get("pre") or "```" in tx else LBM).split(tx) if "\n" in tx else [tx]
                if len(parts) > 1:
                    mg = [parts[0]]
                    for p in parts[1:]:
                        circ = _rx40.match(p)
                        if OWN is not None and OWN.match(p.lstrip()):
                            circ = True
                        if GLB is not None and GLB.match(p):
                            circ = True
                        if LBL3 is not None and (LBL3.match(p) and LBL3.match(re.sub(r"^[%s\s]+" % re.escape(BULLET_CHARS), "", mg[0]))):
                            circ = True
                        if OWN is not None and OWN.match(p.lstrip()) and not _rx41.search(mg[-1]):
                            mg.append(p)
                            continue
                        if (circ or re.match(r"[\s%s]*\(" % re.escape(BULLET_CHARS), mg[0])) and not _rx41.search(mg[-1]):
                            mg.append(p)
                        else:
                            mg[-1] += " " + p.strip()
                    parts = mg
                if len(parts) > 1 and all(p.strip() for p in parts):
                    for k, p in enumerate(parts):
                        d = dict(it)
                        d["text"] = p.strip()
                        if k:
                            d["list"] = dict(it["list"], ordered=False, marker="-")
                            if GLB is not None and _rx42.match(d["text"]):
                                if d["text"][0] in "\u261e\u21b3":
                                    d["list"]["level"] = it["list"].get("level", 0) + 1
                                d["text"] = d["text"][1:].lstrip() or d["text"]
                            if OWN is not None and OWN.match(p.lstrip()):
                                if p[:1].isspace():
                                    d["list"]["level"] = it["list"].get("level", 0) + 1
                                d["text"] = d["text"][1:].lstrip() if d["text"][0] in _LB_BULLETS else "\u2022 " + d["text"]
                        nit.append(d)
                else:
                    nit.append(dict(it, text=" ".join(x.strip() for x in parts)) if len(parts) > 1 else it)
            items = nit
        dotoff = None
        _dlb = False
        if _hc(None, "dldotlist") and getattr(self, "dot_list", False):
            from .structure import _FMT as _FD
            _dlb = _FD[0] == "doc" and any(_dotted(x.get("text", "")) is not None for x in items) and \
                any((x["list"].get("explicit") and x["list"].get("ordered") and _rx43.fullmatch((x["list"].get("marker") or "").strip()) and
                     _rx44.match(x.get("text", "")) and _dotted(x.get("text", "")) is None) for x in items)
        if not hasattr(self, "_lh"):
            self._lh, self._lnear = [], False
        _H, _seen, _lp = self._lh, 0, None

        def _note():
            if len(md) > _seen and md[_seen].strip():
                x = md[_seen].lstrip(" ")
                _H.append(((len(md[_seen]) - len(x)) // 2, x[2:] if x.startswith("- ") else x, _lp))
        for it in items:
            li = it["list"]
            _note()
            _seen, _lp = len(md), li.get("level", 0) if li.get("explicit") else None
            ind = "  " * max(0, li.get("level", 0))
            txt = lit_lt(md_inline(it.get("text", ""), it.get("links")).replace("\n", " "))
            if li.get("cont"):
                md.append("")
                if it.get("fence") is not None:
                    md.append("\n".join((ind + "   " + ln).rstrip() for ln in _fenced(it["text"], it["fence"])))
                    continue
                md.append(ind + "   " + txt.strip())
                continue
            if not li.get("ordered"):
                if not (li.get("explicit") and _own_sign(txt)):
                    txt = re.sub(r"^[%s]\s*" % re.escape(BULLET_CHARS), "", txt, count=1)
                if _hc(None, "puabu"):
                    from .structure import _FMT as _F
                    if _F[0] in ("docx", "odt", "rtf", "pptx"):
                        txt = _rx45.sub("", txt, count=1)
                if li.get("marker") and li["marker"] in "\u25b3\uffed\u22c4\u25fe":
                    from .structure import hconv
                    if hconv(None, "glyphbu"):
                        txt = re.sub(r"^%s\s*" % re.escape(li["marker"]), "", txt, count=1)
                if li.get("marker") and li["marker"] in "\u2192\u261e\u21b3":
                    from .structure import hconv
                    if hconv(None, "arrowbu"):
                        txt = re.sub(r"^%s\s*" % re.escape(li["marker"]), "", txt, count=1)
                if li.get("marker") == "o":
                    from .structure import hconv
                    if hconv(None, "obullet"):
                        no = sum(1 for x in items if x["list"].get("marker") == "o")
                        txt = re.sub(r"^o\s+(?![a-zà-ÿ]%s)" % ("" if no >= 2 else "|[A-ZÀ-Þ]"), "", txt, count=1)
                md.append(ind + "- " + txt)
            elif _dlb and li.get("explicit") and li.get("ordered") and _rx43.fullmatch((li.get("marker") or "").strip()) and _rx44.match(txt) and _dotted(txt) is None:
                md.append(ind + "- " + txt.strip())
            elif letter_run and LET.match(txt) and os.environ.get("ATPARSER_LETTERED", "1") != "0":
                if li.get("explicit") and _FL[0] in ("rtf", "odt", "hwp", "hwpx") and _hc(None, "lbexpl2"):
                    ind = _let_indent(_H, bool(md) or self._lnear, txt, li.get("level", 0), it, items)
                md.append(ind + "- " + txt)
            elif li.get("explicit") and LET.match(txt) and _hc(None, "lbexpl") and _FL[0] in ("docx", "doc"):
                md.append(ind + "- " + txt)
            elif li.get("explicit") and LET.match(txt) and _hc(None, "lbexpl2") and _FL[0] in ("rtf", "odt", "hwp", "hwpx") and not it.get("_notitem"):
                md.append(_let_indent(_H, bool(md) or self._lnear, txt, li.get("level", 0), it, items) + "- " + txt)
            elif getattr(self, "dot_list", False) and _dotted(txt) is not None:
                prev = (len(md[-1]) - len(md[-1].lstrip(" "))) // 2 if md else -1
                dd = [_dotted(x.get("text", "")) for x in items]
                if all(d is None for d in dd):
                    dd = [_dotted(txt) if x is it else None for x in items]
                    dd[0] = _dotted(txt) if all(d is None for d in dd) else dd[0]
                dmin = min(d for d in dd if d is not None)
                base = min(max(0, x["list"].get("level", 0)) for x, d in zip(items, dd) if d is not None)
                if dotoff is None:
                    dotoff = 0 if _dlb else max(0, base - (prev + 1))
                    if md and not _dlb and _FL[0] in ("rtf", "odt", "hwp", "hwpx") and _hc(None, "lbexpl2"):
                        low = 99
                        for d, x, _r in reversed(_H[-400:]):
                            if d < low and _dotted(x) == _dotted(txt):
                                dotoff = min(base, base + _dotted(txt) - dmin - d)
                                break
                            low = min(low, d)
                md.append("  " * min(base - dotoff + _dotted(txt) - dmin, prev + 1) + "- " + txt.strip())
            else:
                md.append(ind + txt)
        _note()
        self._lnear = True
        return "\n".join(md)

    def _list_run(self, items):
        from .structure import hconv, _FMT
        near, n = getattr(self, "_lnear", False), len(getattr(self, "_lh", ()))
        md = self.list_md(items)
        if near or _FMT[0] not in ("rtf", "odt", "hwp", "hwpx") or not hconv(None, "listcode"):
            return md
        new = self._lh[n:]
        k = min((d for d, _, _ in new), default=0)
        if k < 2 or not _MDITEM.match(md):
            return md
        d = _let_before(self._lh[:n], new[0])
        k = k - 1 if d is None else min(k, new[0][0] - d)
        if k <= 0:
            return md
        self._lh[n:] = [(d - k, x, r) for d, x, r in new]
        return "\n".join(ln[2 * k:] if ln.startswith("  " * k) else ln for ln in md.split("\n"))

    def blocks_md(self, blocks):
        out = []
        i = 0
        _caps = []
        _tgm = []
        _qprev = None
        while i < len(blocks):
            b = blocks[i]
            t = b["t"]
            _tgm.append((len(out), b))
            if t == "p" and b.get("list") and b.get("role", "paragraph") == "paragraph":
                j = i
                while j < len(blocks) and blocks[j]["t"] == "p" and blocks[j].get("list") and \
                        blocks[j].get("role", "paragraph") == "paragraph":
                    j += 1
                run = blocks[i:j]
                from .structure import hconv as _hc, _FMT as _F
                if _hc(None, "sumdash") and _F[0] in ("hwp", "hwpx"):
                    if _subhead_run(blocks, i, j, True):
                        nsum = (j - i) if _hc(None, "subheadall") else (j - i - 1)
                    else:
                        nsum = _subshort_n(blocks, i, j, True)
                    if nsum:
                        head = run[:nsum]
                        m = j
                        while m < len(blocks) and blocks[m]["t"] == "break":
                            m += 1
                        enc = None
                        if nsum == j - i and m < len(blocks) and blocks[m]["t"] == "p" and not blocks[m].get("list") \
                                and _rx46.search(blocks[m].get("text", "")) and not _rx47.match(blocks[m].get("text", "")) \
                                and not _rx48.search(head[-1].get("text", "")):
                            enc = head[-1]; head = head[:-1]
                        if head:
                            out.append(self.list_md(head))
                        if enc is not None:
                            tx = lit_lt(md_inline(enc.get("text", ""), enc.get("links")).replace("\n", " ").strip())
                            out.append("\\- " + re.sub(r"^[%s]\s*" % re.escape(BULLET_CHARS), "", tx, count=1))
                        run = run[nsum:]
                        mn = min((it["list"].get("level", 0) for it in run), default=0)
                        if mn > 0:
                            run = [dict(it, list=dict(it["list"], level=it["list"].get("level", 0) - mn)) for it in run]
                    if run:
                        out.append(self._quote_list(run, self._list_run(run)))
                        self._last_list = out[-1]
                    i = j
                    continue
                if _subhead_run(blocks, i, j):
                    from .structure import hconv
                    allsub = hconv(None, "subheadall")
                    for it in (run if allsub else run[:-1]):
                        tx = lit_lt(md_inline(it.get("text", ""), it.get("links")).replace("\n", " ").strip())
                        tx = re.sub(r"^[%s]\s*" % re.escape(BULLET_CHARS), "", tx, count=1)
                        out.append("\\- " + tx + (" -" if hconv(None, "subheadtrail") and not tx.endswith("-") else ""))
                    run = [] if allsub else run[-1:]
                else:
                    nsub = _subshort_n(blocks, i, j)
                    if nsub:
                        sl = []
                        for it in run[:nsub]:
                            tx = lit_lt(md_inline(it.get("text", ""), it.get("links")).replace("\n", " ").strip())
                            tx = re.sub(r"^[%s]\s*" % re.escape(BULLET_CHARS), "", tx, count=1)
                            sl.append("\\- " + tx)
                        out.append("\n".join(sl))
                        run = run[nsub:]
                if run:
                    out.append(self._quote_list(run, self._list_run(run)))
                    self._last_list = out[-1]
                i = j
                continue
            i += 1
            if t in ("table", "figure", "eq"):
                self._lnear = False
            if t == "p":
                role = b.get("role", "paragraph")
                if role in ("header", "footer", "comment"):
                    continue
                if (b.get("text") or "").strip():
                    self._lnear = False
                    if role == "heading":
                        self._lh = []
                if b.get("fence") is not None and role == "paragraph":
                    _fq = "> " * (b.get("quoted") or 0)
                    out.append("\n".join((_fq + ln).rstrip() for ln in _fenced(b["text"], b["fence"])))
                    continue
                if b.get("pre") and _hcv("epubpre"):
                    from .structure import _FMT as _F2
                    if _F2[0] == "epub" and b.get("text", "").strip():
                        out.append("```\n" + b["text"].strip("\n") + "\n```")
                        continue
                txt = md_inline(b.get("text", ""), b.get("links"))
                if role != "heading":
                    txt = lit_lt(txt)
                if not txt.strip():
                    continue
                if role == "heading":
                    if _hcv("hlit"):
                        txt = txt.replace("&lt;", "<").replace("&gt;", ">")
                    txt = bare_amp(txt)
                    out.append("#" * b["level"] + " " + txt.replace("\n", " ").strip())
                    if b.get("ctx_mark"):
                        out.append("<!-- document: %s -->" % b["ctx_mark"])
                elif role in ("footnote", "endnote"):
                    out.append(txt)
                else:
                    if b.get("sharp") or _rx49.match(txt) and (_hcv("odtescsharp") and _FMT_ODT() or _own_sign(txt)):
                        txt = "\\" + txt.lstrip()
                    elif b.get("dashsub") and txt.lstrip()[:1] in "-–—+*":
                        txt = "\\" + txt.lstrip()
                    elif LIST_MARK.match(txt):
                        txt = _join_wraps(txt)
                    elif getattr(self, "dot_min", None) is not None and not b.get("list") and not (b.get("_dem") and _hcv("odtnodot") and _FMT_ODT()) and _dotted(txt) is not None:
                        pl = out[-1].split("\n")[-1] if out else ""
                        prev = (len(pl) - len(pl.lstrip(" "))) // 2 if pl.lstrip().startswith("- ") else -1
                        _lv = min(max(0, _dotted(txt) - self.dot_min), prev + 1)
                        if _hcv("dotparent") and (__import__("atparser.structure", fromlist=["_FMT"])._FMT[0] == "docx" or (__import__("atparser.structure", fromlist=["_FMT"])._FMT[0] == "doc" and _hcv("dldotparent"))):
                            _mt = DOTNUM.match(txt.strip())
                            _mo = _rx50.match(pl)
                            _mk = _rx51.match(pl)
                            _n0 = _mt.group(1).split(".")[0] if _mt else None
                            if _mo and _n0 == _mo.group(2):
                                _lv = max(_lv, len(_mo.group(1)) // 2 + 1)
                            elif _mk and _n0 == _mk.group(2):
                                _lv = max(_lv, len(_mk.group(1)) // 2)
                        txt = "  " * _lv + "- " + txt.strip()
                    if b.get("quoted") and _hcv("quoteprefix") and not b.get("list"):
                        _qd = b["quoted"] if isinstance(b["quoted"], int) and not isinstance(b["quoted"], bool) else 1
                        _qp = "> " * _qd
                        txt = "\n".join((_qp + ln).rstrip() for ln in txt.split("\n"))
                        if _qprev is not None and _qprev[0] == len(out) - 1 and _qprev[1] == _qd and out:
                            out[-1] += "\n" + _qp.rstrip() + "\n" + txt
                            _qprev = (len(out) - 1, _qd)
                            continue
                        _qprev = (len(out), _qd)
                    if b.get("ctx_before") and b.get("ctx_glue"):
                        out.append("<!-- document: %s -->\n%s" % (b["ctx_before"], txt))
                        continue
                    if b.get("ctx_before"):
                        out.append("<!-- document: %s -->" % b["ctx_before"])
                    if b.get("cap_of") is not None and "\n" not in txt and not LIST_MARK.match(txt):
                        _caps.append((b["cap_of"], len(out)))
                    out.append(txt)
            elif t == "table":
                _tm = self.table_md(b)
                if b.get("cap_id") is not None:
                    _k = [q for n_, q in _caps if n_ == b["cap_id"]]
                    _caps = [x for x in _caps if x[0] != b["cap_id"]]
                    if _k and _tm.startswith("<table>") and _capflag():
                        _tm = _tm.replace("<table>", "<table>" + ("" if _tform() else chr(10) + "  ") + "<caption>%s</caption>" % (" " if _tform() else "<br>").join(out[q] for q in _k), 1)
                        for q in reversed(_k):
                            del out[q]
                            _caps = [(n_, x - (x > q)) for n_, x in _caps]
                if b.get("ctx_before"):
                    out.append("<!-- document: %s -->" % b["ctx_before"])
                if b.get("ctx_cap") is not None:
                    if not _tm.startswith("<table>") and hasattr(_tm, "html"):
                        _tm = _tm.html
                    if _tm.startswith("<table>") and b["ctx_cap"]:
                        from .formats import sheetmark
                        _tm = sheetmark.into_caption(_tm, b["ctx_cap"])
                out.append(_tm)
            elif t == "figure":
                out.append(self.figure_md(b))
            elif t == "eq":
                s = self.eq_md(b)
                if s:
                    out.append(s)
            elif t == "box":
                kids = b.get("kids", [])
                prev = getattr(self, "_last_list", None)
                sub = self.blocks_md(kids)
                self._last_list = prev
                pure = bool(kids) and all(k["t"] == "p" and k.get("list") and k.get("role", "paragraph") == "paragraph"
                                          for k in kids)
                same = out and sub and (out[-1].split("\n")[-1].lstrip().startswith("- ") ==
                                        sub[0].split("\n")[0].lstrip().startswith("- "))
                if pure and len(sub) == 1 and out and prev is out[-1] and same:
                    out[-1] = out[-1] + "\n" + sub[0]
                    self._last_list = out[-1]
                    continue
                out.extend(sub)
                if pure and len(sub) == 1:
                    self._last_list = out[-1]
        if any(x[1].get("_tight") for x in _tgm):
            for k in range(len(_tgm) - 1, 0, -1):
                s0, bk = _tgm[k]
                e0 = _tgm[k + 1][0] if k + 1 < len(_tgm) else len(out)
                if bk.get("_tight") and e0 - s0 == 1 and _tgm[k - 1][0] == s0 - 1 and _tgm[k - 1][1].get("t") == "p" and bk.get("t") == "p" \
                        and not out[s0 - 1].startswith("#") and not out[s0].startswith("#") and "\n\n" not in out[s0 - 1] and "\n\n" not in out[s0]:
                    out[s0 - 1] = out[s0 - 1] + "\n" + out[s0]
                    del out[s0]
                    for m in range(k + 1, len(_tgm)):
                        _tgm[m] = (_tgm[m][0] - 1, _tgm[m][1])
        return out


_TBRK = set()


def _csv_page(p, m):
    bl, k = m.split("\n\n"), 0
    while k < len(bl) - 1 and _rx52.match(bl[k]) and "\n" not in bl[k]:
        k += 1
    rest = "\n\n".join(bl[k:])
    return "".join(x + "\n\n" for x in bl[:k]) + "<!-- page %d -->\n%s%s" % (p, "\n" if rest.startswith("|") else "", rest)


def _page_md_text(page_mds):
    from .structure import hconv, _FMT
    if _FMT[0] == "odt" and hconv(None, "odtpgtab"):
        res, prev = [], ""
        for p, m in page_mds:
            sep = "<!-- table break -->\n" if p not in _TBRK and prev.rstrip().endswith("</table>") and m.lstrip().startswith("<table") else ""
            res.append("<!-- page %d -->\n%s%s" % (p, sep, m))
            prev = m
        return "\n\n".join(res) + "\n"
    fm = _FMT[0]
    ke, kl = ("hwpmempty", "hwpmlead") if fm in ("hwp", "hwpx") else ("odpmempty", "odpmlead") if fm == "odp" else ("pptmempty", "pptmlead") if fm in ("ppt", "pptx") else (None, None)
    if ke is None:
        put = _csv_page if fm in ("csv", "tsv") and hconv(None, "csvpagemark") else lambda p, m: "<!-- page %d -->\n%s" % (p, m)
        return "\n\n".join(put(p, m) for p, m in page_mds) + "\n"
    out = []
    for p, m in page_mds:
        if not m.strip():
            if not hconv(None, ke):
                out.append("<!-- page %d -->\n%s" % (p, m))
            continue
        if hconv(None, kl):
            bl = m.split("\n\n")
            k = 0
            while k < len(bl) and _rx52.match(bl[k]) and "\n" not in bl[k]:
                k += 1
            if 0 < k < len(bl):
                out.append("\n\n".join(bl[:k]) + "\n\n<!-- page %d -->\n" % p + "\n\n".join(bl[k:]))
                continue
            if k == len(bl):
                out.append(m)
                continue
        out.append("<!-- page %d -->\n%s" % (p, m))
    return "\n\n".join(out) + "\n"

def _tform():
    if not compactmd.FORM.get():
        return False
    from .structure import _FMT
    return compactmd.is_sheet(_FMT[0])


def _capflag():
    from .structure import _FMT
    return _hcv({"xls": "xlscaption", "xlsx": "xlsxcaption", "ods": "odscaption"}.get(_FMT[0], "xlscaption"))


def write_outputs(blocks, out_dir, stem, meta, page_md=None, page_size=None, n_pages=None, extra=None, finalize=None, skip_md=False):
    if _hcv("hncsym") and _fmt_now() in ("hwp", "hwpx"):
        from .hncsym import clean as _hnc_clean
        blocks = _hnc_clean(blocks)
    elif _hcv("puacirc"):
        _pb = _NAT.engine.puacirc(blocks) if _NAT.engine is not None and "pua" not in _NAT.OFF and blocks is not None else None
        blocks = _pb if _pb is not None else _puacirc(blocks)
    E = Emitter(page_size)
    E.dot_min = None
    if _hcv("dotitem"):
        from .structure import _FMT as _F
        if _F[0] in ("hwp", "hwpx", "docx", "odt", "rtf", "doc"):
            ds = [_dotted(b.get("text")) for b in blocks if b.get("t") == "p" and b.get("role", "paragraph") == "paragraph" and not b.get("list")]
            ds = [d for d in ds if d is not None]
            if len(ds) >= 2:
                E.dot_min = min(ds)
            E.dot_list = True
    kids = []
    pages = {}
    _jk = _NAT.engine.json_kids(blocks, E.next_id) if _NAT.engine is not None and "kids" not in _NAT.OFF else None
    if _jk is not None:
        kids, E.next_id = _jk
    else:
        for b in blocks:
            if b["t"] == "break":
                continue
            kids.extend(E.block_json(b))
    order = []
    for b in blocks:
        if b["t"] == "break":
            continue
        p = b.get("page", 1)
        if not order or order[-1][0] != p:
            order.append((p, []))
        order[-1][1].append(b)
    _TBRK.clear()
    for _k, (p, bl) in enumerate(order):
        pages.setdefault(p, []).extend(E.blocks_md(bl))
        if bl[0].get("t") == "table" and bl[0].get("cont"):
            _TBRK.add(p)
    from .structure import _FMT as _NF
    if _NF[0] in ("odt", "docx", "rtf", "doc", "pptx") and (_hcv("leadnest") or _hcv("alphanest")):
        nest_pages(pages, sorted(pages), _hcv("leadnest"), _hcv("alphanest"))
    if _NF[0] in ("hwp", "hwpx", "docx", "doc", "txt") and _hcv("clauselist"):
        pages.update(clause_pages(pages))
    npg = n_pages or (max(pages) if pages else 1)
    page_mds = [(p, "\n\n".join(m for m in pages.get(p, []) if m.strip())) for p in range(1, npg + 1)]
    if _hcv("figstd"):
        from .stdmark import add_ids as _add_ids
        _cnt = {}
        page_mds = [(p, _add_ids(m, _NF[0] or "doc", _cnt, _hcv("figlegacyid"))) for p, m in page_mds]
    from . import slidectx as _sx
    if _sx.TAG.get():
        page_mds = _sx.put(page_mds, _sx.TAG.get())
    doc = dict(meta)
    doc["number of pages"] = npg
    doc["kids"] = kids
    if extra:
        doc.update(extra)
    if finalize is not None:
        try:
            if _tform() and any(isinstance(m, compactmd.Pipe) for l in pages.values() for m in l):
                finalize(doc, "\n\n".join(m for m in ("\n\n".join(getattr(m, "html", m) for m in pages.get(p, []) if m.strip()) for p in range(1, npg + 1)) if m) + "\n")
            else:
                finalize(doc, "\n\n".join(m for _, m in page_mds if m) + "\n")
        except Exception:  # noqa: BLE001
            pass
    md_all = None
    if _RSW and "write" not in _NAT.RS_OFF:
        jb = _NAT.engine.dump_doc(doc) if _NAT.engine is not None and "dump" not in _NAT.OFF else None
        if jb is not None:
            _wbytes(os.path.join(out_dir, stem + ".json"), jb, out_dir)
            if not skip_md:
                md_all = "\n\n".join(m for _, m in page_mds if m) + "\n"
                _wbytes(os.path.join(out_dir, stem + ".md"), md_all.encode("utf-8"), out_dir)
                compactmd.keep(os.path.join(out_dir, stem + ".md"), md_all)
            if page_md:
                if skip_md:
                    os.makedirs(os.path.dirname(os.path.abspath(page_md)), exist_ok=True)
                else:
                    text = _page_md_text(page_mds)
                    _wbytes(page_md, text.encode("utf-8"), os.path.dirname(os.path.abspath(page_md)))
                    compactmd.keep(page_md, text)
            return doc, page_mds
    os.makedirs(out_dir, exist_ok=True)
    with open(os.path.join(out_dir, stem + ".json"), "w", encoding="utf-8") as f:
        _dump_doc(doc, f)
    if not skip_md:
        with open(os.path.join(out_dir, stem + ".md"), "w", encoding="utf-8") as f:
            f.write("\n\n".join(m for _, m in page_mds if m) + "\n")
    if page_md:
        os.makedirs(os.path.dirname(os.path.abspath(page_md)), exist_ok=True)
        if not skip_md:
            with open(page_md, "w", encoding="utf-8") as f:
                f.write(_page_md_text(page_mds))
    return doc, page_mds


_RSW = _NAT.rs is not None


def _wbytes(path, data, dirpath):
    try:
        fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o666)
    except OSError:
        os.makedirs(dirpath, exist_ok=True)
        fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o666)
    try:
        mv = memoryview(data)
        while mv:
            mv = mv[os.write(fd, mv):]
    finally:
        os.close(fd)


def _dump_doc(doc, f):
    if _NAT.engine is not None and "dump" not in _NAT.OFF:
        b = _NAT.engine.dump_doc(doc)
        if b is not None:
            f.buffer.write(b)
            return
    out = []
    try:
        if doc.__class__ is not dict:
            raise _JFallback
        _jj(doc, 0, out.append, True)
    except _JFallback:
        jdoc = _jsonable(doc)
        if "metadata" in doc:
            jdoc["metadata"] = doc["metadata"]
        _dump_indent1(jdoc, f)
        return
    f.write("".join(out))


def _dump_indent1(obj, f):
    out = []
    try:
        _ji(obj, 0, out.append)
    except _JFallback:
        json.dump(obj, f, ensure_ascii=False, indent=1)
        return
    f.write("".join(out))


class _JFallback(Exception):
    pass


_JESC = json.encoder.encode_basestring
_JFLT = float.__repr__
_JINT = int.__repr__
_JNL = ["\n" + " " * i for i in range(64)]
_JKEY = {}
_JINF = (float("inf"), float("-inf"))


def _jnl(lv):
    return _JNL[lv] if lv < 64 else "\n" + " " * lv


def _ji(o, lv, w):
    t = o.__class__
    if t is dict:
        if not o:
            w("{}")
            return
        nl = _jnl(lv + 1)
        sep = nl
        w("{")
        for k, v in o.items():
            if k.__class__ is not str:
                raise _JFallback
            kp = _JKEY.get(k)
            if kp is None:
                if len(_JKEY) > 50000:
                    _JKEY.clear()
                kp = _JKEY[k] = _JESC(k) + ": "
            vc = v.__class__
            if vc is str:
                w(sep + kp + _JESC(v))
            elif vc is int:
                w(sep + kp + _JINT(v))
            elif vc is bool:
                w(sep + kp + ("true" if v else "false"))
            elif v is None:
                w(sep + kp + "null")
            else:
                w(sep + kp)
                _ji(v, lv + 1, w)
            sep = "," + nl
        w(_jnl(lv) + "}")
    elif t is list or t is tuple:
        if not o:
            w("[]")
            return
        nl = _jnl(lv + 1)
        sep = nl
        w("[")
        for v in o:
            vc = v.__class__
            if vc is str:
                w(sep + _JESC(v))
            elif vc is int:
                w(sep + _JINT(v))
            elif vc is bool:
                w(sep + ("true" if v else "false"))
            elif v is None:
                w(sep + "null")
            else:
                w(sep)
                _ji(v, lv + 1, w)
            sep = "," + nl
        w(_jnl(lv) + "]")
    elif t is str:
        w(_JESC(o))
    elif o is None:
        w("null")
    elif o is True:
        w("true")
    elif o is False:
        w("false")
    elif t is int:
        w(_JINT(o))
    elif t is float:
        if o != o or o in _JINF:
            raise _JFallback
        w(_JFLT(o))
    else:
        raise _JFallback


def _jj(o, lv, w, top=False):
    t = o.__class__
    if t is dict:
        nl = _jnl(lv + 1)
        sep = nl
        opened = False
        for k, v in o.items():
            if k.__class__ is not str:
                raise _JFallback
            if k[:1] == "_" and not (top and k == "metadata"):
                continue
            kp = _JKEY.get(k)
            if kp is None:
                if len(_JKEY) > 50000:
                    _JKEY.clear()
                kp = _JKEY[k] = _JESC(k) + ": "
            if not opened:
                w("{")
                opened = True
            vc = v.__class__
            if top and k == "metadata":
                w(sep + kp)
                _ji(v, lv + 1, w)
            elif vc is str:
                w(sep + kp + _JESC(v))
            elif vc is int:
                w(sep + kp + _JINT(v))
            elif vc is bool:
                w(sep + kp + ("true" if v else "false"))
            elif v is None:
                w(sep + kp + "null")
            elif vc is float:
                v = round(v, 3)
                if v != v or v in _JINF:
                    raise _JFallback
                w(sep + kp + _JFLT(v))
            else:
                w(sep + kp)
                _jj(v, lv + 1, w)
            sep = "," + nl
        if opened:
            w(_jnl(lv) + "}")
        else:
            w("{}")
    elif t is list or t is tuple:
        if not o:
            w("[]")
            return
        nl = _jnl(lv + 1)
        sep = nl
        w("[")
        for v in o:
            vc = v.__class__
            if vc is str:
                w(sep + _JESC(v))
            elif vc is int:
                w(sep + _JINT(v))
            elif vc is bool:
                w(sep + ("true" if v else "false"))
            elif v is None:
                w(sep + "null")
            elif vc is float:
                v = round(v, 3)
                if v != v or v in _JINF:
                    raise _JFallback
                w(sep + _JFLT(v))
            else:
                w(sep)
                _jj(v, lv + 1, w)
            sep = "," + nl
        w(_jnl(lv) + "]")
    elif t is str:
        w(_JESC(o))
    elif o is None:
        w("null")
    elif o is True:
        w("true")
    elif o is False:
        w("false")
    elif t is int:
        w(_JINT(o))
    elif t is float:
        v = round(o, 3)
        if v != v or v in _JINF:
            raise _JFallback
        w(_JFLT(v))
    else:
        raise _JFallback


def _jsonable(o):
    c = o.__class__
    if c is dict:
        out = {}
        for k, v in o.items():
            if str(k).startswith("_"):
                continue
            vc = v.__class__
            if vc is str or vc is int or vc is bool or v is None:
                out[k] = v
            elif vc is float:
                out[k] = round(v, 3)
            else:
                out[k] = _jsonable(v)
        return out
    if c is list or c is tuple:
        out = []
        ap = out.append
        for v in o:
            vc = v.__class__
            if vc is str or vc is int or vc is bool or v is None:
                ap(v)
            elif vc is float:
                ap(round(v, 3))
            else:
                ap(_jsonable(v))
        return out
    if isinstance(o, dict):
        return {k: _jsonable(v) for k, v in o.items() if not str(k).startswith("_")}
    if isinstance(o, (list, tuple)):
        return [_jsonable(v) for v in o]
    if isinstance(o, float):
        return round(o, 3)
    return o


def _dump_plain(obj, f):
    if _NAT.engine is not None and "dump" not in _NAT.OFF:
        fn = getattr(_NAT.engine, "dump_plain", None)
        b = fn(obj) if fn is not None else None
        if b is not None:
            f.buffer.write(b)
            return
    json.dump(obj, f, ensure_ascii=False, indent=1)
