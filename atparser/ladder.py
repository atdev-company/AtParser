"""Assigns list depth from the kind of list marker."""
import collections
import re
import unicodedata
import re as _re_hoist
from .hncsym import number as _hnc_number
_rx1 = _re_hoist.compile('^(?P<open>[(\\[（［〔【<〈])?\\s{0,1}(?P<core>제\\s?\\d{1,3}\\s?(?:편|장|절|관|조|항)|\\d{1,3}(?:\\.\\d{1,3})+|\\d{1,3}|[A-Za-z]{1,5}|[가-힣]|[ㄱ-ㅎ])(?P<close>[)\\]）］〕】>〉]|[.．](?![\\d])\\)?|:(?!\\d))?(?P<sep>[ \\t\u3000]+|$)?')
_rx2 = _re_hoist.compile('제\\s?(\\d{1,3})\\s?(편|장|절|관|조|항)$')
_rx3 = _re_hoist.compile('\\d{1,3}(?:\\.\\d{1,3})+$')
_rx4 = _re_hoist.compile('[A-Za-z]{1,5}$')
_rx5 = _re_hoist.compile('\\s+')
_rx6 = _re_hoist.compile('^([<＜〈\\[【《≪])[^<>＜＞〈〉\\[\\]【】《》≪≫]{1,120}([>＞〉\\]】》≫])$')

VARIANTS = {}
for cls, chars in (("o", "○◦ㅇ°⚬❍"), ("dash", "-–—ㅡ―‒−"), ("dot", "·∙•‧⋅●・"), ("note", "※＊*"),
                   ("tri", "▶►▸▷▹➤➢"), ("box", "□■◻◼▢▪▫☐❏❑"), ("diamond", "◇◆◈❖"), ("check", "✓✔☑√"),
                   ("arrow", "→⇒⇨➔➜➙➛➝➞☞↳"), ("star", "★☆✱"), ("tri_up", "△▲"), ("circle2", "◎◉")):
    for ch in chars:
        VARIANTS[ch] = cls

PROSE_PUNCT = set("([{<«‹「『【〔〈《“‘\"'.,:;!?…~/%&@#$^_=|\\`")

ROMAN_U = "ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩⅪⅫ"
ROMAN_L = "ⅰⅱⅲⅳⅴⅵⅶⅷⅸⅹⅺⅻ"
HANGUL_SEQ = "가나다라마바사아자차카타파하"
JAMO_SEQ = "ㄱㄴㄷㄹㅁㅂㅅㅇㅈㅊㅋㅌㅍㅎ"
CIRC_NUM = "①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳㉑㉒㉓㉔㉕㉖㉗㉘㉙㉚㉛㉜㉝㉞㉟"
CIRC_NEG = "❶❷❸❹❺❻❼❽❾❿"
CIRC_SANS = "➀➁➂➃➄➅➆➇➈➉"
CIRC_SANS_NEG = "➊➋➌➍➎➏➐➑➒➓"
CIRC_JAMO = "㉠㉡㉢㉣㉤㉥㉦㉧㉨㉩㉪㉫㉬㉭"
CIRC_HANGUL = "㉮㉯㉰㉱㉲㉳㉴㉵㉶㉷㉸㉹㉺㉻"
PAREN_NUM = "⑴⑵⑶⑷⑸⑹⑺⑻⑼⑽⑾⑿⒀⒁⒂⒃⒄⒅⒆⒇"
PAREN_LAT = "⒜⒝⒞⒟⒠⒡⒢⒣⒤⒥⒦⒧⒨⒩⒪⒫⒬⒭⒮⒯⒰⒱⒲⒳⒴⒵"
PAREN_JAMO = "㈀㈁㈂㈃㈄㈅㈆㈇㈈㈉㈊㈋㈌㈍"
PAREN_HANGUL = "㈎㈏㈐㈑㈒㈓㈔㈕㈖㈗㈘㈙㈚㈛"
CIRC_LAT_U = "ⒶⒷⒸⒹⒺⒻⒼⒽⒾⒿⓀⓁⓂⓃⓄⓅⓆⓇⓈⓉⓊⓋⓌⓍⓎⓏ"
CIRC_LAT_L = "ⓐⓑⓒⓓⓔⓕⓖⓗⓘⓙⓚⓛⓜⓝⓞⓟⓠⓡⓢⓣⓤⓥⓦⓧⓨⓩ"
SELF_ENUM = [("circ_num", CIRC_NUM), ("circ_neg", CIRC_NEG), ("circ_sans", CIRC_SANS), ("circ_sans_neg", CIRC_SANS_NEG),
             ("circ_jamo", CIRC_JAMO), ("circ_hangul", CIRC_HANGUL), ("paren_num", PAREN_NUM), ("paren_lat", PAREN_LAT),
             ("paren_jamo", PAREN_JAMO), ("paren_hangul", PAREN_HANGUL), ("circ_lat_u", CIRC_LAT_U),
             ("circ_lat_l", CIRC_LAT_L), ("roman_u", ROMAN_U), ("roman_l", ROMAN_L)]
SELF_MAP = {ch: (cls, i + 1) for cls, s in SELF_ENUM for i, ch in enumerate(s)}

OPEN = "([（［〔【<〈"
CLOSE = ")]）］〕】>〉"
SUFFIX = ".．:)）]"


def roman_val(s):
    s = s.upper()
    vals = {"I": 1, "V": 5, "X": 10, "L": 50, "C": 100}
    if not s or any(c not in vals for c in s):
        return None
    tot = 0
    for i, c in enumerate(s):
        v = vals[c]
        if i + 1 < len(s) and vals[s[i + 1]] > v:
            tot -= v
        else:
            tot += v
    canon = {1: "I", 2: "II", 3: "III", 4: "IV", 5: "V", 6: "VI", 7: "VII", 8: "VIII", 9: "IX", 10: "X", 11: "XI",
             12: "XII", 13: "XIII", 14: "XIV", 15: "XV", 16: "XVI", 17: "XVII", 18: "XVIII", 19: "XIX", 20: "XX"}
    return tot if canon.get(tot) == s.upper() else None


ENUM_RE = _rx1


class Prefix(dict):
    pass


def _enum_core(core):
    out = []
    m = _rx2.match(core)
    if m:
        return [("je_" + m.group(2), int(m.group(1)))]
    if _rx3.match(core):
        parts = core.split(".")
        return [("dec%d" % len(parts), int(parts[-1]))]
    if core.isdigit():
        return [("dec", int(core))]
    if len(core) == 1 and core in HANGUL_SEQ:
        return [("hangul", HANGUL_SEQ.index(core) + 1)]
    if len(core) == 1 and core in JAMO_SEQ:
        return [("jamo", JAMO_SEQ.index(core) + 1)]
    if _rx4.match(core):
        rv = roman_val(core)
        if rv is not None:
            out.append(("roman_u" if core.isupper() else "roman_l", rv))
        if len(core) == 1:
            out.append(("lat_u" if core.isupper() else "lat_l", ord(core.lower()) - 96))
    return out


def parse_prefix(text):
    t = (text or "").lstrip(" \t　﻿")
    if not t:
        return None
    one = _rx5.sub(" ", t).strip()
    m = _rx6.match(one)
    if m and "<>＜＞〈〉[]【】《》≪≫".find(m.group(1) + m.group(2)) % 2 == 0 and "<>＜＞〈〉[]【】《》≪≫".find(m.group(1) + m.group(2)) >= 0:
        return Prefix(kind="wrap", cls="wrap" + m.group(1) + m.group(2), raw=m.group(1), val=None, sep=True)
    c0 = t[0]
    if c0 in "ㅇㅡ" and t[1:2] in (" ", "\t", "\u3000"):
        return Prefix(kind="glyph", cls=VARIANTS[c0], raw=c0, val=None, sep=True)
    if c0 in SELF_MAP:
        cls, v = SELF_MAP[c0]
        sep = len(t) == 1 or t[1] in " \t　" or not t[1].isalnum() or True
        return Prefix(kind="enum", cls=cls, raw=c0, val=v, sep=t[1:2] in (" ", "\t", "　", ""), types=[(cls, v)])
    m = ENUM_RE.match(t)
    if m:
        op, core, cl, sep = m.group("open") or "", m.group("core"), m.group("close") or "", m.group("sep")
        cands = _enum_core(core)
        if cands:
            ok = False
            if op and cl and OPEN.find(op) == CLOSE.find(cl[:1]) and OPEN.find(op) >= 0:
                ok = True
            elif not op and cl and cl[:1] in SUFFIX:
                ok = True
            elif not op and not cl and cands[0][0].startswith("je_"):
                ok = True
            elif not op and not cl and (cands[0][0].startswith(("dec2", "dec3", "dec4")) and sep):
                ok = True
            elif not op and not cl and cands[0][0] == "dec" and sep and m.end() < len(t) and t[m.end()].isalpha():
                return Prefix(kind="enum", cls=None, style="%s_", raw=m.group(0).strip(), types=cands,
                              val=cands[0][1], sep=True, bare=True)
            if ok and (sep is not None or cands[0][0].startswith("je_")):
                if sep is None and m.end() < len(t) and t[m.end()].isalnum() and not cands[0][0].startswith("je_"):
                    ok = False
            if ok:
                style = (op or "") + "%s" + (cl[:1] if cl else "")
                return Prefix(kind="enum", cls=None, style=style, raw=m.group(0).strip(), types=cands,
                              val=cands[0][1], sep=bool(sep))
    if not (c0.isalnum() or c0.isspace()) and c0 not in PROSE_PUNCT:
        run = c0
        k = 1
        while k < len(t) and t[k] == c0 and k < 3:
            run += t[k]
            k += 1
        sep = k >= len(t) or t[k] in " \t　"
        if c0 == "-" and k < len(t) and t[k].isdigit():
            return None
        cls = VARIANTS.get(c0)
        if cls is None:
            cat = unicodedata.category(c0)
            if cat.startswith(("P", "S", "C")) or "" <= c0 <= "" or c0 >= "\U000f0000":
                cls = "g:" + c0
            else:
                return None
        return Prefix(kind="glyph", cls=cls, raw=run, val=None, sep=sep)
    if t[:2] in ("o ", "o\t") and len(t) > 2 and not t[2].islower():
        return Prefix(kind="glyph", cls="o", raw="o", val=None, sep=True)
    return None


T_REG = 0.90
MIN_ITEMS = 3


def item_class(text, marker=""):
    t = (text or "").lstrip(" \t　﻿")
    if t and t[0] >= "\U000f0000":
        n = _hnc_number(t)
        if n is not None:
            return "pua:" + n[0], n[1]
    p = parse_prefix(t)
    if p is not None and p["kind"] == "glyph":
        return "g:" + p["raw"][0], None
    if p is not None and p["kind"] == "enum":
        if p.get("cls"):
            if p["cls"] == "circ_sans_neg":
                from .structure import hconv as _hcl
                if _hcl(None, "circsent"):
                    return "e:circ_neg", p.get("val")
            return "e:" + p["cls"], p.get("val")
        typ, v = p["types"][0]
        return "e:" + ((p.get("style") or "%s") % typ), v
    mk = (marker or "").strip()
    if mk:
        q = parse_prefix(mk + " x")
        if q is not None and q["kind"] == "glyph":
            return "g:" + q["raw"][0], None
        if q is not None and q["kind"] == "enum":
            typ, v = q["types"][0]
            return "e:" + ((q.get("style") or "%s") % typ), v
        return "m:" + mk, None
    return None, None


def _sections(blocks):
    secs = [[]]

    def walk(bl, sec):
        for b in bl:
            if b.get("t") == "box":
                sec.append(b)
                ns = []
                secs.append(ns)
                walk(b.get("kids", []), ns)
            else:
                sec.append(b)
    walk(blocks, secs[0])
    return secs


def _regular(items, orph=False):
    by = collections.defaultdict(list)
    for a in items:
        by[a["cls"]].append(a)
    n = len(items)
    D = P = E = 0.0
    ne = 0
    for c, xs in by.items():
        if orph:
            ys = [a for a in xs if a["pcls"] is not None] or xs
            nor = len(xs) - len(ys) if ys is not xs else 0
            D += collections.Counter(a["depth"] for a in ys).most_common(1)[0][1] + nor
            P += collections.Counter(a["pcls"] for a in ys).most_common(1)[0][1] + nor
        else:
            D += collections.Counter(a["depth"] for a in xs).most_common(1)[0][1]
            P += collections.Counter(a["pcls"] for a in xs).most_common(1)[0][1]
        if xs[0]["val"] is not None:
            last, ok = {}, 0
            for a in xs:
                key = (a["scope"], a["pid"])
                pv = last.get(key)
                ok += pv is None or a["val"] == pv + 1
                last[key] = a["val"]
            E += ok
            ne += len(xs)
    D, P = D / n, P / n
    E = E / ne if ne else 1.0
    return min(D, P, E), D, P, E, n, len(by)


def _scan(sec, flat, PM):
    items, scope, run = [], 0, 0
    stack = []
    for b in sec:
        if b.get("t") == "p" and b.get("role") == "heading":
            scope += 1
            run += 1
            stack = []
            continue
        li = b.get("list") if b.get("t") == "p" and b.get("role", "paragraph") == "paragraph" else None
        if not li:
            if b.get("t") == "box":
                stack = []
            if b.get("t") != "p" or (b.get("text") or "").strip():
                run += 1
            continue
        if li.get("explicit") or li.get("note"):
            continue
        if b.get("_csflip"):
            continue
        if flat and (b.get("pinfo") or {}).get("align") == "CENTER":
            continue
        cls, val = item_class(b.get("text", ""), li.get("marker") or "")
        if cls is None:
            continue
        if PM and not stack:
            chain, c = [], PM.get(cls)
            while c is not None and c not in chain and c != cls:
                chain.append(c)
                c = PM.get(c)
            for c in reversed(chain):
                stack.append([c, {"lv0": None, "hang": False}])
        types = [x[0] for x in stack]
        if cls in types:
            k = types.index(cls)
            del stack[k:]
        a = {"b": b, "cls": cls, "val": val, "scope": scope, "depth": len(stack), "run": run, "lv0": li.get("level", 0),
             "hang": ((b.get("pinfo") or {}).get("indent") or 0) < 0,
             "pcls": stack[-1][0] if stack else None, "pid": id(stack[-1][1]) if stack else None,
             "plv0": stack[-1][1]["lv0"] if stack else None, "phang": stack[-1][1]["hang"] if stack else False}
        stack.append([cls, a])
        items.append(a)
    return items


def ladder_depth(blocks, fire=None, flat=False, orph=False):
    from .structure import hconv as _hcl2
    changed = 0
    for sec in _sections(blocks):
        items = _scan(sec, flat, None)
        if flat and items:
            votes = collections.defaultdict(collections.Counter)
            for a in items:
                votes[a["cls"]][a["pcls"]] += 1
            PM = {c: v.most_common(1)[0][0] for c, v in votes.items()}
            if any(x is not None for x in PM.values()):
                items = _scan(sec, flat, PM)
        if len(items) < MIN_ITEMS:
            continue
        R, D, P, E, n, k = _regular(items)
        if k < 2 or R < T_REG:
            continue
        inv = {a["run"] for a in items if a["plv0"] is not None and (a["lv0"] < a["plv0"] or (flat and a["lv0"] == a["plv0"])) and (a["hang"] or a["phang"])}
        sec_changed = 0
        for a in items:
            if a["run"] not in inv:
                continue
            if a["b"].get("_csrun") and _hcl2(None, "circsent2"):
                continue
            li = a["b"]["list"]
            lv = min(a["depth"], 5)
            if li.get("level", 0) != lv:
                if fire:
                    fire("s-ladderdepth", a["b"].get("text", "")[:60], before=li.get("level", 0), after=lv, R=round(R, 3))
                li["level"] = lv
                sec_changed += 1
        changed += sec_changed
        last = 0
        for b in sec:
            li = b.get("list") if b.get("t") == "p" else None
            if b.get("t") == "p" and b.get("role") == "heading":
                last = -1
            elif li and li.get("note") and sec_changed:
                li["level"] = min(last + 1, 5)
            elif li:
                last = li.get("level", 0)
    return changed

from . import rsinfer as _rsinfer
_rsinfer.install_ladder(globals())
