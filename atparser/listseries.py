"""Assigns list depth from the numbers of the surrounding list."""
import re
from collections import Counter

from .trace import fire

_NUM = re.compile(r"(\W*)((?:\d+\.)*)(\d+|[A-Za-z]{1,5})(\W*)$")
_ROMAN = {"i": 1, "v": 5, "x": 10, "l": 50, "c": 100}


def _roman(s):
    v = [_ROMAN.get(c, 0) for c in s.lower()]
    return None if not v or 0 in v else sum(-a if a < b else a for a, b in zip(v, v[1:] + [0]))


def read(markers):
    out, last = [], {}
    for t in markers:
        m = _NUM.match((t or "").strip())
        if not m:
            out.append((("\u2022",), "", None))
            continue
        pre, up, s, post = m.groups()
        if s.isdigit():
            way = [("1", int(s))]
        else:
            r, one, low = _roman(s), len(s) == 1, "" if s.islower() else "A"
            way = ([(low + "a", ord(s.lower()) - 96)] if one else []) + ([(low + "i", r)] if r else [])
        if not way:
            out.append((("\u2022",), "", None))
            continue
        ks = [((pre, post, w, up.count(".")), v) for w, v in way]
        k, v = next(((k, v) for k, v in ks if last.get(k) == (up, v - 1)), None) or next(((k, v) for k, v in ks if v == 1), ks[0])
        last[k] = up, v
        out.append((k, up, v))
    return out


def _run(run):
    lv = lambda n: run[n][0]["list"].get("level") or 0  # noqa: E731
    left = lambda n: (run[n][0].get("pinfo") or {}).get("left") or 0  # noqa: E731
    i, held = 0, {}
    while i < len(run):
        d, (kind, up, val) = lv(i), run[i][1]
        held = {k: v for k, v in held.items() if k <= d}
        j, end = i + 1, None
        while val is not None and j < len(run) and lv(j) >= d:
            if lv(j) == d:
                if run[j][1] == (kind, up, val + 1):
                    end = j
                    break
                if run[j][1][0] == kind or left(i) and 0 < left(j) < left(i) - 100:
                    break
            j += 1
        if val is not None and end is None:
            end = i + 1
            while end < len(run) and (lv(end) > d or run[end][1][0] in held.get(d, ()) or run[end][1][1] == "%s%d." % (up, val)):
                end += 1
        inner = [n for n in range(i + 1, end or i + 1) if lv(n) == d]
        if not inner:
            i += 1
            continue
        held.setdefault(d, set()).update(run[n][1][0] for n in inner)
        fire("s-itemnest", run[inner[0]][0].get("text", "")[:60], n=len(inner), under=run[i][0]["list"].get("marker"))
        own = {(lv(n), run[n][1][0]) for n in range(i + 1, inner[0])}
        for n in range(inner[0], end):
            if (lv(n), run[n][1][0]) not in own:
                run[n][0]["list"]["level"] = min(5, lv(n) + 1)
        _run(run[i + 1:end])
        i = end


def _alike(run, holds):
    lv = lambda n: run[n][0]["list"].get("level") or 0  # noqa: E731
    left = lambda n: (run[n][0].get("pinfo") or {}).get("left") or 0  # noqa: E731
    i = 1
    while i < len(run):
        (a, _, va), (b, _, vb), d = run[i - 1][1], run[i][1], lv(i)
        if a == b or va is None or lv(i - 1) != d or vb not in (None, 1) or holds[(a, b)] < 2 or holds[(b, a)] or left(i - 1) and 0 < left(i) < left(i - 1) - 100:
            i += 1
            continue
        end = i
        while end < len(run) and (lv(end) > d or lv(end) == d and run[end][1][0] == b):
            end += 1
        fire("s-itemnest", run[i][0].get("text", "")[:60], n=sum(lv(n) == d for n in range(i, end)), under=run[i - 1][0]["list"].get("marker"), alike=holds[(a, b)])
        for n in range(i, end):
            run[n][0]["list"]["level"] = min(5, lv(n) + 1)
        i = end


_TOC = re.compile(r"(?i)(?:toc|contents|verzeichnis|\ubaa9\ucc28)\s*\d")


def nest(blocks):
    runs = [list(zip(r, read([b["list"].get("marker") for b in r]))) for r in _runs(blocks) if len(r) > 1]
    for r in runs:
        _run(r)
    holds = Counter()
    for r in runs:
        for (x, kx), (y, ky) in zip(r, r[1:]):
            if (y["list"].get("level") or 0) == (x["list"].get("level") or 0) + 1:
                holds[(kx[0], ky[0])] += 1
    for r in runs:
        _alike(r, holds)


def _runs(blocks):
    out, run = [], []
    for b in blocks:
        if b["t"] == "p" and b.get("list") and b.get("role", "paragraph") == "paragraph" and not b["list"].get("note") and not b.get("_tocl") and \
                not _TOC.match((b.get("pinfo") or {}).get("style_name") or ""):
            run.append(b)
            continue
        if b["t"] == "p" and not (b.get("text") or "").strip() or b["t"] == "break":
            continue
        out.append(run)
        run = []
        for k in ("kids", "blocks", "items"):
            if isinstance(b.get(k), list):
                out += _runs(b[k])
        for r in b.get("rows") or []:
            for c in r:
                if isinstance(c, dict) and isinstance(c.get("kids"), list):
                    out += _runs(c["kids"])
    return out + [run]
