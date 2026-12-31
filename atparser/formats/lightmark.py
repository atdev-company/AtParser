"""Converts light markup languages found in text files to Markdown."""
import re

_WORD_LT = re.compile(r"<(?=[A-Za-z/!?])(?![A-Za-z][A-Za-z0-9+.\-]{1,31}:[^\s<>]*>|[\w.+\-]+@[\w.\-]+>)")
_LIST = re.compile(r"(?:[-*+]|\d{1,9}[.)])[ \n]")


def _esc(x):
    return _WORD_LT.sub("&lt;", x)


def _span(x):
    x = " ".join(x.split())
    if not x:
        return ""
    n = max([len(m) for m in re.findall("`+", x)] or [0])
    f = "`" * (n + 1)
    return f + (" " + x + " " if x[0] == "`" or x[-1] == "`" else x) + f


def _code(lines, lang=""):
    while lines and not lines[0].strip():
        lines = lines[1:]
    while lines and not lines[-1].strip():
        lines = lines[:-1]
    if not lines:
        return ""
    lines = _dedent(lines)
    f = "`" * max([3] + [len(m.group(1)) + 1 for x in lines for m in [re.match(r"\s*(`{3,})", x)] if m])
    return "\n".join([f + re.sub(r"[^\w+#.\-].*", "", lang.strip().lower())] + lines + [f])


def _dedent(lines):
    n = min([len(x) - len(x.lstrip(" ")) for x in lines if x.strip()] or [0])
    return [x[n:] if x.strip() else "" for x in lines]


def _para(x):
    x = " ".join(x.split())
    return "\\" + x if re.match(r"#{1,6}(\s|$)", x) else x


def _comment(x):
    x = x.strip("\n")
    return "<!-- " + x.replace("--", "- -").strip() + " -->" if x.strip() else ""


def _quote(bl):
    return "\n".join(("> " + x).rstrip() for x in "\n\n".join(bl).split("\n")) if bl else ""


def _img(src, alt=""):
    alt = re.sub(r"[\[\]]", "", " ".join(alt.split()))
    src = src.strip()
    return "![%s](%s)" % (alt, "<" + src + ">" if re.search(r"[\s()]", src) else src)


def _link(text, url):
    text, url = " ".join(text.split()), url.strip()
    if not text or text == url or "mailto:" + text == url:
        return url[7:] if url.startswith("mailto:") else url
    return "[%s](%s)" % (text, "<" + url + ">" if re.search(r"[\s()]", url) else url)


def _item(mark, bl):
    pad, out = " " * (len(mark) + 1), ""
    for k, b in enumerate(x for x in bl if x):
        b = "\n".join(pad + x if x and n else x for n, x in enumerate(b.split("\n")))
        out += b if not k else ("\n" if _LIST.match(b) else "\n\n") + pad + b
    return (mark + " " + out).rstrip()


def _nest(ent):
    def level(k):
        d, o, items = ent[k][0], ent[k][1], []
        while k < len(ent) and ent[k][0] >= d and (ent[k][0] > d or ent[k][1] == o):
            if ent[k][0] > d:
                sub, k = level(k)
                items[-1][1].append(sub)
            else:
                items.append(("%d." % (len(items) + 1) if o else "-", list(ent[k][2])))
                k += 1
        return "\n".join(_item(*x) for x in items), k
    out, k = [], 0
    while k < len(ent):
        x, k = level(k)
        out.append(x)
    return "\n".join(out)


def _table(rows):
    from .text import _cell
    out = []
    for r in rows:
        r = [c if isinstance(c, tuple) else (c, 1, 1) for c in r]
        out.append("<tr>" + "".join("<td%s%s>%s</td>" % (' colspan="%d"' % w if w > 1 else "", ' rowspan="%d"' % h if h > 1 else "", _cell(c.strip()).replace("\n", " ")) for c, w, h in r) + "</tr>")
    return "\n".join(["<table>"] + out + ["</table>"]) if out else ""


def _raw(lines):
    return "\n".join(x if re.search("<pre", "".join(lines), re.I) else x.strip() for x in lines if x.strip())


def _in_cell(bl):
    out = []
    for b in bl:
        x = [y for y in b.split("\n") if not re.match(r"\s*(`{3,}|~{3,})", y)] if "```" in b else [b.replace("\n", "")] if b.startswith("<table>") else b.split("\n")
        out += [y.strip() for y in x if y.strip()]
    return "<br>".join(out)


def _wide(x):
    from .txtstruct import dw
    return x if x.isascii() else "".join(c if dw(c) < 2 else c + "\0" for c in x)


_GRID = re.compile(r"\+(?:[-=:]+\+)+$")


def grid_table(block, cell):
    g = [_wide(x) for x in block]
    w, h = max(map(len, g)), len(g)
    g = [x.ljust(w) for x in g]
    found, todo, done = {}, [(0, 0)], set()

    def box(t, l):
        for r in range(l + 1, w):
            if g[t][r] == "+":
                for b in range(t + 1, h):
                    c = g[b][r]
                    if c == "+" and g[b][l] == "+" and all(y in "-=+:" for y in g[b][l:r + 1]) and all(g[y][l] in "|+" for y in range(t, b + 1)):
                        return b, r
                    if c not in "|+":
                        break
            elif g[t][r] not in "-=:":
                break
        return None
    while todo:
        t, l = todo.pop()
        if (t, l) in done or t >= h - 1 or l >= w - 1:
            continue
        done.add((t, l))
        br = box(t, l)
        if br is None:
            continue
        found[t, l] = br
        todo += [(t, br[1]), (br[0], l)]
    if not found:
        return None
    ys, xs = sorted({t for t, _ in found} | {b for b, _ in found.values()}), sorted({l for _, l in found} | {r for _, r in found.values()})
    if sum((b - t) * (r - l) for (t, l), (b, r) in found.items()) != (h - 1) * (xs[-1] - xs[0]):
        return None
    rows = [[] for _ in ys[1:]]
    ny, nx = {y: k for k, y in enumerate(ys)}, {x: k for k, x in enumerate(xs)}
    for (t, l), (b, r) in sorted(found.items()):
        txt = _dedent([g[y][l + 1:r].replace("\0", "").rstrip() for y in range(t + 1, b)])
        rows[ny[t]].append((cell(txt), nx[r] - nx[l], ny[b] - ny[t]))
    return rows


def _cut(line, cols):
    x = _wide(line)
    return [(x[a:] if k + 1 == len(cols) else x[a:cols[k + 1][0]]).replace("\0", "").rstrip() for k, (a, _) in enumerate(cols)]


def _spans(rule, sign):
    return [(m.start(), m.end()) for m in re.finditer(re.escape(sign) + "+", rule)]


def simple_table(block, cell):
    top = _spans(block[0], "=")
    rows, raw = [], None

    def close(cols):
        if raw:
            parts = list(zip(*[_cut(x, cols) for x in raw]))
            at = [next(n for n, (a, _) in enumerate(top) if a >= c[0]) if c[0] > top[-1][0] or c[0] in [a for a, _ in top] else 0 for c in cols]
            rows.append([(cell(_dedent(list(p))), (at[n + 1] if n + 1 < len(at) else len(top)) - at[n], 1) for n, p in enumerate(parts)])
    for x in block[1:]:
        if re.fullmatch(r"=+( +=+)*", x):
            close(top)
            raw = None
        elif re.fullmatch(r"-+( +-+)*", x) and raw:
            close(_spans(x, "-"))
            raw = None
        elif not x.strip():
            if raw:
                raw.append("")
        elif raw and not _wide(x)[top[0][0]:top[0][1]].replace("\0", "").strip():
            raw.append(x)
        else:
            close(top)
            raw = [x]
    close(top)
    return rows


_RULE = re.compile(r" *-{2,}(?: +-{2,})+ *$")
_DRAWN = re.compile(r"^ {0,3}\+(?:[-=:]+\+)+[ \t]*$|^ *-{2,}(?: +-{2,})+ *$", re.M)


def _lines_cell(lines):
    out = [""]
    for x in _dedent(list(lines)):
        if not x.strip() or _LIST.match(x.strip() + " "):
            out.append("")
        out[-1] += " " + x.strip()
    return "<br>".join(x.strip() for x in out if x.strip())


def drawn_tables(src, md):
    if not _DRAWN.search(src):
        return src
    L = src.split("\n")
    shown = {k for t in md.parse(src) if t.map and t.type in ("fence", "code_block", "html_block") for k in range(*t.map)}
    out, i, n = [], 0, len(L)
    while i < n:
        x, got = L[i].rstrip(), None
        if i not in shown and _GRID.match(x.strip()) and (not out or not out[-1].strip()):
            j = i
            while j < n and L[j].strip()[:1] in ("+", "|"):
                j += 1
            rows = grid_table(_dedent([y.rstrip() for y in L[i:j]]), _lines_cell)
            got = rows and (rows, j)
        elif i not in shown and _RULE.match(x):
            got = _ruled(L, i, out)
        if got:
            if out and out[-1].strip():
                out.append("")
            out += _table(got[0]).split("\n")
            i = got[1]
            k = next((k for k in range(i, min(n, i + 2)) if L[k].strip()), n)
            m = re.match(r" {0,3}(?:Table)?: +(\S.*)$", L[k]) if k < n else None
            if m:
                out += ["", m.group(1)]
                i = k + 1
            elif k == i:
                out.append("")
            continue
        out.append(L[i])
        i += 1
    return "\n".join(out)


def _ruled(L, i, out):
    cols, n = _spans(L[i], "-"), len(L)
    k = len(out)
    while k and out[k - 1].strip() and not re.fullmatch(r" *-{3,} *", out[k - 1]) and len(out) - k < 6:
        k -= 1
    head, full = out[k:], bool(k and re.fullmatch(r" *-{3,} *", out[k - 1]))
    j, body, raw = i + 1, [], []
    while j < n and not _RULE.match(L[j]) and not (full and re.fullmatch(r" *-{3,} *", L[j])):
        if not L[j].strip():
            if head and not full:
                break
            if not L[j - 1].strip() and body:
                return None
            body.append(raw)
            raw = []
        else:
            raw.append(L[j])
        j += 1
    closed = j < n and L[j].strip()
    if not closed and not (head and not full):
        return None
    many = any(len(y) > 1 for y in body) or full
    body = [y for y in body + [raw] if y]
    rows = ([head] if head else []) + (body if many and len(body) > 1 or full else [[y] for r in body for y in r])
    if not rows or any(_wide(y)[a - 1:a] not in ("", " ", "\0") for r in rows for y in r for a, _ in cols[1:]):
        return None
    cells = [[_lines_cell(c) for c in zip(*[_cut(y, cols) for y in r])] for r in rows]
    if sum(sum(1 for c in r if c) > 1 for r in cells) < 0.5 * len(cells):
        return None
    if full:
        k -= 1
    del out[k:]
    return cells, j + 1 if closed else j


class _Marks:
    def __init__(self):
        self.kept = []

    def keep(self, x):
        self.kept.append(x)
        return "\0%d\0" % (len(self.kept) - 1)

    def back(self, s):
        while re.search(r"\0\d+\0", s):
            s = re.sub(r"\0(\d+)\0", lambda m: self.kept[int(m.group(1))], s)
        return s


def _pair(sign, out, s, wide=False):
    q = re.escape(sign)
    rx = r"%s(?=\S)((?:(?!%s).)+?)(?<=\S)%s" % (q, q, q) if wide else r"(?<![\w%s\\])%s(?=[^\s%s])((?:(?!%s).)*?[^\s%s]|[^\s%s])%s(?![\w%s])" % (q, q, q, q, q, q, q, q)
    return re.sub(rx, lambda m: out % m.group(1), s, flags=re.S)


_LINE = re.compile(r"([!-/:-@\[-`{-~])\1+$")
_ENUM = re.compile(r"(\(?)(#|\d{1,9}|[A-Za-z]|[ivxlcdm]{1,8}|[IVXLCDM]{1,8})([.)])( +|$)")
_BUL = re.compile(r"([-*+\u2022\u2023\u2043])( +|$)")
_FIELD = re.compile(r":(?![: ])((?:[^:\\\n]|\\.|:(?![ `]|$))+)(?<! ):(?: +|$)")
_OPT = re.compile(r"((?:-\w|--?[\w][\w-]*|/\w+)(?:[ =]?(?:<[^>]+>|[A-Za-z][\w-]*))?(?:, (?:-\w|--?[\w][\w-]*|/\w+)(?:[ =]?(?:<[^>]+>|[A-Za-z][\w-]*))?)*)(?:  +|$)")
_EXPL = re.compile(r"\.\.(?: +|$)")
_DIR = re.compile(r"((?:[A-Za-z][\w+.-]*:)?[A-Za-z][\w+.-]*) ?::(?: +|$)")
_TARGET = re.compile(r"_(`[^`]+`|(?:[^:\\]|\\.)+|_):(?: +|$)")
_SUBST = re.compile(r"\|([^|\n]+)\| +([\w-]+)::(?: +|$)")
_NOTE = re.compile(r"\[(\d+|#[\w.-]*|\*|[A-Za-z][\w.-]*)\](?: +|$)")
_ADMON = {"note": "Note", "warning": "Warning", "tip": "Tip", "hint": "Hint", "important": "Important", "caution": "Caution", "danger": "Danger", "attention": "Attention", "error": "Error",
          "seealso": "See also", "todo": "Todo", "versionadded": "Added in version", "versionchanged": "Changed in version", "deprecated": "Deprecated since version", "versionremoved": "Removed in version"}
_CODES = frozenset("code code-block sourcecode parsed-literal literal testcode testoutput prompt ipython doctest graphviz digraph graph productionlist uml mermaid jupyter-execute command-output".split())
_SILENT = frozenset("contents sectnum section-numbering default-role highlight tabularcolumns target-notes".split())
_HIDDEN = frozenset("role currentmodule py:currentmodule meta index raw".split())
_INNER = frozenset("only ifconfig container class rst-class cssclass compound tabs tab-set grid hlist glossary centered toggle details".split())
_CODE_ROLES = frozenset("code literal samp file command program option envvar kbd keyword token func function class meth method mod module attr attribute data const exc obj type member macro var makevar mimetype "
                        "regexp source src gh-file cmacro ctype cdata cfunc cls pyobj cmdoption cmake variable prop".split())


class _Rst:
    def __init__(self, text):
        self.text, self.lines = text, [x.expandtabs(8).rstrip() for x in text.split("\n")]
        self.styles, self.urls, self.titles, self.subs, self.anon, self.auto, self.depth = [], {}, {}, {}, [], 0, 0
        self.collect()

    def collect(self):
        L = self.lines
        for i, x in enumerate(L):
            m = re.match(r"\s*(?:\.\. (?=[_|])|(__) +(?=\S))", x)
            if not m:
                continue
            ind, rest = len(x) - len(x.lstrip()), x[m.end():]
            if m.group(1):
                self.anon.append(rest)
                continue
            more, k = [], i + 1
            while k < len(L) and L[k].strip() and len(L[k]) - len(L[k].lstrip()) > ind:
                more.append(L[k].strip())
                k += 1
            t, u = _TARGET.match(rest), _SUBST.match(rest)
            if t:
                url = "".join([rest[t.end():].strip()] + more)
                if not url:
                    while k < len(L) and (not L[k].strip() or L[k].startswith(".. _")):
                        k += 1
                    k += k + 2 < len(L) and bool(_LINE.match(L[k])) and L[k][0] == L[k + 2][:1]
                    if k + 1 < len(L) and _LINE.match(L[k + 1]) and not _LINE.match(L[k]):
                        self.titles[self.name(t.group(1).strip("`"))] = L[k].strip()
                elif t.group(1) == "_":
                    self.anon.append(url)
                else:
                    self.urls[self.name(t.group(1).strip("`").replace("\\", ""))] = url
            elif u:
                arg, alt = rest[u.end():].strip(), next((y[5:].strip() for y in more if y.startswith(":alt:")), "")
                tgt = next((y[8:].strip() for y in more if y.startswith(":target:")), "")
                if u.group(2) == "image":
                    arg = _img(arg, alt or u.group(1))
                    self.subs[u.group(1).lower()] = ("img", arg, tgt)
                elif u.group(2) in ("replace", "unicode"):
                    arg = " ".join([arg] + more)
                    if u.group(2) == "unicode":
                        arg = re.sub(r"\s*(?:0x|x|\\x|U\+|u|\\u|&#x)([0-9A-Fa-f]{2,6});?\s*", lambda c: chr(min(int(c.group(1), 16), 0x10FFFF)), arg.split(" .. ")[0])
                    self.subs[u.group(1).lower()] = ("text", arg, "")

    @staticmethod
    def name(x):
        return " ".join(x.lower().split())

    def to(self, x, deep=0):
        u = self.urls.get(self.name(x))
        return self.to(u[:-1].strip("`"), deep + 1) if u and u.endswith("_") and not re.search(r"[/:]", u) and deep < 9 else u

    def inline(self, s):
        M = _Marks()
        keep = M.keep

        def ref(m):
            x, anon = m.group(1), m.group(2) == "__"
            u = re.fullmatch(r"(.*?)\s*<([^<>]+)>", x, re.S)
            if u:
                url = re.sub(r"\s+", "", u.group(2))
                url = self.to(url[:-1]) or url if url.endswith("_") and "/" not in url else url
                if u.group(1):
                    self.urls.setdefault(self.name(u.group(1)), url)
                return keep(_link(_esc(u.group(1) or url), url))
            url = self.anon.pop(0) if anon and self.anon else self.to(x)
            return keep(_link(_esc(x), url)) if url else keep(_esc(x))

        def role(m):
            r, x = (m.group(1) or m.group(4)).split(":")[-1].lower(), m.group(2) if m.group(1) else m.group(3)
            t = re.fullmatch(r"(.*?)\s*<([^<>]*)>", x, re.S)
            if r in ("math", "eq"):
                return keep("$" + " ".join(x.split()) + "$") if r == "math" else keep("(" + x + ")")
            if r in ("sup", "superscript", "sub", "subscript"):
                return keep("<%s>%s</%s>" % (r[:3], _esc(x), r[:3]))
            if r in ("strong", "emphasis", "guilabel", "menuselection"):
                return keep(("*%s*" if r == "emphasis" else "**%s**") % _esc(re.sub(r"&(?=\w)", "", x.replace("-->", "\u2192"))))
            if r in ("pep", "rfc"):
                return keep(_esc(t.group(1)) if t else r.upper() + " " + x)
            if t and t.group(1):
                return keep(_link(_esc(t.group(1)), t.group(2)) if re.match(r"(https?|ftp|mailto):", t.group(2)) else _span(t.group(1)) if r in _CODE_ROLES else _esc(t.group(1)))
            if r in _CODE_ROLES:
                x = x.lstrip("!")
                return keep(_span(x[1:].split(".")[-1] if x[:1] == "~" else x))
            if r in ("ref", "numref") and self.name(x) in self.titles and self.depth < 5:
                self.depth += 1
                x = self.inline(self.titles[self.name(x)])
                self.depth -= 1
                return keep(x)
            x = x.strip("<>") if t else x.lstrip("!~") if r not in ("title", "cite") else x
            return keep(_span(x) if re.fullmatch(r"[\w.:\-]+(?:\(\))?", x) and re.search(r"[_(]|\w[.:]\w|^[A-Z][A-Z\d]+$", x) and r not in ("ref", "doc", "term", "cite") else _esc(x))

        def sub(m):
            got = self.subs.get(m.group(1).lower())
            if not got:
                return m.group(0)
            kind, x, tgt = got
            tgt = (self.to(tgt[:-1].strip("`")) or tgt) if tgt.endswith("_") else tgt
            if kind == "text" and self.depth < 5:
                self.depth += 1
                x = self.inline(x)
                self.depth -= 1
            tgt = tgt or (self.to(m.group(1)) if m.group(2) else "")
            return keep("[%s](%s)" % (x, tgt) if tgt else x)
        s = re.sub(r"\0", "", s)
        s = re.sub(r"(?<![\w`\\])``(?=\S)(.+?)(?<=\S)``(?![\w`])", lambda m: keep(_span(m.group(1))), s, flags=re.S)
        s = re.sub(r"\\ ", "\0-\0", s)
        s = re.sub(r"(?<![\w`\\]):([A-Za-z][\w:.+-]*):`((?:[^`\\]|\\.)+)`|(?<![\w`\\])`((?:[^`\\]|\\.)+)`:([A-Za-z][\w:.+-]*):", role, s, flags=re.S)
        s = re.sub(r"(?<![\w`\\:])_?`(?!\s)([^`]+?)`(__?)(?!\w)", ref, s, flags=re.S)
        s = re.sub(r"(?<![\w`\\])_`([^`]+)`", lambda m: _esc(m.group(1)), s)
        s = re.sub(r"(?<![\w\\|])\|(?!\s)([^|\n]+?)(?<!\s)\|(__?)?(?!\w)", sub, s)
        s = re.sub(r"\[(\d+|#[\w.-]*|\*|[A-Za-z][\w.-]*)\]_(?!\w)", lambda m: keep("[%s]" % self.note(m.group(1), True)), s)
        s = re.sub(r"(?<![\w`\\/.@:-])([A-Za-z0-9](?:[\w.+-]*[A-Za-z0-9])?)(__?)(?![\w`/])", lambda m: keep(_link(m.group(1), self.to(m.group(1)))) if self.to(m.group(1)) else m.group(0), s)
        s = re.sub(r"(?<!`)`(?!\s)([^`]+?)`(?!`)", lambda m: keep(_span(m.group(1))), s, flags=re.S)
        s = re.sub(r"\\([^\w\s*`\\#<>\[\]])", r"\1", s)
        return M.back(_esc(s)).replace("\0-\0", "")

    def note(self, x, use):
        if x[0] != "#":
            return x
        if x == "#":
            self.auto += 1
            return "%d" % self.auto if use else "#"
        return x[1:]

    def level(self, style):
        if style not in self.styles:
            self.styles.append(style)
        return min(self.styles.index(style) + 1, 6)

    def md(self):
        return "\n\n".join(self.blocks(self.lines))

    @staticmethod
    def gather(L, k):
        j = k
        while j < len(L) and (not L[j].strip() or L[j][0] == " "):
            j += 1
        while j > k and not L[j - 1].strip():
            j -= 1
        return _dedent(L[k:j]), j

    def items(self, L, i, rx):
        out, sign = [], None
        while i < len(L):
            m = rx.match(L[i])
            if not m or sign not in (None, self.sign(m)):
                break
            sign, w, j = self.sign(m), m.end() if L[i][m.end():] else m.end() + 1, i + 1
            body = [L[i][m.end():]]
            while j < len(L) and (not L[j].strip() or L[j][0] == " " or L[j - 1].strip() and not rx.match(L[j]) and not self.starts(L, j)):
                body.append(re.sub(r"^ {0,%d}" % w, "", L[j]))
                j += 1
            out.append((m, body))
            i = j
        return out, i

    @staticmethod
    def sign(m):
        if m.re is not _ENUM:
            return m.group(1) if m.re is _BUL else ""
        x = m.group(2)
        return m.group(1), "1" if x == "#" or x.isdigit() else "a" if x.islower() else "A", m.group(3)

    @staticmethod
    def starts(L, j):
        x = L[j]
        return bool(_BUL.match(x) or _ENUM.match(x) or _EXPL.match(x) or _LINE.match(x) or j + 1 < len(L) and _LINE.match(L[j + 1]))

    def cell(self, lines):
        return _in_cell(self.blocks(lines))

    @staticmethod
    def lead(mark, bl):
        plain = bl and not _LIST.match(bl[0]) and not re.match(r"```|<|>|#|\$\$|!\[", bl[0])
        return [mark + " " + bl[0]] + bl[1:] if plain else [mark] + bl

    def blocks(self, L):
        out, i, n = [], 0, len(L)
        while i < n:
            x, nxt = L[i], L[i + 1] if i + 1 < n else ""
            if not x.strip():
                i += 1
                continue
            m = _EXPL.match(x)
            if m or re.match(r"__ +\S", x):
                body, j = self.gather(L, i + 1) if x[2:].strip() or nxt.strip() else ([], i + 1)
                bl = self.explicit(x[m.end():], body) if m else []
                if bl and out and bl[0][:3] == "- |" == out[-1][:3]:
                    out[-1] += "\n" + bl.pop()
                out += bl
                i = j
                continue
            if _LINE.match(x) and x != "::":
                t = nxt.strip()
                if t and i + 2 < n and _LINE.match(L[i + 2]) and L[i + 2][0] == x[0] and abs(len(L[i + 2]) - len(x)) < 3 and not _LINE.match(t):
                    out.append("#" * self.level((x[0], 2)) + " " + self.inline(t))
                    i += 3
                    continue
                if len(x) >= 4 and not t:
                    out.append("---")
                    i += 1
                    continue
            if x[0] != " " and _LINE.match(nxt) and nxt != "::" and (len(nxt) >= 4 or len(nxt) >= len(_wide(x))) and not _LINE.match(x):
                out.append("#" * self.level((nxt[0], 1)) + " " + self.inline(x))
                i += 2
                continue
            if _GRID.match(x):
                j = i
                while j < n and L[j][:1] in ("+", "|"):
                    j += 1
                rows = grid_table(L[i:j], self.cell)
                out.append(_table(rows) if rows else _code(L[i:j]))
                i = j
                continue
            if re.fullmatch(r"=+( +=+)+", x):
                j, seen = i + 1, 0
                while j < n:
                    if re.fullmatch(r"=+( +=+)*", L[j]):
                        seen += 1
                        if seen == 2 or j + 1 == n or not L[j + 1].strip():
                            break
                    j += 1
                if j < n:
                    out.append(_table(simple_table(L[i:j + 1], self.cell)))
                    i = j + 1
                    continue
            if _BUL.match(x):
                it, i = self.items(L, i, _BUL)
                out.append("\n".join(_item("-", self.blocks(b)) for _, b in it))
                continue
            m = _ENUM.match(x)
            if m and (not nxt.strip() or nxt[0] == " " or _ENUM.match(nxt)) and (m.group(2) == "#" or m.group(2).isdigit() or m.group(2) in "aAiI"):
                it, i = self.items(L, i, _ENUM)
                out.append(self.numbered(it))
                continue
            if _FIELD.match(x) or _OPT.match(x) and (nxt[:1] == " " or x[_OPT.match(x).end():]):
                opt = not _FIELD.match(x)
                it, i = self.items(L, i, _OPT if opt else _FIELD)
                out.append("\n".join(_item("-", self.lead(_span(m.group(1)) if opt else "**" + self.inline(m.group(1).rstrip(":")) + "**:", self.blocks(_dedent(b[:1]) + _dedent(b[1:])))) for m, b in it
                                     if opt or b[0].strip() or len(b) > 1 or not re.match("orphan|nosearch|nocomments|tocdepth", m.group(1))))
                continue
            if x.startswith(">>> "):
                j = i
                while j < n and L[j].strip():
                    j += 1
                out.append(_code(L[i:j], "python"))
                i = j
                continue
            if re.match(r"\|( |$)", x):
                j, lines = i, []
                while j < n and re.match(r"\|( |$)| +\S", L[j]):
                    if L[j][0] == "|":
                        lines.append(L[j][1:].strip())
                    else:
                        lines[-1] += " " + L[j].strip()
                    j += 1
                out.append("  \n".join(self.inline(y) for y in lines if y))
                i = j
                continue
            if x[0] == " ":
                body, i = self.gather(L, i)
                bl = self.blocks(body)
                out += bl if all(_LIST.match(b) or b[:3] in ("```", "<ta") or b[:2] == "![" for b in bl) else [_quote(bl)]
                continue
            if nxt[:1] == " " and nxt.strip() and not x.endswith("::") and len(_wide(x)) < 72:
                it = []
                while i + 1 < n and L[i].strip() and L[i][0] != " " and L[i + 1][:1] == " " and L[i + 1].strip() and not self.starts(L, i) and not _FIELD.match(L[i]):
                    term, (body, i) = L[i], self.gather(L, i + 1)
                    t = re.split(r" +: +", term, maxsplit=1)
                    it.append(_item("-", self.lead("**" + self.inline(t[0].rstrip(":")) + "**" + (" (" + self.inline(t[1]) + ")" if len(t) > 1 else "") + ":", self.blocks(body))))
                    while i < n and not L[i].strip():
                        i += 1
                if it:
                    out.append("\n".join(it))
                    continue
            j = i
            while j < n and L[j].strip() and not (j > i and (_EXPL.match(L[j]) and _DIR.match(L[j][3:]) or L[j][0] == " " and _BUL.match(L[j].strip()))):
                j += 1
            t, i = " ".join(y.strip() for y in L[i:j]), j
            code = t.endswith("::")
            if code:
                t = t[:-2].rstrip() + ("" if t[-3:-2] in ("", " ") else ":")
            if t:
                out.append(_para(self.inline(t)))
            if code:
                while j < n and not L[j].strip():
                    j += 1
                if j < n and L[j][0] == " ":
                    body, i = self.gather(L, j)
                    out.append(_code(body))
                elif j < n and re.match(r"[!-/:-@\[-`{-~]", L[j]):
                    i, c = j, L[j][0]
                    while j < n and L[j][:1] == c:
                        j += 1
                    out.append(_code(L[i:j]))
                    i = j
        return [b for b in out if b]

    def numbered(self, it):
        out = []
        for k, (m, b) in enumerate(it):
            x, plain = m.group(2), not m.group(1)
            bl = self.blocks(b)
            if x == "#" or x.isdigit() and plain:
                out.append(_item("%s%s" % (k + 1 if x == "#" else x, m.group(3)), bl))
            else:
                out.append(_item("-", self.lead(m.group(1) + x + m.group(3), bl)))
        return "\n".join(out)

    def explicit(self, first, body):
        t = _TARGET.match(first)
        if t:
            name = t.group(1).strip("`").replace("\\", "")
            url = "".join([first[t.end():].strip()] + [y.strip() for y in body])
            used = name == "_" or not re.match(r"[a-z]+:", url) or re.search(re.escape(name).replace("\\ ", r"\s+") + r"(`_|_\b)", self.text, re.I)
            return [] if used else ["[%s]: %s" % (name, url)]
        m = _SUBST.match(first)
        if m:
            if len(re.findall(re.escape("|" + m.group(1) + "|"), self.text)) > 1:
                return []
            kind, x, _ = self.subs.get(m.group(1).lower(), ("", " ".join([first[m.end():]] + [y.strip() for y in body]), ""))
            note = first.split(" .. ")[1:] if m.group(2) == "unicode" else []
            return ["- |%s|: %s%s" % (m.group(1), x if kind == "img" else _esc(x), " (%s)" % note[0].strip() if note else "")]
        m = _NOTE.match(first)
        if m:
            return self.lead("[%s]" % self.note(m.group(1), False), self.blocks([first[m.end():]] + body))
        m = _DIR.match(first)
        if m:
            return self.directive(m.group(1).lower(), first[m.end():].strip(), body)
        return [_comment("\n".join([first] + body))]

    def options(self, body):
        opt, k = {}, 0
        while k < len(body) and _FIELD.match(body[k]):
            m, v = _FIELD.match(body[k]), []
            v.append(body[k][m.end():])
            k += 1
            while k < len(body) and body[k][:1] == " " and body[k].strip():
                v.append(body[k].strip())
                k += 1
            opt[m.group(1).lower()] = " ".join(v).strip()
        return opt, body[k:]

    def directive(self, name, first, body):
        if name in _SILENT:
            return []
        if name in _HIDDEN and (name != "raw" or first.lower() not in ("", "html")):
            return [_comment("\n".join([name + ":: " + first] + body))]
        short = name.split(":")[-1]
        opt, rest = self.options(body)
        cap = [_para(self.inline(opt["caption"]))] if opt.get("caption") else []
        if name in _CODES:
            lang = first.split()[0] if first else {"ipython": "python", "testcode": "python", "doctest": "python", "graphviz": "dot", "digraph": "dot"}.get(name, "")
            return cap + [_code(rest, lang)]
        if name in ("math", "displaymath"):
            return ["$$\n" + "\n".join(y for y in [first] + rest if y.strip()) + "\n$$"]
        if name == "raw":
            return [_raw(rest)]
        if name in ("include", "literalinclude", "mdinclude"):
            return cap + [_link(first, first)] if first else cap
        if short in _ADMON or name == "admonition":
            vers = name.startswith(("version", "deprec"))
            mark = _ADMON.get(short) or self.inline(first)
            if vers:
                v, _, first = first.partition(" ")
                mark += " " + v
            opt, rest = self.options(body)
            bl = self.blocks([first if name != "admonition" else ""] + rest)
            return self.lead("**" + mark + (":" if bl else "") + "**", bl)
        k, arg = 0, [first] if first else []
        if not opt and arg:
            while k < len(rest) and rest[k].strip() and not _FIELD.match(rest[k]):
                arg.append(rest[k].strip())
                k += 1
            opt, rest = self.options(rest[k:])
        a = " ".join(arg)
        if name in ("image", "figure", "thumbnail"):
            pic = _img("".join(arg), opt.get("alt", ""))
            to = opt.get("target", "")
            to = (self.to(to[:-1].strip("`")) or "") if to.endswith("_") else to
            return ["[%s](%s)" % (pic, to) if to else pic] + self.blocks(rest)
        if name == "list-table":
            rows = []
            for _, b in self.items(rest, next((q for q, y in enumerate(rest) if y.strip()), 0), _BUL)[0]:
                s = next((q for q, y in enumerate(b) if y.strip()), 0)
                rows.append([self.cell(c) for _, c in self.items(b, s, _BUL)[0]])
            w = max([len(r) for r in rows] or [0])
            return ([_para(self.inline(a))] if a else []) + ([_table([r + [""] * (w - len(r)) for r in rows])] if w else self.blocks(rest))
        if name == "csv-table":
            import csv
            d = {"tab": "\t", "space": " "}.get(opt.get("delim", ","), opt.get("delim", ",")[:1] or ",")
            src = ([opt["header"]] if opt.get("header") else []) + [y for y in rest if y.strip()]
            rows = [[self.cell(c.split("\n")) for c in r] for r in csv.reader(src, delimiter=d, skipinitialspace=True)]
            w = max([len(r) for r in rows] or [0])
            return ([_para(self.inline(a))] if a else []) + ([_link(opt["file"], opt["file"])] if opt.get("file") else []) + [_table([r + [""] * (w - len(r)) for r in rows])]
        if name in ("toctree", "autosummary"):
            ent = [y.strip() for y in rest if y.strip()]
            return cap + ["\n".join("- " + (_span(y) if name != "toctree" else _esc(re.sub(r"\s*<[^<>]*>$", "", y) or y)) for y in ent)]
        if name in ("epigraph", "highlights", "pull-quote"):
            return [_quote(self.blocks([first] + body))]
        if name in ("rubric", "topic", "sidebar", "tab", "tab-item", "dropdown", "card", "grid-item-card", "collapse", "group-tab", "code-tab", "table", "centered"):
            t = self.inline(a)
            return ([_para(t) if name == "table" else "**" + t + "**"] if a else []) + (self.blocks(rest) if name != "code-tab" else [_code(rest, first.split()[0] if first else "")])
        if name in _INNER or name.endswith(("-grid", "-set")):
            return self.blocks(rest if name in ("only", "ifconfig", "container", "class", "rst-class", "cssclass") or not a else [a, ""] + rest)
        if name.startswith("auto") or short in ("function", "method", "classmethod", "staticmethod", "class", "exception", "attribute", "property", "data", "module", "describe", "object", "option", "cmdoption",
                                                "envvar", "program", "confval", "setting", "macro", "type", "member", "var", "struct", "enum", "enumerator", "directive", "command", "decorator", "py", "namespace"):
            return [_span(y) for y in arg] + self.blocks(rest)
        return ([_para(self.inline(a))] if a else []) + (["\n".join("- **%s**: %s" % (k, self.inline(v)) for k, v in opt.items() if v)] if opt else []) + self.blocks(rest)


_A_NAMED = {"nbsp": "\u00a0", "empty": "", "blank": "", "sp": " ", "zwsp": "", "wj": "", "apos": "'", "quot": '"', "lt": "<", "gt": ">", "amp": "&", "plus": "+", "asterisk": "*", "startsb": "[",
            "endsb": "]", "vbar": "|", "caret": "^", "tilde": "~", "backslash": "\\", "backtick": "`", "two-colons": "::", "two-semicolons": ";;", "cpp": "C++", "pp": "++", "ldquo": "\u201c",
            "rdquo": "\u201d", "lsquo": "\u2018", "rsquo": "\u2019", "deg": "\u00b0", "brvbar": "\u00a6", "shy": ""}
_A_HEAD = re.compile(r"(={1,6})[ \t]+(\S.*?)(?:[ \t]+=+)?$")
_A_DELIM = re.compile(r"(-{4,}|\.{4,}|={4,}|\*{4,}|_{4,}|\+{4,}|/{4,}|--|`{3,}|[|,:!]={3,})(?P<lang>(?<=```)\w+)?$")
_A_LIST = re.compile(r"\s*(?:(?P<u>\*{1,6}|-|\u2022)|(?P<o>\.{1,6}|\d{1,4}\.|[A-Za-z]\.|[ivx]{1,5}\)|<(?:\d+|\.)>))[ \t]+(?P<t>\S.*)$")
_A_TERM = re.compile(r"\s*(?P<t>\S.*?|\S)(?P<d>:{2,4}|;;)(?:[ \t]+(?P<r>.*))?$")
_A_ATTR = re.compile(r":(!?[\w][\w-]*!?):(?:[ \t]+(.*))?$")
_A_BLOCK = re.compile(r"\[(?!\[)(.*)\]$")
_A_MACRO = re.compile(r"([a-z][\w-]*)::(\S*?)\[(.*)\]$")
_A_ADMON = re.compile(r"(NOTE|TIP|IMPORTANT|WARNING|CAUTION):[ \t]+(?=\S)")
_A_SPEC = re.compile(r"(?:^|(?<=\s))(?:(\d*)(?:\.(\d+))?([*+]))?(?:[<^>](?:\.[<^>])?|\.[<^>])?([a-demshlv])?\Z")


class _Adoc:
    def __init__(self, text):
        self.lines = [x.expandtabs(8).rstrip() for x in text.split("\n")]
        self.attr, self.names, self.notes = dict(_A_NAMED), {}, []
        for i, x in enumerate(self.lines):
            m = re.match(r"\[(?:\[([^\],]+)(?:,.*)?\]|#([^\],.%]+).*)\]$", x)
            if m:
                for y in self.lines[i + 1:i + 4]:
                    h = _A_HEAD.match(y) or re.match(r"(\.)([^\s.].*)", y)
                    if h:
                        self.names[m.group(1) or m.group(2)] = h.group(2)
                        break

    def md(self):
        out = self.blocks(self.lines, True)
        return "\n\n".join(out + ["[%d] %s" % (k + 1, x) for k, x in enumerate(self.notes)])

    def inline(self, s):
        M = _Marks()
        keep = M.keep

        def link(m):
            url, t = m.group(1), re.split(r"(?<!\\),(?=\s*\w+=)", m.group(2))[0].strip().strip('"').rstrip("^").replace("\\]", "]")
            return keep(_link(self.inline(t) if t else url, url))

        def note(m):
            self.notes.append(self.inline(m.group(1)))
            return keep("[%d]" % len(self.notes))

        def macro(m):
            n, target, t = m.group(1), m.group(2), m.group(3)
            if n in ("stem", "latexmath", "asciimath"):
                return keep("$" + t + "$")
            if n == "image":
                return keep(_img(self.sub(target), "" if re.match(r"\w+=", t) else t.split(",")[0].strip('"')))
            if n == "xref":
                return keep(self.inline(t) if t else self.title(target))
            if n in ("kbd", "btn"):
                return keep("**" + t + "**")
            if n == "menu":
                return keep("**" + " \u2192 ".join([target] + [y.strip() for y in t.split(">") if y.strip()]) + "**")
            if n == "pass":
                return keep(t)
            if n in ("anchor", "indexterm", "icon"):
                return ""
            return keep(_link(self.inline(t.split(",")[0]) if t else target, target)) if n == "link" else m.group(0)
        s = s.replace("\0", "")
        s = re.sub(r"\+\+\+(.+?)\+\+\+", lambda m: keep(m.group(1)), s)
        s = re.sub(r"\+\+(?=[^\s+])(.+?)(?<=[^\s+])\+\+", lambda m: keep(_esc(m.group(1))), s)
        s = re.sub(r"\"`(?=\S)(.+?)(?<=\S)`\"", "\u201c\\1\u201d", s)
        s = re.sub(r"'`(?=\S)(.+?)(?<=\S)`'", "\u2018\\1\u2019", s)
        s = re.sub(r"(?<!\\)(?:``(?=\S)(.+?)(?<=\S)``|(?<![\w`])`(?=\S)([^`]*?)(?<=\S)`(?![\w`]))", lambda m: keep(_span(self.sub(re.sub(r"^\+(.+)\+$", r"\1", m.group(1) or m.group(2))))), s, flags=re.S)
        s = re.sub(r"(?<![\w+\\])\+(?=[^\s+])([^+]*?)(?<=\S)\+(?![\w+])", lambda m: keep(_span(self.sub(m.group(1)))), s)
        s = self.sub(s)
        s = re.sub(r"footnote:[\w-]*\[((?:[^\[\]]|\[[^\]]*\])+)\]", note, s)
        s = re.sub(r"(?:\blink:)?((?:https?|ftp|irc|mailto):[^\s\[\]<>]+)\[((?:[^\]\\]|\\.)*)\]", link, s)
        s = re.sub(r"<((?:https?|ftp)://[^\s<>]+)>", r"\1", s)
        s = re.sub(r"(?<![\w:])(stem|latexmath|asciimath|image|xref|kbd|btn|menu|pass|anchor|indexterm|icon|link):([^\s\[\]:]*)\[((?:[^\]\\]|\\.)*)\]", macro, s)
        s = re.sub(r"<<([^<>,]+)(?:,([^<>]*))?>>", lambda m: keep(self.inline(m.group(2).strip()) if m.group(2) else self.title(m.group(1))), s)
        s = re.sub(r"\[\[[^\[\]]+\]\]|\(\(\(.*?\)\)\)", "", s)
        s = re.sub(r"\(\(([^()]+)\)\)", r"\1", s)
        s = re.sub(r"\[[^\[\]]*\](?=#\S)", "", s)
        s = _pair("**", "\1%s\1", _pair("*", "\1%s\1", s) if "*" in s else s, True)
        s = _pair("__", "\2%s\2", _pair("_", "\2%s\2", s) if "_" in s else s, True)
        s = _pair("##", "%s", _pair("#", "%s", s), True) if "#" in s else s
        s = re.sub(r"\^(\S[^\^]*?)\^", lambda m: keep("<sup>") + m.group(1) + keep("</sup>"), s)
        s = re.sub(r"(?<!~)~(\S[^~]*?)~(?!~)", lambda m: keep("<sub>") + m.group(1) + keep("</sub>"), s)
        s = re.sub(r"\\(?=[*_`#^~{\[<+\\])", "", s)
        return M.back(_esc(s).replace("\1", "**").replace("\2", "*"))

    def sub(self, s):
        return re.sub(r"(?<!\\)\{([\w][\w-]*)\}", lambda m: self.attr.get(m.group(1).lower(), m.group(0)), s) if "{" in s else s

    def title(self, x):
        x = x.split("#")[-1] or x
        return self.inline(self.names[x]) if x in self.names else _esc(x.strip("_").replace("_", " ") if x[:1] == "_" else x)

    def blocks(self, L, top=False):
        out, i, own = [], 0, None
        while i < len(L):
            i, bl, own = self.block(L, i, own, top)
            out += bl
        return [b for b in out if b]

    def style(self, own):
        title, pos, named = "", [], {}
        for k, x in own or []:
            if k == "t":
                title = self.inline(x)
                continue
            for n, y in enumerate(re.findall(r'(?:[^,"]|"[^"]*")+', x)):
                m = re.match(r'\s*([\w-]+)\s*=\s*"?(.*?)"?\s*$', y)
                if m:
                    named[m.group(1).lower()] = m.group(2)
                else:
                    pos.append(y.strip().strip('"'))
                    for o in re.findall(r"%(\w+)", y):
                        named["options"] = named.get("options", "") + "," + o
        st = re.match(r"[\w-]*", pos[0]).group(0) if pos else ""
        return title, st, pos[1:], named

    def block(self, L, i, own, top=False):
        x, n = L[i], len(L)
        if not x.strip():
            return i + 1, [], own
        nxt = L[i + 1] if i + 1 < n else ""
        m = _A_DELIM.match(x)
        if m:
            end = next((k for k in range(i + 1, n) if L[k] == x or m.group("lang") and L[k] == m.group(1)), None)
            if end is not None:
                return end + 1, self.fenced(m.group(1), L[i + 1:end], own, m.group("lang") or ""), None
            if x[0] in "-*_'" and len(x) > 3:
                return i + 1, [], own
        if x.startswith("//") and not x.startswith("///"):
            k = i
            while k < n and L[k].startswith("//") and not L[k].startswith("///"):
                k += 1
            return k, [_comment("\n".join(y[2:] for y in L[i:k]))], own
        m = _A_ATTR.match(x)
        if m:
            v, k = m.group(2) or "", i + 1
            while re.search(r" [\\+]$", v) and k < n:
                v = v[:-1] + L[k].strip()
                k += 1
            if "!" not in m.group(1):
                self.attr[m.group(1).lower()] = self.sub(v)
            return k, [], own
        m = _A_MACRO.match(x)
        if m:
            name, target, t = m.group(1), self.sub(m.group(2)), m.group(3)
            if name in ("ifdef", "ifndef", "ifeval", "endif", "toc"):
                return i + 1, [_para(self.inline(t))] if t and name in ("ifdef", "ifndef") else [], own
            if name == "include":
                return i + 1, [_link(target, target)], own
            title = self.style(own)[0]
            if name == "image":
                to = re.search(r'\blink="?([^",\]]+)', t)
                pic = _img(target, "" if re.match(r"\w+=", t) else t.split(",")[0].strip('"'))
                return i + 1, ["[%s](%s)" % (pic, to.group(1)) if to else pic, _para(title)], None
            if name in ("video", "audio"):
                return i + 1, [_link(title or target, target)], None
        if re.match(r"\[\[.*\]\]$", x):
            return i + 1, [], own
        m = _A_BLOCK.match(x)
        if m and (nxt.strip() or own):
            return i + 1, [], (own or []) + [("a", m.group(1))]
        if re.match(r"\.[^\s.]", x) and nxt.strip():
            return i + 1, [], (own or []) + [("t", x[1:])]
        m = _A_HEAD.match(x)
        two = not m and re.fullmatch(r"=+|-+|~+|\^+|\++", nxt) and len(nxt) > 1 and abs(len(nxt) - len(_wide(x))) < 3 and x[0] != " " and re.search(r"\w", x)
        if m or two:
            level = len(m.group(1)) if m else "=-~^+".index(nxt[0]) + 1
            i += 1 if m else 2
            head = ["#" * level + " " + self.inline(m.group(2) if m else x)]
            if top and level == 1:
                while i < n and L[i].strip() and not _A_ATTR.match(L[i]) and not _A_BLOCK.match(L[i]) and not L[i].startswith("//") and len(head) < 3:
                    head.append(_para(self.inline(L[i])))
                    i += 1
            return i, head, None
        if re.fullmatch(r"'{3,}|\*{3}|-{3}|\* \* \*|- - -", x):
            return i + 1, ["---"], None
        if x == "<<<":
            return i + 1, [], None
        title, st, pos, named = self.style(own)
        cap = [_para(title)] if title else []
        if _A_LIST.match(x) or _A_TERM.match(x) and not re.match(r"\s*\S*::\S", x):
            i, lst = self.lists(L, i)
            return i, cap + [lst], None
        k = i
        while k < n and L[k].strip() and not (k > i and (_A_DELIM.match(L[k]) or _A_BLOCK.match(L[k]))):
            k += 1
        body = L[i:k]
        if st in ("source", "listing", "literal"):
            return k, cap + [_code(body, pos[0] if pos and st == "source" else "")], None
        if x[0] == " " and st != "normal":
            return k, cap + [_code(body)], None
        if st in ("quote", "verse"):
            return k, cap + [self.quote([self.text(body, st == "verse")], pos)], None
        m = _A_ADMON.match(x)
        kind = m.group(1) if m else st if st in ("NOTE", "TIP", "IMPORTANT", "WARNING", "CAUTION") else ""
        if m:
            body[0] = x[m.end():]
        t = self.text(body, "hardbreaks" in named.get("options", ""))
        return k, cap + [("**%s:** " % kind.capitalize() if kind else "") + t], None

    def text(self, body, lines=False):
        out = [""]
        for x in body:
            brk = x.endswith(" +") or lines
            out[-1] += " " + (x[:-2] if x.endswith(" +") else x)
            if brk:
                out.append("")
        return "  \n".join(_para(self.inline(y)) for y in out if y.strip())

    @staticmethod
    def quote(bl, pos):
        return _quote(bl + (["\u2014 " + ", ".join(p for p in pos if p)] if any(pos) else []))

    def fenced(self, d, body, own, lang):
        title, st, pos, named = self.style(own)
        cap = [_para(title)] if title else []
        if d[1:4] == "===" and d[0] != "=":
            return cap + [self.table(d[0], body, named)]
        if d[0] == "/":
            return [_comment("\n".join(body))]
        if d[0] == "+":
            return cap + (["$$\n" + "\n".join(y for y in body if y.strip()) + "\n$$"] if st in ("stem", "latexmath", "asciimath") else [_raw(body)])
        if d[0] in "-.`" and d != "--" or st in ("source", "listing", "literal"):
            return cap + [_code(body, lang or (pos[0] if pos and st in ("source", "") else named.get("language", "")))]
        if st == "verse":
            return cap + [self.quote([self.text(body, True)], pos)]
        bl = self.blocks(body)
        if d[0] == "_" or st == "quote":
            return cap + [self.quote(bl, pos)]
        if st in ("NOTE", "TIP", "IMPORTANT", "WARNING", "CAUTION"):
            mark = "**%s:**" % st.capitalize() + (" **" + title + "**" if title else "")
            return [mark + " " + bl[0]] + bl[1:] if bl and not title and not _LIST.match(bl[0]) and bl[0][:1] not in "`<#>$!" else [mark] + bl
        return (["**" + title + "**"] if title else []) + bl

    def lists(self, L, i):
        ent, stack, n = [], [], len(L)
        while i < n:
            m, t = _A_LIST.match(L[i]), _A_TERM.match(L[i])
            if m:
                sign, txt = m.group("u") or re.sub(r"\d+|(?<=<)\.", "1", re.sub("^[A-Za-z]\\.", "a.", m.group("o"))), m.group("t")
            elif t:
                sign, txt = t.group("d"), t.group("r") or ""
            else:
                break
            if sign in stack:
                del stack[stack.index(sign) + 1:]
            else:
                stack.append(sign)
            body, more, i = [txt] if txt else [], [], i + 1
            while i < n:
                x = L[i]
                if x == "+":
                    own, bl = None, []
                    i += 1
                    while i < n and not bl:
                        i, bl, own = self.block(L, i, own)
                    more += bl
                elif not x.strip():
                    k = i
                    while k < n and not L[k].strip():
                        k += 1
                    if k == n or not (_A_LIST.match(L[k]) or _A_TERM.match(L[k]) and not _A_MACRO.match(L[k]) or L[k][0] == " " or L[k] == "+"):
                        return k, self.nest(ent, stack, m, t, body, more)
                    if L[k][0] == " " and not _A_LIST.match(L[k]) and not _A_TERM.match(L[k]):
                        i = k
                        while k < n and L[k].strip():
                            k += 1
                        if body or more:
                            more.append(_code(L[i:k]))
                        else:
                            body = [y.strip() for y in L[i:k]]
                    i = k
                elif _A_LIST.match(x) or _A_TERM.match(x) and not _A_MACRO.match(x) or _A_BLOCK.match(x) and i + 1 < n and (_A_LIST.match(L[i + 1]) or _A_TERM.match(L[i + 1])):
                    i += bool(_A_BLOCK.match(x)) and not _A_LIST.match(x)
                    break
                elif _A_DELIM.match(x) or _A_BLOCK.match(x) or _A_HEAD.match(x):
                    if not (_A_DELIM.match(x) and not txt and not body):
                        return i, self.nest(ent, stack, m, t, body, more)
                    i, bl, _ = self.block(L, i, None)
                    more += bl
                elif more:
                    return i, self.nest(ent, stack, m, t, body, more)
                else:
                    body.append(x.strip())
                    i += 1
            self.nest(ent, stack, m, t, body, more)
        return i, _nest(ent)

    def nest(self, ent, stack, m, t, body, more):
        bl = ([self.text(body)] if body else []) + more
        if not m:
            term = "**" + self.inline(t.group("t")) + "**"
            bl = [term + ": " + bl[0]] + bl[1:] if body else [term + ":" if bl else term] + bl
        ent.append((len(stack), bool(m and m.group("o")), bl))
        return _nest(ent)

    def table(self, sep, body, named):
        fmt = named.get("format", {",": "csv", ":": "dsv"}.get(sep, ""))
        if fmt in ("csv", "tsv", "dsv"):
            import csv
            d = {"csv": ",", "tsv": "\t", "dsv": ":"}[fmt]
            return _table([[self.inline(c) for c in r] for r in csv.reader([y for y in body if y.strip()], delimiter=named.get("separator", d)[:1] or d, skipinitialspace=True)])
        sep = named.get("separator", "!" if sep == "!" else "|")[:1] or "|"
        cells, first = [], 0
        parts = re.split(r"(?<!\\)" + re.escape(sep), "\n".join(body))
        lead, line1 = parts[0], None
        for k, x in enumerate(parts[1:]):
            m = _A_SPEC.search(lead)
            nxt = x
            if k + 2 < len(parts):
                q = _A_SPEC.search(x)
                nxt = x[:q.start()] if q and q.group(0) else x
            w, h, op, st = m.groups() if m else ("", "", "", "")
            cells += [(nxt.replace("\\" + sep, sep), int(w or 1) if op == "+" else 1, int(h or 1) if op == "+" else 1, st)] * (int(w or 1) if op == "*" else 1)
            if line1 is None and "\n" in x.rstrip("\n") + ("\n" if x.endswith("\n") else ""):
                line1 = sum(c[1] for c in cells)
            lead = x
        cols, cs = 0, []
        for c in re.split("[,;]", named.get("cols", "")) if named.get("cols") else []:
            m = re.match(r"\s*(?:(\d+)\*)?(.*)$", c)
            cs += [m.group(2).strip()[-1:]] * int(m.group(1) or 1)
        if len(cs) == 1 and named["cols"].strip().isdigit():
            cs = [""] * int(named["cols"])
        cols = len(cs) or line1 or sum(c[1] for c in cells) or 1
        rows, busy, row, at = [], {}, [], 0
        for txt, w, h, st in cells:
            while busy.get((len(rows), at)):
                at += 1
            st = st or (cs[at] if at < len(cs) else "")
            t = _in_cell(self.blocks(txt.strip("\n").split("\n"))) if st == "a" else "<br>".join(self.text(p.split("\n")) for p in re.split(r"\n\s*\n", txt) if p.strip())
            row.append((_span(t) if st in ("m", "l") and t and "`" not in t else t, w, h))
            for b in range(h):
                for a in range(at, at + w):
                    busy[len(rows) + b, a] = True
            at += w
            while busy.get((len(rows), at)):
                at += 1
            if at >= cols:
                rows.append(row)
                row, at = [], 0
        return _table(rows + ([row] if row else []))


_PICS = re.compile(r"\.(?:png|jpe?g|gif|svg|webp|bmp|tiff?|ico)\b", re.I)
_BREAK = re.compile(r"<br\s*/?>", re.I)
_LOOSE = re.compile(r"</?(?:span|small|big|font|center|includeonly|onlyinclude|noinclude|WRAP|wrap|abbr|cite|q|ins|u|time|bdi|nobr)\b[^<>]*>")


class _Pages:
    def __init__(self, text):
        self.M, self.notes, self.named = _Marks(), [], {}
        self.src = text.replace("\0", "").expandtabs(4)

    def aside(self, rx, make):
        def rep(m):
            x = make(m)
            return "\n\n" + self.M.keep(x) + "\n\n" if "\n" in x else self.M.keep(x)
        self.src = re.sub(rx, rep, self.src, flags=re.S | re.I | re.M)

    def note(self, x, name=""):
        if name and name in self.named and not x:
            return self.M.keep("[%d]" % self.named[name])
        self.notes.append(x)
        if name:
            self.named[name] = len(self.notes)
        return self.M.keep("[%d]" % len(self.notes))

    def md(self):
        out, notes = self.blocks(self.src.split("\n")), []
        while len(notes) < len(self.notes):
            notes.append(self.inline(self.notes[len(notes)]))
        notes = ["[%d] %s" % (k + 1, x) for k, x in enumerate(notes) if x]
        at = out.index("\3") if "\3" in out else len(out)
        out = out[:at] + notes + [b for b in out[at:] if b != "\3"]
        return re.sub(r"\n{3,}", "\n\n", self.M.back("\n\n".join(b for b in out if b.strip())))

    def words(self, lines):
        t = self.inline(" ".join(x.strip() for x in lines))
        return "  \n".join(_para(y) for y in t.split("\1") if y.strip())

    def cell(self, lines):
        return self.M.back(_in_cell([self.M.back(b) for b in self.blocks(lines)]))


class _Wiki(_Pages):
    def __init__(self, text):
        super().__init__(text)
        lang = lambda a: (re.search(r'lang\s*=\s*"?([\w+#-]+)', a or "") or [0, ""])[1]  # noqa: E731
        self.aside(r"<!--(.*?)-->", lambda m: _comment(m.group(1)))
        self.aside(r"<nowiki>(.*?)</nowiki>", lambda m: _esc(m.group(1)))
        self.aside(r"^\{\{\{[ \t]*\n(.*?)\n[ \t]*\}\}\}[ \t]*$", lambda m: _code(m.group(1).split("\n")) + "\n")
        self.aside(r"<(syntaxhighlight|source|pre)\b([^<>]*)>(.*?)</\1>", lambda m: _code(m.group(3).split("\n"), lang(m.group(2))) if "\n" in m.group(3).strip("\n") or "inline" not in m.group(2) and
                   m.group(1).lower() != "source" else _span(m.group(3)))
        self.aside(r"<math\b[^<>]*>(.*?)</math>", lambda m: "$" + " ".join(m.group(1).split()) + "$")
        self.aside(r"<(code|tt|kbd|samp)\b[^<>]*>(.*?)</\1>", lambda m: _span(self.plain(m.group(2))))
        self.src = re.sub(r"<ref\b((?:[^<>/]|/(?!>))*)>(.*?)</ref>", lambda m: self.note(m.group(2), self.name(m.group(1))), self.src, flags=re.S | re.I)
        self.src = re.sub(r"<ref\b([^<>]*)/>", lambda m: self.note("", self.name(m.group(1))), self.src, flags=re.I)
        self.src = re.sub(r"<references\b[^<>]*?(?:/>|>(?:.*?</references>)?)|\{\{\s*reflist[^{}]*\}\}", "\n\n\3\n\n", self.src, flags=re.S | re.I)
        self.src = re.sub(r"__[A-Z]{3,}__|<span id=[^<>]*></span>\n?", "", self.src)
        self.aside(r"<gallery\b[^<>]*>(.*?)</gallery>", lambda m: "\n\n".join(self.file(x.strip().split("|")) for x in m.group(1).split("\n") if x.strip()) + "\n")
        self.aside(r"<blockquote\b[^<>]*>(.*?)</blockquote>", lambda m: "\n" + _quote([b for b in self.blocks(m.group(1).split("\n")) if b]) + "\n")

    @staticmethod
    def name(a):
        return (re.search(r'name\s*=\s*"?([^"/>]+)', a) or ["", ""])[1].strip()

    def plain(self, x):
        from html import unescape
        return unescape(re.sub(r"'{2,5}", "", re.sub(r"\[\[(?:[^\[\]|]*\|)?([^\[\]|]*)\]\]", r"\1", x)))

    def file(self, part):
        src = re.sub(r"^\s*(?:file|image|\ud30c\uc77c|\uadf8\ub9bc|datei|bild|fichier|archivo|\u6587\u4ef6|\u30d5\u30a1\u30a4\u30eb)\s*:", "", part[0], flags=re.I).strip()
        words = [y for y in part[1:] if not re.fullmatch(r"\s*(?:thumb|thumbnail|frame|frameless|border|left|right|center|none|baseline|middle|top|upright.*|x?\d+(?:x\d+)?\s*px|(?:link|page|lang|class)=.*)\s*", y)]
        alt = next((y.split("=", 1)[1] for y in words if y.strip().startswith("alt=")), "")
        words = [y for y in words if not y.strip().startswith("alt=")]
        return _img(src, self.plain(words[-1]) if words else alt)

    def inline(self, s):
        from html import unescape
        keep = self.M.keep

        def page(m):
            part = m.group(1).split("|")
            if re.match(r"\s*(?:file|image|\ud30c\uc77c|\uadf8\ub9bc|datei|bild|fichier|archivo|\u6587\u4ef6|\u30d5\u30a1\u30a4\u30eb)\s*:", part[0], re.I):
                return keep(self.file(part))
            t = part[-1].strip() if len(part) > 1 and part[-1].strip() else part[0].strip().lstrip(":").replace("_", " ")
            return self.inline(t)
        s = re.sub(r"\[\[((?:[^\[\]]|\[(?!\[)[^\[\]]*\]|\[\[[^\[\]]*\]\])*)\]\]", page, s)
        s = re.sub(r"\[((?:https?:|ftp:|mailto:)?//[^\s\]]+|mailto:[^\s\]]+)(?:\s+([^\]]*))?\]", lambda m: keep(_link(self.inline(m.group(2)), m.group(1)) if m.group(2) else m.group(1)), s)
        s = re.sub(r"\{\{([^{}]+)\}\}", self.short, s.replace("{{!}}", "|"))
        s = re.sub(r"'''''(.+?)'''''", "\2\2\2\\1\2\2\2", s)
        s = re.sub(r"'''(.+?)'''(?!')", "\2\2\\1\2\2", s)
        s = re.sub(r"''(.+?)''(?!')", "\2\\1\2", s)
        s = re.sub(r"<(s|strike|del)>(.*?)</\1>", r"~~\2~~", s, flags=re.I)
        s = _LOOSE.sub("", _BREAK.sub("\1", s))
        s = re.sub(r"</?(?:sup|sub)>", lambda m: keep(m.group(0).lower()), s, flags=re.I)
        return _esc(unescape(s).replace("\u00a0", " ")).replace("\2", "*")

    def blocks(self, L):
        out, i, n = [], 0, len(L)
        while i < n:
            x = L[i].rstrip()
            if not x:
                i += 1
                continue
            m = re.match(r"(={1,6})\s*(.*?\S)\s*(\1)\s*((?:<!--.*-->|\0\d+\0)?)$", x)
            if m:
                out.append("#" * len(m.group(1)) + " " + self.inline(m.group(2)))
                i += 1
                continue
            if re.match(r"\s*:*\s*\{\|", x):
                k, deep = i, 0
                while k < n:
                    deep += bool(re.match(r"\s*:*\s*\{\|", L[k])) - bool(re.match(r"\s*\|\}(?!\})", L[k]))
                    k += 1
                    if not deep:
                        break
                out += self.table(L[i + 1:k - (not deep)])
                i = k
                continue
            if re.match(r"\{\{[^{}]*$", x):
                k, deep = i, 0
                while k < n:
                    deep += L[k].count("{{") - L[k].count("}}")
                    k += 1
                    if deep <= 0:
                        break
                bl = self.template(L[i:k]) if deep <= 0 else None
                if bl:
                    out += bl
                    i = k
                    continue
            if x[0] in "*#:;":
                ent = []
                while i < n and L[i][:1] in ("*", "#", ":", ";") and L[i].strip():
                    m = re.match(r"([*#:;]+)\s*(.*)", L[i])
                    sign, t = m.group(1), m.group(2)
                    if sign[-1] == ":" and ent and (len(sign) > 1 and set(sign) != {":"} or ent[-1][3]):
                        ent[-1][2].append(self.words([t]))
                    elif set(sign) == {":"}:
                        if ent:
                            break
                        out.append(self.words([t]))
                        i += 1
                        break
                    elif sign[-1] == ";":
                        a, sep, b = t.partition(" : ")
                        term = "**" + self.words([a]) + "**"
                        ent.append((len(sign), False, [term + ": " + self.words([b])] if sep else [term], not sep))
                    else:
                        ent.append((len(sign), sign[-1] == "#", [self.words([t])], False))
                    i += 1
                if ent:
                    out.append(_nest(ent))
                continue
            if re.match(r"-{4,}\s*$", x):
                out.append("---")
                i += 1
                continue
            if x[0] == " ":
                k = i
                while k < n and L[k][:1] == " " and L[k].strip():
                    k += 1
                code = [self.plain(self.M.back(y)) for y in L[i:k]]
                out.append(self.words(L[i:k]) if "\0" in x or k == i + 1 and re.search(r"\[\[|'''|<", x) else _code(code))
                i = k
                continue
            k = i + 1
            while k < n and L[k].strip() and L[k][0] not in "*#:; =" and not re.match(r"\{\||\{\{[^{}]*$|-{4,}\s*$", L[k]):
                k += 1
            if re.fullmatch(r"\x03|\0\d+\0", x.strip()):
                out.append(x.strip())
                k = i + 1
            elif re.fullmatch(r"\s*\[\[[^\[\]:|]+:[^\[\]|]+\.\w{3,4}\s*(?:\|(?:[^\[\]]|\[\[[^\[\]]*\]\])*)?\]\]", x):
                out.append(self.words([x]))
                k = i + 1
            else:
                out.append(self.words(L[i:k]))
            i = k
        return out

    def short(self, m):
        part = [y.partition("=") for y in m.group(1).split("|")[1:]]
        named = [v.strip() for k, sep, v in part if sep and v.strip()]
        return ", ".join(named) if named and all(sep for _, sep, _ in part) else part[0][0].strip() if len(part) == 1 and not part[0][1] and part[0][0].strip() else m.group(0)

    def template(self, L):
        t = "\n".join(L).strip()
        if not t.endswith("}}"):
            return None
        part = re.split(r"\n\s*\|", t[2:-2])
        rows = []
        for y in part[1:]:
            k, sep, v = y.partition("=")
            if sep and v.strip():
                rows.append([self.inline(k.strip()), self.cell(v.strip().split("\n"))])
            elif not sep and y.strip():
                rows.append(["", self.cell(y.strip().split("\n"))])
        return [_para(self.inline(part[0].strip())), _table(rows)] if len(rows) > 1 else None

    def table(self, L):
        cap, rows, cell = [], [[]], None
        k = 0
        while k < len(L):
            x = L[k].strip()
            if re.match(r"\{\|", x) and cell is not None:
                deep, a = 0, k
                while k < len(L):
                    deep += L[k].strip().startswith("{|") - bool(re.match(r"\s*\|\}(?!\})", L[k]))
                    k += 1
                    if not deep:
                        break
                cell[0].extend(L[a:k])
                continue
            k += 1
            if x.startswith("|+"):
                cap.append(self.words([self.attrs(x[2:])[0]]))
            elif x.startswith("|-"):
                rows.append([])
                cell = None
            elif x[:1] in ("|", "!") and x[:2] != "|}":
                for t in re.split(r"\|\|(?![^\[]*\]\])" + ("|!!" if x[0] == "!" else ""), x[1:]):
                    t, a = self.attrs(t)
                    span = [int((re.search(q + r'\s*=\s*"?\s*(\d+)', a) or [0, 1])[1]) for q in ("colspan", "rowspan")]
                    cell = ([t.strip()], span)
                    rows[-1].append(cell)
            elif cell is not None:
                cell[0].append(L[k - 1])
        return cap + [_table([[(self.cell(c), min(w, 99), min(h, 999)) for c, (w, h) in r] for r in rows if r])]

    @staticmethod
    def attrs(t):
        m = re.match(r"([^\[\]{}|]*)\|(?!\|)", t)
        return (t[m.end():], m.group(1)) if m and ("=" in m.group(1) or not m.group(1).strip()) else (t, "")


class _Doku(_Pages):
    def __init__(self, text):
        super().__init__(text)
        self.aside(r"<(code|file)\b([^<>]*)>(.*?)</\1>", lambda m: _code(m.group(3).split("\n"), (m.group(2).split() or [""])[0]) if "\n" in m.group(3) else _span(m.group(3)))
        self.aside(r"<nowiki>(.*?)</nowiki>|%%(.*?)%%", lambda m: _esc(m.group(1) or m.group(2) or ""))
        self.aside(r"<html>(.*?)</html>", lambda m: _raw(m.group(1).split("\n")))
        self.aside(r"/\*(.*?)\*/", lambda m: _comment(m.group(1)))
        self.src = re.sub(r"~~[A-Z][A-Z:\w]*~~", "", self.src)
        self.src = re.sub(r"\(\((.+?)\)\)", lambda m: self.note(m.group(1)), self.src, flags=re.S)

    def inline(self, s):
        keep = self.M.keep

        def page(m):
            to, _, t = m.group(1).partition("|")
            to, t = to.strip(), t.strip()
            url = to if re.match(r"(?:https?|ftp|mailto|file):|\\\\|www\.|\S+@\S+$", to) else ""
            t = self.inline(t) if t else ""
            return keep(_link(t, url) if url else t or _esc(to.split(":")[-1].split("#")[-1].replace("_", " ")))

        def media(m):
            to, _, t = m.group(1).partition("|")
            to = to.strip().split("?")[0]
            return keep(_img(to.lstrip(":"), t) if _PICS.search(to) else _link(self.inline(t.strip()) or to, to))
        s = re.sub(r"\{\{(.+?)\}\}", media, s)
        s = re.sub(r"\[\[(.+?)\]\]", page, s)
        s = re.sub(r"''(.+?)''", lambda m: keep(_span(re.sub(r"\*\*|//|__", "", m.group(1)))), s)
        s = re.sub(r"\b(?:https?|ftp)://[^\s<>|]+", lambda m: keep(m.group(0)), s)
        s = re.sub(r"\\\\(?:\s|$)", "\1", s)
        s = re.sub(r"(?<!:)//(?=\S)(.+?)(?<=[^\s:])//", "\2\\1\2", s)
        s = re.sub(r"__(?=\S)(.+?)(?<=\S)__", r"\1", s)
        s = re.sub(r"<del>(.*?)</del>", r"~~\1~~", s)
        s = re.sub(r"</?(?:sup|sub)>", lambda m: keep(m.group(0)), _LOOSE.sub("", s))
        return _esc(s).replace("\2", "*")

    def blocks(self, L):
        out, i, n = [], 0, len(L)
        while i < n:
            x = L[i].rstrip()
            if not x:
                i += 1
                continue
            m = re.match(r"\s*(={2,6})\s*(.*?\S)\s*={2,6}$", x)
            if m:
                out.append("#" * (7 - len(m.group(1))) + " " + self.inline(m.group(2)))
                i += 1
                continue
            lst = re.compile(r"( {2,})([*-])\s*(\S.*)$")
            if lst.match(x):
                ent = []
                while i < n and L[i].strip():
                    m = lst.match(L[i])
                    if m:
                        ent.append((len(m.group(1)) // 2, m.group(2) == "-", [m.group(3)]))
                    elif L[i][:1] == " " or not re.match(r"[|^=>]|----", L[i]):
                        ent[-1][2][0] += " " + L[i].strip()
                    else:
                        break
                    i += 1
                out.append(_nest([(d, o, [self.words(b)]) for d, o, b in ent]))
                continue
            if x[0] in "|^" and x[-1] in "|^" and len(x) > 1:
                k = i
                while k < n and L[k][:1] in ("|", "^") and L[k].rstrip()[-1:] in ("|", "^"):
                    k += 1
                out.append(self.table(L[i:k]))
                i = k
                continue
            if x[0] == ">":
                k = i
                while k < n and L[k][:1] == ">":
                    k += 1
                out.append(_quote(["  \n".join(self.words([y.lstrip("> ")]) for y in L[i:k] if y.strip("> "))]))
                i = k
                continue
            if re.match(r"-{4,}$", x):
                out.append("---")
                i += 1
                continue
            if x[:2] == "  ":
                k = i
                while k < n and L[k][:2] == "  " and not lst.match(L[k]):
                    k += 1
                out.append(self.words(L[i:k]) if "\0" in x else _code(L[i:k]))
                i = k
                continue
            k = i + 1
            while k < n and L[k].strip() and not lst.match(L[k]) and not re.match(r"\s*={2,6}[^=].*={2,6}\s*$|[|^].*[|^]\s*$|>|-{4,}\s*$|  ", L[k]):
                k += 1
            out.append(x.strip() if re.fullmatch(r"\0\d+\0", x.strip()) and k == i + 1 else self.words(L[i:k]))
            i = k
        return out

    def table(self, L):
        rows = []
        for x in L:
            x = re.sub(r"(\[\[|\{\{)[^\[\]{}]*(\]\]|\}\})", lambda m: self.M.keep(self.inline(m.group(0))), x.rstrip())
            row = []
            for c in re.split(r"[|^]", x[1:-1]):
                if c == "" and row:
                    row[-1][1] += 1
                else:
                    row.append([c.strip(), 1, 1])
            rows.append(row)
        for k in range(len(rows) - 1, 0, -1):
            at = 0
            for c in rows[k]:
                if c[0] == ":::":
                    q = 0
                    for a in rows[k - 1]:
                        if q == at and a[1] == c[1]:
                            a[2] += c[2]
                            c[0] = None
                        q += a[1]
                at += c[1]
        return _table([[(self.cell([c]) if c.strip(":") else "", w, h) for c, w, h in r if c is not None] for r in rows])


_O_ITEM = re.compile(r"(\s*)(?:(?P<u>[-+]|(?<= )\*)|(?P<o>\d{1,4})[.)])(?:[ \t]+(?:\[@\d+\][ \t]*)?|$)")
_O_PRE, _O_POST = r"(?<![^\s\-({'\"\0])", r"(?![^\s\-.,;:!?'\")}\[\0])"


class _Org(_Pages):
    def __init__(self, text):
        super().__init__(text)
        self.head = 1 if re.search(r"^#\+title:[ \t]*\S", self.src, re.M | re.I) else 0

    def inline(self, s):
        keep = self.M.keep

        def link(m):
            to, t = m.group(1), m.group(2)
            path = re.sub(r"^(?:file|attachment):", "", to)
            if not t and _PICS.search(path):
                return keep(_img(path))
            if re.match(r"(?:https?|ftp|mailto|file|attachment):|\.{0,2}/", to):
                return keep(_link(self.inline(t or path), path))
            return self.inline(t) if t else keep(_esc(to.lstrip("*#")))

        def mark(sign, out, s, code=False):
            q = re.escape(sign)
            return re.sub(_O_PRE + q + r"(?=[^\s%s])((?:(?!%s%s).)*?[^\s]|[^\s])%s" % (q, q, _O_POST[3:-1], q) + _O_POST, lambda m: keep(_span(m.group(1))) if code else out % m.group(1), s)
        s = re.sub(r"\[\[([^\[\]]+)\](?:\[([^\[\]]+)\])?\]", link, s)
        s = mark("~", "", mark("=", "", s, True), True)
        s = re.sub(r"\[fn:([\w-]*):([^\[\]]+)\]", lambda m: self.note(m.group(2), m.group(1)), s)
        s = re.sub(r"\[fn:([\w-]+)\]", lambda m: keep("[%s]" % m.group(1)), s)
        s = re.sub(r"\b(?:https?|ftp)://[^\s<>\]]+", lambda m: keep(m.group(0)), s)
        s = re.sub(r"<<<?([^<>]+)>>>?", lambda m: m.group(1) if m.group(0).startswith("<<<") else "", s)
        s = re.sub(r"\\\\\s*$", "\1", s)
        s = mark("+", "~~%s~~", mark("_", "%s", mark("/", "\2%s\2", mark("*", "\2\2%s\2\2", s))))
        return _esc(re.sub(r"<(\d{4}-\d\d-\d\d[^<>]*)>", r"\1", s)).replace("\2", "*")

    def words(self, lines):
        return "  \n".join(_para(y) for y in " ".join(self.inline(x.strip()) for x in lines).split("\1") if y.strip())

    def blocks(self, L):
        out, i, n = [], 0, len(L)
        while i < n:
            x = L[i].rstrip()
            if not x:
                i += 1
                continue
            m = re.match(r"(\*+)[ \t]+(\S.*)$", x)
            if m:
                out.append("#" * min(6, len(m.group(1)) + self.head) + " " + re.sub(r"[ \t]+(:[\w@#%:]+:)$", r" \1", self.inline(m.group(2))))
                i += 1
                continue
            m = re.match(r"\s*#\+begin_(\w+)[ \t]*(.*)$", x, re.I)
            if m:
                kind, arg = m.group(1).lower(), m.group(2).split()
                k = next((k for k in range(i + 1, n) if re.match(r"\s*#\+end_%s\s*$" % re.escape(m.group(1)), L[k], re.I)), None)
                if k is not None:
                    body = L[i + 1:k]
                    if kind in ("src", "example"):
                        out.append(_code([re.sub(r"^(\s*),(?=[*#,])", r"\1", y) for y in body], arg[0] if arg and kind == "src" else ""))
                    elif kind == "export":
                        out.append(_raw(body) if arg[:1] in (["html"], ["md"], ["markdown"]) else "")
                    elif kind == "comment":
                        out.append(_comment("\n".join(body)))
                    elif kind == "verse":
                        out.append(_quote(["  \n".join(self.words([y]) for y in body if y.strip())]))
                    else:
                        bl = [b for b in self.blocks(body) if b]
                        out += [_quote(bl)] if kind == "quote" else ["**%s:**" % kind.capitalize()] + bl if kind.upper() in ("NOTE", "TIP", "WARNING", "IMPORTANT", "CAUTION") else bl
                    i = k + 1
                    continue
            m = re.match(r"\s*#\+([\w-]+)(?:\[[^\]]*\])?:[ \t]*(.*)$", x)
            if m:
                key, v = m.group(1).lower(), m.group(2).strip()
                if key == "title" and v:
                    out.append("# " + self.inline(v))
                elif key in ("author", "date", "subtitle", "caption", "description", "keywords", "email") and v:
                    out.append(self.words([v if key in ("caption", "subtitle") else key.capitalize() + ": " + v]))
                elif key == "include" and v:
                    out.append(_link(v.split('"')[1] if v.count('"') > 1 else v, v.split('"')[1] if v.count('"') > 1 else v))
                elif key in ("html", "md"):
                    out.append(v)
                i += 1
                continue
            m = re.match(r"\s*:([\w-]+):\s*$", x)
            if m:
                k = next((k for k in range(i + 1, n) if re.match(r"\s*:end:\s*$", L[k], re.I)), None)
                if k is not None:
                    if m.group(1).upper() not in ("PROPERTIES", "LOGBOOK"):
                        out += self.blocks(L[i + 1:k])
                    i = k + 1
                    continue
            if re.match(r"\s*#( |$)", x):
                k = i
                while k < n and re.match(r"\s*#( |$)", L[k]):
                    k += 1
                out.append(_comment("\n".join(y.strip()[1:] for y in L[i:k])))
                i = k
                continue
            if re.match(r"\s*:( |$)", x):
                k = i
                while k < n and re.match(r"\s*:( |$)", L[k]):
                    k += 1
                out.append(_code([y.strip()[2:] for y in L[i:k]]))
                i = k
                continue
            if re.match(r"\s*\|", x):
                k = i
                while k < n and re.match(r"\s*\|", L[k]):
                    k += 1
                rows = [re.sub(r"\|\s*$", "", y.strip()[1:]) for y in L[i:k] if not re.match(r"\s*\|[-+|]+\s*$", y)]
                rows = [[self.inline(c.replace("\\vert", "|").strip()) for c in y.split("|")] for y in (re.sub(r"\[\[[^\[\]]+\](?:\[[^\[\]]+\])?\]", lambda m: self.inline(m.group(0)), y) for y in rows)]
                rows = [r for r in rows if not all(re.fullmatch(r"<?[lrc]?\d*>?", c) for c in r) or not any(re.fullmatch(r"<[lrc]?\d*>", c) for c in r)]
                w = max([len(r) for r in rows] or [0])
                out.append(_table([r + [""] * (w - len(r)) for r in rows]))
                i = k
                continue
            if re.match(r"-{5,}$", x):
                out.append("---")
                i += 1
                continue
            m = _O_ITEM.match(x)
            if m:
                out2, ind = [], len(m.group(1))
                while i < n:
                    m = _O_ITEM.match(L[i])
                    if not m or len(m.group(1)) != ind:
                        break
                    k, w = i + 1, 2 if m.group("u") else 3
                    while k < n and (not L[k].strip() or len(L[k]) - len(L[k].lstrip()) > ind):
                        k += 1
                    while k > i + 1 and not L[k - 1].strip():
                        k -= 1
                    body = [" " * (ind + w) + L[i][m.end():]] + L[i + 1:k]
                    t = re.match(r"(.*?\S)[ \t]+::(?:[ \t]+(.*))?$", L[i][m.end():])
                    if t and m.group("u"):
                        body[0] = " " * (ind + w) + (t.group(2) or "")
                    bl = [b for b in self.blocks(_dedent(body)) if b]
                    if t and m.group("u"):
                        term = "**" + self.words([t.group(1)]) + "**"
                        bl = [term + ": " + bl[0]] + bl[1:] if bl and not _LIST.match(bl[0]) and bl[0][:1] not in "`<>" else [term] + bl
                    out2.append(_item("-" if m.group("u") else m.group("o") + ".", bl))
                    i = k
                    while k < n and not L[k].strip():
                        k += 1
                    if k < n and k - i < 2 and _O_ITEM.match(L[k]):
                        i = k
                out.append("\n".join(out2))
                continue
            m = re.match(r"\[fn:([\w-]+)\][ \t]*(.*)$", x)
            k = i + 1
            while k < n and L[k].strip() and not re.match(r"\*+ |\s*(?:#\+|\||:[\w-]+:\s*$|: |\[fn:[\w-]+\])", L[k]) and not _O_ITEM.match(L[k]):
                k += 1
            out.append("[%s] %s" % (m.group(1), self.words([m.group(2)] + L[i + 1:k])) if m else self.words(L[i:k]))
            i = k
        return out


_H_HEAD = re.compile(r"h([1-6])((?:\([^()]*\)|\{[^{}]*\}|\[[^\[\]]*\]|[<>=])*)\.[ \t]+(\S.*)$")
_H_LIST = re.compile(r"\s*([*#]+|-)[ \t]+(\S.*)$")


class _Dots(_Pages):
    def __init__(self, text):
        super().__init__(text)
        self.jira = len(re.findall(r"\{(?:code|noformat|quote|panel|info|note|tip|warning|anchor|color|toc)\b[^{}]*\}|^\|\||\{\{[^{}]+\}\}|\[[^\[\]|]+\|[^\[\]]+\]", self.src, re.M)) > \
            len(re.findall(r"@[^@\s][^@\n]*@|^\|_\.|\"[^\"\n]+\":[\w/]|^(?:p|bc|pre|bq)(?:\([^()]*\))?\.\.? |^h[1-6][(\[{]", self.src, re.M))
        if self.jira:
            self.aside(r"\{(?:code|noformat)(?::([^{}]*))?\}(.*?)\{(?:code|noformat)\}", lambda m: _code(m.group(2).split("\n"), next((p for p in (m.group(1) or "").split("|") if "=" not in p), "")) if
                       "\n" in m.group(2) else _span(m.group(2)))
            self.aside(r"\{quote\}(.*?)\{quote\}", lambda m: "\n" + _quote([b for b in self.blocks(m.group(1).split("\n")) if b]) + "\n")
            self.src = re.sub(r"\{(panel|info|note|tip|warning)(?::([^{}]*))?\}", self.panel, self.src)
            self.src = re.sub(r"\{(?:anchor|toc|color|section|column|children|recently-updated|expand)(?::[^{}]*)?\}", "", self.src)
        else:
            self.aside(r"<pre\b[^<>]*>(?:\s*<code([^<>]*)>)?(.*?)(?:</code>\s*)?</pre>", lambda m: _code(m.group(2).split("\n"), (re.search(r'class="?(?:language-)?([\w+-]+)', m.group(1) or "") or ["", ""])[1]))
            self.aside(r"<notextile>(.*?)</notextile>|(?<!=)==(?=[^\s=])(.*?)(?<=[^\s=])==(?!=)", lambda m: m.group(1) or m.group(2))
            self.src = re.sub(r"^(?:bc|pre)(?:\(([^()\n]*)\))?\.\.[ \t]+(.*?)(?=^(?:h[1-6]|p|bq|bc|pre|fn\d+|notextile)(?:\([^()\n]*\))?\.\.?[ \t]|\Z)", lambda m: self.block_code(m), self.src, flags=re.S | re.M)
            self.src = re.sub(r"^(?:bc|pre)(?:\(([^()\n]*)\))?\.[ \t]+(.*?)(?=\n[ \t]*\n|\Z)", lambda m: self.block_code(m), self.src, flags=re.S | re.M)
            self.aside(r"@(?=\S)([^@\n]*?)(?<=\S)@|<code>(.*?)</code>", lambda m: _span(m.group(1) or m.group(2) or ""))

    def block_code(self, m):
        return "\n\n" + self.M.keep(_code(m.group(2).split("\n"), m.group(1) or "") + "\n") + "\n\n"

    def panel(self, m):
        title = re.search(r"title=([^|{}]*)", m.group(2) or "")
        return "\n\n" + ("*%s*\n\n" % title.group(1).strip() if title and title.group(1).strip() else "")

    def inline(self, s):
        keep = self.M.keep
        if self.jira:
            def link(m):
                t, _, to = m.group(1).rpartition("|")
                if not t and not re.match(r"(?:https?|ftp|mailto|file):|[#^~]", to):
                    return m.group(0)
                url = to if re.match(r"(?:https?|ftp|mailto|file):", to) else ""
                return keep(_link(self.inline(t) if t else url, url) if url else self.inline(t) if t else _esc(to.lstrip("#^~")))
            s = re.sub(r"\{\{(.+?)\}\}", lambda m: keep(_span(m.group(1))), s)
            s = re.sub(r"(?<!\w)!([^\s!|]+)(?:\|([^!]*))?!(?!\w)", lambda m: keep(_img(m.group(1), (re.search(r"alt=([^,|]*)", m.group(2) or "") or ["", ""])[1])) if _PICS.search(m.group(1)) or "//" in m.group(1)
                       else m.group(0), s)
            s = re.sub(r"(?<!\\)\[((?:[^\[\]]|\0)+)\]", link, s)
            s = re.sub(r"\\\\(?:\s|$)", "\1", s)
        else:
            url = r"((?:https?://|ftp://|mailto:|\.{0,2}/|#)[^\s<>|]*[\w/#=&]|\w[\w./-]*\w)"
            s = re.sub(r"!(?:\([^()]*\)|\{[^{}]*\}|[<>=])*([^\s!()]+)(?:\(([^()]*)\))?!(?::" + url + ")?", lambda m: keep(_img(m.group(1), m.group(2) or "")) if _PICS.search(m.group(1)) else m.group(0), s)
            s = re.sub(r"(?:\[)?\"(?:\([^()]*\))?([^\"]+?)(?:\s*\([^()\"]*\))?\":" + url + r"\]?", lambda m: keep(_link(self.inline(m.group(1)), m.group(2))), s)
            s = re.sub(r"%(?:\{[^{}]*\}|\([^()]*\))?(?=\S)([^%\n]+?)(?<=\S)%", r"\1", s) if re.search(r"%[{(]", s) else s
            s = _pair("__", "\2%s\2", _pair("**", "\2\2%s\2\2", s, True), True)
        s = re.sub(r"\bhttps?://[^\s<>|]+", lambda m: keep(m.group(0)), s)
        s = _pair("_", "\2%s\2", _pair("*", "\2\2%s\2\2", s))
        s = re.sub(r"(?<![\w-])-(?=[^\s-])([^-\n]*?[^\s-])-(?![\w-])", r"~~\1~~", s)
        s = re.sub(r"(?<![\w+])\+(?=[^\s+])([^+\n]*?[^\s+])\+(?![\w+])", r"\1", s)
        s = re.sub(r"\?\?(?=\S)(.+?)(?<=\S)\?\?", "\2\\1\2", s)
        s = re.sub(r"\^(\S[^^\n]*?)\^", lambda m: keep("<sup>") + m.group(1) + keep("</sup>"), s)
        s = re.sub(r"(?<![~\w])~(?=[^\s~])([^~\n]*?)~(?!~)|(?<=\w)~(\w+)~", lambda m: keep("<sub>") + (m.group(1) or m.group(2)) + keep("</sub>"), s)
        s = _BREAK.sub("\1", re.sub(r"\\(?=[*_\-+{}\[\]|!^~#])", "", s))
        return _esc(s).replace("\2", "*")

    def blocks(self, L):
        out, i, n = [], 0, len(L)
        while i < n:
            x = L[i].rstrip()
            if not x:
                i += 1
                continue
            m = _H_HEAD.match(x)
            if m:
                k = i + 1
                while not self.jira and k < n and L[k].strip():
                    k += 1
                t = self.words([m.group(3)] + L[i + 1:k]).replace("  \n", " ")
                out.append("#" * int(m.group(1)) + " " + t)
                i = k
                continue
            m = re.match(r"(p|bq|fn\d+|notextile|div)((?:\([^()]*\)|\{[^{}]*\}|\[[^\[\]]*\]|[<>=])*)\.\.?(?::\S+)?[ \t]+(.*)$", x)
            if m and (not self.jira or m.group(1) == "bq"):
                k = i + 1
                while k < n and L[k].strip() and not (self.jira and m.group(1) == "bq"):
                    k += 1
                t = self.words([m.group(3)] + L[i + 1:k])
                out.append(_quote([t]) if m.group(1) == "bq" else "[%s] %s" % (m.group(1)[2:], t) if m.group(1)[:2] == "fn" else t)
                i = k
                continue
            if x.lstrip()[:1] == "|" or re.match(r"table(?:\([^()]*\)|\{[^{}]*\})*\.", x):
                k = i
                while k < n and L[k].strip() and (L[k].lstrip()[:1] == "|" or k == i or not L[k - 1].rstrip().endswith("|")):
                    k += 1
                out.append(self.table([y for y in L[i:k] if not re.match(r"table[({.]", y)]))
                i = k
                continue
            m = _H_LIST.match(x)
            if m and re.match(r"-\s+\S.*:=", x) and not self.jira:
                it = []
                while i < n and re.match(r"-\s+\S.*:=", L[i]):
                    term, _, b = L[i][1:].partition(":=")
                    it.append("- **" + self.words([term]) + "**: " + self.words([b]))
                    i += 1
                out.append("\n".join(it))
                continue
            if m and not re.match(r"-{4,}|\*{2,}\S", x):
                ent = []
                while i < n and L[i].strip():
                    m = _H_LIST.match(L[i])
                    if m:
                        ent.append((len(m.group(1)), m.group(1)[-1] == "#", [m.group(2)]))
                    elif _H_HEAD.match(L[i]) or L[i].lstrip()[:1] == "|" or re.fullmatch(r"\0\d+\0|-{4,}", L[i].strip()):
                        break
                    else:
                        ent[-1][2][0] += " " + L[i].strip()
                    i += 1
                out.append(_nest([(d, o, [self.words(b)]) for d, o, b in ent]))
                continue
            if re.match(r"-{4,}$", x):
                out.append("---")
                i += 1
                continue
            k = i + 1
            while k < n and L[k].strip() and not _H_HEAD.match(L[k]) and not _H_LIST.match(L[k]) and not re.match(r"\||bq\. |-{4,}\s*$", L[k]) and not re.fullmatch(r"\0\d+\0", L[k].strip()):
                k += 1
            out.append(x.strip() if re.fullmatch(r"\0\d+\0", x.strip()) else self.words(L[i:k]))
            i = k if not re.fullmatch(r"\0\d+\0", x.strip()) else i + 1
        return out

    def table(self, L):
        rows = []
        for x in "\n".join(L).replace("|\n", "|\1\n").split("\1\n"):
            x = re.sub(r"^(?:\([^()]*\)|\{[^{}]*\}|[<>=~^-])*\.[ \t]+(?=\|)", "", x.strip().rstrip("\1"))
            if self.jira:
                x = re.sub(r"(?<!\\)\[[^\[\]\n]*\]|!\S+?\|[^!\n]*!", lambda m: self.M.keep(self.inline(m.group(0))), x)
            row = []
            for c in re.split(r"\|\|?" if self.jira else r"\|", re.sub(r"\|\|?\s*$", "", re.sub(r"^\s*\|\|?", "", x))):
                m = None if self.jira else re.match(r"(?=[_\\/<>=~^({-])((?:_|\\\d+|/\d+|[<>=~^-]|\([^()]*\)|\{[^{}]*\})+)\.(?:[ \t]+|$)", c)
                w, h = ([int((re.search(q + r"(\d+)", m.group(1)) or [0, 1])[1]) for q in (r"\\", "/")] if m else (1, 1))
                row.append((self.cell((c[m.end():] if m else c).strip().split("\n")), w, h))
            rows.append(row)
        return _table(rows)


def _signs(*rx):
    return re.compile("|".join("(?:%s)" % x for x in rx), re.M)


_SHOWN = re.compile(r"^([ \t]*)(`{3,}|~{3,})[^`\n]*\n.*?^\1?[ \t]*\2[`~]*[ \t]*$|(?:(?<=\n\n)|(?<=[\]+]\n))(-{4,}|\.{4,})\n.*?\n\3$|<(code|pre|syntaxhighlight|source|file)\b[^<>]*>.*?</\4>|\{code[^{}]*\}.*?\{code\}|^[ \t]*#\+begin_(\w+).*?^[ \t]*#\+end_\5",
                    re.M | re.S | re.I)
_ATX, _MDLINK = re.compile(r"^#{1,6}[ \t]+\S", re.M), re.compile(r"\]\([^()\s]+\)|^\|?[ \t]*:?-{3,}:?[ \t]*(?:\|[ \t]*:?-{3,}:?[ \t]*)+\|?[ \t]*$", re.M)
# a "#" heading standing alone between blank lines; a list of another mark-up has its "#" lines next to each other
_MD_HEADING = re.compile(r"(?:\A\n*|\n\n)#{1,6}[ \t]+\S[^\n]*(?=\n\n|\n?\Z)")
_K = {
    "dots": (re.compile(r"^h[1-6](?:\([^()\n]*\)|\{[^{}\n]*\}|\[[^\[\]\n]*\]|[<>=])*\.[ \t]+\S", re.M),
             _signs(r"\{(?:code|noformat|quote|panel|info|note|color|anchor|toc)\b[^{}\n]*\}", r"^\|\|.*\|\|[ \t]*$", r"^(?:bq|bc|fn\d+|p)(?:\([^()\n]*\))?\.\.?[ \t]+\S", r"^\|_\.", r"^\*+[ \t]+\S", r"^#+[ \t]+\S")),
    "org": (re.compile(r"^\*+[ \t]+\S", re.M),
            _signs(r"^[ \t]*#\+(?i:title|author|date|options|startup|language|property|setupfile|include|caption|name|results|attr_\w+|begin_\w+|tblfm|filetags|email)\b.*$", r"^[ \t]*:PROPERTIES:[ \t]*$")),
    "asciidoc": (re.compile(r"(?:\A|(?<=\n\n)|(?<=\]\n))={1,6}[ \t]+(?!.*[ \t]=+[ \t]*$)[^=\s].*$", re.M),
                 _signs(r"^\[(?:source|listing|NOTE|TIP|IMPORTANT|WARNING|CAUTION|quote|verse|cols|options|%|horizontal|abstract|discrete|appendix|width|separator|format|role|start|\[|[#.]\w)[^\n]*\]$", r"^\|={3,}$",
                        r"^(?:include|image|video|audio|ifdef|ifndef|endif|ifeval|toc)::\S*\[[^\n]*\]$", r"\b(?:link|xref|kbd|footnote|pass):[^\s\[\]]*\[[^\]\n]+\]", r"^:[a-z][\w-]*:(?:[ \t]+\S.*)?$\n(?=:|\n|=)")),
    "wiki": (re.compile(r"^[ \t]*(={1,6})[ \t]*[^=\s](?:.*[^=\s])?[ \t]*\1[ \t]*$", re.M),
             _signs(r"^:*\{\|", r"'''[^'\n]+'''", r"\[\[[^\[\]\n]+\]\]", r"^\{\{", r"<ref\b", r"__(?:NO)?TOC__", r"\[https?://[^\s\]]+[ \t][^\]\n]+\]", r"<(?:nowiki|syntaxhighlight)\b", r"^<span id=\"[^\"\n]*\"></span>\n(?==)", r"\{\{[^{}\n]+\}\}", r"''[^'\n]+''")),
    "rst": (re.compile(r"(?:\A|\n[ \t]*\n|(?:\n|\A(?=.{4}))([^\w\s])\1{2,}[ \t]*\n)[^\s].*\n([=\-~^\"'`#*+.:_])\2{2,}[ \t]*(?=\n|\Z)"),
            _signs(r"^[ \t]*\.\. (?:[A-Za-z][\w:+.-]*) ?::(?:[ \t]|$)", r"^\.\. _[^:\n]+:(?:[ \t]|$)", r"^\.\. \|[^|\n]+\|[ \t]+[\w-]+::", r"^\.\. \[[#*\w.-]+\][ \t]", r"(?<![\w`]):[a-z][\w:+-]*:`[^`\n]+`",
                   r"`[^`<\n]+<[^<>\n]+>`__?(?!\w)", r"(?<!`)`[^`\n]+`__?(?!\w)", r"::[ \t]*\n[ \t]*\n[ \t]+\S", r"^={2,}(?: +={2,})+[ \t]*$")),
}


_DOKU = _signs(r"^ {2,}[*\-][ \t]*\S", r"^[\^|].*[\^|][ \t]*$", r"\[\[[^\[\]\n]+\]\]", r"\{\{[^{}\n]+\}\}", r"''[^'\n]+''", r"(?<!:)//\w[^/\n]*//", r"\\\\ ", r"%%", r"<(?:nowiki|del|sub|sup)>")
_UNDER = re.compile(r"(?:\A|(?<=\n\n))(\S.*)\n(([~^\"'`#*+.:_])\3{3,})(?=[ \t]*(?:\n|\Z))")


_TICKS = re.compile(r"(?:\A|(?<=\n\n))(\S.*)\n(`{4,}|~{4,})(?=[ \t]*\n)")


_TAGS = re.compile(r"<(/?)(code|pre|syntaxhighlight|source|file|nowiki|html|math|tt|kbd|samp|gallery|blockquote|ref(?![^<>]*/>))\b|\{code\b(:?)|#\+(begin|end)_", re.I)


def _unclosed(text):
    n = {}
    for m in _TAGS.finditer(text):
        name, up = (m.group(2).lower(), not m.group(1)) if m.group(2) else ("#+", m.group(4).lower() == "begin") if m.group(4) else ("{", bool(m.group(3)))
        n[name] = n.get(name, 0) + (1 if up else -1)
    return sum(x for x in n.values() if x > 0)


def kind(text, named=False):
    if len(text) > 3_000_000 or not re.search(r"^(?:h[1-6]|\*+[ \t]|[ \t]*[=.#:|]|[^\w\s]{3})", text, re.M):
        return None
    if len(text) * _unclosed(text) > 3e8:
        return None
    text = _TICKS.sub(lambda m: m.group(1) + "\n" + ("=" * len(m.group(2)) if len(m.group(2)) >= len(_wide(m.group(1).rstrip())) else m.group(2)), text)
    src = _SHOWN.sub(lambda m: "<syntaxhighlight" if (m.group(4) or "").lower() == "syntaxhighlight" else "", text)
    if named and _MD_HEADING.search(src):
        return None
    md = len(_ATX.findall(src)) * 2 + len(_MDLINK.findall(src))
    n = [len(m.group(1)) for m in _K["wiki"][0].finditer(src)]
    doku = bool(n) and (n[0] > 4 or n[0] == max(n) > min(n))
    best, top = None, 0
    for k, (head, sign) in _K.items():
        h, s = len(head.findall(src)), len((_DOKU if doku and k == "wiki" else sign).findall(src))
        if k == "rst" and named:
            s += sum(1 for m in _UNDER.finditer(src) if len(m.group(2)) >= len(_wide(m.group(1).rstrip())))
        need = {"dots": h > 1 or h and s, "org": s and (h or s > 1), "asciidoc": h and s or h > 2 or s > 2, "wiki": h and s or s > 2 and re.search(r"^\{\|.*?^\|\}", src, re.M | re.S) or h > 1 and named, "rst": s > 1 or s and h}[k]
        if need and h + s > top and (h + s > md or k in ("dots", "org")):
            best, top = k, h + s
    return best if best != "wiki" else "dokuwiki" if doku else "mediawiki"


READERS = {"rst": _Rst, "asciidoc": _Adoc, "mediawiki": _Wiki, "dokuwiki": _Doku, "org": _Org, "dots": _Dots}


def to_markdown(text, named=False):
    text = "\n".join(x.rstrip(" \t") for x in text.split("\n"))
    k = kind(text, named)
    return READERS[k](text).md() + "\n" if k else None
