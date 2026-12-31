"""Indents nested lists the way CommonMark wants it: a child starts under the text of its parent, three spaces for `1. `, four for `10. `."""
import re

# a numbered item with something indented under it, at the start of the text or (found much faster) after a line break
_HEAD = re.compile(r"( *)\d{1,9}[.)] [^\n]*\n+\1 {2,}\S")
_NEED = re.compile(r"\n( *)\d{1,9}[.)] [^\n]*\n+\1 {2,}\S")
_ITEM = re.compile(r"( *)([-*+]|\d{1,9}[.)])( +)(?=\S)")
_FENCE = re.compile(r" *(`{3,}|~{3,})")
_BLOCK = re.compile(r"<(table|figure|pre)\b")


def nest(text):
    """The same Markdown with the children of numbered items moved under the text of the item."""
    if not (_HEAD.match(text) or _NEED.search(text)):
        return text
    out, items, fence, block, blank, shift = [], [], None, None, True, 0
    for ln in text.split("\n"):
        body = ln.lstrip(" ")
        ind = len(ln) - len(body)
        if fence:
            out.append(" " * (ind + shift) + body if body else ln)
            if body.startswith(fence) and not body.strip(fence[0]).strip():
                fence = None
            continue
        if block:
            out.append(ln)
            if "</" + block + ">" in ln:
                block = None
            continue
        if not body:
            out.append(ln)
            blank = True
            continue
        m = _ITEM.match(ln)
        if m and m[2][0].isdigit() and not (blank or items or int(m[2][:-1]) == 1):
            m = None
        if m:
            while items and items[-1][0] > ind - 2:
                items.pop()
            new = items[-1][3] + max(0, ind - items[-1][1]) if items else ind
            wide = len(m[2]) + (len(m[3]) if len(m[3]) < 5 else 1)
            items.append((ind, ind + wide, new, new + wide))
            out.append(" " * new + ln[ind:])
        else:
            if ind == 0 and (blank or body[0] in "#<`~|>"):
                items = []
            own = next((i for i in reversed(items) if i[0] + 2 <= ind), None)
            shift = own[2] - own[0] if own else 0
            if own and ind < own[1]:
                shift = own[3] - ind
            out.append(" " * (ind + shift) + body)
            f = _FENCE.match(ln)
            b = _BLOCK.match(body)
            if f:
                fence = f[1]
            elif b and "</" + b[1] + ">" not in ln:
                block = b[1]
        blank = False
    return "\n".join(out)
