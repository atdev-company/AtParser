"""Computes numbers that a style sheet prints before headings and captions."""
import re

from .cssbox import _COMMENT, _RULE, _match_compound, _match_up, _parse_decls, _parse_selector, _spec
from .listlabel import _unesc

HEADS = {"h1", "h2", "h3", "h4", "h5", "h6", "caption", "figcaption"}
SPELLED = {"p", "div", "dt", "summary"}
LONGEST = 24
_PROPS = {"content", "counter-reset", "counter-increment", "counter-set", "display", "visibility"}
_MEDIA = re.compile(r"@media[^{]*\{(?:[^{}]*\{[^{}]*\})*[^{}]*\}")
_PSEUDO = re.compile(r"::?(before|after)\s*$", re.I)
_PIECE = re.compile(r"\"((?:[^\"\\]|\\.)*)\"|'((?:[^'\\]|\\.)*)'|(counters?)\(\s*([\w-]+)\s*(?:,\s*(?:\"([^\"]*)\"|'([^']*)')\s*)?(?:,\s*([\w-]+)\s*)?\)|(\S+)")
_ROMAN = ((1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i"))
_HANGUL = "가나다라마바사아자차카타파하"


def _written(n, style):
    style = (style or "decimal").lower()
    if style == "decimal-leading-zero":
        return "%02d" % n
    if n > 0 and style.endswith(("-alpha", "-latin")):
        s = ""
        while n:
            n, k = divmod(n - 1, 26)
            s = chr(97 + k) + s
        return s.upper() if style.startswith("upper") else s
    if 0 < n < 4000 and style.endswith("-roman"):
        s = ""
        for v, c in _ROMAN:
            s, n = s + c * (n // v), n % v
        return s.upper() if style.startswith("upper") else s
    if style == "hangul" and 0 < n <= len(_HANGUL):
        return _HANGUL[n - 1]
    return str(n)


def _names(v, default):
    out = []
    for w in (v or "").split():
        if re.fullmatch(r"[+-]?\d+", w):
            if out:
                out[-1] = (out[-1][0], int(w))
        elif w.lower() != "none":
            out.append((w, default))
    return out


class _Sheet:
    def __init__(self, css):
        self.rules, self.sure = [], True
        for sel, body in _RULE.findall(_MEDIA.sub("", _COMMENT.sub("", css))):
            decls = [(p, v, imp) for p, v, imp in _parse_decls(body) if p in _PROPS]
            if "@" in sel or not decls:
                continue
            for one in sel.split(","):
                m = _PSEUDO.search(one.strip())
                chain = _parse_selector(re.sub(r"^:root\b", "html", _PSEUDO.sub("", one.strip()) or "*"))
                if chain is not None:
                    self.rules.append((_spec(chain), len(self.rules), chain, m.group(1).lower() if m else None, decls))
                elif any(p.startswith("counter") for p, _, _ in decls):
                    self.sure = False
        self.rules.sort(key=lambda r: r[:2])

    def of(self, el, pseudo=None):
        out, strong = {}, set()
        own = [(None, None, None, None, [d for d in _parse_decls(el.get("style")) if d[0] in _PROPS])] if pseudo is None and el.get("style") else []
        for _, _, chain, ps, decls in self.rules + own:
            if ps == pseudo and (chain is None or _match_compound(el, chain[0][0]) and _match_up(el, chain, 0)):
                for p, v, imp in decls:
                    if imp or p not in strong:
                        out[p] = v
                        strong.update([p] if imp else [])
        return out


def _count(props, el, home, scopes):
    for name, v in _names(props.get("counter-reset"), 0):
        have = scopes.setdefault(name, [])
        if have and have[-1][0] is home:
            have.pop()
        have.append([home, v, el])
    for prop, default in (("counter-increment", 1), ("counter-set", 0)):
        for name, v in _names(props.get(prop), default):
            have = scopes.setdefault(name, [])
            if not have:
                have.append([home, 0, el])
            have[-1][1] = have[-1][1] + v if prop == "counter-increment" else v


def _label(content, scopes):
    out, counted = "", False
    for m in _PIECE.finditer(content or ""):
        if m[1] is not None or m[2] is not None:
            out += _unesc(m[1] if m[1] is not None else m[2])
        elif m[3]:
            have, counted = [v for _, v, _ in scopes.get(m[4], [])] or [0], True
            out += (m[5] or m[6] or "").join(_written(v, m[7]) for v in have) if m[3] == "counters" else _written(have[-1], m[7])
        else:
            return None
    return "".join(c for c in out if not "\ue000" <= c <= "\uf8ff"), counted


def take(root, css):
    if "counter" not in (css or "") or "content" not in css:
        return 0
    sheet, scopes, done = _Sheet(css), {}, 0
    printed = [chain for _, _, chain, ps, decls in sheet.rules if ps == "before" and any(p == "content" and "counter" in v for p, v, _ in decls)]
    if not sheet.sure or not any(_match_compound(el, chain[0][0]) and _match_up(el, chain, 0) for chain in printed for el in root.iter(*HEADS, *SPELLED)):
        return 0
    todo = [(root, False)]
    while todo:
        el, left = todo.pop()
        if left:
            for have in scopes.values():
                while have and (have[-1][0] is el or have[-1][2] is el and len(have) > 1):
                    have.pop()
            continue
        if not isinstance(el.tag, str):
            continue
        props = sheet.of(el)
        if (props.get("display") or "").lower() == "none" or el.tag in ("head", "script", "style", "template"):
            continue
        _count(props, el, el.getparent(), scopes)
        before = sheet.of(el, "before")
        if before.get("content") and (before.get("display") or "").lower() != "none":
            _count(before, el, el, scopes)
            label, counted = _label(before["content"], scopes) or ("", False)
            words = " ".join(label.split())
            if counted and 0 < len(words) <= LONGEST and (before.get("visibility") or "").lower() != "hidden" and \
                    (el.tag in HEADS or el.tag in SPELLED and any(c.isalpha() for c in words)) and "".join(el.itertext()).strip():
                el.text = words + ("" if words[-1] in "([{" else " ") + (el.text or "").lstrip()
                done += 1
        todo.append((el, True))
        todo.extend((kid, False) for kid in reversed(el))
    return done
