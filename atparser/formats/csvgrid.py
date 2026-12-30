"""Reads delimited text files that hold more than one table."""
import csv
import io
import re
from collections import Counter
from math import log2

from ..structure import hconv
from .sheetjoin import _FIELD, _NUM, _NUMBERED, _between, is_fact, is_word, title_like, value_row

MOST = 400000
_DATE = re.compile(r"\d{4}[-./]\d{1,2}[-./]\d{1,2}\.?(?:\(.\))?(?:[ T]\d{1,2}:\d{2}(?::\d{2})?)?|\d{1,2}[-./]\d{1,2}[-./]\d{2,4}|\d{1,2}-[A-Z][a-z]{2}-\d{2,4}|\d{4}년\s*\d{1,2}월\s*\d{1,2}일")


def _read(text, delim, **kw):
    csv.field_size_limit(max(csv.field_size_limit(), len(text) + 1))
    out, a, rd = [], 0, csv.reader(io.StringIO(text, newline=""), delimiter=delim, **kw)
    for r in rd:
        out.append((r, a, rd.line_num))
        a = rd.line_num
    return out


def _usual(rows):
    n = Counter(len(r) for r in rows if any(x.strip() for x in r))
    return max(((k, w) for w, k in n.items() if w > 1), default=(0, 0))


def records(text, delim):
    got = _read(text, delim)
    if not hconv(None, "csvdialect"):
        return [r for r, _, _ in got]
    d, quoted, use = re.escape(delim), '(?:[^"]|"")*"[ \t]*(?=%s|[\r\n]|$)', {}
    ways = [({"skipinitialspace": True}, 0, len(re.findall(d + ' +"', text)) == len(re.findall(d + ' +"' + quoted % d, text)) > 0),
            ({"escapechar": "\\"}, 0, re.search(r'\\"(?!\s*(?:%s|[\r\n]|$))' % d, text)),
            ({"quotechar": "'"}, 0, '"' not in text and re.search(r"(?m)(?:^|%s)'[^'\n]*''[^'\n]*'(?=%s|\r?$)" % (d, d), text)),
            ({"quotechar": "'"}, 1, '"' not in text and re.search(r"(?m)(?:^|%s)'[^'\n]*%s[^'\n]*'(?=%s|\r?$)" % (d, d, d), text))]
    for kw, more, seen in ways:
        if seen:
            other = _read(text, delim, **kw)
            if _usual([r for r, _, _ in other])[0] >= _usual([r for r, _, _ in got])[0] + more:
                got, use = other, kw
    full = [r for r, _, _ in got if any(r)]
    if len(full) > 1 and all(len(r) == 1 for r in full):
        inner = "\n".join(r[0] if r else "" for r, _, _ in got)
        rows = [r for r, _, _ in _read(inner, delimiter(inner, delim))]
        k, w = _usual(rows)
        return rows if w > 2 and k == len(full) else [r for r, _, _ in got]
    lines, q, out = list(io.StringIO(text, newline="")), use.get("quotechar", '"'), []
    alone = lambda x: next(csv.reader([x], delimiter=delim, **({"quoting": csv.QUOTE_NONE} if x.count(q) % 2 else use)), [])  # noqa: E731
    width = _usual([r for r, a, b in got if b - a == 1])[1] or _usual([alone(x) for x in lines])[1]
    for r, a, b in got:
        if len(r) != width and (b - a > 1 or lines[a].count(q) % 2) or b - a > 1 and sum(x.count(q) for x in lines[a:b]) % 2:
            each = [alone(x) for x in lines[a:b]]
            some = [x for x in each if any(x)]
            if some and sum(len(x) == width for x in some) >= 0.8 * len(some):
                out += each
                continue
        out.append(r)
    return out


def parse(text, delim):
    return [[x.strip() for x in r] for r in records(text, delim)]


def delimiter(text, first):
    head = text[:200000]
    if len(text) > len(head):
        head = head[:head.rfind("\n") + 1]
    score = {}
    for d in (first, *",\t;|"):
        if d and d not in score:
            try:
                n = Counter(len(r) for r in csv.reader(io.StringIO(head, newline=""), delimiter=d) if any(x.strip() for x in r))
            except csv.Error:
                continue
            if d == first and len(n) == 1 and min(n) > 1:
                return first
            score[d] = sum(k * log2(w) for w, k in sorted(((w, k) for w, k in n.items() if w > 1), key=lambda x: -x[1])[:2])
    for d in "^~\x01\x1f" if hconv(None, "csvdialect") else "":
        n = {x.count(d) for x in head.splitlines() if x.strip()} if d in head else {0}
        if len(n) == 1 and min(n) > 1:
            return d
    return max(score, key=score.get) if any(score.values()) else first


def plain(rows):
    f = [[j for j, x in enumerate(r) if x] for r in rows]
    if not all(f) or len(f[0]) < 2 and any(len(x) > 1 for x in f):
        return False
    used = {j for x in f for j in x}
    return len(used) == max(used) - min(used) + 1


def _type(x):
    return "n" if _NUM.match(x) and any(ch.isdigit() for ch in x) else "d" if _DATE.fullmatch(x) else "s"


def _header(rows):
    first = [(x, _type(x)) for x in rows[0] if x]
    if len(first) < 2 or value_row(first):
        return False
    if max(len([x for x in r if x]) for r in rows) <= 2:
        return any(_type(x) != "s" for x in rows[1] if x) and all(k == "s" and is_word(x) for x, k in first)
    return True


def _cells(b):
    return [[" ".join(k["text"] for k in c["kids"] if k.get("t") == "p") for c in r] for r in b["rows"]]


def blocks(rows):
    while rows and not any(rows[-1]):
        rows.pop()
    lead = next((i for i, r in enumerate(rows) if any(r)), 0)
    rows = rows[lead:]
    if not rows or plain(rows) or sum(map(len, rows)) > MOST or sum(1 for r in rows if r and r[0][:1] == "@") >= 3:
        return None
    from .xlsx import XlsxReader
    lay = XlsxReader.__new__(XlsxReader)
    lay._csv = True
    cells = {(i, j): (x, _type(x)) for i, r in enumerate(rows) for j, x in enumerate(r) if x}
    out = lay.regions(cells, [], {}, {}, 1)
    tables = [b for b in out if b.get("t") == "table"]
    got = Counter(b["text"] for b in out if b.get("t") == "p") + Counter(x for b in tables for r in _cells(b) for x in r if x)
    if not tables or not same_text(got, Counter(x for x, _ in cells.values())):
        return None
    for b in tables:
        h = _header(_cells(b))
        for i, r in enumerate(b["rows"]):
            for c in r:
                c["header"] = h and i == 0
    lines = [b for b in out if b.get("t") == "p" and not b.get("sheet_note")]
    if len(tables) == 1 and not lines:
        return None
    if sum(1 for x in rows[0] if x) >= 2 and not any(b["row0"] > 0 and b["rows"][0][0]["header"] for b in tables) or \
            len(tables) > 1 and not lines and not all(b["rows"][0][0]["header"] for b in tables[1:]):
        return None
    return headings(out) if hconv(None, "csvhead") else out


_MARK = re.compile(r"#+\s+(?![a-z])")
_SEP = re.compile(r"\s*\"?sep=([^\w\s\"]|\t)\"?[ ,;]*(?:\r\n|\r|\n)", re.I)


def said_delimiter(text):
    m = _SEP.match(text)
    return (m[1], text[m.end():]) if m else (None, text)


_DAY = re.compile(r"\d{1,4}\s*[-./年년]\s*\d{1,2}\s*[-./月월]\s*\d{1,4}(?:\s*[일日])?|\d{1,2}(?:st|nd|rd|th|\.)? [^\W\d_]{3,9}\.?,? \d{4}|[^\W\d_]{3,9}\.? \d{1,2},? \d{4}|\d{1,2}:\d\d(?::\d\d)?")
_COUNT = re.compile(r"\d[\d,.]*\s*(?:(?:건|개|명|행|쪽|페이지|rows?|records?|entries|items?|results?|lines?|pages?)(?![^\W\d_])|[条件行页頁])|\b(?:page|sheet|seite|시트)\s*\d+", re.I)
_OTHER = re.compile(r"\b[A-Za-z]{1,4}[-.]?\d[\w.-]*|\d+\s*(?:학?년도?|월|일|분기|年度?|月|日|季度|期)?")
_WHEN = re.compile(r"(?:일|일자|일시|기간|기준|시점|날짜|日期|日時|时间|期间|期間|時点|截至)\s*[:：]?\s*\d{4}|\b(?:exported|created|generated|printed|updated|downloaded|prepared|extracted|issued)\b.*\d", re.I)


def _words(t):
    return sum(len(w) / 2 if re.search(r"[\u3040-\u30ff\u4e00-\u9fff]", w) else len(w) > 1 for w in re.findall(r"[^\W\d_]+", t))


def _title(b):
    t = _MARK.sub("", (b.get("text") or "").strip(), count=1)
    if _NUMBERED.match(t) and title_like(t):
        return True
    if not title_like(t) or is_fact(t) or _FIELD.match(t) or _WHEN.search(t) or re.fullmatch(r"[\w-]+(?:[._/\\][\w-]+)+", t):
        return False
    rest = _COUNT.sub(" ", _DAY.sub(" ", t))
    exact, rest = rest != t, " ".join(_OTHER.sub(" ", rest).split())
    if not rest or _between(rest):
        return False
    if exact:
        return _words(rest) >= 3
    size = max(len(w) * (2 if ord(w[0]) > 0x2E80 else 1) for w in re.findall(r"[^\W\d_]+", rest) or [""])
    if rest != " ".join(t.split()):
        return _words(rest) >= 2 or size >= 8
    return _words(rest) >= 2 or size >= 4 and not t[0].islower()


def headings(out):
    from .sheetmark import first_text, names_workbook
    tables = [b for b in out if b.get("t") == "table"]
    first = next((i for i, b in enumerate(out) if b.get("t") == "table"), 0)
    of = {id(t): [b for b in out if b.get("cap_of") is not None and b["cap_of"] == t.get("cap_id") and _title(b)] for t in tables}
    name = first_text(out)
    name = next((b for b in out[:first] if " ".join(b["text"].split()) == name and not b.get("sheet_note") and _title(b)), None) if name and names_workbook(_MARK.sub("", name, count=1)) else None
    level = {}
    if name is not None and not any(b is name for b in of[id(tables[0])]):
        level[id(name)] = 1
    top = 1 + len(level)
    for t in tables:
        for k, b in enumerate(of[id(t)]):
            level[id(b)] = top + (k > 0)
    for b in out:
        if b.get("t") == "p" and id(b) in level:
            b.update(text=_MARK.sub("", b["text"].strip(), count=1), outline=level[id(b)], style={"bold": True}, csv_head=True)
        elif b.get("t") == "p" and re.match(r"\s*#{1,6}\s", b["text"]):
            b["sharp"] = True
        if level:
            b.pop("cap_of", None)
            b.pop("cap_id", None)
    return out


def same_text(a, b):
    if a == b:
        return True
    return "".join(sorted("".join(a.elements()).replace(" ", ""))) == "".join(sorted("".join(b.elements()).replace(" ", "")))
