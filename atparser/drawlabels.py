"""Handles labels of drawings made of loose text boxes in word processor files."""
from . import trace as tr

MANY = 3
SHORT = 60


def _label(kids):
    kids = [k for k in kids if k.get("t") != "p" or (k.get("text") or "").strip()]
    if len(kids) == 1 and kids[0].get("t") == "p":
        t = kids[0]["text"].strip()
        if len(t) <= SHORT and "\n" not in t:
            return kids[0]


def _rows(blocks):
    run, i, n = [], 0, len(blocks)
    while i <= n:
        b, j, kids = blocks[i] if i < n else {}, i + 1, None
        if b.get("shp"):
            while j < n and blocks[j].get("shp") == b["shp"]:
                j += 1
            kids = blocks[i:j]
        elif b.get("t") == "box":
            if not b.get("from"):
                kids = b.get("kids") or []
            yield from _rows(b.get("kids") or [])
        elif b.get("t") == "table":
            for row in b.get("rows") or []:
                for c in row:
                    yield from _rows(c.get("kids") or [])
        if kids is not None:
            run.append((i, j, _label(kids)))
        elif i == n or b.get("t") != "p" or (b.get("text") or "").strip():
            if len(run) >= MANY:
                yield blocks, run
            run = []
        i = j


def _form(run):
    from .lookrank import family
    n = sum(p is not None and family(p["text"]) is not None for _, _, p in run)
    return 2 <= n <= len(run) / 2


def found(blocks):
    return next(_rows(blocks), None) is not None


def labels(blocks):
    rows = [[p for _, _, p in run if p is not None] for _, run in _rows(blocks) if not _form(run) and sum(p is not None for _, _, p in run) >= max(MANY, .75 * len(run))]
    if not rows:
        return
    first = next(_heads(blocks), None)
    for row in rows:
        for p in row:
            if p.get("role") == "heading" and p is not first:
                p["role"] = "paragraph"
                p.pop("level", None)
                tr.fire("s-drawlabels", p["text"][:60])


def _heads(blocks):
    for b in blocks:
        if b.get("t") == "p" and b.get("role") == "heading":
            yield b
        yield from _heads(b.get("kids") or [])


def hide(blocks):
    kept = {"under": [], **{side: [b for b in blocks if b.get("aside") == side] for side in ("head", "tail")}}
    if kept["head"] or kept["tail"]:
        blocks[:] = [b for b in blocks if not b.get("aside")]
    first, put = next(_texts(blocks), None), []
    for bl, run in _rows(blocks):
        rest = [k for i, j, p in run if p is None for b in bl[i:j] for k in (b.get("kids") or [] if b.get("t") == "box" else [b])]
        if sum(p is not None for _, _, p in run) >= MANY and not _form(run) and not any(p is first for _, _, p in run) and \
                not any(k.get("t") not in ("p", "figure") or (k.get("text") or "").strip() for k in rest):
            put.append((bl, run[0][0], run[-1][1]))
    for bl, i, j in reversed(put):
        kept["under"].append(bl[i:j])
        bl[i:j] = [{"t": "figure", "kind": "drawing", "alt": "", "src": None, "page": bl[i].get("page"), "under": kept["under"][-1]}]
    return kept


def show(blocks, kept):
    back = _show(blocks)
    blocks[:0] = kept["head"]
    for under in reversed(kept["under"]):
        if id(under) not in back:
            blocks.extend(under)
    blocks.extend(kept["tail"])


def _show(blocks):
    i, back = 0, set()
    while i < len(blocks):
        b = blocks[i]
        if "under" in b:
            back.add(id(b["under"]))
            blocks[i:i + 1] = b["under"]
            for p in _texts(b["under"]):
                p.setdefault("role", "paragraph")
            continue
        for kids in [b.get("kids"), *(c.get("kids") for row in b.get("rows") or [] for c in row)]:
            if kids:
                back |= _show(kids)
        i += 1
    return back


def _texts(blocks):
    for b in blocks:
        if b.get("t") == "p" and (b.get("text") or "").strip():
            yield b
        yield from _texts(b.get("kids") or [])
        for row in b.get("rows") or []:
            for c in row:
                yield from _texts(c.get("kids") or [])


def order(blocks):
    for bl, run in _rows(blocks):
        a = 0
        while a < len(run):
            at = bl[run[a][0]].get("at")
            z = a + 1
            while z < len(run) and at and (bl[run[z][0]].get("at") or (None,))[0] == at[0] and run[z][0] == run[z - 1][1]:
                z += 1
            if at and z - a >= MANY:
                new = _page_order([bl[i]["at"][1:] for i, _, _ in run[a:z]])
                if new != sorted(new):
                    parts = [bl[i:j] for i, j, _ in run[a:z]]
                    bl[run[a][0]:run[z - 1][1]] = [b for k in new for b in parts[k]]
                    tr.fire("r-draworder", "", n=z - a)
            a = z


def _page_order(at):
    new, turn = list(range(len(at))), 0
    top = min(new, key=lambda k: at[k][1])
    if any(k != top and at[k][1] < at[top][1] + .8 * at[top][3] for k in new):
        top = None
    else:
        new.remove(top)
    for n, i in enumerate(new):
        x, y, w, h = at[i]
        for X, Y, W, H in (at[k] for k in new[n + 1:]):
            row = min(y + h, Y + H) - max(y, Y) > .5 * min(h, H)
            d = X + W / 2 - x - w / 2 if row else Y + H / 2 - y - h / 2
            turn += (d > 0) - (d < 0)
    return ([] if top is None else [top]) + (new if turn >= 0 else new[::-1])
