"""Adds context marks that say which workbook a piece of a sheet belongs to."""
import html
import re

from . import sheetwho
from .sheetjoin import _BETWEEN, _FACTKEY, _NUMBERED, _STATUS, is_note, title_like

_JUNK = re.compile(r"^(?:untitled|no title|title|workbook\s*\d*|book\s*\d*|microsoft (?:excel|office).*|통합\s*문서\s*\d*|제목\s*없음|(?:work)?sheet\s*\d*|시트\s*\d*|.*\.(?:xlsx?|xlsm|xlsb|xltx?|ods|csv|docx?|pdf))$", re.I)
_DATED = re.compile(r"^\s*[(\[（<＜]?\s*(?:단\s*위|units?|기준일|작성일|작성자|작성부서|담당부서|부서|작성|담당|기간|as (?:of|at)|dated?|prepared by|updated|author|version|ver\.?|project|period|status|issue|ref|page|to|from)\s*(?:[:：]|\d|$)", re.I)
_PAREN = re.compile(r"^\s*[(\[（【].*[)\]）】]\s*$")
_FORMNO = re.compile(r"^\s*[(\[<【]?\s*(?:붙임|별지|별첨|별표|서식|첨부|annex|appendix|attachment|form)\s*(?:제?\s*\d+\s*호?.{0,8}|no\.?\s*\d+)?\s*[)\]>】]?\s*$", re.I)
_GENERIC = frozenset("contents content index notes note introduction intro instructions instruction summary home cover sheet data table tables list lists title version overview read me readme guide guidance help menu "
                     "information info details general main page front back start test tests example examples sample samples template form results result report total totals chart charts figure figures "
                     "document control requirements the a an of and for to in on by with".split()) | {"목차", "표지", "차례", "안내", "작성요령", "유의사항", "참고", "비고", "요약", "총괄", "개요", "목록", "현황", "자료"}
_ASIDE = re.compile(r"\b(?:open government|creative commons) licen[cs]e\b|\b(?:notes|assumptions|instructions?|definitions|glossary|understanding|how to|terms used)\b|작성\s*요령|유의\s*사항|작성\s*방법|용어", re.I)
_COVER = re.compile(r"notes?|content|index|front|cover|intro|guid|about|read.?me|info|summary|overview|home|instruction|title|표지|개요|요약|총괄|목차|안내|현황|집계", re.I)
_YEAR = re.compile(r"(?<!\d)(?:19|20)\d{2}(?!\d)")
MAX_COST = 40.0
BLOCK_COST = 70.0
PIECE = 512


def _key(t):
    return re.sub(r"[\W_]+", "", t).lower()


def _words(t):
    return set(re.findall(r"\w{2,}", t.lower()))


def _cost(t):
    return sum(0.7 if ord(ch) > 0x2E80 else 0.25 for ch in t)


def clip(t, most=MAX_COST):
    t = re.sub(r"\s+", " ", t).strip()
    if _cost(t) > most:
        n = 0.0
        for i, ch in enumerate(t):
            n += 0.7 if ord(ch) > 0x2E80 else 0.25
            if n > most - 1:
                t = (t[:i].rsplit(" ", 1)[0] if " " in t[:i] else t[:i]).rstrip(" ,;:-–") + "\u2026"
                break
    t = t.replace("<", "\u2039").replace(">", "\u203a")
    return re.sub(r"-(?=-)", "- ", t).strip()


def first_text(blocks):
    for b in blocks:
        if b.get("t") == "table":
            return None
        t = re.sub(r"\s+", " ", b.get("text") or "").strip() if b.get("t") == "p" and not b.get("sheet_card") else ""
        if t and not (_PAREN.match(t) and len(t) <= 40 or _FORMNO.match(t) or _STATUS.search(t) or b.get("textbox") and len(t.split()) <= 3 and sum(1 for ch in t if ord(ch) > 0x2E80) < 8):
            return t
    return None


def names_workbook(t):
    if not t or not 4 <= len(t) <= 200 or not title_like(t) or _NUMBERED.match(t) or _DATED.match(t) or _ASIDE.search(t):
        return False
    w = re.findall(r"[^\W\d_]+", t.lower())
    cjk = sum(1 for ch in t if ord(ch) > 0x2E80)
    if cjk < 5 and (len(w) < 2 or t[0].islower()) or all(x in _GENERIC for x in w):
        return False
    a, _, b = t.partition(":")
    return not (b.strip() and len(a.split()) <= 2 and (len(b.split()) <= 2 or b.strip()[0].isdigit()) and not t.isupper())


def _texts(blocks):
    for b in blocks:
        if b.get("t") == "p":
            yield b.get("text") or ""
        elif b.get("t") == "table":
            for row in b.get("rows") or ():
                for c in row:
                    for k in c.get("kids") or ():
                        if k.get("t") == "p":
                            yield k.get("text") or ""


def _property(prop, blocks):
    t = re.sub(r"\s+", " ", str(prop() or "")).strip()
    if len(t) < 4 or _JUNK.match(t) or all(x in _GENERIC for x in re.findall(r"[^\W\d_]+", t.lower())):
        return None
    y = set(_YEAR.findall(t))
    return None if y and not any(z in x for x in _texts(blocks) for z in y) else t


def _related(a, b):
    f = lambda t: {x[:5] if ord(x[0]) < 0x2E80 else x[:2] for x in re.findall(r"[^\W\d_]{2,}", t.lower()) if x not in _GENERIC and (ord(x[0]) > 0x2E80 or len(x) > 3)}  # noqa: E731
    return bool(f(a) & f(b))


_LINKING = frozenset("a an and as at by for from in of on or the to with - – — : , / & | ·".split())


def _shared(lines):
    ls = [x.split() for x in lines if x and title_like(x)]
    for first in dict.fromkeys(x[0] for x in ls):  # document order, the same in every run
        g = [x for x in ls if x[0] == first]
        if len(g) < 2 or 2 * len(g) < len(ls):
            continue
        n = 0
        while all(len(x) > n for x in g) and len({x[n].strip(":,") for x in g}) == 1:
            n += 1
        w = g[0][:n]
        while w and w[-1].lower().strip(":,") in _LINKING:
            w = w[:-1]
        t = " ".join(w).rstrip(" :,;-–—")
        if len(w) >= 2 and len(t) >= 8 and names_workbook(t):
            return t
    return None


_MONTH = r"(?:jan|feb|mar|apr|may|june?|july?|aug|sep|sept|oct|nov|dec|january|february|march|april|august|september|october|november|december)"
_PLAIN_EN = re.compile(r"(?:%s|q[1-4]|fy|quarter(?:ly|s)?|year(?:ly|s)?|month(?:ly|s)?|week(?:ly|s)?|daily|annual|half|first|second|third|fourth|[a-z]|datas?|summar(?:y|ies)|lists?|tables?|sheets?|worksheets?|"
                       r"figures?|details?|totals?|overview|results?|reports?|statistics|stats|numbers|values|information|info|notes?|index|contents?|new|old|final|draft|all|other|general|main|"
                       r"the|and|of|for|by|in|on|to|per|with|from|at|as)" % _MONTH, re.I)
_PLAIN_KO = re.compile(r"(?:\d+|제|년도?|월|일|분기|반기|상반기|하반기|상|하|주|차|월별|분기별|연도별|일별|별|연간|월간|주간|전체|총|총괄|종합|요약|개요|목록|리스트|일람|현황|자료|데이터|집계|통계|결과|내역|보고|서|표|시트|기타|참고|비고|및|의|"
                       r"정보|상세|세부|안내)+")
_NUMBERED_HEAD = re.compile(r"^\s*[\[<(]?\s*(?:tables?|figures?|charts?|표|그림)\s*[\dA-Z][\w.\-]*\s*[\]>)]?\s*[:.]?", re.I)


def _tokens(t):
    return sum(0.7 if ord(ch) > 0x2E80 else 0.26 if ch.isalpha() else 0.35 if not ch.isspace() else 0 for ch in t)


def size(blocks):
    n = 0.0
    for b in blocks:
        if b.get("t") != "table":
            n += _tokens(b.get("text") or "")
            continue
        cells = [[k.get("text") or "" for k in c.get("kids") or () if k.get("t") == "p"] for row in b.get("rows") or () for c in row]
        small = sum(sum(map(len, c)) + 3 for c in cells) <= 600
        n += len(cells) * (2.7 if small else 7) + (0 if small else 10 * len(b.get("rows") or ()))
        for c in cells:
            if n > PIECE:
                return n
            n += sum(map(_tokens, c))
    return n


def _specific(t):
    w = [x for x in re.findall(r"[^\W_]+", t) if not x[0].isdigit() and not (_PLAIN_KO if any(ord(ch) > 0x2E80 for ch in x) else _PLAIN_EN).fullmatch(x) and not x.endswith(("별", "담당자"))]
    return len(w) >= 2 or any(len(x) >= (5 if ord(x[0]) > 0x2E80 else 8) for x in w)


def before_name(title, name):
    n = _key(re.sub(r"^\W*\d{1,2}(?:[.\-]\d{1,2})*\W+|\W*\(\d+\)$", "", name))
    w = title.split()
    if len(n) < 2:
        return title
    for i in range(len(w)):
        rest = _key("".join(w[i:]))
        if rest.startswith(n) or len(rest) >= 2 and n.startswith(rest):
            t = " ".join(w[:i]).rstrip(" :,;-–—(")
            while t and t.split()[-1].lower().strip(":,") in _LINKING:
                t = " ".join(t.split()[:-1])
            return t if names_workbook(t) and _specific(t) else None
    return title


_WHEN = re.compile(r"\s*[(\[\uff08][^()\[\]\uff08\uff09]*(?<!\d)(?:19|20)\d{2}(?!\d)[^()\[\]\uff08\uff09]*[)\]\uff09]|(?:\b(?:Q[1-4]|H[12]|%s)\.?\s+)?(?<!\d)(?:19|20)\d{2}(?!\d).*" % _MONTH, re.I)


def with_period(short, title, parts):
    m = None if _YEAR.search(short) else _WHEN.search(title, len(short))
    if not m or len(m[0]) > 40:
        return short
    y = set(_YEAR.findall(m[0]))
    if any(set(_YEAR.findall((q[0].get("text") or "") + " " + (first_text(q[1:]) or ""))) - y for q in parts[1:]):
        return short
    return short + ("" if m[0].lstrip()[0] == "\uff08" else " ") + m[0].strip()


def names_itself(blocks):
    t = first_text(blocks)
    if not t or not title_like(t):
        return False
    t = _NUMBERED_HEAD.sub("", t)
    return any(not (_PLAIN_KO if any(ord(ch) > 0x2E80 for ch in x) else _PLAIN_EN).fullmatch(x) for x in re.findall(r"[^\W_]+", t) if not x.isdigit())


def workbook_name(parts, prop):
    name = parts[0][0].get("text") or ""
    title = first_text(parts[0][1:])
    if names_workbook(title) and len(facts(parts[0], title)) < 2 and len(title.split()) <= 3 and sum(1 for ch in title if ord(ch) > 0x2E80) < 10 and not _YEAR.search(title) and not _COVER.search(name) and not _related(title, str(prop() or "")) \
            and not any(_related(title, (q[0].get("text") or "") + " " + (first_text(q[1:]) or "")) for q in parts[1:]):
        title = None
    tab = next((i for i, b in enumerate(parts[0]) if b.get("t") == "table"), len(parts[0]))
    if title and len(title.split()) > 2 and any(b.get("t") == "p" and title_like(b.get("text") or "") and b["text"].lower().split()[:2] == title.lower().split()[:2] and _key(b["text"]) != _key(title)
                                                and any(x.get("t") == "table" for x in parts[0][i:]) for i, b in enumerate(parts[0]) if i > tab):
        title = None
    if names_workbook(title) and _key(title) != _key(name):
        common = _shared([first_text(p[1:]) for p in parts])
        if common and len(common.split()) >= 3 and title.startswith(common) and not re.search(r"\d", title[len(common):]) and sum(1 for p in parts[1:] if (first_text(p[1:]) or "").startswith(common)) >= 2:
            return common, 0
        short = before_name(title, name)
        if short:
            return short if short == title else with_period(short, title, parts), 0
    title = _shared([first_text(p[1:]) for p in parts])
    if title:
        return title, -1
    title = _property(prop, [b for p in parts for b in p])
    return title, None


_PERSON = re.compile(r"(?:[A-Z]\.?\s?){1,3}[A-Z][a-z'\u2019-]+(?:[A-Z][a-z]+)?|(?:Mrs?|Ms|Dr|Prof)\.?\s.*|[가-힣]{2,3}(?<![팀과부실처국원청시도군구])")
_PLACE = re.compile(r"\b[A-Z]{1,2}\d[A-Z\d]? ?\d[A-Z]{2}\b|\b\d+[,\s][^,]*\b(?:street|road|avenue|lane)\b|@|https?:|www\.|\d{2,4}[-) ]\d{3,4}[- ]\d{4}", re.I)
_COLUMN = re.compile(r"authors?|names?|owners?|details?|values?|description|comments?|changes?|status|signed?|signature|작성자|담당자|성명|이름|내용|비고|값|서명", re.I)
_LEGEND = re.compile(r"[A-Z]{1,6}\s*[\u2013\u2014=-]\s")


def facts(part, title, once=False):
    lines, out, row, stop = [], [], None, None
    for b in part[1:]:
        t = re.sub(r"\s+", " ", b.get("text") or "").strip() if b.get("t") == "p" else ""
        if b.get("t") == "table":
            stop = b
            break
        if not t or b.get("sheet_note") or b.get("textbox") and _key(t) != _key(title):
            continue
        r = b.get("row0")
        if b.get("sheet_card") or r is not None and row is not None and r - row > 4:
            break
        row = r if r is not None else row
        bad = False
        for u in re.split(r"\s*[|\u00b7]\s*|\s+(?=[(\[]\s*(?i:단위|units?)\b)", t):
            m = re.match(r"\s*[(\[]?([^:\uff1a()\[\]]{1,24}?)\s*[:\uff1a]\s*(\S.*?)[)\]]?\s*$", u)
            if m and _key(u) not in _key(title):
                if _FACTKEY.fullmatch(m[1].strip()) and len(m[2]) <= 60:
                    lines.append((True, f"{m[1].strip()}: {m[2]}", b))
                elif len(m[2]) > 60:
                    bad = True
            elif re.search(r"\d{4}", u) and (_BETWEEN.match(u) or re.fullmatch(r"\s*\(?[^()]*(?:현재|기준)\)?\s*|(?i:\s*(?:as (?:of|at)|published|released|updated|version)\b.{4,40})", u)):
                u = u.strip()
                lines.append((True, u[1:-1] if u[0] in "([" and u[-1] in ")]" else u, b))
            elif _PERSON.fullmatch(u.strip()) or _BETWEEN.match(u) or len(u) <= 80 and _PLACE.search(u):
                continue
            elif title_like(u) and len(u.split()) <= 12 and len(u) <= 80 and not _NUMBERED.match(u) and not _LEGEND.match(u) and not is_note(u):
                w = re.findall(r"[^\W\d_]+", u.lower())
                lines.append((None if w and all(x in _GENERIC for x in w) else False, u.strip(), b))
            elif _key(u) not in _key(title):
                bad = True
        if bad:
            stop = b
            break
    if stop is not None and stop.get("t") == "p" and lines and not lines[-1][0]:
        lines.pop()
    pairs = []
    if stop is not None and stop.get("t") == "table" and len(stop.get("rows") or ()) <= 12:
        for r in stop["rows"]:
            c = [" ".join(k.get("text") or "" for k in c.get("kids") or () if k.get("t") == "p").strip() for c in r]
            pairs += [f"{a.strip(' :\uff1a')}: {v}" for a, v in zip(c[::2], c[1::2]) if v and len(v) <= 60 and _FACTKEY.fullmatch(a.strip(" :\uff1a")) and not _COLUMN.fullmatch(v)] if len(c) in (2, 4) else []
    here = _key(re.sub(r"^\W*\d{1,2}(?:[.\-]\d{1,2})*\W+", "", part[0].get("text") or ""))
    lines = [x for x in lines if x[0] is not None and _key(x[1]) not in _key(title) and (x[0] or _key(x[1]) != here)]
    last = max((i for i, x in enumerate(lines) if x[0]), default=-1) if not pairs else len(lines)
    few = sum(1 for x in lines[last + 1:] if not x[0] and x[2].get("cap_of") is None) <= 2
    alone = len(title.split()) <= 2 and sum(1 for ch in title if ord(ch) > 0x2E80) < 16
    for i, (fact, t, b) in enumerate(lines + [(True, t, None) for t in pairs]):
        if (fact or i < last or few and b.get("cap_of") is None or alone and not out) and not any(_key(t) in _key(x) for x in out):
            v = _key(re.sub(r"^[^:\uff1a]{1,24}[:\uff1a]", "", t))
            if once and (_FACTKEY.fullmatch(t.strip()) or fact and len(v) >= 6 and any(v in _key(x) for x in out)):
                continue
            out.append(t)
    return out[:6]


def into_caption(md, text):
    t = "<!-- document: %s -->" % text
    m = re.match(r"<table>\s*<caption>", md)
    if m:
        return md[:m.end()] + t + md[m.end():]
    return re.sub(r"^<table>(\s*)", lambda m: "<table>%s<caption>%s</caption>%s" % (m[1] if " " in m[1] else "", t, m[1]), md, count=1)


def mark(blocks, prop, kind="cover", in_long=True, issuer=False, single=False, line=False):
    heads = [i for i, b in enumerate(blocks) if b.get("sheet_name")]
    if (issuer or single) and kind != "title" and in_long and heads:
        return _mark_who([blocks[a:b] for a, b in zip(heads, heads[1:] + [len(blocks)])], prop, issuer, single, line)
    if len(heads) < 2:
        return
    parts = [blocks[a:b] for a, b in zip(heads, heads[1:] + [len(blocks)])]
    name = parts[0][0].get("text") or ""
    title, src = workbook_name(parts, prop)
    if not title:
        return
    k, w = _key(title), _words(title)
    f = facts(parts[0], first_text(parts[0][1:]) or title) if src == 0 else []
    text = clip(" \u00b7 ".join([title] + f), BLOCK_COST) if f and kind != "title" else clip(title)
    said = lambda t: k in _key(t) or len(w & _words(t)) >= 0.6 * len(w)  # noqa: E731
    for i, p in enumerate(parts):
        if not any(b.get("t") in ("p", "table", "figure") for b in p[1:]):
            continue
        long = _long(p, text, said) if in_long else []
        if in_long:
            _after(p, lambda line: "" if said(line) else text)
        lead = next((b for b in p[1:] if b.get("t") == "table" or b.get("t") == "p" and b.get("cap_of") is None), None)
        if i == src or any(lead is b for b in long):
            continue
        if k in "".join(_key(b.get("text") or "") + "\n" for b in p[1:12] if b.get("t") == "p") or len(w & _words(first_text(p[1:]) or "")) >= 0.6 * len(w):
            continue
        if not in_long:
            line = first_text(p[1:]) or ""
            if names_itself(p[1:]) and size(p) > PIECE:
                continue
            if src is not None and (src < 0 or not _COVER.search(name)) and title_like(line) and (len(line.split()) >= 5 or sum(1 for ch in line if ord(ch) > 0x2E80) >= 15) and not _related(title, line):
                continue
        p[0]["ctx_mark"] = text


_ID = re.compile(r"(?=.*\d)(?=.*[a-z])[a-z\d]{6,}|\d{5,}|[a-z]{1,3}\d{3,}[a-z]?|[\da-f]{8,}", re.I)
_DAY = re.compile(r"(?:19|20)\d{2}(?:0[1-9]|1[0-2])(?:[0-2]\d|3[01])?")
_FILEWORD = frozenset("export exports data dataset file files download downloads report reports table tables sheet list output outputs result results dump tmp temp test tests train dev sample samples example examples copy "
                      "final new old draft col cols column columns row rows value values one two three multi single csv tsv xls xlsx ods txt doc document query untitled unnamed book workbook page part item record records backup all full raw clean input in out id no num ver version rev".split()) \
    | {"내보내기", "다운로드", "자료", "데이터", "파일", "목록", "최종", "수정", "복사본", "사본", "새", "문서", "표", "결과", "조회결과", "조회", "엑셀", "시트", "제목없음"}


def file_name(path):
    t = re.sub(r"\.[A-Za-z]{2,4}$", "", re.split(r"[\\/]", path)[-1])
    t = re.sub(r"\s*(?:\(\d{1,3}\)|\bcopy(?: of)?\b|- ?복사본|사본)\s*", " ", t)
    t = re.sub(r"(?<=[a-z])(?=[A-Z][a-z])", " ", t)
    t = re.sub(r"(?<!\d)-|-(?!\d)|[_+]|%20|\s+", " ", t).strip()
    w = t.split()
    good = [x for x in w if re.fullmatch(r"[^\W\d_]+", x) and x.lower() not in _FILEWORD and x.lower() not in _LINKING]
    if any(_ID.fullmatch(x) and not _DAY.fullmatch(x) or re.fullmatch(r"\d{3,}", x) and not re.fullmatch(r"(?:19|20)\d{2}", x) and not _DAY.fullmatch(x) for x in w) or len(t) > 120:
        return None
    cjk = sum(1 for x in good for ch in x if ord(ch) > 0x2E80)
    return t if cjk >= 4 or sum(1 for x in good if len(x) >= 3) >= 2 else None


def _mark_who(parts, prop, who, single, line):
    if len(parts) < 2 and not single:
        return
    titles = [first_text(p[1:]) for p in parts]
    title, src = workbook_name(parts, prop) if len(parts) > 1 else (titles[0] if names_workbook(titles[0]) else None, 0)
    org, proj = sheetwho.who(parts, titles) if who else (None, None)
    if not title and titles[0] and len(titles[0]) <= 100 and org and _key(org) in _key(titles[0]):
        title, src = titles[0], 0
    if line and not title and org and names_workbook(titles[0]) and before_name(titles[0], parts[0][0].get("text") or "") == titles[0] and names_itself(parts[0][1:]):
        title, src = titles[0], 0
    f = facts(parts[0], titles[0] or title, once=True) if title and src == 0 else []
    k0, own = _key(title or ""), org if title and org and _key(org) in _key(title) else None
    org, proj = [x if x and _key(x) not in k0 else None for x in (org, proj)]
    if org:
        org = next((x for x in f if _key(org) in _key(x) and len(x) <= 60 and not re.search(r"[:\uff1a]", x)), org)
    f = [x for x in f if not any(y and (_key(y) in _key(x) or _key(x) in _key(y)) for y in (org, proj))]
    if not (title or org or proj):
        return
    w = _words(title or "")
    more = [x for x in [org, proj] + f if x]
    whole = clip(" \u00b7 ".join([title] * bool(title) + more), BLOCK_COST)

    def missing(t, line):
        k = _key(t)
        said = not title or k0 in k or len(w & _words(line)) >= 0.6 * len(w)
        ls = [title] if not said else [own] if own and _key(own) not in k else []
        ls += [x for x in more if (x is org or x is proj or not said) and _key(x) not in k]
        return clip(" \u00b7 ".join(ls), BLOCK_COST if len(ls) > 1 else MAX_COST) if ls else ""
    for p in parts:
        if not any(b.get("t") in ("p", "table", "figure") for b in p[1:]):
            continue
        cap = {}
        for b in p[1:]:
            if b.get("t") == "p" and b.get("cap_of") is not None:
                cap.setdefault(b["cap_of"], []).append(b.get("text") or "")
        line_of = lambda b: " ".join(cap.get(b.get("cap_id"), ()))  # noqa: E731
        long = [b for b in p[1:] if b.get("t") == "table" and size([b]) + _tokens(line_of(b)) + _tokens(whole) + 40 > PIECE]
        for b in long:
            t = missing(line_of(b), line_of(b))
            if t:
                b["ctx_cap"] = t
        if long:
            z = max(j for j, b in enumerate(p) if b is long[-1])
            q = next((b for b in p[z + 1:] if b.get("t") == "p"), None)
            t = q is not None and missing(q.get("text") or "", q.get("text") or "")
            if t:
                q["ctx_before"] = t
                q["ctx_glue"] = q.get("cap_of") is None
        if len(parts) > 1 or size(p[1:]) > PIECE:
            _after(p, lambda line: missing(line, line))
        lead = next((b for b in p[1:] if b.get("t") == "table" or b.get("t") == "p" and b.get("cap_of") is None), None)
        if any(lead is b for b in long) or len(parts) < 2 and size(p[1:]) <= PIECE:
            continue
        near, n = [], 0.0
        for b in p[1:]:
            n += size([b])
            if near and n > PIECE - 40:
                break
            near.extend(_texts([b]))
        t = missing("\n".join(near), first_text(p[1:]) or "")
        if t:
            p[0]["ctx_mark"] = t


def mark_csv(blocks, path, kind="cover", in_long=True):
    part = [{"text": ""}, *blocks]
    title = first_text(part[1:])
    text, own = None, False
    if any(b.get("csv_head") and b.get("text") == title for b in blocks):
        return
    if names_workbook(title):
        f = facts(part, title) if kind != "title" else []
        text, own = clip(" \u00b7 ".join([title] + f), BLOCK_COST), True
    else:
        title = file_name(path)
        text = title and clip(title)
    if not text:
        return
    k, w = _key(title), _words(title)
    long = _long(part, text, lambda t: k in _key(t) or len(w & _words(t)) >= 0.6 * len(w)) if in_long else []
    first = next((b for b in blocks if b.get("t") in ("p", "table")), None)
    if not own and first is not None and not any(first is b for b in long):
        first["ctx_before"] = text


def _after(p, tag):
    """the lines below a table (notes, sentences about it) get the comment too, after every table: a splitter may begin a piece there, and the name of the workbook stands nowhere else in it.
    tag(line) -> the text of the comment, "" when the line says it itself"""
    below = False
    for b in p[1:]:
        if b.get("t") == "table":
            below = True
        elif below and b.get("t") == "p" and b.get("cap_of") is None:
            below = False
            if b.get("text") and not b.get("list") and b.get("role", "paragraph") == "paragraph" and "ctx_before" not in b:
                t = tag(b["text"])
                if t:
                    b["ctx_before"], b["ctx_glue"] = t, True


def _long(p, text, said):
    cap = {}
    for b in p[1:]:
        if b.get("t") == "p" and b.get("cap_of") is not None:
            cap.setdefault(b["cap_of"], []).append(b.get("text") or "")
    line_of = lambda b: " ".join(cap.get(b.get("cap_id"), ()))  # noqa: E731
    long = [b for b in p[1:] if b.get("t") == "table" and size([b]) + _tokens(line_of(b)) + _tokens(text) + 40 > PIECE]
    for b in long:
        if not said(line_of(b)):
            b["ctx_cap"] = text
    if long:
        z = max(j for j, b in enumerate(p) if b is long[-1])
        q = next((b for b in p[z + 1:] if b.get("t") == "p"), None)
        if q is not None and not said(q.get("text") or ""):
            q["ctx_before"] = text
    return long


def _start(b):
    return _key(" ".join(k.get("text") or "" for row in (b.get("rows") or ())[:2] for c in row for k in c.get("kids") or () if k.get("t") == "p"))


def take(blocks):
    out, sheet = [], (1, "")
    for b in blocks:
        if b.get("sheet_name"):
            sheet = (b.get("page", 1), b.get("text") or "")
        if b.get("ctx_mark"):
            out.append((*sheet, b.pop("ctx_mark"), "head", ""))
        if b.get("ctx_cap"):
            out.append((*sheet, b["ctx_cap"], "table", _start(b)))
            b["ctx_cap"] = ""
        if b.get("ctx_before"):
            out.append((*sheet, b.pop("ctx_before"), "glue" if b.get("ctx_glue") else "line", _start(b) if b.get("t") == "table" else _key(b.get("text") or "")))
    return out


def put(pages, marks):
    out = list(pages)
    plain = lambda x: _key(html.unescape(re.sub(r"<[^>]+>", " ", x)))  # noqa: E731

    def begins(x, key, caption=False):
        x = x.lstrip("\n")[:20000]
        m = re.match(r"<table>\s*<caption>(.*?)</caption>", x, re.S)
        return x.startswith(("<table>", "| ")) and plain("<table>" + x[m.end():] if m else x).startswith(key) or caption and bool(m) and plain(m[1]).startswith(key)
    for p, name, text, where, key in marks:
        if not 1 <= p <= len(out):
            continue
        bl = out[p - 1].split("\n\n")
        if where == "table":
            k = next((i for i, x in enumerate(bl) if key and x.lstrip("\n").startswith("<table>") and "<!-- document: " not in x[:200] and begins(x, key)), None)
            if k is not None:
                bl[k] = into_caption(bl[k].lstrip("\n"), text)
        elif where in ("line", "glue"):
            k = next((i for i, x in enumerate(bl) if key and (plain(x) == key or begins(x, key, True))), None)
            if k is not None and where == "glue":
                bl[k] = "<!-- document: %s -->\n%s" % (text, bl[k].lstrip("\n"))
            elif k is not None:
                bl.insert(k, "<!-- document: %s -->" % text)
        else:
            k = next((i for i, x in enumerate(bl) if re.match(r"#{1,6} [^\n]*$", x.strip("\n")) and _key(re.sub(r"&\w+;", "", x)) == _key(re.sub(r"&\w+;", "", name))), None)
            if k is not None:
                bl.insert(k + 1, "<!-- document: %s -->" % text)
        out[p - 1] = "\n\n".join(bl)
    return out
