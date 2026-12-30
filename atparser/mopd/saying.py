"""Asks what a picture shows."""
import hashlib
import html
import os
import re

from .. import figvlm
from . import core, links, render

ON = os.environ.get("ATPARSER_PIC_SAY", "1")
DETAIL = os.environ.get("ATPARSER_PIC_SAY_DETAIL", "0")
DATA = os.environ.get("ATPARSER_PIC_SAY_DATA", "1")
ARROWS = os.environ.get("ATPARSER_PIC_ARROWS", "1")
QUESTION = ("Answer in English. Describe only what is clearly visible in this image, in two or three short sentences. Start with the kind of image. "
            "Quote printed words exactly as they are. Do not explain, translate or guess.")
QUESTION_DETAIL = "Answer in English. Describe this image in detail. Write one short paragraph without lists."
MORE, LONGEST = 2, 450
COVERED = .2
_WHERE = re.compile(r"\b(?:left(?:most)?|right(?:most)?|top(?:most)?|bottom|upper|lower|middle|center(?:ed)?|centre|corner|above|below|between|behind|front|"
                    r"north|south|east|west|horizontal(?:ly)?|vertical(?:ly)?)\b", re.I)
SIDE, LEAST = 1200, 28
EVEN = 24
LETTERS = 300

_END = re.compile(r"(?<=[.!?])(?=\s)|(?<=[.!?][\"'”’)\]])(?=\s)|(?<=[。！？])(?![\"'”’」』）)\]])|(?<=[。！？][”’」』）)\]])")
_SHORT = re.compile(r"\b(?:Mr|Mrs|Ms|Dr|St|No|vs|etc|e\.g|i\.e|approx|Fig|Inc|Ltd|Co|Jr|Sr|[A-Z])\.$|^\d{1,3}\.$")
_STOP = re.compile(r"[.!?。！？][\"'”’」』）)\]]*$")
_LISTED = re.compile(r"\s*(?:[-*+•]\s|\d{1,2}[.)]\s|#{1,6}\s|\||```)")
_QUOTED = re.compile(r"\"([^\"]+)\"|“([^”]+)”|「([^」]+)」|『([^』]+)』|(?<!\w)['‘]([^'’]+)['’](?![A-Za-z0-9])")


def _english(sentence):
    bare = _blank(sentence)
    return len(re.findall(r"[A-Za-z]", bare)) > .5 * len(re.findall(r"[^\W\d_]", bare))


def _blank(sentence, by=" "):
    return _QUOTED.sub(lambda m: by * len(m[0]), sentence)


def _whole(text):
    single = len(re.findall(r"(?<![\w.,!?…)])['‘](?=\S)(?!\d\d(?!\d))", text)) - len(re.findall(r"(?<=\S)['’](?![A-Za-z])", text))
    return (text.count('"') % 2 == 0 and text.count("“") <= text.count("”") and text.count("(") <= text.count(")") and single <= 0
            and (not re.search(r"\d\.$", text) or _english(text)))


def _split(line):
    out, held, parts = [], "", [part.strip() for part in _END.split(line)]
    for part, after in zip(parts, [*parts[1:], ""]):
        held = f"{held} {part}".strip()
        if held and _STOP.search(held) and _whole(held) and not _SHORT.search(held) and not after[:1].islower():
            out.append(held)
            held = ""
    return out, held


def sentences(answer, ended=True):
    out, lines = [], [line for line in core._TAG.sub(" ", answer).splitlines() if line.strip()]
    for line in lines:
        if _LISTED.match(line):
            if out:
                break
            line = re.sub(r"^\s*(?:[-*+•]|#{1,6}|\d{1,2}[.)])\s+", "", line)
        line = re.sub(r":\s+1[.)]\s.*", ":", re.sub(r"\*\*|__|`", "", re.sub(r"(?<![\w*])\*([^*]+)\*(?![\w*])", r"\1", line)))
        said, rest = _split(" ".join(line.split()))
        listed = next((n for n, sentence in enumerate(said) if n and _LISTED.match(sentence)), len(said))
        out += said[:listed]
        if rest and not out:
            rest = _before(rest, len(rest)) if rest.endswith(":") else rest if ended and len(lines) == 1 else ""
            out += [rest[:1].upper() + rest[1:] + "."] if rest else []
        if rest or listed < len(said):
            break
    seen, kept = [], []
    for sentence in out:
        key = core.norm(sentence)
        if any(core._ratio(key, k) >= .9 for k in seen):
            break
        seen.append(key)
        kept.append(sentence)
    return kept


_SAID = re.compile(r"<picture_description\b[^>]*>.*?</picture_description\s*>\n?", re.I | re.S)
_BRACKET = re.compile(r"\s*\(([^()]*)\)")
_NUMBER = re.compile(r"(?![23]D\b)\d+(?:[.,:]\d+)*")
_NAME = re.compile(r"(?<![.!?:]\s)(?<!^)(?<![\w'’.-])(?:[A-Z][a-z][\w'’-]*|(?!QR\b)[A-Z]{2,})")
_FOREIGN = re.compile(r"[^\W\d_a-zA-Z\u00c0-\u024f][^\W\d_a-zA-Z]*")
_WORDS = {w: n for n, w in enumerate("four five six seven eight nine ten eleven twelve thirteen fourteen fifteen sixteen seventeen eighteen nineteen twenty".split(), 4)}
_COUNT = re.compile(rf"\b({'|'.join(_WORDS)}|\d{{1,3}})\s+(?=(?:[a-z-]+\s+){{0,3}}(?:[a-z-]{{2,}}s|(?:wo)?men|people|children)\b)", re.I)
FEW = 3
_LOOP = re.compile(r"(.{1,12}?)\1{4,}")
_AGE = re.compile(r"\b(?:young|middle-aged|elderly|older|old)\s+(?=(?:wo)?m[ae]n\b|lady\b|ladies\b|person\b|people\b|male\b|female\b)", re.I)
_CLAUSE = re.compile(r"[,:;]\s|[,:;]?\s+(?:titled|entitled|labell?ed|named|called|marked|reading|saying|showing|featuring|with|which|that|who|where|including|such as|"
                     r"and(?=\s+(?:(?:an?|the|its|their|\w+ing|has|is|are)\b|[\"“])))(?!\w)", re.I)
_JOINT = re.compile(r"\s+(?:or|for|from|in|on|at|by|to|of|as)\b", re.I)
_CALLED = re.compile(r"[,:;]?\s+(?:titled|entitled|labell?ed|named|called|marked|reading|saying)\b", re.I)
_LAST = re.compile(r"\s+and (?:an?|the|its|their) [\w-]+(?: [\w-]+)?$", re.I)
_LOOSE = re.compile(r"(?:,?\s+(?:each|all|both|one|and|or|of|with|the|an?|its|is|are|has))+$", re.I)
_MEANING = re.compile(r",?\s+(?:that|which|who|about|showing|illustrating|representing|depicting|indicating|describing|presenting|used|designed|providing)\b|,\s+an?\s", re.I)


def _says(start):
    return bool(re.search(r"\b(?:an?|the)\s+\w+.*\w", start, re.I)) and _whole(start) and len(start.split()) > 2


def _cut(sentence, end):
    start = sentence[:end].rstrip(" ,:;")
    return _LOOSE.sub("", _LAST.sub("", start) if _CALLED.match(sentence, end) else start)


def _before(sentence, at):
    ends = [m.start() for m in reversed([*_CLAUSE.finditer(sentence[:at])])] + [m.start() for m in _JOINT.finditer(sentence[:at])]
    return next((start for end in ends if _says(start := _cut(sentence, end))), "")


class Read:
    def __init__(self, text):
        plain, printed = core._TAG.sub(" ", text), core._TAG.sub(" ", _SAID.sub("", text))
        self.flat, self.print = core.norm(plain), core.norm(printed)
        self.words_printed = len(self.print) >= 2
        self.words = {w for w in map(core.norm, plain.split()) if len(w) >= 3 and w.isalpha()}
        self.numbers = {self.digits(m[0]) for m in _NUMBER.finditer(printed)}
        tables = [[core._CELL.findall(row) for row in core._ROW.findall(table)] for table in re.findall(r"<table\b.*?</table>", text, re.I | re.S)]
        self.cells = {core.norm(v) for rows in tables for row in rows for v in ("".join(row), *row)}
        self.sizes = {n - k for n in (*map(len, tables), *(len(row) for rows in tables for row in rows)) for k in (0, 1)}

    @staticmethod
    def digits(number):
        return re.sub(r"(?<=\d)[.,](?=\d{3}(?!\d))", "", number).rstrip(".,:")

    def has(self, words):
        key, parts = core.norm(words), [k for k in map(core.norm, words.split()) if k]
        return key in self.flat or len(parts) > 1 and all(k in self.flat for k in parts) or len(parts) == 1 and any(key.startswith(w) for w in self.words)

    def number(self, text):
        n = self.digits(text)
        return n in self.numbers or len(n) > 2 and core.norm(text) in self.print or n.isdecimal() and int(n) in self.sizes

    def count(self, m, sentence):
        n = int(_WORDS.get(m[1].lower(), m[1]))
        return n <= FEW or n in self.sizes or n == len(_QUOTED.findall(sentence)) or m[1].isdigit() and n > 9 and self.number(m[1])

    def confirms(self, clause):
        if any(self.has(m[m.lastindex]) for m in _QUOTED.finditer(clause)):
            return True
        long = [k for k in map(core.norm, clause.split()) if len(k) >= 4]
        return bool(long) and sum(k in self.flat for k in long) >= .5 * len(long)

    def title(self, words):
        return core.norm(words) not in self.cells and not all(core.norm(part) in self.cells for part in words.split(","))

    def doubt(self, sentence):
        bare = _blank(sentence)
        bad = [m.start() for n, m in enumerate(_QUOTED.finditer(sentence)) if not self.has(m[m.lastindex])
               or re.search(r"\b(?:titled|entitled|called|named)\s*$", sentence[:m.start()], re.I) and (n or not self.title(m[m.lastindex]))]
        counts = {m.start() for m in _COUNT.finditer(bare)}
        bad += [m.start() for m in _NUMBER.finditer(bare) if m.start() not in counts and not self.number(m[0])]
        bad += [m.start() for m in (*_NAME.finditer(bare), *_FOREIGN.finditer(bare)) if not self.has(m[0])] if _english(sentence) else []
        return min(bad, default=None)


def _checked(sentence, read, first):
    if _LOOP.search(core.norm(sentence)):
        return ""
    sentence = _AGE.sub("", _BRACKET.sub(lambda m: m[0] if read.has(m[1]) else "", sentence))
    for m in reversed(list(_COUNT.finditer(_blank(sentence)))):
        if not read.count(m, sentence):
            sentence = sentence[:m.start()] + sentence[m.end():]
    at, english = read.doubt(sentence), _english(sentence)
    if at is not None:
        start = _before(sentence, at) if first and english else ""
        sentence = start + "." if start else ""
    if sentence and read.words_printed and english:
        for m in _MEANING.finditer(_blank(sentence, "x")):
            if not read.confirms(sentence[m.end():]) and _says(start := _cut(sentence, m.start())):
                return start + "."
    return sentence


_NAMES = {names[0]: names[1:] for names in (
    ("stacked bar chart", "누적 막대그래프", "積み上げ棒グラフ", "堆积柱状图"), ("bar chart", "막대그래프", "棒グラフ", "柱状图"), ("bar graph", "막대그래프", "棒グラフ", "柱状图"),
    ("line chart", "꺾은선그래프", "折れ線グラフ", "折线图"), ("line graph", "꺾은선그래프", "折れ線グラフ", "折线图"), ("pie chart", "원그래프", "円グラフ", "饼图"),
    ("donut chart", "도넛 차트", "ドーナツグラフ", "环形图"), ("scatter plot", "산점도", "散布図", "散点图"), ("heatmap", "히트맵", "ヒートマップ", "热力图"),
    ("box plot", "상자그림", "箱ひげ図", "箱线图"), ("flowchart", "흐름도", "フローチャート", "流程图"), ("organizational chart", "조직도", "組織図", "组织结构图"),
    ("hierarchical structure", "조직도", "組織図", "组织结构图"),
    ("mind map", "마인드맵", "マインドマップ", "思维导图"), ("heat map", "히트맵", "ヒートマップ", "热力图"), ("map", "지도", "地図", "地图"), ("floor plan", "평면도", "間取り図", "平面图"),
    ("poster", "포스터", "ポスター", "海报"), ("logo", "로고", "ロゴ", "标志"),
    ("stamp", "도장", "印鑑", "印章"), ("seal", "도장", "印鑑", "印章"), ("QR code", "QR 코드", "QRコード", "二维码"), ("barcode", "바코드", "バーコード", "条形码"))}
_KIND = re.compile(rf"\b({'|'.join(sorted(_NAMES, key=len, reverse=True))})s?(?=[.,;]|\s+(?:\w+(?:ed|ing)|with|of|for|on|in|that|which|and)\b)", re.I)


def _spelled(sentence):
    sentence = re.sub(r"\b([Aa])n (?=[b-df-gj-np-tv-z])", r"\1 ", sentence[:1].upper() + sentence[1:])
    return re.sub(r"\b([Aa]) (?=[aei](?!u))", r"\1n ", sentence)


def script(text):
    letters = re.findall(r"[^\W\d_]", text)
    count = lambda signs: sum(bool(re.match(signs, c)) for c in letters)
    least = max(1, .3 * len(letters))
    return 0 if count("[가-힣]") >= least else 1 if count("[ぁ-ヿ]") and count("[ぁ-ヿ一-鿿]") >= least else 2 if count("[一-鿿]") >= least else None


def _named(sentence, language):
    m = _KIND.search(_blank(sentence)) if language is not None else None
    name = m and next(v for k, v in _NAMES.items() if k.lower() == m[1].lower())[language]
    return f"{sentence[:m.end()]} ({name}){sentence[m.end():]}" if m else sentence


_GUESS = re.compile(r"\b(?:possibly|probably|perhaps|likely|could|might|may|seems?|appears?|suggest\w*|resembl\w+|indicat\w+)\b", re.I)


def _filled(im):
    small = im.copy()
    small.thumbnail((256, 256), render.Image.NEAREST)
    return 1 - max(n for n, _ in small.point(lambda v: v >> 5).getcolors(1 << 16)) / (small.width * small.height) >= COVERED


def _further(detail, ended, read, kept):
    said = lambda sentence: {w for w in re.findall(r"[a-z]{4,}", sentence.lower())}
    known, added = set().union(*map(said, kept)), 0
    for sentence in sentences(detail, ended)[:5]:
        sentence = _checked(sentence, read, False)
        if not sentence or not _english(sentence) or _WHERE.search(_blank(sentence)) or _GUESS.search(_blank(sentence)):
            continue
        words = said(sentence)
        if len(words - known) <= .2 * len(words) or len(" ".join([*kept, sentence])) > LONGEST:
            continue
        kept.append(_spelled(sentence))
        known |= words
        added += 1
        if added == MORE:
            break
    return kept


def description(answer, text, ended=True, detail=None):
    read, kept = Read(text), []
    for sentence in sentences(answer, ended)[:1 if read.words_printed else 2]:
        sentence = _checked(sentence, read, not kept)
        if not sentence or kept and len(kept[0]) + 1 + len(sentence) > LETTERS:
            break
        kept.append(_spelled(sentence))
        if not _english(sentence):
            break
    if detail and kept and not read.words_printed and _english(kept[0]):
        kept = _further(*detail, read, kept)
    return " ".join([_named(kept[0], script(core._TAG.sub(" ", _SAID.sub("", text)))), *kept[1:]]) if kept else ""


_VALUE = re.compile(r"([^\d\s+-]?)\s*([+-]?(?:\d{1,3}(?:,\d{3})+|\d+)(?:\.\d+)?)\s*([^\d\s]{0,6})\Z")
_A_CHART = re.compile(r"(?:The|This) (?:image|picture)(?: is| shows| depicts) an? (?:[\w-]+ ){0,3}(?:chart|graph|plot)\b", re.I)
_TITLED = re.compile(r"\btitled\s+(?:\"([^\"]+)\"|“([^”]+)”)", re.I)
ITEMS, APART = 3, .03


def extremes(tag, answer):
    typ = core._TYPE.search(tag)
    if not _A_CHART.match(answer):
        return ""
    tables = re.findall(r"<table\b.*?</table>", tag, re.I | re.S)
    if not typ or typ[1].lower() != "chart" or len(tables) != 1:
        return ""
    rows = [[" ".join(html.unescape(core._TAG.sub(" ", cell)).split()) for cell in core._CELL.findall(row)] for row in core._ROW.findall(tables[0])]
    if len(rows) <= ITEMS or any(len(row) != 2 or not row[0] for row in rows[1:]) or len(rows[0]) != 2 or _VALUE.match(rows[0][1]):
        return ""
    names, found = [row[0] for row in rows[1:]], [_VALUE.match(row[1]) for row in rows[1:]]
    head = core.norm(rows[0][0])
    if (not all(found) or len({(m[1], m[3]) for m in found}) != 1 or len(set(names)) != len(names)
            or len(head) >= 2 and any(head in core.norm(name) for name in names)):
        return ""
    values = [float(m[2].replace(",", "")) for m in found]
    if any(abs(sum(values) - 2 * v) < 1e-9 for v in values):
        return ""
    ranked = sorted(range(len(values)), key=values.__getitem__)
    gap = APART * max(map(abs, values))
    if values[ranked[-1]] - values[ranked[-2]] <= gap or values[ranked[1]] - values[ranked[0]] <= gap:
        return ""
    high, low = names[ranked[-1]], names[ranked[0]]
    if any(core.norm(m[m.lastindex]) in (core.norm(high), core.norm(low)) for m in _TITLED.finditer(answer)):
        return ""
    return f"{high} has the highest value and {low} the lowest."


_PRINT = re.compile(r"<picture_text>(.*?)</picture_text\s*>", re.I | re.S)


IN_ORDER = "The steps run in the order written above."
_KIND_AND_TITLE = re.compile(r"(?:The|This) (?:image|picture) (?:is|shows|depicts) an? (flow ?chart|flow diagram)(?: \([^)]*\))?(?: titled [\"“]([^\"”]*)[\"”])?\.?", re.I)


def ordered(said, sentence, tag):
    kind = sentence == IN_ORDER and _KIND_AND_TITLE.fullmatch(said)
    printed = core.norm(html.unescape(" ".join(_PRINT.findall(tag))))
    if kind and core.norm(kind[2] or "") in printed:
        return f"The image is a flowchart; {IN_ORDER[0].lower()}{IN_ORDER[1:]}"
    return " ".join(filter(None, (said, sentence)))


def steps(tag, picture):
    typ, words = core._TYPE.search(tag), _PRINT.findall(tag)
    if not typ or typ[1].lower() != "flow_chart" or not words or re.search(r"<table\b", tag, re.I):
        return ""
    lines = list(dict.fromkeys(v for line in "\n".join(words).split("\n") if (v := " ".join(html.unescape(core._TAG.sub(" ", line)).split()))))
    pairs = links.arrows(picture(), lines) if len(lines) > 2 else []
    if not pairs:
        return ""
    chain = [pairs[0][0]] + [b for _, b in pairs]
    if len(lines) - len(chain) <= 1 and lines[-len(chain):] == chain:
        return IN_ORDER
    return html.escape("Order of the steps: " + " \u2192 ".join(chain) + ".", quote=False)


_SILENT = ("signature",)
_BELOW = re.compile(r"(?<=[a-z]>)\n<figcaption\b[^>]*>(?:(?!<figcaption\b).)*</figcaption\s*>\s*</figure\s*>\Z", re.I | re.S)
_ALT = re.compile(r'\bdata-alt="([^"]*)"')


def _figures(pages, fmt):
    alone = fmt in render.RASTERS
    for n, page in enumerate(pages):
        plan = figvlm._plan(page, fmt == "pdf")
        if alone and (len(pages) > 1 or len(plan) != 1 or page.strip() != page[slice(*plan[0][0])]):
            continue
        for span, attrs, inner, _ in plan:
            typ = core._TYPE.search(attrs)
            if typ and typ[1].lower() not in _SILENT and "<" in inner and (alone or figvlm._A_KIND.search(attrs)):
                yield n, span, attrs


def view(im):
    if min(im.size) < LEAST or max(high - low for low, high in im.getextrema()) <= EVEN:
        return None
    k = SIDE / max(im.size)
    return im if k >= 1 else im.resize((max(LEAST, round(im.width * k)), max(LEAST, round(im.height * k))), render.Image.LANCZOS)


def _write(tag, said):
    old = _SAID.search(tag) or _BELOW.search(tag)
    at = old.start() if old else tag.rindex("</figure")
    tail = _SAID.sub("", tag[at:])
    return tag[:at].rstrip("\n") + f"\n<picture_description>{re.sub('[<>]', ' ', said)}</picture_description>\n" + tail.lstrip("\n")


def _asked(pages, fmt, resolver, reader):
    places, queues = [], {QUESTION: ({}, {}), QUESTION_DETAIL: ({}, {})}

    def ask(question):
        waiting, answers = queues[question]
        answers.update(zip(waiting, reader.say(list(waiting.values()), question), strict=True))
        waiting.clear()
    for n, span, attrs in _figures(pages, fmt):
        wanted = [QUESTION]
        if DETAIL == "1" and not _read(pages[n][slice(*span)], attrs).words_printed:
            wanted.append(QUESTION_DETAIL)
        try:
            raw = resolver(attrs, n + 1)
            key = raw and hashlib.sha1(raw).hexdigest()
            wanted = [q for q in wanted if raw and key not in queues[q][0] and key not in queues[q][1]]
            if wanted:
                im = view(render.rgb(raw))
                if im is None:
                    continue
                for question in wanted:
                    if question == QUESTION or _filled(im):
                        queues[question][0][key] = im
        except (OSError, ValueError, SyntaxError, render.Image.DecompressionBombError):
            continue
        if raw:
            places.append((n, span, attrs, key))
        for question, (waiting, _) in queues.items():
            if len(waiting) >= reader.batch_size:
                ask(question)
    for question, (waiting, _) in queues.items():
        if waiting:
            ask(question)
    return places, queues[QUESTION][1], queues[QUESTION_DETAIL][1]


def _read(tag, attrs):
    alt = _ALT.search(attrs)
    return Read(tag + (" " + html.unescape(alt[1]) if alt else ""))


def add(pages, fmt, resolver, reader, info):
    if ON != "1" or not getattr(reader, "says", False):
        return pages
    try:
        places, answers, details = _asked(pages, fmt, resolver, reader)
    except (RuntimeError, OSError) as exc:
        info["warnings"].append(f"No second question about the pictures: {exc}")
        return pages
    if answers:
        info["described"] = len(answers)
    pages = list(pages)
    for n, (a, b), attrs, key in reversed(places):
        tag, answer, alt, detail = pages[n][a:b], answers[key], _ALT.search(attrs), details.get(key)
        said = description(answer["raw"], tag + (" " + html.unescape(alt[1]) if alt else ""), answer["finish"] == "stop",
                           detail and (detail["raw"], detail["finish"] == "stop"))
        if ARROWS == "1":
            try:
                said = ordered(said, steps(tag, lambda: render.rgb(resolver(attrs, n + 1))), tag)
            except (OSError, ValueError, SyntaxError, render.Image.DecompressionBombError):
                pass
        if said:
            said = " ".join(filter(None, (said, extremes(tag, answer["raw"]) if DATA == "1" else "")))
            pages[n] = pages[n][:a] + _write(tag, said) + pages[n][b:]
    return pages
