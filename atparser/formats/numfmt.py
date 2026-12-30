"""Formats numbers the way a spreadsheet application shows them."""
import datetime
import re
from decimal import Context, Decimal, ROUND_HALF_UP
from functools import lru_cache

from . import sheetfmt as _sf

_TOK = re.compile(r'"([^"]*)"?|\\(.)|_(.)|\*(.)|\[(h+|m+|s+)\]|\[(\$[^\]]*)\]|\[(?:DB|Nat)Num(\d+)[^\]]*\]|\[[^\]]*\]'
                  r"|(General|G/(?:표준|標準|通用格式))|(AM/PM|A/P|上午/下午|午前/午後|오전/오후)|(y+|m+|d+|h+|s+|a{3,4}|g+|e+)|([0#?])|(.)", re.I | re.S)
_CODE = re.compile(r"\[(?:h+|m+|s+)\]|AM/PM|A/P|上午/下午|午前/午後|오전/오후|[ymdhsge]|a{3,4}", re.I)
_BARE = re.compile(r'"[^"]*"?|\\.|_.|\*.|\[(?!(?:h+|m+|s+)\])[^\]]*\]', re.I | re.S)
_LANG = {0x04: "zh", 0x07: "de", 0x09: "en", 0x0A: "es", 0x0C: "fr", 0x10: "it", 0x11: "ja", 0x12: "ko", 0x13: "nl", 0x16: "pt"}
_MONTHS = {
    "en": "January February March April May June July August September October November December",
    "de": "Januar Februar März April Mai Juni Juli August September Oktober November Dezember",
    "fr": "janvier février mars avril mai juin juillet août septembre octobre novembre décembre",
    "es": "enero febrero marzo abril mayo junio julio agosto septiembre octubre noviembre diciembre",
    "it": "gennaio febbraio marzo aprile maggio giugno luglio agosto settembre ottobre novembre dicembre",
    "nl": "januari februari maart april mei juni juli augustus september oktober november december",
    "pt": "janeiro fevereiro março abril maio junho julho agosto setembro outubro novembro dezembro"}
_MON = {"fr": "janv. févr. mars avr. mai juin juil. août sept. oct. nov. déc.", "nl": "jan feb mrt apr mei jun jul aug sep okt nov dec"}
_DAYS = {
    "en": "Monday Tuesday Wednesday Thursday Friday Saturday Sunday", "de": "Montag Dienstag Mittwoch Donnerstag Freitag Samstag Sonntag",
    "fr": "lundi mardi mercredi jeudi vendredi samedi dimanche", "es": "lunes martes miércoles jueves viernes sábado domingo",
    "it": "lunedì martedì mercoledì giovedì venerdì sabato domenica", "nl": "maandag dinsdag woensdag donderdag vrijdag zaterdag zondag",
    "pt": "segunda-feira terça-feira quarta-feira quinta-feira sexta-feira sábado domingo"}
_DAY = {"de": 2, "nl": 2}
_NOON = {"ko": ("오전", "오후"), "ja": ("午前", "午後"), "zh": ("上午", "下午"), "en": ("AM", "PM")}
_ERAS = ((datetime.date(2019, 5, 1), "R", "令和"), (datetime.date(1989, 1, 8), "H", "平成"), (datetime.date(1926, 12, 25), "S", "昭和"),
         (datetime.date(1912, 7, 30), "T", "大正"), (datetime.date(1868, 1, 25), "M", "明治"))
_LONG = {"ko": 'yyyy"년" m"월" d"일" aaaa', "ja": 'yyyy"年"m"月"d"日"', "zh": 'yyyy"年"m"月"d"日"', "en": "dddd, mmmm d, yyyy"}
_CLOCK = {"ko": "[$-412]AM/PM h:mm:ss", "ja": "h:mm:ss", "zh": "h:mm:ss", "en": "h:mm:ss AM/PM"}
_CJK = {("ko", 4): ("영일이삼사오육칠팔구", "십백천", "만억조", True), ("ko", 1): ("〇一二三四五六七八九", "十百千", "萬億兆", True),
        ("zh", 1): ("〇一二三四五六七八九", "十百千", "万亿兆", True), ("zh", 2): ("零壹贰叁肆伍陆柒捌玖", "拾佰仟", "万亿兆", True),
        ("tw", 1): ("〇一二三四五六七八九", "十百千", "萬億兆", True), ("tw", 2): ("零壹貳參肆伍陸柒捌玖", "拾佰仟", "萬億兆", True),
        ("ja", 1): ("〇一二三四五六七八九", "十百千", "万億兆", False)}
_MINUS = "-\u2212(△▲▼"
_WIDE = Context(prec=400)


def general(x):
    if abs(x) < 1e15 and x == int(x):
        return str(int(x))
    t = "%.10g" % x
    if "e-" in t:
        p = "{:f}".format(Decimal(t))
        t = p if len(p) <= 11 + (x < 0) else t
    return t.replace("e", "E")


def _numeral(t, key):
    digit, unit, group, one = _CJK[key]

    def whole(m):
        s = m.group(0).replace(",", "")
        n, out, zero = int(s), "", False
        if not n:
            return digit[0]
        s = s.lstrip("0")
        if len(s) > 16:
            return s
        for i, ch in enumerate(s):
            p = len(s) - 1 - i
            if ch == "0":
                zero = True
            else:
                if zero and out and key[0] in ("zh", "tw"):
                    out += digit[0]
                zero = False
                out += ("" if ch == "1" and p % 4 in (1, 2) and not one else digit[int(ch)]) + (unit[p % 4 - 1] if p % 4 else "")
            if p and p % 4 == 0 and int(s[max(0, i - 3):i + 1]):
                out, zero = out + group[p // 4 - 1], False
        return out
    head, dot, tail = t.partition(".")
    return re.sub(r"\d[\d,]*", whole, head) + dot + re.sub(r"\d", lambda m: digit[int(m.group(0))], tail)


def _language(tag):
    tag = tag.partition("-")[2].split(",")[0]
    low = tag.lower()
    if low in ("f800", "x-sysdate") or low in ("f400", "x-systime"):
        return None, "date" if "8" in low or "date" in low else "time"
    if re.fullmatch(r"[0-9a-f]+", low) and low not in ("de", "da"):
        n = int(low[-4:], 16)
        return "tw" if n in (0x404, 0xC04, 0x1404, 0x7C04) else _LANG.get(n & 0x3FF), None
    return "tw" if low in ("zh-tw", "zh-hk", "zh-mo") else low[:2] if low[:2] in _LANG.values() else None, None


class Section:
    def __init__(self, code):
        self.code, self.toks, self.lang, self.system, self.numerals = code, [], None, None, 0
        bare = _BARE.sub("", code)
        date = bool(_CODE.search(bare)) and not re.search(r"General|G/", bare, re.I) and not re.search(r"[0#?]", re.sub(r"(s\]?)\.0+", r"\1", bare, flags=re.I))
        for m in _TOK.finditer(code):
            quoted, esc, pad, fill, elapsed, tag, num, gen, noon, letters, ph, other = m.groups()
            if quoted is not None or esc is not None:
                self.toks.append(("l", esc if quoted is None else quoted))
            elif pad is not None:
                self.toks.append(("_", ""))
            elif elapsed and date:
                self.toks.append(("t", elapsed.lower()))
            elif tag is not None:
                self.toks.append(("l", tag[1:].partition("-")[0]))
                self.lang, self.system = _language(tag) if "-" in tag else (self.lang, self.system)
            elif num:
                self.numerals = int(num) if m.group(0)[1] in "dD" else 0
            elif gen or other == "@":
                self.toks.append(("g", ""))
            elif noon and date:
                self.toks.append(("n", noon))
            elif letters and date:
                self.toks.append(("c", letters.lower()))
            elif letters and letters in "eE" and code[m.end():m.end() + 1] in ("+", "-") and any(k == "p" for k, _ in self.toks):
                self.toks.append(("e", code[m.end()]))
            elif letters or noon:
                self.toks.append(("l", letters or noon))
            elif ph:
                self.toks.append(("p", ph))
            elif other is not None and not (other in "+-" and self.toks and self.toks[-1] == ("e", other)):
                self.toks.append((other if other in ".,%" else "l", other))
        kinds = {k for k, _ in self.toks}
        self.kind = "date" if date else "general" if "g" in kinds else "number" if "p" in kinds else "text"
        if self.kind == "text" and re.search(r"[^\W\d_]", _BARE.sub("", code)):
            self.kind, self.toks = "general", [("g", "")]
        first = next((i for i, (k, _) in enumerate(self.toks) if k in "pg"), 0)
        self.signed = any(k == "l" and t[:1] and t[:1] in _MINUS for k, t in self.toks[:first])
        if self.kind == "number":
            self._figures()

    def _figures(self):
        toks = self.toks
        exp = next((i for i, (k, _) in enumerate(toks) if k == "e"), None)
        self.power, self.after = None, []
        if exp is not None:
            n = next((i for i in range(exp + 1, len(toks)) if toks[i][0] != "p"), len(toks))
            self.power, self.after = (toks[exp][1], n - exp - 1), toks[n:]
            toks = self.toks = toks[:exp]
        elif "/" in "".join(t for k, t in toks if k == "l" and t == "/"):
            lit = re.sub(r'"[^"]*"|\\[^ ]|\[[^\]]*\]', lambda m: "\x00" * len(m.group(0)), self.code)
            self.frac = _sf._FRAC.search(lit)
            if self.frac:
                self.kind = "fraction"
                return
        ph = [i for i, (k, _) in enumerate(toks) if k == "p"]
        dot = next((i for i, (k, _) in enumerate(toks) if k == "."), None)
        self.dot = dot if dot is not None and dot < ph[-1] else None
        self.ints = [i for i in ph if self.dot is None or i < self.dot]
        self.decs = [i for i in ph if self.dot is not None and i > self.dot]
        end = self.ints[-1] if self.ints else -1
        self.comma = any(toks[i][0] == "," for i in range(self.ints[0], end)) if self.ints else False
        k, i = 0, ph[-1] + 1
        while i < len(toks) and toks[i][0] == ",":
            k, i = k + 1, i + 1
        if self.dot is not None and self.ints:
            k += sum(1 for i in range(end + 1, self.dot) if toks[i][0] == ",")
        self.shift = (2 if any(t == "%" for t, _ in toks + self.after) else 0) - 3 * k
        first0 = next((n for n, i in enumerate(self.ints) if toks[i][1] == "0"), len(self.ints))
        self.least = len(self.ints) - first0

    def number(self, a):
        a = a.scaleb(self.shift, context=_WIDE)
        unit, power = Decimal(1).scaleb(-len(self.decs)), ""
        if self.power:
            n = max(1, len(self.ints))
            e = a.adjusted() // n * n if a else 0
            q = a.scaleb(-e).quantize(unit, rounding=ROUND_HALF_UP, context=_WIDE)
            if q >= Decimal(10) ** n:
                e += n
                q = a.scaleb(-e).quantize(unit, rounding=ROUND_HALF_UP, context=_WIDE)
            sign, wide = self.power
            power = "E" + ("-" if e < 0 else "+" if sign == "+" else "") + str(abs(e)).rjust(wide, "0") + _joined(self.after)
        else:
            q = a.quantize(unit, rounding=ROUND_HALF_UP, context=_WIDE)
        whole, _, part = "{:f}".format(q).partition(".")
        whole = whole.lstrip("0").rjust(max(self.least, 1 if self.power and not q else 0), "0")
        put, keep = {}, len(self.decs)
        while keep and self.toks[self.decs[keep - 1]][1] in "#?" and part[keep - 1] == "0":
            keep -= 1
        for n, i in enumerate(self.decs[:keep]):
            put[i] = part[n]
        lead = ""
        for p, ch in enumerate(reversed(whole)):
            ch += "," if self.comma and p and p % 3 == 0 else ""
            i = self.ints[-1 - min(p, len(self.ints) - 1)] if self.ints else None
            if i is None:
                lead = ch + lead
            else:
                put[i] = ch + put.get(i, "")
        out, seen = [], False
        for i, (k, t) in enumerate(self.toks):
            if k == "p":
                out.append(put.get(i, ""))
                seen = True
            elif k == ".":
                if i == self.dot:
                    out.append(lead + ("." if keep else ""))
                    seen = True
                elif self.dot is not None and i > self.dot and keep:
                    out.append(".")
            elif k == "_":
                out.append(" " if seen else "")
            elif k in "l%":
                out.append(t)
        return "".join(out) + power, bool(q)

    def date(self, x, date1904, lang):
        toks, own, lang, digits = self.toks, self.lang, self.lang or lang, 0
        for i, (k, t) in enumerate(toks[:-1]):
            if t[:1] == "s" and k in "ct" and toks[i + 1][0] == ".":
                digits = next((j for j in range(i + 2, len(toks)) if toks[j][0] != "p"), len(toks)) - i - 2
        elapsed = next((t for k, t in toks if k == "t"), None)
        if x < 0 and not elapsed or not date1904 and x >= 2958466:
            return general(x)
        unit = 10 ** min(digits, 6)
        day = int(abs(x)) if not elapsed else 0
        sec = (abs(x) - day) * 86400
        if sec > 86399.9995 and not elapsed:
            day, sec = day + 1, 0.0
        n = int(sec * unit + 0.5 + 1e-6)
        if not elapsed:
            n = min(n, 86400 * unit - 1)
        s, frac = divmod(n, unit)
        if elapsed:
            lead = elapsed[0]
            clock = {"h": s // 3600, "m": s // 60 if lead == "m" else s // 60 % 60, "s": s if lead == "s" else s % 60}
        else:
            clock = {"h": s // 3600, "m": s // 60 % 60, "s": s % 60}
        y, mo, d, wd = _day(day, date1904)
        noon = any(k == "n" for k, _ in toks)
        out, codes = [], [(i, t) for i, (k, t) in enumerate(toks) if k in "ct"]
        order = {i: n for n, (i, _) in enumerate(codes)}
        num = _CJK.get((lang, self.numerals)) if self.numerals else None
        i = 0
        while i < len(toks):
            k, t = toks[i]
            if k == "t":
                out.append(str(clock[t[0]]).rjust(len(t), "0"))
            elif k == "c":
                c, w = t[0], len(t)
                if c == "m" and w <= 2:
                    j = order[i]
                    if j and codes[j - 1][1][0] == "h" or j + 1 < len(codes) and codes[j + 1][1][0] == "s":
                        c = "M"
                if c == "y":
                    v = str(y).rjust(4, "0") if w > 2 else "%02d" % (y % 100)
                    out.append("".join(num[0][int(q)] for q in v) if num else v)
                elif c == "m":
                    v = _month(mo, w, own) if w > 2 else "%0*d" % (w, mo)
                    out.append(_small(v, (lang, self.numerals)) if num else v)
                elif c == "d" and w < 3:
                    v = "%0*d" % (w, d)
                    out.append(_small(v, (lang, self.numerals)) if num else v)
                elif c in "da":
                    out.append(_weekday(wd, w, lang if c == "a" else own))
                elif c in "ge":
                    out.append(_era(c, w, y, mo, max(d, 1), lang))
                elif c == "h":
                    v = clock["h"]
                    out.append("%0*d" % (min(w, 2), v % 12 or 12 if noon else v))
                else:
                    out.append("%0*d" % (min(w, 2), clock[c.lower()]))
            elif k == "n":
                a, b = (t[0], t[2]) if len(t) == 3 else _NOON.get({"上": "zh", "午": "ja", "오": "ko"}.get(t[0]) or ("zh" if own == "tw" else own)) or _NOON["en"]
                out.append(b if clock["h"] % 24 >= 12 else a)
            elif k == "." and digits and i and toks[i - 1][1][:1] == "s" and toks[i - 1][0] in "ct":
                out.append("." + str(frac).rjust(min(digits, 6), "0"))
                i += digits
            elif k == "_":
                out.append(" " if out else "")
            elif k in "l.,%p":
                out.append(t)
            i += 1
        return ("-" if x < 0 and n else "") + "".join(out)

    def show(self, x, date1904, lang, sign):
        if self.system and lang != "tw":
            code = (_LONG if self.system == "date" else _CLOCK).get(lang or "en")
            if code:
                return section(code).date(x, date1904, lang)
        if self.kind == "date":
            return self.date(x, date1904, lang)
        if self.kind == "text":
            return _joined(self.toks)
        a, shown = abs(x), True
        if self.kind == "general":
            pct = any(k == "%" for k, _ in self.toks)
            v = general(float(_sf.exact(a) * 100) if pct else a)
            t = "".join(v if k == "g" else t if k in "l%.," else " " if k == "_" else "" for k, t in self.toks)
        elif self.kind == "fraction":
            t = _sf._fraction(a, self.code, self.frac)
            shown = any(c in t for c in "123456789")
        else:
            t, shown = self.number(_sf.exact(a))
        if self.numerals:
            key = (self.lang or lang, self.numerals)
            t = _numeral(t, key) if key in _CJK else t
        return ("-" if sign and x < 0 and shown else "") + t


def _joined(toks):
    return "".join(t if k in "lgcnt.,%" else " " if k == "_" else "" for k, t in toks)


def _small(v, key):
    if not v.isdigit():
        return v
    t = _numeral(str(int(v)), key)
    return t[1:] if len(t) > 1 and 10 <= int(v) < 20 and t[0] == _CJK[key][0][1] else t


def _day(n, date1904):
    if date1904:
        d = datetime.date(1904, 1, 1) + datetime.timedelta(days=n)
    elif n in (0, 60):
        return (1900, 1, 0, 5) if n == 0 else (1900, 2, 29, 2)
    else:
        d = datetime.date(1899, 12, 31 if n < 60 else 30) + datetime.timedelta(days=n)
    return d.year, d.month, d.day, (d.weekday() - (1 if n < 60 and not date1904 else 0)) % 7


def _month(m, w, lang):
    if lang in ("ko", "ja", "zh", "tw"):
        return ("%d월" if lang == "ko" else "%d月") % m if w != 4 or lang in ("ko", "ja") else _small(str(m), ("zh", 1)) + "月"
    name = _MONTHS.get(lang, _MONTHS["en"]).split()[m - 1]
    return name[0] if w == 5 else name if w >= 4 else _MON[lang].split()[m - 1] if lang in _MON else name[:3]


def _weekday(d, w, lang):
    key = "zh" if lang == "tw" else lang
    if key in _sf._WD:
        s, full = _sf._WD[key]
        return full.format(s[d]) if w >= 4 else ("周" + s[d] if lang == "zh" else s[d])
    name = _DAYS.get(lang, _DAYS["en"]).split()[d]
    return name if w >= 4 else name[:_DAY.get(lang, 3)] + ("." if lang == "fr" else "")


def _era(c, w, y, m, d, lang):
    if lang == "ja":
        era = next((e for e in _ERAS if datetime.date(y, m, d) >= e[0]), None)
        if era:
            return "%0*d" % (min(w, 2), y - era[0].year + 1) if c == "e" else era[1] if w == 1 else era[2][:1] if w == 2 else era[2]
    if lang == "tw" and y > 1911:
        return str(y - 1911) if c == "e" else "" if w == 1 else "民國" if w == 2 else "中華民國"
    return str(y) if c == "e" else ""


@lru_cache(4096)
def section(code):
    return Section(code)


@lru_cache(4096)
def sections(f):
    from .xlsx import _fmt_sections
    out = []
    for s in _fmt_sections(f)[:4]:
        c = _sf._COND.search(s)
        out.append(((c.group(1), float(c.group(2))) if c else None, section(_sf._COND.sub("", s))))
    if len(out) == 4 or len(out) > 1 and "@" in _BARE.sub("", out[-1][1].code):
        out.pop()
    elif len(out) == 1 and "@" in _BARE.sub("", out[0][1].code):
        out = [(None, section("General"))]
    return tuple(out)


@lru_cache(4096)
def around(f):
    from .xlsx import _fmt_sections
    if not f or f == "@" or "@" not in f:
        return None
    t = section(_fmt_sections(f)[:4][-1]).toks
    if sum(1 for k, _ in t if k == "g") != 1:
        return None
    i = next(i for i, (k, _) in enumerate(t) if k == "g")
    a, b = ("".join(x for k, x in part if k == "l") for part in (t[:i], t[i + 1:]))
    return (a, b) if a.strip() or b.strip() else None


_TEST = {"<": lambda a, b: a < b, ">": lambda a, b: a > b, "<=": lambda a, b: a <= b, ">=": lambda a, b: a >= b, "=": lambda a, b: a == b, "<>": lambda a, b: a != b}


def show(x, f, date1904=False):
    if not f or f in ("General", "GENERAL", "@"):
        return general(x)
    secs, lang = sections(f), _sf.LANG[0]
    if any(c for c, _ in secs):
        for i, (c, s) in enumerate(secs):
            if _TEST[c[0]](x, c[1]) if c else i == 2 or i == len(secs) - 1 or i == 0 and x > 0 or i == 1 and x < 0:
                return s.show(x, date1904, lang, not s.signed).strip()
        return general(x)
    i = 2 if x == 0 and len(secs) > 2 else 1 if x < 0 and len(secs) > 1 else 0
    return secs[i][1].show(x, date1904, lang, i == 0).strip()


def is_date(f):
    return bool(f) and f != "General" and sections(f)[0][1].kind == "date"


_IDS = {5: '"$"#,##0_);\\("$"#,##0\\)', 6: '"$"#,##0_);[Red]\\("$"#,##0\\)', 7: '"$"#,##0.00_);\\("$"#,##0.00\\)', 8: '"$"#,##0.00_);[Red]\\("$"#,##0.00\\)',
        41: '_(* #,##0_);_(* \\(#,##0\\);_(* "-"_);_(@_)', 42: '_("$"* #,##0_);_("$"* \\(#,##0\\);_("$"* "-"_);_(@_)',
        43: '_(* #,##0.00_);_(* \\(#,##0.00\\);_(* "-"??_);_(@_)', 44: '_("$"* #,##0.00_);_("$"* \\(#,##0.00\\);_("$"* "-"??_);_(@_)'}
_YMD, _YM, _MD = 'yyyy"年"m"月"d"日"', 'yyyy"年"m"月"', 'm"月"d"日"'
_HM, _HMS = 'h"时"mm"分"', 'h"时"mm"分"ss"秒"'
_JHM, _JHMS, _ERA, _ERAL = 'h"時"mm"分"', 'h"時"mm"分"ss"秒"', "[$-411]ge.m.d", '[$-411]ggge"年"m"月"d"日"'
_TWD, _TWL = "[$-404]e/m/d", '[$-404]e"年"m"月"d"日"'
_THM, _THMS = '上午/下午hh"時"mm"分"', '上午/下午hh"時"mm"分"ss"秒"'
_HANJA = 'yyyy"年" mm"月" dd"日"'
_LOCAL = {
    "ko": (_HANJA, "mm-dd", "mm-dd", "mm-dd-yy", 'yyyy"년" mm"월" dd"일"', 'h"시" mm"분"', 'h"시" mm"분" ss"초"', "yyyy/mm/dd", "yyyy-mm-dd", _HANJA,
           _HANJA, "mm-dd", "yyyy-mm-dd", "yyyy-mm-dd", "mm-dd", "yyyy-mm-dd", "yyyy-mm-dd", _HANJA, "mm-dd"),
    "ja": (_ERA, _ERAL, _ERAL, "m/d/yy", _YMD, _JHM, _JHMS, _YM, _MD, _ERA, _ERA, _ERAL, _YM, _MD, _ERAL, _YM, _MD, _ERA, _ERAL),
    "zh": (_YM, _MD, _MD, "m-d-yy", _YMD, _HM, _HMS, "上午/下午" + _HM, "上午/下午" + _HMS, _YM, _YM, _MD, _YM, _MD, _MD, "上午/下午" + _HM, "上午/下午" + _HMS, _YM, _MD),
    "tw": (_TWD, _TWL, _TWL, "m/d/yy", _YMD, 'hh"時"mm"分"', 'hh"時"mm"分"ss"秒"', _THM, _THMS, _TWD, _TWD, _TWL, _THM, _THMS, _TWL, _THM, _THMS, _TWD, _TWL),
    None: ("yyyy-mm-dd",) * 5 + ("h:mm:ss",) * 4 + ("yyyy-mm-dd",) * 10}
_CHARSET = {128: "ja", 129: "ko", 134: "zh", 136: "tw"}


def of_id(n, lang):
    if n in _IDS:
        return _IDS[n]
    k = n - 27 if 27 <= n <= 36 else n - 40 if 50 <= n <= 58 else None
    return None if k is None else _LOCAL.get(lang, _LOCAL[None])[k]


def edition(codes, charsets, script):
    for c in codes:
        for m in re.finditer(r"\[\$[^\]\-]*-([^\]]+)\]", c):
            lang = _language("$-" + m.group(1))[0]
            if lang in _LOCAL:
                return lang
    return next((_CHARSET[c] for c in charsets[:1] if c in _CHARSET), script)
