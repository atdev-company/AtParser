"""Repairs the depth of list items in HWP and HWPX documents."""
from .trace import fire

_CLASS = {}
for _i, _s in enumerate(("\u25a1\u25a0\u25c6\u25c7\u25a3\u274f\u2751\u25fc\u25fb\u25a2\u25c8", "\u25cb\u25cf\u25ce\u3147\u25e6\u274d\u26ac\u110b\u25ef\uffee", "-\u2013\u2014\u2015\u2212\u2010", "*\u203b")):
    for _c in _s:
        _CLASS[_c] = _i
NOTE = 3
APART = 3.0


def mark_class(b):
    return _CLASS.get((b.get("text") or "").lstrip()[:1])


def mark_x(b, unit):
    pi = b.get("pinfo") or {}
    if pi.get("align") in ("CENTER", "RIGHT") or "left" not in pi:
        return None
    blank = 0.0
    for seg in pi.get("rsegs") or ():
        t = seg[0]
        n = len(t) - len(t.lstrip(" \u00a0\u3000"))
        blank += sum(1.0 if c == "\u3000" else 0.5 for c in t[:n]) * (seg[1] or 10.0)
        if n < len(t):
            break
    return (pi["left"] + max(0, pi.get("indent") or 0)) * unit / 100.0 + blank


def _runs(blocks):
    run = []
    for b in blocks:
        role = b.get("role", "paragraph")
        if b["t"] == "p" and b.get("list") and role == "paragraph" and not b["list"].get("explicit"):
            run.append(b)
            continue
        if b["t"] == "p" and (not (b.get("text") or "").strip() or role in ("comment", "header", "footer") or role == "paragraph" and mark_class(b) == NOTE):
            continue
        if run:
            yield run
            run = []
        if b["t"] == "box":
            yield from _runs(b.get("kids") or [])
    if run:
        yield run


def _below(c, x, d, y):
    return c > d or c < d <= c + 1.5 and x is not None and y is not None and x > y + APART


def relevel(blocks, unit):
    for run in _runs(blocks):
        cls, xs, lv = [mark_class(b) for b in run], [mark_x(b, unit) for b in run], [b["list"].get("level", 0) for b in run]
        if cls[0] is None:
            continue
        for i in range(1, len(run)) if lv[0] <= cls[0] else ():
            j = next((j for j in range(i - 1, -1, -1) if lv[j] < lv[i] and cls[j] is not None), None)
            if j is not None and cls[i] is not None and cls[i] < cls[j] and not _below(cls[i], xs[i], cls[j], xs[j]):
                break
        else:
            if lv[0] <= cls[0]:
                continue
        stack = [(c, None) for c in range(cls[0])][-lv[0]:] if lv[0] else []
        for i, b in enumerate(run):
            if cls[i] is None:
                same = None
                for _ in range(1 + lv[i - 1] - lv[i]):
                    same = stack.pop() if stack else None
                mine = same if same and lv[i] == lv[i - 1] else ((stack[-1][0] if stack else -1) + 0.5, xs[i])
            else:
                mine = cls[i], xs[i]
                while stack and not _below(*mine, *stack[-1]):
                    stack.pop()
            new = min(len(stack), 5)
            stack.append(mine)
            if new != b["list"].get("level", 0):
                fire("s-hwplist", b["text"].strip()[:60], before=b["list"].get("level", 0), after=new)
                b["list"]["level"] = new
