"""Second view for pictures that the printed page lost or shrank."""
from collections import Counter
import os
from pathlib import Path
import re
import subprocess
import tempfile

from PIL import Image

from .. import figvlm
from . import core, flow_render, render, tiles

MIN_PIXELS = 40_000
MIN_LOSS = 1.1
SAME = 0.9
MAX_PAGES = 12


def _thumb(im):
    data = im.convert("L").resize((16, 16), Image.Resampling.BOX).tobytes()
    mean = sum(data) / 256
    data = [v - mean for v in data]
    size = sum(v * v for v in data) ** 0.5
    return [v / size for v in data] if size > 16 else None


def _printed(pdf, long_side):
    env = dict(os.environ, LC_ALL="C")
    info = subprocess.check_output(["pdfinfo", "-l", "100000", pdf], timeout=60, env=env, text=True)
    sizes = {int(n): max(float(w), float(h)) / 72
             for n, w, h in re.findall(r"^Page\s+(\d+)\s+size:\s+([\d.]+)\s+x\s+([\d.]+)", info, re.M)}
    listing = subprocess.check_output(["pdfimages", "-list", pdf], timeout=120, env=env, text=True)
    rows = []
    with tempfile.TemporaryDirectory(prefix="atparser_pdfimg_") as tmp:
        subprocess.run(["pdfimages", "-png", pdf, str(Path(tmp) / "i")], timeout=180, check=True,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        for line in listing.splitlines()[2:]:
            f = line.split()
            if len(f) < 14 or f[2] != "image" or not int(f[0]) in sizes:
                continue
            file = Path(tmp) / f"i-{int(f[1]):03d}.png"
            try:
                width = int(f[3]) / float(f[12]) * long_side / sizes[int(f[0])]
                with Image.open(file) as im:
                    thumb = _thumb(im)
                    if thumb:
                        rows.append((thumb, im.width / im.height, width))
            except (OSError, ValueError, ZeroDivisionError, Image.DecompressionBombError):
                continue
    return rows


def _readable(im, printed):
    thumb = _thumb(im)
    if thumb is None:
        return True
    aspect = im.width / im.height
    best = max((width for other, ratio, width in printed
                if abs(ratio / aspect - 1) < 0.1 and sum(a * b for a, b in zip(thumb, other)) >= SAME), default=0)
    return best * MIN_LOSS > im.width


def affected(native, resolver, pdf, long_side):
    result, printed, seen = {}, None, set()
    for n, md in enumerate(native, 1):
        for _, attrs, _, _ in figvlm._plan(md, False):
            try:
                raw = resolver(attrs, n)
                im = render.rgb(raw) if raw else None
            except (OSError, ValueError, SyntaxError, Image.DecompressionBombError):
                im = None
            key = im and (im.size, hash(im.tobytes()))
            if im is None or im.width * im.height < MIN_PIXELS or key in seen:
                continue
            seen.add(key)
            if printed is None:
                try:
                    printed = _printed(str(pdf), long_side)
                except (subprocess.SubprocessError, OSError):
                    return {}
            if not _readable(im, printed):
                result.setdefault(n, set()).add(_src(attrs))
    return result


def _src(attrs):
    m = figvlm._A_SRC.search(attrs)
    return m[1] if m else ""


def pages(path, fmt, native, resolver, wanted):
    sparse = [md if n in wanted else "" for n, md in enumerate(native, 1)]
    count = 0
    for im in flow_render.render(path, fmt, sparse, resolver):
        n = im.info["native_page"]
        drawn = im.info.get("figures", [])
        if n in wanted and count < MAX_PAGES and any(_src(tag) in wanted[n] for tag in drawn):
            count += 1
            im.info["relayout"] = True
            yield {"page": n, "native_blocks": tuple(im.info["native_blocks"]), "view": "relayout",
                   "drawn": [_src(tag) for tag in drawn]}, im


def _lines(block):
    return [k for s in re.split(r"\n|<[^>]*>", tiles._plain(block)) if len(k := core.norm(s)) >= 2]


def _without_body(block, native):
    test = tiles.from_body(native)

    def child(m):
        if m[1].lower() == "picture_description":
            return m[0]
        if m[1].lower() == "table":
            return "" if test(m[0]) else m[0]
        open_, close = re.match(r"<[^>]*>", m[0])[0], m[0][m[0].rfind("</"):]
        lines = [v for v in m[0][len(open_):-len(close)].split("\n") if core.norm(v) and not test(v)]
        return open_ + "\n".join(lines) + close if lines else ""
    return core._CHILD.sub(child, block)


def _one_picture(text, native):
    printed, sources = [], [k for b in core.blocks(native) if (k := core.norm(tiles._plain(b)))]
    whole = "".join(sources)
    for block in core.blocks(text):
        key = core.norm(tiles._plain(block))
        typ = core.kind(block)
        if not key or (len(key) >= 8 and key in whole) or any(core._ratio(key, k) >= 0.85 for k in sources):
            continue
        if typ == "figure":
            children = [m for m in core._CHILD.finditer(block) if m[1].lower() != "picture_description"]
            printed += [re.sub(r"(</?)figcaption\b", r"\1picture_text", m[0]) for m in children if core.norm(m[0])]
        elif typ == "table" and "<figure" not in block and "<caption" not in block:
            printed.append(block)
        else:
            rows = (re.sub(r"^#{1,6}\s+", "", re.sub(r"<[^>]*>", " ", s)).strip() for s in re.split(r"\n|</t[dh]>", block))
            body = "\n".join(s for s in rows if core.norm(s))
            if body:
                printed.append(f"<picture_text>{body}</picture_text>")
    return '<figure data-type="other">\n' + "\n".join(printed) + "\n</figure>" if printed else ""


def _unseen(block, page):
    known = tiles._Page("", page)
    children = [m for m in core._CHILD.finditer(block) if m[1].lower() != "picture_description"]
    new = [v for v in map(known._new_lines, children) if v]
    return '<figure data-type="other">\n' + "\n".join(new) + "\n</figure>" if new else ""


def _describe(value, read):
    m = tiles._DESCRIPTION.search(read)
    if not m or not core._TYPE.search(value):
        return value
    if tiles._DESCRIPTION.search(value):
        return tiles._DESCRIPTION.sub(lambda _: m[0], value, count=1)
    cut = value.lower().rfind("<figcaption")
    cut = cut if cut >= 0 and re.search(r"<(?:picture_text|table)\b", value[:cut]) else value.lower().rfind("</figure")
    return value[:cut] + m[0] + "\n" + value[cut:]


def attach(result, item, text, wanted, native=""):
    read = [b for b in core.blocks(text) if core.kind(b) == "figure"]
    drawn = item["drawn"]
    whole = read
    if len(drawn) == 1:
        if len(read) != 1 or len(_lines(read[0])) < len(_lines(_one_picture(text, native))):
            read = [_one_picture(text, native)]
    read = [_without_body(b, native) for b in read]
    if len(read) != len(drawn):
        return 0
    done = 0
    repeated = Counter(drawn)
    for k, (src, block) in enumerate(zip(drawn, read)):
        described = whole[k] if len(whole) == len(drawn) else ""
        lines = _lines(block) if re.search(r"<(?:picture_text|figcaption|table)\b", block) else []
        if repeated[src] > 1 or not (lines or tiles._DESCRIPTION.search(described)):
            continue
        order = sorted(range(len(result)), key=lambda i: i != item["page"] - 1)
        for i in order:
            page = result[i]
            slot = next(((a, b) for (a, b), attrs, _, _ in figvlm._plan(page, False) if _src(attrs) == src), None)
            if slot is None:
                continue
            a, b = slot
            tag = page[a:b]
            if tiles._PRINTED.search(tag) or "<table" in tag:
                value = tiles.fuse(tag, [block], page)[0] if lines else tag
            else:
                known = set(_lines(page))
                if sum(k in known for k in lines) * 2 > len(lines):
                    block = _unseen(block, page)
                value = core.merge_figure(tag, block) if block and lines else tag
                if value == tag and (m := tiles._DESCRIPTION.search(described)):
                    value = core.merge_figure(tag, f'<figure data-type="other">{m[0]}</figure>')
            value = _describe(value, described)
            if value != tag:
                result[i] = page[:a] + value + page[b:]
                done += 1
            break
    return done
