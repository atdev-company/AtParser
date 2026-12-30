"""Puts the values of a chart into its figure."""
import html
import os
import re

from . import core, saying

_ON = set(os.environ.get("ATPARSER_CHART_VALUES", "unit,rows").split(","))
LEAST = 3
WORDS = 8
LETTERS = 150

_KIND = re.compile(r"infographic|(?!flow_|navigation_)(?:\w+_)?chart", re.I)
_HEAD = re.compile(r"<tr\b[^>]*>.*?</tr\s*>", re.I | re.S)
_CELLS = re.compile(r"(<t[hd]\b[^>]*>)(.*?)(</t[hd]\s*>)", re.I | re.S)
_IN_BRACKETS = re.compile(r"(.*\S)\s*([(（\[]\s*[^()（）\[\]]{1,16}?\s*[)）\]])", re.S)
_NO_UNIT = re.compile(r"\W*(?:19|20)\d\d\W*|.*=.*", re.S)

_SIGN = r"[△▲▼▽↑↓+\-−±~≈<>≤≥]"
_AMOUNT = r"\d[\d,]*(?:\.\d+)?"
_WORD = (r"(?:%|‰|°[CF]?|℃|pts?|points?|k?W|[kMGT]Wh|[kMGT]B|[kMG]?Hz|dB|[kcmn]?m[²³23]?|[^\W\d_]{1,3}[²³]?/[^\W\d_]{1,3}[²³]?|mph|[km]?g|t|tons?|tonnes?|[mck]?[lL]|lit(?:er|re)s?|ha|s(?:ec)?|min(?:utes?|s)?|"
         r"h(?:ours?|rs?)?|days?|weeks?|months?|years?|yrs?|bn|billion|million|thousand|[만억조천]\s?[가-힣]{1,3}|만|억|조|명|개|건|회|원|대|곳|장|점|톤|분|초|시간|개월|년|세|배|권|가구|세대|리터)")
_LONG, _SHORT = r"(?:일|시간|분|days?|h(?:ours?|rs?)?|min(?:utes?|s)?)", r"(?:시간|분|초|h(?:ours?|rs?)?|min(?:utes?|s)?|s(?:ec)?)"
_IN_PARTS = rf"(?:{_AMOUNT}\s?[조억만천兆億亿万千]+\s(?=\d))*(?:\d+\s?{_LONG}\s(?=\d+\s?{_SHORT}))*"
_NUMBER = rf"(?:{_SIGN}\s?)?(?:US\$|[$€£¥₩￥])?\s?{_IN_PARTS}{_AMOUNT}(?:\s?~\s?{_AMOUNT})?(?:[^\s\d.,:/()<>-][^\s\d:/()]{{0,5}})?(?:\s{_WORD}(?=[\s(]|$))?"
_VALUE = rf"{_NUMBER}(?:\s?\(\s?{_SIGN}?\s?{_AMOUNT}\s?%?p?\s?\)|\s?{_SIGN}\s?{_AMOUNT}\s?%p?)?"
_LAST = re.compile(rf"(.*?[^\s:：·….|=–—-])(?:\s*[:：|=]\s*|\s*(?:\.{{2,}}|…+|·{{2,}})\s*|\s[-–—]\s|\s+)({_VALUE})")
_FIRST = re.compile(rf"({_VALUE})(?:\s*[:：|=]\s*|\s[-–—]\s|\s+)(.*\S)")
_MARK = re.compile(r"\s*([-*+•·▪■◦●○]\s+)?(.*\S)\s*")
_YEAR = re.compile(r"(?:19|20)\d\d\s?년?")
_DATE = re.compile(r"\d{1,2}\s?[월日일時시]")
_NO_VALUE = re.compile(r"\d{1,2}\s?월\s*\d{1,2}|\d[:/]\d|\d-\d{3,}|\b(?:tel|fax)\b|@|www\.|https?:", re.I)
_AMOUNT_LAST = re.compile(r"\d[.,]\d\S*(?:\s\S+)?$|\d\s\S{1,8}$")
_SAID = re.compile(r"(<picture_description\b[^>]*>)(.*?)(</picture_description\s*>)", re.I | re.S)
_DATA = re.compile(r"\s*(?:<table\b|\|)", re.I)
_JOINT = re.compile(r"</picture_text\s*>\s*<picture_text>", re.I)
_NUMBERS = re.compile(rf"{_AMOUNT}(?:\s?[-~–]\s?{_AMOUNT})?")


def _plain(cell):
    return " ".join(html.unescape(core._TAG.sub(" ", cell)).split())


def _unit_once(table):
    row = _HEAD.search(table)
    cells = _CELLS.findall(row[0])[1:] if row and "span" not in row[0].lower() else []
    names = [_IN_BRACKETS.fullmatch(_plain(c)) for _, c, _ in cells]
    if (len(names) < 2 or not all(names) or len({"".join(m[2].split())[1:-1] for m in names}) > 1
            or len({core.norm(m[1]) for m in names}) < len(names) or _NO_UNIT.fullmatch(names[0][2])):
        return table, ""
    left = iter([None, *names])

    def bare(cell):
        name = next(left)
        return cell[0] if name is None else cell[1] + html.escape(name[1], quote=False) + cell[3]
    return table[:row.start()] + _CELLS.sub(bare, row[0]) + table[row.end():], names[0][2]


def units(figure):
    if "unit" not in _ON or "<table" not in figure.lower():
        return figure
    printed = "".join(core._TAG.sub("\n", "\n".join(c[0] for c in core._CHILD.finditer(figure) if c[1].lower() in ("picture_text", "figcaption"))).split(" "))

    def child(c):
        if c[1].lower() != "table":
            return c[0]
        table, unit = _unit_once(c[0])
        said = not unit or re.search(rf"[(（\[:：]{re.escape(''.join(unit.split())[1:-1])}(?:[)）\]]|$)", printed, re.M)
        return table if said else f"<picture_text>{unit}</picture_text>\n{table}"
    return core._CHILD.sub(child, figure)


def _pair(line, first):
    m = None if len(line) > LETTERS or _NO_VALUE.search(line) else (_FIRST if first else _LAST).fullmatch(line)
    if not m:
        return None
    name, number = (m[2], m[1].strip()) if first else (m[1], m[2].strip())
    if not first and re.match(_SIGN, number) and _AMOUNT_LAST.search(name):
        return None
    named = any(c.isalpha() for c in name) and len(_NUMBERS.findall(name)) <= 1 or _YEAR.fullmatch(name)
    return (name, number) if named and len(name.split()) <= WORDS and not _DATE.fullmatch(number) else None


def _rows(pairs):
    names, numbers = {core.norm(n) for n, _ in pairs}, [v for _, v in pairs]
    counts = [int(v) for v in numbers if v.isdigit()]
    steps = {b - a for a, b in zip(counts, counts[1:])}
    counted = len(counts) == len(numbers) and (steps <= {0, 1} or steps <= {0, -1})
    return len(pairs) >= LEAST and len(names) == len(pairs) and len(set(numbers)) > 1 and not counted and 2 * sum(bool(_YEAR.fullmatch(v)) for v in numbers) < len(numbers)


def _found(lines):
    marked = [_MARK.fullmatch(v) for v in lines]
    found, a = [], 0
    while a < len(lines):
        mark = (marked[a][1] or "").strip()
        b = next((k for k in range(a, len(lines)) if (marked[k][1] or "").strip() != mark), len(lines))
        for first in (False, True):
            pairs = [_pair(m[2], first) for m in marked[a:b]]
            if mark:
                if all(pairs) and _rows(pairs):
                    found.append((a, b, pairs))
                    break
                continue
            k, runs = 0, []
            while k < len(pairs):
                e = next((i for i in range(k, len(pairs)) if not pairs[i]), len(pairs))
                s, t = k, e
                while t > s and _YEAR.fullmatch(pairs[s][1]):
                    s += 1
                while t > s and _YEAR.fullmatch(pairs[t - 1][1]):
                    t -= 1
                if _rows(pairs[s:t]):
                    runs.append((a + s, a + t, pairs[s:t]))
                k = e + 1
            if runs:
                found += runs
                break
        a = b
    return found


def rows(figure):
    typ = core._TYPE.search(figure[:figure.find(">")])
    if "rows" not in _ON or not typ or not _KIND.fullmatch(typ[1]) or "<table" in figure.lower():
        return figure

    def child(c):
        if c[1].lower() != "picture_text":
            return c[0]
        lines = [v for v in core._TAG.sub("", c[0]).splitlines() if v.strip()]
        out, last = [], 0
        for a, b, pairs in _found(lines):
            row = lambda x: "<tr>" + "".join(f"<td>{v}</td>" for v in x) + "</tr>"
            out += [_text(lines[last:a]), "<table>" + row(("", "")) + "".join(map(row, pairs)) + "</table>"]
            last = b
        return "\n".join(v for v in [*out, _text(lines[last:])] if v) if out else c[0]
    return core._CHILD.sub(child, figure)


def inside(parts):
    children, loose, said = [], [], []

    def write(*more):
        children.extend([_text(loose), *more])
        loose.clear()
    for b in (v for b in parts for v in (re.split(r"(<figure\b.*?</figure\s*>)", b, flags=re.S | re.I) if core.kind(b) == "figure" else [b]) if v.strip()):
        if core.kind(b) == "figure":
            for m in core._FIG.finditer(b):
                said += [text for c in core._CHILD.finditer(m[2]) if c[1].lower() == "picture_description" and (text := " ".join(core._TAG.sub(" ", c[0]).split()))]
                write(core._CHILD.sub(lambda c: "" if c[1].lower() == "picture_description" else c[0], m[2]).strip())
        elif core.kind(b) == "table":
            write(b.strip())
        else:
            text = core._TAG.sub("", re.sub(r"</tr\s*>|<br\s*/?>", "\n", re.sub(r"</t[dh]\s*>", " ", b, flags=re.I), flags=re.I))
            loose += [re.sub(r"^\s*(?:#{1,6}|[-*+])\s+", "", v).strip() for v in text.splitlines() if v.strip()]
    write("<picture_description>" + " ".join(dict.fromkeys(said)) + "</picture_description>" if said else "")
    return _JOINT.sub("\n", "\n".join(filter(None, children)))


def _text(lines):
    return "<picture_text>" + "\n".join(lines) + "</picture_text>" if lines else ""


def one_sentence(figure):
    def child(c):
        said = _SAID.fullmatch(c[0]) if c[1].lower() == "picture_description" else None
        kept = saying.sentences(said[2]) if said else []
        return said[1] + kept[0] + said[3] if len(kept) > 1 else c[0]
    return core._CHILD.sub(child, figure)


def finish(page):
    return core._FIG.sub(lambda m: one_sentence(m[0]) if 'data-kind="chart"' in m[1] and _DATA.match(page, m.end()) else rows(units(m[0])), page)
