"""Further number formats of spreadsheet cells."""
import re
from decimal import Decimal, ROUND_HALF_UP
from fractions import Fraction
from itertools import islice

_LIT = re.compile(r'"[^"]*"|\\.|_.|\*.|\[[^\]]*\]')
_COND = re.compile(r"\[(<=|>=|<>|<|>|=)\s*(-?[\d.]+)\]")
_ELAP = re.compile(r"\[(h+|m+|s+)\]", re.I)
_WDAY = re.compile(r'("[^"]*"|\\.|\[[^\]]*\])|(a{3,4})(?![a-z/])', re.I)
_FRAC = re.compile(r"(?:([#0?][#0?,]*)(\s+|\\ ))?([#0?]+)\s*/\s*([#0?]+|\d+)")
_LCID = re.compile(r"\[\$[^\]-]*-([0-9A-Fa-f]+)\]")
_WD = {"ko": ("월화수목금토일", "{}요일"), "ja": ("月火水木金土日", "{}曜日"), "zh": ("一二三四五六日", "星期{}")}
_WD_EN = ("Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday")
_BY_LCID = {0x12: "ko", 0x11: "ja", 0x04: "zh"}
_SCRIPT = (("ko", re.compile("[\uac00-\ud7a3]")), ("ja", re.compile("[\u3040-\u30ff]")), ("zh", re.compile("[\u4e00-\u9fff]")))
LANG = [None]


def exact(x):
    return Decimal("%.15g" % x)


_SUP = str.maketrans("0123456789+-\u2212", "\u2070\u00b9\u00b2\u00b3\u2074\u2075\u2076\u2077\u2078\u2079\u207a\u207b\u207b")
_RAISED = re.compile(r"\s*[+\-\u2212]?\d+(?:\s*[,;]\s*\d+)*[\s,;]*")
RAISED = "\u2070\u00b9\u00b2\u00b3\u2074-\u2079\u207a\u207b"


def raised(t):
    return t.translate(_SUP) if _RAISED.fullmatch(t) else t


def script_of(texts):
    t = "\n".join(x[:80] for x in islice(texts, 401))
    return None if t.isascii() else next((k for k, r in _SCRIPT if r.search(t)), None)


def _core(sec):
    return _LIT.sub("", sec)


def _literals(sec):
    out = []
    for m in re.finditer(r'"([^"]*)"|\\(.)|_.|\*.|\[(\$[^\]-]*)[^\]]*\]|\[[^\]]*\]|(.)', sec, re.S):
        q, e, cu, ch = m.groups()
        out.append(q if q is not None else e if e is not None else cu[1:] if cu else (ch if ch and ch not in "0#?.," else ""))
    return "".join(out).strip()


def weekday(f, d):
    if "aaa" not in f.lower() or not any(m.group(2) for m in _WDAY.finditer(f)):
        return None
    m = _LCID.search(f)
    lang = _BY_LCID.get(int(m.group(1), 16) & 0x3FF) if m and int(m.group(1), 16) & 0x3FF else None
    lang = lang or LANG[0]
    k = d.weekday()

    def sub(m):
        if not m.group(2):
            return m.group(0)
        if lang is None:
            return '"%s"' % (_WD_EN[k] if len(m.group(2)) == 4 else _WD_EN[k][:3])
        s, full = _WD[lang]
        return '"%s"' % (full.format(s[k]) if len(m.group(2)) == 4 else ("周" + s[k] if lang == "zh" else s[k]))
    return _WDAY.sub(sub, f)


def has_weekday(f):
    return "aaa" in f.lower() and any(m.group(2) for m in _WDAY.finditer(f))


def _elapsed(x, sec):
    m = _ELAP.search(sec)
    u = m.group(1)
    tot = int((Decimal(repr(abs(x))) * 86400).quantize(Decimal(1), rounding=ROUND_HALF_UP))
    k = u[0].lower()
    lead = tot // {"h": 3600, "m": 60, "s": 1}[k]
    rest = {"h": (tot % 3600 // 60, tot % 60), "m": (None, tot % 60), "s": (None, None)}[k]
    out = []
    for t in re.finditer(r'"([^"]*)"|\\(.)|\[(h+|m+|s+)\]|\[[^\]]*\]|_.|\*.|(m+|s+)|(.)', sec, re.I):
        q, e, el, ms, ch = t.groups()
        if q is not None or e is not None:
            out.append(q if q is not None else e)
        elif el:
            out.append(str(lead).rjust(len(el), "0"))
        elif ms:
            v = rest[0] if ms[0].lower() == "m" else rest[1]
            if v is None:
                return None
            out.append(str(v).rjust(min(len(ms), 2), "0"))
        elif ch is not None:
            if ch in "0#?":
                return None
            out.append(ch)
    return ("-" if x < 0 else "") + "".join(out).strip()


def _fraction(x, sec, m):
    a = abs(x)
    whole, _, num, den = m.groups()
    if den.isdigit() and den.strip("0"):
        d = int(den)
        n = int(Decimal(repr(a * d)).quantize(Decimal(1), rounding=ROUND_HALF_UP))
        fr = (n, d)
    else:
        q = Fraction(repr(a)).limit_denominator(10 ** min(len(den), 6) - 1)
        fr = (q.numerator, q.denominator)
    n, d = fr
    if whole:
        i, n = divmod(n, d)
        body = " ".join(p for p in ((str(i) if i or not n else ""), "%d/%d" % (n, d) if n else "") if p)
    else:
        body = "%d/%d" % (n, d)
    pre, post = _literals(sec[:m.start()]), _literals(sec[m.end():])
    return ("-" if x < 0 and (n or whole and i) else "") + pre + body + post


_PLAIN = set()
_PLAIN_NEG = set()
_ZERO = {}


def _plain(f, x):
    if x and len(_PLAIN) < 4096 and len(_PLAIN_NEG) < 4096:
        (_PLAIN if x > 0 else _PLAIN_NEG).add(f)


def extra(v, x, f, secs, fmt):
    if x > 0 and f in _PLAIN or x <= -1 and f in _PLAIN_NEG:
        return None
    if x == 0 and not _COND.search(f):
        if f not in _ZERO:
            if len(_ZERO) > 4096:
                _ZERO.clear()
            _ZERO[f] = _extra("0", 0.0, f, secs, fmt)
        return _ZERO[f]
    return _extra(v, x, f, secs, fmt)


def _extra(v, x, f, secs, fmt):
    cond = [_COND.search(s) for s in secs]
    if any(cond):
        for i, s in enumerate(secs[:3]):
            c = cond[i]
            if c is None:
                if not (i == 2 or i == len(secs) - 1 or (i == 0 and x > 0) or (i == 1 and x < 0)):
                    continue
            else:
                n = float(c.group(2))
                if not {"<": x < n, ">": x > n, "<=": x <= n, ">=": x >= n, "=": x == n, "<>": x != n}[c.group(1)]:
                    continue
            s = _COND.sub("", s)
            core = _core(s)
            if not re.search(r"[0#?@]|general|[ymdhs]", core, re.I):
                return _literals(s)
            return fmt(v, s)
        return None
    neg = False
    if x == 0 and len(secs) >= 3:
        sec = secs[2]
    elif x < 0 and len(secs) >= 2:
        sec, neg = secs[1], True
    else:
        sec = secs[0]
    if _ELAP.search(sec):
        return _elapsed(-x if neg else x, sec)
    core = _core(sec)
    low = core.lower()
    if "general" in low or "@" in core or re.search(r"[ymdhs]|a/p|am/pm|aaa|e[+-]", low):
        return _plain(f, x)
    if not re.search(r"[0#]", core):
        if x == 0 and len(secs) >= 3 or len(secs) >= 2:
            return _literals(sec)
        return None
    if "/" in core:
        nolit = re.sub(r'"[^"]*"|\\[^ ]|\[[^\]]*\]', lambda m: "\x00" * len(m.group(0)), sec)
        m = _FRAC.search(nolit)
        if m:
            return _fraction(-x if neg else x, sec, m)
        return None
    masked = re.sub(r'"[^"]*"|\\.|_.|\*.|\[[^\]]*\]', lambda m: "\x00" * len(m.group(0)), sec)
    last = max(masked.rfind(c) for c in "0#?")
    k = 0
    while last + 1 + k < len(masked) and masked[last + 1 + k] == ",":
        k += 1
    ax = -x if neg else x
    if k:
        q = exact(ax) / (Decimal(1000) ** k)
        return fmt("{:f}".format(q), sec[:last + 1] + sec[last + 1 + k:])
    digits = re.sub(r"[^0#?.%]", "", masked)
    nd = len(digits.partition(".")[2].replace("%", "")) if "." in digits else 0
    y = exact(ax) * (100 if "%" in digits else 1)
    if y.quantize(Decimal(1).scaleb(-min(nd, 15)), rounding=ROUND_HALF_UP) == 0:
        if "0" not in digits:
            return _literals(sec)
        if ax < 0:
            return fmt("0", sec)
    return _plain(f, x) if "0" in digits else None
