"""Recovers the structure of plain text files."""
import re
import unicodedata
import re as _re_hoist
_rx1 = _re_hoist.compile('^\\s*(?:([=\\-_~*#+.^])\\1{2,}|(?:[*\\-_=~#.+^]\\s+){2,}[*\\-_=~#.+^])\\s*$')
_rx2 = _re_hoist.compile('^\\s*\\+[-=+:]{2,}\\+\\s*$')
_rx3 = _re_hoist.compile('^[\\s=\\-_+|:]+$')
_rx4 = _re_hoist.compile('^ {0,3}#{1,6}\\s+\\S')
_rx5 = _re_hoist.compile('^( +)o {2,}(\\S.*)$')
_rx6 = _re_hoist.compile('^(\\s*)(\\[[ xX✓✔]\\])\\s+(\\S.*)$')
_rx7 = _re_hoist.compile('^(\\s*)(\\d{1,3}[.)])\\s+(\\S.*)$')
_rx8 = _re_hoist.compile('^(\\s*)(\\(\\d{1,3}\\))\\s+(\\S.*)$')
_rx9 = _re_hoist.compile('^(\\s*)([①-⑳㉑-㉟])\\s*(\\S.*)$')
_rx10 = _re_hoist.compile('^(\\s*)([가나다라마바사아자차카타파하][.)])\\s+(\\S.*)$')
_rx11 = _re_hoist.compile('^(\\s*)(\\([가나다라마바사아자차카타파하]\\))\\s+(\\S.*)$')
_rx12 = _re_hoist.compile('^(\\s*)([a-z][.)])\\s+(\\S.*)$')
_rx13 = _re_hoist.compile('^(\\s*)((?:ix|iv|v?i{1,3}|x)[.)])\\s+(\\S.*)$')
_rx14 = _re_hoist.compile('^(\\s*)([A-Z][.)])\\s+(\\S.*)$')
_rx15 = _re_hoist.compile('([.!?;,:。]|[다요함음임]\\.?|[다요]\\s*\\)?\\.?)$')
_rx16 = _re_hoist.compile('(다|요|죠|니다|음|함|임)\\.?$')
_rx17 = _re_hoist.compile('^\\s*\\|?\\s*:?-{2,}:?\\s*(\\|\\s*:?-{2,}:?\\s*)+\\|?\\s*$')
_rx18 = _re_hoist.compile('^\\s*[-*] \\[[^\\]]+\\]\\([^)]+\\)')
_rx19 = _re_hoist.compile('^\\s*[-*+]\\s*[-*+]{2,}\\s*$')
_rx20 = _re_hoist.compile('^\\d{1,3}[.)]$')
_rx21 = _re_hoist.compile('^\\s*\\d{1,3}\\.\\s+\\d')
_rx22 = _re_hoist.compile('^[A-Z0-9][A-Z0-9 ,:;&\'’\\-/()\\".!?]*$')
_rx23 = _re_hoist.compile('\\S {4,}\\S')
_rx24 = _re_hoist.compile('^[A-Z]{1,4}$')
_rx25 = _re_hoist.compile('^(\\d{1,3}(?:\\.\\d{1,3})+)\\.?\\s+(\\S.*)$')
_rx26 = _re_hoist.compile('[^\\W\\d_]')
_rx27 = _re_hoist.compile('^(\\d{1,3})\\.\\s+(\\S.*)$')
_rx28 = _re_hoist.compile('^(\\d{1,3})\\)\\s+(\\S.*)$')
_rx29 = _re_hoist.compile('^[ⅠⅡⅢⅣⅤⅥⅦⅧⅨⅩⅪⅫ]\\s*[.．]?\\s*\\S')
_rx30 = _re_hoist.compile('^(?:XII|XI|X|IX|VIII|VII|VI|IV|V|III|II|I)\\.\\s+\\S')
_rx31 = _re_hoist.compile('^제\\s*\\d+\\s*(장|절|편|관|조|항)')
_rx32 = _re_hoist.compile('^[가나다라마바사아자차카타파하]\\.\\s+\\S')
_rx33 = _re_hoist.compile('^\\([가나다라마바사아자차카타파하]\\)\\s+\\S')
_rx34 = _re_hoist.compile('^\\(\\d{1,3}\\)\\s+\\S')
_rx35 = _re_hoist.compile('^[①-⑮]\\s*\\S')
_rx36 = _re_hoist.compile('^[A-Z]\\.\\s+\\S')
_rx37 = _re_hoist.compile('^([■◆▶●◈▷◉▣☞★※§])\\s*\\S')
_rx38 = _re_hoist.compile('^\\[\\s*[^\\[\\]:]{1,60}\\s*\\]$')
_rx39 = _re_hoist.compile('^\\[(\\d+|(?i:illustration|footnote|blank page|image|sidenote)\\b.*)\\]$')
_rx40 = _re_hoist.compile('^【.{1,60}】$')
_rx41 = _re_hoist.compile('^<[^<>/=?!A-Za-z][^<>=]{0,69}>$')
_rx42 = _re_hoist.compile('^\\s*[┌┏╔╒╓╭][─━═┬┳╤╦╥┯┰╌┄\\s]*[┐┓╗╕╖╮]\\s*$')
_rx43 = _re_hoist.compile('\\S {2,}\\S')
_rx44 = _re_hoist.compile('[-=_]{2,}')
_rx45 = _re_hoist.compile('[-=_]\\s+[-=_]')
_rx46 = _re_hoist.compile('^[\\d.,%()\\-\\s]+$')
_rx47 = _re_hoist.compile('^[A-Z][A-Z0-9]  - ?')
_rx48 = _re_hoist.compile('\\d')
_rx49 = _re_hoist.compile('^[-+]?[\\d.,:/]*\\d[\\d.,:/%eE+-]*$')
_rx50 = _re_hoist.compile('^\\s*[-+]?\\d')
_rx51 = _re_hoist.compile('^(?:[^\\s:：]{1,24}(?: [^\\s:：]{1,16}){0,2}\\s*[:：]\\s*\\S|[A-Z][A-Z0-9]  - ?\\S?)')
_rx52 = _re_hoist.compile('^(?:(From|To|Cc|Bcc|Date|Sent|Subject|Reply-To|Message-ID|Newsgroups|Organization|Sender|Received|Delivery-date|Envelope-to|Return-Path|In-Reply-To|References|Importance|Priority|Attachments?|X-[\\w-]+|Content-[\\w-]+|MIME-Version|Mime-Version|Importance)|(보낸\\s?사람|받는\\s?사람|참조|숨은\\s?참조|날짜|보낸\\s?날짜|보낸\\s?시간|일시|제목|발신|수신|첨부\\s?파일|보낸이|받는이))\\s*[:：]\\s*(.*)$', 2)
_rx53 = _re_hoist.compile('^\\s*\\S+\\s*[:：]\\s*\\S')
_rx54 = _re_hoist.compile('^([^:：]+[:：])\\s+')
_rx55 = _re_hoist.compile('\\S {3,}\\S')
_rx56 = _re_hoist.compile('^\\*\\s+|\\s+\\*$')
_rx57 = _re_hoist.compile('^\\s*\\*{4,}\\s*$')
_rx58 = _re_hoist.compile('^\\s*\\*+\\s*$')
_rx59 = _re_hoist.compile('^\\s*\\*{5,}\\s*$')
_rx60 = _re_hoist.compile('^\\s*\\*\\s+.+\\s+\\*\\s*$')
_rx61 = _re_hoist.compile('^\\s*\\*\\s+|\\s+\\*\\s*$')
_rx62 = _re_hoist.compile('^\\s*>')
_rx63 = _re_hoist.compile('\\d{2,}')
_rx64 = _re_hoist.compile('^[A-Z]\\.\\s')
_rx65 = _re_hoist.compile('^(\\s*)(\\S+(?: \\S+){0,2}?)( {2,})(\\S)')
_rx66 = _re_hoist.compile('\\S( {2,})\\S')
_rx67 = _re_hoist.compile('^[^\\s:：]{1,24}(?: [^\\s:：]{1,16}){0,2}\\s*[:：]\\s*\\S')
_rx68 = _re_hoist.compile('[ \\t]{2,}')
_rx69 = _re_hoist.compile('^(안녕하세요|감사합니다|고맙습니다|수고하세요|Hi|Hello|Dear|Thanks|Thank you|Regards|Best|Sincerely|Cheers|Yours|Respectfully|Attachment|Attachments|첨부|이상|끝)\\b', 2)
_rx70 = _re_hoist.compile('[.,;:!?。…)\\]\\"”»«\'’_*]\\s*$')
_rx71 = _re_hoist.compile('\\b(1[4-9]|20)\\d\\d\\b')
_rx72 = _re_hoist.compile('(?:[는은이가을를에의와과로도고며]|에서|으로|에게|하여|하고|하며|하는|있는|위한|및)$')
_rx73 = _re_hoist.compile('\\b(?:the|a|an|of|and|or|to|in|for|with|by|on|at|from|that|which|as|is|are|was|were|be)$', 2)
_rx74 = _re_hoist.compile('https?://|@|\\d{4}[-./]\\d')
_rx75 = _re_hoist.compile('\\d{4}[-./]\\d')
_rx76 = _re_hoist.compile('^[^\\s:]{1,20}:\\s')
_rx77 = _re_hoist.compile('[:.]\\s*\\S')
_rx78 = _re_hoist.compile('^\\s*(>\\s?)+')
_rx79 = _re_hoist.compile('^<(\\?xml|!DOCTYPE|!--|[A-Za-z][\\w:.-]*[\\s>/])')
_rx80 = _re_hoist.compile('^[{\\[]\\s*[\\"{\\[\\d\\]}]')

_W = unicodedata.east_asian_width


_WC = {}


def dw(s):
    if s.isascii():
        return len(s)
    t = 0
    for c in s:
        w = _WC.get(c)
        if w is None:
            w = _WC[c] = 2 if _W(c) in ("W", "F") else 1
        t += w
    return t


RULE_RE = _rx1
GRID_SEP_RE = _rx2
MIXED_RULE_RE = _rx3
ATX_RE = _rx4
BULLETS = "-*•○·+▪–ㆍ□◦ㅇ◇☐▫‣∙➢➤→☑☒✔✓"
O_BUL_RE = _rx5
CHECK_RE = _rx6
BUL_RE = re.compile(r"^(\s*)([%s])\s+(\S.*)$" % re.escape(BULLETS))
ENUM_RES = [
    ("num", _rx7),
    ("paren", _rx8),
    ("circ", _rx9),
    ("ganada", _rx10),
    ("ganadap", _rx11),
    ("alpha", _rx12),
    ("roman", _rx13),
    ("alphaU", _rx14),
]
SENT_END_RE = _rx15
KO_SENT_RE = _rx16
HEAD_WORDS = r"(?:Chapter|CHAPTER|Article|ARTICLE|Section|SECTION|Part|PART|Appendix|APPENDIX|Book|BOOK|Step|STEP)"


_HASHES = re.compile(r" {0,3}(#{1,6})(?:\s|$)")


def hash_run(lines, i, most=1 << 30):
    m = _HASHES.match(lines[i])
    j = i
    while m and j < len(lines) and j - i < most:
        k = _HASHES.match(lines[j])
        if not k or k.group(1) != m.group(1):
            break
        j += 1
    return j - i


def is_markdown(lines):
    n = len(lines)
    atx = good = 0
    first = None
    for i, ln in enumerate(lines):
        if first is None and ln.strip():
            first = i
        if ATX_RE.match(ln):
            atx += 1
            if hash_run(lines, i, 2) > 1 or i and hash_run(lines, i - 1, 2) > 1:
                continue
            prev_blank = i == 0 or not lines[i - 1].strip() or ATX_RE.match(lines[i - 1]) or lines[i - 1].startswith(">")
            next_blank = i + 1 >= n or not lines[i + 1].strip() or ATX_RE.match(lines[i + 1]) or lines[i + 1].startswith(">")
            if prev_blank and next_blank:
                good += 1
    sep = 0
    for i in range(1, min(n, 200000)):
        if "|" in lines[i] and "-" in lines[i] and _rx17.match(lines[i]) \
                and "|" in lines[i - 1]:
            sep += 1
    links = sum(1 for ln in lines[:20000] if _rx18.match(ln))
    fences = sum(1 for ln in lines[:20000] if ln.startswith("```"))
    if atx and not fences and sum(1 for ln in lines[:20000] if indent_of(ln) < 4 and code_signs(ln) == 2) > 0.25 * sum(1 for ln in lines[:20000] if ln.strip()):
        return False
    if atx and good >= max(1, int(0.6 * atx)):
        if good >= 2 or (first is not None and ATX_RE.match(lines[first])) or sep or links:
            return True
    if sep and (atx or links or fences):
        return True
    if links >= 3 and atx:
        return True
    return False


def indent_of(s):
    n = 0
    for ch in s:
        if ch == " ":
            n += 1
        elif ch == "\t":
            n += 4
        else:
            break
    return n


def sentence_like(t):
    t = t.rstrip()
    if not t:
        return False
    if t[-1] in ".!?;,。…" or t[-1] == ":" and False:
        return True
    return bool(KO_SENT_RE.search(t)) and dw(t) > 20


def list_marker(ln):
    m = CHECK_RE.match(ln)
    if m:
        return indent_of(m.group(1)), "check", m.group(2), m.group(3).strip()
    m = O_BUL_RE.match(ln)
    if m:
        return indent_of(m.group(1)), "bullet", "o", m.group(2).strip()
    m = BUL_RE.match(ln)
    if m:
        if m.group(2) in "-*+" and _rx19.match(ln):
            return None
        return indent_of(m.group(1)), "bullet", m.group(2), m.group(3).strip()
    for kind, rx in ENUM_RES:
        m = rx.match(ln)
        if m:
            lab = m.group(2)
            if kind == "num" and _rx20.match(lab) and _rx21.match(ln) and False:
                pass
            return indent_of(m.group(1)), kind, lab, m.group(3).strip()
    return None


CAPS_RE = _rx22


def caps_heading(t):
    s = t.strip()
    letters = [c for c in s if c.isalpha()]
    if len(letters) < 3 or len(s) > 70 or not CAPS_RE.match(s) or ";" in s:
        return False
    if _rx23.search(s) and not re.match(r"^" + HEAD_WORDS, s):
        return False
    if s[-1] in ".,;" and not re.match(r"^" + HEAD_WORDS, s):
        return False
    if not all(c.isupper() for c in letters):
        return False
    if _rx24.match(s) and False:
        return False
    return True


def head_key(ln):
    s = ln.strip()
    if not s or dw(s) > 100:
        return None
    m = _rx25.match(s)
    if m and _rx26.search(m.group(2)[:12]):
        return ("dec", m.group(1).count(".") + 1), 2
    m = _rx27.match(s)
    if m:
        return ("dec", 1), 1
    m = _rx28.match(s)
    if m:
        return ("decp", 1), 1
    if _rx29.match(s):
        return ("romanu",), 2
    if _rx30.match(s):
        return ("romanl",), 1
    m = _rx31.match(s)
    if m:
        return ("ko_" + m.group(1),), 2
    m = re.match(r"^(" + HEAD_WORDS + r")\s+([\dIVXLC]+|[A-Za-z]|One|Two|Three|Four|Five|Six|Seven|Eight|Nine|Ten)\b", s)
    if m:
        return (m.group(1).lower(),), 2
    if _rx32.match(s):
        return ("ganada",), 1
    if _rx33.match(s):
        return ("ganadap",), 1
    if _rx34.match(s):
        return ("paren",), 1
    if _rx35.match(s):
        return ("circ",), 1
    if _rx36.match(s):
        return ("alphaU",), 1
    m = _rx37.match(s)
    if m and m.group(1) != "※":
        return ("mk", m.group(1)), 2
    if _rx38.match(s) and not _rx39.match(s):
        return ("br", "["), 2
    if _rx40.match(s):
        return ("br", "【"), 2
    if _rx41.match(s):
        return ("br", "<"), 2
    return None


def heading_ok(ln, strength):
    s = ln.strip()
    if sentence_like(s):
        return False
    if strength == 1 and (dw(s) > 76 or len(s.split()) > 14):
        return False
    return True


def split_cells_pipe(ln):
    s = ln.strip()
    if s.startswith("|"):
        s = s[1:]
    if s.endswith("|"):
        s = s[:-1]
    return [c.strip() for c in s.split("|")]


def try_grid(lines, i):
    n = len(lines)
    if not GRID_SEP_RE.match(lines[i]):
        return None
    rows, cur = [], []
    nsep_inner = 0
    nbar = 0
    j = i + 1
    while j < n:
        ln = lines[j]
        if GRID_SEP_RE.match(ln):
            if cur:
                rows.append(cur)
                cur = []
                if j + 1 < n and lines[j + 1].strip().startswith("|"):
                    nsep_inner += 1
            j += 1
            continue
        if ln.strip().startswith("|"):
            cur.append(split_cells_pipe(ln))
            nbar += 1
            j += 1
            continue
        break
    if cur:
        rows.append(cur)
    if not rows:
        return None
    if nsep_inner < 0.5 * nbar:
        follow = [r for g in rows if len(g) > 1 for r in g[1:]]
        partial = sum(1 for r in follow if sum(1 for c in r if not c) >= 1 and any(c for c in r))
        if not (nsep_inner >= 2 and follow and partial >= 0.7 * len(follow)):
            rows = [[r] for g in rows for r in g]
    out = []
    for grp in rows:
        nc = max(len(r) for r in grp)
        row = [" ".join(r[k] for r in grp if k < len(r) and r[k]).strip() for k in range(nc)]
        out.append(row)
    return out, j


BOX_TOP_RE = _rx42
BOX_CH = "┌┐└┘├┤┬┴┼╔╗╚╝╠╣╦╩╬╒╕╘╛╞╡╤╧╪╓╖╙╜╟╢╥╨╫┏┓┗┛┣┫┳┻╋╭╮╰╯┍┑┕┙┝┥┯┷┿┎┒┖┚┠┨┰┸╂┞┟┡┢┦┧┩┪┭┮┱┲┵┶┹┺┽┾╀╁╃╄╅╆╇╈╉╊"
BOX_TRANS = {ord(c): "+" for c in BOX_CH}
BOX_TRANS.update({ord(c): "-" for c in "─━═╌┄┈┉╍╴╶╸╺"})
BOX_TRANS.update({ord(c): "|" for c in "│║┃╎┆┊╏┇┋"})


def try_box(lines, i):
    n = len(lines)
    j = i
    norm = []
    while j < n:
        t = lines[j].strip()
        if not t or t[0] not in BOX_CH + "│║┃":
            break
        norm.append(lines[j].translate(BOX_TRANS))
        j += 1
    if len(norm) < 3 or not GRID_SEP_RE.match(norm[0]) or not GRID_SEP_RE.match(norm[-1]):
        return None
    r = try_grid(norm, 0)
    if not r:
        return None
    return r[0], i + r[1]


def try_pipe(lines, i):
    n = len(lines)
    if "|" not in lines[i] or GRID_SEP_RE.match(lines[i]):
        return None
    rows = []
    j = i
    cnt0 = None
    while j < n:
        ln = lines[j]
        if MIXED_RULE_RE.match(ln) and ("-" in ln or "=" in ln) and rows:
            j += 1
            continue
        if "|" not in ln:
            break
        cells = split_cells_pipe(ln)
        if len(cells) < 2:
            break
        if cnt0 is None:
            cnt0 = len(cells)
        elif abs(len(cells) - cnt0) > 1:
            break
        rows.append(cells)
        j += 1
    if len(rows) < 2:
        return None
    cw = sum(dw(c) for r in rows for c in r) / max(1, sum(len(r) for r in rows))
    if cw > 60:
        return None
    return rows, j


def try_tab(lines, i):
    n = len(lines)
    j = i
    rows = []
    strong = 0
    while j < n:
        ln = lines[j].rstrip("\r\n")
        core = ln.strip("\t")
        if "\t" in core.rstrip(" "):
            cells = [c.strip() for c in ln.split("\t")]
            while cells and not cells[-1]:
                cells.pop()
            if sum(1 for c in cells if c) >= 2:
                strong += 1
            elif not rows and sum(1 for c in cells if c) < 2:
                break
            rows.append(cells)
            j += 1
            continue
        if rows and strong >= 1 and "\t" in ln and core.strip() and \
                (not ln.startswith("\t") or rows[-1][:1] == [""]):
            rows.append([c.strip() for c in ln.split("\t")])
            j += 1
            continue
        if rows and strong >= 1 and ln.strip() and j + 1 < n and "\t" in lines[j + 1].strip("\t") and len(ln.strip()) <= 40 \
                and not sentence_like(ln):
            rows.append([ln.strip()])
            j += 1
            continue
        break
    if strong < 2 or len(rows) < 2:
        return None
    if sum(1 for r in rows if r and r[0].endswith((":", "："))) >= 0.7 * len(rows) and max(len(r) for r in rows) <= 3:
        return None
    if all(r[:1] == [""] for r in rows) and max(len(r) for r in rows) > 1:
        rows = [r[1:] for r in rows]
    nc = max(len(r) for r in rows)
    rows = [r + [""] * (nc - len(r)) for r in rows]
    return rows, j


def _occupancy(lines):
    occ = []
    for ln in lines:
        cols = []
        for ch in ln:
            if ch == "\t":
                cols.extend([False] * 4)
            else:
                w = 2 if _W(ch) in ("W", "F") else 1
                cols.extend([ch != " "] * w)
        occ.append(cols)
    return occ


def _slice(ln, a, b):
    if ln.isascii() and "\t" not in ln:
        return ln[max(a, 0):max(b, 0)].strip()
    out, c = [], 0
    for ch in ln:
        w = 4 if ch == "\t" else (2 if _W(ch) in ("W", "F") else 1)
        if c + w > a and c < b:
            out.append(ch)
        c += w
        if c >= b:
            break
    return "".join(out).strip()


REGIONS = [None]


def space_table(lines, has_rule=True):
    if len(lines) < 2:
        return None
    occ = _occupancy(lines)
    width = max(len(o) for o in occ)
    filled = [False] * width
    for o in occ:
        for k, v in enumerate(o):
            if v:
                filled[k] = True
    regions, k = [], 0
    while k < width:
        if filled[k]:
            a = k
            while k < width:
                if filled[k]:
                    k += 1
                    continue
                g = k
                while g < width and not filled[g]:
                    g += 1
                if g - k >= 2 or g >= width:
                    break
                k = g
            regions.append((a, k))
        else:
            k += 1
    if len(regions) < 2:
        return None
    REGIONS[0] = regions
    rows = []
    for ln in lines:
        rows.append([_slice(ln, a, b) for a, b in regions])
    nr = len(rows)
    nc = len(regions)
    sparse = 0
    for c in range(nc):
        k = sum(1 for r in rows if r[c])
        if k < max(2, 0.5 * nr):
            sparse += 1
            if k < 1 or sparse > 1:
                return None
    full = sum(1 for r in rows if sum(1 for x in r if x) >= nc - 1)
    if full < 0.7 * nr:
        return None
    cells = [x for r in rows for x in r if x]
    if sum(dw(x) for x in cells) / max(1, len(cells)) > 42:
        return None
    if sum(1 for x in cells if _rx43.search(x)) > 0.1 * len(cells):
        return None
    if not has_rule:
        first = [dw(r[0]) for r in rows if r[0]]
        if nc == 2 and (nr < 3 or sum(first) / max(1, len(first)) > 30):
            return None
        if sum(1 for x in cells if dw(x) > 40) > 0.25 * len(cells):
            return None
        if sum(1 for x in cells if x[:1].islower()) > 0.5 * len(cells):
            return None
    sent = sum(1 for r in rows if any(sentence_like(x) for x in r if x))
    if sent > 0.6 * nr and nc <= 2:
        return None
    return rows


SFAIL = [0]


def try_space(lines, i):
    n = len(lines)
    j = i
    cand = []
    cont = set()
    while j < n:
        ln = lines[j]
        if not ln.strip():
            break
        if (j == i and indent_of(ln) >= 4 or len(cand) == 1 and MIXED_RULE_RE.match(cand[0]) and _rx44.search(cand[0])
                and indent_of(ln) >= 2) and dw(ln.strip()) <= 30 and j + 1 < n and _rx43.search(lines[j + 1].strip()) \
                and not _rx43.search(ln.strip()) and not RULE_RE.match(ln):
            cand.append(ln)
            j += 1
            continue
        if _rx43.search(ln.strip()) or (MIXED_RULE_RE.match(ln) and _rx44.search(ln) and _rx45.search(ln)):
            cand.append(ln)
            j += 1
            continue
        prev = next((k for k in range(len(cand) - 1, -1, -1) if k not in cont), None)
        if prev is not None and not MIXED_RULE_RE.match(cand[prev]) and _rx43.search(cand[prev].strip()) \
                and indent_of(ln) >= indent_of(cand[prev]) + 2 and dw(ln.strip()) <= 36 and list_marker(ln) is None \
                and not RULE_RE.match(ln) and not ln.strip().endswith((".", ":", "!", "?")) and not _rx46.match(ln.strip()):
            nx = lines[j + 1] if j + 1 < n else None
            if nx is None or not nx.strip() or _rx43.search(nx.strip()) or MIXED_RULE_RE.match(nx) or \
                    (indent_of(nx) >= indent_of(ln) and False):
                cont.add(len(cand))
                cand.append(ln)
                j += 1
                continue
        break
    if len(cand) < 2 or _rx47.match(lines[i]):
        return None
    m = len(cand)
    for a in range(0, min(3, m - 1)):
        for b in range(m, max(a + 1, m - 3), -1):
            if a in cont or (b - 1) in cont and False:
                continue
            seg = cand[a:b]
            data = [x for k, x in enumerate(seg) if not (MIXED_RULE_RE.match(x) and _rx44.search(x)) and (a + k) not in cont]
            has_rule = len([x for x in seg if MIXED_RULE_RE.match(x) and _rx44.search(x)]) > 0
            if len(data) < (2 if has_rule else 3):
                continue
            rows = space_table(data, has_rule)
            if rows:
                pos = 0
                for k, x in enumerate(seg):
                    if (a + k) in cont:
                        if pos >= 1:
                            regs = REGIONS[0] or [(0, 0)]
                            col = max([q for q, (ra, rb) in enumerate(regs) if ra <= indent_of(x) + 1] or [0])
                            col = min(col, len(rows[pos - 1]) - 1)
                            rows[pos - 1][col] = (rows[pos - 1][col] + " " + x.strip()).strip()
                    elif not (MIXED_RULE_RE.match(x) and _rx44.search(x)):
                        pos += 1
                return rows, i + a, i + b
    if m > 30:
        SFAIL[0] = j
    return None


def delim_count(ln, d):
    c = 0
    q = False
    for ch in ln:
        if ch == '"':
            q = not q
        elif ch == d and not q:
            c += 1
    return c


def try_delim(lines, i):
    n = len(lines)
    for d in (",", ";"):
        c0 = delim_count(lines[i], d)
        if c0 < 1:
            continue
        j = i
        while j < n and delim_count(lines[j], d) == c0 and not lines[j].lstrip().startswith(">"):
            j += 1
        if j - i < (6 if c0 == 1 else 4):
            continue
        import csv as _csv
        import io as _io
        try:
            rows = [[c.strip() for c in r] for r in _csv.reader(_io.StringIO("\n".join(lines[i:j])), delimiter=d)]
        except _csv.Error:
            return ("fail", j)
        if len(set(len(r) for r in rows)) != 1:
            return ("fail", j)
        cells = [c for r in rows for c in r]
        avg = sum(dw(c) for c in cells) / max(1, len(cells))
        longw = sum(1 for c in cells if len(c.split()) >= 5) / max(1, len(cells))
        dig = sum(1 for r in rows[1:] for c in r if _rx48.search(c)) / max(1, sum(len(r) for r in rows[1:]))
        ends = sum(1 for ln in lines[i:j] if ln.rstrip()[-1:] in ".!?") / (j - i)
        low = sum(1 for c in cells if c[:1].islower()) / max(1, len(cells))
        hdr_like = c0 >= 3 and j - i >= 6 and all(0 < dw(c) <= 30 and len(c.split()) <= 3 and c[-1:] not in ".!?" for c in rows[0]) \
            and len(set(rows[0])) == len(rows[0])
        if hdr_like and ends <= 0.3 and low <= 0.9:
            return rows, j
        if avg > 30 or longw > 0.12 or ends > 0.4 or low > 0.4 or (dig < 0.2 and not (avg <= 16 and j - i >= 5)) \
                or (c0 == 1 and (dig < 0.5 or avg > 24)):
            return ("fail", j)
        return rows, j
    return None


def try_ws(lines, i):
    n = len(lines)
    k0 = len(lines[i].split())
    if k0 < 3:
        return None
    j = i
    while j < n and len(lines[j].split()) == k0:
        j += 1
    if j - i < 4:
        return None
    toks = [t for ln in lines[i:j] for t in ln.split()]
    num = sum(1 for t in toks if _rx49.match(t)) / len(toks)
    if num < 0.5 or any(MIXED_RULE_RE.match(ln) for ln in lines[i:j]) or any(list_marker(ln) is not None and not _rx50.match(ln) for ln in lines[i:j]):
        return ("fail", j)
    return [ln.split() for ln in lines[i:j]], j


def rows_to_html(rows):
    def esc(c):
        return c.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")
    nc = max(len(r) for r in rows)
    out = ["<table>"]
    for r in rows:
        r = list(r) + [""] * (nc - len(r))
        out.append("  <tr>" + "".join("<td>%s</td>" % esc(c) for c in r) + "</tr>")
    out.append("</table>")
    return "\n".join(out)


KV_RE = _rx51
DOCW = [0]


def doc_width(lines):
    ws = []
    k = 0
    n = len(lines)
    while k < n:
        if not lines[k].strip():
            k += 1
            continue
        j = k
        while j < n and lines[j].strip():
            j += 1
        if j - k >= 2 and not all(KV_RE.match(x.strip()) for x in lines[k:j]):
            ws.extend(dw(x.strip()) for x in lines[k:j - 1])
        k = j
    if len(ws) < 3:
        return 0
    ws.sort()
    return ws[int(0.9 * (len(ws) - 1))]


def parse(text):
    lines = [ln.rstrip() for ln in text.replace("\f", "\n").split("\n")]
    DOCW[0] = doc_width(lines)
    els = []
    n = len(lines)
    i = 0
    first_content = True
    fences = fence_pairs(lines)
    stamps = stamped_lines(lines)
    middle, titles, heads = centred(lines)
    while i < n:
        ln = lines[i]
        if not ln.strip():
            els.append(("blank",))
            i += 1
            continue
        j = i
        while j in middle:
            j += 1
        if j > i and (j == n or not lines[j].strip()) and (first_content or i in titles or i in heads or j > i + 1) and any(c.isalpha() for x in lines[i:j] for c in x) and \
                (len({indent_of(x.expandtabs(8)) for x in lines[i:j]}) > 1 or len({dw(x.strip()) // 4 for x in lines[i:j]}) == 1):
            proc_centred(lines[i:j], els, first_content, i in titles)
            i = j
            first_content = False
            continue
        j = fences[i] + 1 if i in fences else code_end(lines, i, stop=middle)
        if j:
            els += [("code", lines[i:j]), ("endchunk",)]
            i = j
            first_content = False
            continue
        j = i + hash_run(lines, i)
        if j > i + 1:
            while j < n and lines[j].strip() and code_signs(lines[j]) and not prose_like(lines[j]):
                j += 1
            els += [("code", lines[i:j]), ("endchunk",)]
            i = j
            first_content = False
            continue
        j = i + 1
        while j < n and lines[j].strip() and j not in fences and hash_run(lines, j, 2) < 2 and not (indent_of(lines[j]) >= indent_of(lines[j - 1]) + 2 and code_end(lines, j, True, middle) and
                                                                      not _OPEN.search(lines[j - 1])):
            j += 1
        chunk = lines[i:j]
        d = drawing(chunk)
        if d:
            if d[0]:
                proc_chunk(chunk[:d[0]], els, first_content)
            els += [("code", chunk[d[0]:d[1]]), ("endchunk",)]
            if d[1] < len(chunk):
                proc_chunk(chunk[d[1]:], els, False)
        elif stamps and not stamps.isdisjoint(range(i, j)):
            proc_log(chunk, {k - i for k in range(i, j) if k in stamps}, els)
        elif j - i > 1 and not first_content and code_chunk(chunk):
            els += [("code", chunk), ("endchunk",)]
        else:
            proc_chunk(chunk, els, first_content)
        first_content = False
        i = j
    return els


_CAPTION = re.compile(r"(?:table|figure|fig\.|\ud45c|\uadf8\ub9bc|\u8868|\u56f3|\u56fe)\s*\d", re.I)


def centred(lines):
    at = [(indent_of(x.expandtabs(8)), dw(x.strip()), k) for k, x in enumerate(lines) if x.strip()]
    wide = [a for a, w, _ in at if w >= 40]
    if len(wide) < 3:
        return set(), set(), set()
    margin = max(set(wide), key=wide.count)
    ends = sorted(w for a, w, _ in at if a == margin)
    W = ends[int(0.95 * (len(ends) - 1))]
    axis = {k: a - margin + w / 2 for a, w, k in at if a - margin >= 6 and w <= 0.86 * W and abs(a - margin + w / 2 - W / 2) <= 0.12 * W}
    if W < 50 or not axis:
        return set(), set(), set()
    near = {c: sum(1 for x in axis.values() if abs(x - c) <= 2.5) for c in set(axis.values())} if len(axis) < 2000 else {W / 2: 9}
    c = max(near, key=lambda x: (near[x], -abs(x - W / 2)))
    if near[c] < 3 and abs(c - W / 2) > 0.07 * W:
        return set(), set(), set()
    level = {}
    for a, w, _ in at:
        level.setdefault(a, []).append(w)
    level = {a for a, w in level.items() if len(w) > 3 and max(w) - min(w) > 8}
    mid = {k for a, _, k in at if k in axis and abs(axis[k] - c) <= 4 and a not in level and not code_signs(lines[k]) and not _COMMENT.match(lines[k]) and not RULE_RE.match(lines[k])}
    order = [k for _, _, k in at]
    times = {}
    for k in mid:
        times[lines[k].strip().lower()] = times.get(lines[k].strip().lower(), 0) + 1
    body = next((n for n, k in enumerate(order) if k not in mid), 0)
    alone, over = [], []
    other = {k for k in mid if times[lines[k].strip().lower()] > 1 or _CAPTION.match(lines[k].strip())}
    look = lambda t: "num" if head_key(t) else "caps" if t.isupper() else ""  # noqa: E731
    for n, k in enumerate(order[:-1]):
        t = lines[k].strip()
        if n < max(1, body - 1) or k not in mid or lines[k - 1].strip() or lines[k + 1].strip() or not t[0].isalnum() or t[0].islower() or not re.search(r"[^\W\d_]{2}", t) or sentence_like(t) or \
                t[-1] in ",;:\uff1a" or k in other or "@" in t or "://" in t or \
                order[n + 1] in mid and (n < body or not caps_heading(t)):
            continue
        alone.append(k)
        over += [at[n + 1][1]] if order[n + 1] not in mid else []
    if alone and alone[0] == order[body - 1] and body and (not look(lines[alone[0]].strip()) or len({look(lines[k].strip()) for k in alone}) > 1):
        del alone[0], over[:1]
    return mid, set(alone) if len(over) > 1 or over and over[0] >= 0.55 * W else set(), other


_UNDONE = re.compile(r"(?:[,&(\u2013\u2014-]|\b(?:the|an?|of|and|or|to|in|for|with|by|on|at|from|that)|(?:\uc758|\ubc0f|\uc640|\uacfc|\uc744|\ub97c|\uc704\ud55c|\ub300\ud55c|\uad00\ud55c|\ub530\ub978))$|\([^()]*$", re.I)


def proc_centred(ch, els, first, title):
    rows = []
    for x in ch:
        x = x.strip()
        if rows and (x[:1].islower() and not _NEUTRAL.match(x) or _UNDONE.search(rows[-1]) or len(rows) == 1 and (first or title) and rows[0].isupper() and x.isupper() and not re.search(r"\d", x)):
            rows[-1] = glue([rows[-1], x])
        else:
            rows.append(x)
    ch = rows
    if first or title:
        t = ch[0]
        if re.search(r"[^\W\d_]{2}", t) and not sentence_like(t) and dw(t) <= 160 and "@" not in t and "://" not in t:
            els.append(("h", ("doctitle",) if first else ("centre",), t, "title" if first else "caps", 2))
            ch = ch[1:]
    els += [("p", x) for x in ch] + [("endchunk",)]


_BRANCH = re.compile(r"[\s\u2502|]*(?:[\u251c\u2514\u2570][\u2500\u2574]+ ?|[|+]-{2,} ?|[`\\]-{2,} )[^\s|+-]")
_BOXTOP = r"(?:\+-{2,}\+|[\u250c\u256d\u2554]\S*[\u2510\u256e\u2557])"
_BOXES = re.compile(r"(?<!\S)%s[ \t].*(?<=[ \t])%s(?!\S)" % (_BOXTOP, _BOXTOP))
_LINKS = re.compile(r"(?=.*[|\u2502vV^\u25bc\u25b2\u2193\u2191/\\])[\s|\u2502vV^\u25bc\u25b2\u2193\u2191/\\+.'<>*\u2500-]*$")
_ARROW = re.compile(r"-{2,}>|<-{2,}|[\u2500]>|[\u25bc\u25b2\u25ba\u25c4\u2192\u2190\u2193\u2191]")


def drawing(ch):
    if len(ch) > 500:
        return None
    t = [k for k, x in enumerate(ch) if _BRANCH.match(x)]
    if len(t) >= 2 and len(t) >= 0.6 * (t[-1] - t[0] + 1):
        root = t[0] and len(ch[t[0] - 1].split()) == 1 or t[0] and not sentence_like(ch[t[0] - 1]) and ch[t[0] - 1].rstrip()[-1:] != ":"
        return t[0] - bool(root), t[-1] + 1
    if any(_BOXES.search(x) for x in ch):
        return 0, len(ch)
    links = [k for k, x in enumerate(ch) if _LINKS.match(x) and not RULE_RE.match(x)]
    if len(links) >= 2 and len(links) >= (0.1 if any(_ARROW.search(x) for x in ch) else 0.2) * len(ch):
        for k, x in enumerate(ch):
            got = GRID_SEP_RE.match(x) and try_grid(ch, k) or BOX_TOP_RE.match(x) and try_box(ch, k) or "|" in x and try_pipe(ch, k)
            if got:
                return (0, len(ch)) if any(i >= got[1] for i in links) else None
        return 0, len(ch)
    return None


FENCE_RE = re.compile(r"[ \t]*(`{3,})[ \t]*([\w+#.-]*)[ \t]*$")
_NEUTRAL = re.compile(r"`[^`]+`|<?\b(?:https?|ftp)://\S+|\bwww\.\S+|\S+@\S+\.\w+")
_COMMENT = re.compile(r"\s*(?:#+|//+|--|;+|%+|/\*+)\s+\S")
_STRONG = re.compile(r"""[;{}\\]\s*$                                             # ends like a statement or an open block
    | ^\s*(?:[\w.@~:/-]*[$%]|>>>|\.\.\.|[A-Z]:\\[^<>|]*>)\s*[\w./~"'\[({-]         # a prompt with a command
    | ^\s*(?:[a-z]+\s+)?[A-Za-z0-9_.\[\]"'$-]+\s*[-+*/|:.?]?=\s?[^\s=]             # an assignment
    | ^\s*(?:[\w.\[\]"']+\s*=\s*)?(?:[a-z]+\s+){0,2}[A-Za-z_][\w.:]*\([^)]*(?:$|.*[)\]},:;(\[{\\]\s*(?:\#.*)?$)   # a call or a definition fills the line
    | ^\s*</?[A-Za-z!?][^<>]*>                                              # a tag
    | &&|\|\||=>\s*[{(\["']|\w->\w|\w::\w""", re.X | re.A)
_OPEN = re.compile(r"[,\\]\s*$|[({\[][^)}\]]*$")
_OPTION = re.compile(r"[\w.\"'>]\s+--?[A-Za-z][\w-]*|^\s*--[a-z][\w-]*|(?:^|\s)(?:~|\.{1,2})?/[A-Za-z_.][\w.-]*|^\s*\S+(?:\s\S+)*\s<[a-z][\w -]*>", re.A)
_WEAK = re.compile(r"[A-Za-z0-9]_[A-Za-z0-9]|[A-Za-z_]\w*\((?!e?s\)|[^\x00-\x7f])|[A-Za-z_][\w-]*\.[A-Za-z_]\w*\.\w|[A-Za-z][\w.-]*/[\w.-]+/\w|[A-Za-z]/\d|\w=[\"'\w$]|\s[:=!<>]?==?\s"
                   r"|\$[A-Za-z_{(]|</?[A-Za-z][^<>]*>|^\s*[\[{\"'].*[\]}),]\s*$", re.A)
_COMMAND = re.compile(r"\s*[a-z][\w./=:+@-]*(?:\s[\w./=:+@-]+){0,4}", re.A)
_WORD = r"(?:[A-Z]?[a-z]+|[A-Z]+|(?:[^\W\d_a-zA-Z]|[A-Z](?=[^\W\d_a-zA-Z]))[^\W\d_]*)"
_PLAIN = re.compile(r"[\"'(\[\u00ab\u201c\u2018]*%s(?:['\u2019-]%s)*[.,;:!?)\]\"'\u00bb\u201d\u2019\u2026]*" % (_WORD, _WORD))
_LETTERS = re.compile(r"[\u3040-\u30ff\u3400-\u9fff]")


_SIGNS = re.compile(r"(?=.*[\[\](){}<>'\"])[^\w\s]+")
_BOX = re.compile(r"[\[(]\s*[xXvV*]?\s*[\])]")


def formal(x):
    w = _BOX.sub(" ", x).split()
    n = sum(1 for y in w if _SIGNS.fullmatch(y))
    return n >= 2 and n >= 0.3 * len(w)


def code_signs(x):
    x = _NEUTRAL.sub("x", x)
    return 2 if _STRONG.search(x) else 1 if _OPTION.search(x) or _WEAK.search(x) or formal(x) else 0


def prose_like(x):
    w = re.sub(r"\s{2,}(?:#|//|--|;)\s.*$", "", x).split()
    plain = sum(1 for y in w if _PLAIN.fullmatch(y))
    return len(w) >= 6 and plain >= (0.85 if code_signs(x) == 2 else 0.65) * len(w) or 3 <= len(w) == plain and x.rstrip()[-1:] in ";," \
        or 4 <= len(w) and plain >= 0.6 * len(w) and x.rstrip()[-1:] in ".!?" and w[0][:1].upper() == w[0][:1] or len(_LETTERS.findall(x)) >= 12


def data_like(body):
    return len(body) >= 3 and all(re.match(r"\s*(?:- )?[\w.$/-]+:(?:\s+\S.*)?$|\s*- \S|\s*#", x, re.A) for x in body) and \
        any(re.match(r"\s*(?:- )?[\w.-]+:\s*$", x, re.A) and indent_of(y) > indent_of(x) for x, y in zip(body, body[1:]))


def is_code(body, inside=False):
    if data_like(body):
        return True
    star = any("/*" in x for x in body)
    body = [x for x in body if not _COMMENT.match(x) and not (star and re.match(r"\s*\*", x))]
    n = len(body)
    if not n:
        return False
    sg = [code_signs(x) for x in body]
    strong = sum(1 for x in sg if x == 2)
    if sum(1 for x in body if prose_like(x)) > 0.2 * n or sum(1 for x in body if list_marker(x)) > 0.5 * n:
        return False
    if sum(1 for x in sg if x) < 0.5 * n and not (any(sg) and all(k or _COMMAND.fullmatch(x) for k, x in zip(sg, body))):
        return False
    if n == 1:
        return strong == 1 or not inside and bool(_OPTION.search(_NEUTRAL.sub("x", body[0])))
    if strong < 0.5 * n and (inside or sum(1 for x in body if _rx43.search(x.strip())) >= 0.6 * n):
        return False
    return True


def code_chunk(ch):
    if len(ch) > 1 and sum(1 for x in ch if formal(x)) >= 0.5 * len(ch) and not any(prose_like(x) or list_marker(x) for x in ch):
        return True
    body = [x for x in ch if not _COMMENT.match(x)]
    sg = [code_signs(x) for x in body]
    if len(body) == 1 < len(ch):
        return sg[0] > 0 and is_code(ch)
    return len(body) > 1 and min(sg) > 0 and is_code(ch, True) and (len(body) < len(ch) or sum(1 for x in sg if x == 2) >= 0.7 * len(body))


_CLOCK_AT = re.compile(r"(?<![\d:])\d{1,2}:\d{2}(?::\d{2})?(?![\d:])")


def stamp_form(x):
    m = _CLOCK_AT.search(x[:70])
    if not m or m.start() > 60:
        return None
    head = re.sub(r"[^\W\d_]+", "a", re.sub(r"\d+", "0", re.sub(r"^\s*\[[^\[\]]{1,40}\](?=\s*\[)", "[a]", x[:m.start()].lstrip())))
    return head + "0:0" if len(head) <= 26 and re.match(r"(?:\[a\]\s*)?[\[(<]?(?:$|0|a $|a 0 $|a,? a\.? 0)", head) and (head[:1] != "a" or "0" in head) else None


def stamped_lines(lines):
    forms = {}
    for k, x in enumerate(lines):
        f = stamp_form(x) if ":" in x else None
        if f:
            forms.setdefault(f, []).append(k)
    return {k for f, ks in forms.items() if len(ks) >= 3 and sum(1 for k in ks if re.search(r"\S(?: {2,}|\t+)\S.*\S(?: {2,}|\t+)\S|\|", lines[k])) < 0.5 * len(ks) for k in ks}


def proc_log(ch, at, els):
    k = 0
    while k < len(ch):
        j = k
        while j < len(ch) and j not in at:
            j += 1
        if j > k:
            proc_chunk(ch[k:j], els, False)
            els.pop()
        if j < len(ch):
            els.append(("p", ch[j].strip()))
        k = j + 1
    els.append(("endchunk",))


_ARMOR = re.compile(r"\s*-{5}(BEGIN|END) ([A-Z0-9][A-Z0-9 ]*)-{5}\s*$")


def fence_pairs(lines):
    out, start, key = {}, None, None
    for k, x in enumerate(lines):
        m = _ARMOR.match(x) if start is None else None
        if m and m.group(1) == "BEGIN":
            key = k, m.group(2)
        elif m and key and key[1] == m.group(2):
            out[key[0]], key = k, None
        m = FENCE_RE.match(x)
        if m and len(m.group(1)) >= 4 and not m.group(2) and k and lines[k - 1].strip() and (k == 1 or not lines[k - 2].strip()) and 3 < dw(lines[k - 1].strip()) <= len(m.group(1)):
            continue
        if m and (start is None or m.group(2)):
            start = k
        elif m and len(m.group(1)) >= len(FENCE_RE.match(lines[start]).group(1)):
            out[start], start = k, None
    return out


def code_end(lines, i, inside=False, stop=()):
    ind = indent_of(lines[i])
    if ind < 2 or list_marker(lines[i]) and code_signs(lines[i]) < 2:
        return 0
    k = i - 1
    while k >= 0 and not lines[k].strip():
        k -= 1
    above = indent_of(lines[k]) if k >= 0 else 0
    if ind < above + 2 or k < 0:
        return 0
    j = end = i
    while j < len(lines) and (not lines[j].strip() or indent_of(lines[j]) > above) and not FENCE_RE.match(lines[j]) and j not in stop:
        j += 1
        if lines[j - 1].strip():
            end = j
    body = [x for x in lines[i:end] if x.strip()]
    return end if is_code(body, inside and not lines[i - 1].rstrip().endswith(":")) else 0


def code_text(lines):
    m = FENCE_RE.match(lines[0])
    if m:
        lang, own = m.group(2), re.compile(r"[ \t]{0,%d}" % (len(lines[0]) - len(lines[0].lstrip())))
        lines = [own.sub("", x, count=1) for x in lines[1:-1]]
    else:
        lang = ""
        lead = [re.match(r"[ \t]*", x).group(0) for x in lines if x.strip()]
        k = 0
        while k < min(map(len, lead)) and len({x[k] for x in lead}) == 1:
            k += 1
        lines = [x[k:] for x in lines]
    f = "`" * max([3] + [len(m.group(1)) + 1 for x in lines for m in [re.match(r"\s*(`{3,})", x)] if m])
    return "\n".join([f + lang] + [x.rstrip() for x in lines] + [f])


MAIL_KEY_RE = _rx52


def mail_header_len(ch):
    k = 0
    keys = []
    for ln in ch:
        m = MAIL_KEY_RE.match(ln.strip())
        if m:
            keys.append((m.group(1) or m.group(2)).lower().replace(" ", ""))
            k += 1
            continue
        if keys and ln[:1] in " 	" and ln.strip() and not _rx53.match(ln):
            k += 1
            continue
        break
    if len(keys) < 2:
        return 0
    ks = set(keys)
    core = ks & {"from", "to", "subject", "date", "sent", "보낸사람", "받는사람", "제목", "날짜", "보낸날짜", "발신", "수신", "보낸이", "받는이"}
    if len(core) >= 2 and len(keys) >= 3 or len(core) >= 3:
        return k
    return 0


SUBJ_KEYS = ("subject", "제목")


def proc_mail_header(ch, k, els, as_title=True):
    items = []
    for ln in ch[:k]:
        if MAIL_KEY_RE.match(ln.strip()) or not items:
            items.append(ln.strip())
        else:
            items[-1] += " " + ln.strip()
    subj = None
    out = []
    for t in items:
        m = MAIL_KEY_RE.match(t)
        key = ((m.group(1) or m.group(2)) if m else "").lower().replace(" ", "")
        if as_title and key in SUBJ_KEYS and subj is None and m.group(3).strip():
            subj = m.group(3).strip()
        else:
            out.append(_rx54.sub(lambda mm: mm.group(1) + " ", t))
    if subj is not None:
        els.append(("h", ("mailsubj",), subj, "title"))
    for t in out:
        els.append(("p", t))


MARKED_RE = re.compile(r"^\s*(={1,6}|\*{2,}|~{2,}|-{3,})\s+(\S(?:.{0,78}\S)?)\s+\1\s*$")
_CLOCK = re.compile(r"\d:\d\d")
TITLE_KEYS = ("title", "\uc81c\ubaa9", "\u4ef6\u540d", "\u6807\u9898", "\u6a19\u984c", "\u984c\u540d", "titel", "titre", "t\u00edtulo")


def note_header(ch):
    return all(KV_RE.match(x.strip()) for x in ch) and sum(1 for x in ch if re.split("[:\uff1a]", x)[0].strip().lower() in TITLE_KEYS) == 1


def first_pg_ok(ch):
    body = [x for x in ch[1:] if x.strip()]
    if sum(1 for x in body if caps_heading(x.strip())) > 0.3 * len(body):
        return False
    return not all(_rx55.search(x) for x in body[:3])


def proc_chunk(ch, els, first):
    n = len(ch)
    i = 0
    pg = []
    pos0 = True
    dfail = 0
    wfail = 0
    sfail = 0
    mk = mail_header_len(ch) if not any("|" in x for x in ch[:1]) else 0
    if mk:
        proc_mail_header(ch, mk, els, first)
        i = mk
    elif first and note_header(ch):
        i = n
        for x in ch:
            k, _, v = x.partition(":") if ":" in x else x.partition("\uff1a")
            els.append(("h", ("doctitle",), v.strip(), "title") if k.strip().lower() in TITLE_KEYS and v.strip() else ("p", x.strip()))

    def flush():
        nonlocal pg
        if pg:
            els.append(("pg", pg))
            pg = []

    while i < n:
        ln = ch[i]
        s = ln.strip()
        if GRID_SEP_RE.match(ln):
            r = try_grid(ch, i)
            if r:
                rows, j = r
                flush()
                if len(rows) == 1 and len(rows[0]) == 1:
                    els.append(("h", ("box",), rows[0][0], "title"))
                else:
                    els.append(("tbl", rows))
                i = j
                continue
        if BOX_TOP_RE.match(ln):
            r = try_box(ch, i)
            if r:
                rows, j = r
                flush()
                if max(len(x) for x in rows) == 1:
                    els.append(("pg", [x[0] for x in rows if x[0]]))
                else:
                    els.append(("tbl", rows))
                i = j
                continue
        if "|" in ln and not ln.lstrip().startswith(">"):
            r = try_pipe(ch, i)
            if r:
                flush()
                els.append(("tbl", r[0]))
                i = r[1]
                continue
        if "\t" in ln.strip("\t") and list_marker(ln) is None:
            r = try_tab(ch, i)
            if r:
                flush()
                els.append(("tbl", r[0]))
                i = r[1]
                continue
        if dfail <= i and ln.count(",") + ln.count(";") >= 1:
            r = try_delim(ch, i)
            if r and r[0] == "fail":
                dfail = r[1]
            elif r:
                flush()
                els.append(("tbl", r[0]))
                i = r[1]
                continue
        if i == 0 and ATX_RE.match(ln) and (n == 1 or not code_signs(ch[1])) and not RULE_RE.match(ln):
            t = re.sub(r"\s+#+$", "", s.lstrip("#").strip())
            if t[:1].isalnum() and dw(t) <= 100:
                els.append(("h", ("atx", len(s) - len(s.lstrip("#"))), t, "mark", 2))
                i += 1
                continue
        m = MARKED_RE.match(ln)
        if m and (i == 0 or len(m.group(1)) > 2) and (n == 1 or m.group(1) != "=") and not m.group(2)[:1].islower() and (m.group(1)[0] == "=" or not sentence_like(m.group(2).rstrip("?"))) and _rx26.search(m.group(2)) and not _CLOCK.search(m.group(2)):
            flush()
            els.append(("h", ("marked", m.group(1)[:6]), m.group(2), "under"))
            i += 1
            continue
        if RULE_RE.match(ln):
            ch0 = s[0]
            if i + 2 < n and RULE_RE.match(ch[i + 2]) and not RULE_RE.match(ch[i + 1]) and ch[i + 1].strip() \
                    and ch[i + 2].strip()[0] == ch0:
                flush()
                els.append(("h", ("frame", ch0 if ch0 in "=-*" else "="), _rx56.sub("", ch[i + 1].strip()), "title"))
                i += 3
                continue
            if i + 1 < n and i == 0 and False:
                pass
            i += 1
            continue
        if _rx57.match(ln) is None and i + 2 < n and _rx58.match(ch[i]):
            pass
        if i + 1 < n and (RULE_RE.match(ch[i + 1]) or re.fullmatch(r"\s*`{4,}\s*", ch[i + 1])) and ch[i + 1].strip()[0] in "=-~^.*#+`" and not pg \
                and (list_marker(ln) or (0, "num"))[1] not in ("bullet", "check") and not RULE_RE.match(ln):
            u = ch[i + 1].strip()
            if abs(len(u) - dw(s)) <= max(6, 0.5 * dw(s)) and len(u) >= 3 and dw(s) <= 100:
                nxt_tbl = i + 2 < n and "  " in ch[i + 2] and _rx43.search(ch[i + 2]) and u[0] in "-=" and \
                    _rx43.search(ln) is not None
                if not nxt_tbl:
                    flush()
                    els.append(("h", ("under", u[0]), s, "under"))
                    i += 2
                    continue
        if i + 2 < n and _rx59.match(ln) and _rx60.match(ch[i + 1]) \
                and _rx59.match(ch[i + 2]):
            flush()
            t = _rx61.sub("", ch[i + 1])
            els.append(("h", ("frame", "*"), t.strip(), "title"))
            i += 3
            continue
        if _rx62.match(ln):
            j = i
            while j < n and _rx62.match(ch[j]):
                j += 1
            flush()
            els.append(("q", ch[i:j]))
            i = j
            continue
        lm = list_marker(ln)
        hk = head_key(ln)
        if lm is not None or hk is not None:
            if pg and dw(pg[-1].strip()) >= 0.6 * (DOCW[0] if DOCW[0] >= 40 else 1000) and not (pg[-1].rstrip()[-1:] in ".:;!?)”\"다요" or lm and lm[1] == "bullet" and lm[0] > 0 or len(pg[-1]) < 12):
                pg.append(ln)
                i += 1
                continue
            alone = (i == 0 and n == 1)
            nxt = ch[i + 1] if i + 1 < n else None
            nxt_lm = list_marker(nxt) if nxt is not None else None
            same_kind = nxt_lm is not None and lm is not None and nxt_lm[1] == lm[1]
            if nxt is not None and nxt_lm is None and indent_of(nxt) > indent_of(ln) and hk is not None and hk[1] == 1:
                same_kind = True
            if nxt_lm is not None and indent_of(nxt) > indent_of(ln) and hk is not None and hk[1] == 1:
                same_kind = True
            if hk is not None and hk[1] == 1 and n > 1 and DOCW[0] and dw(s) >= 0.7 * DOCW[0]:
                same_kind = True
            if hk is not None and hk[0][0] in ("dec", "decp") and nxt is not None and nxt_lm is None and dw(s) >= max(40, 0.5 * DOCW[0]) and mid_sentence(s, nxt.strip()):
                hk = None
            prev_ok = (not pg) or pg[-1].rstrip()[-1:] in ".:;!?)”\"다요" 
            if hk is not None and lm is not None and lm[1] == "bullet" and hk[0][0] != "mk":
                hk = None
            if hk is not None and i > 0 and els and els[-1][0] == "li" and indent_of(ln) > 0:
                hk = None
            if hk is not None and hk[1] == 1 and lm is not None and i > 0 and not pg and els and els[-1][0] == "li" \
                    and els[-1][2] == lm[1] and indent_of(ln) <= els[-1][1]:
                hk = None
            if hk is not None and heading_ok(ln, hk[1]) and (alone or (not same_kind and prev_ok and (
                    hk[1] == 2 or (nxt is not None and dw(s) <= 70)))):
                flush()
                els.append(("h", hk[0], s, "mark", hk[1]))
                i += 1
                continue
            if hk is not None and hk[0][0] in ("mk", "br") and heading_ok(ln, hk[1]):
                flush()
                els.append(("h", hk[0], s, "mark", hk[1]))
                i += 1
                continue
            if lm is not None:
                flush()
                indent, kind, lab, txt = lm
                parts = [txt]
                i += 1
                while i < n:
                    c2 = ch[i]
                    if list_marker(c2) is not None:
                        break
                    if not RULE_RE.match(c2) and (indent_of(c2) > indent or DOCW[0] and carried(ch[i - 1], c2, DOCW[0])):
                        parts.append(c2.strip())
                        i += 1
                        continue
                    break
                els.append(("li", indent, kind, lab, glue(parts), alone))
                continue
        if n >= 1 and i == 0 and (n == 1 or True) and not pg:
            if caps_heading(s) and (n == 1 or (i + 1 < n and list_marker(ch[i + 1]) is None and False) or n > 1 and False):
                els.append(("h", ("caps",), s, "caps", 2))
                i += 1
                continue
            if n >= 2 and caps_heading(s) and not _rx63.search(s) and len(s.split()) <= 5 and list_marker(ch[1]) is None \
                    and ch[1].strip() and not caps_heading(ch[1].strip()) and head_key(ch[1]) is None \
                    and (indent_of(ch[1]) >= indent_of(ln) + 2 or (indent_of(ch[1]) == indent_of(ln) and dw(s) <= 30)) \
                    and not _rx64.match(s) and "  " not in s and first_pg_ok(ch):
                els.append(("h", ("caps",), s, "caps", 2))
                i += 1
                continue
            if first and indent_of(ln) >= 4 and not sentence_like(s) and dw(s) <= 80 and \
                    (n == 1 or indent_of(ch[1]) + 3 <= indent_of(ln)):
                els.append(("h", ("center",), s, "title"))
                i += 1
                continue
        if sfail <= i:
            SFAIL[0] = 0
            r = try_space(ch, i)
            sfail = SFAIL[0]
        else:
            r = None
        if r is not None or True:
            if r:
                rows, a, b = r
                if a > i:
                    for x in ch[i:a]:
                        pg.append(x)
                flush()
                els.append(("tbl", rows))
                i = b
                continue
        if wfail <= i and len(ln.split()) >= 3 and list_marker(ln) is None:
            r = try_ws(ch, i)
            if r and r[0] == "fail":
                wfail = r[1]
            elif r:
                flush()
                els.append(("tbl", r[0]))
                i = r[1]
                continue
        pg.append(ln)
        i += 1
    flush()
    els.append(("endchunk",))


def aligned_terms(raw):
    cols = set()
    rest = []
    for x in raw:
        t = x.expandtabs(4)
        m = _rx65.match(t)
        if not m or len(m.group(2)) > 24:
            rest.append(t)
            continue
        cols.add(m.end(3))
    if len(cols) != 1 or len(rest) > 1:
        return False
    c = next(iter(cols))
    for t in rest:
        if len(t) <= c or t[c - 1] != " " or t[c] == " " or "  " in t[:c - 1].strip() or len(t[:c].strip()) > 24:
            return False
    return True


def two_line_wrap(ls, maxw):
    w0 = dw(ls[0])
    if w0 < 55 or w0 < 0.85 * maxw or ls[0][-1:] in ".!?:;。" or sentence_like(ls[0]):
        return False
    w1 = ls[1].split(" ", 1)[0]
    if w0 + 1 + dw(w1) <= maxw or dw(ls[1]) > w0 or not ls[1][:1].islower() and not ls[1][:1].isdigit():
        return False
    return True


def fits_wrap(ls):
    if len(ls) < 3:
        return False
    ws = [dw(x) for x in ls[:-1]]
    wg = max(ws)
    if min(ws) < 45 or min(ws) < 0.85 * wg or dw(ls[-1]) > wg:
        return False
    if sum(1 for x in ls[:-1] if x[-1:] in ".!?:;") > 0.2 * (len(ls) - 1):
        return False
    for k in range(len(ls) - 1):
        w1 = ls[k + 1].split(" ", 1)[0]
        if ws[k] + 1 + dw(w1) <= wg:
            return False
    return True


def hanging_entries(raw, ind):
    n = len(raw)
    base = min(ind)
    if n < 2 or ind[0] != base:
        return None
    deep = [k for k in range(n) if ind[k] > base]
    starts = [k for k in range(n) if ind[k] == base]
    if len(starts) == 1 and len({ind[k] for k in deep}) == 1:
        m = _rx66.search(raw[0].expandtabs(8)[len(raw[0].expandtabs(8)) - len(raw[0].expandtabs(8).lstrip()):])
        t = raw[1].expandtabs(8)
        if m and len(raw[0].expandtabs(8)) - len(raw[0].expandtabs(8).lstrip()) + m.end(1) == len(t) - len(t.lstrip()) and \
                all(dw(a.expandtabs(8)) + first_word(b.strip()) >= 60 and (b.strip()[0].islower() or b.strip()[0] == "(" or sentence_like(a)) for a, b in zip(raw, raw[1:])):
            return [(0, n)]
    if n < 3:
        return None
    if not deep or len(starts) < 2 or len(starts) + len(deep) != n:
        return None
    cmax = max(ind[k] for k in deep)
    if cmax < base + 4 or any(ind[k] < cmax - 1 for k in deep):
        return None
    ok = 0
    for k in starts:
        t = raw[k].expandtabs(4)
        m = _rx66.search(t[base:])
        if m:
            col = base + m.end(1)
            if abs(col - cmax) <= 1:
                ok += 1
            continue
        if dw(t.strip()) <= 60 and k + 1 < n and ind[k + 1] > base:
            ok += 1
    if ok < 0.7 * len(starts):
        return None
    out = []
    for q, k in enumerate(starts):
        out.append((k, starts[q + 1] if q + 1 < len(starts) else n))
    return out


def first_word(x):
    w = x.split(" ", 1)[0]
    return 2 if _CJK_IN.match(w[:1]) and len(w) > 3 else dw(w)


def wrap_width(groups):
    pairs = [(dw(a), dw(a) + max(1, first_word(b))) for g in groups for a, b in zip(g, g[1:]) if first_word(b) <= 20]
    if len(pairs) < 3:
        return 0, 0
    ends = {}
    for a, b in pairs:
        ends[a] = ends.get(a, 0) + 1
        ends[b + 1] = ends.get(b + 1, 0) - 1
    best = W = run = 0
    for x in sorted(ends):
        run += ends[x]
        if run > best and x >= 30:
            best, W = run, x
    long = [g for g in groups if len(g) >= 3]
    whole = [len(g) for g in long if all(tight(a, b, W) for a, b in zip(g, g[1:]))]
    return W if (len(whole) >= 2 or whole and max(whole) >= 4) and len(whole) >= 0.3 * len(long) and best >= 0.3 * len(pairs) else 0, best / len(pairs)


def mid_sentence(a, b):
    if sentence_like(a) and a[-1:] not in ",;":
        return False
    return b[:1].islower() and not _NEUTRAL.match(b) or a[-1:] == "," or bool(_rx72.search(a) or _rx73.search(a)) or dw(a) >= 60 and b[:1] > "\u2e80"


_ENTRY = re.compile(r"\(?(?:\d{1,3}|[a-z]|[ivx]{2,5}|[\uac00-\ud558])\)\s|\d{1,3}\.\s|[%s]\s" % re.escape(BULLETS))


def goes_on(a, b, W, ww):
    room = (ww or W) - dw(a) - 1 - first_word(b)
    x, y = a.split(), b.split()
    if len(x) > 2 and x[:2] == y[:2] and (room >= 0 or not x[0].islower() or not _PLAIN.fullmatch(x[1])) or \
            len(x) > 3 and sum(1 for p, q in zip(x, y) if p == q) >= 0.5 * max(len(x), len(y)):
        return False
    code = [code_signs(t) == 2 and not prose_like(t) for t in (a, b)]
    if all(code) or any(code) and room >= 0 or not (re.search(r"\w", a) and re.search(r"\w", b)) or _COMMENT.match(a) and _COMMENT.match(b) or len(y) == 1 and a[-1:] in ":\uff1a" and _NEUTRAL.match(b):
        return False
    end, mid = sentence_like(a) and a[-1:] not in ",;", mid_sentence(a, b)
    if room >= 0 and (_ENTRY.match(b) or not (mid and (b[:1].islower() or a[-1:] == ",")) and _rx67.match(b) or _rx67.match(a) and _rx67.match(b) and a[-1:] != ","):
        return False
    if room < 0 or mid:
        return dw(a) >= (0.5 if mid else 0.6) * W
    new = b[:1].isupper() and not (len(y[0]) > 1 and y[0].isupper())
    return dw(a) >= 0.6 * W and not (new and room > (0.25 if end else 0.12) * W)


def carried(a, b, W):
    a, b = a.strip(), b.strip()
    return bool(_rx26.search(b)) and head_key(b) is None and goes_on(a, b, W, 0) and (not sentence_like(a) or a[-1:] in ",;") and \
        (not b[:1].isupper() or a[-1:] == "," or bool(_rx72.search(a) or _rx73.search(a)) or prose_like(a))


def flows(ls):
    w = [dw(x) for x in ls]
    if len(ls) < 2 or min(w[:-1]) < max(40, 0.6 * max(w)) or sum(1 for x in ls if re.search(r"[.,;:!?)](?:\s|$)", x)) < len(ls) / 3 or any(len(x.split()) < 5 and len(_LETTERS.findall(x)) < 12 for x in ls[:-1]):
        return False
    pairs = list(zip(ls, ls[1:]))
    return sum(1 for a, b in pairs if mid_sentence(a, b)) >= 0.5 * len(pairs) and all(goes_on(a, b, max(w), 0) for a, b in pairs)


def tight(a, b, W):
    return dw(a) <= W < dw(a) + 1 + first_word(b) and (first_word(b) <= 20 or dw(a) >= 0.6 * W)


def terms_apart(els):
    out = []
    for e in els:
        if e[0] == "pg" and len(e[1]) >= 3 and code_signs(e[1][0]) < 2:
            ind = [indent_of(x) for x in e[1]]
            if len(set(ind[1:])) == 1 and ind[1] >= ind[0] + 2 and dw(e[1][0].strip()) + 1 + first_word(e[1][1].strip()) <= 0.8 * (max(dw(x.rstrip()) for x in e[1][1:]) - ind[0]):
                out += [("pg", e[1][:1]), ("pg", e[1][1:])]
                continue
        out.append(e)
    return out


def unwrap_groups(els):
    els = terms_apart(els)
    widths, words = [], []
    for e in els:
        if e[0] == "pg" and len(e[1]) >= 2 and not all(KV_RE.match(x.strip()) for x in e[1]):
            for ln in e[1][:-1]:
                widths.append(dw(ln.strip()))
            words += [first_word(ln.strip()) for ln in e[1][1:]]
    wrapped = False
    W = 0
    if widths:
        sw = sorted(widths)
        W = sw[min(len(sw) - 1, int(0.95 * len(sw)))]
        near = sum(1 for x in widths if x >= 0.8 * W)
        wrapped = W >= 20 and near >= 0.55 * len(widths) and sorted(words)[len(words) // 2] <= 20
    maxw = max([dw(x.strip()) for e in els if e[0] == "pg" for x in e[1]] or [0])
    ww, share = wrap_width([[x.strip() for x in e[1]] for e in els if e[0] == "pg" and len({indent_of(x) for x in e[1]}) == 1])
    if W < 50 and (share < 0.7 or len(widths) < 6):
        wrapped = False
    out = []
    for e in els:
        if e[0] != "pg":
            out.append(e)
            continue
        ind = [indent_of(x) for x in e[1]]
        ls = [x.strip() for x in e[1]]
        ent = hanging_entries(e[1], ind)
        if ent:
            for a, b in ent:
                out.append(("p", glue(ls[a:b])))
            continue
        if len(ls) >= 3:
            base = min(ind)
            starts = [k for k in range(1, len(ls)) if ind[k] >= base + 2 and ind[k] > ind[k - 1]]
            if len(starts) >= 2 or (len(starts) == 1 and ind[0] >= base + 2):
                cut = [0] + starts
                for a, b in zip(cut, cut[1:] + [len(ls)]):
                    out.append(("p", glue(ls[a:b])))
                continue
        if len(ls) >= 2 and aligned_terms(e[1]):
            for x in ls:
                out.append(("p", x))
            continue
        if len(ls) >= 2 and all(_rx67.match(x) for x in ls) and \
                not all(dw(x) >= 0.8 * W for x in ls[:-1]):
            for x in ls:
                out.append(("p", x))
            continue
        code = sum(1 for x in ls if code_signs(x) == 2 and not prose_like(x)) >= max(2, 0.5 * len(ls))
        if not wrapped and not code and (fits_wrap(ls) or (len(ls) == 2 and two_line_wrap(ls, maxw)) or flows(ls) or
                            ww and len(ls) > 1 and all(tight(a, b, ww) for a, b in zip(ls, ls[1:])) and
                            (len(ls) > 2 or not sentence_like(ls[0]) and ls[0][-1:] != ":" and ls[1][:1].isalnum() and not ls[1][:1].isupper())):
            out.append(("p", glue(ls)))
            continue
        if not wrapped or len(ls) == 1:
            if len(ls) == 1 or wrapped:
                out.append(("p", glue(ls)))
            else:
                for x in ls:
                    out.append(("p", x))
            continue
        cur = [ls[0]]
        for k in range(1, len(ls)):
            if goes_on(ls[k - 1], ls[k], W, ww):
                cur.append(ls[k])
            else:
                out.append(("p", glue(cur)))
                cur = [ls[k]]
        out.append(("p", glue(cur)))
    return out


_CJK_IN = re.compile(r"[\u2e80-\u30ff\u3400-\u9fff\uf900-\ufaff\uff01-\uff60]")


def glue(lines):
    lines = [x.strip() for x in lines]
    text = "".join(lines)
    dense = 2 * len(_CJK_IN.findall(text)) > len(text) and text.count(" ") * 25 < len(text)
    out = ""
    for x in lines:
        out += " " + x if out and x and not (dense and (_CJK_IN.match(out[-1]) or _CJK_IN.match(x[0]) or out[-1] in "0123456789.," and x[0].isdigit())) else x
    return out


def squash(t):
    return _rx68.sub(" ", t).strip()


PLAIN_STOP_RE = _rx69


def body_like(e):
    if e[0] == "pg":
        if len(e[1]) >= 2 and all(KV_RE.match(x.strip()) for x in e[1]):
            return True
        if len(e[1]) == 1 and sentence_like(e[1][0]) and e[1][0].rstrip()[-1:] not in ";," and (len(e[1][0].split()) >= 5 or len(_LETTERS.findall(e[1][0])) >= 12):
            return True
        return sum(len(x.split()) for x in e[1]) >= 14 and (len(e[1]) == 1 and dw(e[1][0].strip()) >= 50 or
                                                           sum(dw(x.strip()) for x in e[1]) / len(e[1]) >= 28)
    return e[0] in ("li", "q", "code")


def lone_marks(els):
    ks = [k for k, e in enumerate(els) if e[0] not in ("blank", "endchunk")]
    seen = {}
    for a, k in enumerate(ks):
        e = els[k]
        if e[0] == "pg" and len(e[1]) == 1 and head_key(e[1][0]) and head_key(e[1][0])[0][0] == "mk":
            key, t, alone = head_key(e[1][0])[0], e[1][0].strip(), True
        elif e[0] == "li" and (e[2] == "num" or e[2] == "bullet" and e[3] in "\u25a1\u25cb\u25c7\u25e6\u3147\u2610\u25ab"):
            key, t, alone = (e[2], e[3] if e[2] == "bullet" else "", e[1]), e[3] + " " + e[4], e[5]
        else:
            continue
        nxt = els[ks[a + 1]] if a + 1 < len(ks) else ("",)
        body = nxt[0] in ("pg", "tbl", "code", "q") or nxt[0] == "li" and (nxt[2], nxt[3] if nxt[2] == "bullet" else "", nxt[1]) != key
        short = dw(t) <= 60 and (t[-1] in "?\uff1f" or not sentence_like(t) or key[0] == "mk")
        seen.setdefault(key, []).append((k, t, alone and body, short))
    for key, xs in seen.items():
        good = [x for x in xs if x[2] and x[3]]
        if len(good) >= 2 and len(good) >= 0.75 * len(xs) and (key[0] != "num" or any(x[1][-1] in "?\uff1f" for x in good)):
            for k, t, over, _ in xs:
                if over and dw(t) <= 76:
                    els[k] = ("h", ("dec", 1) if key[0] == "num" else ("mk", t[0]), t, "mark", 2)
    return els


def plain_headings(els):
    chunks = []
    cur = []
    for k, e in enumerate(els):
        if e[0] == "blank":
            continue
        if e[0] == "endchunk":
            if cur:
                chunks.append(cur)
            cur = []
            continue
        cur.append(k)
    if cur:
        chunks.append(cur)
    cand = []
    nbody = 0
    for ci, ks in enumerate(chunks):
        e0 = els[ks[0]]
        if body_like(e0) or len(ks) > 1:
            nbody += 1
        if len(ks) != 1 or e0[0] != "pg" or len(e0[1]) != 1 or ci + 1 >= len(chunks):
            continue
        t = e0[1][0].strip()
        if ci == 0 or dw(t) > 60 or len(t.split()) > 9 or len(t) < 2:
            continue
        if _rx70.search(t) or not t[0].isalnum() or _rx71.search(t) or sentence_like(t) or list_marker(t) or head_key(t) or PLAIN_STOP_RE.match(t):
            continue
        if t[0].islower() or _rx72.search(t) or \
                _rx73.search(t) or \
                not _rx26.search(t) or _rx74.search(t) or "  " in t or "\t" in e0[1][0]:
            continue
        if not body_like(els[chunks[ci + 1][0]]) or KV_RE.match(t):
            continue
        cand.append(ks[0])
    nshort = sum(1 for ks in chunks if len(ks) == 1 and els[ks[0]][0] == "pg" and len(els[ks[0]][1]) == 1
                 and dw(els[ks[0]][1][0].strip()) < 50 and not body_like(els[ks[0]])) - len(cand)
    nmarked = sum(1 for e in els if e[0] == "h")
    if len(cand) >= 2 and nshort <= 0.5 * len(chunks) and nmarked < 3:
        for k in cand:
            els[k] = ("h", ("plain2",), els[k][1][0].strip(), "plain2", 1)
    return els


def assemble(els):
    els = plain_headings(lone_marks(els))
    els = [("p", e[2]) if e[0] == "h" and not re.search(r"\w", e[2]) else e for e in els]
    els = unwrap_groups(els)
    for k, e in enumerate(els):
        if e[0] in ("blank", "endchunk"):
            continue
        if e[0] == "p" and k + 2 < len(els) and els[k + 1][0] == "endchunk" and els[k + 2][0] == "blank":
            t = e[1]
            over = sum(1 for x in els if x[0] == "h") >= 2
            if 2 <= len(t) and dw(t) <= 70 and not sentence_like(t) and not t.endswith((":", "：") if over and len(t.split()) >= 3 and (t[0] == "[") == (t[-1] == "]") and t[0] != "(" and
                                                                                     not _rx39.match(t) else (":", "：", ")", "]")) \
                    and list_marker(t) is None and head_key(t) is None and not _rx75.search(t) \
                    and (not _rx76.match(t) or over and not MAIL_KEY_RE.match(t) and len(t.split()) >= 4) \
                    and "http" not in t and "@" not in t \
                    and any(x[0] in ("pg", "p", "li", "tbl", "h") for x in els[k + 3:]):
                els[k] = ("h", ("plain",), t, "plain")
        break
    seq = [e for e in els if e[0] not in ("blank", "endchunk")]
    for a in range(len(seq)):
        e = seq[a]
        if e[0] == "h" and len(e) > 4 and e[4] == 1 and e[3] == "mark":
            b = a
            while b < len(seq) and seq[b][0] == "h" and len(seq[b]) > 4 and seq[b][1] == e[1] and seq[b][4] == 1:
                b += 1
            if b - a >= 3:
                for k in range(a, b):
                    seq[k] = ("li", 0, "num", "", seq[k][2], True)
    idx = 0
    res = []
    for e in els:
        if e[0] in ("blank", "endchunk"):
            res.append(e)
            continue
        res.append(seq[idx])
        idx += 1
    els = res
    k = 0
    while k < len(els):
        e = els[k]
        if e[0] == "h" and e[1][0] in ("chapter", "part", "book", "appendix", "section", "article") and \
                len(e[2].split()) <= 3 and not _rx77.search(e[2][5:]):
            j = k + 1
            while j < len(els) and els[j][0] in ("blank", "endchunk"):
                j += 1
            if j < len(els) and els[j][0] == "h" and els[j][1][0] in ("caps", "plain", "mk", "centre") and j - k <= 4:
                els[k] = (e[0], e[1], e[2] + " " + els[j][2]) + tuple(e[3:])
                del els[k + 1:j + 1]
        k += 1
    for e in els:
        if e[0] in ("blank", "endchunk"):
            continue
        if e[0] == "h" and e[1][0] in ("caps", "plain2", "under", "frame", "center") and \
                sum(1 for x in els if x[0] == "h" and x[1] == e[1]) >= 3:
            els[els.index(e)] = (e[0], ("doctitle",)) + tuple(e[2:])
        break
    stack = []
    levels = {}
    hs = [k for k, e in enumerate(els) if e[0] == "h"]
    for k in hs:
        key = els[k][1]
        if key in stack:
            del stack[stack.index(key) + 1:]
        else:
            stack.append(key)
        levels[k] = stack.index(key) + 1
    out = []
    lst_stack = []
    prev = None

    def emit(kind, s):
        nonlocal prev
        out.append((kind, s))

    for k, e in enumerate(els):
        t = e[0]
        if t in ("blank", "endchunk"):
            continue
        if t == "code" and lst_stack and indent_of(next(x for x in e[1] if x.strip())) > lst_stack[-1]:
            pad = "  " * len(lst_stack)
            emit("l", "\n".join(pad + x if x else "" for x in code_text(e[1]).split("\n")))
            continue
        if t != "li":
            lst_stack = []
        if t == "h":
            emit("h", "#" * min(6, levels[k]) + " " + squash(e[2]))
        elif t == "p":
            emit("p", re.sub(r"^(?=#{1,6}\s)", r"\\", squash(e[1])))
        elif t == "tbl":
            emit("t", rows_to_html(e[1]))
        elif t == "code":
            emit("c", code_text(e[1]))
        elif t == "q":
            paras, cur = [], []
            for ln in e[1]:
                body = _rx78.sub("", ln).strip()
                if body:
                    cur.append(body)
                else:
                    if cur:
                        paras.append(glue(cur))
                    cur = []
            if cur:
                paras.append(glue(cur))
            for p in paras:
                emit("p", "> " + squash(p))
        elif t == "li":
            indent, kind, lab, txt = e[1], e[2], e[3], squash(e[4])
            while lst_stack and indent < lst_stack[-1]:
                lst_stack.pop()
            if not lst_stack or indent > lst_stack[-1]:
                lst_stack.append(indent)
            lv = len(lst_stack) - 1
            pad = "  " * lv
            if kind == "bullet":
                line = pad + "- " + txt
            elif kind in ("num", "paren", "circ"):
                line = pad + (lab + " " if lab else "") + txt
                if not lab:
                    line = pad + txt
            else:
                line = pad + "- " + lab + " " + txt
            emit("l", line)
    md = []
    for kind, s in out:
        if kind == "l" and md and md[-1][0] == "l":
            md[-1] = ("l", md[-1][1] + "\n" + s)
        else:
            md.append((kind, s))
    return "\n\n".join(s for _, s in md).strip() + "\n"


def looks_markup(text):
    h = text[:400].lstrip("\ufeff \t\r\n")
    if _rx79.match(h):
        return True
    if h[:1] in "{[" and _rx80.match(h) and not re.match(r"\[[^\[\]{}\"]*[^\W\d_][^\[\]{}\"]*\][ \t]*(?:\n|$)", h):
        return True
    return False


def txt_to_md(text):
    if looks_markup(text):
        return ""
    lines = text.replace("\f", "\n").split("\n")
    if is_markdown(lines):
        return None
    return assemble(parse(text))
