"""Uses the page reading as a second opinion on headings."""
import os
import re
from collections import Counter, defaultdict
from contextvars import ContextVar

from .core import _FIG, _TAG, blocks, kind, norm

ON = frozenset(v for v in os.environ.get("ATPARSER_VOTES", "alike,top").replace("+", ",").split(",") if v not in ("", "0", "none"))
DOCUMENT = ContextVar("atparser_votes_document", default=None)
LARGER = 1.2
_NUMBER = re.compile(r"^(?:\d{1,3}|[\uac00-\ud558])(?=\D{2})")


def checked(fmt, origin):
    return fmt in ("docx", "doc", "odt", "rtf") and origin not in ("hwp", "hwpx")


def looks(doc):
    found = defaultdict(list)

    def walk(items):
        for item in items or ():
            if not isinstance(item, dict):
                continue
            text = item.get("content")
            if isinstance(text, str) and text.strip():
                look = (item.get("font") or "", float(item.get("font size") or 0), bool(item.get("bold")), str(item.get("text color") or ""))
                for key in dict.fromkeys(norm(part) for part in (text, *text.splitlines())):
                    if key:
                        found[key].append(look)
            walk(item.get("kids"))
    walk((doc or {}).get("kids"))
    return found


def _read(views):
    marks = defaultdict(list)
    for n, page in enumerate(views):
        for b in blocks(page):
            if _FIG.search(b) or kind(b) not in ("heading", "text", "list", "checkbox"):
                continue
            for line in b.splitlines():
                if len(key := norm(_TAG.sub(" ", line))) >= 2:
                    marks[key].append((len(line) - len(line.lstrip("#")) if kind(b) == "heading" else 0, n))
    for key in list(marks):
        if (bare := _NUMBER.sub("", key)) != key and bare not in marks:
            marks[bare] = list(marks[key])
    return marks


class _Line:
    def __init__(self, page, at, block, look, mark):
        self.page, self.at, self.key, self.look, self.text = page, at, norm(block), look, block.strip().lstrip("#").strip()
        self.mark, self.sheet = mark or (None, None)
        self.level = self.was = len(block.lstrip()) - len(block.lstrip().lstrip("#")) if kind(block) == "heading" else 0


def _placed(page):
    out, at = [], 0
    for b in blocks(page):
        if (n := page.find(b, at)) < 0:
            return None
        out.append((n, b))
        at = n + len(b)
    return out


def _lines(pages, native, seen, marks):
    own = Counter(norm(b) for page in native for b in blocks(page) if kind(b) in ("heading", "text"))
    out, taken = [], Counter()
    for p, page in enumerate(pages):
        for at, b in _placed(page) or ():
            if kind(b) not in ("heading", "text") or _FIG.search(b) or "\n" in b.strip() or not (key := norm(b)) or own[key] <= 0:
                continue
            own[key] -= 1
            n, taken[key] = taken[key], taken[key] + 1
            out.append(_Line(p, at, b, *(found[key][n] if n < len(found.get(key, ())) else None for found in (seen, marks))))
    return out


_STOP = re.compile(r"[.,;\u3002\uff0c\uff1b][\s*_]*$")


def _no_title(text, level, heads):
    return level == 1 or bool(_STOP.search(text)) and not any(_STOP.search(h) for h in heads) or len(text) > max(60, 1.5 * max(map(len, heads)))


def _alike(lines, running):
    like = defaultdict(list)
    for x in lines:
        if x.level and x.look and x.look[1] and x.look != running:
            like[x.look].append(x)
    title = next((i for i, x in enumerate(lines) if x.level == 1), 0)
    for x in lines[title:]:
        if not x.level and x.mark and len(heads := like.get(x.look, ())) >= 2:
            level = Counter(h.level for h in heads).most_common(1)[0][0]
            if not _no_title(x.text, level, [h.text for h in heads]):
                x.level = level


def _top(lines, body):
    heads = [x for x in lines if x.level]
    top = next((x for x in heads if x.level == 1), None)
    if top is None or not (top.look and body and top.look[1] >= LARGER * body):
        return
    same = [x for x in heads if x is not top and x.level > 1 and x.look == top.look]
    if not top.mark or any(x.mark and x.mark != top.mark and x.sheet == top.sheet for x in same):
        return
    marked = [x for x in same if x.mark]
    raised = [x for x in marked if x.mark == top.mark]
    if len(marked) >= 2 and len(raised) >= .8 * len(marked):
        raised = same
    if not raised:
        return
    ids, path = {id(x) for x in raised}, []
    for x in heads:
        old = x.level
        while path and path[-1][0] >= old:
            path.pop()
        if id(x) in ids:
            x.level = 1
        elif path:
            x.level = min(old, path[-1][1] + 1)
        path.append((old, x.level))


def apply(pages, native, views, doc):
    if not ON or not any(view.strip() for view in views):
        return pages
    seen = looks(doc)
    lines = _lines(pages, native, seen, _read(views))
    weight, letters = Counter(), Counter()
    for key, found in seen.items():
        for look in found:
            if look[1]:
                weight[look[1]] += len(key)
                letters[look] += len(key)
    if "alike" in ON:
        _alike(lines, letters.most_common(1)[0][0] if letters else None)
    if "top" in ON:
        _top(lines, weight.most_common(1)[0][0] if weight else 0)
    result = list(pages)
    for x in reversed(lines):
        if x.level != x.was:
            page = result[x.page]
            end = x.at + x.was + 1 if x.was else x.at
            result[x.page] = page[:x.at] + "#" * x.level + " " + page[end:].lstrip(" ")
    return result
