"""Reads overlapping tiles of a page and fuses them."""
from collections import Counter
import os
import re
import subprocess
from io import BytesIO

from PIL import Image

from . import salvage
from .core import _CHILD, _FIG, _ratio, blocks, kind, norm

SIDE = 1800
MAX_SIDE = 2880
OVERLAP = 0.13
MIN_NATIVE = 1600
MIN_GAIN = 1.1
PER_BATCH = 16
SAME = 0.8
LONG = 12
DENSE = 10
BODY_LINE = 12
BODY_SHARE = 0.7
MODES = ("rejected", "figure", "raster", "dense")

MIN_PIXELS, MIN_AREA, MIN_COMPRESSED = 90_000, 0.05, 2.0

_PRINTED = re.compile(r"<(?:picture_text|figcaption)\b[^>]*>\s*[^<\s]", re.I)
_DESCRIPTION = re.compile(r"<picture_description\b.*?</picture_description\s*>", re.S | re.I)
_ROW = re.compile(r"<tr\b[^>]*>.*?</tr\s*>", re.S | re.I)
_CELL = re.compile(r"<t[dh]\b[^>]*>(.*?)</t[dh]\s*>", re.S | re.I)


def modes(value=None):
    value = os.getenv("ATPARSER_MOPD_TILES", ",".join(MODES)) if value is None else value
    chosen = {m.strip() for m in value.replace("+", ",").split(",") if m.strip()} - {"none"}
    if chosen - set(MODES):
        raise ValueError(f"ATPARSER_MOPD_TILES takes {', '.join(MODES)} or none")
    return frozenset(chosen)


def _spans(length, n):
    tile = min(length, round(length * (1 + (n - 1) * OVERLAP) / n))
    step = (length - tile) / (n - 1) if n > 1 else 0
    return [(round(i * step), round(i * step) + tile) for i in range(n)]


def boxes(size):
    w, h = size
    cols, rows = (2, 2) if max(size) < 1.6 * min(size) else (2, 1) if w >= h else (1, 2)
    return [(x0, y0, x1, y1) for y0, y1 in _spans(h, rows) for x0, x1 in _spans(w, cols)]


class PdfView:
    def __init__(self, path, page, size):
        self.path, self.page, self.size = str(path), page, size
        self._gain = None

    def render(self, box, side):
        x0, y0, x1, y1 = box
        f = side / max(x1 - x0, y1 - y0)
        n = str(self.page)
        raw = subprocess.check_output(
            ["pdftoppm", "-png", "-scale-to", str(round(max(self.size) * f)), "-x", str(round(x0 * f)),
             "-y", str(round(y0 * f)), "-W", str(round((x1 - x0) * f)), "-H", str(round((y1 - y0) * f)),
             "-f", n, "-l", n, "-singlefile", self.path], timeout=120)
        with Image.open(BytesIO(raw)) as im:
            return im.convert("RGB")

    def gain(self):
        if self._gain is None:
            self._gain = _embedded_gain(self.path, self.page, self.size)
        return self._gain


def _embedded_gain(path, page, size):
    n, env = str(page), dict(os.environ, LC_ALL="C")
    try:
        info = subprocess.check_output(["pdfinfo", "-f", n, "-l", n, path], timeout=60, env=env, text=True)
        listing = subprocess.check_output(["pdfimages", "-list", "-f", n, "-l", n, path],
                                          timeout=60, env=env, text=True)
    except (subprocess.SubprocessError, OSError):
        return 0.0
    m = re.search(r"^Page\s+\d+\s+size:\s+([\d.]+)\s+x\s+([\d.]+)", info, re.M)
    if not m:
        return 0.0
    w_in, h_in = float(m[1]) / 72, float(m[2]) / 72
    render_ppi, best = max(size) / max(w_in, h_in), 0.0
    for line in listing.splitlines()[2:]:
        f = line.split()
        if len(f) < 16 or f[2] != "image":
            continue
        try:
            w, h, xp, yp, packed = int(f[3]), int(f[4]), float(f[12]), float(f[13]), float(f[15].rstrip("%"))
        except ValueError:
            continue
        if min(xp, yp) <= 0 or w * h < MIN_PIXELS or packed < MIN_COMPRESSED:
            continue
        if (w / xp) * (h / yp) >= MIN_AREA * w_in * h_in:
            best = max(best, max(xp, yp) / render_ppi)
    return best


def _side(reason, box, im):
    if reason != "raster":
        return SIDE
    return min(MAX_SIDE, max(SIDE, round(max(box[2] - box[0], box[3] - box[1]) * im.info["hires"].gain())))


def tile(im, box, side):
    view = im.info.get("hires")
    if view is not None:
        try:
            return view.render(box, side)
        except (subprocess.SubprocessError, OSError, ValueError):
            pass
    crop = im.crop(box)
    long = max(crop.size)
    if long < side:
        scale = min(side / long, 2)
        crop = crop.resize((round(crop.width * scale), round(crop.height * scale)), Image.Resampling.LANCZOS)
    return crop


def reason(im, result, source, allowed, enabled):
    view = im.info.get("hires")
    if view is None and not (im.info.get("raster") and max(im.size) >= MIN_NATIVE):
        return None
    if not allowed(result) or result.get("page_retry", {}).get("reason") == "invalid":
        return "rejected" if "rejected" in enabled else None
    if "raster" in enabled and view is not None and view.gain() >= MIN_GAIN:
        return "raster"
    if "figure" in enabled and _FIG.search(source) and not _PRINTED.search(result["raw"]):
        return "figure"
    if "dense" in enabled and _FIG.search(source) and any(
            sum(bool(norm(v)) for c in _CHILD.finditer(m[2]) if c[1].lower() != "picture_description"
                for v in re.split(r"\n|<[^>]*>", c[0])) >= DENSE for m in _FIG.finditer(result["raw"])):
        return "dense"
    return None


def add(reader, batch, output, sources, allowed, unsafe, enabled=None):
    enabled = modes() if enabled is None else enabled
    if not enabled:
        return output
    plan, budget = [], PER_BATCH
    for i, ((_, im), result) in enumerate(zip(batch, output, strict=True)):
        if unsafe.search(result["raw"]):
            continue
        why = reason(im, result, sources[i], allowed, enabled)
        if not why:
            continue
        grid = boxes(im.size)
        if len(grid) > budget:
            output[i] = dict(result, page_retry=dict(result.get("page_retry", {}), tiles=dict(reason=why, skipped="budget")))
            continue
        budget -= len(grid)
        plan.append((i, why, grid))
    jobs = [(i, why, box) for i, why, grid in plan for box in grid]
    readings = {}
    size = getattr(reader, "batch_size", 8)
    for start in range(0, len(jobs), size):
        part = jobs[start:start + size]
        views = reader.read([tile(batch[i][1], box, _side(why, box, batch[i][1])) for i, why, box in part])
        if len(views) != len(part):
            raise RuntimeError("MOPD tile count does not match the input batch")
        for (i, _, _), view in zip(part, views):
            readings.setdefault(i, []).append(view)
    output = list(output)
    for i, why, grid in plan:
        output[i] = _fuse_page(output[i], readings[i], grid, why, sources[i], allowed, unsafe)
    return output


def _fuse_page(first, views, grid, why, source, allowed, unsafe):
    accepted = allowed(first)
    texts, salvaged = [], 0
    for view in views:
        if unsafe.search(view["raw"]):
            texts.append("")
        elif allowed(view):
            texts.append(view["raw"].strip())
        else:
            text = salvage.salvage(view)
            salvaged += bool(text)
            texts.append("" if unsafe.search(text) else text)
    base = first["raw"].strip() if accepted else salvage.salvage(first, source, unsafe)
    base = "" if unsafe.search(base) else base
    if not accepted and source:
        texts = [without_mixed(t, source) for t in texts]
    text, report = fuse(base, texts, "" if why == "rejected" else source, place=why == "rejected", pictures_only=accepted)
    info = dict(reason=why, grid=grid, count=len(views), finish=[v["finish"] for v in views],
                ntok=[v.get("ntok") for v in views], salvaged=salvaged, selected=False, **report)
    retry = dict(first.get("page_retry", {}), tiles=info)
    if text and not unsafe.search(text) and (report["changed"] or (not accepted and text != first["raw"].strip())):
        info["selected"] = True
        return dict(first, raw=text, finish="stop", violations=[], page_retry=retry, **({} if accepted else dict(salvaged=True)))
    return dict(first, page_retry=retry)


def from_body(native):
    body = norm(" ".join(_plain(b) for b in blocks(re.sub(r"(?is)<figure\b.*?</figure\s*>", "\n\n", native))))
    grams = {body[i:i + 4] for i in range(len(body) - 3)}

    def test(line):
        key = norm(re.sub(r"<[^>]*>", " ", line))
        own = [key[i:i + 4] for i in range(len(key) - 3)]
        return len(key) >= BODY_LINE and sum(g in grams for g in own) >= BODY_SHARE * len(own)
    return test


def without_mixed(text, native):
    test = from_body(native)
    whole = norm(_plain(native))
    result = []
    for block in blocks(text):
        if kind(block) not in {"table", "figure"}:
            block = "\n".join(s for s in block.split("\n") if not test(s) or norm(s) in whole)
        if block.strip():
            result.append(block)
    return "\n\n".join(result)


_SCAN = re.compile(r"""\bdata-ocr=["']needed""", re.I)


class _Page:
    def __init__(self, base, source):
        self.entries = [self._entry(b, -1) for b in blocks(base)]
        self.source = [_plain(b) for b in blocks(source)]
        self.pictured = any(not _SCAN.search(m[1]) for m in _FIG.finditer(source))
        self.report = dict(added=0, extended=0, joined=0, enriched=0, unplaced=0, changed=False)
        self.anchor, self.lead = -1, []

    @staticmethod
    def _entry(block, origin):
        return dict(block=block, origin=origin, matched={origin}, key=norm(_plain(block)))

    def _known_sets(self):
        keys = [e["key"] for e in self.entries] + [norm(b) for b in self.source]
        atoms = set()
        for b in [e["block"] for e in self.entries] + self.source:
            atoms |= _atoms(b)
        return keys, atoms

    def known(self, key):
        keys, atoms = self._known_sets()
        return bool(key) and (any(key in k for k in keys) if len(key) >= LONG else key in atoms)

    def _hit(self, j, t):
        self.entries[j]["matched"].add(t)
        if self.lead:
            self.entries[j:j] = self.lead
            j += len(self.lead)
            self.lead = []
        self.anchor = j

    def _put(self, entry):
        entry["matched"].add(entry["origin"])
        if self.anchor >= 0:
            self.anchor += 1
            self.entries.insert(self.anchor, entry)
        else:
            self.lead.append(entry)
        self.report["added"] += 1
        self.report["changed"] = True

    def tile(self, t, text, pictures_only=False):
        self.anchor, self.lead = -1, []
        for block in blocks(text):
            if pictures_only and kind(block) != "figure":
                key = norm(_plain(block))
                j = self._match(t, key) if key else None
                if j is not None:
                    self._hit(j, t)
                continue
            {"table": self._table, "figure": self._figure}.get(kind(block), self._text)(t, block)
        self.entries.extend(self.lead)

    def _match(self, t, key):
        found = []
        for j, e in enumerate(self.entries):
            ek = e["key"]
            if t in e["matched"] or not ek:
                continue
            if (ek == key or (len(key) >= LONG and key in ek) or (len(ek) >= LONG and e["origin"] >= 0 and ek in key)
                    or (len(key) >= LONG and len(ek) >= LONG and _ratio(key, ek) >= 0.9)):
                found.append(j)
        return next((j for j in found if j > self.anchor), found[0] if found else None)

    def _text(self, t, block):
        key = norm(block)
        if not key:
            return
        j = self._match(t, key)
        if j is not None:
            e = self.entries[j]
            if e["origin"] >= 0 and e["key"] != key and e["key"] in key:
                e.update(block=block, key=key)
                self.report["extended"] += 1
                self.report["changed"] = True
            return self._hit(j, t)
        if len(key) >= LONG and self.known(key):
            return
        if kind(block) in {"text", "list"}:
            lines = [s for s in block.split("\n")]
            while lines and len(norm(lines[0])) >= LONG and self.known(norm(lines[0])):
                lines.pop(0)
            while lines and len(norm(lines[-1])) >= LONG and self.known(norm(lines[-1])):
                lines.pop()
            if not lines:
                return
            block, key = "\n".join(lines), norm("\n".join(lines))
            if kind(block) == "text" and "<" not in block and self._join(t, block):
                return
        self._put(self._entry(block, t))

    def _join(self, t, block):
        tail = " ".join(block.split())
        found = []
        for j, e in enumerate(self.entries):
            if e["origin"] < 0 or e["origin"] >= t or kind(e["block"]) != "text" or "<" in e["block"]:
                continue
            head = " ".join(e["block"].split())
            for k in range(min(len(head), len(tail) - 1, 400), LONG - 1, -1):
                if head.endswith(tail[:k]) and (k == len(head) or head[-k - 1] == " "):
                    found.append((j, head + tail[k:]))
                    break
        if len(found) != 1:
            return False
        j, text = found[0]
        self.entries[j].update(block=text, key=norm(text))
        self.report["joined"] += 1
        self.report["changed"] = True
        self._hit(j, t)
        return True

    def _table(self, t, block):
        raw, rows = _rows(block)
        cells = Counter(c for r in rows for c in r if c)
        if not cells:
            return self._text(t, block)
        found = []
        for j, e in enumerate(self.entries):
            if kind(e["block"]) != "table" or t in e["matched"]:
                continue
            old = Counter(c for r in _rows(e["block"])[1] for c in r if c)
            if not cells - old:
                return self._hit(j, t)
            if e["origin"] >= 0 and e["origin"] < t and "rowspan" not in e["block"] + block:
                joined = _stack(e["block"], block)
                if joined:
                    found.append((j, joined))
        if len(found) == 1:
            j, joined = found[0]
            self.entries[j].update(block=joined, key=norm(joined))
            self.report["joined"] += 1
            self.report["changed"] = True
            return self._hit(j, t)
        self._put(self._entry(block, t))

    def _known_child(self, child):
        text = child[0]
        if child[1].lower() == "table":
            cells = [c for r in _rows(text)[1] for c in r if c]
            return all(self.known(c) for c in cells) if cells else True
        return not norm(text) or self.known(norm(text))

    def _new_lines(self, child):
        if child[1].lower() == "table":
            return "" if self._known_child(child) else child[0]
        body = re.sub(r"^<[^>]*>|</[^>]*>$", "", child[0].strip())
        lines = [s.strip() for s in body.split("\n") if norm(s)]
        have = [k for e in self.entries for k in map(norm, re.split(r"\n|<[^>]*>", _plain(e["block"]))) if k]
        have += [norm(s) for b in self.source for s in b.split("\n") if norm(s)]

        def fresh(line):
            key = norm(line)
            return not self.known(key) and not any(abs(len(k) - len(key)) <= 2 + len(key) // 3
                                                   and _ratio(key, k) >= SAME for k in have)
        new = [fresh(s) for s in lines]
        mostly = sum(new) * 2 > len(new)
        keep = [s for s, ok in zip(lines, new) if ok and (mostly or re.search(r"[^\W\d_]", s))]
        return "<picture_text>" + "\n".join(keep) + "</picture_text>" if keep else ""

    def _figure(self, t, block):
        m = _FIG.fullmatch(block.strip())
        children = [c for c in _CHILD.finditer(m[2]) if c[1].lower() != "picture_description"] if m else []
        if not children:
            return
        new = [v for v in map(self._new_lines, children) if v]
        keys = {norm(s) for c in children for s in re.split(r"\n|<[^>]*>", c[0]) if len(norm(s)) >= 2}
        shared = [sum(k in e["key"] for k in keys) if kind(e["block"]) == "figure" else 0 for e in self.entries]
        target = max(range(len(shared)), key=shared.__getitem__, default=None)
        if target is None or not shared[target]:
            target = None
            after = self.anchor + 1
            if after < len(self.entries) and kind(self.entries[after]["block"]) == "figure":
                target = after
        if target is not None:
            if "<table" in self.entries[target]["block"].lower():
                new = [v for v in new if not v.lower().startswith("<table")]
            if new:
                e = self.entries[target]
                body = e["block"].rstrip()
                low = body.lower()
                cut = low.find("<picture_description")
                if cut < 0:
                    cut = low.rfind("<figcaption")
                    cut = cut if cut > 0 and "<picture_text" in low[:cut] else low.rfind("</figure")
                add = "\n".join(new)
                e.update(block=body[:cut] + add + "\n" + body[cut:], key=norm(_plain(body[:cut] + add + body[cut:])))
                self.report["enriched"] += 1
                self.report["changed"] = True
            return self._hit(target, t)
        if not new:
            return
        if self.place or self.pictured:
            return self._put(self._entry(f"<figure{m[1]}>\n" + "\n".join(new) + "\n</figure>", t))
        self.report["unplaced"] += 1

    place = False


def _plain(block):
    return _DESCRIPTION.sub("", block)


def _atoms(block):
    block = _plain(block)
    atoms = {norm(block)}
    for row in _rows(block)[1]:
        atoms |= set(row)
    for child in _CHILD.finditer(block):
        atoms.add(norm(child[0]))
    for word in re.sub(r"<[^>]*>", " ", block).split():
        key = norm(word)
        if len(key) >= 3 and not key.isdecimal():
            atoms.add(key)
    atoms.discard("")
    return atoms


def _rows(block):
    raw = _ROW.findall(block)
    return raw, [tuple(norm(c) for c in _CELL.findall(r)) for r in raw]


def _stack(upper, lower):
    (a_raw, a), (b_raw, b) = _rows(upper), _rows(lower)
    width = {len(r) for r in a + b}
    if not a or not b or len(width) != 1:
        return None
    for k in range(min(len(a), len(b) - 1), 0, -1):
        if a[-k:] == b[:k] and sum(len(c) for r in b[:k] for c in r) >= 6:
            head = re.match(r"\s*<table\b[^>]*>", upper, re.I)
            return (head[0] if head else "<table>") + "\n" + "\n".join(a_raw + b_raw[k:]) + "\n</table>"
    return None


def fuse(base, texts, source="", *, place=False, pictures_only=False):
    page = _Page(base, source)
    page.place = place
    for t, text in enumerate(texts):
        page.tile(t, text, pictures_only)
    return "\n\n".join(e["block"] for e in page.entries), page.report
