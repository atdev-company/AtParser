"""Handles pictures of web pages that are not image elements."""
import re

from lxml import etree
from lxml import html as LH

from . import figvlm, postable

LEAST = 48
LABEL = 80
_LEN = re.compile(r"\s*([\d.]+)\s*(px|pt|pc|cm|mm|in|r?em|)\s*(?:!\s*important\s*)?")
_PX = {"": 1, "px": 1, "pt": 4 / 3, "pc": 16, "cm": 37.8, "mm": 3.78, "in": 96, "em": 16, "rem": 16}
_UNSEEN = {"defs", "symbol", "clippath", "mask", "pattern", "marker", "title", "desc", "metadata", "style", "script"}
_OFF = re.compile(r"display\s*:\s*none|visibility\s*:\s*hidden|(?:^|;)\s*opacity\s*:\s*0(?:\.0*)?\s*(?:;|$)")
_RULE = re.compile(r"([^{}]+)\{([^{}]*)\}")
_NOTE = re.compile(r"/\*.*?\*/", re.S)
_COMPOUND = re.compile(r"([a-z][a-z0-9]*)?((?:[.#][\w-]+)+)", re.I)
_BACK = re.compile(r"""\bbackground(?:-image)?\s*:[^;{}"']*?\burl\(\s*(?:"([^"]*)"|'([^']*)'|([^)\s"']*))\s*\)([^;{}]*)""", re.I)
_SHIFTED = re.compile(r"(?:^|\s)-\d*\.?\d+(?:px|pt|r?em)\b|background-position[^;]*:\s*[^;]*-\d")
_FILLED = {"img", "svg", "picture", "video", "canvas", "object", "embed", "iframe", "image", "input", "table", "math"}
_PAINT = re.compile(r"background(?:-color|-image)?\s*:(?!\s*(?:none|transparent|inherit|#fff(?:fff)?|white)\s*(?:;|$|!))", re.I)
_PICTURE = re.compile(r"\.(?:svg|png|jpe?g|gif|webp|bmp)(?:[?#].*)?$", re.I)


def _name(e):
    return e.tag.rsplit("}", 1)[-1].rsplit(":", 1)[-1].lower() if isinstance(e.tag, str) else ""


def _hidden(e):
    return e.get("display") == "none" or e.get("visibility") == "hidden" or e.get("hidden") is not None or _OFF.search(e.get("style") or "") is not None


def _length(*values):
    m = next((m for v in values if (m := _LEN.fullmatch(v or "")) and m[1].count(".") < 2 and m[1] != "."), None)
    return float(m[1]) * _PX[m[2]] if m else 0


def _style(text):
    return {k.strip().lower(): v for k, _, v in (p.partition(":") for p in (text or "").split(";"))}


def labels(svg):
    out = []

    def words(e, parts):
        parts[-1] += e.text or ""
        for c in e:
            n = _name(c)
            if n and n not in _UNSEEN and not _hidden(c):
                if n == "tspan" and parts[-1].strip():
                    if c.get("x") is not None and c.get("x") != (e.get("x") or c.get("x")) and c.get("dy") is None:
                        parts.append("")
                    elif c.get("x") is not None or c.get("dy") is not None:
                        parts[-1] += " "
                elif n in ("div", "p", "br", "li"):
                    parts[-1] += " "
                words(c, parts)
            parts[-1] += c.tail or ""
        return parts

    def walk(e):
        for c in e:
            n = _name(c)
            if not n or n in _UNSEEN or _hidden(c):
                continue
            if n in ("text", "foreignobject"):
                out.extend(t for t in (" ".join(p.split()) for p in words(c, [""])) if t)
            else:
                walk(c)
    walk(svg)
    return out


def size(svg):
    style = _style(svg.get("style"))
    w, h = (_length(style.get(k), svg.get(k)) for k in ("width", "height"))
    box = [float(v) for v in re.findall(r"-?\d*\.?\d+(?:e-?\d+)?", svg.get("viewbox") or svg.get("viewBox") or "")]
    if len(box) == 4 and min(box[2:]) > 0:
        if not w and not h:
            k = min(1, 1200 / max(box[2:])) if max(box[2:]) >= 300 else 600 / max(box[2:])
            w, h = box[2] * k, box[3] * k
        else:
            w, h = w or h * box[2] / box[3], h or w * box[3] / box[2]
    return w or 300, h or 150


def entry(svg, css="", boxes=None):
    (w, h), lines = boxes or (size(svg), labels(svg))
    if not boxes:
        svg.set("width", "%g" % w)
        svg.set("height", "%g" % h)
    svg.set("style", (svg.get("style") or "").rstrip("; ") + ";width:%gpx!important;height:%gpx!important;max-width:none!important;max-height:none!important;display:block!important;"
            "position:%s!important;margin:0!important;transform:none!important" % (w, h, "relative" if boxes else "static"))
    return {"svg": etree.tostring(svg, encoding="unicode", method="html", with_tail=False), "size": (w, h), "css": css, "lines": lines}


def is_svg(raw):
    return raw[:4096].lstrip(b"\xef\xbb\xbf \t\r\n")[:1] == b"<" and re.search(rb"<(?:\w+:)?svg\b", raw[:4096]) is not None


def of_file(raw):
    try:
        root = LH.document_fromstring("<html><body>%s</body></html>" % re.sub(r"(?s)^.*?(?=<(?:\w+:)?svg\b)", "", raw.decode("utf-8", "replace"), count=1))
        return entry(next(e for e in root.iter() if _name(e) == "svg"))
    except (StopIteration, ValueError, etree.LxmlError):
        return None


def _shown(e):
    return e.get("href") or e.get("xlink:href")


def _drawings(root, css, media):
    for svg in [e for e in root.iter() if _name(e) == "svg" and not any(_name(a) == "svg" for a in e.iterancestors())]:
        if svg.getparent() is None or _hidden(svg):
            continue
        images = [e for e in svg.iter() if _name(e) == "image" and _shown(e)]
        if sum(map(str.isalnum, "".join(labels(svg)))) >= 2:
            if min(size(svg)) < LEAST:
                continue
            kept = entry(svg, css)
            src = next((k for k, v in media.items() if v == kept), None) or "svg:%d" % (1 + sum(k.startswith("svg:") for k in media))
            media[src] = kept
        elif len(images) == 1:
            src = _shown(images[0])
        else:
            continue
        name = next((e.text for e in svg if _name(e) == "title" and e.text), None) or svg.get("aria-label") or ""
        yield svg, src, name, svg.get("class")


def _boxes(root, css, media):
    for box in [e for e in root.iter("div", "section", "figure", "p", "td") if len(e) >= 4]:
        if any(a.tag == "img" and (a.get("src") or "").startswith("svg:") for a in box.iter("img")):
            continue
        painted, words, right, low = 0, [], 0, 0
        for e in box:
            style = e.get("style") or "" if isinstance(e.tag, str) else ""
            left, top, w, h = (postable.px(style, k) for k in ("left", "top", "width", "height"))
            text = " ".join(" ".join(e.itertext()).split()) if isinstance(e.tag, str) else ""
            if left is None or top is None or len(text) > LABEL or (e.tail or "").strip() or next(e.iter("a", "button", "input", "form", *(_FILLED - {"input"}), "ul", "ol", "h1", "h2", "h3"), None) is not None:
                break
            painted += min(99 if v is None else v for v in (w, h)) > 3 and (postable.FRAME.search(style) or _PAINT.search(style)) is not None
            words += [text] if text else []
            right, low = max(right, left + (w or 0)), max(low, top + (h or 0))
        else:
            own = _style(box.get("style"))
            w, h = (_length(own.get(k)) or v for k, v in (("width", right), ("height", low)))
            if painted >= 2 and words and min(w, h) >= LEAST and not (box.text or "").strip() and not _hidden(box):
                src = "svg:%d" % (1 + sum(k.startswith("svg:") for k in media))
                media[src] = entry(box, css, ((w, h), words))
                yield box, src, box.get("aria-label") or "", None


def _files(root):
    for e in list(root.iter("object", "embed")):
        src = e.get("data") or e.get("src") or ""
        if e.getparent() is not None and not _hidden(e) and ((e.get("type") or "").lower().startswith("image/") or _PICTURE.search(src)):
            yield e, src, e.get("aria-label") or e.get("title") or "", None


def _backgrounds(root, css):
    rules = []
    for names, body in _RULE.findall(_NOTE.sub("", css)) if "url(" in css else ():
        for name in names.split(","):
            m = _COMPOUND.fullmatch((name.split() or [""])[-1])
            if m:
                rules.append((m[1], {p[1:] for p in re.findall(r"\.[\w-]+", m[2])}, {p[1:] for p in re.findall(r"#[\w-]+", m[2])}, body))
    back = [r for r in rules if _BACK.search(r[3])]
    for e in list(root.iter()):
        own = e.get("style") or "" if isinstance(e.tag, str) else ""
        if not isinstance(e.tag, str) or not (back or "url(" in own):
            continue
        fits = lambda r: (not r[0] or r[0].lower() == e.tag) and r[1] <= set((e.get("class") or "").split()) and r[2] <= {e.get("id")}
        if "url(" not in own and not any(map(fits, back)):
            continue
        style = ";".join([*(r[3] for r in rules if fits(r)), own])
        m = next(reversed(list(_BACK.finditer(style))), None)
        if not m or _hidden(e) or _OFF.search(style) or "".join(e.itertext()).strip() or any(_name(d) in _FILLED for d in e.iterdescendants()) or e.tag in _FILLED:
            continue
        src, sizes = m[1] or m[2] or m[3] or "", _style(re.sub(r"url\([^)]*\)", "", style))
        w, h = (_length(sizes.get(k), e.get(k), sizes.get("min-" + k)) for k in ("width", "height"))
        if not src or src.startswith("#") or re.match(r"(?:https?:)?//", src) or _SHIFTED.search(m[4]) or _SHIFTED.search(style) and "background-position" in style:
            continue
        if e.get("role") == "img" and (not h or h >= LEAST) and (not w or w >= LEAST) or h >= LEAST and (not w or w >= LEAST):
            yield e, src, e.get("aria-label") or e.get("title") or "", None


def inside(el):
    if figvlm.media.get() is None:
        return []
    result = []
    for im in el.iter("img"):
        sizes = _style(im.get("style"))
        if im.get("src") and not 0 < max(_length(sizes.get(k), im.get(k)) for k in ("width", "height")) <= LEAST:
            result.append(im)
    return result


def _containers(root):
    for f in root.iter("figure"):
        if f.get("data-kind") is None and next(f.iter("img"), None) is not None:
            own = lambda e: (e.text or "") + "".join(own(c) * (_name(c) not in ("", "figcaption") and not _hidden(c)) + (c.tail or "") for c in e)
            if len(list(f.iter("img"))) > 1 or own(f).strip():
                f.tag = "div"


def take(root, css=""):
    media = figvlm.media.get()
    if media is None:
        return
    for found in (_drawings(root, css, media), _boxes(root, css, media), _files(root), _backgrounds(root, css)):
        for e, src, name, cls in found:
            img = LH.Element("img", src=src, alt=" ".join(name.split()))
            if cls:
                img.set("class", cls)
            if _name(e) in _FILLED or src.startswith("svg:"):
                img.tail = e.tail
                e.getparent().replace(e, img)
            else:
                e.insert(0, img)
    _containers(root)
