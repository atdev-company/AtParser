"""Rules shared by the presentation readers."""
import math
import re
from contextvars import ContextVar

BUDGET = 34
MAX_REST = 400
_HEAD = re.compile(r"^#{1,6} [^\n]*$")
_WS = re.compile(r"\s+")
_SENT = re.compile(r"[.!?\u3002]\s*$")


def _one(t):
    return _WS.sub(" ", t or "").strip()


def _tok(t):
    c = sum(1 for x in t if x > "\u2e7f")
    return 0.65 * c + (len(t) - c) / 3.5


_DATE = re.compile(r"(?<!\d)(?<!\w\w, )(?<!\w\w,)(?:19|20)\d\d(?!\d)|\d{1,2}\s*[./]\s*\d{1,2}\s*[./]\s*\d{2,4}|\d{1,2}\s*\uc6d4|"
                   r"(?:jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|june?|july?|aug(?:ust)?|sept?(?:ember)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?)\.?,?\s+\d|"
                   r"\d\s*(?:st|nd|rd|th)?\s+(?:of\s+)?(?:january|february|march|april|may|june|july|august|september|october|november|december)\b", re.I)
_ISSUER = re.compile(r"\b(?:universit\w*|college|school|institut\w*|academy|department|dept|ministry|office|agency|authority|council|commission|committee|board|bureau|division|"
                     r"directorate|service[s]?|government|consortium|foundation|association|society|cent(?:er|re)|laborator\w*|hospital|clinic|bank|group|team|inc|ltd|llc|gmbh|plc|corp\w*|company|"
                     r"conference|congress|workshop|symposium|seminar|webinar|meeting|forum|summit|course|lecture|colloquium|convention)\b|"
                     r"[A-Z]{2,}[\- ]?\d{2,4}[\-/]\d+|(?:\ub300\ud559\uad50|\ud559\uad50|\ubcd1\uc6d0|\uc704\uc6d0\ud68c|\ud611\ud68c|\ud559\ud68c|\uc7ac\ub2e8|\uacf5\uc0ac|\uacf5\ub2e8|\uc13c\ud130|\uc5f0\uad6c\uc18c|\uc5f0\uad6c\uc6d0|\uc8fc\uc2dd\ud68c\uc0ac|\(\uc8fc\)|"
                     r"[\uac00-\ud7a3]{2,}(?:\uc2dc\uccad|\ub3c4\uccad|\uad6c\uccad|\uad70\uccad|\uad50\uc721\uccad|\ubd80|\ucc98|\uacfc|\ud300|\uc2e4|\uad6d|\ubcf8\ubd80|\ud68c\uc758|\uc138\ubbf8\ub098|\uc6cc\ud06c\uc20d|\uc124\uba85\ud68c)(?=$|[\s\u00b7,|/)]))", re.I)
_URL = re.compile(r"(?:https?://|www\.|doi\b|10\.\d{4,}/)\S*", re.I)
_PERSON = re.compile(r"@\w|\w@")
_BLANK = {w for w in ("name surname firstname lastname first last your presenter presenters speaker speakers author authors date place venue location organisation organization "
                      "affiliation institution title subtitle details detail other and or of the a s email e mail position here insert click tap to add edit enter type text event "
                      "company logo month year day dd mm yy yyyy xx xxx \uc774\ub984 \uc131\uba85 \ubc1c\ud45c\uc790 \uc18c\uc18d \ub0a0\uc9dc \uc77c\uc790 \ubd80\uc11c \uc9c1\uc704 \uc81c\ubaa9 \ubd80\uc81c\ubaa9 \ubd80\uc81c \uc785\ub825 \uc785\ub825\ud558\uc138\uc694 "
                      "\ub9c8\uc2a4\ud130 \ud3b8\uc9d1 \ud074\ub9ad\ud558\uc5ec \ud14d\uc2a4\ud2b8\ub97c \uc5ec\uae30\uc5d0").split()}
_WORD = re.compile(r"[^\W_]+")


def _words(t):
    return [w.casefold() for w in _WORD.findall(t)]


def _good_title(t):
    w = [x for x in _words(t) if any(c.isalpha() for c in x)]
    return len(w) >= 2 or bool(w) and len(w[0]) >= (3 if any(c > "\u2e7f" for c in w[0]) else 6)


_REF = re.compile(r"(?:[^\W\d_][\w'\u2019&.\- ]{1,40},? ?(?:et al\.?)?, ?\(?(?:1[5-9]|20)\d\d[a-z]?\)?\s*(?:;\s*|$)){2,}|[^\W\d_][\w'\u2019\-]+(?: [\w'\u2019&.\-]+)?, ?\(?(?:1[5-9]|20)\d\d[a-z]?\)?\s*")


def _template(t):
    w = _words(t)
    return bool(re.fullmatch(r"\s*(?:\[.*\]|<.*>|\{.*\}|\u2039.*\u203a)\s*", t)) or bool(w) and all(x in _BLANK for x in w)


def _content_line(t, title):
    if _PERSON.search(t) or _template(t) or _CAPT.match(t) or _REF.fullmatch(t.strip()) and not _DATE.search(t):
        return False
    t = _URL.sub("", t).strip()
    w = _words(t)
    if t.endswith((":", "\uff1a")) or not any(c.isalpha() for x in w for c in x) and not _DATE.search(t):
        return False
    if len(w) >= 4 and sum(1 for x in w if len(x) == 1 and x < "\u2e7f") >= 0.6 * len(w):
        return False
    if len([x for x in w if any(c.isalpha() for c in x)]) < 2 and not _DATE.search(t) and not (len(w) == 1 and len(w[0]) >= 4 and w[0] > "\u2e7f"):
        return False
    tw, big = set(_words(title)), {x for x in w if len(x) > 2 or x > "\u2e7f"}
    return not big or len(big & tw) < 0.6 * len(big)


def _size(b):
    return b.get("_vsize") or (b.get("style") or {}).get("size") or 0


def _long(t):
    return len(t) > 200 or len(t) > 100 and bool(_SENT.search(t)) or bool(_SENT.search(t)) and len(t.split()) > 12


def _front(blocks):
    first = min((b.get("page", 1) for b in blocks if b.get("t") != "break"), default=None)
    if first is None:
        return None
    title, tb, rest, more = "", None, [], []
    for b in blocks:
        if b.get("t") == "break" or b.get("page", 1) != first:
            continue
        if b["t"] in ("figure", "eq"):
            if b.get("data"):
                return None
            continue
        if b["t"] != "p":
            return None
        t = _one(b.get("text"))
        if not t or b.get("role") in ("header", "footer") or b.get("_unseen"):
            continue
        if b.get("slide_title") and not title:
            u = _URL.search(t)
            u = t[:u.start()].strip() if u else t
            if _good_title(u) and not (b.get("role") == "paragraph" and _long(u)) or not _long(t):
                title, tb = u if _good_title(u) else t, b
                continue
        if b.get("list") and not b.get("_lone") or _long(t):
            more.append((t, b))
        else:
            rest.append((t, b))
    if (any(b.get("list") for _, b in more) or sum(len(t) for t, _ in rest + more) > MAX_REST) and not any(_DATE.search(_URL.sub("", t)) or _ISSUER.search(t) for t, _ in rest + more if not _long(t)):
        return None
    if title and _good_title(title):
        ts = _size(tb)
        if ts and more and any(_size(b) >= ts / 1.1 for t, b in more if _long(t)):
            return None
        big = [(t, b) for t, b in rest if ts and _size(b) >= 1.2 * ts and len(t) <= 100 and not (_SENT.search(t) and len(t.split()) > 12) and len([w for w in _words(t) if any(c.isalpha() for c in w)]) >= 2]
        if big:
            top = max(_size(b) for _, b in big)
            big = [x for x in big if _size(x[1]) >= top - 0.5]
            title, ts, rest = " ".join(t for t, _ in big), top, [(title, tb)] + [x for x in rest if not any(x[1] is y[1] for y in big)]
    elif title:
        ts = _size(tb)
        big = [(t, b) for t, b in rest if ts and _size(b) >= 0.85 * ts and len(t) <= 100]
        if not big:
            return None
        title, rest = " ".join([title] + [t for t, _ in big]), [x for x in rest if not any(x[1] is y[1] for y in big)]
    else:
        title, rest = _untitled(rest)
        ts = max([_size(b) for _, b in rest] + [0])
    if not title or not _good_title(title) or _template(title):
        return None
    return title, ts, rest


def cover_lines(blocks):
    c = _front(blocks)
    return c and [c[0]] + [t for t, _ in c[2]]


def _untitled(lines):
    ln_ = [(t, b) for t, b in lines if _words(t)]
    if not 1 <= len(ln_) <= 8 or any(len(t) > 200 or (_SENT.search(t) and len(t.split()) > 6 and (b.get("style") or {}).get("size", 0) >= 10) for t, b in ln_):
        return "", []
    sz = [_size(b) for _, b in ln_]
    top = max(sz)
    big = [k for k, z in enumerate(sz) if z >= top - 0.5]
    bold = [k for k in big if (ln_[k][1].get("style") or {}).get("bold")]
    if 0 < len(bold) < len(big):
        big = bold
    if len(big) == len(ln_):
        big = big[:1]
    elif big != list(range(big[0], big[-1] + 1)):
        big = big[:1]
    return " ".join(ln_[k][0] for k in big), [x for k, x in enumerate(ln_) if k not in big]


def _cut(t, n):
    if _tok(t) <= n:
        return t
    out = ""
    for w in t.split(" "):
        if _tok(out + " " + w) > n:
            break
        out = (out + " " + w).strip()
    if not out:
        while t and _tok(t) > n:
            t = t[:-1]
        out = t
    return out + "\u2026"


def mark(blocks, mode="cover"):
    if len({b.get("page", 1) for b in blocks if b.get("t") != "break"}) < 3:
        return ""
    c = _front(blocks)
    if not c:
        return ""
    lines = [c[0]] + [t for t, _ in c[2]]
    title = _cut(lines[0], BUDGET)
    n, take = _tok(title), set()
    if mode == "cover":
        rest = [(k, t) for k, t in enumerate(lines[1:], 1) if not (_SENT.search(t) and len(t.split()) > 4) and _content_line(t, lines[0])]
        when = next((k for k, t in rest if _DATE.search(_URL.sub("", t))), None)
        rank = lambda k, t: 0 if k == when else 1 if _DATE.search(_URL.sub("", t)) or _ISSUER.search(t) else 2  # noqa: E731
        face = lambda k: (_size(c[2][k - 1][1]), bool((c[2][k - 1][1].get("style") or {}).get("bold")))  # noqa: E731
        alike = [face(k) for k, t in rest if rank(k, t) == 2]
        rest = [(k, t) for k, t in rest if rank(k, t) < 2 or alike.count(face(k)) < 3 or face(k)[0] >= c[1] > 0]
        seen = set()
        for k, t in sorted(rest, key=lambda x: (rank(*x), x[0])):
            if _norm(t) not in seen and n + _tok(t) + 1 <= BUDGET:
                take.add(k)
                seen.add(_norm(t))
                n += _tok(t) + 1
    t = " \u00b7 ".join([title] + [lines[k] for k in sorted(take)])
    return "<!-- document: %s -->" % comment_text(t)


def comment_text(t):
    return re.sub(r"-(?=-)", "- ", t.replace("<", "\u2039").replace(">", "\u203a")).strip()


def put(page_mds, tag):
    if not tag:
        return page_mds
    if not isinstance(tag, str):
        from . import docmark
        return docmark.put(page_mds, tag)
    first = next((p for p, m in page_mds if m), None)
    out = []
    for p, m in page_mds:
        if m and p != first:
            bl = m.split("\n\n")
            hd, deep = [], 0
            for x in bl:
                hd.append(deep == 0 and bool(_HEAD.match(x)))
                if "figure" in x:
                    deep = max(0, deep + x.count("<figure") - x.count("</figure>"))
            new = [] if hd[0] else [tag]
            for k, x in enumerate(bl):
                new.append(x)
                if hd[k] and not (k + 1 < len(bl) and hd[k + 1]):
                    new.append(tag)
            m = "\n\n".join(new)
        out.append((p, m))
    return out


TAG = ContextVar("atparser_context_tag", default="")


_NUM = re.compile(r"[-\u2013\u2014\s|]*(?:slide|page|p\.|pagina|p\u00e1gina|p\u00e1g\.?|seite|folie|diapositiv[ae]|\uc2ac\ub77c\uc774\ub4dc|\ud398\uc774\uc9c0)?\s*(\d{1,3})(?:\s*(?:/|of)\s*\d{1,3})?[-\u2013\u2014\s|]*", re.I)
_FTOK = r"[<\u2039]\s*(?:#|number|\ubc88\ud638|\uc22b\uc790)\s*[>\u203a]"
_FIELD = re.compile(r"(?:(?:slide|page|p\.|pagina|p\u00e1gina|p\u00e1g\.?|seite|folie|diapositiv[ae]|\uc2ac\ub77c\uc774\ub4dc|\ud398\uc774\uc9c0)\s*)?" + _FTOK + r"[\s|/\u00b7\-\u2013\u2014]*", re.I)


_CAPT = re.compile(r"\s*(?:fig(?:ure|\.)?|image|photo|picture|source|sources|abb(?:ildung|\.)?|bild|foto|quelle|tab(?:le|\.)?|\uadf8\ub9bc|\uc0ac\uc9c4|\ud45c|\ucd9c\ucc98|\uc790\ub8cc)\b", re.I)


def _norm(t):
    return re.sub(r"[\W_]+", "", t or "").casefold()


def _box_text(it):
    bb, kind, bl = it
    if kind != "text" or not bb or not (1 <= len(bl) <= 2) or any(b.get("t") != "p" or b.get("list") or b.get("slide_title") for b in bl):
        return None
    t = _one(" ".join(b.get("text", "") for b in bl))
    return (t, bb[0], bb[1]) if 0 < len(t) <= 120 else None


def _places(hits, n, H):
    out, left = [], list(hits)
    while left:
        _, x, y = left[0]
        near = [h for h in left if abs(h[1] - x) <= 0.02 * H and abs(h[2] - y) <= 0.02 * H]
        left = [h for h in left if h not in near]
        if len({h[0] for h in near}) >= max(3, n / 3.0):
            out.append((x, y))
    return out


def footers(slides, H):
    texts, nums, fld = {}, {}, {}
    for k, its in enumerate(slides, 1):
        for it in its:
            r = _box_text(it)
            if r is None:
                continue
            t, x, y = r
            if _FIELD.search(t):
                fld.setdefault((round(x / (0.02 * H)), round(y / (0.02 * H))), set()).add(k)
            m = _NUM.fullmatch(t)
            if m:
                if y >= 0.85 * H:
                    nums.setdefault(int(m.group(1)) - k, set()).add(k)
            elif y >= 0.9 * H and len(_norm(t)) >= 4 and not _CAPT.match(t):
                texts.setdefault(_norm(t), []).append((k, x, y))
    n = len(slides)
    run = {t: p for t, h in texts.items() for p in [_places(h, n, H)] if p}
    return {"texts": run, "shifts": {d for d, ks in nums.items() if len(ks) >= 3}, "fields": {p for p, ks in fld.items() if len(ks) >= 3}}


def is_footer(it, k, H, run):
    r = _box_text(it)
    if r is None:
        return False
    t, x, y = r
    if len(t) <= 20 and _FIELD.search(t) and not _FIELD.sub("", t).strip(" |/-\u2013\u2014\u00b7"):
        return True
    m = _NUM.fullmatch(t)
    if m:
        d = int(m.group(1)) - k
        return (d == 0 and y >= 0.9 * H) or (d in run["shifts"] and y >= 0.85 * H)
    return y >= 0.9 * H and any(abs(x - a) <= 0.02 * H and abs(y - b) <= 0.02 * H for a, b in run["texts"].get(_norm(t), ()))


def strip_field(it, H, run):
    if not run["fields"]:
        return
    r = _box_text(it)
    if r is None or not _FIELD.search(r[0]):
        return
    px, py = round(r[1] / (0.02 * H)), round(r[2] / (0.02 * H))
    if any(abs(px - a) <= 1 and abs(py - b) <= 1 for a, b in run["fields"]):
        for b in it[2]:
            b["text"] = _FIELD.sub("", b.get("text") or "").strip()


_ADDRESS = re.compile(r"\s*(?:https?://\S+|(?:[\w\-]+\.)+[a-z]{2,}(?:/\S*)?)\s*", re.I)


def _no_title(t, after):
    if _ADDRESS.fullmatch(t.get("text") or ""):
        return True
    n = next((b for b in after if b.get("t") == "p" and _one(b.get("text"))), None)
    if n is None or n.get("list") or len(_one(n["text"])) > 80 or n.get("_it") == t.get("_it") or not n.get("_bx") or not t.get("_bx"):
        return False
    a, b = t.get("style") or {}, n.get("style") or {}
    return a.get("size") == b.get("size") and bool(a.get("bold")) == bool(b.get("bold")) and min(abs(t["_bx"][0] - n["_bx"][0]), abs(t["_bx"][1] - n["_bx"][1])) <= 3


def _smaller_above(b, t, H=0):
    x, y, sb, st = b.get("_bx"), t.get("_bx"), (b.get("style") or {}).get("size"), (t.get("style") or {}).get("size")
    if not x or not y or not sb or not st or sb >= st - 0.01:
        return False
    return bool(b.get("list")) or st >= 1.8 * sb or min(x[0] + x[2], y[0] + y[2]) - max(x[0], y[0]) >= 0.5 * min(x[2], y[2]) and \
        (y[1] - x[1] - x[3] <= 1.2 * st or y[1] <= 0.2 * H)


def _passable(part, k, H=0):
    t = part[k]
    top, box = t.get("_top"), t.get("_it")
    lines, guess = 0, bool(t.get("implicit_title"))
    if guess and _no_title(t, part[k + 1:]):
        return False
    for b in part[:k]:
        if b.get("t") == "figure" or b.get("chart_lbl"):
            continue
        if guess and len(_norm(b.get("text"))) > 3 and not _smaller_above(b, t, H):
            return False
        x = _one(b.get("text"))
        if b.get("t") != "p" or b.get("outline") or (box is not None and b.get("_it") == box):
            return False
        if not x:
            continue
        if b.get("list"):
            if top is None or b.get("_top") is None or top > b["_top"] + 2:
                return False
            continue
        lines += 1
        if lines > 1 or len(x) > 80 or (_SENT.search(x) and len(x.split()) > 6):
            return False
    return True


def title_first(blocks, H=0):
    out, i, n = [], 0, len(blocks)
    while i < n:
        j, pg = i, blocks[i].get("page")
        while j < n and blocks[j].get("page") == pg:
            j += 1
        part = blocks[i:j]
        k = next((x for x, b in enumerate(part) if b.get("slide_title") and b.get("outline") == 1), None)
        if k and _passable(part, k, H):
            part = [part[k]] + part[:k] + part[k + 1:]
        out.extend(part)
        i = j
    return clean(out)


def number_boxes(items):
    for n, (bb, _, bl) in enumerate(items):
        if len(bl) == 1 and bl[0].get("list"):
            bl[0]["_lone"] = True
        for b in bl:
            b["_it"], b["_top"], b["_bx"] = n, bb[1] / 12700.0 if bb else None, [v / 12700.0 for v in bb] if bb else None


def clean(blocks):
    for b in blocks:
        for k in ("_top", "_it", "_bx", "_arrow", "_body"):
            b.pop(k, None)
    return blocks


def seen_box(bb, kind, bl, drawn, width, anchor=None):
    if kind != "text" or drawn or any(b.get("t") != "p" or not (b.get("style") or {}).get("size") for b in bl):
        return list(bb), list(bb)
    x, y, w, h = [v / 12700.0 for v in bb]
    lines, high, al = 0.0, 7.2, set()
    for b in bl:
        sz = b["style"]["size"]
        room = max(w - 14.4 - (18.0 * (1 + (b["list"].get("level") or 0)) if b.get("list") else 0), sz)
        for t in (b.get("text") or "").split("\n"):
            n = width(t, sz) * 1.05
            lines = max(lines, n)
            high += sz * 1.2 * max(1, math.ceil(n / room))
        high += 0.3 * sz
        al.add("LIST" if b.get("list") else ((b.get("pinfo") or {}).get("align") or "START").upper())
    if len(al) == 1 and "LIST" not in al and lines + 14.4 < w:
        a = al.pop()
        x, w = x + (w - lines - 14.4) / 2 if a == "CENTER" else x + w - lines - 14.4 if a in ("END", "RIGHT") else x, lines + 14.4
    full = [v * 12700 for v in (x, y, w, h)]
    if anchor and high < 0.75 * h:
        y, h = y + (h - high) / 2 if anchor == "middle" else y + h - high if anchor == "bottom" else y, high
    return full, [v * 12700 for v in (x, y, w, h)]


def _line(it):
    return next(((b.get("style") or {}).get("size") or 18.0 for b in it[2] if b.get("t") == "p"), 18.0) * 1.2 * 12700


def _cover(a, b):
    ax, ay, aw, ah = a
    bx, by, bw, bh = b
    if ax + aw <= bx or bx + bw <= ax or ay + ah <= by or by + bh <= ay or bw * bh <= 0:
        return 0.0
    return (min(ax + aw, bx + bw) - max(ax, bx)) * (min(ay + ah, by + bh) - max(ay, by)) / (bw * bh)


def _touch(a, a1, b, b1):
    h = min(a[1] + a[3], b[1] + b[3]) - max(a[1], b[1])
    return 0 < h <= 0.3 * min(a[3], b[3]) and min(a1[1] + a1[3], b1[1] + b1[3]) <= max(a1[1], b1[1])


def _around(bbs):
    x, y = min(b[0] for b in bbs), min(b[1] for b in bbs)
    return [x, y, max(b[0] + b[2] for b in bbs) - x, max(b[1] + b[3] for b in bbs) - y]


class _Node:
    __slots__ = ("kind", "box", "frame", "it", "kids")

    def __init__(self, kind, box, frame=None, it=None, kids=()):
        self.kind, self.box, self.frame, self.it, self.kids = kind, box, frame, it, list(kids)

    def texts(self):
        return 1 if self.kind == "text" else sum(k.texts() for k in self.kids)


def _tree(items, paths, seen, boxes):
    root, at = [], {}

    def place(path):
        for d in range(1, len(path) + 1):
            if path[:d] not in at:
                at[path[:d]] = _Node("unit", None)
                (at[path[:d - 1]].kids if d > 1 else root).append(at[path[:d]])
        return at[path].kids if path else root
    full = [seen(it) for it in items]
    for k, it in enumerate(items):
        box = full[k][0]
        if full[k][1] != box and any(j != k and _cover(b, box) < 0.95 and (max(_cover(box, b), _cover(b, box)) > 0.1 or _touch(box, full[k][1], b, t)) for j, (b, t) in enumerate(full)):
            box = full[k][1]
        kind = "text" if it[1] == "title" else it[1]
        for j, (b, _) in enumerate(full):
            v = box[1] + box[3] - b[1]
            if j != k and kind == "text" and items[j][1] in ("text", "title") and full[k][0][2] < 0.98 * it[0][2] and b[2] < 0.98 * items[j][0][2] and box[1] < b[1] and 0 < v <= 0.15 * min(box[3], b[3]):
                box = [box[0], box[1], box[2], box[3] - v]
        place(tuple(paths(it[2]))).append(_Node(kind, box, it[0] if kind == "text" else None, it))
    for bb, path in boxes:
        place(tuple(path)).append(_Node("card", list(bb), bb))

    def close(nodes):
        out = []
        for n in nodes:
            if n.kind == "unit":
                n.kids = close(n.kids)
                if not n.kids:
                    continue
                if len(n.kids) == 1:
                    n = n.kids[0]
                else:
                    n.box = _around([k.box for k in n.kids])
            out.append(n)
        return out
    return close(root)


def _settle(nodes):
    for _ in range(40):
        for u in [n for n in nodes if n.kind == "unit"]:
            for v in nodes:
                if v is u or v.kind == "card" or not v.texts():
                    continue
                inside, around = _cover(u.box, v.box), _cover(v.box, u.box)
                if max(inside, around) <= (0.3 if v.kind == "unit" else 0.1) or around >= 0.95:
                    continue
                if inside >= 0.5 and v.box[2] * v.box[3] < u.box[2] * u.box[3]:
                    nodes = [n for n in nodes if n is not v]
                    u.kids.append(v)
                    u.box = _around([u.box, v.box])
                else:
                    k = next(k for k, n in enumerate(nodes) if n is u)
                    nodes = nodes[:k] + u.kids + nodes[k + 1:]
                break
            else:
                continue
            break
        else:
            return nodes
    return nodes


def unit_order(items, order, paths, seen, boxes=()):
    def arrange(nodes):
        nodes = _settle(nodes)
        if len(nodes) == 1:
            return [nodes[0].it] if nodes[0].it is not None else arrange(nodes[0].kids)
        hold = []
        for q in nodes:
            f = q.frame
            if f is None:
                continue
            ins = [p for p in nodes if p is not q and p.kind != "card" and _cover(f, p.box) >= 0.8 and f[2] * f[3] >= 1.5 * p.box[2] * p.box[3]]
            if q.kind == "text" or len(ins) >= 2 and sum(p.texts() for p in ins) >= 2 and \
                    not any(p.kind == "text" and p not in ins and _cover(p.box, f) < 0.95 and _cover(f, p.box) > 0.15 for p in nodes):
                hold.append(q)
        kids, inner = {}, set()
        for p in nodes:
            if p.kind == "card" and p not in hold:
                inner.add(p)
                continue
            best = None
            for q in hold:
                f = q.frame
                if q is p or p.kind == "figure" and q.kind == "text" or f[2] * f[3] < 1.5 * p.box[2] * p.box[3] or _cover(f, p.box) < 0.8:
                    continue
                if best is None or f[2] * f[3] < best.frame[2] * best.frame[3]:
                    best = q
            if best is not None:
                kids.setdefault(best, []).append(p)
                inner.add(p)

        def rank(ns):
            st, top = [], None
            for n in sorted(ns, key=lambda n: n.box[1]):
                its = ([n.it] if n.it is not None else arrange(n.kids) if n.kids else []) + (rank(kids[n]) if n in kids else [])
                if not its:
                    continue
                bb, ln_ = _around([n.box] + [k.box for k in kids[n]]) if n in kids else list(n.box), _line(its[0])
                if top is not None and bb[1] - top[0] < 0.5 * min(ln_, top[1]):
                    bb[1] = top[0]
                else:
                    top = (bb[1], ln_)
                st.append(((bb, "unit" if n.kind == "card" else n.kind, its[0][2]), its))
            by = {id(t): its for t, its in st}
            return [i for t in order([t for t, _ in st]) for i in by[id(t)]]
        return rank([n for n in nodes if n not in inner])
    titles = [i for i in items if i[1] == "title"]
    if len(titles) > 1 and all(i[0] for i in titles):
        titles = []
    rest, nobox = [i for i in items if not any(i is t for t in titles) and i[0]], [i for i in items if not any(i is t for t in titles) and not i[0]]
    return titles + (arrange(_tree(rest, paths, seen, boxes)) if len(rest) > 1 else rest) + nobox
